//! The free-roaming approach to each chapter's original encounter.
use super::*;
pub use crate::atlas::{GATE, RELAYS};
use crate::atlas::{World, world};
pub const HOLD: f32 = 5.;
pub const HEIGHT: f32 = 4.9;
pub const LORE: [usize; 6] = [37, 39, 41, 43, 45, 47];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trial {
    Link,
    Ring,
    Tower,
    Locks,
    Circuit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    Arrival,
    Relay,
    Open,
    Cache,
    Log(usize),
    Return,
    Pin,
    Gate,
}

#[derive(Clone, Copy, Default)]
pub struct Survey {
    pub visited: u64,
    pub relays: u8,
    pub rewards: u16,
    pub contacts: u8,
    pub circuits: u8,
    pub hold: f32,
    pub marked: Option<usize>,
    pub notice: Option<(Notice, f32)>,
    pub checkpoint: usize,
    pub exit: bool,
    pub last: usize,
    pub chart: usize,
    scouts: u64,
    alerted: u64,
    approached: u64,
    grace: f32,
}
impl Survey {
    pub fn done(&self, i: usize) -> bool {
        if let Some(k) = RELAYS.iter().position(|n| *n == i) {
            return self.relays & (1 << k) != 0;
        }
        if i >= 36 {
            return self.rewards & (1 << (i - 36)) != 0;
        }
        self.visited & (1 << i) != 0
    }
    pub fn goal(&self) -> usize {
        self.marked
            .unwrap_or_else(|| RELAYS.into_iter().find(|&i| !self.done(i)).unwrap_or(GATE))
    }
    pub fn alert(&mut self, which: Notice, duration: f32) {
        self.notice = Some((which, duration));
    }
}
pub fn trial(chapter: usize, i: usize) -> Option<Trial> {
    use Trial::*;
    let k = RELAYS.iter().position(|n| *n == i)?;
    Some(
        match chapter {
            1 => [Link, Circuit, Tower, Locks, Ring],
            2 => [Tower, Ring, Link, Circuit, Locks],
            _ => [Locks, Tower, Ring, Link, Circuit],
        }[k],
    )
}
pub fn at(p: Vec2, h: f32) -> Vec3 {
    vec3(p.x, h, p.y)
}
pub fn platform(chapter: usize, i: usize) -> Vec3 {
    let n = &world(chapter).nodes[i];
    let a = i as f32 * 1.77;
    at(
        n.p + vec2(a.cos(), a.sin()) * (n.r * 0.49),
        if trial(chapter, i) == Some(Trial::Tower) {
            HEIGHT
        } else {
            3.4
        },
    )
}
pub fn console(chapter: usize, i: usize) -> Vec3 {
    if trial(chapter, i) == Some(Trial::Tower) {
        return platform(chapter, i) + Vec3::Y * 1.3;
    }
    at(world(chapter).nodes[i].p, 1.4)
}
pub fn satellite(chapter: usize, i: usize, k: usize) -> Vec3 {
    let map = world(chapter);
    let n = map.nodes[i];
    let into = (n.p - map.nodes[map.inbound(i)].p).normalize();
    let (across, along) = match chapter {
        1 => [(-0.62, -0.46), (-0.62, 0.51), (0.57, 0.51)],
        2 => [(0.34, -0.65), (-0.39, 0.02), (0.37, 0.66)],
        _ => [(-0.72, -0.12), (-0.12, 0.62), (0.67, 0.27)],
    }[k];
    let high = trial(chapter, i) == Some(Trial::Locks);
    at(
        n.p + (into * along + into.perp() * across) * n.r,
        if high { 2.55 + 0.87 * k as f32 } else { 0.04 },
    )
}

impl Game {
    pub fn outside(&self) -> bool {
        self.circuit.chapter > 3
    }
    pub fn region(&self) -> &'static World {
        world(self.wave)
    }
    pub fn depart(&mut self, resume: Option<Survey>) {
        self.circuit.chapter = self.wave + 3;
        self.enemies.clear();
        self.events.clear();
        self.drops.clear();
        self.bolts.clear();
        self.survey = resume.unwrap_or_default();
        self.survey.exit = false;
        self.survey.grace = 3.;
        let i = self.survey.checkpoint;
        self.pos = at(self.region().nodes[i].p, EYE);
        self.survey.last = i;
        self.survey.visited |= 1 << i;
        self.survey.alert(
            if i == 0 {
                Notice::Arrival
            } else {
                Notice::Return
            },
            4.,
        );
        self.immunity = 2.;
        if self.survey.marked == Some(i) {
            self.survey.marked = None;
        }
        let route = self.region().path(i, self.survey.goal());
        let first = route.get(1).copied().unwrap_or(i);
        let d = self.region().nodes[first].p - self.pos.xz();
        self.yaw = (-d.x).atan2(-d.y);
        self.pitch = 0.084;
    }
    pub fn field_target(&self, i: usize) -> Vec3 {
        if !self.survey.done(i)
            && matches!(trial(self.wave, i), Some(Trial::Locks | Trial::Circuit))
        {
            let mask = if trial(self.wave, i) == Some(Trial::Locks) {
                self.survey.contacts
            } else {
                self.survey.circuits
            };
            return (0..3)
                .filter(|&k| mask & (1 << k) == 0)
                .map(|k| satellite(self.wave, i, k))
                .min_by(|a, b| {
                    a.distance_squared(self.pos)
                        .total_cmp(&b.distance_squared(self.pos))
                })
                .unwrap_or(console(self.wave, i));
        }
        console(self.wave, i)
    }
    fn finish_relay(&mut self, i: usize) {
        self.survey.relays |= 1 << RELAYS.iter().position(|n| *n == i).unwrap();
        self.survey.checkpoint = i;
        self.score += 320;
        self.heal(38);
        self.neural.gain(0.32);
        self.immunity = self.immunity.max(1.);
        self.survey.alert(
            if self.survey.relays == 31 {
                Notice::Open
            } else {
                Notice::Relay
            },
            3.4,
        );
        self.events.push(EventFx::Field(Notice::Relay));
        if self.survey.relays == 31 {
            self.events.push(EventFx::Field(Notice::Open));
        }
    }
    pub(super) fn field_lock(&self, k: usize) -> Option<Vec3> {
        let i = self.survey.last;
        (trial(self.wave, i) == Some(Trial::Locks)
            && !self.survey.done(i)
            && self.survey.contacts & (1 << k) == 0)
            .then(|| satellite(self.wave, i, k))
    }
    pub(super) fn field_hit(&mut self, p: Vec3) {
        for k in 0..3 {
            if let Some(target) = self.field_lock(k)
                && target.distance(p) < mission::NODE_RADIUS + 0.08
            {
                self.events.push(EventFx::Shard(target));
                self.survey.contacts |= 1 << k;
                if self.survey.contacts == 7 {
                    self.finish_relay(self.survey.last);
                }
                break;
            }
        }
    }

    fn patrol_seed(&self, i: usize) -> u32 {
        let key = self.mission.variant ^ (self.wave * 48 + i) as u32;
        let mixed = key.wrapping_mul(0x9e37_79b9);
        mixed ^ (mixed >> 16)
    }

    fn send_scout(&mut self, kind: Kind, p: Vec2, rank: usize, seed: u32) {
        use Kind::*;
        self.manifest(kind, at(p, if kind == Wraith { 3.6 } else { 0. }));
        let e = self.enemies.last_mut().unwrap();
        e.forming = 0.86 + 0.18 * rank as f32;
        e.recovery = match kind {
            Widow => 0.65,
            Ice => 0.41,
            _ => 0.85,
        } + 0.15 * rank as f32;
        if kind == Wraith && seed & 1 != 0 {
            e.salvo = 1;
        }
    }

    // Read the bridge underfoot, including the reverse direction on a loop.
    // Each destination gets one advance party, shared by all its entrances.
    fn intercept(&mut self, budget: usize) -> bool {
        use Kind::*;
        let map = self.region();
        let last = self.survey.last;
        let origin = map.nodes[last];
        let offset = self.pos.xz() - origin.p;
        if offset.length_squared() < (origin.r + 5.).powi(2) {
            return false;
        }
        for edge in &map.edges {
            let i = if edge.a == last {
                edge.b
            } else if edge.b == last {
                edge.a
            } else {
                continue;
            };
            if i == 0 || i == GATE || LORE.contains(&i) || self.survey.scouts & (1 << i) != 0 {
                continue;
            }
            let n = map.nodes[i];
            let span = n.p - origin.p;
            let length = span.length();
            let dir = span / length;
            let along = offset.dot(dir);
            let seed = self.patrol_seed(i);
            let ahead = 16. + ((seed >> 8) % 8) as f32;
            if along < origin.r + 5.
                || along + ahead + 6. > length - n.r
                || offset.perp_dot(dir).abs() > edge.w
                || self.trail.velocity.xz().dot(dir) < 0.
            {
                continue;
            }
            let relay = RELAYS.contains(&i);
            let long = length - origin.r - n.r > 75.;
            let split = relay || long || seed.is_multiple_of(5);
            // On return journeys, spend an unused scouting party only after a lull.
            if self.survey.alerted & (1 << i) != 0 {
                if !self.enemies.is_empty() || self.survey.grace > -12. {
                    return false;
                }
            } else if !split && i != 1 && seed & 6 != 2 {
                return false;
            }
            let lead = match (self.wave, seed % 3) {
                (2, _) if i == 1 => Wraith,
                (3, _) if i == 1 => Widow,
                (1, _) | (_, 0) => Ice,
                (2, _) => Wraith,
                _ => Widow,
            };
            let side = dir.perp() * edge.w * if seed & 1 == 0 { 0.51 } else { -0.51 };
            let front = origin.p + dir * (along + ahead);
            self.send_scout(lead, front + side, 0, seed);
            if budget > 1 && (!split || relay && seed & 4 != 0) {
                let partner = if lead == Ice { Wraith } else { Ice };
                self.send_scout(partner, front + dir * 5. - side, 1, seed);
            }
            self.survey.scouts |= 1 << i;
            if !split || i == 1 {
                self.survey.alerted |= 1 << i;
            }
            self.survey.grace = if split { 3.1 } else { 5.1 };
            return true;
        }
        false
    }

    fn patrol(&mut self, i: usize) {
        use Kind::*;
        if self.survey.grace > 0. || self.hp < 25 || !self.mission.director.allow() {
            return;
        }
        let limit = if self.hp < 42 {
            1
        } else if self.hp < 65 || self.mission.director.pressure > 0.6 {
            3
        } else {
            5
        };
        let budget = usize::saturating_sub(limit, self.enemies.len());
        if budget == 0 || self.intercept(budget) {
            return;
        }
        if i == 0 || i == GATE || LORE.contains(&i) || self.survey.alerted & (1 << i) != 0 {
            return;
        }
        let n = self.region().nodes[i];
        let seed = self.patrol_seed(i);
        let reserve = self.survey.scouts & (1 << i) != 0;
        let range = if reserve { 2. } else { 5. + (seed % 19) as f32 };
        let approach = n.p - self.pos.xz();
        if approach.length_squared() > (n.r + range).powi(2)
            || !sightline(self.circuit.layout(), self.pos.xz(), n.p)
        {
            return;
        }
        let key = RELAYS.contains(&i);
        let pack: &[Kind] = match (self.wave, seed % 7) {
            (1, _) if key && i > 5 => &[Ice, Wraith, Ice, Widow],
            (2, _) if key && i > 5 => &[Wraith, Ice, Widow, Wraith],
            (3, _) if key && i > 5 => &[Widow, Wraith, Ice, Widow],
            (_, 0) => &[Ice, Wraith, Ice],
            (_, 1) => &[Widow, Ice],
            (_, 2) => &[Wraith, Widow],
            (1, 3 | 4) => &[Ice, Ice, Widow],
            (2, 3 | 4) => &[Wraith, Ice, Wraith],
            (3, 3 | 4) => &[Widow, Wraith, Ice],
            (_, 5) => &[Ice, Wraith],
            _ if key => &[Ice, Widow, Wraith],
            _ => &[Widow],
        };
        let outward = approach.normalize_or(Vec2::Y);
        let mirror = if seed & 8 == 0 { 1. } else { -1. };
        let angles = match (seed >> 4) % 3 {
            0 => [2.65, -1.85, 0.34, 1.57],
            1 => [-2.18, 2.43, -0.74, 0.72],
            _ => [-1.01, 1.62, 2.73, -2.35],
        };
        for (k, &kind) in pack.iter().take(budget).enumerate() {
            let dir = outward.rotate(Vec2::from_angle(mirror * angles[k]));
            let reach = match kind {
                Widow => 0.82,
                Ice => 0.72,
                _ => 0.62,
            };
            let offset = dir * n.r * reach;
            let spawn = if (approach + offset).length_squared() < 100. {
                n.p - offset
            } else {
                n.p + offset
            };
            self.send_scout(kind, spawn, k, seed);
        }
        self.survey.alerted |= 1 << i;
        self.survey.grace = 4. + (seed % 4) as f32 * 0.62;
    }

    pub(super) fn explore_tick(&mut self, dt: f32, interact: bool) {
        let field = &mut self.survey;
        if let Some((_, t)) = &mut field.notice {
            *t -= dt;
            if *t <= 0. {
                field.notice = None;
            }
        }
        field.grace -= dt;
        self.enemies
            .retain(|e| e.pos.xz().distance_squared(self.pos.xz()) < 125. * 125.);
        self.drops
            .retain(|d| d.pos.xz().distance_squared(self.pos.xz()) < 155. * 155.);
        let i = self.region().nearest(self.pos.xz());
        let n = &self.region().nodes[i];
        let d = self.pos.xz().distance(n.p);
        if d < n.r + 3. {
            self.survey.visited |= 1 << i;
            self.survey.last = i;
        }
        self.patrol(i);
        let done = self.survey.done(i);
        if self.survey.marked == Some(i) && d < 4. && (done || (!RELAYS.contains(&i) && i < 35)) {
            self.survey.marked = None;
        }
        if d < 39.
            && (RELAYS.contains(&i) || i >= GATE)
            && !done
            && self.survey.approached & (1 << i) == 0
        {
            self.survey.approached |= 1 << i;
            self.events.push(EventFx::Field(Notice::Pin));
        }
        if d > n.r + 2. {
            return;
        }
        if i == GATE && d < 5. && interact {
            if self.survey.relays == 31 {
                self.survey.exit = true;
            } else {
                self.survey.marked = None;
                self.survey.alert(Notice::Gate, 2.8);
            }
        }
        if done {
            return;
        }
        if i >= 36 && d < 3.6 && (i.is_multiple_of(2) || interact) {
            let msg = if i.is_multiple_of(2) {
                Notice::Cache
            } else {
                Notice::Log(LORE.iter().position(|n| *n == i).unwrap())
            };
            if matches!(msg, Notice::Log(_)) {
                self.survey.grace = 8.;
            }
            self.survey.rewards |= 1 << (i - 36);
            self.survey
                .alert(msg, if i.is_multiple_of(2) { 3. } else { 8. });
            self.score += 180;
            self.heal(24);
            self.neural.gain(0.24);
            self.events.push(EventFx::Field(msg));
        }
        if let Some(mode) = trial(self.wave, i) {
            match mode {
                Trial::Link | Trial::Tower => {
                    if interact && self.pos.distance(console(self.wave, i)) < 3.1 {
                        self.finish_relay(i);
                    }
                }
                Trial::Ring => {
                    if d < 5.4 && self.pos.y < 3. {
                        self.survey.hold += dt;
                        if self.survey.hold >= HOLD {
                            self.finish_relay(i);
                        }
                    }
                }
                Trial::Circuit => {
                    for k in 0..3 {
                        if self.survey.circuits & (1 << k) == 0
                            && self.pos.xz().distance(satellite(self.wave, i, k).xz()) < 2.45
                            && self.pos.y < 3.
                        {
                            self.survey.circuits |= 1 << k;
                            self.events.push(EventFx::Chime);
                        }
                    }
                    if self.survey.circuits == 7 {
                        self.finish_relay(i);
                    }
                }
                Trial::Locks => {}
            }
        }
        if self.survey.marked == Some(i) && self.survey.done(i) {
            self.survey.marked = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_chapter_has_a_distinct_opening_after_the_safe_arrival() {
        for (wave, kind) in [(1, Kind::Ice), (2, Kind::Wraith), (3, Kind::Widow)] {
            for seed in [0, 1, 314, u32::MAX] {
                let mut g = Game::level(wave);
                g.mission.variant = seed;
                g.depart(None);
                for _ in 0..180 {
                    g.step(
                        InputFrame {
                            movement: Vec2::Y,
                            ..default()
                        },
                        1. / 60.,
                    );
                }
                assert!(g.enemies.is_empty());
                for _ in 0..120 {
                    g.step(
                        InputFrame {
                            movement: Vec2::Y,
                            ..default()
                        },
                        1. / 60.,
                    );
                    if !g.enemies.is_empty() {
                        break;
                    }
                }
                assert_eq!(g.enemies.first().map(|e| e.kind), Some(kind));
            }
        }
    }

    #[test]
    fn suppression_defers_contact_and_retries_preserve_spent_groups() {
        let mut g = Game::new();
        g.depart(None);
        g.pos = console(1, 5);
        g.explore_tick(0.1, false);
        assert!(g.enemies.is_empty());
        g.survey.grace = 0.;
        g.mission.director.phase = director::Phase::Rest;
        g.explore_tick(0.1, false);
        g.mission.director.phase = director::Phase::Build;
        g.hp = 20;
        g.explore_tick(0.1, false);
        assert!(g.enemies.is_empty());
        assert_eq!(g.survey.alerted, 0);
        g.hp = 36;
        g.explore_tick(0.1, true);
        assert_eq!(g.enemies.len(), 1);
        assert!(g.survey.done(5));
        g.depart(Some(g.survey));
        g.explore_tick(9., false);
        assert!(g.enemies.is_empty());
        assert_eq!(g.survey.alerted, 1 << 5);
    }

    #[test]
    fn journal_lets_the_player_read_before_another_fight() {
        let mut g = Game::level(2);
        g.depart(None);
        g.pos = console(2, 37);
        g.explore_tick(5., true);
        assert!(g.survey.done(37));
        g.pos = console(2, 36);
        g.explore_tick(7.9, false);
        assert!(g.enemies.is_empty());
        g.explore_tick(0.2, false);
        assert!(!g.enemies.is_empty());
    }

    #[test]
    fn patrols_are_spaced_on_the_deck_and_finite_on_all_routes() {
        for chapter in 1..=3 {
            let mut g = Game::level(chapter);
            g.depart(None);
            let w = g.region();
            let mut total = 0;
            for edge in w.tour().windows(2) {
                let a = w.nodes[edge[0]].p;
                let b = w.nodes[edge[1]].p;
                let ticks = (a.distance(b) / 1.72).ceil() as usize;
                for k in 1..=ticks {
                    g.pos = at(a.lerp(b, k as f32 / ticks as f32), EYE);
                    g.explore_tick(0.2, false);
                    for enemy in g.enemies.drain(..) {
                        let mut on_deck = enemy.pos;
                        w.constrain(&mut on_deck, enemy.radius());
                        assert!(enemy.pos.distance(on_deck) < 0.01);
                        assert!(enemy.pos.xz().distance(g.pos.xz()) >= 9.99);
                        total += 1;
                    }
                }
            }
            assert!(g.survey.scouts.count_ones() >= 6);
            assert!(total >= 70, "chapter {chapter} spawned {total}");
            // At most two groups can ever spend a destination's budget.
            assert!(
                total <= 2 * g.survey.scouts.count_ones() + 3 * g.survey.alerted.count_ones() + 4
            );
            assert!(
                LORE.into_iter()
                    .all(|i| (g.survey.scouts | g.survey.alerted) & (1 << i) == 0)
            );
        }
    }
}
