//! Solo pacing adapted from Michael Booth, The AI Systems of Left 4 Dead, slides 78–82.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Build,
    Peak,
    Fade,
    Rest,
}

#[derive(Default, Debug)]
pub struct Director {
    pub pressure: f32,
    pub phase: Phase,
    quiet: f32,
    timer: f32,
    rest_start: Vec2,
    rng: u32,
}

impl Director {
    pub fn seed(&mut self, seed: u32) {
        *self = Self {
            rng: seed,
            ..default()
        };
    }

    // Draw only when scheduling an event, never per frame.
    fn draw(&mut self) -> f32 {
        self.rng = self.rng.wrapping_add(0x9e37_79b9);
        let mut n = self.rng;
        n = (n ^ (n >> 16)).wrapping_mul(0x7feb_352d);
        n = (n ^ (n >> 15)).wrapping_mul(0x846c_a68b);
        (n >> 8) as f32 / 16_777_216.
    }

    pub fn allow(&self) -> bool {
        matches!(self.phase, Phase::Build | Phase::Peak)
    }

    pub fn next_delay(&mut self, base: f32) -> f32 {
        base * (0.77 + self.pressure * 0.40) * (0.86 + self.draw() * 0.28)
    }

    pub fn update(
        &mut self,
        dt: f32,
        pos: Vec3,
        enemies: &[Enemy],
        bolts: &[Bolt],
        events: &[EventFx],
        received: i32,
    ) {
        if dt <= 0. {
            return;
        }
        // A volley counts as one threat if it will pass within two metres.
        let incoming = bolts.iter().any(|b| {
            if b.flavor == Flavor::Return {
                return false;
            }
            let to = pos - b.pos;
            let time = to.dot(b.vel) / b.vel.length_squared().max(0.001);
            (0.0..1.15).contains(&time) && (to - b.vel * time).length_squared() < 4.
        });
        let close = enemies.iter().any(|e| {
            let to = pos - e.center();
            e.forming <= 0.
                && (e.windup > 0.
                    || e.lunge != Vec2::ZERO
                    || (to.length_squared() < 49. && e.velocity.dot(to) > 0.5))
        });
        let mut engaged = incoming || close;
        for event in events {
            match event {
                EventFx::Hurt => self.pressure += 0.019 * received.max(0) as f32,
                EventFx::Kill(_, p) => self.pressure += 1.20 / (3.8 + pos.distance(*p)),
                EventFx::Hit(..) | EventFx::Neural(Signal::Absorb | Signal::Parry) => {}
                _ => continue,
            }
            engaged = true;
        }
        if engaged {
            self.quiet = 0.;
            self.pressure += dt
                * if incoming {
                    0.22
                } else if close {
                    0.095
                } else {
                    0.
                };
        } else {
            self.quiet += dt;
            if self.quiet > 0.65 {
                self.pressure -= 0.22 * dt;
            }
        }
        self.pressure = self.pressure.clamp(0., 1.);
        match self.phase {
            Phase::Build if self.pressure >= 0.72 => {
                self.phase = Phase::Peak;
                self.timer = 2.;
            }
            Phase::Peak => {
                self.timer -= dt;
                if self.timer <= 0. {
                    self.phase = Phase::Fade;
                }
            }
            Phase::Fade if self.quiet >= 0.9 && self.pressure < 0.50 => {
                self.phase = Phase::Rest;
                self.rest_start = pos.xz();
                self.timer = 5. + 3. * self.draw();
            }
            Phase::Rest if !engaged => {
                self.timer -= dt;
                if self.quiet >= 0.65
                    && (self.timer <= 0. || pos.xz().distance(self.rest_start) >= 18.)
                {
                    self.phase = Phase::Build;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn incoming() -> Bolt {
        Bolt {
            flavor: Flavor::Flux,
            id: 1,
            pos: Vec3::Z * 6.,
            vel: Vec3::NEG_Z * 9.,
        }
    }

    fn rest() -> Director {
        let mut d = Director::default();
        assert!(d.allow());
        d.update(0.01, Vec3::ZERO, &[], &[], &[EventFx::Hurt], 44);
        assert_eq!(d.phase, Phase::Peak);
        for _ in 0..190 {
            d.update(0.01, Vec3::ZERO, &[], &[incoming()], &[], 44);
        }
        assert!(d.allow());
        for _ in 0..400 {
            d.update(0.01, Vec3::ZERO, &[], &[incoming()], &[], 44);
        }
        assert_eq!(d.phase, Phase::Fade);
        assert!(!d.allow());
        assert_eq!(d.pressure, 1.);
        for _ in 0..400 {
            d.update(0.01, Vec3::ZERO, &[], &[], &[], 44);
            if d.phase == Phase::Rest {
                break;
            }
        }
        assert_eq!(d.phase, Phase::Rest);
        assert!(!d.allow());
        d
    }

    #[test]
    fn rest_starts_after_combat_and_ends_on_time_or_travel() {
        let mut d = rest();
        for _ in 0..490 {
            d.update(0.01, Vec3::ZERO, &[], &[], &[], 0);
        }
        assert!(!d.allow());
        for _ in 0..320 {
            d.update(0.01, Vec3::ZERO, &[], &[], &[], 0);
        }
        assert_eq!(d.phase, Phase::Build);
        let mut d = rest();
        d.update(0.01, Vec3::X * 19., &[], &[], &[], 0);
        assert_eq!(d.phase, Phase::Build);
    }

    #[test]
    fn pressure_depends_on_exposure_time_and_event_distance() {
        let sample = |rate, distance| {
            let mut d = Director::default();
            let dt = 1. / rate as f32;
            d.update(
                dt,
                Vec3::ZERO,
                &[],
                &[],
                &[EventFx::Kill(5, Vec3::X * distance)],
                0,
            );
            for _ in 0..rate {
                d.update(dt, Vec3::ZERO, &[], &[incoming()], &[], 50);
            }
            for _ in 0..rate {
                d.update(dt, Vec3::ZERO, &[], &[], &[], 50);
            }
            d.pressure
        };
        assert!((sample(30, 3.) - sample(144, 3.)).abs() < 0.01);
        assert!(sample(60, 1.) > sample(60, 18.));
    }

    #[test]
    fn seeded_delays_repeat_and_lengthen_under_pressure() {
        let mut d = Director::default();
        d.seed(17);
        let a = d.next_delay(4.);
        let b = d.next_delay(4.);
        d.seed(17);
        assert_eq!([a, b], [d.next_delay(4.), d.next_delay(4.)]);
        assert_ne!(a, b);
        d.seed(17);
        d.update(0.01, Vec3::ZERO, &[], &[], &[EventFx::Hurt], 30);
        assert!(d.next_delay(4.) > a);
    }
}
