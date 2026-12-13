//! The free-roaming approach to each chapter's original encounter.
use super::*;
use crate::atlas::{World, world};
pub const RELAYS: [usize; 5] = [5, 11, 17, 23, 29];
pub const GATE: usize = 35;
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
    let n = &world(chapter).nodes[i];
    let a = std::f32::consts::TAU * k as f32 / 3. + 0.27;
    let high = trial(chapter, i) == Some(Trial::Locks);
    at(
        n.p + vec2(a.cos(), a.sin()) * n.r * 0.69,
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
        let d = self.region().nodes[i + 1].p - self.pos.xz();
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

    fn patrol(&mut self, i: usize) {
        use Kind::*;
        if self.survey.alerted & (1 << i) != 0 || self.survey.grace > 0. || self.enemies.len() >= 4
        {
            return;
        }
        let key = RELAYS.contains(&i);
        if !key && !matches!(i, 2 | 8 | 14 | 20 | 26 | 32 | 34 | 38 | 42 | 46) {
            return;
        }
        let n = &self.region().nodes[i];
        if self.pos.xz().distance(n.p) > n.r + 8. {
            return;
        }
        self.survey.alerted |= 1 << i;
        if !key && (!self.mission.director.allow() || self.hp < 28) {
            return;
        }
        let formation = (self
            .mission
            .variant
            .wrapping_add(i as u32 * 29 + self.wave as u32 * 5)
            % 7) as usize;
        let pack: &[Kind] = match formation {
            0 => &[Ice, Wraith, Ice],
            1 => &[Widow, Ice],
            2 => &[Wraith, Widow],
            3 => &[Ice, Ice, Widow],
            4 => &[Ice, Wraith],
            5 => &[Widow, Wraith, Ice],
            _ => &[Wraith, Ice, Wraith],
        };
        let outward = (n.p - self.pos.xz()).normalize_or(Vec2::Y);
        let limit = if i == 2 || self.hp < 40 {
            2
        } else {
            pack.len()
        };
        for (k, &kind) in pack
            .iter()
            .take(limit.min(5 - self.enemies.len()))
            .enumerate()
        {
            let dir = outward.rotate(Vec2::from_angle([-1.05, 0.95, 0.07][k]));
            let spawn = at(
                n.p + dir * n.r * 0.66,
                if kind == Wraith { 3.6 } else { 0. },
            );
            self.manifest(kind, spawn);
        }
        self.survey.grace = 9.;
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
