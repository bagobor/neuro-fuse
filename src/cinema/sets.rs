use super::cast::Actor;
use super::*;
use crate::arena::Seed;
use Room::*;
use bevy::{reflect::TypePath, render::render_resource::AsBindGroup, shader::ShaderRef};

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct WindowFilm {
    #[uniform(0)]
    scene: [Vec4; 2],
}
impl Material for WindowFilm {
    fn fragment_shader() -> ShaderRef {
        "express.wesl".into()
    }
}
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Air {
    #[uniform(0)]
    scene: Vec4,
}
impl Material for Air {
    fn fragment_shader() -> ShaderRef {
        "firmament.wesl".into()
    }
}

#[derive(Component)]
pub(super) struct Scene(pub Room, pub Item);
#[derive(Clone, Copy)]
pub(super) enum Item {
    Fixed,
    Person(Actor),
    Dust(Vec3, f32),
    Light(Vec3, f32),
    Pulse(usize),
    Bracelet,
    Row(usize),
    Hand(bool),
    Bird(f32),
    Halo(usize),
}
fn shape(p: Vec3, rot: Quat, s: f32) -> Transform {
    Transform::from_translation(p)
        .with_rotation(rot)
        .with_scale(Vec3::splat(s))
}

pub(super) fn build(
    mut c: Commands,
    server: Res<AssetServer>,
    mut m: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut glass: ResMut<Assets<WindowFilm>>,
    mut air: ResMut<Assets<Air>>,
) {
    use Item::*;
    let model =
        |c: &mut Commands, room: Room, file: &'static str, kind: Item, mut tr: Transform| {
            tr.translation += room.origin();
            c.spawn((
                Scene(room, kind),
                Visibility::Hidden,
                WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(file))),
                tr,
            ));
        };
    let rect = m.add(Rectangle::new(15., 3.2));
    for (i, x) in [-2.315, 2.315, 0.].into_iter().enumerate() {
        let side = i != 2;
        let origin = Train.origin();
        c.spawn((
            Scene(Train, Fixed),
            Visibility::Hidden,
            Mesh3d(rect.clone()),
            MeshMaterial3d(glass.add(WindowFilm {
                scene: [origin.extend(0.), vec4(0., 0., f32::from(!side), 0.)],
            })),
            Transform::from_translation(origin + vec3(x, 1.54, if side { 0. } else { -7.09 }))
                .with_rotation(Quat::from_rotation_y([FRAC_PI_2, -FRAC_PI_2, 0.][i])),
        ));
    }
    let mut box_mesh = Mesh::from(Cuboid::from_length(156.));
    box_mesh.invert_winding().unwrap();
    let sky = m.add(box_mesh);
    for (room, k) in [(Lab, 2.), (Clock, 3.)] {
        c.spawn((
            Scene(room, Fixed),
            Visibility::Hidden,
            Mesh3d(sky.clone()),
            MeshMaterial3d(air.add(Air {
                scene: vec4(k, 0., 0., 0.),
            })),
            Transform::from_translation(room.origin()),
        ));
    }
    model(
        &mut c,
        Train,
        "next_stop.glb",
        Person(Actor::Home),
        Transform::IDENTITY,
    );
    model(
        &mut c,
        Train,
        "nighttrain.glb",
        Person(Actor::Car),
        Transform::IDENTITY,
    );
    model(
        &mut c,
        Train,
        "ren.glb",
        Person(Actor::Ren),
        shape(vec3(0.19, 0., -1.25), Quat::from_rotation_y(-0.58), 1.),
    );
    model(
        &mut c,
        Train,
        "echo.glb",
        Person(Actor::Ghost),
        shape(vec3(-1.79, 0.08, 0.), Quat::from_rotation_y(1.14), 0.89),
    );
    model(
        &mut c,
        Train,
        "ticket.glb",
        Person(Actor::Paper),
        shape(
            vec3(-1.74, 0.556, 0.8),
            Quat::from_rotation_x(-FRAC_PI_2) * Quat::from_rotation_z(1.10),
            0.22,
        ),
    );
    model(
        &mut c,
        Train,
        "film_waiver.glb",
        Person(Actor::Waiver),
        shape(
            vec3(-1.74, 0.56, 0.8),
            Quat::from_rotation_x(-FRAC_PI_2) * Quat::from_rotation_z(1.08),
            0.24,
        ),
    );
    model(
        &mut c,
        Train,
        "bracelet.glb",
        Bracelet,
        shape(
            vec3(-1.72, 0.57, 1.064),
            Quat::from_rotation_x(-FRAC_PI_2),
            0.086,
        ),
    );
    model(
        &mut c,
        Lab,
        "ada_actor.glb",
        Person(Actor::Ada),
        Transform::IDENTITY,
    );
    model(
        &mut c,
        Lab,
        "ice.glb",
        Person(Actor::Beast),
        Transform::from_xyz(0., 0.1, 0.),
    );
    model(
        &mut c,
        Lab,
        "carapace_ice.glb",
        Person(Actor::Beast),
        Transform::from_xyz(0., 0.1, 0.),
    );
    model(
        &mut c,
        Lab,
        "palm.glb",
        Person(Actor::Touch),
        shape(
            vec3(0.246, 1.748, 0.677),
            Quat::from_euler(EulerRot::YXZ, 0.35, -0.07, 0.12),
            1.,
        ),
    );
    model(
        &mut c,
        Clock,
        "pendulum.glb",
        Person(Actor::Dial),
        Transform::IDENTITY,
    );
    model(
        &mut c,
        Clock,
        "ada_actor.glb",
        Person(Actor::Ada),
        shape(vec3(0., -1.45, 2.), Quat::IDENTITY, 1.23),
    );
    model(
        &mut c,
        Clock,
        "godhead.glb",
        Person(Actor::Mask),
        shape(vec3(0., 0.4, 2.4), Quat::IDENTITY, 1.10),
    );
    model(
        &mut c,
        Sea,
        "cove.glb",
        Person(Actor::Cove),
        Transform::IDENTITY,
    );
    for hand in [true, false] {
        model(&mut c, Sea, "palm.glb", Hand(hand), Transform::IDENTITY);
    }
    for k in 0..5 {
        model(&mut c, Sea, "gull.glb", Bird(k as f32), Transform::IDENTITY);
    }
    for i in 0..10 {
        let phase = i as f32 * 0.29;
        for sign in [-1., 1.] {
            let p = vec3(
                sign * (3.95 + 0.68 * phase.sin()),
                -0.07,
                16. - i as f32 * 2.96,
            );
            model(
                &mut c,
                Lab,
                "bay.glb",
                Row(i),
                shape(p, Quat::from_rotation_y(-sign * FRAC_PI_2 * 0.77), 1.15),
            );
        }
    }
    let mut mat = |color: Vec3, gain: f32| {
        mats.add(StandardMaterial {
            base_color: Color::srgb(color.x, color.y, color.z),
            metallic: 0.58,
            perceptual_roughness: 0.27,
            emissive: LinearRgba::rgb(color.x * gain, color.y * gain, color.z * gain),
            ..default()
        })
    };
    let navy = mat(vec3(0.021, 0.046, 0.101), 0.);
    let steel = mat(vec3(0.19, 0.29, 0.34), 0.);
    let cyan = mat(vec3(0.007, 0.72, 1.), 2.2);
    let ruby = mat(vec3(1., 0.016, 0.034), 4.);
    let honey = mat(vec3(1., 0.44, 0.092), 3.7);
    let boxy = m.add(Cuboid::default());
    let ring = m.add(
        Torus::new(0.989, 1.011)
            .mesh()
            .minor_resolution(5)
            .major_resolution(80),
    );
    let shape3 = |c: &mut Commands,
                  room: Room,
                  item: Item,
                  mesh: &Handle<Mesh>,
                  material: &Handle<StandardMaterial>,
                  mut tr: Transform| {
        tr.translation += room.origin();
        c.spawn((
            Scene(room, item),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            tr,
            Visibility::Hidden,
        ));
    };
    let lab = |c: &mut Commands, p, size, tint: &Handle<StandardMaterial>| {
        shape3(
            c,
            Lab,
            Fixed,
            &boxy,
            tint,
            Transform::from_translation(p).with_scale(size),
        );
    };
    lab(&mut c, vec3(0., -0.15, 1.), vec3(10., 0.30, 40.), &navy);
    for i in 0..14 {
        let z = 18. - i as f32 * 2.6;
        lab(&mut c, vec3(0., 0.009, z), vec3(4.65, 0.018, 0.05), &steel);
        for s in [-1., 1.] {
            lab(
                &mut c,
                vec3(1.89 * s, 0.029, z),
                vec3(0.085, 0.06, 2.53),
                &cyan,
            );
            lab(
                &mut c,
                vec3(5.73 * s, 1.8, z),
                vec3(0.42, 14., 0.43),
                &steel,
            );
            lab(
                &mut c,
                vec3(5.48 * s, 4.34, z),
                vec3(0.078, 6.7, 0.078),
                &cyan,
            );
            lab(
                &mut c,
                vec3(3.92 * s, 5.58, z),
                vec3(4.51, 0.38, 0.52),
                &navy,
            );
            lab(
                &mut c,
                vec3(3.82 * s, 5.37, z),
                vec3(3.51, 0.05, 0.17),
                &ruby,
            );
        }
    }
    for i in 0..7 {
        let r = 2.45 + 0.48 * i as f32;
        let center = vec3(0., 1.6, -1.7 - i as f32 * 1.68);
        shape3(
            &mut c,
            Lab,
            Halo(i),
            &ring,
            if i % 2 == 0 { &cyan } else { &ruby },
            shape(center, Quat::from_rotation_x(FRAC_PI_2), r),
        );
    }
    for k in 0..3 {
        shape3(&mut c, Lab, Pulse(k), &ring, &honey, Transform::IDENTITY);
    }
    shape3(&mut c, Sea, Pulse(0), &ring, &honey, Transform::IDENTITY);
    // Fine suspended particles give close shots parallax and catch the pulse.
    let mut rng = Seed(35041);
    for (room, count, radius) in [(Clock, 340, 21.), (Train, 92, 2.08), (Lab, 175, 4.98)] {
        for j in 0..count {
            let home = vec3(
                rng.range(-radius, radius),
                rng.range(0., radius * 1.24) - if room == Clock { 10. } else { 0. },
                rng.range(-radius, radius * 2.),
            );
            let size = rng.range(0.0035, 0.015)
                * if room == Clock {
                    3.3
                } else if room == Train {
                    0.27
                } else {
                    0.52
                };
            shape3(
                &mut c,
                room,
                Dust(home, j as f32),
                &boxy,
                if room == Lab { &cyan } else { &honey },
                Transform::from_scale(vec3(size, size * 1.35, size)),
            );
        }
    }
    for (room, p, dye, w, range) in [
        (
            Train,
            vec3(-0.58, 2.32, -0.3),
            vec3(1., 0.71, 0.52),
            390.,
            3.9,
        ),
        (
            Train,
            vec3(1.44, 1.76, -1.63),
            vec3(0.075, 0.78, 1.),
            770.,
            4.3,
        ),
        (
            Train,
            vec3(-1.34, 1.28, 0.37),
            vec3(1., 0.21, 0.13),
            165.,
            3.2,
        ),
        (
            Train,
            vec3(-1.71, 2.26, -2.46),
            vec3(1., 0.042, 0.24),
            890.,
            4.1,
        ),
        (Train, vec3(0., 2.46, 4.), vec3(0.35, 0.71, 1.), 1270., 5.6),
        (Train, vec3(0., 2.66, -5.3), vec3(1., 0.62, 0.39), 660., 5.3),
        (Lab, vec3(0.38, 2.37, 1.68), vec3(0.76, 0.87, 1.), 330., 4.9),
        (
            Lab,
            vec3(-1.29, 1.65, 0.5),
            vec3(0.076, 0.76, 1.),
            780.,
            4.9,
        ),
        (Lab, vec3(1., 2.08, -0.06), vec3(1., 0.041, 0.17), 1460., 5.),
        (Lab, vec3(0., 4.8, 7.7), vec3(0.04, 0.69, 1.), 5600., 13.),
        (Lab, vec3(-1.8, 1.9, 12.), vec3(1., 0.15, 0.04), 5300., 12.),
        (
            Clock,
            vec3(-1.2, 1.42, 4.67),
            vec3(1., 0.81, 0.59),
            1090.,
            5.7,
        ),
        (Clock, vec3(2.2, 3.1, 1.32), vec3(1., 0.05, 0.14), 4800., 6.),
        (Clock, vec3(-6., 9., 7.), vec3(1., 0.31, 0.08), 26500., 24.),
        (Clock, vec3(6.2, -5., 9.), vec3(0.5, 0.14, 1.), 46000., 24.),
        (Sea, vec3(4.21, 2.46, 5.70), vec3(1., 0.62, 0.35), 415., 3.5),
    ] {
        c.spawn((
            Scene(room, Light(p, w)),
            Visibility::Hidden,
            PointLight {
                color: Color::srgb(dye.x, dye.y, dye.z),
                intensity: w,
                radius: 0.19,
                range,
                ..default()
            },
            Transform::from_translation(room.origin() + p),
        ));
    }
}

type Details<'a> = (
    &'a Scene,
    &'a mut Transform,
    &'a mut Visibility,
    Option<&'a mut PointLight>,
);
pub(super) fn stage(
    s: Res<Session>,
    g: Res<Game>,
    mut set: Query<Details>,
    mut sky: ResMut<Assets<Air>>,
    mut pane: ResMut<Assets<WindowFilm>>,
    mut last: Local<bool>,
) {
    let Some(n) = current(&s, &g) else {
        if *last {
            for (_, _, mut v, _) in &mut set {
                *v = Visibility::Hidden;
            }
            *last = false;
        }
        return;
    };
    *last = true;
    let t = s.since;
    let room = shots::sample(n, &g, t).room;
    let sunrise = if n == 6 { ease(7., 11., t) } else { 0. };
    for (_, w) in pane.iter_mut() {
        w.scene[0].w = t;
        w.scene[1].x = if n == 4 {
            2.
        } else if n == 6 {
            1.
        } else {
            0.
        };
        w.scene[1].y = sunrise;
    }
    for (_, a) in sky.iter_mut() {
        a.scene.y = t;
    }
    let arrival = if n == 6 {
        ease(8.91, 10.62, t)
    } else if n == 1 {
        ease(30.6, 32.17, t)
    } else {
        0.
    };
    let beat = |q: f32| pulse(t, q, 0.112);
    let drift = match n {
        2 => beat(16.45) + beat(16.91) + beat(17.38),
        5 => beat(9.3) + beat(9.8) + beat(10.32) + beat(s.arc.last_tap),
        6 => beat(19.35),
        _ => 0.,
    };
    for (Scene(place, kind), mut tr, mut v, light) in &mut set {
        if *place != room {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
            continue;
        }
        use Item::*;
        let show = match *kind {
            Fixed => true,
            Person(role) => role.visible(n, t),
            Bracelet => n != 3,
            Light(base, power) => {
                if let Some(mut l) = light {
                    let flicker = match room {
                        Train => {
                            0.86 + 0.16 * (t * 6.1 + base.x).sin()
                                + 0.62 * pulse((t * 0.78 + base.z).rem_euclid(3.), 1.7, 0.19)
                                + arrival * 2.6
                        }
                        Lab => {
                            0.87 + 0.18 * (t * 1.62 + base.x * 4.).sin()
                                + drift * 1.42
                                + if n == 1 {
                                    beat(24.98) * 4.
                                } else if n == 2 {
                                    beat(24.81) * 4.
                                } else {
                                    0.
                                }
                        }
                        Clock => {
                            0.96 + 0.23 * (t * 2.62 + base.y).sin()
                                + if n == 3 {
                                    beat(16.61) * 3.4
                                } else {
                                    beat(3.74) * 4.5
                                }
                        }
                        _ => 1.,
                    };
                    l.intensity = power * flicker;
                }
                true
            }
            Dust(home, j) => {
                let scale = if room == Clock { 4.4 } else { 1. };
                tr.translation = room.origin()
                    + home
                    + vec3(
                        0.33 * (t * 0.51 + j).sin(),
                        0.76 * (t * 0.73 + j).sin(),
                        0.62 * (t * 0.32 + j).cos(),
                    ) * scale;
                tr.rotation = Quat::from_euler(EulerRot::XYZ, t + j, t * 0.9, j);
                true
            }
            Row(i) => {
                tr.translation.y = room.origin().y - 0.14 + 0.12 * (i as f32 + t * 0.81).sin();
                true
            }
            Halo(k) => {
                tr.rotation = Quat::from_euler(
                    EulerRot::YXZ,
                    0.036 * (t + k as f32).cos(),
                    FRAC_PI_2 + 0.058 * (t * 1.3 + k as f32).sin(),
                    0.,
                );
                true
            }
            Pulse(_) if room == Sea => {
                let u = (t - 19.35) / 0.48;
                *tr = shape(
                    Sea.origin() + vec3(4.041, 1.369, 5.603),
                    Quat::from_rotation_x(FRAC_PI_2),
                    0.012 + u.max(0.) * 0.163,
                );
                (0.0..1.).contains(&u)
            }
            Pulse(k) => {
                let at = if n == 2 {
                    [16.45, 16.91, 17.38][k]
                } else if n == 5 && t < 14. {
                    [9.3, 9.8, 10.32][k]
                } else if n == 5 && s.arc.taps > 0 && k == 0 {
                    s.arc.last_tap
                } else {
                    -9.
                };
                let u = (t - at) / 0.54;
                *tr = shape(
                    Lab.origin() + vec3(0.211, 1.901, 0.665),
                    Quat::from_rotation_x(FRAC_PI_2),
                    0.022 + u.max(0.) * 0.195,
                );
                (0.0..1.).contains(&u)
            }
            Hand(ada) => {
                let b = ease(19.14, 19.35, t) * (1. - ease(19.41, 19.70, t));
                let (p, r, size) = if ada {
                    (
                        vec3(3.946, 1.597 - 0.14 * b, 5.60 - 0.013 * b),
                        Quat::from_euler(EulerRot::ZXY, -2.65, -0.18 - 0.04 * b, 0.19),
                        0.91,
                    )
                } else {
                    (
                        vec3(4.018, 1.34 - 0.009 * b, 5.514),
                        Quat::from_euler(EulerRot::ZXY, 1.57, 0.081, 0.22),
                        1.,
                    )
                };
                *tr = shape(Sea.origin() + p, r, size);
                (17.9..20.57).contains(&t)
            }
            Bird(j) => {
                tr.translation = Sea.origin()
                    + vec3(
                        -13. + (t - 11.) * (1.21 + j * 0.13),
                        4.46 + j * 0.51 + 0.12 * (t * 1.84 + j).sin(),
                        -8. - j * 2.1,
                    );
                tr.rotation = Quat::from_rotation_y(-0.26 + j * 0.08);
                true
            }
        };
        *v = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}
