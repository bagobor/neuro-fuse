//! World-space cues for the live objectives. Every collider and its visual use the same centers.
use super::*;
use crate::{
    Screen, Session,
    sim::mission::{DAIS, DECK, EXIT, Task, WARNING},
};

#[derive(Component, Copy, Clone)]
pub enum Signal {
    Return,
    Iris,
    Core(usize),
    Tether,
    Cage(usize),
    Pulse(usize),
    Rotor,
    Sweep,
    Arc(usize),
    Warning,
}

fn surface(mats: &mut Assets<StandardMaterial>, color: Vec3) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(color.x, color.y, color.z),
        ..default()
    })
}

pub(super) fn build(
    c: &mut Commands,
    m: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    level: usize,
) {
    let jade = surface(mats, vec3(0.01, 4.6, 3.6));
    let gold = surface(mats, vec3(5.7, 1.56, 0.016));
    let red = surface(mats, vec3(6., 0.013, 0.075));
    let purple = surface(mats, vec3(2.99, 0.02, 5.));
    let steel = mats.add(StandardMaterial {
        base_color: Color::srgb(0.065, 0.085, 0.13),
        metallic: 0.54,
        perceptual_roughness: 0.38,
        ..default()
    });
    let annulus = m.add(Torus::new(0.978, 1.022));
    let wire = m.add(Torus::new(0.991, 1.009));
    let block = m.add(Cuboid::default());
    let crystal = m.add(Sphere::new(1.).mesh().ico(1).unwrap());
    let spawn =
        |c: &mut Commands, shape: &Handle<Mesh>, mat: &Handle<StandardMaterial>, tf, prop| {
            c.spawn((
                Architecture,
                prop,
                Transform::from_translation(tf),
                Mesh3d(shape.clone()),
                MeshMaterial3d(mat.clone()),
            ))
            .id()
        };
    if level <= 2 {
        let eye = vec3(EXIT.x, 2.08, EXIT.y);
        spawn(c, &annulus, &jade, eye, Signal::Return);
        let portal = spawn(c, &wire, &jade, eye, Signal::Iris);
        c.queue(move |w: &mut World| {
            let mat = w.resource_mut::<Assets<Portal>>().add(Portal {
                color: vec4(0.03, 3.6, 2.4, 1.),
            });
            let disc = w.resource_mut::<Assets<Mesh>>().add(Circle::new(1.));
            for rot in [-FRAC_PI_2, FRAC_PI_2] {
                w.entity_mut(portal).with_child((
                    Mesh3d(disc.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(rot)),
                ));
            }
        });
    }
    if level == 2 {
        let p = vec3(DAIS.x, DECK, DAIS.y);
        let plate = m.add(Cylinder::new(3.35, 0.21).mesh().resolution(32).build());
        c.spawn((
            Architecture,
            Mesh3d(plate),
            MeshMaterial3d(steel.clone()),
            Transform::from_translation(p - Vec3::Y * 0.105),
        ));
        for r in [1.14, 2.92, 3.33] {
            c.spawn((
                Architecture,
                Mesh3d(wire.clone()),
                MeshMaterial3d(if r > 3. { gold.clone() } else { jade.clone() }),
                Transform::from_translation(p).with_scale(vec3(r, 3.3, r)),
            ));
        }
        for i in 0..32 {
            let a = i as f32 * PI / 16.;
            let radial = vec3(a.sin(), 0., a.cos());
            let tf = Transform::from_translation(p + radial * 3.34 - Vec3::Y * 0.185)
                .with_rotation(Quat::from_rotation_y(a))
                .with_scale(vec3(0.47, 0.29, 0.1));
            c.spawn((
                Architecture,
                Mesh3d(block.clone()),
                MeshMaterial3d(if i % 2 == 0 {
                    steel.clone()
                } else {
                    gold.clone()
                }),
                tf,
            ));
            let panel = Transform::from_translation(p + radial * 2.45 + Vec3::Y * 0.031)
                .with_rotation(Quat::from_rotation_y(a))
                .with_scale(vec3(0.28, 0.018, 0.62));
            c.spawn((
                Architecture,
                Signal::Arc(i),
                Mesh3d(block.clone()),
                MeshMaterial3d(jade.clone()),
                panel,
            ));
        }
        for i in 0..4 {
            let a = i as f32 * FRAC_PI_2 + 0.65;
            c.spawn((
                Architecture,
                Mesh3d(block.clone()),
                MeshMaterial3d(steel.clone()),
                Transform::from_translation(p + vec3(3.26 * a.cos(), 3.64, 3.26 * a.sin()))
                    .with_scale(vec3(0.11, 7.5, 0.11)),
            ));
        }
        c.spawn((
            Architecture,
            Mesh3d(annulus.clone()),
            MeshMaterial3d(gold.clone()),
            Transform::from_translation(p + Vec3::Y * 7.3).with_scale(Vec3::splat(3.32)),
        ));
        spawn(c, &annulus, &gold, p + Vec3::Y * 0.48, Signal::Rotor);
        spawn(c, &block, &red, Vec3::ZERO, Signal::Sweep);
        for i in 0..2 {
            c.spawn((
                Architecture,
                Mesh3d(wire.clone()),
                MeshMaterial3d(red.clone()),
                Transform::from_xyz(0., 0.14 + i as f32 * 0.35, 0.)
                    .with_scale(Vec3::splat(0.72 - i as f32 * 0.22)),
            ));
        }
    }
    if level > 1 {
        for i in 0..if level == 2 { 3 } else { 1 } {
            let entity = spawn(
                c,
                if level == 3 { &block } else { &crystal },
                &gold,
                Vec3::ZERO,
                Signal::Core(i),
            );
            if level == 3 {
                for j in 0..4 {
                    let a = j as f32 * FRAC_PI_2;
                    c.entity(entity).with_child((
                        Mesh3d(block.clone()),
                        MeshMaterial3d(purple.clone()),
                        Transform::from_xyz(1.07 * a.cos(), 1.07 * a.sin(), 0.)
                            .with_scale(vec3(0.21, 0.21, 2.2)),
                    ));
                }
            }
            for j in 0..if level == 3 { 1 } else { 3 } {
                c.entity(entity).with_child((
                    Mesh3d(annulus.clone()),
                    MeshMaterial3d(if j == 0 { jade.clone() } else { gold.clone() }),
                    Transform::from_rotation(Quat::from_rotation_z(j as f32 * PI / 3.))
                        .with_scale(Vec3::splat(1.42)),
                ));
            }
            c.entity(entity).with_child((
                PointLight {
                    intensity: 7100.,
                    color: Color::srgb(1., 0.48, 0.06),
                    radius: 1.,
                    range: 6.,
                    ..default()
                },
                Transform::IDENTITY,
            ));
        }
    }
    if level == 3 {
        spawn(c, &block, &gold, Vec3::ZERO, Signal::Tether);
        for i in 0..4 {
            spawn(c, &wire, &purple, Vec3::ZERO, Signal::Cage(i));
        }
        for i in 0..3 {
            spawn(c, &wire, &red, Vec3::ZERO, Signal::Pulse(i));
        }
        spawn(c, &annulus, &red, Vec3::ZERO, Signal::Warning);
    }
}

pub fn update(
    g: Res<Game>,
    session: Res<Session>,
    mut props: Query<(&Signal, &mut Transform, &mut Visibility)>,
) {
    let t = g.time;
    let m = &g.mission;
    let boss = g.enemies.iter().find(|e| e.kind == Kind::Boss);
    for (&s, mut tr, mut vis) in &mut props {
        let mut show = true;
        match s {
            Signal::Return | Signal::Iris => {
                show = g.task() == Task::Escape;
                tr.rotation = Quat::from_rotation_x(FRAC_PI_2);
                tr.scale = Vec3::splat(if matches!(s, Signal::Return) {
                    2.15 + 0.048 * (t * 4.).sin()
                } else {
                    1.98
                });
            }
            Signal::Arc(i) => {
                show = (i as f32) < m.charge * 32.;
            }
            Signal::Rotor => {
                show = g.task() == Task::Lift;
                tr.translation.y = DECK + 0.58 + 0.49 * (t * 2.7).sin();
                tr.scale = Vec3::splat(3.08);
            }
            Signal::Sweep => {
                show = g.task() != Task::Escape;
                let a = m.sweep;
                tr.translation = vec3(8.9 * a.cos(), 0.61, 8.9 * a.sin());
                tr.rotation = Quat::from_rotation_y(-a);
                tr.scale = vec3(16.36, 0.13, 0.129);
            }
            Signal::Core(i) => {
                if let Some(point) = g.node(i) {
                    tr.translation = point;
                    if g.wave == 3 {
                        tr.scale = vec3(1.02, 1.02, 1.29);
                        tr.rotation = Quat::from_euler(EulerRot::YXZ, t * 1.2, 0.75, 0.78);
                    } else {
                        tr.scale =
                            Vec3::splat(0.63 + 0.04 * m.cores[i] as f32 + 0.035 * (t * 5.3).sin());
                        tr.rotation =
                            Quat::from_euler(EulerRot::YXZ, t * 0.77, t * 1.35, i as f32 * 2.);
                    }
                } else {
                    show = false;
                }
            }
            Signal::Tether => {
                if let (Some(b), Some(a)) = (boss, g.node(0)) {
                    let d = b.pos + Vec3::Y * 2.67 - a;
                    tr.translation = a + d * 0.5;
                    tr.rotation = Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z));
                    let width = 0.097 + 0.045 * (t * 16.).sin();
                    tr.scale = vec3(width, width, d.length().max(0.01));
                } else {
                    show = false;
                }
            }
            Signal::Cage(i) => {
                show = m.shield;
                if let Some(b) = boss {
                    tr.translation = b.pos + Vec3::Y * 2.13;
                    tr.rotation = Quat::from_euler(
                        EulerRot::YXZ,
                        t * 1.7 + i as f32 * 0.87,
                        i as f32 * 0.59,
                        t * 0.55,
                    );
                    tr.scale = Vec3::splat(2.68);
                }
            }
            Signal::Pulse(i) => {
                if let Some((p, remaining)) = m.blast {
                    let r = match i {
                        0 => 3.6,
                        1 => 3.6 * remaining / WARNING,
                        _ => 3.49,
                    };
                    tr.translation = vec3(p.x, 0.051 + i as f32 * 0.018, p.y);
                    tr.scale = vec3(r, 3., r);
                } else {
                    show = false;
                }
            }
            Signal::Warning => {
                show = false;
                if let Some(b) = boss
                    && b.windup > 0.
                    && b.ring()
                {
                    show = true;
                    tr.translation = b.pos + Vec3::Y * (1. + b.windup * 1.7);
                    tr.scale = Vec3::splat(1.96 + 0.53 * b.windup);
                }
            }
        }
        *vis = if show && g.drill.is_none() && !session.title() && session.screen != Screen::Film {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}
