//! Combat and movement use world units and seconds. The camera sits at Game::pos.
use crate::map::{self, Action, Circuit};
use bevy::prelude::*;

pub mod director;
pub mod field;
pub mod mission;
pub mod neural;
pub mod rig;
mod squad;
mod tactics;
mod technique;
pub use squad::Call;
use squad::{Post, Squad};
use technique::{Cast, Habits, Technique};
pub use technique::{Gesture, Style};
pub mod traversal;
mod widow;
use neural::{Flavor, Signal};
use tactics::{Context, Group, Mind, Trail};

pub const HALF: f32 = 18.;
pub const RADIUS: f32 = 1.45;
const EYE: f32 = 1.65;
const PLAYER_RADIUS: f32 = 0.4;

pub fn pillars(level: usize) -> &'static [(f32, f32)] {
    match level {
        1 => &[(-8., -7.), (8., -7.), (-8., 7.), (8., 7.)],
        2 => &[(-13., 5.), (-3., -3.), (6., 6.), (11., -10.), (4., -13.)],
        3 => &[(-12., -9.), (12., -9.), (-12., 9.), (12., 9.)],
        4..=6 => &[],
        _ => panic!("invalid level {level}"),
    }
}

#[derive(Resource)]
pub struct Game {
    pub circuit: Circuit,
    pub survey: field::Survey,
    pub mission: mission::Mission,
    pub traversal: traversal::Traversal,
    pub neural: neural::Neural,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub hp: i32,
    pub received: i32,
    trail: Trail,
    habits: Habits,
    squad: Squad,
    pub dash: f32,
    pub shatter: f32,
    pub weapon: Weapon,
    pub recovery: f32,
    pub immunity: f32,
    pub dashing: bool,
    pub time: f32,
    pub wave: usize,
    pub drill: Option<usize>,
    pub score: u32,
    pub kills: u32,
    pub status: Status,
    pub enemies: Vec<Enemy>,
    pub bolts: Vec<Bolt>,
    pub drops: Vec<DropItem>,
    pub events: Vec<EventFx>,
    next_id: u32,
    spawned: usize,
    previous_gate: Option<Vec2>,
    until_spawn: f32,
    until_shot: f32,
    cycle: f32,
    dash_left: f32,
    dash_dir: Vec2,
    launch_left: f32,
    launch_dir: Vec2,
    vertical: f32,
    jumps: u8,
}

#[derive(Default)]
pub struct InputFrame {
    pub select: Option<Weapon>,
    pub grapple: bool,
    pub guard: bool,
    pub release: bool,
    pub collapse: bool,
    pub interact: bool,
    pub movement: Vec2,
    pub look: Vec2,
    pub jump: bool,
    pub dash: bool,
    pub fire: bool,
    pub shatter: bool,
}

#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum Weapon {
    Pulse,
    Volt,
    Null,
}

impl Weapon {
    fn interval(self) -> f32 {
        match self {
            Self::Pulse => 0.15,
            Self::Volt => 0.32,
            Self::Null => 1.1,
        }
    }
}

#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum Status {
    Playing,
    Cleared,
    Won,
    Lost,
}

#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum Kind {
    Ice,
    Wraith,
    Widow,
    Boss,
}

/// Left and right follow the model's local +X and -X axes.
#[repr(usize)]
#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum Zone {
    Head,
    Core,
    Left,
    Right,
    Legs,
}

pub struct Enemy {
    pub id: u32,
    pub kind: Kind,
    pub pos: Vec3,
    pub yaw: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub windup: f32,
    pub flash: f32,
    pub wounds: [i32; 5],
    pub last: Zone,
    pub stagger: f32,
    pub heavy: bool,
    pub forming: f32,
    pub velocity: Vec3,
    pub recoil: Vec3,
    pub impacts: [Vec3; 5],
    pub style: Style,
    pub surge: f32,
    pub lift: f32,
    pub evade: f32,
    pub brace: f32,
    pub awareness: f32,
    pub calling: f32,
    technique: Technique,
    motion: rig::Motion,
    spin: Vec3,
    mind: Mind,
    post: Post,
    relief: f32,
    visible: bool,
    resist: f32,
    knockback: Vec2,
    recovery: f32,
    ranged: bool,
    salvo: u32,
    fan_next: bool,
    lunge: Vec2,
}

pub struct Bolt {
    pub flavor: Flavor,
    pub id: u32,
    pub pos: Vec3,
    pub vel: Vec3,
}

pub struct DropItem {
    pub id: u32,
    pub pos: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub enum EventFx {
    Map(Action),
    Field(field::Notice),
    Pack(Vec3, Call),
    Gesture(Vec3, Gesture),
    Neural(neural::Signal),
    Grapple(Vec3),
    Fall,
    Surge,
    Shard(Vec3),
    Chime,
    Shot(Vec3, bool),
    Hit(Vec3, Zone, bool, u32),
    Kill(u32, Vec3),
    Arc(Vec3, Vec3),
    Implode(Vec3),
    Hurt,
    Dash,
    Pickup,
    Spawn(Vec3),
    Warning(Vec3, Cue),
    Rip(Vec3),
    Won,
    Lost,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        Self::level(1)
    }

    pub fn level(n: usize) -> Self {
        let mut game = Self {
            circuit: Circuit::default(),
            survey: field::Survey::default(),
            mission: mission::Mission::default(),
            traversal: traversal::Traversal::default(),
            neural: neural::Neural::default(),
            pos: Vec3::new(0., EYE, 12.),
            yaw: 0.,
            pitch: 0.,
            hp: 100,
            received: 0,
            trail: Trail::default(),
            habits: Habits::default(),
            squad: Squad::default(),
            dash: 1.,
            shatter: 1.,
            weapon: Weapon::Pulse,
            recovery: 1.,
            immunity: 0.,
            dashing: false,
            time: 0.,
            wave: n,
            drill: None,
            score: 0,
            kills: 0,
            status: Status::Playing,
            enemies: vec![],
            bolts: vec![],
            drops: vec![],
            events: vec![],
            next_id: (n as u32 - 1) * 10_000,
            spawned: 0,
            previous_gate: None,
            until_spawn: 0.,
            until_shot: 0.,
            cycle: Weapon::Pulse.interval(),
            dash_left: 0.,
            dash_dir: Vec2::ZERO,
            launch_left: 0.,
            launch_dir: Vec2::ZERO,
            vertical: 0.,
            jumps: 0,
        };
        game.begin(n, 0);
        game
    }

    pub fn step(&mut self, input: InputFrame, dt: f32) {
        self.events.clear();
        if self.status != Status::Playing || dt <= 0. {
            return;
        }
        if let Some(weapon) = input.select {
            self.weapon = weapon;
        }
        self.yaw += input.look.x;
        self.pitch = (self.pitch + input.look.y).clamp(-1.52, 1.52);
        self.pulse_controls(&input);
        let basis = Quat::from_rotation_y(self.yaw);
        let mut direction = (basis * Vec3::new(input.movement.x, 0., -input.movement.y))
            .xz()
            .normalize_or_zero();
        if input.dash && self.dash >= 1. {
            self.habits.dodge(input.movement.x);
            self.dash = 0.;
            self.dash_left = 0.16;
            self.immunity = self.immunity.max(0.26);
            self.dash_dir = if direction == Vec2::ZERO {
                (basis * Vec3::NEG_Z).xz()
            } else {
                direction
            };
            self.events.push(EventFx::Dash);
        }
        if input.jump && self.jumps < 2 + u8::from(self.neural.upgraded(3)) {
            self.jumps += 1;
            self.vertical = 8.8;
        }

        if input.grapple {
            self.start_grapple();
        }

        // Bound travel per collision check, including at low frame rates.
        let elapsed = dt.min(0.15);
        let count = (elapsed * 90.).ceil() as u32;
        let delta = elapsed / count as f32;
        let mut event_start = 0;
        for _ in 0..count {
            self.time += delta;
            self.immunity = (self.immunity - delta).max(0.);
            self.pulse_tick(input.guard, delta);
            let dash_duration = if self.neural.gear(1) { 1. } else { 1.5 };
            self.dash = (self.dash + delta / dash_duration).min(1.);
            self.shatter = (self.shatter + delta / 2.4).min(1.);
            let start = self.pos;
            self.move_player(direction, delta);
            self.travel(delta);
            self.trail.sample(self.pos - start, delta);
            if let Some(action) =
                self.circuit
                    .step(&mut self.pos, &mut self.yaw, input.interact, delta)
            {
                match action {
                    Action::Launch => {
                        self.traversal.hook = None;
                        self.vertical = 16.5;
                        self.jumps = 1;
                        self.launch_dir = (Quat::from_rotation_y(self.yaw) * Vec3::NEG_Z).xz();
                        self.launch_left = 0.13;
                        if self.wave == 2 && self.pos.x < 0. {
                            // A ballistic arc to pump one. The player can steer or dash out of it.
                            self.launch_left = 1.19;
                            self.launch_dir =
                                (mission::DAIS - self.pos.xz()) / (15. * self.launch_left);
                        }
                    }
                    Action::Warp => {
                        self.traversal.hook = None;
                        self.vertical = 0.;
                        self.jumps = 0;
                        self.pitch = 0.;
                        self.trail = Trail::default();
                        self.launch_left = 0.;
                        self.dash_left = 0.;
                        self.dashing = false;
                        self.immunity = self.immunity.max(0.6);
                        direction = Vec2::ZERO;
                    }
                    Action::Switch(_) => self.heal(25),
                    Action::Ghost(_) => {}
                }
                self.events.push(EventFx::Map(action));
            }
            self.until_shot -= delta;
            if input.shatter && self.shatter >= 1. {
                self.shoot(true);
                self.shatter = 0.;
                if self.until_shot < 0.42 {
                    self.cycle = 0.42;
                    self.until_shot = self.cycle;
                }
            } else if input.fire && self.until_shot <= 0. {
                self.shoot(false);
                self.cycle = self.weapon.interval();
                self.until_shot += self.cycle;
            } else if !input.fire {
                self.until_shot = self.until_shot.max(0.);
            }
            self.recovery = (1. - self.until_shot / self.cycle).clamp(0., 1.);
            if self.dashing {
                self.dash_finish();
            }
            self.collect();
            self.habits.sample(
                delta,
                self.pos.y,
                self.trail.fire > 0.,
                self.neural.guarding,
            );
            self.foes(delta);
            self.advance_bolts(delta);
            if self.hp == 0 {
                self.status = Status::Lost;
                self.events.push(EventFx::Lost);
                break;
            }
            if self.outside() {
                self.explore_tick(delta, input.interact);
            } else if self.drill.is_none() {
                self.advance_mission(delta);
            }
            self.hp = self.hp.min(self.max_hp());
            if self.wave != 3 || self.outside() {
                self.mission.director.update(
                    delta,
                    self.pos,
                    &self.enemies,
                    &self.bolts,
                    &self.events[event_start..],
                    self.received,
                );
                event_start = self.events.len();
            }
            if self.status != Status::Playing {
                break;
            }
        }
    }

    pub fn explore_after_battle(&mut self, movement: Vec2, turn: Vec2, dt: f32) {
        self.yaw += turn.x;
        self.pitch = (self.pitch + turn.y).clamp(-1.52, 1.52);
        let desired =
            Quat::from_rotation_y(self.yaw) * vec3(movement.x, 0., -movement.y).normalize_or_zero();
        self.pos.y = (self.pos.y - 12. * dt).max(EYE);
        self.dashing = false;
        let steps = (dt * 90.).ceil().max(1.) as usize;
        for _ in 0..steps {
            slide(
                self.circuit.layout(),
                &mut self.pos,
                desired.xz() * (8.6 * dt / steps as f32),
                PLAYER_RADIUS,
            );
        }
    }
    pub fn grounded(&self) -> bool {
        self.vertical == 0.
            && self.traversal.hook.is_none()
            && (self.pos.y - self.floor()).abs() < 0.025
    }
    fn move_player(&mut self, direction: Vec2, dt: f32) {
        if self.traversal.hook.is_some() && self.dash_left == 0. && self.vertical == 0. {
            return;
        }
        let boost = self.dash_left.min(dt);
        self.dash_left -= boost;
        self.dashing = self.dash_left > 0.;
        let carry = self.launch_left.min(dt);
        self.launch_left -= carry;
        let steer = if carry > 0. && self.wave == 2 && self.pos.x < 0. {
            0.20
        } else {
            1.
        };
        let movement = self.dash_dir * (boost * 31.25)
            + direction * (dt - boost) * (8.6 * steer)
            + self.launch_dir * (15. * carry);
        slide(
            self.circuit.layout(),
            &mut self.pos,
            movement,
            PLAYER_RADIUS,
        );
        self.vertical -= self.gravity() * dt;
        self.pos.y += self.vertical * dt;
        if self.pos.y > 15.45 {
            self.pos.y = 15.45;
            self.vertical = self.vertical.min(0.);
        }
        let floor = self.floor();
        if self.pos.y <= floor {
            self.pos.y = floor;
            self.vertical = 0.;
            self.jumps = 0;
        }
    }

    fn spawn(&mut self, kind: Kind, pos: Vec3) {
        self.next_id += 1;
        self.spawned += 1;
        let hp = match kind {
            Kind::Ice => 110,
            Kind::Wraith => 88,
            Kind::Widow => 94,
            Kind::Boss => 2500,
        };
        let to_player = self.pos - pos;
        let lane = vec2(self.yaw.cos(), -self.yaw.sin()).dot(to_player.xz());
        self.enemies.push(Enemy {
            id: self.next_id,
            kind,
            pos,
            yaw: to_player.x.atan2(to_player.z),
            hp,
            max_hp: hp,
            windup: 0.,
            flash: 0.,
            wounds: [0; 5],
            last: Zone::Core,
            stagger: 0.,
            heavy: false,
            forming: 0.,
            velocity: Vec3::ZERO,
            recoil: Vec3::ZERO,
            impacts: [Vec3::ZERO; 5],
            style: Style::Standard,
            surge: 0.,
            lift: 0.,
            evade: 0.,
            brace: 0.,
            awareness: 0.,
            calling: 0.,
            technique: Technique::default(),
            motion: rig::Motion::default(),
            spin: Vec3::ZERO,
            post: Post::Solo,
            relief: 0.,
            visible: false,
            mind: Mind::new(self.pos, if lane > 0. { 1. } else { -1. }),
            resist: 0.,
            knockback: Vec2::ZERO,
            recovery: 1.0,
            ranged: false,
            salvo: 0,
            fan_next: false,
            lunge: Vec2::ZERO,
        });
        self.events.push(EventFx::Spawn(pos));
    }

    fn manifest(&mut self, kind: Kind, pos: Vec3) {
        self.spawn(kind, pos);
        self.enemies.last_mut().unwrap().forming = 1.;
    }

    fn shoot(&mut self, shatter: bool) {
        self.trail.fire = 0.4;
        let bonus = if self.neural.gear(0) {
            if self.hp > 1 {
                self.hp -= 1;
            }
            1.35
        } else {
            1.
        };
        let aim = Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.);
        let rays = if shatter { 9 } else { 1 };
        let mut well = None;
        // Resolve the entire spread against the same pose before applying recoil.
        let mut impacts = vec![None; self.enemies.len()];
        let rigs: Vec<_> = self.enemies.iter().map(|e| e.rig(self.time)).collect();
        let mut traces = [(Vec3::ZERO, 0., None); 9];
        for (i, trace) in traces[..rays].iter_mut().enumerate() {
            let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            let spread = if i == 0 {
                0.
            } else if i % 2 == 0 {
                0.11
            } else {
                0.19
            };
            let dir = aim * Vec3::new(s * spread, c * spread, -1.).normalize();
            let mut distance = scenery(self.circuit.layout(), self.pos, dir);
            if let Some(t) = self.target_node(dir, distance) {
                distance = t;
            }
            let mut target = None;
            for (j, enemy) in self.enemies.iter().enumerate() {
                if enemy.forming <= 0.
                    && !(self.mission.shield && enemy.kind == Kind::Boss)
                    && let Some((t, zone, incidence)) =
                        rigs[j].intersect(enemy, self.pos, dir, self.time)
                    && t < distance
                {
                    distance = t;
                    target = Some((j, zone, incidence));
                }
            }
            *trace = (dir, distance, target);
        }
        for &(dir, distance, target) in &traces[..rays] {
            let end = self.pos + dir * distance;
            self.events.push(EventFx::Shot(end, shatter));
            if let Some((j, zone, incidence)) = target {
                let enemy = &mut self.enemies[j];
                let base = match (shatter, self.weapon) {
                    (true, _) => 28,
                    (_, Weapon::Pulse) => 22,
                    (_, Weapon::Volt) => 38,
                    (_, Weapon::Null) => 120,
                };
                let effective = if shatter { 3.5 } else { 11. };
                let falloff = if shatter { 0.049 } else { 0.012 };
                let retention = (1. - (distance - effective).max(0.) * falloff).max(0.56);
                let centered = 0.50 + 0.50 * (incidence / 0.78).min(1.);
                let speed = (self.trail.velocity - enemy.velocity)
                    .dot(dir)
                    .clamp(-10., 10.);
                let exposure = 1. + enemy.windup * 0.16 + speed * 0.011;
                let mut amount =
                    (base as f32 * retention * centered * exposure * bonus).round() as i32;
                if enemy.defending(dir, zone) && !shatter {
                    match self.weapon {
                        Weapon::Pulse => {
                            enemy.damage(zone, (amount / 4).max(1), end, dir, self.time);
                            enemy.flash = 0.049;
                            self.events.push(EventFx::Gesture(end, Gesture::Deflect));
                            continue;
                        }
                        Weapon::Volt => {
                            enemy.brace = 0.;
                            enemy.stagger = 0.56;
                            enemy.recovery = 1.05;
                            amount += amount / 2;
                            self.events.push(EventFx::Gesture(end, Gesture::Break));
                        }
                        Weapon::Null => {}
                    }
                }
                enemy.damage(zone, amount, end, dir, self.time);
                impacts[j].get_or_insert((end, zone));
                if !shatter && self.weapon == Weapon::Volt {
                    self.chain(end, &mut impacts, bonus);
                }
            } else {
                self.strike_node(end, shatter);
            }
            if !shatter && self.weapon == Weapon::Null {
                let center = end - dir * 0.025;
                self.events.push(EventFx::Implode(center));
                well = Some(center);
                for (e, impact) in self.enemies.iter_mut().zip(&mut impacts) {
                    let distance = e.center().distance(center);
                    if e.forming <= 0.
                        && !(self.mission.shield && e.kind == Kind::Boss)
                        && impact.is_none()
                        && distance < 6.
                        && sightline(self.circuit.layout(), center.xz(), e.center().xz())
                    {
                        let dir = (center - e.center()).normalize_or_zero();
                        e.damage(
                            Zone::Core,
                            ((114. - 15. * distance) * bonus).round() as i32,
                            e.center() + dir * 0.24,
                            dir,
                            self.time,
                        );
                        *impact = Some((e.center(), Zone::Core));
                    }
                }
            }
        }
        for (enemy, impact) in self.enemies.iter_mut().zip(impacts) {
            if let Some((point, zone)) = impact {
                enemy.react(self.pos, zone, shatter);
                if let Some(center) = well {
                    let pull = center.xz() - enemy.pos.xz();
                    let power = if enemy.kind == Kind::Boss { 0.35 } else { 1. };
                    enemy.knockback = pull.clamp_length_max(2.6) * (8. * power);
                    enemy.interrupt();
                    enemy.windup = 0.;
                    enemy.lunge = Vec2::ZERO;
                    enemy.mind.aim = None;
                    enemy.stagger = if enemy.kind == Kind::Boss { 0.14 } else { 0.4 };
                }
                self.events
                    .push(EventFx::Hit(point, zone, shatter, enemy.id));
            }
        }
        self.reap();
    }

    fn dash_finish(&mut self) {
        let Some(e) = self.enemies.iter_mut().find(|e| {
            e.exposed()
                && self.pos.distance(e.center()) <= 1.57
                && sightline(self.circuit.layout(), self.pos.xz(), e.pos.xz())
        }) else {
            return;
        };
        e.hp = 0;
        self.events.push(EventFx::Rip(e.center()));
        self.heal(18);
        self.dash = 1.;
        self.shatter = 1.;
        self.until_shot = 0.;
        self.immunity = self.immunity.max(0.42);
        self.score += 150;
        self.reap();
    }

    fn reap(&mut self) {
        let max_hp = self.max_hp();
        self.enemies.retain_mut(|enemy| {
            // Every damage path, including a reflected volley, respects both shield gates.
            if self.wave == 3 && enemy.kind == Kind::Boss {
                let floor = match self.circuit.open {
                    [false, _] => 64,
                    [true, false] => 29,
                    _ => 0,
                };
                enemy.hp = enemy.hp.max(enemy.max_hp * floor / 100);
            }
            if enemy.hp > 0 {
                return true;
            }
            let center = enemy.center();
            let close = self.pos.distance(center) <= 5.;
            if close && self.hp > 0 {
                self.hp = (self.hp + self.neural.healing(12)).min(max_hp);
            }
            self.events.push(EventFx::Kill(enemy.id, center));
            self.score += match enemy.kind {
                Kind::Ice => 100,
                Kind::Wraith => 150,
                Kind::Widow => 175,
                Kind::Boss => 1500,
            };
            if close {
                self.score += 50;
            }
            self.neural
                .gain(if self.neural.gear(2) { 0.25 } else { 0.05 });
            if self.neural.active {
                self.score += 100;
            }
            self.kills += 1;
            self.next_id += 1;
            self.drops.push(DropItem {
                id: self.next_id,
                pos: Vec3::new(enemy.pos.x, 0.6, enemy.pos.z),
            });
            false
        });
    }

    fn chain(&mut self, mut from: Vec3, impacts: &mut [Option<(Vec3, Zone)>], bonus: f32) {
        for damage in [30, 23] {
            let nearest = self
                .enemies
                .iter()
                .enumerate()
                .filter_map(|(i, e)| {
                    let point = e.center();
                    let d = from.distance_squared(point);
                    (impacts[i].is_none()
                        && e.forming <= 0.
                        && !(self.mission.shield && e.kind == Kind::Boss)
                        && d <= 9. * 9.
                        && sightline(self.circuit.layout(), from.xz(), point.xz()))
                    .then_some((i, point, d))
                })
                .min_by(|a, b| a.2.total_cmp(&b.2));
            let Some((i, point, _)) = nearest else {
                break;
            };
            let dir = (point - from).normalize_or_zero();
            let amount = (damage as f32
                * bonus
                * (1. - (point.distance(from) - 3.).max(0.) * 0.045))
                .round() as i32;
            self.enemies[i].damage(Zone::Core, amount, point - dir * 0.27, dir, self.time);
            impacts[i] = Some((point, Zone::Core));
            self.events.push(EventFx::Arc(from, point));
            from = point;
        }
    }

    fn collect(&mut self) {
        let cap = self.max_hp();
        self.drops.retain(|drop| {
            if self.hp <= 0 || self.hp >= cap || self.pos.distance(drop.pos) > 1.9 {
                return true;
            }
            self.hp = (self.hp + self.neural.healing(15)).min(cap);
            self.events.push(EventFx::Pickup);
            false
        });
    }

    fn hurt(&mut self, amount: i32) {
        if self.immunity > 0. {
            return;
        }
        self.received = amount.min(self.hp);
        self.hp = (self.hp - amount).max(0);
        self.immunity = 0.45;
        self.events.push(EventFx::Hurt);
        if self.hp == 0 && self.neural.upgraded(5) && !self.neural.revived {
            self.neural.revived = true;
            self.hp = self.max_hp() / 2;
            self.immunity = 2.;
            self.events.push(EventFx::Neural(Signal::Revive));
        }
    }

    pub fn spread(&self) -> f32 {
        0.14 + 0.05 * (self.trail.velocity.xz().length() / 8.6).min(1.)
    }
    fn foes(&mut self, dt: f32) {
        self.assemble(dt);
        let mut choice = None;
        let spread = self.spread();
        let mut damage = 0;
        let aggression = self.neural.aggression();
        let ctx = Context {
            layout: self.circuit.layout(),
            target: self.pos,
            time: self.time,
            look: Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.) * Vec3::NEG_Z,
            trail: &self.trail,
            report: self.squad.report,
            follow: self.squad.follow,
            guard: self.neural.guarding,
            dodge_bias: self.habits.dodge_bias,
            caution: self.habits.caution,
            weapon: self.weapon,
        };
        for i in 0..self.enemies.len() {
            let (before, rest) = self.enemies.split_at_mut(i);
            let (e, after) = rest.split_first_mut().unwrap();
            if e.forming > 0. {
                e.forming = (e.forming - dt).max(0.);
                continue;
            }
            if !e.awake(self.circuit.chapter == 1 && !self.circuit.open.contains(&true)) {
                e.flash = (e.flash - dt).max(0.);
                e.stagger = (e.stagger - dt).max(0.);
                continue;
            }
            let prev = e.pos;
            let offset = self.pos - e.pos;
            let distance = offset.xz().length();
            let forward = offset.xz().normalize_or_zero();
            let boss = e.kind == Kind::Boss;
            let flying = e.kind == Kind::Wraith;
            let radius = e.radius();
            let range = if boss { 3.25 } else { 2.05 };
            let visible = e.visible;
            let in_reach = visible && distance < range && self.pos.y < if boss { 4.5 } else { 3. };
            if e.windup == 0. && e.surge == 0. && e.lunge == Vec2::ZERO {
                e.mind.aim = None;
            }
            let old_evade = e.evade;
            let facing = e.face(&ctx, visible, dt);
            e.technique.cooldown = (e.technique.cooldown - dt).max(0.);
            if e.surge > 0. || (e.windup > 0. && e.style != Style::Standard && e.windup >= 0.42) {
                e.yaw = e.technique.yaw;
            }
            e.flash = (e.flash - dt).max(0.);
            e.resist = (e.resist - dt).max(0.);
            e.recovery -= dt * aggression;
            e.spin -= (e.recoil * 230. + e.spin * 22.) * dt;
            e.recoil = (e.recoil + e.spin * dt).clamp_length_max(0.32);
            if e.surge > 0. || (e.windup > 0. && e.style != Style::Standard && e.stagger <= 0.) {
                let mut cast = Cast {
                    neural: &mut self.neural,
                    events: &mut self.events,
                    bolts: &mut self.bolts,
                    next_id: &mut self.next_id,
                };
                damage = damage.max(e.special(&ctx, &mut cast, dt));
            } else if e.stagger > 0. {
                e.stagger = (e.stagger - dt).max(0.);
                slide(self.circuit.layout(), &mut e.pos, e.knockback * dt, radius);
                e.knockback *= (-9. * dt).exp();
            } else if e.kind == Kind::Widow {
                if e.windup > 0. || e.lunge != Vec2::ZERO {
                    damage = damage.max(e.pounce(&ctx, dt * (1. + (aggression - 1.) * 0.5)));
                } else {
                    let group = Group::sense(e, before.iter().chain(after.iter()), &ctx);
                    if e.stalk(&ctx, &group, visible, dt * aggression) {
                        self.squad.offer(&mut choice, i, e, self.neural.guarding);
                    }
                }
            } else if e.windup > 0. {
                let delay = match (e.phase(), e.ranged) {
                    (3, _) => 0.42,
                    (_, false) => 0.44,
                    (1, true) if boss => 0.94,
                    _ if e.ring() => 1.04,
                    _ => 0.74,
                };
                e.windup += dt / delay * (1. + (aggression - 1.) * 0.35);
                if e.windup >= 0.43 && e.mind.aim.is_none() {
                    e.lock_on(&ctx);
                }
                if e.windup >= 1. {
                    e.motion.fire(e.cue());
                    if e.post != Post::Solo && !boss {
                        e.relief = if flying { 0.86 } else { 0.58 };
                    }
                    e.windup = 0.;
                    if e.ring() {
                        let origin = e.pos + Vec3::Y * 0.74;
                        let facing = Quat::from_rotation_y(e.yaw) * Vec3::Z;
                        let count = self.neural.ring_count();
                        for i in 0..count {
                            self.next_id += 1;
                            let vel = Quat::from_rotation_y(
                                i as f32 * std::f32::consts::TAU / count as f32,
                            ) * facing
                                * 9.4;
                            self.bolts.push(self.neural.projectile(
                                e,
                                self.next_id,
                                origin,
                                vel,
                                i,
                            ));
                        }
                    } else if e.ranged && visible {
                        let origin = e.center();
                        let straight =
                            (e.mind.aim.unwrap_or(self.pos) - origin).normalize_or_zero();
                        let fan = self.neural.fan(e.kind);
                        for n in -fan..=fan {
                            self.next_id += 1;
                            let vel = Quat::from_rotation_y(n as f32 * spread)
                                * straight
                                * if boss { 13. } else { 10. };
                            self.bolts.push(self.neural.projectile(
                                e,
                                self.next_id,
                                origin,
                                vel,
                                n,
                            ));
                        }
                    } else if !e.ranged && in_reach {
                        damage = damage.max(e.melee(&ctx, range));
                    }
                    if e.ranged {
                        e.salvo = e.salvo.wrapping_add(1);
                    }
                    if e.phase() == 2 && e.ranged {
                        e.fan_next = !e.fan_next;
                    }
                    e.mind.aim = None;
                    e.recovery = match e.phase() {
                        3 => 0.56,
                        2 => 1.08,
                        _ if flying => 2.1,
                        _ if boss => 1.34,
                        _ => 0.93,
                    };
                }
            } else {
                let group = Group::sense(e, before.iter().chain(after.iter()), &ctx);
                let velocity = e.steer(&ctx, &group, visible, dt);
                slide(
                    self.circuit.layout(),
                    &mut e.pos,
                    velocity * dt * aggression,
                    radius,
                );
                let ranged = (flying || boss && e.phase() != 3)
                    && distance < 25.
                    && visible
                    && (!in_reach || e.phase() == 2);
                let ready = e.recovery <= 0. && visible && e.can_reach(&ctx, self.mission.shield);
                if e.recovery <= 0.
                    && (in_reach || ranged || ready)
                    && facing > 0.78
                    && group.committed < 2
                {
                    e.ranged = ranged || flying;
                    self.squad.offer(&mut choice, i, e, self.neural.guarding);
                }
            }

            // Separate groups at corners and leave room to slip past a charging enemy.
            for other in before.iter().chain(after.iter()) {
                if other.forming > 0. || flying != (other.kind == Kind::Wraith) {
                    continue;
                }
                let separation = e.pos.xz() - other.pos.xz();
                let gap = radius + other.radius() - separation.length();
                if gap > 0. {
                    slide(
                        self.circuit.layout(),
                        &mut e.pos,
                        separation.normalize_or_zero() * gap.min(dt * 5.),
                        radius,
                    );
                }
            }
            // Correct the distance after the strike. A player moving into a
            // wind-up must not put the camera inside the attacker’s chest.
            let clearance = radius + PLAYER_RADIUS + if boss { 0.54 } else { 0.38 };
            let gap = self.pos.xz() - e.pos.xz();
            if !flying
                && !self.dashing
                && e.surge <= 0.
                && e.lunge == Vec2::ZERO
                && self.pos.y < EYE + 1.12
                && gap.length_squared() < clearance * clearance
            {
                let extent = (clearance - gap.length()).min(dt * 12.);
                slide(
                    ctx.layout,
                    &mut e.pos,
                    -gap.normalize_or(forward) * extent,
                    radius,
                );
            }
            if e.evade.abs() > 0.48 && old_evade.abs() <= 0.48 {
                self.events
                    .push(EventFx::Gesture(e.center(), Gesture::Veil));
            }
            damage = damage.max(e.aftershock(&ctx, dt));
            e.velocity = (e.pos - prev) / dt;
            e.advance_pose(e.mind.last, dt);
        }
        if damage > 0 && self.immunity <= 0. && self.squad.recover(self.hp) {
            choice = None;
        }
        self.commit(choice);
        if damage > 0 {
            self.hurt(damage);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cue {
    Slash,
    Skitter,
    Focus,
    Volley,
    Nova,
    Impact,
}

impl Enemy {
    pub fn exposed(&self) -> bool {
        self.kind != Kind::Boss
            && self.forming <= 0.
            && self.hp > 0
            && self.hp * 100 <= self.max_hp * 40
    }
    pub fn cue(&self) -> Cue {
        match self.kind {
            Kind::Widow => Cue::Skitter,
            Kind::Wraith => Cue::Focus,
            Kind::Boss if self.ring() => Cue::Nova,
            Kind::Boss if self.ranged => Cue::Volley,
            _ => Cue::Slash,
        }
    }
    pub fn warns_at(&self, player: Vec3) -> Vec3 {
        self.mind.aim.unwrap_or(player)
    }
    pub fn phase(&self) -> u8 {
        if self.kind != Kind::Boss {
            return 0;
        }
        if self.hp * 100 < self.max_hp * 30 {
            3
        } else if self.hp * 100 < self.max_hp * 65 {
            2
        } else {
            1
        }
    }

    pub fn ring(&self) -> bool {
        self.phase() == 2 && !self.fan_next
    }

    fn radius(&self) -> f32 {
        match self.kind {
            Kind::Boss => 0.86,
            Kind::Widow => widow::RADIUS,
            _ => 0.5,
        }
    }

    fn damage(&mut self, zone: Zone, base: i32, point: Vec3, dir: Vec3, time: f32) {
        let critical = if zone == Zone::Head { 2. } else { 1. };
        let damage = (base as f32 * critical * (1. + 0.20 * self.impairment(zone))).round() as i32;
        let contact = self.local(point, time);
        self.impacts[zone as usize] = contact;
        self.wounds[zone as usize] += damage;
        self.hp -= damage;
        let center = match self.kind {
            Kind::Wraith => Vec3::ZERO,
            Kind::Widow => Vec3::Y * 0.69,
            _ => Vec3::Y * 1.05,
        };
        let local = self.pose().inverse() * dir;
        let impulse = (damage as f32).sqrt() * if self.kind == Kind::Boss { 0.40 } else { 0.97 };
        let torque = (contact - center).cross(local) + vec3(local.z, -local.x, -local.x) * 0.33;
        self.spin = (self.spin + torque * impulse).clamp_length_max(12.);
    }

    pub fn center(&self) -> Vec3 {
        self.pos
            + Vec3::Y
                * match self.kind {
                    Kind::Wraith => 0.,
                    Kind::Ice => 1.34,
                    Kind::Widow => 0.80 + self.bob(0.),
                    Kind::Boss => 2.35 + self.lift,
                }
    }

    fn impairment(&self, zone: Zone) -> f32 {
        let threshold = if self.kind == Kind::Boss { 154. } else { 33. };
        (self.wounds[zone as usize] as f32 / threshold).min(1.)
    }

    fn react(&mut self, source: Vec3, zone: Zone, heavy: bool) {
        self.last = zone;
        self.heavy = heavy;
        self.flash = if heavy { 0.14 } else { 0.10 };
        let boss = self.kind == Kind::Boss;
        let blast = heavy && source.distance(self.center()) <= 6.;
        let disrupt = self.style == Style::Rush
            && zone == Zone::Legs
            && (self.windup > 0. || self.surge > 0.);
        let precise = disrupt || matches!(zone, Zone::Head | Zone::Core) && self.resist <= 0.;
        if !blast && !precise {
            return;
        }
        self.interrupt();
        self.windup = 0.;
        self.lunge = Vec2::ZERO;
        self.mind.aim = None;
        self.stagger = match (blast, boss) {
            (true, true) => 0.27,
            (true, false) => 0.52,
            (false, true) => 0.12,
            (false, false) => 0.24,
        };
        self.resist = if boss { 3. } else { 1.2 };
        self.knockback = if blast {
            (self.pos - source).xz().normalize_or_zero() * if boss { 6.5 } else { 15. }
        } else {
            Vec2::ZERO
        };
    }

    pub fn pose(&self) -> Quat {
        let roll = if self.kind == Kind::Wraith {
            ((self.wounds[Zone::Right as usize] - self.wounds[Zone::Left as usize]) as f32 * 0.008)
                .clamp(-0.35, 0.35)
        } else {
            0.
        };
        Quat::from_euler(
            EulerRot::YXZ,
            self.yaw + self.recoil.y,
            self.recoil.x,
            roll + self.recoil.z,
        )
    }

    fn local(&self, point: Vec3, time: f32) -> Vec3 {
        let scale = if self.kind == Kind::Boss { 1.75 } else { 1. };
        self.pose().inverse() * (point - self.pos - Vec3::Y * self.bob(time)) / scale
    }
}

// Collide one axis at a time to keep the unblocked component of movement.
fn slide(layout: impl Into<map::Layout>, pos: &mut Vec3, delta: Vec2, radius: f32) {
    let layout = layout.into();
    let level = layout.level;
    let extent = RADIUS + radius;
    for axis in [0, 2] {
        pos[axis] += delta[axis / 2];
        if level == 1 || level > 3 {
            layout.constrain(pos, radius);
        } else {
            pos[axis] = pos[axis].clamp(-HALF + radius, HALF - radius);
        }
        for &(x, z) in pillars(level) {
            let (center, cross) = if axis == 0 { (x, z) } else { (z, x) };
            if (pos[2 - axis] - cross).abs() < extent - 0.0001
                && (pos[axis] - center).abs() < extent
            {
                pos[axis] = center + extent.copysign(pos[axis] - center);
            }
        }
    }
}

fn wall(layout: impl Into<map::Layout>, start: Vec2, dir: Vec2) -> f32 {
    let layout = layout.into();
    if layout.level == 1 || layout.level > 3 {
        return layout.wall(start, dir);
    }
    let mut distance = f32::INFINITY;
    for axis in 0..2 {
        if dir[axis].abs() > 1e-6 {
            distance = distance.min((HALF.copysign(dir[axis]) - start[axis]) / dir[axis]);
        }
    }
    distance
}

pub fn sightline(layout: impl Into<map::Layout>, start: Vec2, target: Vec2) -> bool {
    let layout = layout.into();
    wall(layout, start, target - start) >= 1. - 1e-5
        && obstacle(layout.level, start, target, 0.).is_none()
}

// Return the first fraction along a ray that enters the pillar footprint.
fn slab(p: Vec2, d: Vec2, c: Vec2, s: f32) -> Option<f32> {
    let mut near = 0_f32;
    let mut far = f32::INFINITY;
    for axis in 0..2 {
        let offset = c[axis] - p[axis];
        if d[axis].abs() < 1e-6 {
            if offset.abs() > s {
                return None;
            }
            continue;
        }
        let a = (offset - s) / d[axis];
        let b = (offset + s) / d[axis];
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}

fn obstacle(level: usize, start: Vec2, end: Vec2, radius: f32) -> Option<Vec2> {
    pillars(level)
        .iter()
        .filter_map(|&(x, z)| {
            let c = Vec2::new(x, z);
            let t = slab(start, end - start, c, RADIUS + radius - 0.001)?;
            (t < 1.).then_some((t, c))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, center)| center)
}

fn waypoint(layout: impl Into<map::Layout>, start: Vec2, target: Vec2, radius: f32) -> Vec2 {
    let layout = layout.into();
    let level = layout.level;
    let target = if level == 1 || level > 3 {
        layout.route(start, target, radius)
    } else {
        let edge = Vec2::splat(HALF - radius);
        target.clamp(-edge, edge)
    };
    let Some(c) = obstacle(level, start, target, radius) else {
        return target;
    };
    let extent = RADIUS + radius;
    // A rusher needs more clearance than a player hugging the wall.
    let mut target = target;
    let delta = target - c;
    if delta.abs().max_element() < extent {
        let axis = usize::from(delta.y.abs() > delta.x.abs());
        target[axis] = c[axis] + extent.copysign(delta[axis]);
        if slab(start, target - start, c, extent - 0.002).is_none_or(|t| t > 1.) {
            return target;
        }
    }
    let corners = [
        Vec2::ONE,
        Vec2::new(-1., 1.),
        -Vec2::ONE,
        Vec2::new(1., -1.),
    ]
    .map(|dir| c + dir * (extent + 0.09));
    let clear = |a: Vec2, b: Vec2| slab(a, b - a, c, extent - 0.002).is_none_or(|t| t > 1.);
    let mut best = f32::INFINITY;
    let mut aim = target;
    for (i, &corner) in corners.iter().enumerate() {
        if !clear(start, corner) {
            continue;
        }
        let mut cost = start.distance(corner);
        cost += if clear(corner, target) {
            corner.distance(target)
        } else {
            let left = corners[(i + 1) % 4];
            let right = corners[(i + 3) % 4];
            corner.distance(left) + left.distance(target).min(right.distance(target))
        };
        if cost < best {
            best = cost;
            aim = corner;
        }
    }
    aim
}

fn scenery(layout: impl Into<map::Layout>, p: Vec3, d: Vec3) -> f32 {
    let layout = layout.into();
    let level = layout.level;
    let mut distance = wall(layout, p.xz(), d.xz());
    if d.y.abs() > 1e-6 {
        let bound = if d.y > 0. { 16. } else { 0. };
        distance = distance.min((bound - p.y) / d.y);
    }
    for &(x, z) in pillars(level) {
        if let Some(t) = slab(p.xz(), d.xz(), Vec2::new(x, z), RADIUS) {
            distance = distance.min(t);
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1. / 60.;

    fn idle(game: &mut Game, frames: usize) {
        for _ in 0..frames {
            game.step(InputFrame::default(), DT);
        }
    }

    fn single_target(kind: Kind, distance: f32) -> Game {
        let mut game = Game::new();
        game.enemies.clear();
        let y = if kind == Kind::Wraith { 3. } else { 0. };
        game.spawn(kind, vec3(0., y, game.pos.z - distance));
        game.events.clear();
        game
    }

    fn shoot_at(game: &mut Game, offset: Vec3, heavy: bool) {
        let delta = game.enemies[0].pos + offset - game.pos;
        game.yaw = (-delta.x).atan2(-delta.z);
        game.pitch = delta.y.atan2(delta.xz().length());
        game.shoot(heavy);
    }

    #[test]
    fn damage_tracks_incidence_distance_motion_exposure_and_old_wounds() {
        let damage = |distance, y, speed, windup, prior| {
            let mut game = single_target(Kind::Ice, distance);
            let e = &mut game.enemies[0];
            e.windup = windup;
            e.velocity = Vec3::Z * speed;
            e.wounds[Zone::Head as usize] = prior;
            shoot_at(&mut game, vec3(0., y, 0.405), false);
            let e = &game.enemies[0];
            assert_eq!(e.last, Zone::Head);
            e.max_hp - e.hp
        };
        let direct = damage(7., 1.84, 0., 0., 0);
        assert!(damage(7., 2.155, 0., 0., 0) < direct);
        assert!(damage(27., 1.84, 0., 0., 0) < direct);
        assert!(damage(7., 1.84, 6., 0., 0) > direct);
        assert!(damage(7., 1.84, 0., 0.8, 0) > direct);
        assert!(damage(7., 1.84, 0., 0., 28) > direct);
    }

    #[test]
    fn impact_coordinates_follow_the_rig_and_opposite_shots_twist_opposite_ways() {
        let twist = |sign: f32| {
            let mut game = single_target(Kind::Ice, 7.);
            shoot_at(&mut game, vec3(sign * 0.55, 1.67, 0.), false);
            let e = &game.enemies[0];
            let local = e.impacts[e.last as usize];
            let Some(EventFx::Hit(point, _, _, _)) = game.events.last() else {
                panic!("missing contact")
            };
            assert!((e.pos + e.pose() * local).distance(*point) < 0.001);
            idle(&mut game, 4);
            let peak = game.enemies[0].recoil.y;
            idle(&mut game, 45);
            assert!(game.enemies[0].recoil.length() < 0.01);
            peak
        };
        assert!(twist(1.) > 0.03);
        assert!(twist(-1.) < -0.03);
    }

    #[test]
    fn incoming_bolts_scale_with_contact_and_relative_speed() {
        let impact = |x, speed| {
            let mut game = Game::new();
            game.bolts.push(Bolt {
                flavor: Flavor::Flux,
                id: 9,
                pos: game.pos + vec3(x, -0.2, -0.2),
                vel: Vec3::Z * speed,
            });
            game.advance_bolts(DT);
            assert_eq!(100 - game.hp, game.received);
            game.received
        };
        assert!(impact(0.59, 10.) < impact(0., 10.));
        assert!(impact(0., 8.) < impact(0., 13.));
    }

    #[test]
    fn volt_links_two_nearby_enemies_and_respects_cover() {
        let mut game = single_target(Kind::Ice, 7.);
        game.weapon = Weapon::Volt;
        for x in [2., 4., 6.] {
            game.spawn(Kind::Ice, vec3(x, 0., 5.));
        }
        shoot_at(&mut game, Vec3::Y * 1.34, false);
        assert_eq!(
            game.events
                .iter()
                .filter(|e| matches!(e, EventFx::Arc(_, _)))
                .count(),
            2
        );
        let hp: Vec<_> = game.enemies.iter().map(|e| e.hp).collect();
        assert_eq!(hp, [72, 80, 87, 110]);
        let mut covered = single_target(Kind::Ice, 5.);
        covered.weapon = Weapon::Volt;
        covered.pos.x = 5.;
        covered.enemies[0].pos.x = 5.;
        covered.spawn(Kind::Ice, vec3(11., 0., 7.));
        covered.shoot(false);
        assert!(covered.enemies[0].hp < 110);
        assert_eq!(covered.enemies[1].hp, 110);
        assert!(
            !covered
                .events
                .iter()
                .any(|e| matches!(e, EventFx::Arc(_, _)))
        );
    }

    #[test]
    fn null_detonates_pulls_and_preserves_kill_id() {
        let mut game = single_target(Kind::Ice, 7.);
        let victim = game.enemies[0].id;
        game.spawn(Kind::Ice, vec3(3., 0., 5.));
        game.spawn(Kind::Ice, vec3(-7., 0., 5.));
        game.step(
            InputFrame {
                select: Some(Weapon::Null),
                fire: true,
                ..default()
            },
            DT,
        );
        assert_eq!(game.weapon, Weapon::Null);
        assert!(game.recovery < 0.02);
        assert!(
            game.events
                .iter()
                .any(|e| matches!(e,EventFx::Kill(id,_) if *id == victim))
        );
        assert!(game.events.iter().any(|e| matches!(e, EventFx::Implode(_))));
        assert_eq!(game.enemies.len(), 2);
        idle(&mut game, 9);
        assert!(game.enemies[0].hp < 110);
        assert!(game.enemies[0].pos.x < 2.);
        assert_eq!(game.enemies[1].hp, 110);
        idle(&mut game, 60);
        assert_eq!(game.recovery, 1.);
    }

    #[test]
    fn switching_keeps_the_cooldown_but_allows_shatter() {
        let mut game = Game::new();
        game.step(
            InputFrame {
                select: Some(Weapon::Null),
                fire: true,
                ..default()
            },
            DT,
        );
        game.step(
            InputFrame {
                select: Some(Weapon::Volt),
                fire: true,
                ..default()
            },
            DT,
        );
        assert_eq!(game.weapon, Weapon::Volt);
        assert!(!game.events.iter().any(|e| matches!(e, EventFx::Shot(_, _))));
        game.step(
            InputFrame {
                shatter: true,
                ..default()
            },
            DT,
        );
        assert_eq!(
            game.events
                .iter()
                .filter(|e| matches!(e, EventFx::Shot(_, true)))
                .count(),
            9
        );
        assert!(
            !game
                .events
                .iter()
                .any(|e| matches!(e, EventFx::Arc(_, _) | EventFx::Implode(_)))
        );
        idle(&mut game, 40);
        assert!(game.recovery < 1.);
        game.step(
            InputFrame {
                select: Some(Weapon::Pulse),
                fire: true,
                ..default()
            },
            DT,
        );
        assert!(!game.events.iter().any(|e| matches!(e, EventFx::Shot(_, _))));
    }

    #[test]
    fn reinforcements_manifest_before_they_can_fight() {
        let mut game = Game::new();
        assert!(game.enemies.iter().all(|e| e.forming == 0.));
        game.enemies.clear();
        game.manifest(Kind::Ice, vec3(0., 0., 5.));
        for weapon in [Weapon::Pulse, Weapon::Null, Weapon::Volt] {
            game.weapon = weapon;
            game.shoot(false);
        }
        game.shoot(true);
        idle(&mut game, 50);
        let e = &game.enemies[0];
        assert!(e.forming > 0.);
        assert_eq!(e.hp, e.max_hp);
        assert_eq!(e.pos, vec3(0., 0., 5.));
        assert_eq!(e.windup, 0.);
        idle(&mut game, 15);
        assert_eq!(game.enemies[0].forming, 0.);
        assert!(game.enemies[0].pos.z > 5.);
        game.shoot(false);
        assert!(game.enemies[0].hp < 110);
    }

    #[test]
    fn launch_pads_add_carry_and_warps_cancel_momentum() {
        let mut game = Game::new();
        let pad = map::PADS[0];
        game.pos = vec3(pad.x, EYE, pad.y);
        game.step(InputFrame::default(), DT);
        assert!(
            game.events
                .iter()
                .any(|e| matches!(e, EventFx::Map(Action::Launch)))
        );
        idle(&mut game, 10);
        assert!(game.pos.y > EYE + 2.);
        assert!(game.pos.z < pad.y - 1.8);
        game.circuit.open[1] = true;
        let gate = map::GATES[1];
        game.pos = vec3(gate.x, EYE, gate.y);
        game.step(
            InputFrame {
                dash: true,
                ..default()
            },
            DT,
        );
        assert!(
            game.events
                .iter()
                .any(|e| matches!(e, EventFx::Map(Action::Warp)))
        );
        assert!(game.pos.x > 27. && game.immunity > 0.55);
        assert!(!game.dashing);
        assert_eq!(game.vertical, 0.);
        assert_eq!(game.jumps, 0);
    }

    #[test]
    fn reinforcements_can_reach_both_annexes() {
        for switch in map::SWITCHES {
            let mut game = Game::new();
            game.pos = vec3(switch.x, EYE, switch.y);
            game.enemies.clear();
            game.spawn(Kind::Ice, vec3(-switch.x, 0., 6.));
            for _ in 0..(26 * 60) {
                game.foes(DT);
                if game.hp < 100 {
                    break;
                }
            }
            assert!(game.hp < 100);
        }
    }

    #[test]
    fn pulse_tracks_the_impacted_body_part() {
        for (kind, point, zone) in [
            (Kind::Ice, vec3(0., 1.84, 0.405), Zone::Head),
            (Kind::Ice, vec3(0., 1.35, 0.), Zone::Core),
            (Kind::Ice, vec3(0.55, 1.67, 0.), Zone::Left),
            (Kind::Ice, vec3(-0.55, 1.67, 0.), Zone::Right),
            (Kind::Ice, vec3(0.26, 0.61, 0.), Zone::Legs),
            (Kind::Wraith, Vec3::ZERO, Zone::Head),
            (Kind::Wraith, vec3(0., 0.40, 0.), Zone::Core),
            (Kind::Wraith, vec3(0.81, 0.08, 0.), Zone::Left),
            (Kind::Wraith, vec3(-0.81, 0.08, 0.), Zone::Right),
        ] {
            let mut game = single_target(kind, 7.);
            shoot_at(&mut game, point, false);
            let e = &game.enemies[0];
            let damage = if zone == Zone::Head { 44 } else { 22 };
            assert_eq!(e.last, zone);
            assert_eq!(e.wounds[zone as usize], damage);
            assert_eq!(e.hp, e.max_hp - damage);
            assert!(!e.heavy);
            assert!(matches!(game.events.last(),Some(EventFx::Hit(_,z,false,_)) if *z == zone));
        }
    }

    #[test]
    fn precision_interrupt_has_a_cooldown_and_close_shatter_overrides_it() {
        let mut game = single_target(Kind::Boss, 4.);
        let center = Vec3::Y * 2.35;
        game.enemies[0].windup = 0.9;
        shoot_at(&mut game, center, false);
        assert_eq!(game.enemies[0].windup, 0.);
        assert!(game.enemies[0].stagger > 0.);
        idle(&mut game, 12);
        game.enemies[0].windup = 0.5;
        shoot_at(&mut game, center, false);
        assert_eq!(game.enemies[0].windup, 0.5);
        let z = game.enemies[0].pos.z;
        game.events.clear();
        shoot_at(&mut game, center, true);
        let e = &game.enemies[0];
        assert!(e.heavy);
        assert_eq!(e.windup, 0.);
        assert!(e.stagger > 0.2);
        assert_eq!(e.max_hp - e.hp, e.wounds.iter().sum::<i32>());
        assert_eq!(
            game.events
                .iter()
                .filter(|e| matches!(e, EventFx::Hit(_, _, true, _)))
                .count(),
            1
        );
        idle(&mut game, 8);
        assert!(game.enemies[0].pos.z < z - 0.25);
    }

    #[test]
    fn injuries_change_movement_and_melee_damage() {
        let mut normal = single_target(Kind::Ice, 7.);
        let mut slowed = single_target(Kind::Ice, 7.);
        shoot_at(&mut slowed, vec3(0.26, 0.61, 0.), false);
        idle(&mut normal, 20);
        idle(&mut slowed, 20);
        assert!(slowed.enemies[0].pos.z < normal.enemies[0].pos.z - 0.3);
        let mut weakened = single_target(Kind::Ice, 7.);
        shoot_at(&mut weakened, vec3(0.55, 1.67, 0.), false);
        for game in [&mut normal, &mut weakened] {
            game.enemies[0].pos.z = game.pos.z - 1.6;
            game.enemies[0].windup = 0.99;
            game.foes(DT);
        }
        assert!(weakened.hp > normal.hp && weakened.hp < 100);
        let mut clear = single_target(Kind::Wraith, 10.);
        let mut clipped = single_target(Kind::Wraith, 10.);
        shoot_at(&mut clipped, vec3(-0.81, 0.08, 0.), false);
        idle(&mut clear, 20);
        idle(&mut clipped, 20);
        assert!(clipped.enemies[0].pos.x.abs() < clear.enemies[0].pos.x.abs());
        assert!(clipped.enemies[0].pos.y < clear.enemies[0].pos.y);
    }

    #[test]
    fn jump_twice_then_land() {
        let mut game = Game::new();
        let jump = || InputFrame {
            jump: true,
            ..default()
        };
        game.step(jump(), DT);
        idle(&mut game, 20);
        game.step(jump(), DT);
        idle(&mut game, 20);
        assert!(game.pos.y > EYE + 2.9);
        let before = game.vertical;
        game.step(jump(), DT);
        assert!(game.vertical < before);
        idle(&mut game, 60);
        assert_eq!(game.jumps, 0);
        assert_eq!(game.pos.y, EYE);
    }

    #[test]
    fn dash_is_invulnerable_and_cannot_cross_a_pillar() {
        let mut game = Game::new();
        game.pos.x = 8.;
        game.step(
            InputFrame {
                dash: true,
                ..default()
            },
            DT,
        );
        game.hurt(30);
        assert_eq!(game.hp, 100);
        assert!(game.dashing);
        idle(&mut game, 12);
        assert!(!game.dashing);
        assert!((game.pos.z - (7. + RADIUS + PLAYER_RADIUS)).abs() < 0.001);
        idle(&mut game, 18);
        assert!(game.dash < 1.);
        game.hurt(30);
        assert_eq!(game.hp, 70);
        idle(&mut game, 65);
        assert_eq!(game.dash, 1.);
    }

    #[test]
    fn pillar_shields_both_sides() {
        let mut game = Game::new();
        game.enemies.clear();
        game.pos.x = 8.;
        game.spawn(Kind::Ice, Vec3::new(8., 0., 3.));
        game.shoot(false);
        assert_eq!(game.enemies[0].hp, 110);
        game.bolts.push(Bolt {
            flavor: Flavor::Flux,
            id: 99,
            pos: Vec3::new(8., 1.65, 3.),
            vel: Vec3::Z * 10.,
        });
        for _ in 0..60 {
            game.advance_bolts(DT);
        }
        assert_eq!(game.hp, 100);
        assert!(game.bolts.is_empty());
        idle(&mut game, 300);
        assert!(game.hp < 100, "rusher should route around cover");
    }

    #[test]
    fn player_touching_cover_is_reachable() {
        let mut game = Game::new();
        game.enemies.clear();
        game.pos = Vec3::new(8., EYE, 7. + RADIUS + PLAYER_RADIUS);
        game.spawn(Kind::Ice, Vec3::new(8., 0., 2.));
        for _ in 0..300 {
            game.foes(DT);
        }
        assert!(game.hp < 100);
    }

    #[test]
    fn pulse_headshot_and_shatter_close_kill() {
        let mut game = Game::new();
        game.enemies.clear();
        game.hp = 30;
        game.spawn(Kind::Ice, Vec3::new(0., 0., 9.));
        game.step(
            InputFrame {
                fire: true,
                ..default()
            },
            DT,
        );
        assert_eq!(game.enemies[0].hp, 110 - 44);
        game.step(
            InputFrame {
                shatter: true,
                ..default()
            },
            DT,
        );
        assert_eq!(
            game.events
                .iter()
                .filter(|e| matches!(e, EventFx::Shot(_, true)))
                .count(),
            9
        );
        assert_eq!(game.kills, 1);
        assert_eq!(game.hp, 42);
        assert_eq!(game.drops.len(), 1);
        game.pos.z = 9.;
        game.step(
            InputFrame {
                shatter: true,
                ..default()
            },
            DT,
        );
        assert_eq!(game.hp, 57);
        assert!(game.drops.is_empty());
        assert!(
            !game
                .events
                .iter()
                .any(|e| matches!(e, EventFx::Shot(_, true)))
        );
    }

    #[test]
    fn idle_player_loses_once() {
        let mut game = single_target(Kind::Ice, 5.);
        for _ in 0..1800 {
            game.step(InputFrame::default(), DT);
            if game.status == Status::Lost {
                break;
            }
        }
        assert_eq!(game.status, Status::Lost);
        assert_eq!(game.hp, 0);
        assert!(matches!(game.events.last(), Some(EventFx::Lost)));
        let time = game.time;
        game.step(
            InputFrame {
                fire: true,
                ..default()
            },
            DT,
        );
        assert_eq!(game.time, time);
        assert!(game.events.is_empty());
    }

    #[test]
    fn corridors_only_open_on_the_first_level() {
        for level in 1..=3 {
            let mut p = vec3(17., EYE, 0.);
            slide(level, &mut p, Vec2::X * 2., PLAYER_RADIUS);
            assert_eq!(p.x > HALF, level == 1);
            assert_eq!(sightline(level, p.xz(), vec2(32., 0.)), level == 1);
            assert_eq!(scenery(level, vec3(17., EYE, 0.), Vec3::X) > 2., level == 1);
        }
    }

    #[test]
    fn sentry_sleeps_until_the_first_key() {
        let mut game = Game::new();
        let origin = game.enemies[0].pos;
        idle(&mut game, 90);
        assert_eq!(game.enemies[0].pos, origin);
        game.circuit.open[0] = true;
        game.foes(DT);
        assert_ne!(game.enemies[0].pos, origin);
    }

    #[test]
    fn boss_cycles_fans_and_low_rings_then_chases() {
        let mut game = single_target(Kind::Boss, 10.);
        let volley = |game: &mut Game| {
            game.bolts.clear();
            game.enemies[0].windup = 0.999;
            game.enemies[0].ranged = true;
            game.foes(DT);
            game.bolts.len()
        };
        assert_eq!(game.enemies[0].phase(), 1);
        assert_eq!(volley(&mut game), 5);
        game.enemies[0].hp = game.enemies[0].max_hp / 2;
        assert_eq!(game.enemies[0].phase(), 2);
        assert!(game.enemies[0].ring());
        assert_eq!(volley(&mut game), 20);
        assert!(
            game.bolts
                .iter()
                .all(|b| b.pos.y < 1. && b.vel.y.abs() < 0.01)
        );
        assert!(game.bolts.iter().any(|b| b.vel.z < 0.));
        assert!(!game.enemies[0].ring());
        assert_eq!(volley(&mut game), 5);
        assert!(game.enemies[0].ring());
        game.enemies[0].hp = 300;
        game.enemies[0].recovery = 0.;
        game.foes(DT);
        assert_eq!(game.enemies[0].phase(), 3);
        assert!(game.enemies[0].velocity.z > 7.);
        assert_eq!(game.enemies[0].windup, 0.);
    }

    #[test]
    fn boss_hit_cannot_skip_a_tether_or_pierce_its_shield() {
        let mut game = Game::level(3);
        game.enemies[0].pos = vec3(0., 0., 9.);
        for (keys, limit) in [([false, false], 64), ([true, false], 29)] {
            game.circuit.open = keys;
            game.mission.shield = false;
            game.enemies[0].hp = game.enemies[0].max_hp * (limit + 2) / 100;
            shoot_at(&mut game, Vec3::Y * 2.35, true);
            let floor = game.enemies[0].max_hp * limit / 100;
            assert_eq!(game.enemies[0].hp, floor);
            game.advance_mission(DT);
            assert!(game.mission.shield);
            game.spawn(Kind::Ice, vec3(0., 0., 7.));
            for weapon in [Weapon::Volt, Weapon::Null, Weapon::Pulse] {
                game.weapon = weapon;
                game.shoot(false);
                assert_eq!(game.enemies[0].hp, floor);
            }
            game.enemies.truncate(1);
        }
    }

    #[test]
    fn widow_stops_under_observation_then_commits_to_a_dodgeable_lunge() {
        for dodge in [false, true] {
            let mut game = single_target(Kind::Widow, 6.);
            let origin = game.enemies[0].pos;
            idle(&mut game, 75);
            assert_eq!(game.enemies[0].pos, origin);
            assert_eq!(game.enemies[0].windup, 0.);
            game.yaw = std::f32::consts::PI;
            game.step(InputFrame::default(), DT);
            assert!(
                game.events
                    .iter()
                    .any(|e| matches!(e, EventFx::Warning(..)))
            );
            game.yaw = 0.;
            idle(&mut game, 25);
            assert!(game.enemies[0].windup > 0.5);
            assert_eq!(game.hp, 100);
            for _ in 0..40 {
                game.step(
                    InputFrame {
                        movement: if dodge { Vec2::X } else { Vec2::ZERO },
                        ..default()
                    },
                    DT,
                );
            }
            assert_eq!(game.hp == 100, dodge);
            assert!(game.enemies[0].recovery > 1.);
        }
    }

    #[test]
    fn widow_eye_and_forelimbs_resolve_different_hits() {
        for (zone, point) in [
            (Zone::Head, vec3(0., 0.993, 0.697)),
            (Zone::Left, vec3(0.87, 0.64, 0.50)),
            (Zone::Right, vec3(-0.87, 0.64, 0.50)),
        ] {
            let mut game = single_target(Kind::Widow, 6.);
            shoot_at(&mut game, point, false);
            let enemy = &game.enemies[0];
            assert_eq!(enemy.last, zone);
            assert_eq!(
                enemy.wounds[zone as usize],
                if zone == Zone::Head { 44 } else { 22 }
            );
        }
    }
}
