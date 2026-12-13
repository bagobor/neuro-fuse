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

pub(super) struct Mind {
    pub(super) last: Vec3,
    motion: Vec3,
    unseen: f32,
    searching: bool,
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
            searching: false,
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
        if visible {
            self.searching = false;
            self.unseen = 0.;
            self.last = ctx.target;
            self.motion = self.motion.lerp(ctx.trail.velocity, 1. - (-7. * dt).exp());
        } else {
            self.unseen += dt;
            if let Some(report) = ctx.report {
                self.last = report;
                self.unseen = 0.;
                self.searching = false;
                self.motion = Vec3::ZERO;
            } else if ctx.trail.fire > 0.37 && position.distance(ctx.target) < 17. {
                self.last = ctx.target;
                self.unseen = 0.;
                self.searching = false;
                self.motion = Vec3::ZERO;
            }
        }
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
        let own = actor.pos.xz().distance(ctx.target.xz());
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
            if gap < 15. && other.pos.xz().distance(ctx.target.xz()) < own {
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
        let offset = self.mind.aim.unwrap_or(self.mind.last) - self.pos;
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
            self.mind.predicted(travel, focus)
        } else {
            self.mind.predicted(0.12, 0.45)
        });
    }

    // Require a navigable retreat that breaks the player's line of sight.
    fn cover(&self, ctx: &Context, radius: f32) -> Option<Vec2> {
        pillars(ctx.layout.level)
            .iter()
            .filter_map(|&(x, z)| {
                let pillar = vec2(x, z);
                let away = (pillar - ctx.target.xz()).normalize_or_zero();
                let point =
                    pillar + away * ((RADIUS + radius + 0.18) / away.abs().max_element().max(0.1));
                let distance = self.pos.xz().distance(point);
                (distance < 5.5
                    && obstacle(ctx.layout.level, self.pos.xz(), point, radius).is_none()
                    && !sightline(ctx.layout, ctx.target.xz(), point))
                .then_some((point, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(point, _)| point)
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
        if under_fire
            && !boss
            && (flying || (group.support && injured))
            && distance > 5.
            && self.mind.next_cover <= 0.
        {
            self.mind.next_cover = 0.35;
            if let Some(point) = self.cover(ctx, radius) {
                self.mind.retreat = point;
                self.mind.retreat_time = 1.55;
                self.mind.next_cover = 5.2;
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
        if !visible && self.mind.unseen > 1.4 && distance < 1.7 {
            self.mind.searching = true;
        }
        let destination = if self.mind.role == Role::Retreat {
            self.mind.retreat
        } else if self.mind.searching {
            let sector = (self.mind.unseen / 1.7).floor() + self.id as f32;
            let angle = sector * std::f32::consts::FRAC_PI_2;
            lead + vec2(angle.cos(), angle.sin()) * 3.7
        } else {
            lead
        };
        let target = waypoint(ctx.layout, self.pos.xz(), destination, radius);
        let mut motion = (target - self.pos.xz()).normalize_or_zero();
        let phase = ctx.time * 1.7 + self.id as f32 * 3.;
        let wing_loss = self.impairment(Zone::Left) + self.impairment(Zone::Right);
        if flying {
            let altitude = 3.45 - 0.75 * wing_loss
                + 0.58 * phase.sin()
                + if self.mind.role == Role::Retreat {
                    -0.8
                } else {
                    0.
                };
            self.pos.y += (altitude - self.pos.y).clamp(-dt * 3., dt * 3.);
        }
        if self.mind.role == Role::Retreat {
            if self.pos.xz().distance(target) < 0.22 {
                return Vec2::ZERO;
            }
        } else if visible {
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
                    (side / 3.5).clamp(-1., 1.) + 0.18 * phase.sin()
                } else if under_fire {
                    self.mind.lane * 0.96
                } else {
                    self.mind.lane * (0.81 + 0.10 * phase.sin())
                };
                motion = forward * ((distance - standoff) * 0.5).clamp(-1., 1.)
                    + forward.perp() * sweep * (1. - 0.42 * wing_loss);
                let probe = self.pos.xz() + motion;
                if !sightline(ctx.layout, self.pos.xz(), probe) {
                    self.mind.lane = -self.mind.lane;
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
            } else if !boss && under_fire && distance > 4.5 && self.flash > 0. {
                motion += flank * 0.9;
            }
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
}
