//! Learn a few habits for the current encounter. A committed move cannot track a dodge.
use super::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Standard,
    Rush,
    Scythe,
    Spiral,
    Quake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Deflect,
    Break,
    Crash,
    Land,
    Shear,
    Veil,
}

#[derive(Default)]
pub(super) struct Habits {
    pub dodge_bias: f32,
    pub caution: f32,
    pub height: f32,
    shielding: f32,
}
impl Habits {
    pub fn dodge(&mut self, x: f32) {
        self.dodge_bias = self.dodge_bias * 0.52 + x.clamp(-1., 1.) * 0.48;
    }
    pub fn sample(&mut self, dt: f32, y: f32, shooting: bool, guard: bool) {
        self.dodge_bias *= (-0.092 * dt).exp();
        for (v, stimulus, decay) in [
            (&mut self.height, y > EYE + 1.2, 1.44),
            (&mut self.caution, shooting, 1.05),
            (&mut self.shielding, guard, 1.28),
        ] {
            *v += (f32::from(stimulus) - *v) * (1. - (-decay * dt).exp());
        }
    }
}

#[derive(Default)]
pub(super) struct Technique {
    next: Style,
    pub cooldown: f32,
    pub yaw: f32,
    lock: Vec3,
    bias: Vec2,
    count: u32,
    volley: u8,
    start: Vec3,
    duration: f32,
    wave: f32,
    site: Vec3,
    wave_hit: bool,
}
pub(super) struct Cast<'a> {
    pub neural: &'a mut neural::Neural,
    pub events: &'a mut Vec<EventFx>,
    pub bolts: &'a mut Vec<Bolt>,
    pub next_id: &'a mut u32,
}
impl Enemy {
    pub(super) fn can_reach(&mut self, ctx: &Context, shield: bool) -> bool {
        let d = self.pos.xz().distance(ctx.target.xz());
        self.technique.next = Style::Standard;
        if self.technique.cooldown > 0. || self.brace > 0.36 || self.evade.abs() > 0.6 {
            return false;
        }
        let clear = || {
            obstacle(
                ctx.layout.level,
                self.pos.xz(),
                ctx.target.xz(),
                self.radius(),
            )
            .is_none()
                && ctx
                    .layout
                    .route(self.pos.xz(), ctx.target.xz(), self.radius())
                    .distance(ctx.target.xz())
                    < 0.45
        };
        let range = self.sweep_range();
        self.technique.next = match self.kind {
            Kind::Ice
                if (4.4..12.6).contains(&d)
                    && ctx.target.y < 3.3
                    && self.impairment(Zone::Legs) < 0.72
                    && clear() =>
            {
                Style::Rush
            }
            Kind::Boss
                if !shield
                    && (self.technique.count > 0 || self.phase() == 2)
                    && (4.6..15.).contains(&d)
                    && (self.phase() >= 2 || ctx.target.y > 3.2)
                    && clear() =>
            {
                Style::Quake
            }
            Kind::Ice | Kind::Boss
                if d < range
                    && ctx.target.y < 2.85
                    && !shield
                    && (self.technique.count % 2 == 1
                        || ctx.guard
                        || d > if self.kind == Kind::Ice { 2.05 } else { 3.25 }) =>
            {
                Style::Scythe
            }
            _ => Style::Standard,
        };
        self.technique.next != Style::Standard
    }

    pub(super) fn choose_style(&mut self, target: Vec3, yaw: f32, habits: &Habits, collapse: bool) {
        let t = &mut self.technique;
        self.style = t.next;
        if self.kind == Kind::Wraith
            && t.cooldown <= 0.
            && (collapse || self.salvo % 2 == 1 || habits.shielding > 0.4 || habits.caution > 0.82)
        {
            self.style = Style::Spiral;
        }
        t.next = Style::Standard;
        t.count = t.count.wrapping_add(1);
        let right = vec2(yaw.cos(), -yaw.sin());
        t.bias = right
            * habits.dodge_bias
            * if self.style == Style::Quake {
                2.8
            } else {
                1.85
            };
        t.lock = target;
        t.start = self.pos;
        t.yaw = self.yaw;
        if self.style != Style::Standard {
            t.cooldown = match self.style {
                Style::Quake => 5.1,
                Style::Rush => 3.85,
                Style::Spiral => 3.5,
                _ => 2.7,
            };
        }
    }
    pub fn sweep_range(&self) -> f32 {
        if self.kind == Kind::Boss { 4.7 } else { 3.25 }
    }
    pub fn aim_point(&self) -> Vec3 {
        self.technique.lock
    }
    pub fn shock(&self) -> Option<(Vec3, f32)> {
        let t = &self.technique;
        (t.wave > 0.).then_some((t.site, 0.35 + t.wave * 13.))
    }
    pub fn guard_active(&self) -> bool {
        self.kind == Kind::Ice
            && self.brace > 0.54
            && self.windup <= 0.
            && self.stagger <= 0.
            && self.surge <= 0.
    }
    pub(super) fn defending(&self, dir: Vec3, zone: Zone) -> bool {
        self.guard_active()
            && matches!(zone, Zone::Core | Zone::Left | Zone::Right)
            && (Quat::from_rotation_y(self.yaw) * Vec3::Z).dot(-dir) > 0.54
    }
    pub(super) fn interrupt(&mut self) {
        if self.style == Style::Quake && self.surge > 0. {
            // Interrupting an airborne boss cancels its pulse but it must still land.
            self.technique.wave_hit = true;
        } else {
            self.surge = 0.;
        }
        self.brace = 0.;
        self.technique.next = Style::Standard;
    }
    fn sight_move(&mut self, ctx: &Context) {
        let t = &mut self.technique;
        let lead = if self.visible {
            (ctx.trail.velocity.xz() * 0.24).clamp_length_max(1.6)
        } else {
            Vec2::ZERO
        };
        let start = self.pos.xz();
        let predict = if matches!(self.style, Style::Scythe) {
            Vec2::ZERO
        } else {
            t.bias + lead
        };
        let mut aim = self.mind.last.xz() - start + predict;
        let len = aim.length();
        if self.style == Style::Rush {
            aim = aim.normalize_or_zero() * (len + 1.9).min(14.7);
        }
        if self.style == Style::Quake {
            aim = aim.clamp_length_max(15.);
        }
        if matches!(self.style, Style::Rush | Style::Quake) {
            // Shorten the painted lane to the last legal point for this body's footprint.
            let r = if self.kind == Kind::Boss { 0.86 } else { 0.5 };
            let mut lo = 0.;
            let mut hi = 1.;
            for _ in 0..10 {
                let f = (lo + hi) * 0.5;
                let p = start + aim * f;
                if obstacle(ctx.layout.level, start, p, r).is_none()
                    && ctx.layout.route(start, p, r).distance(p) < 0.015
                {
                    lo = f;
                } else {
                    hi = f;
                }
            }
            aim *= lo;
        }
        t.lock = vec3(start.x + aim.x, self.mind.last.y, start.y + aim.y);
        t.yaw = aim.x.atan2(aim.y);
        self.mind.aim = Some(t.lock);
    }
    pub(super) fn special(&mut self, ctx: &Context, cast: &mut Cast, dt: f32) -> i32 {
        if self.windup > 0. {
            if self.windup < 0.42 || self.mind.aim.is_none() {
                self.sight_move(ctx);
            }
            let duration = match self.style {
                Style::Rush => 0.86,
                Style::Quake => 1.05,
                Style::Scythe => 0.78,
                Style::Spiral => 0.92,
                Style::Standard => return 0,
            };
            self.windup += dt / duration;
            if self.windup < 1. {
                return 0;
            }
            self.windup = 0.;
            self.motion.fire(self.cue());
            let t = &mut self.technique;
            t.start = self.pos;
            t.volley = 0;
            t.wave_hit = false;
            self.recovery = match self.kind {
                Kind::Boss => 1.53,
                Kind::Wraith => 2.5,
                _ => 1.34,
            };
            if self.style == Style::Scythe {
                self.mind.aim = None;
                cast.events.push(EventFx::Gesture(self.pos, Gesture::Shear));
                let diff = ctx.target.xz() - self.pos.xz();
                let facing = vec2(t.yaw.sin(), t.yaw.cos());
                return if self.visible
                    && diff.length() < self.sweep_range()
                    && ctx.target.y < EYE + 0.68
                    && diff.normalize_or_zero().dot(facing) > -0.23
                {
                    if self.kind == Kind::Boss { 21 } else { 13 }
                } else {
                    0
                };
            }
            self.surge = 1.;
            t.duration = match self.style {
                Style::Rush => ((t.lock - t.start).xz().length() / 21.).clamp(0.26, 0.75),
                Style::Quake => 0.63,
                _ => 0.62,
            };
            if self.style == Style::Quake {
                self.fan_next = false;
            }
        }
        let t = &self.technique;
        let delta = t.lock.xz() - t.start.xz();
        self.surge = (self.surge - dt / t.duration.max(0.001)).max(0.);
        let u = 1. - self.surge;
        let old = self.pos.xz();
        let mut amount = 0;
        match self.style {
            Style::Quake | Style::Rush => {
                let jump = self.style == Style::Quake;
                let s = if jump { u } else { u * u * (2. - u) };
                let step = t.start.xz() + s * delta - old;
                let radius = self.radius();
                slide(ctx.layout, &mut self.pos, step, radius);
                let actual = self.pos.xz() - old;
                if jump {
                    self.lift = 4. * 3.9 * u * (1. - u);
                    if self.surge == 0. {
                        self.technique.site = self.pos;
                        if self.technique.wave_hit {
                            cast.events
                                .push(EventFx::Gesture(self.pos + Vec3::Y * 0.4, Gesture::Break));
                        } else {
                            self.technique.wave = dt;
                            cast.events.push(EventFx::Gesture(self.pos, Gesture::Land));
                        }
                    }
                } else {
                    let fraction = ((ctx.target.xz() - old).dot(actual)
                        / actual.length_squared().max(0.000001))
                    .clamp(0., 1.);
                    let contact = old + actual * fraction;
                    let hits = contact.distance(ctx.target.xz()) < 1.13
                        && ctx.target.y < EYE + 1.16
                        && sightline(ctx.layout, contact, ctx.target.xz());
                    if hits || (actual - step).length() > 0.06 || self.surge == 0. {
                        self.surge = 0.;
                        self.relief = 0.48;
                        self.stagger = if hits { 0.14 } else { 0.53 };
                        self.knockback = -delta.normalize_or_zero() * 1.8;
                        cast.events.push(EventFx::Gesture(self.pos, Gesture::Crash));
                        if hits {
                            amount = (16. - 5. * self.impairment(Zone::Legs)) as i32;
                        }
                    }
                }
            }
            Style::Spiral => {
                let t = &self.technique;
                let hand = if self.id.is_multiple_of(2) { 1. } else { -1. };
                let side = vec2(t.yaw.cos(), -t.yaw.sin()) * hand;
                let goal = t.start.xz() + side * (u * PI).sin() * 2.28;
                let r = self.radius();
                slide(ctx.layout, &mut self.pos, goal - old, r);
                self.pos.y = t.start.y + 1.1 * (u * PI).sin();
                if u >= 0.227 * self.technique.volley as f32 && self.technique.volley < 5 {
                    let slot = self.technique.volley;
                    self.technique.volley += 1;
                    if sightline(ctx.layout, self.pos.xz(), self.technique.lock.xz()) {
                        let dir = (self.technique.lock - self.center()).normalize_or(Vec3::Z);
                        let axis = dir.cross(Vec3::Y).normalize_or(Vec3::X);
                        let angle = slot as f32 * TAU / 4. + hand * 0.37;
                        let radial = axis * angle.cos() + dir.cross(axis) * angle.sin();
                        let speed = if cast.neural.active { 13. } else { 11. };
                        let origin = self.center() + radial * 0.46;
                        let vel = (self.technique.lock
                            + radial * if slot == 2 { 0. } else { 1.03 }
                            - origin)
                            .normalize_or(dir)
                            * speed;
                        *cast.next_id += 1;
                        cast.bolts.push(cast.neural.projectile(
                            self,
                            *cast.next_id,
                            origin,
                            vel,
                            i32::from(slot),
                        ));
                    }
                }
                if self.surge == 0. {
                    self.salvo = self.salvo.wrapping_add(1);
                    self.relief = 0.9;
                }
            }
            _ => {}
        }
        if self.surge == 0. {
            self.mind.aim = None;
        }
        amount
    }

    pub(super) fn aftershock(&mut self, ctx: &Context, dt: f32) -> i32 {
        let Some((site, radius)) = self.shock() else {
            return 0;
        };
        let t = &mut self.technique;
        t.wave += dt;
        if radius > 8.2 {
            t.wave = 0.;
            return 0;
        }
        if t.wave_hit || ctx.target.y > EYE + 0.65 {
            return 0;
        }
        let distance = ctx.target.xz().distance(site.xz());
        if (distance - radius).abs() < 0.72 && sightline(ctx.layout, site.xz(), ctx.target.xz()) {
            t.wave_hit = true;
            return 19;
        }
        0
    }
}

impl Game {
    /// Isolated encounters use the campaign AI, with no progression or save writes.
    pub fn lab(index: usize) -> Self {
        use Kind::*;
        let mut g = Self::level(if index == 4 { 3 } else { 1 });
        g.drill = Some(index);
        g.enemies.clear();
        g.bolts.clear();
        g.circuit.open = [true, true];
        g.traversal.taken = true;
        g.pos = vec3(0., EYE, 9.8);
        let line: &[(Kind, Vec3)] = match index {
            1 => &[(Ice, vec3(0., 0., -2.2))],
            2 => &[(Wraith, vec3(-1., 3.38, -2.7))],
            3 => &[(Widow, vec3(0.95, 0., 2.84))],
            4 => &[(Boss, vec3(0., 0., -2.6))],
            _ => &[
                (Ice, vec3(-2.75, 0., -1.6)),
                (Widow, vec3(5.85, 0., -1.4)),
                (Wraith, vec3(-1.2, 3.3, -6.2)),
            ],
        };
        for &(kind, p) in line {
            g.spawn(kind, p);
            let e = g.enemies.last_mut().unwrap();
            if kind == Boss {
                e.hp = e.max_hp * 54 / 100;
                e.fan_next = true;
            }
            if kind == Wraith && index == 2 {
                e.salvo = 1;
            }
        }
        g.events.clear();
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenario(style: Style) -> Game {
        let mut g = Game::lab(match style {
            Style::Rush | Style::Scythe => 1,
            Style::Spiral => 2,
            Style::Quake => 4,
            Style::Standard => unreachable!(),
        });
        if style == Style::Scythe {
            g.enemies[0].pos.z = 7.3;
        }
        g
    }
    #[test]
    fn specials_commit_before_release_and_reward_the_correct_response() {
        for hz in [30, 60, 144] {
            let dt = 1. / hz as f32;
            for style in [Style::Rush, Style::Scythe, Style::Spiral, Style::Quake] {
                for active in [false, true] {
                    let mut g = scenario(style);
                    let mut lock = None;
                    let mut before_release = false;
                    let mut jumped = false;
                    let mut peak = 0f32;
                    let mut bolts = 0;
                    let window = if style == Style::Spiral { 4 } else { 3 };
                    for _ in 0..hz * window {
                        let e = &g.enemies[0];
                        let mut input = InputFrame {
                            guard: style == Style::Scythe,
                            ..default()
                        };
                        if e.windup >= 0.44 && e.style == style {
                            let point = *lock.get_or_insert(e.aim_point());
                            assert!(point.distance(e.aim_point()) < 0.0001);
                            before_release = true;
                        }
                        if before_release && active {
                            if matches!(style, Style::Rush | Style::Spiral) {
                                input.movement = Vec2::X;
                            }
                            if !jumped
                                && (style == Style::Scythe && e.windup > 0.75
                                    || style == Style::Quake && e.surge > 0. && e.surge < 0.38)
                            {
                                input.jump = true;
                                jumped = true;
                            }
                        }
                        g.step(input, dt);
                        peak = peak.max(g.enemies[0].lift);
                        bolts = bolts.max(g.bolts.len());
                        if g.hp < 100
                            || (style == Style::Scythe
                                && g.events
                                    .iter()
                                    .any(|ev| matches!(ev, EventFx::Gesture(_, Gesture::Shear))))
                        {
                            break;
                        }
                    }
                    assert!(before_release, "{style:?} at {hz} Hz");
                    if style == Style::Quake {
                        assert!((3.84..=3.91).contains(&peak));
                    }
                    if style == Style::Spiral {
                        assert!(bolts >= 4);
                    }
                    assert_eq!(g.hp == 100, active, "{style:?}, {hz} Hz, counter={active}");
                }
            }
        }
    }

    #[test]
    fn interrupted_rush_loses_momentum_and_a_limb_wound_limits_future_moves() {
        let mut g = scenario(Style::Rush);
        for _ in 0..145 {
            g.step(default(), 1. / 60.);
            if g.enemies[0].surge > 0. {
                break;
            }
        }
        let e = &mut g.enemies[0];
        assert!(e.surge > 0.);
        e.react(g.pos, Zone::Legs, false);
        assert_eq!(e.surge, 0.);
        assert!(e.stagger > 0.);
        e.wounds[Zone::Legs as usize] = 32;
        e.technique.cooldown = 0.;
        for _ in 0..120 {
            g.step(default(), 1. / 60.);
            let e = &g.enemies[0];
            assert!(!(e.style == Style::Rush && (e.windup > 0. || e.surge > 0.)));
        }
    }

    #[test]
    fn an_ice_guard_has_open_flanks_and_does_not_cover_the_legs() {
        let mut g = Game::lab(1);
        let e = &mut g.enemies[0];
        e.brace = 1.;
        assert!(e.defending(Vec3::NEG_Z, Zone::Core));
        assert!(!e.defending(Vec3::Z, Zone::Core));
        assert!(!e.defending(Vec3::NEG_Z, Zone::Legs));
        assert!(!e.defending(Vec3::NEG_Z, Zone::Head));
    }
}
