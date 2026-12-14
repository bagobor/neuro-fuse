//! Reuse a small pool of meshes. All timing comes from the attack in the simulation.
use super::*;
use crate::sim::Cue;

#[derive(Component)]
pub struct Marker(usize);
pub fn setup(mut commands: Commands) {
    for i in 0..176 {
        commands.spawn((
            Marker(i),
            Mesh3d::default(),
            MeshMaterial3d::<StandardMaterial>::default(),
            Visibility::Hidden,
        ));
    }
}
fn segment(a: Vec3, b: Vec3, w: f32) -> Transform {
    Transform::from_translation((a + b) * 0.5)
        .with_rotation(Quat::from_rotation_arc(
            Vec3::Z,
            (b - a).normalize_or(Vec3::Z),
        ))
        .with_scale(vec3(w, w, b.distance(a).max(0.001)))
}
type MarkData<'a> = (
    &'a Marker,
    &'a mut Mesh3d,
    &'a mut MeshMaterial3d<StandardMaterial>,
    &'a mut Transform,
    &'a mut Visibility,
);

pub fn draw(session: Res<Session>, g: Res<Game>, art: Res<Art>, mut markers: Query<MarkData>) {
    let mut list = Vec::with_capacity(32);
    if session.screen == Screen::Running {
        for e in &g.enemies {
            if e.forming > 0. {
                continue;
            }
            if e.exposed() {
                let z = e.center()
                    + Vec3::Y
                        * match e.kind {
                            Kind::Widow => 0.90,
                            Kind::Wraith => 1.05,
                            _ => 1.37,
                        };
                let p = z + Vec3::Y * 0.08 * (g.time * 10.).sin();
                for side in [-1., 1.] {
                    let a = vec3(0.19 * side, 0.18, 0.);
                    list.push((
                        &art.cube,
                        3,
                        segment(p, p + Quat::from_rotation_y(e.yaw) * a, 0.06),
                    ));
                }
                list.push((
                    &art.ring,
                    3,
                    Transform::from_translation(e.pos + Vec3::Y * 0.10)
                        .with_scale(vec3(0.85, 1.3, 0.85)),
                ));
            }
            use sim::Style;
            let f = e.windup;
            let ground = e.pos.with_y(0.066);
            let ring = |p: Vec3, r: f32| Transform::from_translation(p).with_scale(vec3(r, 1., r));
            if let Some((site, r)) = e.shock() {
                for (delta, tint) in [(0., 4), (-0.29, 1)] {
                    list.push((
                        &art.ring,
                        tint,
                        ring(site + Vec3::Y * 0.13, (r + delta).max(0.05)),
                    ));
                }
                for i in 0..18 {
                    let n = Quat::from_rotation_y(i as f32 * PI / 9. + r * 0.035) * Vec3::Z;
                    let base = site + n * r + Vec3::Y * 0.09;
                    list.push((
                        &art.cube,
                        4,
                        segment(base, base + Vec3::Y * 0.25 - n * 0.27, 0.039),
                    ));
                }
            }
            if e.guard_active() {
                let facing = Quat::from_rotation_y(e.yaw);
                for side in [-1., 1.] {
                    let p = e.center() + facing * vec3(0.45 * side, -0.04, 0.48);
                    let q = facing * Quat::from_rotation_y(side * 0.42);
                    for sign in [-1., 1.] {
                        list.push((
                            &art.cube,
                            0,
                            segment(
                                p + q * vec3(0., sign * 0.30, 0.),
                                p + q * vec3(-side * 0.27, sign * 0.16, 0.),
                                0.024,
                            ),
                        ));
                    }
                }
            }
            if f > 0. || e.surge > 0. {
                let locked = e.aim_point();
                let axis = (locked - e.pos).with_y(0.).normalize_or(Vec3::Z);
                let side = axis.cross(Vec3::Y);
                let tint = if f >= 0.42 || e.surge > 0. { 1 } else { 4 };
                match e.style {
                    Style::Rush => {
                        let length = (locked - e.pos).xz().length().min(15.);
                        for sign in [-1., 1.] {
                            let edge = ground + side * sign * 1.12;
                            list.push((
                                &art.cube,
                                tint,
                                segment(edge, edge + axis * length, 0.032 + 0.024 * f),
                            ));
                            for j in 0..5 {
                                let u = (j as f32 * 0.2 + g.time * 0.42).fract();
                                let tip = ground + axis * length * u;
                                list.push((
                                    &art.cube,
                                    4,
                                    segment(tip, tip + side * sign * 0.42 - axis * 0.33, 0.038),
                                ));
                            }
                        }
                        let top = e.center() + Vec3::Y * 0.31;
                        if e.surge > 0. {
                            for sign in [-1., 1.] {
                                let p = top + side * sign * 0.68;
                                list.push((&art.cube, 1, segment(p, p - axis * 1.45, 0.041)));
                            }
                        }
                        continue;
                    }
                    Style::Scythe => {
                        let r = e.sweep_range();
                        let arc =
                            |u: f32| ground + Quat::from_rotation_y(3.60 * (u - 0.5)) * axis * r;
                        for j in 0..21 {
                            let a = j as f32 / 21.;
                            list.push((
                                &art.cube,
                                if a <= f { 1 } else { 7 },
                                segment(arc(a), arc(a + 0.042), 0.052),
                            ));
                        }
                        for sign in [-1., 1.] {
                            let hand = ground + Vec3::Y * 0.35;
                            list.push((
                                &art.cube,
                                4,
                                segment(hand, hand + axis * (r * 0.69) + side * sign * 0.62, 0.024),
                            ));
                        }
                        continue;
                    }
                    Style::Quake => {
                        let p = locked.with_y(0.092);
                        let r = if e.surge > 0. { e.surge } else { 1. };
                        list.push((&art.ring, tint, ring(p, 2.3)));
                        list.push((
                            &art.ring,
                            4,
                            ring(p + Vec3::Y * 0.025, (3.75 - 1.45 * f) * r),
                        ));
                        for j in 0..12 {
                            let axis = Quat::from_rotation_y(j as f32 * PI / 6. + g.time) * Vec3::Z;
                            list.push((
                                &art.cube,
                                tint,
                                segment(p + axis * 2.83, p + axis * 2.48 + Vec3::Y * 0.23, 0.05),
                            ));
                        }
                        if f > 0. {
                            list.push((&art.cube, 4, segment(ground, p, 0.025)));
                        }
                        continue;
                    }
                    Style::Spiral => {
                        let front = (locked - e.center()).normalize_or(Vec3::Z);
                        let cross = front.cross(Vec3::Y).normalize_or(Vec3::X);
                        let p = e.center() + front * 0.81;
                        for j in 0..5 {
                            let angle = j as f32 * PI * 0.4 + g.time * 5.6;
                            let reach = cross * angle.cos() + front.cross(cross) * angle.sin();
                            let radius = if e.surge > 0. {
                                0.88 * e.surge
                            } else {
                                1.15 - 0.72 * f
                            };
                            let at = p + reach * radius;
                            let tint = match g.neural.flavor(e, j) {
                                Flavor::Flux => 0,
                                Flavor::Nova => 1,
                                Flavor::Blight => 7,
                                Flavor::Return => 3,
                            };
                            list.push((
                                &art.ball,
                                tint,
                                Transform::from_translation(at)
                                    .with_scale(Vec3::splat(0.084 + f * 0.024)),
                            ));
                            list.push((
                                &art.cube,
                                tint,
                                segment(at, at - reach * 0.18 - front * 0.25, 0.034),
                            ));
                        }
                        continue;
                    }
                    Style::Standard => {}
                }
            }
            if f <= 0. {
                continue;
            }
            let aim = e.warns_at(g.pos);
            let d = aim - e.center();
            let yaw = d.x.atan2(d.z);
            let dir = Quat::from_rotation_y(yaw);
            let foot = e.pos.with_y(0.052);
            let charge = 0.018 + f * f * 0.058;
            let tint = |index| match g.neural.flavor(e, index) {
                Flavor::Flux => 0,
                Flavor::Blight => 7,
                Flavor::Nova => 1,
                Flavor::Return => 3,
            };
            match e.cue() {
                Cue::Skitter => {
                    // The lane locks when the Widow commits to the lunge.
                    let length = (d.xz().length() + 0.6).min(8.4);
                    for sign in [-1., 1.] {
                        let base = foot + dir * vec3(sign * 0.61, 0., 0.);
                        list.push((
                            &art.cube,
                            4,
                            segment(base, base + dir * Vec3::Z * length, charge),
                        ));
                        let tip = foot + dir * Vec3::Z * length * f;
                        list.push((
                            &art.cube,
                            4,
                            segment(tip, tip + dir * vec3(sign * 0.55, 0., -0.62), 0.065),
                        ));
                    }
                }
                Cue::Slash => {
                    let r = if e.kind == Kind::Boss { 3.25 } else { 2.05 };
                    for i in 0..9 {
                        let point = |j: f32| {
                            foot + Quat::from_rotation_y(yaw + (j - 4.5) * 0.245) * Vec3::Z * r
                        };
                        list.push((
                            &art.cube,
                            if (i as f32) < f * 9. { 4 } else { 1 },
                            segment(point(i as f32), point((i + 1) as f32), charge),
                        ));
                    }
                }
                Cue::Focus | Cue::Volley => {
                    let fan = g.neural.fan(e.kind);
                    let p = e.center() + dir * Vec3::Z * if fan >= 2 { 0.91 } else { 0.56 };
                    list.push((
                        &art.ball,
                        tint(0),
                        Transform::from_translation(p).with_scale(Vec3::splat(0.045 + f * 0.24)),
                    ));
                    for i in -fan..=fan {
                        let ray =
                            Quat::from_rotation_y(i as f32 * g.spread()) * d.normalize_or_zero();
                        let tip = p + ray * (0.88 + f * 1.55);
                        list.push((&art.cube, tint(i), segment(p, tip, charge)));
                    }
                    let r = 0.86 - 0.59 * f;
                    list.push((
                        &art.ring,
                        tint(0),
                        Transform::from_translation(p)
                            .with_rotation(dir * Quat::from_rotation_x(PI * 0.5))
                            .with_scale(vec3(r, 1., r)),
                    ));
                }
                Cue::Nova => {
                    let count = g.neural.ring_count();
                    for i in 0..count {
                        let dir = Quat::from_rotation_y(e.yaw + i as f32 * PI * 2. / count as f32)
                            * Vec3::Z;
                        let at = foot + Vec3::Y * 0.67;
                        list.push((
                            &art.cube,
                            tint(i),
                            segment(at + dir * 1.2, at + dir * (1.61 + f * 2.2), charge),
                        ));
                    }
                }
                Cue::Impact => {}
            }
        }
    }
    for (marker, mut mesh, mut material, mut tr, mut vis) in &mut markers {
        if let Some((shape, index, tf)) = list.get(marker.0) {
            *vis = Visibility::Inherited;
            if mesh.0 != **shape {
                mesh.0 = (*shape).clone();
            }
            if material.0 != art.sparks[*index] {
                material.0 = art.sparks[*index].clone();
            }
            *tr = *tf;
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }
}
