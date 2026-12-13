//! Reuse a small pool of meshes. All timing comes from the attack in the simulation.
use super::*;
use crate::sim::Cue;

#[derive(Component)]
pub struct Marker(usize);
pub fn setup(mut commands: Commands) {
    for i in 0..96 {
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
            let f = e.windup;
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
