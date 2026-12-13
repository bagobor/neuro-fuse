use super::*;

pub(super) const RADIUS: f32 = 0.64;

impl Enemy {
    pub(super) fn stalk(&mut self, ctx: &Context, group: &Group, visible: bool, dt: f32) -> bool {
        if self.recovery > 1. {
            return false;
        }
        let offset = self.center() - self.mind.last;
        let range = offset.xz().length();
        let watched = visible && ctx.look.dot(offset.normalize_or_zero()) > 0.932;
        if watched && range > 2.4 {
            return false;
        }
        if visible
            && range <= 7.8
            && self.recovery <= 0.
            && group.committed < 2
            && ctx.target.y < 3.1
            && (range < 2.4
                || obstacle(ctx.layout.level, self.pos.xz(), ctx.target.xz(), RADIUS).is_none())
        {
            return true;
        }
        let mut velocity = self.steer(ctx, group, visible, dt) * 1.34;
        if visible && range > 4. {
            let side = (ctx.time * 9. + self.id as f32).sin();
            let weave = offset.xz().normalize_or_zero().perp() * side * 5.2;
            let probe = self.pos.xz() + (velocity + weave) * 0.22;
            if obstacle(ctx.layout.level, self.pos.xz(), probe, RADIUS).is_none()
                && wall(ctx.layout, self.pos.xz(), probe - self.pos.xz()) >= 1.
            {
                velocity += weave * (1. - 0.5 * self.impairment(Zone::Legs));
            }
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
