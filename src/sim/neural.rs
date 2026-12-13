//! Guard timing, stored charge and the costs of sustaining Neural Collapse.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Enter,
    Leave,
    Absorb,
    Parry,
    Blight,
    Burst,
    Revive,
    Denied,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flavor {
    #[default]
    Flux,
    Blight,
    Nova,
    Return,
}

pub struct Neural {
    pub active: bool,
    pub blend: f32,
    pub lock: f32,
    pub corruption: i32,
    pub charge: f32,
    pub shield: f32,
    pub guarding: bool,
    pub parry: f32,
    pub upgrades: u16,
    pub trials: u8,
    pub gear: usize,
    pub revived: bool,
    held: bool,
    rearm: f32,
    recharge: f32,
    // Remember the shooter of a parryable bolt even if they move behind us.
    origins: Vec<(u32, u32)>,
}

impl Default for Neural {
    fn default() -> Self {
        Self {
            active: false,
            blend: 0.,
            lock: 0.,
            corruption: 0,
            charge: 0.40,
            shield: 1.,
            guarding: false,
            parry: 0.,
            upgrades: 0,
            trials: 0,
            gear: 0,
            revived: false,
            held: false,
            rearm: 0.,
            recharge: 0.,
            origins: Vec::new(),
        }
    }
}

impl Neural {
    pub(super) fn upgraded(&self, bit: u8) -> bool {
        self.upgrades & (1 << bit) != 0
    }
    pub(super) fn trial(&self, bit: u8) -> bool {
        self.trials & (1 << bit) != 0
    }
    pub(super) fn gear(&self, id: usize) -> bool {
        self.active && self.gear == id
    }

    pub(super) fn gain(&mut self, amount: f32) {
        let rate = if self.upgraded(2) { 1.35 } else { 1. };
        self.charge = (self.charge + amount * rate).min(1.);
    }

    fn capacity(&self) -> i32 {
        if self.upgraded(0) { 120 } else { 100 }
    }

    pub(super) fn healing(&self, amount: i32) -> i32 {
        if self.trial(1) {
            (amount + 1) / 2
        } else {
            amount
        }
    }

    pub(super) fn aggression(&self) -> f32 {
        1. + 0.19 * self.blend + if self.trial(0) { 0.20 } else { 0. }
    }

    fn guard(&mut self, held: bool, dt: f32) {
        self.rearm = (self.rearm - dt).max(0.);
        self.parry = (self.parry - dt).max(0.);
        self.guarding = held && self.shield > 0.;
        if self.guarding {
            if !self.held && self.rearm == 0. {
                self.parry = if self.upgraded(4) { 0.30 } else { 0.20 };
                self.rearm = 0.42;
            }
            let capacity = if self.upgraded(1) { 4.35 } else { 3. };
            let drain = if self.gear(1) { 1.5 } else { 1. };
            self.shield = (self.shield - dt * drain / capacity).max(0.);
            self.recharge = 0.55;
        } else {
            self.parry = 0.;
            if !held {
                self.recharge = (self.recharge - dt).max(0.);
                if self.recharge == 0. {
                    self.shield = (self.shield + dt * 0.39).min(1.);
                }
            }
        }
        self.held = held;
    }

    pub fn ring_count(&self) -> i32 {
        if self.active { 28 } else { 20 }
    }
    pub fn fan(&self, kind: Kind) -> i32 {
        if kind == Kind::Boss {
            2 + i32::from(self.active)
        } else {
            i32::from(self.active)
        }
    }
    pub fn flavor(&self, source: &Enemy, index: i32) -> Flavor {
        let sequence = (source.salvo as i32 + index).rem_euclid(4);
        match sequence {
            1 => Flavor::Nova,
            3 => Flavor::Blight,
            2 if self.active => Flavor::Nova,
            _ => Flavor::Flux,
        }
    }

    pub(super) fn projectile(
        &mut self,
        source: &Enemy,
        id: u32,
        pos: Vec3,
        vel: Vec3,
        index: i32,
    ) -> Bolt {
        let flavor = self.flavor(source, index);
        if flavor == Flavor::Nova {
            self.origins.push((id, source.id));
        }
        Bolt {
            id,
            pos,
            vel: vel * (1. + 0.12 * self.blend),
            flavor,
        }
    }
}

impl Game {
    pub fn max_hp(&self) -> i32 {
        (self.neural.capacity() - self.neural.corruption).max(40)
    }

    pub(super) fn heal(&mut self, amount: i32) {
        if self.hp > 0 {
            self.hp = (self.hp + self.neural.healing(amount)).min(self.max_hp());
        }
    }

    pub(super) fn pulse_controls(&mut self, input: &InputFrame) {
        let forced = self.neural.trial(2);
        if forced {
            self.neural.active = true;
        }
        if input.collapse {
            let signal = if forced || self.neural.lock > 0. {
                Signal::Denied
            } else {
                self.neural.active = !self.neural.active;
                self.neural.lock = 8.;
                if self.neural.active {
                    Signal::Enter
                } else {
                    Signal::Leave
                }
            };
            self.events.push(EventFx::Neural(signal));
        }
        if input.release {
            if self.neural.charge >= 1. {
                self.burst();
            } else {
                self.events.push(EventFx::Neural(Signal::Denied));
            }
        }
    }

    pub(super) fn pulse_tick(&mut self, held: bool, dt: f32) {
        let n = &mut self.neural;
        n.lock = (n.lock - dt).max(0.);
        n.blend = (n.blend + if n.active { dt * 2. } else { -dt * 2. }).clamp(0., 1.);
        n.guard(held, dt);
        if self.wave != 3 {
            self.until_spawn -= dt * (n.aggression() - 1.);
        }
    }

    fn burst(&mut self) {
        self.neural.charge = 0.;
        self.neural.corruption = 0;
        self.events.push(EventFx::Neural(Signal::Burst));
        self.immunity = self.immunity.max(0.28);
        let layout = self.circuit.layout();
        self.bolts
            .retain(|b| b.flavor == Flavor::Return || b.pos.distance_squared(self.pos) > 144.);
        let bonus = if self.neural.gear(0) { 1.35 } else { 1. };
        for e in &mut self.enemies {
            if e.forming > 0. || (self.mission.shield && e.kind == Kind::Boss) {
                continue;
            }
            let center = e.center();
            let offset = center - self.pos;
            let distance = offset.length();
            if distance > 12. || !sightline(layout, self.pos.xz(), center.xz()) {
                continue;
            }
            let direction = offset.normalize_or_zero();
            let point = center - direction * 0.33;
            let scale = if e.kind == Kind::Boss { 1.75 } else { 1. };
            let power = (205. - distance * 8.) * scale * bonus;
            e.damage(
                Zone::Core,
                power.round() as i32,
                point,
                direction,
                self.time,
            );
            e.react(self.pos, Zone::Core, true);
            self.events
                .push(EventFx::Hit(point, Zone::Core, true, e.id));
        }
        self.reap();
    }

    fn reflect(&mut self, b: &mut Bolt) {
        let owner = self
            .neural
            .origins
            .iter()
            .find(|(id, _)| *id == b.id)
            .map(|&(_, e)| e);
        let reverse = -b.vel.normalize_or_zero();
        let target = self
            .enemies
            .iter()
            .filter(|e| {
                e.forming <= 0.
                    && e.hp > 0
                    && sightline(self.circuit.layout(), b.pos.xz(), e.pos.xz())
            })
            .max_by_key(|e| {
                let alignment = (e.center() - b.pos).normalize_or_zero().dot(reverse);
                (Some(e.id) == owner, (100. * alignment) as i32)
            });
        if let Some(enemy) = target {
            if let Some(pair) = self.neural.origins.iter_mut().find(|(id, _)| *id == b.id) {
                pair.1 = enemy.id;
            } else {
                self.neural.origins.push((b.id, enemy.id));
            }
            b.vel = (enemy.center() - b.pos).normalize_or(reverse) * 30.;
        } else {
            b.vel = reverse * 30.;
        }
        b.flavor = Flavor::Return;
        self.neural.gain(0.32);
        self.score += 50;
        self.events.push(EventFx::Neural(Signal::Parry));
    }

    fn return_step(&mut self, b: &mut Bolt, dt: f32) -> bool {
        let owner = self
            .neural
            .origins
            .iter()
            .find(|(id, _)| *id == b.id)
            .map(|&(_, e)| e);
        if let Some(e) = self
            .enemies
            .iter()
            .find(|e| Some(e.id) == owner && e.hp > 0)
        {
            b.vel = (e.center() - b.pos).normalize_or(b.vel.normalize_or_zero()) * 30.;
        }
        let dir = b.vel.normalize_or_zero();
        let mut distance = scenery(self.circuit.layout(), b.pos, dir);
        let advance = b.vel.length() * dt;
        let mut contact = None;
        for (i, e) in self.enemies.iter().enumerate() {
            if e.hp <= 0 || e.forming > 0. || e.center().distance_squared(b.pos) > 25. {
                continue;
            }
            if let Some((t, zone, _)) = e.rig(self.time).intersect(e, b.pos, dir, self.time)
                && t <= advance
                && t < distance
            {
                distance = t;
                contact = Some((i, zone));
            }
        }
        if let Some((i, zone)) = contact {
            let e = &mut self.enemies[i];
            if !self.mission.shield || e.kind != Kind::Boss {
                let point = b.pos + dir * distance;
                let power = if self.neural.gear(0) { 189 } else { 140 };
                e.damage(zone, power, point, dir, self.time);
                e.react(self.pos, zone, true);
                self.events.push(EventFx::Hit(point, zone, true, e.id));
                self.reap();
            }
            return false;
        }
        if distance <= advance || advance == 0. {
            return false;
        }
        b.pos += b.vel * dt;
        true
    }

    pub(super) fn advance_bolts(&mut self, dt: f32) {
        if self.bolts.is_empty() {
            self.neural.origins.clear();
            return;
        }
        let mut damage = 0;
        let mut blight = false;
        let mut bolts = std::mem::take(&mut self.bolts);
        bolts.retain_mut(|b| {
            if b.flavor == Flavor::Return {
                return self.return_step(b, dt);
            }
            let travel = b.vel * dt;
            if scenery(self.circuit.layout(), b.pos, travel.normalize_or_zero()) <= travel.length()
            {
                return false;
            }
            b.pos += travel;
            b.vel *= (-0.045 * dt).exp();
            let delta = b.pos - self.pos;
            if self.neural.guarding && (delta + Vec3::Y * 0.46).length_squared() <= 1.55 * 1.55 {
                if b.flavor == Flavor::Flux {
                    self.neural.gain(0.25);
                    self.score += 25;
                    self.events.push(EventFx::Neural(Signal::Absorb));
                    return false;
                }
                if b.flavor == Flavor::Nova && self.neural.parry > 0. {
                    self.reflect(b);
                    return true;
                }
            }
            if delta.xz().length() < 0.63 && (-EYE..0.3).contains(&delta.y) {
                let relative = b.vel - self.trail.velocity;
                let path = relative.xz().normalize_or_zero();
                let graze = (delta.xz().perp_dot(path) / 0.63).abs().min(1.);
                let direct = (1. - graze * graze).sqrt();
                let height = (1. - (-delta.y - 0.75).max(0.) * 0.4).clamp(0.6, 1.);
                let force = (relative.length() / 10.).clamp(0.6, 1.25);
                damage = damage.max(((5. + 7. * direct) * height * force).round() as i32);
                blight |= b.flavor == Flavor::Blight;
                return false;
            }
            true
        });
        self.neural
            .origins
            .retain(|(id, _)| bolts.iter().any(|b| b.id == *id));
        self.bolts = bolts;
        if damage > 0 && self.immunity <= 0. {
            if blight {
                let penalty = if self.neural.gear(2) { 18 } else { 10 };
                self.neural.corruption =
                    (self.neural.corruption + penalty).min(self.neural.capacity() - 40);
                self.events.push(EventFx::Neural(Signal::Blight));
            }
            self.hurt(damage);
            self.hp = self.hp.min(self.max_hp());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1. / 60.;

    fn incoming(g: &mut Game, flavor: Flavor) {
        g.next_id += 1;
        g.bolts.push(Bolt {
            id: g.next_id,
            flavor,
            pos: g.pos - Vec3::Z * 0.7,
            vel: Vec3::Z * 10.,
        });
    }

    fn hold(g: &mut Game, frames: usize) {
        for _ in 0..frames {
            g.step(
                InputFrame {
                    guard: true,
                    ..default()
                },
                DT,
            );
        }
    }

    #[test]
    fn flux_fills_charge_and_guard_exhausts_until_released() {
        let mut game = Game::new();
        incoming(&mut game, Flavor::Flux);
        hold(&mut game, 1);
        assert!(game.bolts.is_empty());
        assert_eq!(game.hp, 100);
        assert!((game.neural.charge - 0.65).abs() < 1e-4);
        assert!(
            game.events
                .iter()
                .any(|e| matches!(e, EventFx::Neural(Signal::Absorb)))
        );
        hold(&mut game, 190);
        assert!(!game.neural.guarding);
        incoming(&mut game, Flavor::Flux);
        hold(&mut game, 2);
        assert!(game.hp < 100);
        for _ in 0..60 {
            game.step(InputFrame::default(), DT);
        }
        assert!(game.neural.shield > 0.);
    }

    #[test]
    fn parry_returns_to_the_launcher_not_the_nearest_target() {
        let mut g = Game::new();
        g.enemies.clear();
        g.spawn(Kind::Ice, vec3(0., 0., 8.));
        g.spawn(Kind::Wraith, vec3(4., 3., 6.));
        let owner = g.enemies[1].id;
        let bolt = g
            .neural
            .projectile(&g.enemies[1], 93, g.pos - Vec3::Z, Vec3::Z * 10., 1);
        assert_eq!(bolt.flavor, Flavor::Nova);
        g.bolts.push(bolt);
        hold(&mut g, 1);
        assert!(
            g.events
                .iter()
                .any(|e| matches!(e, EventFx::Neural(Signal::Parry)))
        );
        assert_eq!(g.bolts[0].flavor, Flavor::Return);
        assert!(g.bolts[0].vel.x > 0.);
        hold(&mut g, 22);
        assert!(g.bolts.is_empty());
        assert!(g.neural.origins.is_empty());
        assert!(g.enemies.iter().all(|e| e.id != owner));
        assert_eq!(g.enemies[0].hp, 110);
        assert_eq!(g.kills, 1);
        assert_eq!(g.hp, 100);
    }

    #[test]
    fn holding_guard_cannot_repeat_a_parry() {
        let mut normal = Game::new();
        let mut upgraded = Game::new();
        upgraded.neural.upgrades = 1 << 4;
        for g in [&mut normal, &mut upgraded] {
            hold(g, 14);
            incoming(g, Flavor::Nova);
            hold(g, 2);
        }
        assert!(normal.hp < 100);
        assert_eq!(upgraded.hp, 100);
        assert!(upgraded.bolts.iter().any(|b| b.flavor == Flavor::Return));
        normal.step(InputFrame::default(), DT);
        hold(&mut normal, 1);
        assert_eq!(normal.neural.parry, 0.);
    }

    #[test]
    fn blight_pierces_guard_and_only_a_full_burst_cleanses() {
        let mut g = Game::new();
        g.enemies.clear();
        incoming(&mut g, Flavor::Blight);
        hold(&mut g, 1);
        assert_eq!(g.max_hp(), 90);
        g.heal(80);
        assert_eq!(g.hp, 90);
        g.step(
            InputFrame {
                release: true,
                ..default()
            },
            DT,
        );
        assert_eq!(g.neural.corruption, 10);
        assert!(
            g.events
                .iter()
                .any(|e| matches!(e, EventFx::Neural(Signal::Denied)))
        );
        g.neural.charge = 1.;
        incoming(&mut g, Flavor::Blight);
        g.step(
            InputFrame {
                release: true,
                ..default()
            },
            DT,
        );
        assert_eq!(g.neural.charge, 0.);
        assert_eq!(g.max_hp(), 100);
        assert!(g.bolts.is_empty());
    }

    #[test]
    fn discharge_respects_cover_and_tethers() {
        let mut g = Game::new();
        g.enemies.clear();
        g.pos.x = 8.;
        g.spawn(Kind::Ice, vec3(8., 0., 3.));
        g.spawn(Kind::Ice, vec3(11., 0., 9.));
        g.neural.charge = 1.;
        g.step(
            InputFrame {
                release: true,
                ..default()
            },
            DT,
        );
        assert_eq!(g.kills, 1);
        assert_eq!(g.enemies[0].hp, 110);
        let mut boss = Game::level(3);
        boss.enemies[0].pos.z = 5.;
        boss.enemies[0].hp = 1640;
        boss.burst();
        assert_eq!(boss.enemies[0].hp, 1600);
        boss.advance_mission(DT);
        assert!(boss.mission.shield);
        boss.burst();
        assert_eq!(boss.enemies[0].hp, 1600);
    }

    #[test]
    fn upgrades_and_trials_preserve_caps_and_allow_one_revive() {
        let mut g = Game::new();
        g.neural.upgrades = 0b111111;
        g.neural.trials = 0b111;
        assert_eq!(g.max_hp(), 120);
        g.hp = 40;
        g.heal(30);
        assert_eq!(g.hp, 55);
        g.neural.gain(0.20);
        assert!((g.neural.charge - 0.67).abs() < 0.001);
        for _ in 0..3 {
            g.step(
                InputFrame {
                    jump: true,
                    collapse: true,
                    ..default()
                },
                DT,
            );
        }
        assert_eq!(g.jumps, 3);
        assert!(g.neural.active && g.neural.aggression() > 1.2);
        hold(&mut g, 210);
        assert!(g.neural.guarding);
        g.hurt(150);
        assert_eq!(g.hp, 60);
        assert!(g.neural.revived);
        g.immunity = 0.;
        g.hurt(150);
        assert_eq!(g.hp, 0);
    }

    #[test]
    fn collapse_locks_for_eight_seconds_and_changes_reinforcement_fire() {
        for rate in [30, 60, 144] {
            let mut g = Game::new();
            let dt = 1. / rate as f32;
            let toggle = || InputFrame {
                collapse: true,
                ..default()
            };
            g.step(toggle(), dt);
            assert!(g.neural.active);
            for _ in 0..7 * rate {
                g.step(InputFrame::default(), dt);
            }
            g.step(toggle(), dt);
            assert!(g.neural.active);
            for _ in 0..rate {
                g.step(InputFrame::default(), dt);
            }
            g.step(toggle(), dt);
            assert!(!g.neural.active);
        }
        let mut g = Game::level(2);
        g.neural.active = true;
        let w = &mut g.enemies[0];
        w.ranged = true;
        w.windup = 0.999;
        g.foes(DT);
        assert_eq!(g.bolts.len(), 3);
        for flavor in [Flavor::Nova, Flavor::Flux, Flavor::Blight] {
            assert!(g.bolts.iter().any(|b| b.flavor == flavor));
        }
    }

    #[test]
    fn each_gear_has_a_cost_and_bonus() {
        let mut g = Game::new();
        g.neural.active = true;
        g.enemies[0].pos = vec3(0., 0., 6.);
        g.enemies[0].yaw = 0.;
        g.shoot(false);
        assert_eq!(g.hp, 99);
        assert!(g.enemies[0].wounds[Zone::Head as usize] > 44);
        g.hp = 1;
        g.yaw = std::f32::consts::PI;
        g.shoot(true);
        assert_eq!(g.hp, 1);
        let mut dash = Game::new();
        dash.neural.active = true;
        dash.neural.gear = 1;
        dash.dash = 0.;
        hold(&mut dash, 66);
        assert_eq!(dash.dash, 1.);
        hold(&mut dash, 65);
        assert_eq!(dash.neural.shield, 0.);
        let mut harvest = Game::new();
        harvest.neural.active = true;
        harvest.neural.gear = 2;
        harvest.enemies[0].hp = 0;
        harvest.reap();
        assert!((harvest.neural.charge - 0.65).abs() < 0.001);
        incoming(&mut harvest, Flavor::Blight);
        hold(&mut harvest, 1);
        assert_eq!(harvest.neural.corruption, 18);
    }
}
