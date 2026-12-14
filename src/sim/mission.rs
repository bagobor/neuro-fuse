//! Three encounters with different completion rules. Only the last one requires a kill.
use super::*;

pub const DAIS: Vec2 = vec2(-9., -6.);
pub const RADIUS: f32 = 3.35;
pub const DECK: f32 = 2.55;
pub const EXIT: Vec2 = vec2(0., -15.6);
pub const NODE_RADIUS: f32 = 1.10;
pub const CHARGE_TIME: f32 = 6.0;
pub const WARNING: f32 = 1.1;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Gift {
    #[default]
    None,
    Siphon,
    Haste,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    Keys,
    Escape,
    Lift,
    Cores,
    Boss,
    Tether,
}

#[derive(Default)]
pub struct Mission {
    pub director: director::Director,
    pub shield: bool,
    pub gift: Gift,
    pub charge: f32,
    pub cores: [u8; 3],
    pub blast: Option<(Vec2, f32)>,
    pub blackout: f32,
    pub notice: f32,
    pub variant: u32,
    pub orbit: f32,
    pub sweep: f32,
    last_keys: usize,
    last_kills: u32,

    beat: u32,
    blast_in: f32,
}
impl Game {
    pub(super) fn begin(&mut self, n: usize, seed: u32) {
        self.circuit.chapter = n;
        self.configure(seed, Gift::None);
        self.mission.blast_in = 4.6;
        match n {
            1 => self.spawn(Kind::Ice, vec3(-2., 0., 4.)),
            2 => {
                self.spawn(Kind::Wraith, vec3(0., 3., -6.));
                self.spawn(Kind::Widow, vec3(7.5, 0., 0.));
            }
            _ => self.spawn(Kind::Boss, vec3(0., 0., -5.6)),
        }
        self.until_spawn = 6.;
    }
    pub fn configure(&mut self, seed: u32, gift: Gift) {
        self.circuit.variant = seed;
        self.mission.variant = seed;
        self.mission.director.seed(seed);
        self.mission.gift = gift;
        self.mission.last_kills = self.kills;
        self.mission.cores = [3; 3];
        self.mission.orbit = (seed % 32) as f32 * 0.17;
        self.mission.sweep = if seed & 2 == 0 { 1.2 } else { -1.2 };
    }
    pub fn remaining(&self) -> usize {
        self.enemies.len()
    }
    pub fn task(&self) -> Task {
        match self.wave {
            1 if !self.circuit.complete() => Task::Keys,
            2 if !self.circuit.open[0] => Task::Lift,
            2 if !self.circuit.open[1] => Task::Cores,
            3 if self.mission.shield => Task::Tether,
            3 => Task::Boss,
            _ => Task::Escape,
        }
    }
    pub fn on_dais(&self) -> bool {
        self.wave == 2
            && self.pos.xz().distance(DAIS) <= RADIUS
            && (self.pos.y - EYE - DECK).abs() < 0.10
    }
    pub fn node(&self, k: usize) -> Option<Vec3> {
        if self.outside() {
            return self.field_lock(k);
        }
        match self.task() {
            Task::Cores if self.mission.cores[k] > 0 => {
                let a = self.mission.orbit + k as f32 * std::f32::consts::TAU / 3.;
                Some(vec3(
                    7.85 + a.cos() * 4.25,
                    4.42 + a.sin() * 2.43,
                    -5.97 + a.sin() * 1.82,
                ))
            }
            Task::Tether if k == 0 => {
                let left = self.circuit.open[0] ^ (self.mission.variant & 1 == 1);
                Some(vec3(
                    if left { -9. } else { 9. },
                    2.52 + 0.53 * (self.time * 1.8).sin(),
                    if self.circuit.open[0] { 6.2 } else { -6.2 },
                ))
            }
            _ => None,
        }
    }
    pub(super) fn target_node(&self, dir: Vec3, max_t: f32) -> Option<f32> {
        (0..3)
            .filter_map(|i| {
                let d = self.node(i)? - self.pos;
                let dot = dir.dot(d);
                let disc = dot * dot - d.length_squared() + NODE_RADIUS * NODE_RADIUS;
                if disc < 0. || dot <= 0. {
                    return None;
                }
                let t = (dot - disc.sqrt()).max(0.);
                (t < max_t).then_some(t)
            })
            .min_by(f32::total_cmp)
    }
    pub(super) fn strike_node(&mut self, end: Vec3, shatter: bool) {
        if self.outside() {
            return self.field_hit(end);
        }
        for i in 0..3 {
            let Some(p) = self.node(i) else {
                continue;
            };
            if p.distance(end) > NODE_RADIUS + 0.06 {
                continue;
            }
            if self.task() == Task::Cores {
                let dmg = if shatter {
                    1
                } else {
                    match self.weapon {
                        Weapon::Null => 3,
                        Weapon::Volt => 2,
                        _ => 1,
                    }
                };
                self.mission.cores[i] = self.mission.cores[i].saturating_sub(dmg);
                if self.mission.cores[i] == 0 {
                    self.events.push(EventFx::Shard(p));
                    self.score += 250;
                    if self.mission.cores == [0; 3] {
                        self.circuit.open[1] = true;
                        self.events.push(EventFx::Chime);
                        self.mission.notice = 2.;
                    }
                } else {
                    self.events.push(EventFx::Warning(end, Cue::Impact));
                }
            } else {
                let index = usize::from(self.circuit.open[0]);
                let dmg = if shatter {
                    1
                } else {
                    match self.weapon {
                        Weapon::Null => 4,
                        Weapon::Volt => 2,
                        _ => 1,
                    }
                };
                self.mission.cores[0] = self.mission.cores[0].saturating_sub(dmg);
                if self.mission.cores[0] == 0 {
                    self.circuit.open[index] = true;
                    self.mission.shield = false;
                    self.mission.notice = 1.5;
                    self.events.push(EventFx::Shard(p));
                    self.heal(18);
                    self.score += 500;
                    if let Some(b) = self.enemies.iter_mut().find(|e| e.kind == Kind::Boss) {
                        b.interrupt();
                        b.windup = 0.;
                        b.stagger = 1.6;
                    }
                    self.bolts.clear();
                } else {
                    self.events.push(EventFx::Warning(end, Cue::Impact));
                }
            }
            return;
        }
    }
    // Fill gaps in the surviving group without adding a spawn or skipping the director's rest.
    fn support(&self, preferred: Kind) -> Kind {
        if self.enemies.is_empty() {
            return preferred;
        }
        if !self.enemies.iter().any(|e| e.kind == Kind::Wraith) {
            return Kind::Wraith;
        }
        if preferred == Kind::Wraith && self.enemies.iter().all(|e| e.kind == Kind::Wraith) {
            return if self.neural.guarding || self.mission.variant & 1 == 0 {
                Kind::Ice
            } else {
                Kind::Widow
            };
        }
        preferred
    }
    fn reinforce(&mut self, kind: Kind) {
        if self.enemies.len() >= 5 || (self.wave != 3 && !self.mission.director.allow()) {
            return;
        }
        let p = self.gate(kind);
        self.previous_gate = Some(p.xz());
        self.manifest(kind, p);
    }
    fn escape(&mut self) {
        if self.pos.xz().distance(EXIT) < 2.26 {
            self.score += 600;
            self.events.push(EventFx::Chime);
            self.status = Status::Cleared;
        }
    }
    fn rescue(&mut self, dt: f32) {
        let count = self.circuit.open.iter().filter(|s| **s).count();
        if count > self.mission.last_keys {
            self.mission.last_keys = count;
            self.score += 350;
            self.mission.notice = 3.3;
            self.mission.blackout = 2.8;
            if count == 1 {
                self.mission.gift = if self.circuit.open[0] {
                    Gift::Siphon
                } else {
                    Gift::Haste
                };
                let sign = self.pos.x.signum();
                self.manifest(Kind::Widow, vec3(sign * 29., 0., -1.4));
                self.until_spawn = self.mission.director.next_delay(3.5);
            } else {
                self.events.push(EventFx::Chime);
                self.reinforce(Kind::Wraith);
                self.reinforce(Kind::Widow);
            }
        }
        if count > 0 {
            self.until_spawn -= dt;
            if self.until_spawn <= 0. && self.spawned < 10 && self.mission.director.allow() {
                let pick = (self.mission.variant.wrapping_add(self.mission.beat)) % 4;
                self.reinforce(self.support(match pick {
                    0 => Kind::Wraith,
                    1 | 3 => Kind::Widow,
                    _ => Kind::Ice,
                }));
                self.mission.beat += 1;
                self.until_spawn = self.mission.director.next_delay(3.4);
            }
        }
        if self.circuit.complete() {
            self.escape();
        }
    }
    fn reactor(&mut self, dt: f32) {
        let spin = if self.mission.variant & 2 == 0 {
            1.
        } else {
            -1.
        };
        self.mission.orbit += spin * dt * 0.50;
        self.mission.sweep += spin * dt * if self.circuit.open[0] { 0.73 } else { 0.51 };
        let p = self.pos.xz();
        if self.task() == Task::Escape {
            self.escape();
            return;
        }
        if self.pos.y < EYE + 0.86 && p.length() > 0.85 && p.length() < 17.1 && !self.dashing {
            let ray = vec2(self.mission.sweep.cos(), self.mission.sweep.sin());
            if p.perp_dot(ray).abs() < 0.30 && p.dot(ray) > 0. {
                self.hurt(10);
            }
        }
        if self.on_dais() && !self.circuit.open[0] {
            self.mission.charge = (self.mission.charge + dt / CHARGE_TIME).min(1.);
            if self.mission.charge >= 1. {
                self.circuit.open[0] = true;
                self.mission.notice = 2.;
                self.events.push(EventFx::Chime);
                self.score += 400;
                self.heal(24);
                self.reinforce(Kind::Wraith);
                self.until_spawn = self.mission.director.next_delay(3.8);
            }
        }
        self.until_spawn -= dt;
        if self.until_spawn <= 0. && self.spawned < 13 && self.mission.director.allow() {
            let ranged = self.task() == Task::Lift && self.on_dais();
            let preferred = match self.mission.beat % 3 {
                0 => Kind::Widow,
                1 => Kind::Wraith,
                _ => Kind::Ice,
            };
            self.reinforce(if ranged {
                Kind::Wraith
            } else {
                self.support(preferred)
            });
            self.mission.beat += 1;
            self.until_spawn = self
                .mission
                .director
                .next_delay(if self.mission.charge > 0. { 3.1 } else { 4.6 });
        }
    }
    fn overlord(&mut self, dt: f32) {
        let Some(boss) = self.enemies.iter().find(|e| e.kind == Kind::Boss) else {
            self.bolts.clear();
            self.status = Status::Won;
            self.score += 1000;
            self.events.push(EventFx::Won);
            return;
        };
        let frac = boss.hp as f32 / boss.max_hp as f32;
        self.shift_arena(if frac <= 0.30 {
            3
        } else if frac <= 0.65 {
            2
        } else {
            1
        });
        if !self.mission.shield
            && ((!self.circuit.open[0] && frac <= 0.65) || (!self.circuit.open[1] && frac <= 0.30))
        {
            if let Some(b) = self.enemies.iter_mut().find(|e| e.kind == Kind::Boss) {
                b.interrupt();
                b.windup = 0.;
                b.recovery = 1.1;
            }
            self.mission.shield = true;

            self.mission.cores[0] = 6;
            self.events.push(EventFx::Surge);
            self.reinforce(if self.circuit.open[0] {
                Kind::Widow
            } else {
                Kind::Wraith
            });
        }
        self.mission.blast_in -= dt;
        if let Some((p, t)) = self.mission.blast {
            if t > dt {
                self.mission.blast = Some((p, t - dt));
            } else {
                self.mission.blast = None;
                if self.pos.xz().distance(p) < 3.6 && self.pos.y < EYE + 1.1 && !self.dashing {
                    self.hurt(19);
                }
                self.events.push(EventFx::Implode(vec3(p.x, 0.35, p.y)));
            }
        } else if self.mission.blast_in <= 0. {
            let lead = (self.trail.velocity.xz() * 0.27).clamp_length_max(1.65);
            self.mission.blast = Some((self.pos.xz() + lead, WARNING));
            self.events.push(EventFx::Surge);
            self.mission.blast_in = if frac < 0.30 {
                3.3
            } else if frac < 0.65 {
                4.2
            } else {
                5.4
            };
        }
    }
    pub(super) fn advance_mission(&mut self, dt: f32) {
        self.mission.notice = (self.mission.notice - dt).max(0.);
        self.mission.blackout = (self.mission.blackout - dt).max(0.);
        if self.mission.gift == Gift::Haste {
            self.dash = (self.dash + dt * 0.44).min(1.);
            self.until_shot -= dt * 0.16;
        } else if self.mission.gift == Gift::Siphon && self.kills > self.mission.last_kills {
            self.heal(7);
            self.events.push(EventFx::Pickup);
        }
        self.mission.last_kills = self.kills;
        match self.wave {
            1 => self.rescue(dt),
            2 => self.reactor(dt),
            _ => self.overlord(dt),
        }
        if self.hp <= 0 && self.status == Status::Playing {
            self.status = Status::Lost;
            self.events.push(EventFx::Lost);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reinforcements_fill_missing_roles_without_overriding_rest() {
        let mut game = Game::level(2);
        game.enemies.retain(|e| e.kind == Kind::Widow);
        assert_eq!(game.support(Kind::Ice), Kind::Wraith);
        game.mission.director.phase = director::Phase::Rest;
        game.reinforce(game.support(Kind::Ice));
        assert_eq!(game.enemies.len(), 1);
        game.mission.director.phase = director::Phase::Build;
        game.reinforce(game.support(Kind::Ice));
        game.enemies.remove(0);
        assert_eq!(game.enemies[0].kind, Kind::Wraith);
        assert_ne!(game.support(Kind::Wraith), Kind::Wraith);
    }

    fn aim(g: &Game, p: Vec3) -> Vec2 {
        let delta = p - g.pos;
        vec2(
            (-delta.x).atan2(-delta.z) - g.yaw,
            delta.y.atan2(delta.xz().length()) - g.pitch,
        )
    }

    #[test]
    fn reactor_route_works_with_and_without_forward_pressure_on_the_jump() {
        for rate in [30, 60, 144] {
            for seed in [0, 3, 7] {
                let dt = 1. / rate as f32;
                let mut g = Game::level(2);
                g.pos.x = -9.;
                g.configure(seed, Gift::None);
                let mut launched = false;
                for _ in 0..rate * 5 {
                    let forward = !launched || seed != 3;
                    g.step(
                        InputFrame {
                            movement: if forward { Vec2::Y } else { Vec2::ZERO },
                            ..default()
                        },
                        dt,
                    );
                    launched |= g
                        .events
                        .iter()
                        .any(|v| matches!(v, EventFx::Map(Action::Launch)));
                    if g.on_dais() {
                        break;
                    }
                }
                assert!(launched && g.on_dais(), "{seed} {rate} {:?}", g.pos);
                for _ in 0..rate * 8 {
                    if g.task() != Task::Lift {
                        break;
                    }
                    let input = if let Some(e) = g.enemies.iter().find(|e| e.kind == Kind::Wraith) {
                        InputFrame {
                            look: aim(&g, e.center()),
                            fire: true,
                            ..default()
                        }
                    } else {
                        InputFrame::default()
                    };
                    g.step(input, dt);
                }
                assert_eq!(g.task(), Task::Cores);
                for _ in 0..rate * 18 {
                    if g.task() != Task::Cores {
                        break;
                    }
                    let point = (0..3)
                        .filter_map(|i| g.node(i))
                        .find(|p| sightline(g.circuit.layout(), g.pos.xz(), p.xz()));
                    let input = point
                        .map(|point| InputFrame {
                            look: aim(&g, point),
                            fire: true,
                            select: Some(Weapon::Null),
                            ..default()
                        })
                        .unwrap_or_default();
                    g.step(input, dt);
                }
                assert_eq!(
                    g.task(),
                    Task::Escape,
                    "hp {} cores {:?}",
                    g.hp,
                    g.mission.cores
                );
                for _ in 0..rate * 6 {
                    if g.status != Status::Playing {
                        break;
                    }
                    let point = vec3(EXIT.x, EYE, EXIT.y);
                    let input = InputFrame {
                        movement: Vec2::Y,
                        look: aim(&g, point),
                        ..default()
                    };
                    g.step(input, dt);
                }
                assert_eq!(g.status, Status::Cleared, "{rate} {seed} {:?}", g.pos);
            }
        }
    }

    #[test]
    fn moving_through_an_exposed_enemy_refills_skills_and_health() {
        let mut g = Game::new();
        let e = &mut g.enemies[0];
        e.pos = vec3(0., 0., 8.5);
        e.hp = e.max_hp * 4 / 10;
        assert!(e.exposed());
        g.hp = 27;
        g.shatter = 0.;
        let mut finish = false;
        for i in 0..12 {
            g.step(
                InputFrame {
                    dash: i == 0,
                    ..default()
                },
                1. / 60.,
            );
            finish |= g.events.iter().any(|x| matches!(x, EventFx::Rip(_)));
        }
        assert!(finish);
        assert_eq!(g.kills, 1);
        assert!(g.hp >= 57);
        assert_eq!((g.dash, g.shatter), (1., 1.));
        let mut healthy = Game::new();
        healthy.enemies[0].pos = vec3(0., 0., 8.5);
        healthy.step(
            InputFrame {
                dash: true,
                ..default()
            },
            0.15,
        );
        assert_eq!(healthy.kills, 0);
    }

    #[test]
    fn director_stops_reinforcements_during_fade_without_interrupting_the_boss() {
        for level in [1, 2] {
            let mut g = Game::level(level);
            g.circuit.open[0] = true;
            g.mission.last_keys = 1;
            g.until_spawn = 0.;
            g.mission.director.phase = director::Phase::Fade;
            let count = g.spawned;
            g.step(InputFrame::default(), 0.05);
            assert_eq!(g.spawned, count);
            g.mission.director.phase = director::Phase::Build;
            g.step(InputFrame::default(), 0.05);
            assert_eq!(g.spawned, count + 1);
        }
        let mut g = Game::level(3);
        g.mission.director.phase = director::Phase::Rest;
        g.enemies[0].hp = g.enemies[0].max_hp / 2;
        g.step(InputFrame::default(), 0.05);
        assert!(g.mission.shield);
        assert!(g.enemies.len() >= 2);
    }

    #[test]
    fn two_shields_and_a_last_stand_at_every_frame_rate() {
        for rate in [30, 60, 144] {
            for seed in [0, 1] {
                let mut g = Game::level(3);
                g.configure(seed, Gift::None);
                let mut cuts = 0;
                for _ in 0..60 * rate {
                    let boss = g.enemies.iter().find(|e| e.kind == Kind::Boss).unwrap();
                    let goal = g.node(0).unwrap_or(boss.center());
                    let blast = g.mission.blast.is_some_and(|(_, t)| t < 0.49);
                    let volley = g.bolts.iter().any(|b| {
                        let offset = g.pos - b.pos;
                        offset.length() < 4.0 && offset.dot(b.vel) > 0.
                    });
                    let leap =
                        g.jumps == 0 && (blast || volley || (boss.ring() && boss.windup > 0.75));
                    let close = goal.distance(g.pos) < 5.8;
                    let sidestep = if !g.mission.shield
                        && boss.phase() == 3
                        && boss.windup > 0.34
                        && g.dash == 1.
                    {
                        Vec2::X
                    } else {
                        Vec2::ZERO
                    };
                    let look = aim(&g, goal);
                    g.step(
                        InputFrame {
                            look,
                            fire: true,
                            jump: leap,
                            movement: sidestep,
                            dash: sidestep != Vec2::ZERO,
                            shatter: close,
                            ..default()
                        },
                        1. / rate as f32,
                    );
                    cuts += g
                        .events
                        .iter()
                        .filter(|v| matches!(v, EventFx::Shard(_)))
                        .count();
                    if g.status != Status::Playing {
                        break;
                    }
                }
                assert_eq!(cuts, 2);
                assert_eq!(g.status, Status::Won, "{rate} {seed}");
                assert!(g.circuit.complete());
            }
        }
    }
}
