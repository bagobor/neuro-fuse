//! All imported joints are siblings. Each Bone maps a point in the model's bind
//! space to the posed point in the same coordinate system.
use super::*;
use std::f32::consts::{PI, TAU};

fn ease(a: f32, b: f32, t: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn turn(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, y, x, z)
}

#[derive(Default, Clone, Copy)]
struct Bone {
    rot: Quat,
    offset: Vec3,
}

impl Bone {
    fn place(bind: Vec3, at: Vec3, rot: Quat) -> Self {
        Self {
            rot,
            offset: at - rot * bind,
        }
    }

    fn point(self, p: Vec3) -> Vec3 {
        self.rot * p + self.offset
    }

    fn child(self, p: Vec3, q: Quat) -> Self {
        Self::place(p, self.point(p), self.rot * q)
    }
}

#[derive(Default, Clone, Copy)]
struct Side {
    arm: Bone,
    forearm: Bone,
    claw: Bone,
    talon: Bone,
    thumb: Bone,
    leg: Bone,
    shin: Bone,
    foot: Bone,
    fin: Bone,
    rear: Bone,
}

#[derive(Default)]
pub struct Rig {
    body: Bone,
    head: Bone,
    jaw: Bone,
    iris: Bone,
    crown: Bone,
    sides: [Side; 2],
}

pub fn zone(name: &str) -> Option<Zone> {
    let suffix = name.strip_prefix("Ice")?;
    let damage = match suffix {
        "Head" | "Jaw" | "Iris" => Zone::Head,
        "Body" | "Crown" | "Halo" | "Eye" => Zone::Core,
        _ => {
            let (stem, side) = if let Some(stem) = suffix.strip_suffix('L') {
                (stem, Zone::Left)
            } else {
                (suffix.strip_suffix('R')?, Zone::Right)
            };
            match stem {
                "Leg" | "Foot" | "Shin" | "KneeRear" | "TipRear" => Zone::Legs,
                "Mandible" | "Tendril" => Zone::Head,
                "Arm" | "Forearm" | "Claw" | "Talon" | "Thumb" | "Fin" | "Wing" | "Tip"
                | "Rear" | "KneeFront" | "TipFront" => side,
                _ => return None,
            }
        }
    };
    Some(damage)
}

impl Rig {
    /// Supply the original glTF node translation, before animation.
    pub fn part(&self, name: &str, bind: Vec3) -> Option<Transform> {
        let suffix = name.strip_prefix("Ice")?;
        let bone = match suffix {
            "Body" | "Eye" => self.body,
            "Head" => self.head,
            "Jaw" => self.jaw,
            "Iris" => self.iris,
            "Crown" | "Halo" => self.crown,
            _ => {
                let (stem, side) = if let Some(stem) = suffix.strip_suffix('L') {
                    (stem, &self.sides[0])
                } else {
                    (suffix.strip_suffix('R')?, &self.sides[1])
                };
                match stem {
                    "Arm" | "Wing" => side.arm,
                    "Forearm" | "Tip" | "KneeFront" => side.forearm,
                    "Claw" | "TipFront" => side.claw,
                    "Talon" => side.talon,
                    "Thumb" => side.thumb,
                    "Leg" => side.leg,
                    "Shin" | "KneeRear" => side.shin,
                    "Foot" | "TipRear" => side.foot,
                    "Fin" | "Mandible" => side.fin,
                    "Rear" | "Tendril" => side.rear,
                    _ => return None,
                }
            }
        };
        Some(Transform::from_translation(bone.point(bind)).with_rotation(bone.rot))
    }
}

#[derive(Clone, Copy, Default)]
struct Foot {
    point: Vec2,
    takeoff: Vec2,
    yaw: f32,
    swing: f32,
}

#[derive(Default)]
pub(super) struct Motion {
    cycle: f32,
    speed: f32,
    drift: Vec2,
    gaze: Vec2,
    prior_yaw: Option<f32>,
    turning: f32,
    skid: Vec2,
    prior_lift: f32,
    bank: f32,
    drive: f32,
    // A separate recoil envelope for each body region survives overlapping hits.
    damage: [i32; 5],
    impulses: [Vec2; 5],
    feet: [Option<Foot>; 4],
    release: Option<(Cue, f32)>,
    strike_left: bool,
    air: f32,
    rise: f32,
    gravity: f32,
    compress: f32,
}

impl Motion {
    fn flinch(&self, zone: Zone) -> f32 {
        self.impulses[zone as usize].x
    }

    // Closed-form damped oscillation keeps impacts stable at different frame rates.
    fn impacts(&mut self, wounds: [i32; 5], boss: bool, dt: f32) {
        let damping = if boss { 8. } else { 12. };
        let frequency = if boss { 15. } else { 21. };
        let spin = Vec2::from_angle(-frequency * dt);
        let fade = (-damping * dt).exp();
        for ((spring, last), damage) in self.impulses.iter_mut().zip(&mut self.damage).zip(wounds) {
            let delta = damage - *last;
            if delta > 0 {
                let amount = (delta as f32 / if boss { 88. } else { 26. }).sqrt();
                spring.y = (spring.y + amount).min(1.9);
            }
            *last = damage;
            *spring = spin.rotate(*spring) * fade;
        }
    }

    pub(super) fn fire(&mut self, cue: Cue) {
        self.release = Some((cue, 0.));
    }

    pub(super) fn jump(&mut self, duration: f32) {
        self.fire(Cue::Skitter);
        // Integrate a low arc over the same duration as the horizontal lunge.
        let t = duration.max(0.01);
        self.gravity = (5.4 / (t * t)).min(36.);
        self.rise = 0.5 * self.gravity * t;
    }

    fn follow(&self) -> f32 {
        self.release.map_or(1., |(_, elapsed)| elapsed)
    }
}

fn barrel_angle(style: Style, surge: f32, id: u32) -> Option<f32> {
    if style != Style::Spiral || surge <= 0. {
        return None;
    }
    let hand = if id.is_multiple_of(2) { -1. } else { 1. };
    Some(hand * TAU * ((1. - surge) / 0.908).min(1.))
}

fn anchors(side: f32) -> [Vec3; 3] {
    [
        vec3(side * 0.321, 0.164, -0.039),
        vec3(side * 0.905, 0., 0.918),
        vec3(side * 0.834, 0., -0.952),
    ]
}

impl Enemy {
    pub fn left_planted(&self) -> bool {
        self.motion.cycle < 0.5
    }
    pub(super) fn advance_pose(&mut self, target: Vec3, dt: f32) {
        let size = if self.kind == Kind::Boss { 1.75 } else { 1. };
        let spider = self.kind == Kind::Widow;
        let yaw = Quat::from_rotation_y(self.yaw);
        let to = yaw.inverse() * (self.mind.aim.unwrap_or(target) - self.center());
        let gaze = vec2(to.x.atan2(to.z), to.y.atan2(to.xz().length()));
        let motion = &mut self.motion;
        motion.impacts(self.wounds, self.kind == Kind::Boss, dt);
        let dyaw = self.yaw - motion.prior_yaw.replace(self.yaw).unwrap_or(self.yaw);
        let yaw_rate = dyaw.sin().atan2(dyaw.cos()) / dt.max(0.0001);
        let pivot = (yaw_rate / 5.).clamp(-1., 1.);
        motion.turning += (pivot - motion.turning) * (1. - (-9. * dt).exp());
        motion.gaze = motion.gaze.lerp(
            gaze.clamp(Vec2::splat(-0.62), Vec2::splat(0.62)),
            1. - (-8. * dt).exp(),
        );
        if let Some((cue, t)) = motion.release {
            motion.release = (t + dt < 0.56).then_some((cue, t + dt));
        }
        if self.windup > 0. && self.windup < 0.12 {
            motion.strike_left =
                match self.wounds[Zone::Left as usize].cmp(&self.wounds[Zone::Right as usize]) {
                    std::cmp::Ordering::Equal => self.id.is_multiple_of(2),
                    std::cmp::Ordering::Less => true,
                    std::cmp::Ordering::Greater => false,
                };
        }
        motion.compress = (motion.compress - dt).max(0.);
        if motion.prior_lift > 0. && self.lift <= 0. {
            motion.compress = 0.24;
        }
        motion.prior_lift = self.lift;
        if motion.air > 0. || motion.rise > 0. {
            motion.air += motion.rise * dt - 0.5 * motion.gravity * dt * dt;
            motion.rise -= motion.gravity * dt;
            if motion.air <= 0. {
                motion.air = 0.;
                motion.rise = 0.;
                motion.compress = 0.24;
            }
        }
        let travel = self.velocity.xz();
        let speed = travel.length();
        let stepping =
            self.stagger <= 0. && self.lunge == Vec2::ZERO && motion.air == 0. && self.lift <= 0.;
        let speed =
            speed.max((pivot.abs() - 0.12).max(0.) * if spider { 4.3 } else { 2.15 * size });
        let pace = if stepping {
            (speed / if spider { 4.7 } else { 3.4 }).min(1.)
        } else {
            0.
        };
        motion.speed += (pace - motion.speed) * (1. - (-16. * dt).exp());
        let desired = (yaw.inverse() * self.velocity).xz().clamp_length_max(9.);
        let lag = ((desired - motion.drift) / 5.).clamp_length_max(1.);
        motion.skid = motion.skid.lerp(lag, 1. - (-16. * dt).exp());
        motion.drift = motion.drift.lerp(desired, 1. - (-9. * dt).exp());
        if self.kind == Kind::Wraith {
            // Recover from an interrupted roll along the shorter arc.
            if let Some(angle) = barrel_angle(self.style, self.surge, self.id) {
                motion.bank = angle.sin().atan2(angle.cos());
            } else {
                motion.bank *= (-12. * dt).exp();
            }
            return;
        }
        motion.drive = if self.surge > 0. && self.style == Style::Rush {
            1.
        } else {
            motion.drive * (-9. * dt).exp()
        };
        let stride = if spider { 1.55 } else { 2.18 * size };
        if stepping {
            // At rush speed the sentinel surfs on its heels between driving steps.
            let cadence = (speed / stride).min(if spider { 4.8 } else { 3.25 });
            motion.cycle = (motion.cycle + cadence * dt).fract();
        }
        for (i, foot) in motion.feet.iter_mut().enumerate() {
            if !spider && i >= 2 {
                continue;
            }
            let bind =
                anchors(if i % 2 == 0 { 1. } else { -1. })[if spider { i / 2 + 1 } else { 0 }];
            let home = self.pos.xz() + (yaw * (bind * size)).xz();
            let phase = (motion.cycle + if i == 1 || i == 2 { 0.5 } else { 0. }).fract();
            let swing = ((phase - 0.46) / 0.54).max(0.);
            let step = foot.get_or_insert(Foot {
                point: home,
                takeoff: home,
                yaw: self.yaw,
                swing,
            });
            if !stepping || speed < 0.03 {
                let blend = if stepping { 1. - (-11. * dt).exp() } else { 1. };
                step.point = step.point.lerp(home, blend);
                step.takeoff = step.point;
                step.yaw += (self.yaw - step.yaw) * blend;
            } else if swing > 0. {
                if step.swing == 0. {
                    step.takeoff = step.point;
                }
                // Include the tangential velocity at the ankle during a pivot.
                let foot_path = travel + (home - self.pos.xz()).perp() * (-yaw_rate);
                let landing = home + foot_path.normalize_or_zero() * stride * 0.23;
                step.point = step.takeoff.lerp(landing, ease(0., 1., swing));
                step.yaw += (self.yaw + pivot * 0.2 - step.yaw) * (1. - (-17. * dt).exp());
            }
            // A tight turn can take a planted foot beyond its reach.
            step.point = home + (step.point - home).clamp_length_max(0.245 * stride);
            step.yaw = self.yaw + (step.yaw - self.yaw).clamp(-0.48, 0.48);
            step.swing = swing;
        }
    }

    pub fn bob(&self, _time: f32) -> f32 {
        self.motion.air + self.lift
    }

    fn contact(&self, index: usize, bind: Vec3) -> (Vec3, Quat) {
        let m = &self.motion;
        let Some(foot) = m.feet[index] else {
            return (bind, Quat::IDENTITY);
        };
        let size = if self.kind == Kind::Boss { 1.75 } else { 1. };
        let delta = (foot.point - self.pos.xz()) / size;
        let lift = (foot.swing * PI).sin().powi(2) * m.speed;
        let injury = if self.impacts[Zone::Legs as usize].x * bind.x > 0. {
            self.impairment(Zone::Legs)
        } else {
            0.
        };
        let tuck = ease(0., 0.9, self.lift);
        let side = bind.x.signum();
        let y = bind.y
            + lift
                * (1. - 0.56 * injury)
                * if self.kind == Kind::Widow {
                    0.254
                } else {
                    0.204 + 0.05 * m.turning.abs()
                }
            + tuck * (0.25 + side * 0.09);
        let root = self.pose().inverse();
        let tilt = -0.25 * lift * (1. - foot.swing * 1.7);
        (
            root * vec3(delta.x, y, delta.y) + vec3(side * 0.08, 0., -0.19 + 0.14 * side) * tuck,
            root * turn(tilt + 0.51 * tuck, foot.yaw, 0.),
        )
    }
}

// Two-link inverse kinematics with the bend direction taken from the rest pose.
fn chain(base: Vec3, bend: Vec3, end: Vec3, start: Vec3, target: Vec3, tip: Quat) -> [Bone; 3] {
    let a = bend - base;
    let b = end - bend;
    let l = a.length();
    let r = b.length();
    let dir = (target - start).normalize_or_zero();
    let d = target
        .distance(start)
        .clamp((l - r).abs() + 0.0001, l + r - 0.0001);
    let along = (d * d + l * l - r * r) / (2. * d);
    let side = (l * l - along * along).max(0.).sqrt();
    let rest = (end - base).normalize();
    let pole = a - rest * rest.dot(a);
    let lateral = (pole - dir * dir.dot(pole)).normalize_or_zero();
    let knee = start + dir * along + lateral * side;
    let ankle = start + dir * d;
    [
        Bone::place(
            base,
            start,
            Quat::from_rotation_arc(a / l, (knee - start).normalize()),
        ),
        Bone::place(
            bend,
            knee,
            Quat::from_rotation_arc(b / r, (ankle - knee).normalize()),
        ),
        Bone::place(end, ankle, tip),
    ]
}

#[derive(Default)]
struct Action {
    wind: f32,
    hit: f32,
    settle: f32,
    lean: f32,
}

impl Enemy {
    fn action(&self) -> (Cue, Action) {
        let t = self.motion.follow();
        let cue = if self.windup > 0. {
            self.cue()
        } else {
            self.motion.release.map_or(self.cue(), |x| x.0)
        };
        let mut a = Action::default();
        let ranged = matches!(cue, Cue::Volley | Cue::Nova | Cue::Focus);
        if self.windup > 0. {
            let p = self.windup;
            let extend = if ranged { 0. } else { ease(0.60, 1., p) };
            a.wind = ease(0., 0.58, p) * (1. - extend);
            a.hit = extend;
        } else if t < 0.56 {
            a.wind = if ranged { 1. - ease(0., 0.11, t) } else { 0. };
            a.hit = if ranged { ease(0., 0.09, t) } else { 1. };
            a.hit *= 1. - ease(0.09, 0.43, t);
            a.settle = ease(0., 0.19, t) * (1. - ease(0.19, 0.53, t));
        }
        if self.style == Style::Rush {
            a.hit = a.hit.max(self.motion.drive.max(ease(0., 0.20, self.surge)));
        }
        (cue, a)
    }

    pub fn rig(&self, time: f32) -> Rig {
        let (cue, a) = self.action();
        self.build_rig(time, cue, a)
    }

    pub fn display_rig(&self, time: f32, lean: f32, attack: f32) -> Rig {
        let cue = if self.kind == Kind::Boss {
            Cue::Volley
        } else {
            self.cue()
        };
        self.build_rig(
            time,
            cue,
            Action {
                wind: attack.clamp(0., 1.),
                lean,
                ..default()
            },
        )
    }

    fn build_rig(&self, time: f32, cue: Cue, a: Action) -> Rig {
        let clock = time + (self.id % 23) as f32 * 0.317;
        match self.kind {
            Kind::Wraith => self.flying_rig(clock, a),
            Kind::Widow => self.widow_rig(clock, a),
            _ => self.walking_rig(clock, cue, a),
        }
    }
}

impl Enemy {
    fn walking_rig(&self, t: f32, cue: Cue, a: Action) -> Rig {
        let mut r = Rig::default();
        let m = &self.motion;
        let phase = self.phase();
        let boss = phase > 0;
        let lead = if m.strike_left { 1. } else { -1. };
        let hurt = self.impairment(Zone::Legs);
        let limp = -self.impacts[Zone::Legs as usize].x.signum() * hurt;
        let call = (self.calling.clamp(0., 1.) * PI).sin().powi(2);
        let inhale = t * if phase == 3 {
            4.7
        } else if boss {
            1.75
        } else {
            2.36
        };
        let breath =
            (inhale + 0.36 * (inhale * 0.43).sin()).sin() * (1. + a.lean + 0.37 * self.awareness);
        // Square the torso as the guard rises, leaving the exposed eyes
        // above the crossed forearms even while skidding into cover.
        let defense = ease(0., 0.72, self.brace);
        let scan = (1. - self.awareness) * (1. - a.wind - a.hit).max(0.) * (1. - m.speed);
        let side_load = self.evade + 0.47 * m.skid.x;
        let plant = if self.impacts[Zone::Legs as usize].x >= 0. {
            1.
        } else {
            -1.
        };
        let knee_drop = m.flinch(Zone::Legs).max(0.);
        let body_hit = m.flinch(Zone::Core);
        let head_hit = m.flinch(Zone::Head);
        let impact = ease(0., 0.19, m.compress);
        let (rush, arc, coil) = match self.style {
            Style::Rush => (a.wind + a.hit, 0., 0.),
            Style::Scythe => (0., (a.wind + a.hit + 0.43 * a.settle).min(1.), 0.),
            Style::Quake => (
                0.,
                0.,
                if self.windup > 0. {
                    ease(0., 0.78, self.windup)
                } else {
                    ease(0., 0.31, self.surge)
                },
            ),
            _ => (0., 0., 0.),
        };
        let airborne = ease(0., 0.65, self.lift);
        let slam = impact
            + if self.style == Style::Quake && self.lift > 0. {
                1. - coil
            } else {
                0.
            };
        let steps = m.cycle * TAU;
        let sway = (steps - 0.46 * PI).cos() * m.speed;
        let swing = steps.cos() * m.speed;
        let stride = swing * (m.drift.y / 2.6).clamp(-1., 1.);
        let slide = (m.drift.x / 5.).clamp(-1., 1.);
        let stagger = self.stagger.min(0.25) * 0.57;
        let hunch = if phase == 3 {
            0.22
        } else if boss {
            -0.044
        } else {
            0.
        };
        let sweep = if self.style == Style::Scythe {
            lead * (0.96 * a.wind - 0.84 * a.hit - 0.46 * a.settle)
        } else if self.style == Style::Rush {
            lead * (-0.43 * a.wind - 0.53 * a.hit + 0.18 * a.settle)
        } else if cue == Cue::Slash && self.style != Style::Quake {
            lead * (0.44 * a.wind - 0.38 * a.hit - 0.52 * a.settle)
        } else {
            0.
        };
        let offset = vec3(
            0.09 * sway + 0.046 * limp + side_load * 0.13 - plant * 0.085 * knee_drop,
            0.019 * breath
                - (0.069 + 0.042 * (2. * steps).cos()) * m.speed
                - 0.09 * a.wind
                - 0.052 * a.settle
                - stagger
                - 0.146 * knee_drop
                - 0.112 * rush
                - 0.18 * arc
                - 0.22 * coil * (1. - airborne)
                - 0.29 * slam
                - 0.031 * side_load.abs(),
            0.102 * a.hit - 0.044 * a.wind - 0.057 * defense - 0.079 * body_hit - 0.046 * m.skid.y,
        );
        let offset = offset.with_y(offset.y * (1. - 0.71 * defense));
        let pelvis = vec3(0., 1.05, -0.06);
        let pitch = 0.017 * breath + 0.098 * m.speed + hunch - 0.11 * a.wind + 0.24 * a.hit
            - 0.086 * a.settle
            + stagger;
        let pitch = pitch
            + 0.078 * m.speed
            + 0.064 * self.awareness
            + 0.22 * m.skid.y
            + 0.19 * body_hit
            + 0.31 * rush
            + 0.21 * arc
            - 0.19 * call
            + 0.33 * slam
            - 0.24 * airborne;
        let body = turn(
            pitch * (1. - 0.88 * defense),
            sweep + 0.22 * stride + 0.22 * slide + a.lean * 0.34 - 0.33 * m.turning
                + 0.25 * lead * call,
            0.078 * sway - 0.106 * slide - 0.052 * limp - 0.29 * side_load
                + 0.19 * plant * knee_drop
                - 0.17 * rush * lead,
        );
        r.body = Bone::place(pelvis, pelvis + offset, body);
        let neck = vec3(0., 1.823, 0.266);
        let tilt = self.impairment(Zone::Head);
        let gaze = turn(
            -m.gaze.y * 0.71 + 0.038 * (t * 2.17).sin() - 0.05 * a.wind
                + 0.11 * a.hit
                + self.recoil.x
                - 0.36 * head_hit
                - 0.34 * call
                - 0.058 * defense
                + 0.11 * rush
                + 0.26 * slam,
            a.lean
                + 0.79 * m.gaze.x
                + 0.13 * sweep
                + 0.064 * (t * 1.23).sin()
                + 0.18 * m.turning
                + scan * 0.15 * (t * 1.94).sin().powi(3),
            0.063 * (t * 1.64).sin() + 0.21 * tilt
                - 0.15 * side_load
                - 0.09 * rush * lead
                - if a.lean > 0. { 0.13 } else { 0. },
        );
        r.head = Bone::place(neck, r.body.point(neck), gaze);
        r.jaw = r.head.child(
            vec3(0., 1.754, 0.375),
            Quat::from_rotation_x(
                (0.077
                    + 0.068 * breath
                    + 0.44 * a.wind
                    + 0.27 * a.hit
                    + tilt * 0.14
                    + 0.53 * call
                    + 0.17 * head_hit
                    + 0.18 * slam
                    + 0.061 * scan * (t * 11.).sin())
                .clamp(0., 0.87),
            ),
        );
        r.crown = r.body.child(
            vec3(0., 1.548, -0.275),
            turn(
                0.085 * breath - 0.34 * coil + 0.27 * slam,
                0.19 * m.turning,
                t * 0.47 + 0.62 * a.wind + 0.89 * a.hit + coil * 0.87 + 0.49 * call,
            ),
        );
        for (i, s) in [1., -1.].into_iter().enumerate() {
            let side = &mut r.sides[i];
            let zone = if i == 0 { Zone::Left } else { Zone::Right };
            let wound = self.impairment(zone);
            let flinch = m.flinch(zone)
                + if zone == self.last {
                    self.recoil.length()
                } else {
                    0.
                };
            let active = lead == s;
            let shoulder = vec3(s * 0.461, 1.696, 0.018);
            let elbow = vec3(s * 0.668, 1.236, -0.113);
            let wrist = vec3(s * 0.732, 0.737, 0.366);
            let mut raise = s * stride * 0.60 * (1. - 0.63 * wound) + 0.032 * breath;
            let mut spread = 0.04 * m.speed + flinch * 0.75 + 0.055 * slide * s;
            let mut twist = 0.04 * (t * 1.71 + s).cos();
            let mut flex = -0.15 * m.speed - 0.29 * (-s * stride).max(0.);
            if boss {
                spread += match phase {
                    1 => 0.18,
                    2 => 0.37,
                    _ => 0.16,
                };
                raise -= match phase {
                    1 => 0.12,
                    2 => 0.29,
                    _ => 0.49,
                };
                flex -= 0.18;
            }
            match cue {
                Cue::Volley => {
                    raise -= 0.51 * a.wind + 1.29 * a.hit;
                    spread += 0.46 * a.wind + 0.19 * a.hit;
                    twist += 0.48 * a.wind - 0.28 * a.hit;
                    flex += -0.73 * a.wind + 0.66 * a.hit;
                }
                Cue::Nova => {
                    raise -= 1.26 * a.wind + 0.34 * a.hit;
                    spread += 0.26 * a.wind + 1.31 * a.hit;
                    twist += -0.52 * a.wind + 0.38 * a.hit;
                    flex += -0.27 * a.wind + 0.49 * a.hit;
                }
                _ if active => {
                    raise += -1.58 * a.wind - 1.32 * a.hit - 0.50 * a.settle;
                    spread += 1.02 * a.wind + 0.26 * a.hit;
                    twist += 0.63 * a.wind - 0.38 * a.hit - 0.44 * a.settle;
                    flex += -0.46 * a.wind + 0.55 * a.hit;
                }
                _ => {
                    spread += 0.45 * a.wind + 0.40 * a.hit;
                    raise += 0.44 * a.hit - 0.18 * a.wind;
                    flex -= 0.32 * a.wind;
                }
            }
            let gesture = call * if active || boss { 1. } else { 0.24 };
            let pump = s * stride * (1. - wound) * 0.21;
            raise += pump + 0.28 * flinch - 0.84 * gesture + 0.25 * m.skid.y;
            spread += 0.13 * m.speed + 0.97 * gesture + 0.15 * s * m.turning;
            twist += s * 0.18 * m.turning - 0.14 * call;
            flex -= 0.26 * m.speed + 0.36 * flinch + 0.47 * gesture;
            let mut upper = turn(raise + 0.24 * wound, s * (twist + 0.11 * wound), s * spread);
            let mut lower = turn(
                flex + 0.25 * wound,
                -s * (0.26 * a.hit + 0.18 * wound),
                s * 0.07 * breath,
            );
            // Rotate each link independently toward its stance direction. The
            // elbow stays at the end of the upper arm under every blend.
            let mut shape = |strength: f32, elbow_dir: Vec3, hand_dir: Vec3| {
                if strength <= 0. {
                    return;
                }
                let arm =
                    Quat::from_rotation_arc((elbow - shoulder).normalize(), elbow_dir.normalize());
                let wrist_dir =
                    Quat::from_rotation_arc((wrist - elbow).normalize(), hand_dir.normalize());
                let blend = strength.clamp(0., 1.);
                upper = upper.slerp(arm, blend);
                lower = lower.slerp(arm.inverse() * wrist_dir, blend);
            };
            shape(
                defense * (1. - 0.68 * wound),
                vec3(0.07 * s, -0.37, 0.29),
                vec3(-0.46 * s, 0.4, 0.24),
            );
            if active {
                shape(
                    rush,
                    vec3(0.04 * s, -0.23, 0.41),
                    vec3(-0.48 * s, 0.37, 0.16),
                );
                shape(
                    arc,
                    vec3(0.47 * s, -0.33, 0.43),
                    vec3(0.24 * s, -0.19, 0.63),
                );
            } else {
                shape(
                    rush,
                    vec3(0.19 * s, -0.26, -0.55),
                    vec3(0.16 * s, -0.42, 0.28),
                );
                shape(
                    arc,
                    vec3(0.39 * s, -0.24, -0.53),
                    vec3(0.15 * s, -0.47, -0.31),
                );
            }
            shape(
                coil,
                vec3(0.245 * s, 0.41, 0.12),
                vec3(-0.19 * s, 0.57, 0.15),
            );
            shape(
                slam,
                vec3(0.14 * s, -0.32, 0.32),
                vec3(-0.13 * s, -0.37, 0.51),
            );
            side.arm = r.body.child(shoulder, upper);
            side.forearm = side.arm.child(elbow, lower);
            side.claw = side.forearm.child(
                wrist,
                turn(
                    0.10 * breath + 0.29 * stride * s - 0.31 * a.hit + 0.49 * wound,
                    -0.15 * s * a.wind,
                    -s * 0.27 * a.settle,
                ),
            );
            let curl =
                0.12 + 0.106 * (t * 3. + s).sin() + 0.22 * a.wind - 0.28 * a.hit + 0.37 * a.settle;
            side.talon = side.claw.child(
                vec3(s * 0.723, 0.606, 0.47),
                turn(curl, 0., -s * curl * 0.71),
            );
            side.thumb = side.claw.child(
                vec3(s * 0.658, 0.675, 0.397),
                turn(curl * 0.58, 0., s * curl * 0.54),
            );
            side.fin = side.arm.child(
                vec3(s * 0.479, 1.779, -0.005),
                turn(
                    0.12 * breath - 0.26 * a.wind,
                    0.,
                    s * (0.14 * a.hit - 0.19 * wound),
                ),
            );
            side.rear = r.body.child(
                vec3(s * 0.414, 1.617, -0.198),
                turn(
                    0.20 * breath + 0.40 * a.wind - 0.23 * a.hit - 0.63 * coil + 0.61 * slam,
                    -s * 0.12 * stride - 0.19 * m.turning - s * 0.38 * arc,
                    s * (0.13 * (t * 2. + s).sin() + 0.27 * a.hit - 0.22 * a.wind
                        + 0.49 * call
                        + 0.43 * coil
                        + 0.41 * gesture),
                ),
            );
            let hip = vec3(s * 0.152, 1.002, -0.048);
            let knee = vec3(s * 0.315, 0.658, 0.204);
            let foot = anchors(s)[0];
            let (ankle, q) = self.contact(i, foot);
            [side.leg, side.shin, side.foot] = chain(hip, knee, foot, r.body.point(hip), ankle, q);
        }
        r
    }

    fn flying_rig(&self, t: f32, a: Action) -> Rig {
        let mut r = Rig::default();
        let m = &self.motion;
        let call = (self.calling.clamp(0., 1.) * PI).sin().powi(2);
        let dodge = self.evade;
        let hurt = m.flinch(Zone::Core);
        let lens_hit = m.flinch(Zone::Head);
        let spiral = if self.style == Style::Spiral {
            (PI * (self.surge.clamp(0., 1.))).sin()
        } else {
            0.
        };
        let roll = barrel_angle(self.style, self.surge, self.id).unwrap_or(m.bank);
        let hand = if self.id.is_multiple_of(2) { 1. } else { -1. };
        let prepare = if self.style == Style::Spiral {
            a.wind * hand
        } else {
            0.
        };
        let bank = (m.drift.x * 0.081 + 0.29 * m.skid.x + 0.31 * m.turning + 0.67 * dodge)
            .clamp(-1.1, 1.)
            * (1. - 0.84 * spiral);
        let thrust = m.drift.y * 0.044 + 0.19 * m.skid.y;
        let beat = t * 7.6 + 0.46 * (t * 3.1).sin();
        // The halo pulses just ahead of the tip on each quarter revolution.
        let pulse = (1. - (4. * roll).cos()) * 0.5 * spiral;
        let aim = turn(
            -0.62 * m.gaze.y + thrust - 0.15 * a.hit - 0.26 * call + 0.18 * hurt + 0.12 * spiral,
            0.52 * m.gaze.x - 0.18 * m.turning + 0.13 * dodge,
            roll - bank + 0.65 * prepare + 0.071 * (t * 2.5).sin(),
        );
        r.body = Bone::place(
            Vec3::ZERO,
            vec3(
                0.13 * dodge,
                0.052 * (t * 2.8).sin() + 0.12 * call - 0.06 * hurt,
                0.10 * a.wind - 0.16 * a.hit + 0.07 * pulse - 0.08 * hurt,
            ),
            aim,
        );
        r.iris = r.body.child(
            vec3(0., 0., 0.21),
            turn(
                -0.32 * m.gaze.y + 0.18 * call + 0.20 * lens_hit,
                0.36 * m.gaze.x - 0.12 * dodge,
                -roll + 0.58 * bank + 0.12 * a.wind,
            ),
        );
        r.crown = r.body.child(
            vec3(0., 0., -0.096),
            turn(
                0.18 * thrust,
                -0.24 * bank,
                t * 0.64 + 0.83 * a.wind + 1.15 * a.hit + roll + 0.31 * pulse + 0.43 * call,
            ),
        );
        for (i, s) in [1., -1.].into_iter().enumerate() {
            let side = &mut r.sides[i];
            let zone = if i == 0 { Zone::Left } else { Zone::Right };
            let wound = self.impairment(zone);
            let flinch = m.flinch(zone);
            let wave = beat + s * 0.19;
            let fold = (s * dodge).max(0.) + 0.56 * spiral + 0.33 * prepare.abs();
            let lift = 0.39 * wave.sin() * (1. - 0.76 * wound) - 0.46 * wound + 0.77 * a.wind
                - 0.40 * a.hit
                + 0.46 * call
                - 0.25 * fold
                + 0.26 * pulse
                - 0.55 * flinch;
            side.arm = r.body.child(
                vec3(s * 0.25, 0.037, -0.091),
                turn(
                    0.20 * wave.cos() + 0.28 * fold - 0.12 * s * bank,
                    s * (0.17 * wave.cos() - 0.52 * a.wind
                        + 0.23 * a.hit
                        + 0.65 * fold
                        + 0.21 * flinch),
                    s * lift,
                ),
            );
            side.forearm = side.arm.child(
                vec3(s * 0.534, 0.111, -0.057),
                turn(
                    0.,
                    s * (0.27 * (wave - 1.1).cos() + 0.48 * fold + 0.35 * flinch),
                    s * (0.39 * (wave - 1.15).sin() + 0.36 * a.wind - 0.27 * wound + 0.31 * fold
                        - 0.22 * call
                        - 0.19 * pulse),
                ),
            );
            side.fin = r.body.child(
                vec3(s * 0.414, 0.010, -0.038),
                turn(
                    0.13 * wave.sin(),
                    s * 0.17 * a.wind,
                    s * (0.14 * wave.cos() + 0.53 * a.wind - 0.26 * a.hit - 0.33 * fold
                        + 0.41 * call),
                ),
            );
            side.rear = r.body.child(
                vec3(s * 0.098, -0.175, 0.015),
                turn(
                    thrust * 1.9 + 0.26 * (wave * 0.58).cos() + 0.28 * spiral + 0.32 * flinch,
                    -0.38 * m.turning + 0.29 * s * call,
                    s * 0.17 * (t * 3. + s).sin() + bank * 1.43 + 0.62 * s * spiral,
                ),
            );
        }
        r
    }

    fn widow_rig(&self, t: f32, a: Action) -> Rig {
        let mut r = Rig::default();
        let m = &self.motion;
        let gather = ease(0., 0.47, m.air);
        let call = (self.calling.clamp(0., 1.) * PI).sin().powi(2);
        let still = (1. - m.speed) * (1. - a.wind - a.hit).max(0.) * (1. - gather);
        let cock = still * (0.33 + 0.67 * self.awareness);
        let probe = (t * 2.45).sin().powi(5) * cock;
        let flinch = m.flinch(Zone::Head);
        let shudder = m.flinch(Zone::Core);
        let bank = self.evade + m.skid.x * 0.63;
        let load = a.wind + m.skid.y * 0.24;
        let squash = (m.compress / 0.24 * PI).sin();
        let sway = (m.cycle * TAU).cos() * m.speed;
        let body = vec3(0., 0.69, -0.04);
        let shift = vec3(
            0.064 * sway + 0.104 * bank + 0.036 * probe,
            0.018 * (t * 2.6).sin() - 0.238 * load + 0.067 * a.hit
                - 0.186 * squash
                - 0.068 * cock
                - 0.08 * shudder
                + 0.146 * call,
            0.13 * a.hit - 0.145 * load + 0.049 * probe - 0.07 * flinch,
        );
        r.body = Bone::place(
            body,
            body + shift,
            turn(
                0.143 * load - 0.061 * m.rise + 0.18 * squash - 0.19 * call + 0.11 * shudder,
                0.12 * sway - 0.22 * m.turning + 0.08 * probe,
                -0.031 * m.drift.x - 0.23 * bank + 0.052 * probe,
            ),
        );
        r.head = r.body.child(
            vec3(0., 0.9, 0.4),
            turn(
                -0.50 * m.gaze.y - 0.22 * a.wind + 0.14 * cock - 0.32 * flinch - 0.20 * call,
                m.gaze.x * 0.64 + 0.17 * probe + 0.33 * m.turning,
                0.09 * (t * 2.4).sin() - 0.28 * probe + 0.22 * bank,
            ),
        );
        r.iris = r.head.child(
            vec3(0., 0.993, 0.603),
            turn(
                -0.28 * m.gaze.y,
                0.33 * m.gaze.x - 0.21 * probe,
                0.64 * a.wind + 0.21 * call,
            ),
        );
        r.jaw = r.head.child(
            vec3(0., 0.789, 0.518),
            turn(
                0.086
                    + 0.35 * a.wind
                    + 0.49 * a.hit
                    + 0.072 * (t * 6.).sin()
                    + 0.31 * call
                    + 0.11 * flinch,
                0.,
                0.,
            ),
        );
        for (i, s) in [1., -1.].into_iter().enumerate() {
            let side = &mut r.sides[i];
            side.fin = r.head.child(
                vec3(s * 0.198, 0.786, 0.365),
                turn(
                    0.16 * call,
                    s * (0.16 * probe + 0.17 * gather),
                    s * (0.42 * a.wind + 0.28 * a.hit + 0.14 * (t * 7. + s).cos() + 0.34 * call),
                ),
            );
            for rear in [false, true] {
                let (base, knee, tip, foot) = if rear {
                    (
                        vec3(s * 0.25, 0.68, -0.22),
                        vec3(s * 0.847, 1.025, -0.472),
                        vec3(s * 1.024, 0.428, -0.674),
                        anchors(s)[2],
                    )
                } else {
                    (
                        vec3(s * 0.25, 0.70, 0.15),
                        vec3(s * 0.686, 1.101, 0.36),
                        vec3(s * 0.968, 0.42, 0.63),
                        anchors(s)[1],
                    )
                };
                let (mut target, mut q) = self.contact(i + if rear { 2 } else { 0 }, foot);
                let extend = if rear { -1. } else { 1. };
                let zone = if rear {
                    Zone::Legs
                } else if i == 0 {
                    Zone::Left
                } else {
                    Zone::Right
                };
                let injury = self.impairment(zone);
                let flick = if rear { 0. } else { (s * probe).max(0.) };
                let recoil = m.flinch(zone).max(0.);
                let cocked = if rear { 0. } else { a.wind };
                target += vec3(
                    s * (0.18 * load - 0.26 * gather - 0.085 * injury + 0.12 * call),
                    0.36 * gather + 0.06 * injury + 0.24 * flick + 0.20 * recoil + 0.23 * cocked,
                    extend * (0.24 * a.hit - 0.24 * gather + 0.10 * load + 0.089 * flick),
                );
                q *= turn(
                    -extend * 0.42 * gather - 0.26 * cocked,
                    0.13 * s * call,
                    -s * (0.24 * gather + 0.27 * flick + 0.22 * recoil),
                );
                let links = chain(
                    base,
                    knee,
                    tip,
                    r.body.point(base),
                    target + q * (tip - foot),
                    q,
                );
                if rear {
                    [side.leg, side.shin, side.foot] = links;
                } else {
                    [side.arm, side.forearm, side.claw] = links;
                }
            }
        }
        r
    }
}

impl Rig {
    /// Intersect each ellipsoid in its own joint frame. The closest point wins.
    pub(super) fn intersect(
        &self,
        e: &Enemy,
        origin: Vec3,
        dir: Vec3,
        time: f32,
    ) -> Option<(f32, Zone, f32)> {
        let scale = if e.kind == Kind::Boss { 1.75 } else { 1. };
        let start = e.local(origin, time);
        let direction = e.pose().inverse() * dir;
        let mut hit = None;
        let mut probe = |joint: Bone, zone: Zone, center: Vec3, radii: Vec3| {
            let inv = joint.rot.conjugate();
            let v = (inv * (joint.point(center) - start)) / radii;
            let d = (inv * direction) / radii;
            let a = d.length_squared();
            let t = v.dot(d) / a;
            let clearance = 1. - (v - d * t).length_squared();
            if clearance < 0. {
                return;
            }
            let half = (clearance / a).sqrt();
            if t + half < 0. {
                return;
            }
            let distance = (t - half).max(0.) * scale;
            if hit.is_none_or(|(best, _, _)| distance < best) {
                hit = Some((distance, zone, clearance.sqrt()));
            }
        };
        match e.kind {
            Kind::Wraith => {
                probe(
                    self.iris,
                    Zone::Head,
                    vec3(0., 0., 0.23),
                    vec3(0.20, 0.22, 0.20),
                );
                probe(self.body, Zone::Core, Vec3::ZERO, vec3(0.49, 0.60, 0.33));
            }
            Kind::Widow => {
                probe(
                    self.iris,
                    Zone::Head,
                    vec3(0., 0.993, 0.697),
                    vec3(0.23, 0.20, 0.18),
                );
                probe(
                    self.head,
                    Zone::Core,
                    vec3(0., 0.89, 0.36),
                    vec3(0.34, 0.32, 0.24),
                );
                probe(
                    self.body,
                    Zone::Core,
                    vec3(0., 0.69, -0.04),
                    vec3(0.48, 0.39, 0.55),
                );
            }
            _ => {
                probe(
                    self.head,
                    Zone::Head,
                    vec3(0., 1.84, 0.405),
                    vec3(0.28, 0.33, 0.29),
                );
                probe(
                    self.body,
                    Zone::Core,
                    vec3(0., 1.435, 0.025),
                    vec3(0.455, 0.55, 0.365),
                );
            }
        }
        for (j, s) in [1., -1.].into_iter().enumerate() {
            let z = if j == 0 { Zone::Left } else { Zone::Right };
            let b = self.sides[j];
            match e.kind {
                Kind::Wraith => {
                    probe(
                        b.arm,
                        z,
                        vec3(s * 0.50, 0.025, -0.04),
                        vec3(0.27, 0.38, 0.2),
                    );
                    probe(
                        b.forearm,
                        z,
                        vec3(s * 0.80, 0.12, -0.045),
                        vec3(0.35, 0.48, 0.19),
                    );
                }
                Kind::Widow => {
                    probe(b.arm, z, vec3(s * 0.54, 0.91, 0.31), vec3(0.29, 0.30, 0.21));
                    probe(
                        b.forearm,
                        z,
                        vec3(s * 0.84, 0.76, 0.51),
                        vec3(0.23, 0.42, 0.24),
                    );
                    probe(
                        b.claw,
                        z,
                        vec3(s * 0.94, 0.29, 0.78),
                        vec3(0.19, 0.30, 0.24),
                    );
                    probe(
                        b.leg,
                        Zone::Legs,
                        vec3(s * 0.59, 0.85, -0.36),
                        vec3(0.35, 0.29, 0.24),
                    );
                    probe(
                        b.shin,
                        Zone::Legs,
                        vec3(s * 0.927, 0.69, -0.57),
                        vec3(0.20, 0.41, 0.24),
                    );
                    probe(
                        b.foot,
                        Zone::Legs,
                        vec3(s * 0.92, 0.22, -0.81),
                        vec3(0.19, 0.28, 0.20),
                    );
                }
                Kind::Ice | Kind::Boss => {
                    probe(
                        b.arm,
                        z,
                        vec3(s * 0.55, 1.67, 0.02),
                        vec3(0.24, 0.31, 0.285),
                    );
                    probe(
                        b.arm,
                        z,
                        vec3(s * 0.63, 1.36, -0.06),
                        vec3(0.19, 0.285, 0.23),
                    );
                    probe(
                        b.forearm,
                        z,
                        vec3(s * 0.72, 0.99, 0.14),
                        vec3(0.19, 0.33, 0.32),
                    );
                    probe(
                        b.claw,
                        z,
                        vec3(s * 0.71, 0.638, 0.45),
                        vec3(0.22, 0.20, 0.19),
                    );
                    let fingers = if e.kind == Kind::Boss {
                        b.claw
                    } else {
                        b.talon
                    };
                    probe(
                        fingers,
                        z,
                        vec3(s * 0.71, 0.442, 0.63),
                        vec3(0.22, 0.22, 0.24),
                    );
                    probe(
                        b.leg,
                        Zone::Legs,
                        vec3(s * 0.23, 0.78, 0.125),
                        vec3(0.23, 0.36, 0.30),
                    );
                    probe(
                        b.shin,
                        Zone::Legs,
                        vec3(s * 0.32, 0.414, 0.005),
                        vec3(0.19, 0.317, 0.26),
                    );
                    probe(
                        b.foot,
                        Zone::Legs,
                        vec3(s * 0.34, 0.094, 0.118),
                        vec3(0.17, 0.118, 0.239),
                    );
                    if e.kind == Kind::Boss {
                        probe(
                            b.rear,
                            z,
                            vec3(s * 0.79, 1.88, -0.25),
                            vec3(0.32, 0.31, 0.19),
                        );
                    }
                }
            }
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    fn actor(kind: Kind) -> Enemy {
        let mut game = Game::new();
        game.spawn(kind, Vec3::ZERO);
        game.enemies.pop().unwrap()
    }

    #[test]
    fn planting_tracks_distance_and_preserves_leg_lengths() {
        let mut e = actor(Kind::Ice);
        let foot = anchors(1.)[0];
        let mut planted = None;
        let mut frames = 0;
        let mut lift = 0_f32;
        e.velocity = Vec3::Z * 3.6;
        for n in 0..220 {
            e.pos += e.velocity * DT;
            e.advance_pose(Vec3::Z * 16., DT);
            let rig = e.rig(n as f32 * DT);
            let leg = rig.sides[0];
            let pivot = vec3(0.315, 0.658, 0.204);
            assert!(leg.leg.point(pivot).distance(leg.shin.point(pivot)) < 0.0001);
            assert!(leg.shin.point(foot).distance(leg.foot.point(foot)) < 0.0001);
            let position = e.pos + e.pose() * leg.foot.point(foot);
            lift = lift.max(position.y - foot.y);
            if n > 90 && e.motion.cycle < 0.46 {
                let start = planted.get_or_insert(position);
                assert!(
                    position.distance(*start) < 0.01,
                    "foot slid: {start:?} -> {position:?}"
                );
                frames += 1;
            } else {
                planted = None;
            }
        }
        assert!(frames > 30 && lift > 0.14);
    }

    #[test]
    fn stride_phase_and_attack_release_are_frame_independent() {
        let run = |hz: usize| {
            let mut e = actor(Kind::Ice);
            let dt = 1. / hz as f32;
            e.velocity = vec3(1., 0., 3.);
            for _ in 0..hz {
                e.pos += e.velocity * dt;
                e.advance_pose(Vec3::Z * 10., dt);
            }
            e.motion.cycle
        };
        assert!((run(30) - run(144)).abs() < 0.001);
        let mut e = actor(Kind::Ice);
        let claw = vec3(-0.732, 0.737, 0.366);
        let pose = |e: &Enemy| e.rig(1.).part("IceClawR", claw).unwrap().translation;
        let idle = pose(&e);
        e.windup = 0.68;
        let raised = pose(&e);
        e.windup = 0.999;
        let strike = pose(&e);
        e.motion.fire(e.cue());
        e.windup = 0.;
        assert!(pose(&e).distance(strike) < 0.01);
        assert!(strike.distance(raised) > 0.65 && idle.distance(strike) > 0.60);
        for _ in 0..70 {
            e.advance_pose(vec3(0., 1.34, 10.), DT);
        }
        assert!(idle.distance(pose(&e)) < 0.005);
    }

    #[test]
    fn parent_and_child_share_pivots_during_display_and_attacks() {
        let mut e = actor(Kind::Ice);
        for attack in [0., 0.5, 1.] {
            let rig = e.display_rig(0.45, 0.28, attack);
            let side = rig.sides[0];
            for (parent, name, bind) in [
                (rig.head, "IceJaw", vec3(0., 1.754, 0.375)),
                (side.arm, "IceForearmL", vec3(0.668, 1.236, -0.113)),
                (side.forearm, "IceClawL", vec3(0.732, 0.737, 0.366)),
                (side.claw, "IceTalonL", vec3(0.723, 0.606, 0.47)),
            ] {
                assert!(
                    rig.part(name, bind)
                        .unwrap()
                        .translation
                        .distance(parent.point(bind))
                        < 1e-5
                );
            }
        }
        e.kind = Kind::Boss;
        let ring = e.rig(0.).crown;
        assert!(ring.rot.angle_between(e.rig(1.).crown.rot) > 0.25);
        assert_eq!(zone("IceKneeRearR"), Some(Zone::Legs));
        assert_eq!(zone("IceTalonL"), Some(Zone::Left));
        assert!(e.rig(0.).part("Prop", Vec3::ZERO).is_none());
    }

    #[test]
    fn airborne_eye_and_wing_tip_share_the_render_pose() {
        let mut e = actor(Kind::Widow);
        e.motion.jump(0.36);
        for _ in 0..20 {
            e.advance_pose(Vec3::Z * 7., DT);
        }
        let peak = e.bob(0.);
        assert!(peak > 0.54);
        let rig = e.rig(0.16);
        let iris = rig.part("IceIris", vec3(0., 0.993, 0.603)).unwrap();
        let eye = iris.translation + iris.rotation * Vec3::Z * 0.094 + Vec3::Y * peak;
        let hit = rig
            .intersect(&e, eye + Vec3::Z * 3., Vec3::NEG_Z, 0.16)
            .unwrap();
        assert_eq!(hit.1, Zone::Head);
        assert!(hit.2 > 0.99);
        for _ in 0..28 {
            e.advance_pose(Vec3::Z * 7., DT);
        }
        assert_eq!(e.bob(0.4), 0.);
        assert!(e.motion.compress > 0.);
        let mut w = actor(Kind::Wraith);
        w.windup = 0.64;
        let rig = w.rig(0.9);
        let bind = vec3(0.534, 0.111, -0.057);
        let tip = rig.part("IceTipL", bind).unwrap();
        let center = tip.translation + tip.rotation * (vec3(0.80, 0.12, -0.045) - bind);
        let hit = rig
            .intersect(&w, center + Vec3::Z * 3., Vec3::NEG_Z, 0.9)
            .unwrap();
        assert_eq!(hit.1, Zone::Left);
    }

    #[test]
    fn flight_banks_and_an_injured_wing_moves_asymmetrically() {
        let mut w = actor(Kind::Wraith);
        w.velocity = Vec3::X * 3.;
        for _ in 0..40 {
            w.advance_pose(Vec3::Z * 8., DT);
        }
        let steady = w.rig(1.);
        assert!((steady.body.rot * Vec3::Y).x > 0.1);
        w.wounds[Zone::Right as usize] = 40;
        let injured = w.rig(1.);
        assert!(
            steady.sides[0]
                .arm
                .rot
                .angle_between(injured.sides[0].arm.rot)
                < 0.001
        );
        assert!(
            steady.sides[1]
                .arm
                .rot
                .angle_between(injured.sides[1].arm.rot)
                > 0.13
        );
    }

    #[test]
    fn moving_pupil_and_airborne_face_are_hit_where_rendered() {
        let mut w = actor(Kind::Wraith);
        w.style = Style::Spiral;
        let mut previous = None;
        let mut turns = 0.;
        for slot in 0..5 {
            w.surge = 1. - slot as f32 * 0.227;
            w.pos = vec3((w.surge * PI).sin() * 2.28, 3. + (w.surge * PI).sin(), 0.);
            w.advance_pose(Vec3::Z * 9., DT);
            let rig = w.rig(0.);
            let iris = rig.part("IceIris", vec3(0., 0., 0.21)).unwrap();
            let eye = w.pos + w.pose() * (iris.translation + iris.rotation * Vec3::Z * 0.02);
            let hit = rig
                .intersect(&w, eye + Vec3::Z * 3., Vec3::NEG_Z, 0.)
                .unwrap();
            assert_eq!(hit.1, Zone::Head);
            assert!(hit.2 > 0.99);
            if let Some(q) = previous {
                turns += rig.body.rot.angle_between(q);
            }
            previous = Some(rig.body.rot);
        }
        assert!((turns - TAU).abs() < 0.05);
        let mut boss = actor(Kind::Boss);
        boss.style = Style::Quake;
        boss.lift = 3.9;
        boss.surge = 0.5;
        boss.advance_pose(Vec3::Z * 10., DT);
        let rig = boss.rig(0.);
        let bind = vec3(0., 1.823, 0.266);
        let face = rig.part("IceHead", bind).unwrap();
        let center = boss.pos
            + Vec3::Y * boss.lift
            + boss.pose()
                * (face.translation + face.rotation * (vec3(0., 1.84, 0.405) - bind))
                * 1.75;
        let hit = rig
            .intersect(&boss, center + Vec3::Z * 5., Vec3::NEG_Z, 0.)
            .unwrap();
        assert_eq!(hit.1, Zone::Head);
        assert!(hit.2 > 0.99);
        boss.lift = 0.;
        boss.surge = 0.;
        boss.advance_pose(Vec3::Z * 10., DT);
        let floor = boss.rig(0.);
        let wrist = vec3(0.732, 0.737, 0.366);
        assert!(rig.sides[0].claw.point(wrist).y - floor.sides[0].claw.point(wrist).y > 1.);
        assert_eq!(boss.bob(0.), 0.);
    }

    #[test]
    fn guarded_claws_cover_the_torso_and_the_sweep_reaches_across_it() {
        let mut e = actor(Kind::Ice);
        let wrist = vec3(-0.732, 0.737, 0.366);
        let idle = e.rig(0.).sides[1].claw.point(wrist);
        e.brace = 1.;
        let guard = e.rig(0.).sides[1].claw.point(wrist);
        assert!(guard.y > idle.y + 0.52 && guard.x.abs() < 0.4);
        e.brace = 0.;
        e.style = Style::Scythe;
        e.windup = 0.57;
        let cock = e.rig(0.).sides[1].claw.point(wrist);
        e.windup = 1.;
        let sweep = e.rig(0.).sides[1].claw.point(wrist);
        assert!((cock.x - sweep.x).abs() > 0.88);
        assert!(sweep.y < guard.y - 0.31);
        e.style = Style::Rush;
        let guard = e.rig(0.).sides[1].claw.point(wrist);
        assert!(guard.distance(sweep) > 0.34);
    }

    #[test]
    fn independent_hits_have_frame_rate_invariant_recovery() {
        let advance = |hz: usize| {
            let mut e = actor(Kind::Ice);
            e.wounds[Zone::Left as usize] = 28;
            e.wounds[Zone::Legs as usize] = 12;
            for _ in 0..(hz / 10) {
                e.advance_pose(Vec3::Z * 10., 1. / hz as f32);
            }
            let hit = e.motion.flinch(Zone::Left);
            assert!(hit > 0.17);
            assert_eq!(e.motion.flinch(Zone::Right), 0.);
            assert!(e.motion.flinch(Zone::Legs) > 0.);
            for _ in 0..hz {
                e.advance_pose(Vec3::Z * 10., 1. / hz as f32);
            }
            assert!(e.motion.flinch(Zone::Left).abs() < 0.001);
            hit
        };
        assert!((advance(30) - advance(120)).abs() < 0.001);
    }

    #[test]
    fn turning_on_the_spot_steps_and_calls_do_not_move_the_root() {
        let mut e = actor(Kind::Ice);
        for _ in 0..40 {
            e.yaw += 4. * DT;
            e.advance_pose(Vec3::Z * 10., DT);
        }
        assert!(e.motion.cycle > 0.18 && e.motion.turning > 0.55);
        let jaw = vec3(0., 1.754, 0.375);
        let quiet = e.rig(0.).part("IceJaw", jaw).unwrap();
        e.calling = 0.5;
        let call = e.rig(0.).part("IceJaw", jaw).unwrap();
        assert!(quiet.translation.distance(call.translation) > 0.14);
        assert_eq!(e.pos, Vec3::ZERO);
        let mut w = actor(Kind::Wraith);
        let free = w.rig(0.).sides[0].forearm.rot;
        w.evade = 1.;
        assert!(w.rig(0.).sides[0].forearm.rot.angle_between(free) > 0.55);
    }
}
