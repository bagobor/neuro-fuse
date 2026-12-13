//! Level geometry and one-shot interactions shared by the player and enemies.
use bevy::prelude::*;

pub const SWITCHES: [Vec2; 2] = [vec2(-37., 0.), vec2(37., 0.)];
pub const GATES: [Vec2; 4] = [
    vec2(-14., 11.),
    vec2(14., 11.),
    vec2(-31., 5.),
    vec2(31., 5.),
];
pub const PADS: [Vec2; 2] = [vec2(-3.7, 2.), vec2(3.7, 2.)];

const ARENA: f32 = 18.;
const HALL: f32 = 3.;
const ROOM: f32 = 27.;
const END: f32 = 40.;
const EYE: f32 = 1.65;

#[derive(Default, Debug)]
pub struct Circuit {
    pub open: [bool; 2],
    pub chapter: usize,
    pub variant: u32,
    visited: [bool; 2],
    cooldown: f32,
    on_pad: bool,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Action {
    Launch,
    Warp,
    Switch(usize),
    Ghost(usize),
}

impl Circuit {
    pub fn keys(&self) -> [Vec2; 2] {
        if self.chapter != 1 {
            return SWITCHES;
        }
        let pod = (self.variant & 3) as f32;
        let east = if self.variant & 4 == 0 { 0. } else { 4.3 };
        [vec2(-29. - 2.29 * pod, -5.), vec2(37., east)]
    }

    pub fn pads(&self) -> [Vec2; 2] {
        match self.chapter {
            2 => [vec2(-9., -1.6), vec2(8., -4.)],
            3 => [vec2(-6., 1.), vec2(6., 1.)],
            _ => PADS,
        }
    }

    pub fn complete(&self) -> bool {
        self.open == [true, true]
    }

    pub fn step(
        &mut self,
        pos: &mut Vec3,
        yaw: &mut f32,
        interact: bool,
        dt: f32,
    ) -> Option<Action> {
        if self.chapter > 3 {
            return None;
        }
        self.cooldown = (self.cooldown - dt).max(0.);
        let p = pos.xz();
        let side = usize::from(p.x > 0.);
        let near_pad = self.pads()[side].distance(p) < 1.32;
        let launch = near_pad && !self.on_pad && pos.y < EYE + 0.3;
        self.on_pad = launch || (near_pad && self.on_pad);
        if launch {
            return Some(Action::Launch);
        }
        if self.chapter >= 2 {
            return None;
        }

        let in_room = p.x.abs() >= ROOM;
        let source = side + if in_room { 2 } else { 0 };
        if self.cooldown == 0.
            && (self.open[side] || (self.chapter == 0 && !in_room))
            && pos.y < EYE + 1.2
            && GATES[source].distance(p) < 1.15
        {
            // Land outside the receiving ring and face the next objective.
            let landing = GATES[source ^ 2] - Vec2::Y * 1.75;
            let aim = if in_room {
                Vec2::ZERO
            } else {
                self.keys()[side]
            } - landing;
            *pos = vec3(landing.x, EYE, landing.y);
            *yaw = (-aim.x).atan2(-aim.y);
            self.cooldown = 0.65;
            return Some(Action::Warp);
        }

        if in_room {
            let console = self.keys()[side];
            let range = if self.chapter == 1 { 2.55 } else { 2.8 };
            if interact
                && !self.open[side]
                && pos.distance(vec3(console.x, EYE, console.y)) <= range
            {
                self.open[side] = true;
                self.visited[side] = true;
                return Some(Action::Switch(side));
            }
            if !self.visited[side] {
                self.visited[side] = true;
                return Some(Action::Ghost(side));
            }
        }
        None
    }
}

/// A map signature fits in the AI context, so every query sees the same walls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub level: usize,
    pub variant: u32,
}

impl From<usize> for Layout {
    fn from(level: usize) -> Self {
        Self { level, variant: 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gallery {
    Dynamo,
    Chapel,
    Cryostat,
}

/// A gallery links the two aisles at the near or far end of the divider.
#[derive(Clone, Copy, Debug)]
pub struct Branch {
    pub room: Gallery,
    pub turn: f32,
    pub end: f32,
}
impl Branch {
    pub fn center(self) -> f32 {
        (self.turn + self.end) * 0.5
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Wing {
    pub sign: f32,
    pub inner: f32,
    pub outer: f32,
    pub branches: [Option<Branch>; 2],
}

impl Wing {
    pub fn bounds(self) -> (f32, f32) {
        self.branches
            .into_iter()
            .flatten()
            .fold((-HALL, HALL), |(lo, hi), b| (lo.min(b.end), hi.max(b.end)))
    }

    fn nodes(self) -> [Vec2; 8] {
        let entry = (ARENA + self.inner) * 0.5;
        let exit = (ROOM + self.outer) * 0.5;
        let [a, b] = self.branches.map(|b| b.map_or(0., Branch::center));
        [
            vec2(16.6, 0.),
            vec2(entry, 0.),
            vec2(exit, 0.),
            vec2(28.4, 0.),
            vec2(entry, a),
            vec2(exit, a),
            vec2(entry, b),
            vec2(exit, b),
        ]
        .map(|p| vec2(self.sign * p.x, p.y))
    }

    fn zones(self, r: f32) -> [Rect; 7] {
        let rect = |x1: f32, z1: f32, x2: f32, z2: f32| {
            let (x1, x2) = if self.sign < 0. { (-x2, -x1) } else { (x1, x2) };
            Rect::new(x1 + r, z1 + r, x2 - r, z2 - r)
        };
        let (lo, hi) = self.bounds();
        let room = rect(ROOM, -6.5, END, 8.);
        let mut zones = [
            room,
            rect(15., -HALL, self.inner, HALL),
            rect(self.outer, -HALL, 30., HALL),
            rect(ARENA, lo, self.inner, hi),
            rect(self.outer, lo, ROOM, hi),
            room,
            room,
        ];
        for (i, branch) in self.branches.into_iter().enumerate() {
            if let Some(b) = branch {
                zones[i + 5] = rect(ARENA, b.turn.min(b.end), ROOM, b.turn.max(b.end));
            }
        }
        zones
    }
}

impl Circuit {
    pub fn layout(&self) -> Layout {
        Layout {
            level: self.chapter,
            variant: self.variant,
        }
    }

    /// Centerline of the primary corridor, ordered from the arena to the key room.
    pub fn path(&self, side: usize) -> Vec<Vec2> {
        let wing = self.layout().wing(side);
        let p = wing.nodes();
        if wing.branches[0].is_none() {
            vec![p[3]]
        } else {
            vec![p[1], p[4], p[5], p[2], p[3]]
        }
    }
}

impl Layout {
    pub fn wing(self, side: usize) -> Wing {
        let sign = if side == 0 { -1. } else { 1. };
        if self.variant == 0 || self.level != 1 {
            // The two long overlapping strips form the original direct corridor.
            return Wing {
                sign,
                inner: 25.,
                outer: 20.,
                branches: [None, None],
            };
        }
        let mut hash = self
            .variant
            .wrapping_add(0x9e37_79b9u32.wrapping_mul(side as u32 + 1));
        hash = (hash ^ (hash >> 16)).wrapping_mul(0x7feb_352d);
        hash = (hash ^ (hash >> 15)).wrapping_mul(0x846c_a68b);
        hash ^= hash >> 16;
        let direction = if hash & 1 == 0 { -1. } else { 1. };
        let offset = (hash.rotate_right(8) % 3) as f32 * 0.32 - 0.32;
        let branch = |d: f32, bits: u32| {
            let room = match bits % 3 {
                0 => Gallery::Dynamo,
                1 => Gallery::Chapel,
                _ => Gallery::Cryostat,
            };
            let turn = 4. + ((bits >> 3) % 4) as f32 * 1.58;
            let depth = match room {
                Gallery::Dynamo => 5.4,
                Gallery::Chapel => 7.6,
                Gallery::Cryostat => 6.5,
            };
            Branch {
                room,
                turn: d * turn,
                end: d * (turn + depth),
            }
        };
        Wing {
            sign,
            inner: 21.65 + offset,
            outer: 23.35 + offset,
            branches: [
                Some(branch(direction, hash >> 10)),
                (hash & 2 != 0).then(|| branch(-direction, hash >> 20)),
            ],
        }
    }

    fn zones(self, r: f32) -> [Rect; 15] {
        let edge = ARENA - r;
        let mut all = [Rect::new(-edge, -edge, edge, edge); 15];
        if self.level <= 1 {
            for side in 0..2 {
                let start = 1 + side * 7;
                all[start..start + 7].copy_from_slice(&self.wing(side).zones(r));
            }
        }
        all
    }

    pub fn constrain(self, pos: &mut Vec3, r: f32) {
        if self.level > 3 {
            return crate::atlas::world(self.level - 3).constrain(pos, r);
        }
        if pos.x.abs().max(pos.z.abs()) <= ARENA - r {
            return;
        }
        let q = nearest(pos.xz(), &self.zones(r));
        pos.x = q.x;
        pos.z = q.y;
    }

    /// Parameter t where the ray p + d*t leaves the union of walkable rooms.
    pub fn wall(self, p: Vec2, d: Vec2) -> f32 {
        if self.level > 3 {
            return crate::atlas::world(self.level - 3).wall(p, d);
        }
        reach(p, d, &self.zones(0.))
    }

    pub fn route(self, p: Vec2, target: Vec2, r: f32) -> Vec2 {
        if self.level > 3 {
            return crate::atlas::world(self.level - 3).route(p, target, r);
        }
        let edge = ARENA - r;
        let in_arena = |q: Vec2| q.abs().max_element() <= edge;
        if in_arena(p) && in_arena(target) {
            return target;
        }
        let zones = self.zones(r);
        let mut goal = nearest(target, &zones);
        let clear = |a, b| reach(a, b - a, &zones) >= 1. - 1e-5;
        let sign = if in_arena(p) {
            goal.x.signum()
        } else {
            p.x.signum()
        };
        let wing = self.wing(usize::from(sign > 0.));
        let nodes = wing.nodes();
        // Leave via the door first. A pillar in the arena could divert a
        // pursuer toward a corner that is only reachable past the divider.
        if !in_arena(p) && goal.x * sign <= edge {
            goal = nodes[0];
        }
        if clear(p, goal) {
            return goal;
        }
        let count = if wing.branches[0].is_none() {
            4
        } else if wing.branches[1].is_some() {
            8
        } else {
            6
        };
        let mut cost = [f32::INFINITY; 8];
        for i in 0..count {
            if clear(nodes[i], goal) {
                cost[i] = nodes[i].distance(goal);
            }
        }
        // Relax the two possible loops. The centerline edges always clear the
        // wall by at least 1.6m, including in the narrowest gallery.
        let edges = [
            (1, 2),
            (0, 1),
            (2, 3),
            (1, 4),
            (4, 5),
            (5, 2),
            (1, 6),
            (6, 7),
            (7, 2),
        ];
        for _ in 0..count {
            let mut changed = false;
            for (a, b) in edges {
                if a >= count || b >= count || (count > 4 && (a, b) == (1, 2)) {
                    continue;
                }
                let len = nodes[a].distance(nodes[b]);
                if cost[a] + len < cost[b] {
                    cost[b] = cost[a] + len;
                    changed = true;
                }
                if cost[b] + len < cost[a] {
                    cost[a] = cost[b] + len;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut best = f32::INFINITY;
        let mut remaining = f32::INFINITY;
        let mut aim = goal;
        for i in 0..count {
            let total = p.distance(nodes[i]) + cost[i];
            if (total < best - 0.001 || (total <= best + 0.001 && cost[i] < remaining))
                && clear(p, nodes[i])
            {
                best = total;
                remaining = cost[i];
                aim = nodes[i];
            }
        }
        aim
    }
}

fn nearest(p: Vec2, zones: &[Rect; 15]) -> Vec2 {
    let mut best = Vec2::ZERO;
    let mut distance = f32::INFINITY;
    for rect in zones {
        let q = p.clamp(rect.min, rect.max);
        let d = p.distance_squared(q);
        if d == 0. {
            return p;
        }
        if d < distance {
            distance = d;
            best = q;
        }
    }
    best
}

// Merge ray intervals connected to the origin. A ray can pass through an open
// doorway, but stops at the first solid wall even if it re-enters a room later.
fn reach(p: Vec2, d: Vec2, zones: &[Rect; 15]) -> f32 {
    if d == Vec2::ZERO {
        return f32::INFINITY;
    }
    let mut intervals = [(0., 0.); 15];
    let mut n = 0;
    'zone: for room in zones {
        let mut enter = 0_f32;
        let mut exit = f32::INFINITY;
        for i in 0..2 {
            if d[i] == 0. {
                if p[i] < room.min[i] || p[i] > room.max[i] {
                    continue 'zone;
                }
            } else {
                let a = (room.min[i] - p[i]) / d[i];
                let b = (room.max[i] - p[i]) / d[i];
                enter = enter.max(a.min(b));
                exit = exit.min(a.max(b));
                if exit < enter {
                    continue 'zone;
                }
            }
        }
        intervals[n] = (enter, exit);
        n += 1;
    }
    intervals[..n].sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut far = 0_f32;
    for &(enter, exit) in &intervals[..n] {
        if enter > far {
            break;
        }
        far = far.max(exit);
    }
    far
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stand(p: Vec2) -> Vec3 {
        vec3(p.x, EYE, p.y)
    }

    #[test]
    fn ray_crosses_doors_but_cannot_skip_a_gap_between_rooms() {
        assert_eq!(Layout::from(1).wall(Vec2::ZERO, Vec2::ZERO), f32::INFINITY);
        assert_eq!(Layout::from(1).wall(vec2(-37., 0.), Vec2::X), 77.);
        assert_eq!(Layout::from(1).wall(vec2(0., 5.), vec2(2., 0.)), 9.);
        assert_eq!(Layout::from(1).wall(vec2(31., 4.), -Vec2::X), 4.);
        assert_eq!(Layout::from(1).wall(vec2(-32., 0.), -Vec2::Y), 6.5);
        assert_eq!(Layout::from(1).wall(vec2(16., 0.), vec2(10., 5.)), 0.6);
    }

    #[test]
    fn pursuers_reach_both_rooms_and_return() {
        let sites = [
            vec2(14., 14.),
            vec2(-16., -9.),
            vec2(0., 0.),
            vec2(-39., 7.),
            vec2(38., -5.5),
            vec2(23., 2.),
            vec2(-23., -2.),
        ];
        for radius in [0.4, 0.86] {
            for start in sites {
                for target in sites {
                    let mut p = stand(start);
                    for _ in 0..860 {
                        let delta = (Layout::from(1).route(p.xz(), target, radius) - p.xz())
                            .clamp_length_max(0.1);
                        p.x += delta.x;
                        Layout::from(1).constrain(&mut p, radius);
                        p.z += delta.y;
                        Layout::from(1).constrain(&mut p, radius);
                        if p.xz().distance(target) < 0.1 {
                            break;
                        }
                    }
                    assert!(
                        p.xz().distance(target) < 0.1,
                        "{start} to {target} stuck at {p}"
                    );
                    assert_eq!(p.y, EYE);
                }
            }
        }
    }

    #[test]
    fn generated_rooms_block_the_direct_ray_and_connect_to_the_key() {
        let mut unique = Vec::new();
        for variant in 1..=64 {
            let c = Circuit {
                chapter: 1,
                variant,
                ..default()
            };
            let map = c.layout();
            for side in 0..2 {
                let wing = map.wing(side);
                let path = c.path(side);
                if !unique.contains(&path) {
                    unique.push(path.clone());
                }
                let d = vec2(wing.sign, 0.);
                assert!((map.wall(Vec2::ZERO, d) - wing.inner).abs() < 1e-4);
                let mut start = Vec2::ZERO;
                for point in path.into_iter().chain([c.keys()[side], GATES[side + 2]]) {
                    assert!(
                        reach(start, point - start, &map.zones(0.4)) >= 0.99999,
                        "{variant} {start} to {point}"
                    );
                    start = point;
                }
                for room in wing.branches.into_iter().flatten() {
                    let a = vec2(wing.sign * 19.8, room.center());
                    let b = vec2(wing.sign * 25.2, room.center());
                    assert!(map.wall(a, b - a) >= 1.);
                }
            }
            let ticket = vec2(-31.4, 2.4);
            assert_eq!(nearest(ticket, &map.zones(0.4)), ticket);
        }
        assert!(unique.len() > 32);
    }

    #[test]
    fn creatures_chase_both_ways_through_seeded_loops() {
        for variant in 1..=12 {
            let c = Circuit {
                chapter: 1,
                variant,
                ..default()
            };
            let map = c.layout();
            let mut sites = vec![vec2(-14., 15.), vec2(12., -15.), c.keys()[0], c.keys()[1]];
            for side in 0..2 {
                for b in map.wing(side).branches.into_iter().flatten() {
                    sites.push(vec2(map.wing(side).sign * 22.5, b.center()));
                }
            }
            for (i, &start) in sites.iter().enumerate() {
                for (j, &end) in sites.iter().enumerate() {
                    if i == j {
                        continue;
                    }
                    let r = if (i + j) % 2 == 0 { 0.5 } else { 0.86 };
                    let mut p = stand(start);
                    for _ in 0..800 {
                        let delta = (map.route(p.xz(), end, r) - p.xz()).clamp_length_max(0.165);
                        p.x += delta.x;
                        map.constrain(&mut p, r);
                        p.z += delta.y;
                        map.constrain(&mut p, r);
                        if p.xz().distance(end) < 0.2 {
                            break;
                        }
                    }
                    assert!(
                        p.xz().distance(end) < 0.2,
                        "variant {variant}, {start} to {end} via {p}"
                    );
                }
            }
        }
    }

    #[test]
    fn both_switches_unlock_independent_return_gates() {
        let mut circuit = Circuit::default();
        let mut yaw = 0.;
        for side in 0..2 {
            let mut pos = stand(GATES[side]);
            assert_eq!(
                circuit.step(&mut pos, &mut yaw, false, 1.),
                Some(Action::Warp)
            );
            assert!(pos.x.abs() > ROOM);
            let facing = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
            let target = (SWITCHES[side] - pos.xz()).normalize();
            assert!(facing.xz().dot(target) > 0.999);
            assert_eq!(
                circuit.step(&mut pos, &mut yaw, false, 0.02),
                Some(Action::Ghost(side))
            );
            pos = stand(GATES[side + 2]);
            assert_eq!(circuit.step(&mut pos, &mut yaw, false, 1.), None);
            assert!(pos.x.abs() > ROOM);
            pos = stand(SWITCHES[side]);
            assert_eq!(circuit.step(&mut pos, &mut yaw, false, 0.02), None);
            assert_eq!(
                circuit.step(&mut pos, &mut yaw, true, 0.02),
                Some(Action::Switch(side))
            );
            assert_eq!(circuit.step(&mut pos, &mut yaw, true, 0.02), None);
            assert_eq!(circuit.complete(), side == 1);
            pos = stand(GATES[side + 2]);
            assert_eq!(
                circuit.step(&mut pos, &mut yaw, false, 0.02),
                Some(Action::Warp)
            );
            assert!(pos.x.abs() < ARENA);
            pos = stand(GATES[side]);
            assert_eq!(circuit.step(&mut pos, &mut yaw, false, 0.02), None);
        }
    }

    #[test]
    fn ward_keys_move_and_each_gate_opens_only_after_searching_its_wing() {
        let mut placements = Vec::new();
        for variant in 0..8 {
            let mut circuit = Circuit {
                chapter: 1,
                variant,
                ..default()
            };
            let mut yaw = 0.;
            let keys = circuit.keys();
            assert!(!placements.contains(&keys));
            placements.push(keys);
            for (side, key) in keys.into_iter().enumerate() {
                assert_eq!(nearest(key, &circuit.layout().zones(0.4)), key);
                let mut step =
                    |p: Vec2, interact| circuit.step(&mut stand(p), &mut yaw, interact, 1.);
                assert_eq!(step(GATES[side], false), None);
                assert_eq!(
                    step(vec2(key.x.signum() * ROOM, 0.), false),
                    Some(Action::Ghost(side))
                );
                assert_eq!(step(GATES[side + 2], false), None);
                assert_eq!(step(key - Vec2::X * key.x.signum() * 2.6, true), None);
                assert_eq!(step(key, false), None);
                assert_eq!(step(key, true), Some(Action::Switch(side)));
                assert_eq!(step(key, true), None);
                assert_eq!(step(GATES[side + 2], false), Some(Action::Warp));
                assert_eq!(step(GATES[side], false), Some(Action::Warp));
                assert_eq!(circuit.complete(), side == 1);
            }
        }
    }

    #[test]
    fn later_chapters_keep_only_their_own_launch_pads() {
        for chapter in [2, 3] {
            let mut circuit = Circuit {
                chapter,
                open: [true; 2],
                ..default()
            };
            let mut yaw = 0.;
            for point in GATES.into_iter().chain(SWITCHES).chain(PADS) {
                assert_eq!(circuit.step(&mut stand(point), &mut yaw, true, 1.), None);
            }
            for pad in circuit.pads() {
                assert_eq!(
                    circuit.step(&mut stand(pad), &mut yaw, false, 0.01),
                    Some(Action::Launch)
                );
                circuit.step(&mut stand(Vec2::ZERO), &mut yaw, false, 1.);
            }
        }
    }

    #[test]
    fn pads_rearm_only_after_moving_away() {
        let mut circuit = Circuit::default();
        let mut yaw = 0.;
        for pad in PADS {
            let mut p = stand(pad);
            assert_eq!(
                circuit.step(&mut p, &mut yaw, false, 0.01),
                Some(Action::Launch)
            );
            p.y += 5.;
            assert_eq!(circuit.step(&mut p, &mut yaw, false, 0.4), None);
            p.y = EYE;
            assert_eq!(circuit.step(&mut p, &mut yaw, false, 1.2), None);
            p.z += 2.;
            assert_eq!(circuit.step(&mut p, &mut yaw, false, 0.01), None);
            p.z -= 2.;
            assert_eq!(
                circuit.step(&mut p, &mut yaw, false, 0.01),
                Some(Action::Launch)
            );
            p.z += 2.;
            circuit.step(&mut p, &mut yaw, false, 0.01);
        }
    }
}
