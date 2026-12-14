//! Island centers and bridge widths are shared by the renderer, collision and AI.
use bevy::prelude::*;
use std::sync::OnceLock;

const COUNT: usize = 48;
pub const GATE: usize = 35;
pub const RELAYS: [usize; 5] = [5, 11, 17, 23, 29];
const MAX_EDGES: usize = 72;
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
    walk: &'static [usize],
    pub order: [usize; COUNT],
    distance: [[f32; COUNT]; COUNT],
    next: [[u8; COUNT]; COUNT],
}

pub fn world(chapter: usize) -> &'static World {
    static MAPS: [OnceLock<World>; 3] = [const { OnceLock::new() }; 3];
    MAPS[chapter - 1].get_or_init(|| World::build(chapter))
}

// Coordinates in metres east and north. A walk visits all the sites, including
// the side rooms. Crossings join different parts of that walk in both directions.
struct Plan {
    sites: [(i16, i16); COUNT],
    walk: &'static [usize],
    crossings: &'static [(usize, usize)],
}

// The market grid links parallel avenues across several blocks.
#[rustfmt::skip]
const STREETS: Plan = Plan {
    sites: [
        (0, 0), (0, 85), (0, 186), (0, 301), (106, 301), (209, 301),
        (209, 186), (209, 85), (314, 85), (421, 85), (527, 85), (527, -23),
        (639, -23), (737, -23), (737, 85), (737, 186), (737, 301), (639, 301),
        (527, 301), (421, 301), (314, 301), (314, 412), (314, 528), (209, 528),
        (209, 644), (314, 644), (421, 644), (527, 644), (639, 644), (737, 644),
        (838, 644), (950, 644), (950, 528), (950, 412), (1061, 412), (1179, 412),
        (-97, 186), (-97, 301), (314, 186), (421, 186), (639, 85), (639, 186),
        (421, 412), (421, 528), (527, 528), (639, 528), (838, 528), (838, 412),
    ],
    walk: &[
        0, 1, 2, 36, 37, 3, 4, 5, 6, 7, 8, 38, 39, 9, 10, 11,
        12, 13, 14, 40, 41, 15, 16, 17, 18, 19, 20, 21, 42, 43, 22, 23,
        24, 25, 26, 27, 44, 45, 28, 29, 30, 31, 32, 46, 47, 33, 34, 35,
    ],
    crossings: &[
        (2, 3), (4, 6), (5, 20), (6, 38), (8, 9), (10, 40),
        (12, 40), (14, 15), (17, 41), (19, 39), (20, 38), (19, 42),
        (21, 22), (22, 25), (26, 43), (27, 28), (43, 44), (30, 46),
        (32, 33), (16, 47),
    ],
};

// Spillways split around reservoirs and rejoin on the other bank.
#[rustfmt::skip]
const RESERVOIR: Plan = Plan {
    sites: [
        (0, 0), (0, 85), (22, 179), (-14, 279), (33, 374), (124, 417),
        (219, 361), (270, 280), (354, 213), (439, 145), (479, 47), (570, 4),
        (665, 50), (681, 150), (642, 242), (643, 339), (700, 427), (783, 490),
        (890, 474), (953, 392), (957, 290), (1043, 232), (1093, 140), (1157, 73),
        (1260, 87), (1326, 180), (1302, 279), (1231, 358), (1235, 457), (1293, 537),
        (1403, 560), (1497, 507), (1551, 419), (1646, 380), (1739, 393), (1851, 435),
        (114, 204), (160, 286), (358, 76), (418, -20), (481, 279), (525, 386),
        (804, 256), (873, 152), (1150, 271), (1125, 391), (1437, 286), (1547, 251),
    ],
    walk: &[
        0, 1, 2, 36, 37, 3, 4, 5, 6, 7, 8, 9, 38, 39, 10, 11,
        12, 13, 14, 40, 41, 15, 16, 17, 18, 19, 20, 42, 43, 21, 22, 23,
        24, 25, 26, 44, 45, 27, 28, 29, 30, 31, 32, 46, 47, 33, 34, 35,
    ],
    crossings: &[
        (2, 3), (6, 37), (8, 38), (9, 10), (8, 40), (9, 40),
        (14, 15), (14, 42), (20, 21), (21, 44), (26, 27), (26, 46),
        (32, 33),
    ],
};

// Side chapels branch off the nave, with a return path through the cloisters.
#[rustfmt::skip]
const TRANSEPTS: Plan = Plan {
    sites: [
        (0, 0), (0, 85), (0, 172), (-73, 237), (-166, 263), (-240, 208),
        (0, 319), (0, 420), (76, 476), (166, 466), (239, 519), (333, 553),
        (326, 652), (232, 676), (136, 637), (50, 572), (-30, 639), (-142, 634),
        (-171, 723), (-94, 798), (-80, 900), (-163, 954), (-260, 968), (-349, 941),
        (-70, 1066), (16, 1121), (109, 1072), (184, 1121), (248, 1190), (349, 1169),
        (168, 1280), (128, 1371), (41, 1405), (-54, 1451), (-148, 1463), (-229, 1551),
        (-86, 132), (-166, 128), (144, 359), (244, 380), (-44, 497), (-165, 529),
        (-361, 1037), (-234, 1079), (107, 968), (195, 972), (30, 1243), (-37, 1304),
    ],
    walk: &[
        0, 1, 2, 36, 37, 5, 4, 3, 6, 7, 8, 9, 38, 39, 10, 11,
        12, 13, 14, 15, 40, 41, 16, 17, 18, 19, 20, 21, 22, 23, 42, 43,
        24, 25, 26, 44, 45, 27, 28, 29, 28, 30, 46, 47, 32, 31, 32, 33,
        34, 35,
    ],
    crossings: &[
        (2, 3), (7, 40), (9, 10), (17, 41), (15, 16),
        (21, 24), (26, 27), (30, 31),
    ],
};

// Radius-dependent anchor candidates. A bridge can be left via either end.
struct Contact {
    point: Vec2,
    anchors: [usize; 2],
}

impl World {
    fn build(chapter: usize) -> Self {
        let plan = [&STREETS, &RESERVOIR, &TRANSEPTS][chapter - 1];
        let mut order = [0; COUNT];
        let mut seen = 0u64;
        let mut edges = Vec::with_capacity(MAX_EDGES);
        let mut neighbors = [0u64; COUNT];
        let walk = plan.walk;
        for &i in walk {
            if seen & (1 << i) == 0 {
                order[seen.count_ones() as usize] = i;
                seen |= 1 << i;
            }
        }
        let spans = walk.windows(2).map(|pair| (pair[0], pair[1]));
        for (a, b) in spans.chain(plan.crossings.iter().copied()) {
            if neighbors[a] & (1 << b) != 0 {
                continue;
            }
            neighbors[a] |= 1 << b;
            neighbors[b] |= 1 << a;
            let variant = ((a * 17 + b * 11) % 7) as f32;
            let w = match chapter {
                1 if (plan.sites[a].0 == plan.sites[b].0) && a < 36 && b < 36 => 10.5,
                2 if a < 36 && b < 36 => 7.75 + variant * 0.65,
                3 if a >= 36 || b >= 36 => 4.75,
                _ => 5.25 + variant * 0.56,
            };
            edges.push(Edge { a, b, w });
        }
        assert!(edges.len() <= MAX_EDGES);
        let nodes = std::array::from_fn(|i| {
            let (east, north) = plan.sites[i];
            let r = match i {
                0 => 27.,
                GATE => 37.,
                _ if RELAYS.contains(&i) => 34.,
                _ if neighbors[i].count_ones() >= 3 => 32.,
                36.. => 20. + ((i * 7 + chapter * 3) % 10) as f32,
                _ => 17. + ((i * 11 + i / 3 + chapter * 5) % 14) as f32,
            };
            Node {
                p: vec2(east as f32, -(north as f32)),
                r,
            }
        });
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
            walk,
            order,
            distance,
            next,
        };
        debug_assert!(map.distance.iter().flatten().all(|d| d.is_finite()));
        debug_assert_eq!(map.main_route().last(), Some(&GATE));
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

    /// Face props toward the first approach along this district’s walk.
    pub fn inbound(&self, site: usize) -> usize {
        self.walk
            .windows(2)
            .find(|p| p[1] == site)
            .map_or(1, |p| p[0])
    }

    /// The objective arrows visit all five relays. A shortcut to the gate alone
    /// no longer covers the mission.
    pub fn main_route(&self) -> Vec<usize> {
        let mut result = vec![0];
        for goal in RELAYS.into_iter().chain([GATE]) {
            let from = *result.last().unwrap();
            result.extend(self.path(from, goal).into_iter().skip(1));
        }
        result
    }

    pub fn tour(&self) -> Vec<usize> {
        self.walk.to_vec()
    }

    // On a bridge the useful exit can be farther away than the nearest plaza.
    pub fn itinerary(&self, p: Vec2, goal: usize) -> (Vec<usize>, f32) {
        let [a, b] = self.contact(p, 0.).anchors;
        let cost = |i: usize| p.distance(self.nodes[i].p) + self.distance[i][goal];
        let start = if cost(a) <= cost(b) { a } else { b };
        (self.path(start, goal), cost(start))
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
        let mut hits = [(0., 0.); COUNT + MAX_EDGES];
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
            let mut unique = map.order;
            unique.sort_unstable();
            assert_eq!(unique, std::array::from_fn(|i| i));
            assert!(map.edges.len() > COUNT + 5);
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
            let route = map.main_route();
            assert!(route.contains(&7));
            assert!(distance(map, &map.path(0, GATE)) < distance(map, &route) * 0.85);
            for i in 1..COUNT {
                assert_eq!(map.path(map.inbound(i), i).len(), 2);
            }
            let tour = map.tour();
            assert_eq!(tour[0], 0);
            assert_eq!(*tour.last().unwrap(), GATE);
            assert!((0..COUNT).all(|i| tour.contains(&i)));
            let (direct, total) = (distance(map, &route), distance(map, &tour));
            assert!((3000.0..=4100.0).contains(&direct));
            assert!((5000.0..=5700.0).contains(&total));
            println!("Level {chapter}: {direct:.1}m main, {total:.1}m all rewards.");
        }
    }

    #[test]
    fn chart_respects_the_selected_exit_from_either_side_of_every_crossing() {
        for chapter in 1..=3 {
            let map = world(chapter);
            for e in &map.edges {
                let p = map.nodes[e.a].p.lerp(map.nodes[e.b].p, 0.5);
                for goal in [e.a, e.b] {
                    let (path, remaining) = map.itinerary(p, goal);
                    assert_eq!(path, [goal]);
                    assert!((remaining - p.distance(map.nodes[goal].p)).abs() < 0.01);
                }
            }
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
                for target in [0, GATE, 36 + k % 12] {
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
