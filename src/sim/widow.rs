use super::*;

pub(super) const RADIUS: f32 = 0.64;

#[derive(Default)]
pub(super) struct Hunt {
    watched: bool,
    blind_until: f32,
    burst_until: f32,
    next_burst: f32,
    line: Vec2,
}

impl Enemy {
    pub(super) fn stalk(&mut self, ctx: &Context, group: &Group, visible: bool, dt: f32) -> bool {
        if self.recovery > 1. {
            return false;
        }
        let offset = self.center() - self.mind.last;
        let range = offset.xz().length();
        let watched = visible && ctx.look.dot(offset.normalize_or_zero()) > 0.932;
        let now = ctx.time;
        let cover = ctx.follow == Some(self.id);
        if watched && range > 2.4 {
            self.mind.hunt.watched = true;
            self.mind.hunt.burst_until = now;
            return false;
        }
        let released = std::mem::take(&mut self.mind.hunt.watched);
        if visible
            && range <= 7.8
            && self.recovery <= 0.
            && group.committed < 2
            && ctx.target.y < 3.1
            && (range < 2.4
                || self.can_step(ctx, -offset.xz().clamp_length_max((range - 0.85).max(0.))))
        {
            self.mind.hunt.burst_until = now;
            return true;
        }
        // Wait just outside sight when an ally can spot for us, then cut
        // across the exit. A call from the ranged attacker releases the hold.
        if !visible && ctx.report.is_some() && !cover && (4.5..13.).contains(&range) {
            let hunt = &mut self.mind.hunt;
            if hunt.next_burst <= now {
                hunt.blind_until = now + 0.42;
                hunt.next_burst = now + 3.4;
            }
            if now < hunt.blind_until {
                return false;
            }
        }
        let mut velocity = self.steer(ctx, group, visible, dt) * 1.34;
        if visible
            && range > 7.8
            && self.mind.hunt.next_burst <= now
            && (released || cover || range < 13.5)
        {
            let toward = -offset.xz().normalize_or_zero();
            let lateral = match self.post {
                Post::Wing(v) => v,
                _ => toward.perp() * if self.id.is_multiple_of(2) { 1. } else { -1. },
            };
            let line = (toward + lateral * if cover { 0.18 } else { 0.74 }).normalize_or_zero();
            self.mind.hunt.next_burst = now + 1.97;
            if self.can_step(ctx, line * 3.4) {
                self.mind.hunt.line = line;
                self.mind.hunt.burst_until = now + 0.45;
            }
        }
        let hunt = &self.mind.hunt;
        if visible && now < hunt.burst_until {
            let remain = (hunt.burst_until - now) / 0.45;
            let weight = ((1. - remain) * 5.).min(remain * 4.).clamp(0., 1.);
            let speed = 9.1 * (1. - 0.5 * self.impairment(Zone::Legs));
            velocity = velocity.lerp(hunt.line * speed, weight);
        }
        slide(ctx.layout, &mut self.pos, velocity * dt, RADIUS);
        false
    }

    pub(super) fn pounce(&mut self, ctx: &Context, dt: f32) -> i32 {
        let speed = 22. * (1. - 0.42 * self.impairment(Zone::Legs));
        if self.windup > 0. {
            self.windup += dt / 0.66;
            if self.windup >= 0.4 && self.mind.aim.is_none() {
                self.lock_on(ctx);
            }
            if self.windup < 1. {
                return 0;
            }
            self.windup = 0.;
            let aim = self.mind.aim.unwrap_or(ctx.target).xz() - self.pos.xz();
            self.lunge = aim.normalize_or_zero() * (aim.length() + 0.6).min(8.4);
            self.motion.jump(self.lunge.length() / speed);
        }
        let step = self.lunge.clamp_length_max(dt * speed);
        let from = self.pos.xz();
        slide(ctx.layout, &mut self.pos, step, RADIUS);
        let travel = self.pos.xz() - from;
        self.lunge -= step;
        let to_player = ctx.target.xz() - from;
        let t = (travel.dot(to_player) / travel.length_squared().max(1e-6)).clamp(0., 1.);
        let closest = from + travel * t;
        let contact = closest.distance(ctx.target.xz());
        let hit = contact < 1.06
            && ctx.target.y < 2.85
            && sightline(ctx.layout, closest, ctx.target.xz());
        if hit || self.lunge.length_squared() < 0.0001 || (travel - step).length_squared() > 0.0001
        {
            self.lunge = Vec2::ZERO;
            self.mind.aim = None;
            self.recovery = 1.64;
            if self.post != Post::Solo {
                self.relief = 0.88;
            }
        }
        if !hit {
            return 0;
        }
        let arms = self.impairment(Zone::Left) + self.impairment(Zone::Right);
        let force = 1. - 0.21 * arms;
        let aim = travel.normalize_or_zero();
        let closing = (speed - ctx.trail.velocity.xz().dot(aim)).clamp(10., 27.);
        let graze = (to_player.perp_dot(aim) / 1.06).abs().min(1.);
        ((8. + closing * 0.53) * force * (1. - 0.47 * graze * graze)).round() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widow_breaks_cover_at_a_teammates_signal_and_freezes_mid_bound() {
        let mut g = Game::new();
        g.enemies.clear();
        g.spawn(Kind::Widow, vec3(8., 0., 3.));
        g.pos.x = 8.;
        let actor = &mut g.enemies[0];
        let mut ctx = Context {
            layout: g.circuit.layout(),
            time: 0.1,
            target: g.pos,
            look: Vec3::Z,
            weapon: Weapon::Pulse,
            trail: &g.trail,
            report: Some(g.pos),
            follow: None,
            dodge_bias: 0.,
            caution: 0.,
            guard: false,
        };
        let dt = 1. / 60.;
        let start = actor.pos;
        actor.face(&ctx, false, dt);
        actor.stalk(&ctx, &Group::default(), false, dt);
        assert_eq!(actor.pos, start);
        ctx.follow = Some(actor.id);
        actor.stalk(&ctx, &Group::default(), false, dt);
        assert!(actor.pos.distance(start) > 0.02);
        actor.pos = vec3(0., 0., 0.);
        ctx.target.x = 0.;
        ctx.time = 4.;
        actor.face(&ctx, true, dt);
        for _ in 0..12 {
            actor.stalk(&ctx, &Group::default(), true, dt);
            ctx.time += dt;
        }
        let end = actor.pos;
        assert!(end.length() > 1.15);
        ctx.look = (actor.center() - ctx.target).normalize();
        actor.stalk(&ctx, &Group::default(), true, dt);
        assert_eq!(actor.pos, end);
    }
}
