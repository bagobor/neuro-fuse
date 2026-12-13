//! Island centers and bridge widths are shared by the renderer, collision and AI.
use bevy::prelude::*;
use std::sync::OnceLock;

const COUNT: usize = 48;
const CORE: usize = 35;
const JUNCTIONS: [usize; 6] = [2, 8, 14, 20, 26, 32];
const SEGMENTS: usize = CORE + JUNCTIONS.len() * 2 + 3;
const EPS: f32 = 0.0005;

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub p: Vec2,
    pub r: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub a: usize,
    pub b: usize,
    pub w: f32,
}

#[derive(Clone, Copy)]
struct Axis {
    forward: Vec2,
    length: f32,
}

pub struct World {
    pub nodes: [Node; COUNT],
    pub edges: Vec<Edge>,
    axes: Vec<Axis>,
    distance: [[f32; COUNT]; COUNT],
    next: [[u8; COUNT]; COUNT],
}

pub fn world(chapter: usize) -> &'static World {
    static MAPS: [OnceLock<World>; 3] = [const { OnceLock::new() }; 3];
    MAPS[chapter - 1].get_or_init(|| World::build(chapter))
}

// Pairs give map coordinates in metres east and north. North is world -Z.
#[rustfmt::skip]
const STREETS: [(i16, i16); COUNT] = [
    (0, 0), (0, 85), (0, 186), (70, 259), (162, 264), (245, 319),
    (325, 322), (399, 381), (412, 473), (383, 561), (308, 603), (199, 592),
    (100, 576), (29, 519), (-60, 523), (-147, 562), (-240, 557), (-293, 632),
    (-309, 726), (-256, 804), (-170, 817), (-105, 884), (-7, 876), (89, 902),
    (184, 882), (253, 945), (254, 1045), (177, 1108), (79, 1123), (-18, 1177),
    (-117, 1170), (-215, 1156), (-319, 1178), (-380, 1252), (-371, 1359), (-300, 1420),
    (-96, 205), (-167, 132), (508, 496), (478, 591), (-73, 423), (-128, 344),
    (-212, 906), (-132, 975), (349, 1073), (423, 1019), (-375, 1096), (-478, 1174),
];
#[rustfmt::skip]
const RESERVOIR: [(i16, i16); COUNT] = [
    (0, 0), (0, 85), (-30, 177), (-25, 278), (23, 358), (93, 438),
    (150, 516), (208, 582), (308, 620), (408, 625), (499, 636), (601, 641),
    (685, 603), (759, 529), (831, 457), (891, 394), (922, 298), (906, 193),
    (884, 105), (860, 6), (802, -66), (709, -104), (604, -126), (518, -143),
    (425, -124), (348, -47), (307, 37), (266, 127), (262, 221), (317, 299),
    (411, 359), (495, 393), (584, 396), (668, 327), (694, 232), (694, 137),
    (-129, 182), (-117, 285), (314, 716), (251, 802), (902, 517), (966, 450),
    (860, -153), (862, -252), (216, 1), (169, 105), (600, 497), (495, 530),
];
#[rustfmt::skip]
const TRANSEPTS: [(i16, i16); COUNT] = [
    (0, 0), (0, 85), (-22, 175), (-10, 272), (0, 364), (0, 464),
    (-79, 519), (-181, 516), (-277, 548), (-377, 545), (-454, 604), (-454, 704),
    (-381, 771), (-279, 785), (-180, 762), (-81, 767), (0, 818), (81, 767),
    (180, 762), (279, 785), (381, 771), (454, 818), (454, 916), (377, 979),
    (277, 976), (181, 1008), (83, 995), (0, 1054), (0, 1156), (-79, 1211),
    (-107, 1311), (-77, 1407), (0, 1459), (61, 1531), (42, 1621), (0, 1708),
    (81, 186), (142, 269), (-274, 437), (-381, 435), (-165, 862), (-97, 923),
    (418, 666), (504, 722), (116, 1104), (201, 1152), (59, 1372), (145, 1435),
];

// Radius-dependent anchor candidates. A bridge can be left via either end.
struct Contact {
    point: Vec2,
    anchors: [usize; 2],
}

impl World {
    fn build(chapter: usize) -> Self {
        let plan = [&STREETS, &RESERVOIR, &TRANSEPTS][chapter - 1];
        let nodes = std::array::from_fn(|i| {
            let (east, north) = plan[i];
            let r = match i {
                0 => 27.,
                CORE => 37.,
                5 | 11 | 17 | 23 | 29 => 34.,
                _ if JUNCTIONS.contains(&i) => 31.,
                36.. => 20. + ((i * 7 + chapter * 3) % 10) as f32,
                _ => 18. + ((i * 11 + i / 3 + chapter * 5) % 14) as f32,
            };
            Node {
                p: vec2(east as f32, -(north as f32)),
                r,
            }
        });
        let mut edges = Vec::with_capacity(SEGMENTS);
        for a in 0..CORE {
            let w = 6. + ((a * 5 + a / 4 + chapter * 2) % 9) as f32 * 0.5;
            edges.push(Edge { a, b: a + 1, w });
        }
        for (k, a) in JUNCTIONS.into_iter().enumerate() {
            let b = CORE + 1 + 2 * k;
            let w = 5. + ((k * 7 + chapter) % 6) as f32 * 0.5;
            edges.push(Edge { a, b, w });
            edges.push(Edge {
                a: b,
                b: b + 1,
                w: w + 0.75,
            });
            if (k + chapter).is_multiple_of(2) {
                edges.push(Edge {
                    a: b + 1,
                    b: a + 1,
                    w,
                });
            }
        }
        // Precompute weighted shortest paths once. Pursuers never allocate a route.
        let mut distance = [[f32::INFINITY; COUNT]; COUNT];
        let mut next = [[0_u8; COUNT]; COUNT];
        for i in 0..COUNT {
            distance[i][i] = 0.;
            next[i][i] = i as u8;
        }
        let axes = edges
            .iter()
            .map(|&Edge { a, b, .. }| {
                let delta = nodes[b].p - nodes[a].p;
                let length = delta.length();
                distance[a][b] = length;
                distance[b][a] = length;
                next[a][b] = b as u8;
                next[b][a] = a as u8;
                Axis {
                    forward: delta / length,
                    length,
                }
            })
            .collect();
        for k in 0..COUNT {
            for i in 0..COUNT {
                for j in 0..COUNT {
                    let via = distance[i][k] + distance[k][j];
                    if via < distance[i][j] {
                        distance[i][j] = via;
                        next[i][j] = next[i][k];
                    }
                }
            }
        }
        let map = Self {
            nodes,
            edges,
            axes,
            distance,
            next,
        };
        debug_assert!(map.distance.iter().flatten().all(|d| d.is_finite()));
        debug_assert!(map.path(0, CORE).into_iter().eq(0..=CORE));
        debug_assert_eq!(
            map.tour().iter().fold(0u64, |bits, n| bits | (1 << n)),
            (1 << COUNT) - 1
        );
        map
    }

    pub fn path(&self, mut a: usize, b: usize) -> Vec<usize> {
        let mut path = vec![a];
        while a != b {
            a = self.next[a][b] as usize;
            path.push(a);
        }
        path
    }

    /// Visit all twelve rewards and each mandatory node, ending at the core.
    pub fn tour(&self) -> Vec<usize> {
        let mut result = vec![0];
        for i in 0..CORE {
            if let Some(k) = JUNCTIONS.iter().position(|&j| j == i) {
                let side = CORE + 1 + 2 * k;
                result.extend([side, side + 1]);
                if self.next[side + 1][i + 1] as usize != i + 1 {
                    result.extend([side, i]);
                }
            }
            result.push(i + 1);
        }
        result
    }

    pub fn nearest(&self, p: Vec2) -> usize {
        let mut closest = 0;
        let mut min = f32::INFINITY;
        for (i, node) in self.nodes.iter().enumerate() {
            let d = node.p.distance_squared(p);
            if d < min {
                min = d;
                closest = i;
            }
        }
        closest
    }

    fn contact(&self, p: Vec2, r: f32) -> Contact {
        let mut best = Contact {
            point: p,
            anchors: [0; 2],
        };
        let mut min = f32::INFINITY;
        for (i, node) in self.nodes.iter().enumerate() {
            let offset = p - node.p;
            let reach = (node.r - r).max(0.);
            let d = offset.length_squared();
            if d <= reach * reach {
                return Contact {
                    point: p,
                    anchors: [i; 2],
                };
            }
            if d < (reach + min).powi(2) {
                let distance = d.sqrt();
                let point = node.p + offset * (reach / distance);
                min = distance - reach;
                best = Contact {
                    point,
                    anchors: [i; 2],
                };
            }
        }
        for (&edge, axis) in self.edges.iter().zip(&self.axes) {
            let origin = self.nodes[edge.a].p;
            let s = (p - origin).dot(axis.forward);
            // A disc at either end fully contains the bridge's end cap.
            if !(0.0..=axis.length).contains(&s) {
                continue;
            }
            let side = axis.forward.perp_dot(p - origin);
            let w = (edge.w - r).max(0.);
            let anchors = [edge.a, edge.b];
            let excess = side.abs() - w;
            if excess <= 0. {
                return Contact { point: p, anchors };
            }
            if excess < min {
                min = excess;
                best = Contact {
                    point: p - axis.forward.perp() * excess.copysign(side),
                    anchors,
                };
            }
        }
        best
    }

    pub fn constrain(&self, pos: &mut Vec3, r: f32) {
        let q = self.contact(pos.xz(), r).point;
        pos.x = q.x;
        pos.z = q.y;
    }

    /// Returns the first t >= 0 where p + d*t leaves the playable surface.
    pub fn wall(&self, p: Vec2, d: Vec2) -> f32 {
        let speed = d.length();
        if speed == 0. {
            return f32::INFINITY;
        }
        self.reach(p, d / speed, 0.) / speed
    }

    // Store distances along a unit ray. Only overlapping intervals connected
    // to its origin are traversable, so even a small intervening gap blocks it.
    fn reach(&self, p: Vec2, dir: Vec2, r: f32) -> f32 {
        let mut hits = [(0., 0.); COUNT + SEGMENTS];
        let mut n = 0;
        for node in &self.nodes {
            let to = node.p - p;
            let radius = node.r - r;
            let lateral = dir.perp_dot(to);
            let across = radius * radius - lateral * lateral;
            if across < 0. {
                continue;
            }
            let depth = dir.dot(to);
            let chord = across.sqrt();
            if depth + chord >= -EPS {
                hits[n] = (depth - chord, depth + chord);
                n += 1;
            }
        }
        for (&edge, axis) in self.edges.iter().zip(&self.axes) {
            let delta = self.nodes[edge.a].p - p;
            let width = edge.w - r;
            let middle = axis.forward.perp_dot(delta);
            let cross = axis.forward.perp_dot(dir);
            let forward = axis.forward.dot(dir);
            let along = axis.forward.dot(delta);
            let mut enter = 0_f32;
            let mut exit = f32::INFINITY;
            if cross.abs() < 1e-7 {
                if middle.abs() > width + EPS {
                    continue;
                }
            } else {
                let a = (middle - width) / cross;
                let b = (middle + width) / cross;
                enter = enter.max(a.min(b));
                exit = exit.min(a.max(b));
                if enter > exit + EPS {
                    continue;
                }
            }
            if forward.abs() < 1e-7 {
                if along > 0. || along + axis.length < 0. {
                    continue;
                }
            } else {
                let a = along / forward;
                let b = (along + axis.length) / forward;
                enter = enter.max(a.min(b));
                exit = exit.min(a.max(b));
            }
            if enter <= exit + EPS {
                hits[n] = (enter, exit);
                n += 1;
            }
        }
        hits[..n].sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut far = 0_f32;
        for &(start, end) in &hits[..n] {
            if start > far + EPS {
                break;
            }
            far = far.max(end);
        }
        far
    }

    fn clear(&self, p: Vec2, q: Vec2, r: f32) -> bool {
        let length = p.distance(q);
        length <= EPS || self.reach(p, (q - p) / length, r) + EPS >= length
    }

    /// Return a visible steering waypoint, using the bridge graph when a
    /// straight path would leave the deck. Targets on the rail are clamped
    /// for the pursuer's own clearance.
    pub fn route(&self, p: Vec2, target: Vec2, r: f32) -> Vec2 {
        let start = self.contact(p, r);
        if p.distance_squared(start.point) > EPS * EPS {
            return start.point;
        }
        let end = self.contact(target, r);
        if self.clear(p, end.point, r) {
            return end.point;
        }
        let mut cost = f32::INFINITY;
        let mut hop = 0;
        let mut goal = 0;
        for a in start.anchors {
            for b in end.anchors {
                let score = p.distance(self.nodes[a].p)
                    + self.distance[a][b]
                    + self.nodes[b].p.distance(end.point);
                if score < cost {
                    cost = score;
                    hop = a;
                    goal = b;
                }
            }
        }
        // Skip the current center as soon as the next deck is in view.
        while hop != goal {
            let next = self.next[hop][goal] as usize;
            if !self.clear(p, self.nodes[next].p, r) {
                break;
            }
            hop = next;
        }
        self.nodes[hop].p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distance(map: &World, path: &[usize]) -> f32 {
        path.windows(2)
            .map(|segment| {
                let [a, b] = [segment[0], segment[1]];
                assert!(
                    map.edges
                        .iter()
                        .any(|e| (e.a, e.b) == (a, b) || (e.a, e.b) == (b, a))
                );
                map.nodes[a].p.distance(map.nodes[b].p)
            })
            .sum()
    }

    #[test]
    fn all_points_are_connected_and_the_full_tour_visits_every_reward() {
        for chapter in 1..=3 {
            let map = world(chapter);
            assert_eq!(map.edges.len(), SEGMENTS);
            assert_eq!(map.nodes[0].p, Vec2::ZERO);
            assert_eq!(map.nodes[1].p, vec2(0., -85.));
            for (a, start) in map.nodes.iter().enumerate() {
                assert_eq!(map.nearest(start.p), a);
                for b in 0..COUNT {
                    let path = map.path(a, b);
                    assert_eq!(path[0], a);
                    assert_eq!(*path.last().unwrap(), b);
                    assert!((distance(map, &path) - map.distance[a][b]).abs() < 0.01);
                }
            }
            let route = map.path(0, CORE);
            assert!(route.iter().copied().eq(0..=CORE));
            let tour = map.tour();
            assert_eq!(tour[0], 0);
            assert_eq!(*tour.last().unwrap(), CORE);
            assert!((0..COUNT).all(|i| tour.contains(&i)));
            let (direct, total) = (distance(map, &route), distance(map, &tour));
            assert!((3000.0..=3700.0).contains(&direct));
            assert!((5000.0..=5700.0).contains(&total));
            println!("Level {chapter}: {direct:.1}m main, {total:.1}m all rewards.");
        }
    }

    #[test]
    fn only_adjacent_bridges_meet_and_only_inside_the_shared_island() {
        for chapter in 1..=3 {
            let map = world(chapter);
            for (i, &node) in map.nodes.iter().enumerate() {
                for other in &map.nodes[i + 1..] {
                    assert!(node.p.distance(other.p) > node.r + other.r + 8.);
                }
                for (edge, axis) in map.edges.iter().zip(&map.axes) {
                    if edge.a == i || edge.b == i {
                        continue;
                    }
                    let a = map.nodes[edge.a].p;
                    let along = (node.p - a).dot(axis.forward).clamp(0., axis.length);
                    assert!(node.p.distance(a + axis.forward * along) > node.r + edge.w + 8.);
                }
            }
            for (i, e) in map.edges.iter().enumerate() {
                let (a, b) = (map.nodes[e.a].p, map.nodes[e.b].p);
                for f in &map.edges[i + 1..] {
                    let (c, d) = (map.nodes[f.a].p, map.nodes[f.b].p);
                    if let Some(joint) = [e.a, e.b].into_iter().find(|v| *v == f.a || *v == f.b) {
                        let node = map.nodes[joint];
                        let angle = (a + b - node.p * 2.).angle_to(c + d - node.p * 2.).abs();
                        assert!(angle > (e.w / node.r).asin() + (f.w / node.r).asin());
                    } else {
                        // A non-crossing pair's closest points include an endpoint,
                        // already tested above against the full width of the deck.
                        let side = |p: Vec2, q: Vec2, u: Vec2, v: Vec2| {
                            (q - p).perp_dot(u - p) * (q - p).perp_dot(v - p) >= 0.
                        };
                        assert!(
                            side(a, b, c, d) || side(c, d, a, b),
                            "{chapter} {e:?} {f:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn movement_and_projectiles_agree_on_both_bridge_edges() {
        for chapter in 1..=3 {
            let map = world(chapter);
            for (edge, axis) in map.edges.iter().zip(&map.axes) {
                let (a, b) = (map.nodes[edge.a].p, map.nodes[edge.b].p);
                assert!(map.wall(a, b - a) > 1.);
                let midpoint = (a + b) * 0.5;
                for sign in [-1., 1.] {
                    let dir = axis.forward.perp() * sign;
                    assert!((map.wall(midpoint, dir * 2.) - edge.w * 0.5).abs() < 0.001);
                    let off = midpoint + dir * (edge.w + 1.);
                    assert_eq!(map.wall(off, -dir), 0.);
                    let mut pos = vec3(off.x, 4.2, off.y);
                    map.constrain(&mut pos, 0.86);
                    assert!((pos.xz().distance(midpoint) - (edge.w - 0.86)).abs() < 0.001);
                    assert_eq!(pos.y, 4.2);
                }
            }
        }
    }

    #[test]
    fn pursuers_rejoin_the_route_from_off_center_points() {
        for chapter in 1..=3 {
            let map = world(chapter);
            for (k, e) in map.edges.iter().enumerate() {
                let a = map.nodes[e.a].p;
                let b = map.nodes[e.b].p;
                let r = [0.4, 0.64, 0.86][k % 3];
                let start = (a + b) * 0.5 + map.axes[k].forward.perp() * (e.w - r - 0.10);
                for target in [0, CORE, 36 + k % 12] {
                    let goal = map.nodes[target].p + vec2(-9., 6.);
                    let mut pos = vec3(start.x, 1., start.y);
                    for _ in 0..320 {
                        let from = pos.xz();
                        let aim = map.route(from, goal, r);
                        let d = aim - from;
                        assert!(map.wall(from, d) >= 1. - 1e-4, "unsafe {from} to {aim}");
                        let step = d.clamp_length_max(17.);
                        pos += vec3(step.x, 0., step.y);
                        map.constrain(&mut pos, r);
                        if pos.xz().distance(goal) < 0.01 {
                            break;
                        }
                    }
                    assert!(
                        pos.xz().distance(goal) < 0.01,
                        "{chapter} from {start} to {goal}, stuck at {pos}"
                    );
                }
            }
        }
    }
}
