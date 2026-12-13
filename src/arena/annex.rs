use super::*;
#[path = "route.rs"]
mod route;
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Portal {
    #[uniform(0)]
    pub(super) color: Vec4,
}
impl Material for Portal {
    fn fragment_shader() -> ShaderRef {
        "portal.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}
use crate::{
    Screen, Session,
    map::{Circuit, GATES},
};

#[derive(Component)]
pub enum Prop {
    Terminal(usize),
    Gate(usize),
    Beacon(usize),
    Pulse(f32),
    Fan(f32),
    Specter(usize),
    Lamp(usize),
    Exit(usize),
}

fn corridor(city: &mut City, s: f32, level: usize) {
    city.place(Vec3::ZERO, 0.);
    let signal = if level == 3 { Violet } else { Ice };
    let block = |city: &mut City, surface, x, y, z, w, h, d| {
        city.slab(surface, vec3(s * x, y, z), vec3(w, h, d))
    };
    block(city, Carbon, 22.5, -0.15, 0., 9.04, 0.3, 6.);
    block(city, Carbon, 22.5, 9.2, 0., 9.04, 0.4, 6.);
    for side in [-1., 1.] {
        block(city, Carbon, 22.5, 4.45, side * 3.12, 9.4, 9.2, 0.24);
        block(city, Alloy, 18.25, 2.8, 3.39 * side, 0.64, 5.6, 0.76);
        block(city, signal, 17.88, 2.8, 3.32 * side, 0.12, 5.4, 0.129);
        block(city, Blue, 22.51, 0.042, 2.59 * side, 9.1, 0.048, 0.042);
        for i in 0..7 {
            let x = 18.8 + i as f32 * 1.21;
            block(city, Alloy, x, 3.0, side * 2.91, 0.23, 6., 0.24);
            block(
                city,
                if i % 3 == 0 { Red } else { Window },
                x,
                1.5,
                side * 2.77,
                0.058,
                1.81,
                0.044,
            );
            city.beam(
                Alloy,
                vec3(x * s, 2.6, 2.85 * side),
                vec3(x * s, 4., 1.44 * side),
                0.28,
            );
            block(city, Alloy, x, 4., 0., 0.28, 0.28, 3.01);
        }
    }
    block(city, Carbon, 18.22, 7., 0., 0.55, 4.5, 7.3);
    block(city, signal, 17.95, 4.74, 0., 0.07, 0.1, 6.8);
    for i in 0..5 {
        let x = (18.55 + i as f32 * 1.83) * s;
        for z in [-1., 1.] {
            city.beam(
                signal,
                vec3(x, 0.026, z * 0.6),
                vec3(x + s * 0.35, 0.026, 0.),
                0.037,
            );
        }
    }
    for i in 0..6 {
        let z = i as f32 * 0.59 - 1.44;
        let mut last = vec3(18. * s, 4.18, z);
        for j in 1..=18 {
            let t = j as f32 / 18.;
            let p = vec3(
                (18. + t * 9.) * s,
                4.18 - (t * PI).sin() * (0.35 + i as f32 * 0.19),
                z,
            );
            city.beam(if i % 3 == 0 { Ember } else { Carbon }, last, p, 0.065);
            last = p;
        }
    }
}

fn vault_room(city: &mut City, s: f32) {
    city.place(Vec3::ZERO, 0.);
    let block = |city: &mut City, surface, x, y, z, w, h, d| {
        city.slab(surface, vec3(s * x, y, z), vec3(w, h, d))
    };
    // The annex opens onto a row of human-sized storage tanks.
    block(city, Carbon, 33.5, -0.16, 0., 13., 0.32, 16.);
    block(city, Carbon, 33.5, 8.97, 0., 13., 0.32, 16.);
    block(city, Carbon, 40.1, 4.5, 0., 0.22, 9., 16.);
    for side in [-1., 1.] {
        block(city, Carbon, 33.5, 4.5, side * 8.1, 13., 9., 0.24);
        block(city, Carbon, 26.9, 4.5, side * 5.5, 0.22, 9., 5.);
        block(city, Ember, 33.5, 0.06, side * 7.87, 13., 0.065, 0.06);
        for j in 0..6 {
            let x = 28. + j as f32 * 2.1;
            block(city, Alloy, x, 3.9, 7.9 * side, 0.4, 7.8, 0.22);
            block(city, Red, x, 4.46, side * 7.7, 0.07, 2.04, 0.075);
            city.beam(
                Alloy,
                vec3(x * s, 4.32, 7.79 * side),
                vec3(x * s, 7.6, 4.51 * side),
                0.3,
            );
            block(city, Alloy, x, 7.6, 0., 0.31, 0.3, 9.3);
        }
    }
    for i in 0..8 {
        let z = i as f32 * 1.87 - 6.55;
        block(city, Alloy, 39.9, 3.2, z, 0.2, 6.42, 0.21);
        for j in 0..19 {
            block(
                city,
                Alloy,
                39.92,
                0.5 + j as f32 * 0.26,
                z + 0.87,
                0.22,
                0.20,
                1.5,
            );
            if (j + i) % 3 == 0 {
                block(
                    city,
                    if j % 2 == 1 { Ember } else { Window },
                    39.79,
                    0.50 + j as f32 * 0.26,
                    z + 0.34,
                    0.03,
                    0.053,
                    0.21,
                );
            }
        }
    }
    for j in 0..9 {
        block(
            city,
            Alloy,
            33.5,
            0.004,
            j as f32 * 1.49 - 6.,
            13.,
            0.008,
            0.028,
        );
    }
    // Glowing leads run from the tanks to the switch.
    for i in 0..5 {
        let x = 29. + 2.29 * i as f32;
        let z = -1.4 - 0.32 * i as f32;
        let a = vec3(x * s, 0.025, -6.6);
        let b = vec3(x * s, 0.025, z);
        let end = vec3(37. * s, 0.025, 0.);
        city.beam(Window, a, b, 0.04);
        city.beam(Window, b, end, 0.04);
        city.beam(Alloy, a + Vec3::X * 0.1, b + Vec3::X * 0.1, 0.093);
    }
    city.add(
        Alloy,
        vec3(37. * s, 0.14, 0.),
        Quat::IDENTITY,
        Cylinder::new(0.89, 0.28).mesh().resolution(8).build(),
    );
    city.add(
        Blue,
        vec3(37. * s, 0.297, 0.),
        Quat::IDENTITY,
        Cylinder::new(0.69, 0.041).mesh().resolution(8).build(),
    );
}

pub(super) fn build(
    city: &mut City,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    server: &AssetServer,
    circuit: &Circuit,
) {
    let level = circuit.chapter;
    let glow = |m: &mut Assets<StandardMaterial>, r, g, b| {
        m.add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: LinearRgba::rgb(r, g, b),
            ..default()
        })
    };
    let amber = glow(mats, 4.8, 1.7, 0.11);
    let cyan = glow(mats, 0.008, 4.5, 3.7);
    let violet = glow(mats, 2.45, 0.014, 6.9);
    let ring = meshes.add(Torus::new(0.982, 1.018));
    for (index, s) in [-1., 1.].into_iter().enumerate() {
        if level > 1 && index == 1 {
            continue;
        }
        let wing = circuit.layout().wing(index);
        if wing.branches[0].is_none() {
            corridor(city, s, level);
        } else {
            route::build(city, commands, meshes, mats, server, circuit, index);
        }
        vault_room(city, s);
        if level > 1 {
            city.slab(Carbon, vec3(s * 18.03, 4.5, 0.), vec3(0.24, 9., 6.42));
        }
        if index == 1 {
            // In the east archive the data racks have fallen out of their frames.
            for i in 0..19 {
                let t = i as f32;
                let x = 27.55 + t * 0.64;
                let h = 1.7 + ((t * 2.55).sin() + 1.) * 1.97;
                let top = vec3(x, h, -7.31);
                let base = vec3(x + 0.49 * (t * 1.47).sin(), 0., -7.1);
                city.beam(Alloy, base, top, 0.58);
                city.beam(
                    if i % 3 == 0 { Pink } else { Violet },
                    base + Vec3::Z * 0.33,
                    top + Vec3::Z * 0.33,
                    0.041,
                );
                if i % 3 == 0 {
                    city.add(
                        Carbon,
                        top + Vec3::Y * 0.73,
                        Quat::from_euler(EulerRot::XYZ, t, t * 0.5, t * 0.6),
                        Cuboid::from_length(0.87).into(),
                    );
                }
            }
            for j in 0..24 {
                let a = j as f32 * PI / 12.;
                let point = |b: f32| vec3(39.61, 2.68 + b.sin() * 2.18, 3.55 + b.cos() * 2.18);
                city.beam(
                    if j % 3 == 0 { Pink } else { Violet },
                    point(a),
                    point(a + 0.21),
                    0.072,
                );
            }
        }
        for i in 0..if index == 0 { 5 } else { 0 } {
            let x = (29. + 2.29 * i as f32) * s;
            commands.spawn((
                Architecture,
                WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("bay.glb"))),
                Transform::from_xyz(x, 0., -7.3),
            ));
        }
        let sw = circuit.keys()[index];
        let p = vec3(sw.x, 1.52, sw.y);
        commands.spawn((
            Architecture,
            Prop::Terminal(index),
            Mesh3d(meshes.add(Cuboid::from_length(0.61))),
            MeshMaterial3d(amber.clone()),
            Transform::from_translation(p),
        ));
        commands.spawn((
            Architecture,
            Prop::Exit(index),
            Mesh3d(ring.clone()),
            MeshMaterial3d(cyan.clone()),
            Transform::from_translation(p),
        ));
        commands.spawn((
            Architecture,
            Prop::Lamp(index),
            PointLight {
                range: 8.,
                intensity: 2800.,
                color: Color::srgb(1., 0.08, 0.17),
                ..default()
            },
            Transform::from_xyz(32. * s, 4., -2.),
        ));
        commands.spawn((
            Architecture,
            Prop::Specter(index),
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("echo.glb"))),
            Transform::from_xyz(33.5 * s, 0.14, -3.8),
        ));
    }
    for (i, p) in GATES
        .iter()
        .enumerate()
        .take(if level == 1 { 4 } else { 0 })
    {
        let at = vec3(p.x, 0., p.y);
        city.add(
            Carbon,
            at,
            Quat::IDENTITY,
            Cylinder::new(1.58, 0.13).mesh().resolution(20).build(),
        );
        let opening = commands
            .spawn((
                Architecture,
                Prop::Gate(i),
                Mesh3d(ring.clone()),
                MeshMaterial3d(violet.clone()),
                Transform::from_translation(at + Vec3::Y * 1.62),
            ))
            .id();
        commands.queue(move |world: &mut World| {
            let mat = world.resource_mut::<Assets<Portal>>().add(Portal {
                color: vec4(1.34, 0.064, 3.4, 1.),
            });
            let face = world.resource_mut::<Assets<Mesh>>().add(Circle::new(0.993));
            for angle in [-FRAC_PI_2, FRAC_PI_2] {
                world.entity_mut(opening).with_child((
                    Mesh3d(face.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(angle)),
                ));
            }
        });
        commands.spawn((
            Architecture,
            Prop::Beacon(i),
            Mesh3d(ring.clone()),
            MeshMaterial3d(violet.clone()),
            Transform::from_translation(at + Vec3::Y * 0.12),
        ));
    }
    for p in circuit.pads() {
        let base = vec3(p.x, 0.035, p.y);
        city.add(
            Alloy,
            base,
            Quat::IDENTITY,
            Cylinder::new(1.3, 0.092).mesh().resolution(12).build(),
        );
        for i in 0..3 {
            let offset = i as f32 * 0.39;
            for sign in [-1., 1.] {
                city.beam(
                    Ice,
                    base + vec3(sign * 0.54, 0.083, 0.65 - offset),
                    base + vec3(0., 0.083, 0.28 - offset),
                    0.088,
                );
            }
            commands.spawn((
                Architecture,
                Prop::Pulse(i as f32 / 3.),
                Mesh3d(ring.clone()),
                MeshMaterial3d(cyan.clone()),
                Transform::from_translation(base),
            ));
        }
    }
}

pub fn interact(
    mut q: Query<(
        &Prop,
        &mut Transform,
        &mut Visibility,
        Option<&mut PointLight>,
    )>,
    game: Res<Game>,
    time: Res<Time>,
    session: Res<Session>,
) {
    let t = time.elapsed_secs();
    for (prop, mut tf, mut vis, lamp) in &mut q {
        let mut show = true;
        match *prop {
            Prop::Gate(i) | Prop::Beacon(i) => {
                let open = game.circuit.open[i % 2];
                let a = (t * 2.5).sin();
                if matches!(prop, Prop::Gate(_)) {
                    tf.rotation = Quat::from_euler(
                        EulerRot::YXZ,
                        if i < 2 {
                            -GATES[i].x.signum() * 1.22
                        } else {
                            0.
                        },
                        FRAC_PI_2 + 0.10 * a,
                        0.,
                    );
                    tf.scale = Vec3::splat(1.43 + 0.074 * a);
                } else {
                    tf.scale = Vec3::splat(1.27 - 0.13 * a);
                    tf.translation.y = 0.16 + (0.45 + 0.38 * a) * if open { 1. } else { 0. };
                }
                show = open && !session.title();
            }
            Prop::Fan(direction) => {
                tf.rotation = Quat::from_rotation_z(direction * t * 1.85);
            }
            Prop::Pulse(offset) => {
                let a = (t * 0.86 + offset).fract();
                tf.translation.y = 0.09 + 0.43 * a;
                tf.scale = vec3(1.22 - a * 0.19, 1. - a * 0.92, 1.22 - a * 0.19);
            }
            Prop::Terminal(i) => {
                let key = game.circuit.keys()[i];
                tf.translation.x = key.x;
                tf.translation.z = key.y;
                tf.translation.y = 1.57 + 0.17 * (t * 2.4).sin();
                tf.rotation = Quat::from_euler(EulerRot::YXZ, t * 1.7, 0.77, 0.77);
                show = game.wave == 1 && !game.circuit.open[i] && session.screen != Screen::Film;
            }
            Prop::Exit(i) => {
                let key = game.circuit.keys()[i];
                tf.translation.x = key.x;
                tf.translation.z = key.y;
                tf.scale = Vec3::splat(0.7);
                tf.rotation = Quat::from_euler(EulerRot::YXZ, t * 1.5, 0.55, 0.);
                show = game.wave == 1 && game.circuit.open[i];
            }
            Prop::Specter(i) => {
                let s = if i == 0 { -1. } else { 1. };
                let film = matches!(session.screen, Screen::Film | Screen::Reply);
                let distance = game.pos.distance(tf.translation);
                let haunt = distance < 13.4 && distance > 3.1 && !game.circuit.open[i];
                let seen = game.wave == 1 && session.since < 4.5
                    || game.wave == 3
                        && (session.since > 4.5 || game.status == crate::sim::Status::Won);
                show = if film { seen && i == 0 } else { haunt };
                tf.translation = vec3(s * 33.5, 0.34 + 0.075 * (t * 1.57).sin(), -3.8);
                let angle = if film {
                    0.12 * (t * 1.4).sin()
                } else {
                    (game.pos.x - tf.translation.x).atan2(game.pos.z - tf.translation.z)
                };
                tf.rotation = Quat::from_euler(EulerRot::YXZ, angle, 0., 0.033 * (t * 2.2).sin());
            }
            Prop::Lamp(i) => {
                if let Some(mut light) = lamp {
                    light.color = if game.circuit.open[i] {
                        Color::srgb(0.02, 1., 0.74)
                    } else {
                        Color::srgb(1., 0.028, 0.16)
                    };
                    light.intensity = if game.mission.blackout > 0. {
                        100.
                    } else if (t * 1.8).sin() > 0.84 {
                        670.
                    } else {
                        4900.
                    };
                }
            }
        }
        *vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}
