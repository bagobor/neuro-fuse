//! Perception, formation steering, and short-term motion history for combat.
use super::*;

#[derive(Default)]
pub(super) struct Trail {
    pub velocity: Vec3,
    pub fire: f32,
    moving: f32,
}

impl Trail {
    pub fn sample(&mut self, delta: Vec3, dt: f32) {
        let actual = (delta / dt).clamp_length_max(12.);
        self.velocity = self.velocity.lerp(actual, 1. - (-8. * dt).exp());
        self.moving += (actual.xz().length().min(8.) / 8. - self.moving) * dt * 2.;
        self.fire = (self.fire - dt).max(0.);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Role {
    Chase,
    Flank,
    Hover,
    Guard,
    Retreat,
}

// A step is chosen once from available floor space. Steering cannot reverse it mid-stride.
#[derive(Clone, Copy)]
struct Sidestep {
    direction: Vec2,
    duration: f32,
    remaining: f32,
    lift: f32,
}

impl Sidestep {
    fn weight(self) -> f32 {
        let phase = 1. - self.remaining / self.duration;
        (phase / 0.19).min((1. - phase) / 0.30).clamp(0., 1.)
    }
}

pub(super) struct Mind {
    pub(super) last: Vec3,
    motion: Vec3,
    unseen: f32,
    search_time: Option<f32>,
    pressure: f32,
    guard_time: f32,
    next_guard: f32,
    step: Option<Sidestep>,
    next_step: f32,
    climb: f32,
    pub(super) hunt: widow::Hunt,
    pub aim: Option<Vec3>,
    lane: f32,
    role: Role,
    retreat: Vec2,
    retreat_time: f32,
    next_cover: f32,
}

impl Mind {
    pub fn new(target: Vec3, lane: f32) -> Self {
        Self {
            last: target,
            motion: Vec3::ZERO,
            unseen: 0.,
            search_time: None,
            pressure: 0.,
            guard_time: 0.,
            next_guard: 0.,
            step: None,
            next_step: 0.,
            climb: 0.,
            hunt: widow::Hunt::default(),
            aim: None,
            lane,
            role: Role::Chase,
            retreat: Vec2::ZERO,
            retreat_time: 0.,
            next_cover: 0.,
        }
    }

    // A spotter relays position, never an aim lock. Once sight is broken,
    // only a loud nearby shot can refresh the track.
    fn observe(&mut self, ctx: &Context, visible: bool, dt: f32, position: Vec3) {
        self.next_cover -= dt;
        self.retreat_time -= dt;
        self.next_guard -= dt;
        self.guard_time -= dt;
        self.next_step -= dt;
        if let Some(step) = &mut self.step {
            step.remaining -= dt;
            if step.remaining <= 0. {
                self.step = None;
            }
        }
        let sound =
            (ctx.trail.fire > 0.37 && position.distance(ctx.target) < 17.).then_some(ctx.target);
        if visible {
            self.last = ctx.target;
            self.motion = self.motion.lerp(ctx.trail.velocity, 1. - (-7. * dt).exp());
        } else if let Some(point) = ctx.report.or(sound) {
            self.last = point;
            self.motion = Vec3::ZERO;
        } else {
            self.unseen += dt;
            if let Some(t) = &mut self.search_time {
                *t += dt;
            }
            return;
        }
        self.search_time = None;
        self.unseen = 0.;
    }

    fn investigate(&mut self, distance: f32, id: u32, post: Post) -> Vec2 {
        if self.unseen > 1.4 && distance < 1.7 && self.search_time.is_none() {
            self.search_time = Some(0.);
        }
        let center = self.last.xz();
        let Some(t) = self.search_time else {
            return center;
        };
        let lane = match post {
            Post::Wing(v) | Post::Overwatch(v) => v,
            _ => Vec2::from_angle((id % 7) as f32 * 0.898),
        };
        // Sweep once, then watch a different exit from the next member.
        let heading = match (t / 1.42) as usize {
            0 => self.motion.xz().normalize_or(lane),
            1 => lane.perp() * self.lane,
            2 => -lane.perp() * self.lane,
            _ => lane,
        };
        center + heading * 3.7
    }

    fn predicted(&self, travel: f32, focus: f32) -> Vec3 {
        // Prediction expires when the player breaks line of sight.
        let lead = (travel * focus).min(0.65);
        let aim = self.motion * lead * (1. - self.unseen * 2.).max(0.);
        self.last + aim.with_y(aim.y.clamp(-0.6, 0.9))
    }
}

pub(super) struct Context<'a> {
    pub layout: map::Layout,
    pub time: f32,
    pub target: Vec3,
    pub look: Vec3,
    pub weapon: Weapon,
    pub trail: &'a Trail,
    pub report: Option<Vec3>,
    pub follow: Option<u32>,
    pub dodge_bias: f32,
    pub caution: f32,
    pub guard: bool,
}

#[derive(Default)]
pub(super) struct Group {
    pub repulsion: Vec2,
    pub support: bool,
    pub committed: usize,
}

impl Group {
    pub fn sense<'a>(
        actor: &Enemy,
        others: impl Iterator<Item = &'a Enemy>,
        ctx: &Context,
    ) -> Self {
        let mut group = Self::default();
        let own = actor.pos.xz().distance(actor.mind.last.xz());
        let space = if ctx.trail.fire > 0. && ctx.weapon != Weapon::Pulse {
            4.5
        } else {
            2.4
        };
        for other in others {
            if other.forming > 0. {
                continue;
            }
            let offset = actor.pos.xz() - other.pos.xz();
            let gap = offset.length();
            if other.windup > 0. && other.pos.distance(ctx.target) < 17. {
                group.committed += 1;
            }
            if other.kind == Kind::Wraith || actor.kind == Kind::Wraith {
                continue;
            }
            if gap < 15. && other.pos.xz().distance(actor.mind.last.xz()) < own {
                group.support = true;
            }
            if gap < space {
                group.repulsion += offset.normalize_or_zero() * (1. - gap / space);
            }
        }
        group
    }
}

impl Enemy {
    pub(super) fn face(&mut self, ctx: &Context, visible: bool, dt: f32) -> f32 {
        self.mind.observe(ctx, visible, dt, self.pos);
        self.reaction(ctx, visible, dt);
        let mut offset = self.mind.aim.unwrap_or(self.mind.last) - self.pos;
        if self.mind.search_time.is_some() && self.velocity.xz().length_squared() > 0.8 {
            offset = self.velocity;
        }
        let yaw = offset.x.atan2(offset.z) - self.yaw;
        let turn = if self.stagger > 0. {
            1.5
        } else if self.kind == Kind::Boss {
            4.5
        } else {
            7.0
        };
        self.yaw += yaw.sin().atan2(yaw.cos()).clamp(-turn * dt, turn * dt);
        yaw.cos()
    }

    pub(super) fn lock_on(&mut self, ctx: &Context) {
        let boss = self.kind == Kind::Boss;
        let speed = if boss { 13. } else { 10. };
        let travel = self.center().distance(self.mind.last) / speed;
        let focus = if boss { 0.56 } else { 0.37 } * (0.7 + 0.3 * ctx.trail.moving);
        self.mind.aim = Some(if self.ranged {
            let predicted = self.mind.predicted(travel, focus);
            // The player can bait this lead by changing direction after lock.
            let side = ctx.look.xz().normalize_or_zero().perp();
            let bias = if self.visible {
                ctx.dodge_bias * travel.min(1.) * 0.92
            } else {
                0.
            };
            predicted + vec3(side.x, 0., side.y) * bias
        } else {
            self.mind.predicted(0.12, 0.45)
        });
    }

    fn reaction(&mut self, ctx: &Context, visible: bool, dt: f32) {
        let ready = self.windup == 0. && self.lunge == Vec2::ZERO && self.surge <= 0.;
        // Start folding the arms during the last frames of a small recoil.
        // A heavy stagger still exposes the chest throughout the recovery.
        let can_block = ready && (self.stagger <= 0. || (!self.heavy && self.stagger < 0.1));
        let delta = self.center() - ctx.target;
        let pinned =
            visible && ctx.trail.fire > 0.238 && ctx.look.dot(delta.normalize_or_zero()) > 0.955;
        self.mind.pressure =
            (self.mind.pressure + if pinned { dt } else { -1.9 * dt }).clamp(0., 0.55);
        if !can_block
            || !visible
            || self.exposed()
            || self.impairment(Zone::Left) + self.impairment(Zone::Right) > 1.32
        {
            self.mind.guard_time = 0.;
        } else if self.kind == Kind::Ice
            && self.mind.next_guard <= 0.
            && self.mind.pressure >= 0.195 - ctx.caution * 0.012
            && delta.xz().length() > 4.
            && self.mind.retreat_time <= 0.
            && self.mind.step.is_none()
            && ctx.follow != Some(self.id)
        {
            self.mind.guard_time = 0.74;
            self.mind.next_guard = 4.2;
            self.mind.next_step = self.mind.next_step.max(1.55);
            self.recovery = self.recovery.max(1.17);
        }
        let braced = self.mind.guard_time > 0. && delta.xz().length() > 2.6;
        self.brace = (self.brace + if braced { dt * 7.3 } else { -dt * 7.8 }).clamp(0., 1.);
        if !ready || self.stagger > 0. {
            self.mind.step = None;
            self.mind.climb *= (-dt * 8.).exp();
        }
        let right = vec2(self.yaw.cos(), -self.yaw.sin());
        let lean = if let Some(step) = self.mind.step {
            step.direction.dot(right) * step.weight()
        } else {
            (self.velocity.xz().dot(right) * 0.10).clamp(-0.39, 0.39)
        };
        self.evade += (lean - self.evade) * (1. - (-dt * 14.).exp());
    }

    pub(super) fn can_step(&self, ctx: &Context, delta: Vec2) -> bool {
        let from = self.pos.xz();
        let target = from + delta;
        let mut dest = self.pos + vec3(delta.x, 0., delta.y);
        ctx.layout.constrain(&mut dest, self.radius());
        dest.xz().distance_squared(target) < 0.0064
            && wall(ctx.layout, from, delta) >= 1.
            && obstacle(ctx.layout.level, from, target, self.radius()).is_none()
    }

    // Sample both shoulders of a column as well as its far side. A short,
    // clear route to a blind spot takes precedence over a perfect hiding place.
    fn cover(&self, ctx: &Context, radius: f32) -> Option<Vec2> {
        let origin = self.pos.xz();
        let threat = self.mind.last.xz();
        let mut best = None;
        for &(x, z) in pillars(ctx.layout.level) {
            let pillar = vec2(x, z);
            if origin.distance_squared(pillar) > 100. {
                continue;
            }
            let away = (pillar - threat).normalize_or_zero();
            for bias in [0., self.mind.lane * 0.63, -self.mind.lane * 0.63] {
                let bearing = away + away.perp() * bias;
                let point = pillar
                    + bearing * ((RADIUS + radius + 0.18) / bearing.abs().max_element().max(0.1));
                let delta = point - origin;
                let d = delta.length();
                if d > 6.2 || !self.can_step(ctx, delta) || sightline(ctx.layout, threat, point) {
                    continue;
                }
                if best.is_none_or(|(_, cost)| d < cost) {
                    best = Some((point, d));
                }
            }
        }
        best.map(|(p, _)| p)
    }

    fn evade_pressure(&mut self, ctx: &Context, forward: Vec2, distance: f32, wing_loss: f32) {
        let flying = self.kind == Kind::Wraith;
        let ice = self.kind == Kind::Ice;
        if (!flying && !ice)
            || self.mind.next_step > 0.
            || self.mind.step.is_some()
            || self.brace > 0.
            || self.mind.retreat_time > 0.
            || ctx.follow == Some(self.id)
            || distance < 3.2
        {
            return;
        }
        // A shot exposes the Wraith. It crosses while recharging, then has to
        // settle before aiming again. Sentries can evade only between blocks.
        let after_shot = flying && self.recovery > 1.80 && self.salvo > 0;
        let threatened = self.mind.pressure > if flying { 0.108 } else { 0.19 };
        if !after_shot && !(threatened && (flying || self.mind.next_guard > 0.)) {
            return;
        }
        let right = vec2(self.yaw.cos(), -self.yaw.sin());
        let lateral = match self.post {
            Post::Wing(v) | Post::Overwatch(v) => v.dot(right),
            _ => self.mind.lane,
        };
        let sidestep = if ctx.dodge_bias.abs() > 0.43 {
            let preferred = ctx.look.xz().normalize_or_zero().perp() * ctx.dodge_bias;
            preferred.dot(right)
        } else {
            lateral
        };
        let duration = if flying { 0.68 } else { 0.42 };
        let reach = if flying { 4.8 - 1.4 * wing_loss } else { 2.4 };
        let turn = if flying && distance < 7. { -0.5 } else { 0.36 };
        for sign in [sidestep.signum(), -sidestep.signum()] {
            let direction = (right * sign + forward * turn).normalize_or_zero();
            if self.can_step(ctx, direction * reach) {
                self.mind.step = Some(Sidestep {
                    direction,
                    duration,
                    remaining: duration,
                    lift: if distance > 8. { -1.64 } else { 2.16 },
                });
                self.mind.next_step = if flying { 2.28 } else { 2.7 };
                self.mind.next_cover = self.mind.next_cover.max(1.85);
                self.mind.lane = -sign;
                self.recovery = self.recovery.max(duration + 0.18);
                return;
            }
        }
        self.mind.next_step = 0.41;
    }

    pub(super) fn steer(&mut self, ctx: &Context, group: &Group, visible: bool, dt: f32) -> Vec2 {
        let flying = self.kind == Kind::Wraith;
        let boss = self.kind == Kind::Boss;
        let radius = self.radius();
        let delta = self.mind.last - self.pos;
        let distance = delta.xz().length();
        let forward = delta.xz().normalize_or_zero();
        let flank = forward.perp() * self.mind.lane;
        let watched = visible
            && ctx
                .look
                .dot((self.center() - ctx.target).normalize_or_zero())
                > 0.93;
        let under_fire = watched && ctx.trail.fire > 0.;
        let injured = self.hp * 2 < self.max_hp;
        if (under_fire || (visible && self.relief > 0. && injured))
            && !boss
            && (flying || ((group.support || self.relief > 0.) && injured))
            && self.mind.step.is_none()
            && self.brace == 0.
            && distance > 5.
            && self.mind.next_cover <= 0.
        {
            self.mind.next_cover = 0.35;
            if let Some(point) = self.cover(ctx, radius) {
                self.mind.retreat = point;
                self.mind.retreat_time = 1.55;
                self.mind.next_cover = 5.2;
                self.mind.next_step = self.mind.next_step.max(2.36);
                self.recovery = self.recovery.max(1.25);
            }
        }
        self.mind.role = if self.mind.retreat_time > 0. && distance > 4. {
            Role::Retreat
        } else if flying {
            Role::Hover
        } else if boss {
            Role::Guard
        } else if (matches!(self.post, Post::Wing(_)) || self.post == Post::Solo && group.support)
            && visible
            && distance > 3.9
        {
            Role::Flank
        } else {
            Role::Chase
        };
        let speed = if flying {
            3.6
        } else if boss {
            match self.phase() {
                1 => 3.3,
                2 => 4.2,
                _ => 7.7,
            }
        } else {
            3.05 + 0.55 * ((ctx.layout.level - 1) % 3 + 1) as f32
        };
        let pace = speed * (1. - 0.46 * self.impairment(Zone::Legs));
        let covering = ctx.follow == Some(self.id) && !flying && !boss && visible;
        let prediction = self.mind.predicted(distance / speed, 0.27).xz();
        let lead = if visible {
            prediction
        } else {
            self.mind.last.xz()
        };
        let destination = if self.mind.role == Role::Retreat {
            self.mind.retreat
        } else if !visible {
            self.mind.investigate(distance, self.id, self.post)
        } else {
            lead
        };
        let target = waypoint(ctx.layout, self.pos.xz(), destination, radius);
        let mut motion = (target - self.pos.xz()).normalize_or_zero();
        let wing_loss = self.impairment(Zone::Left) + self.impairment(Zone::Right);
        if visible {
            self.evade_pressure(ctx, forward, distance, wing_loss);
        }
        if flying {
            let lift = if self.mind.role == Role::Retreat {
                -0.96
            } else if let Some(step) = self.mind.step {
                step.lift * step.weight()
            } else if visible && ctx.guard {
                0.88
            } else {
                0.0
            };
            let altitude = (3.52 + (self.mind.last.y - EYE).max(0.) * 0.48 + lift
                - 0.94 * wing_loss)
                .clamp(1.42, 7.34);
            self.mind.climb += ((altitude - self.pos.y) * 8. - self.mind.climb * 1.1)
                .clamp(-5.8, 5.8)
                * (1. - (-dt * 7.).exp());
            self.pos.y += self.mind.climb * dt;
        }
        if let Some(step) = self.mind.step {
            let speed = if flying { 8.4 - 2.6 * wing_loss } else { 6.9 };
            let speed = speed * (1. - 0.46 * self.impairment(Zone::Legs));
            return step.direction * speed * step.weight();
        }
        if self.mind.role == Role::Retreat || !visible {
            if self.pos.xz().distance(destination) < 0.22 {
                return Vec2::ZERO;
            }
        } else {
            if flying {
                let standoff = if ctx.weapon == Weapon::Null && under_fire {
                    13.
                } else if injured {
                    11.5
                } else {
                    10.
                };
                let sweep = if let Post::Overwatch(lane) = self.post {
                    // Keep a shooting angle away from the point monster's lane.
                    let side = (lead + lane * 9. - self.pos.xz()).dot(forward.perp());
                    (side / 3.5).clamp(-1., 1.)
                } else if under_fire {
                    self.mind.lane * 0.96
                } else {
                    self.mind.lane * if ctx.guard { 0.98 } else { 0.78 }
                };
                motion = forward * ((distance - standoff) * 0.5).clamp(-1., 1.)
                    + forward.perp() * sweep * (1. - 0.42 * wing_loss);
                if !self.can_step(ctx, motion * 1.5) {
                    let opposite = forward * 0.27 - forward.perp() * sweep;
                    if self.can_step(ctx, opposite) {
                        self.mind.lane = -sweep.signum();
                        motion = opposite;
                    } else {
                        motion = forward;
                    }
                }
            } else if boss && self.phase() < 3 {
                let (standoff, side) = if self.phase() == 1 {
                    (13., 1.)
                } else {
                    (8., -1.)
                };
                let arc = flank * side * if under_fire { 0.96 } else { 0.72 };
                let circle = forward * ((distance - standoff) * 0.45).clamp(-1., 1.) + arc;
                let probe = self.pos.xz() + circle * 1.5;
                if wall(ctx.layout, self.pos.xz(), probe - self.pos.xz()) >= 1.
                    && obstacle(ctx.layout.level, self.pos.xz(), probe, radius).is_none()
                {
                    motion = circle;
                } else {
                    self.mind.lane = -self.mind.lane;
                }
            } else if distance < if boss { 2.28 } else { 1.44 } {
                motion = Vec2::ZERO;
            } else if self.mind.role == Role::Flank {
                let wide = if ctx.weapon == Weapon::Volt || ctx.weapon == Weapon::Null {
                    1.1
                } else {
                    0.68
                };
                // Intercept the side the player is moving toward. Once abreast,
                // close the last few metres instead of orbiting the player.
                let lane = if let Post::Wing(side) = self.post {
                    let across = (self.pos.xz() - lead).dot(side);
                    let reach = if self.kind == Kind::Widow { 5.8 } else { 4.6 };
                    let width = ((reach - across) / 2.7).clamp(0., 1.);
                    side * width * 1.28
                } else {
                    flank
                };
                let lateral = lane
                    * wide
                    * ((distance - 3.9) / 2.4).clamp(0., 1.)
                    * if covering { 0.22 } else { 1. };
                let probe = self.pos.xz() + (motion + lateral).normalize_or_zero() * 1.8;
                if obstacle(ctx.layout.level, self.pos.xz(), probe, radius).is_none()
                    && wall(ctx.layout, self.pos.xz(), probe - self.pos.xz()) >= 1.
                {
                    motion += lateral;
                }
            }
        }
        if self.brace > 0. {
            motion = motion.lerp(forward * 0.39, self.brace);
        }
        if visible && self.relief > 0. && distance < 4.3 && !boss {
            let exit = match self.post {
                Post::Wing(v) | Post::Overwatch(v) => v,
                _ => flank,
            };
            let step = (exit - forward * 0.7).normalize_or_zero();
            if obstacle(
                ctx.layout.level,
                self.pos.xz(),
                self.pos.xz() + step,
                radius,
            )
            .is_none()
                && wall(ctx.layout, self.pos.xz(), step) >= 1.
            {
                motion = step;
            }
        }
        let spread = if visible && distance > 3. { 0.85 } else { 0.22 };
        (motion + group.repulsion * spread).clamp_length_max(1.)
            * pace
            * if covering { 1.12 } else { 1. }
    }

    pub(super) fn melee(&self, ctx: &Context, range: f32) -> i32 {
        let delta = ctx.target.xz() - self.pos.xz();
        let dir = delta.normalize_or_zero();
        let committed = self.mind.aim.unwrap_or(ctx.target).xz() - self.pos.xz();
        let alignment = dir.dot(committed.normalize_or_zero());
        if alignment < 0.45 {
            return 0;
        }
        let arms = self.impairment(Zone::Left) + self.impairment(Zone::Right);
        let reach = ((range - delta.length()) / (range * 0.34)).clamp(0., 1.);
        let speed = (-ctx.trail.velocity.xz().dot(dir) / 8.6).clamp(-1., 1.);
        let base = if self.kind == Kind::Boss { 26. } else { 14. };
        let height = ((ctx.target.y - EYE) / 2.).clamp(0., 1.);
        let force = (0.65 + 0.40 * reach)
            * (0.5 + 0.5 * alignment)
            * (1. + 0.17 * speed)
            * (1. - 0.30 * arms)
            * (1. - 0.25 * height);
        (base * force).round() as i32
    }
}

impl Game {
    pub(super) fn gate(&self, kind: Kind) -> Vec3 {
        const GATES: [(f32, f32); 10] = [
            (0., -16.),
            (15., 8.),
            (-15., -10.),
            (15., -9.),
            (-15., 9.),
            (0., 16.),
            (-16., 0.),
            (16., 0.),
            (-9., 15.),
            (9., 15.),
        ];
        let pressure = self
            .enemies
            .iter()
            .filter(|e| e.pos.distance(self.pos) < 9. || e.windup > 0.)
            .count();
        let pressed = self.hp < 38 || pressure >= 2 || self.bolts.len() >= 3;
        let aim = (Quat::from_rotation_y(self.yaw) * Vec3::NEG_Z).xz();
        let goal = if pressed {
            21.
        } else if kind == Kind::Wraith {
            17.
        } else {
            13.
        };
        let after = self.pos.xz() + self.trail.velocity.xz() * 0.75;
        let mut best = f32::NEG_INFINITY;
        let mut pick = Vec3::ZERO;
        for (x, z) in GATES {
            let p = vec2(x, z);
            let delta = p - self.pos.xz();
            if delta.length() < 10. {
                continue;
            }
            let dir = delta.normalize_or_zero();
            let clear = sightline(self.circuit.layout(), self.pos.xz(), p);
            let facing = dir.dot(aim);
            let mut score = -(p.distance(after) - goal).abs();
            if self.previous_gate == Some(p) {
                score -= 9.;
            }
            if clear {
                score += if pressed || kind == Kind::Boss {
                    5.
                } else {
                    1.5
                };
            }
            score += facing * if pressed || self.wave == 1 { 4.5 } else { 1.8 };
            score -= self
                .enemies
                .iter()
                .map(|e| {
                    let distance = p.distance(e.pos.xz());
                    let line = (e.pos - self.pos).xz().normalize_or_zero();
                    (6. - distance).max(0.) * 2. + dir.dot(line).max(0.).powi(4) * 3.
                })
                .sum::<f32>();
            if self.pos.x.abs() > HALF && z == 0. {
                score += 8.;
            }
            if score > best {
                best = score;
                pick = vec3(x, if kind == Kind::Wraith { 3. } else { 0. }, z);
            }
        }
        pick
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pillar_cannot_steer_a_pursuer_into_a_gallery_wall() {
        let layout = map::Layout {
            level: 1,
            variant: 50,
        };
        let mut p = vec3(37., 0., 0.);
        let goal = vec2(0., 12.);
        for _ in 0..720 {
            let aim = waypoint(layout, p.xz(), goal, 0.4);
            let movement = (aim - p.xz()).clamp_length_max(0.162);
            slide(layout, &mut p, movement, 0.4);
            if p.xz().distance(goal) < 0.2 {
                return;
            }
        }
        panic!("Blocked on the return from the east archive at {p}");
    }

    #[test]
    fn allies_split_the_approach_and_spread_for_volt() {
        let mut game = Game::new();
        game.enemies.clear();
        game.spawn(Kind::Ice, vec3(0., 0., 6.));
        game.spawn(Kind::Ice, vec3(0., 0., 2.));
        game.trail.fire = 0.4;
        game.foes(1. / 60.);
        let [first, second] = &game.enemies[..] else {
            unreachable!()
        };
        assert_eq!(first.mind.role, Role::Chase);
        assert_eq!(second.mind.role, Role::Flank);
        let pulse = second.velocity.x.abs();
        game.weapon = Weapon::Volt;
        game.foes(1. / 60.);
        assert!(game.enemies[1].velocity.x.abs() > pulse);
    }

    #[test]
    fn suppressed_wraith_can_hide_and_reengage() {
        let mut game = Game::new();
        game.enemies.clear();
        game.pos = vec3(8., EYE, 12.);
        game.spawn(Kind::Wraith, vec3(4., 3., 5.));
        let dir = game.enemies[0].pos - game.pos;
        game.yaw = (-dir.x).atan2(-dir.z);
        game.trail.fire = 0.4;
        game.foes(1. / 60.);
        let e = &game.enemies[0];
        assert_eq!(e.mind.role, Role::Retreat);
        assert!(!sightline(1, game.pos.xz(), e.mind.retreat));
        game.trail.fire = 0.;
        for _ in 0..150 {
            game.foes(1. / 60.);
        }
        assert_eq!(game.enemies[0].mind.role, Role::Hover);
    }

    #[test]
    fn aim_leads_visible_motion_then_stays_locked_during_a_dodge() {
        let mut game = Game::new();
        game.enemies.clear();
        game.spawn(Kind::Wraith, vec3(0., 3., 0.));
        game.trail.velocity = Vec3::X * 7.;
        game.enemies[0].ranged = true;
        game.enemies[0].windup = 0.1;
        for _ in 0..25 {
            game.foes(1. / 60.);
        }
        let lock = game.enemies[0].mind.aim.unwrap();
        assert!(lock.x > 1. && lock.x < 4.);
        game.pos.x = -4.;
        for _ in 0..20 {
            game.foes(1. / 60.);
        }
        assert_eq!(game.bolts.len(), 1);
        assert!(game.bolts[0].vel.x > 0.);
    }

    #[test]
    fn suppressed_track_lingers_behind_a_wall_but_cannot_fire_through_it() {
        let mut game = Game::new();
        game.enemies.clear();
        game.pos = vec3(3., EYE, 12.);
        game.spawn(Kind::Wraith, vec3(8., 3., 3.));
        game.enemies[0].windup = 0.99;
        game.enemies[0].ranged = true;
        game.pos.x = 8.;
        game.foes(1. / 60.);
        assert_eq!(game.enemies[0].mind.last.x, 3.);
        assert!(game.bolts.is_empty());
    }

    #[test]
    fn spawn_selection_gives_a_wounded_player_more_space() {
        let mut game = Game::new();
        game.enemies.clear();
        let first = game.gate(Kind::Ice);
        game.previous_gate = Some(first.xz());
        assert_ne!(first, game.gate(Kind::Ice));
        game.previous_gate = None;
        game.hp = 20;
        let safer = game.gate(Kind::Ice);
        assert!(safer.distance(game.pos) > first.distance(game.pos));
        assert!(sightline(game.wave, safer.xz(), game.pos.xz()));
    }

    #[test]
    fn repeated_center_hits_meet_the_guard_before_its_release() {
        for fps in [30, 60, 144] {
            for distance in [5., 9., 19.] {
                let mut g = Game::new();
                g.enemies.clear();
                g.spawn(Kind::Ice, vec3(0., 0., g.pos.z - distance));
                let mut blocks = 0;
                let mut first = None;
                for _ in 0..fps * 2 {
                    let Some(e) = g.enemies.first() else {
                        break;
                    };
                    let delta = e.center() - g.pos;
                    let look = vec2(
                        (-delta.x).atan2(-delta.z) - g.yaw,
                        delta.y.atan2(delta.xz().length()) - g.pitch,
                    );
                    g.step(
                        InputFrame {
                            look,
                            fire: true,
                            ..default()
                        },
                        1. / fps as f32,
                    );
                    if g.events
                        .iter()
                        .any(|e| matches!(e, EventFx::Gesture(_, Gesture::Deflect)))
                    {
                        first.get_or_insert(g.time);
                        blocks += 1;
                    }
                }
                assert!(
                    (0.28..0.33).contains(&first.unwrap()),
                    "{fps} Hz, {distance} m"
                );
                assert!(
                    (3..=6).contains(&blocks),
                    "{fps} Hz, {distance} m, {blocks} blocks"
                );
                assert!(g.enemies.is_empty());
            }
        }
    }

    #[test]
    fn brief_aim_does_not_raise_a_guard_and_a_block_leaves_time_to_retaliate() {
        for fps in [30, 60, 144] {
            let mut g = Game::new();
            g.enemies.clear();
            g.spawn(Kind::Ice, vec3(0., 0., -2.));
            let dt = 1. / fps as f32;
            for tick in 0..2 * fps {
                let actor = &mut g.enemies[0];
                let trail = Trail {
                    fire: if tick >= fps / 2 {
                        0.4
                    } else {
                        (0.4 - tick as f32 * dt).max(0.)
                    },
                    ..default()
                };
                let ctx = Context {
                    layout: g.circuit.layout(),
                    time: tick as f32 * dt,
                    target: g.pos,
                    look: (actor.center() - g.pos).normalize(),
                    weapon: Weapon::Pulse,
                    trail: &trail,
                    report: None,
                    follow: None,
                    dodge_bias: 0.,
                    caution: 1.,
                    guard: false,
                };
                actor.face(&ctx, true, dt);
                actor.steer(&ctx, &Group::default(), true, dt);
                if tick < fps / 2 {
                    assert_eq!(actor.brace, 0.);
                }
                if tick == fps {
                    assert!(actor.brace > 0.98);
                }
                if tick >= fps * 17 / 10 {
                    assert_eq!(actor.brace, 0.);
                    assert!(actor.mind.step.is_none());
                    assert!(actor.mind.next_guard > 2.);
                }
            }
        }
    }

    #[test]
    fn wraith_commits_to_a_clear_dive_and_recovers() {
        let mut g = Game::new();
        g.enemies.clear();
        g.spawn(Kind::Wraith, vec3(0., 3.5, 1.));
        let e = &mut g.enemies[0];
        let trail = Trail {
            fire: 0.4,
            ..default()
        };
        let mut ctx = Context {
            layout: g.circuit.layout(),
            time: 0.,
            target: g.pos,
            look: (e.center() - g.pos).normalize(),
            weapon: Weapon::Pulse,
            trail: &trail,
            report: None,
            follow: None,
            dodge_bias: 0.99,
            caution: 0.,
            guard: false,
        };
        let mut locked = None;
        let mut dive = e.pos.y;
        let dt = 1. / 120.;
        for i in 0..190 {
            ctx.time = i as f32 * dt;
            ctx.look = (e.center() - g.pos).normalize();
            e.face(&ctx, true, dt);
            let v = e.steer(&ctx, &Group::default(), true, dt);
            slide(ctx.layout, &mut e.pos, v * dt, 0.5);
            dive = dive.min(e.pos.y);
            if let Some(step) = e.mind.step {
                assert_eq!(step.direction, *locked.get_or_insert(step.direction));
                ctx.dodge_bias = -0.99;
            }
        }
        assert!(locked.is_some());
        assert!(dive < 2.46, "lowest position {dive}");
        assert!(e.mind.step.is_none() && e.mind.next_step > 0.);
        assert!(
            e.pos.y > 3.20,
            "emerged at {:?} after a low point of {dive} in {:?}",
            e.pos,
            e.mind.role
        );
    }

    #[test]
    fn patrol_search_sweeps_once_then_stops_at_a_lane() {
        let mut mind = Mind::new(vec3(2., 1., 6.), 1.);
        mind.unseen = 2.;
        assert_eq!(mind.investigate(4., 3, Post::Wing(Vec2::X)), mind.last.xz());
        let first = mind.investigate(1., 3, Post::Wing(Vec2::X));
        mind.search_time = Some(1.5);
        let second = mind.investigate(1., 3, Post::Wing(Vec2::X));
        assert!(first.distance(second) > 4.);
        mind.search_time = Some(5.);
        let end = mind.investigate(1., 3, Post::Wing(Vec2::X));
        mind.search_time = Some(45.);
        assert_eq!(end, mind.investigate(1., 3, Post::Wing(Vec2::X)));
        assert_eq!(end, mind.last.xz() + Vec2::X * 3.7);
    }
}
