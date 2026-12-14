use super::*;
use crate::arena::Seed;

#[derive(Component, Clone, Copy)]
pub struct Set(usize, Action);
#[derive(Clone, Copy)]
enum Action {
    Fixed,
    Shell,
    Arm(bool),
    Bird(f32),
    Ticket,
    Grip,
    Rim,
    Glass,
    Stylus,
    Ink(usize),
    Arc(usize),
    Lead(usize),
    Level,
    Mote(Vec3),
    Light(f32),
    Pulse,
    Signal,
    Touch(f32),
    Bubble(Vec3),
    Bounce,
    LooseEnd(usize),
}

#[derive(Resource)]
pub struct Handwriting(Vec<(u32, Vec3)>);

const PAPER: Vec3 = vec3(0., 0.981, 0.016);
const TABLET: f32 = 0.245;
const SPEAKER: Vec3 = vec3(2.2, 1.70, -0.306);
const TAPE: Vec3 = vec3(0., 1.28, 0.);
const ARM: Vec3 = vec3(0.246, 1.748, 0.67);

fn form(p: Vec3, r: Quat, s: f32) -> Transform {
    Transform::from_translation(p)
        .with_rotation(r)
        .with_scale(Vec3::splat(s))
}
fn rod(a: Vec3, b: Vec3, width: f32) -> Transform {
    let d = b - a;
    Transform::from_translation((a + b) * 0.5)
        .with_scale(vec3(width, width, d.length().max(0.00001)))
        .with_rotation(Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z)))
}
fn metal(
    mats: &mut Assets<StandardMaterial>,
    base: Color,
    light: Vec3,
) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: base,
        emissive: LinearRgba::rgb(light.x, light.y, light.z),
        metallic: 0.46,
        perceptual_roughness: 0.31,
        ..default()
    })
}
fn world(i: usize, mut tr: Transform) -> Transform {
    tr.translation += origin(i);
    tr
}

pub fn setup(
    mut c: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    c.insert_resource(Tracks(std::array::from_fn(|i| {
        server.load(format!("audio/film{i}.wav"))
    })));
    let cube = meshes.add(Cuboid::default());
    let cyan = metal(&mut mats, Color::BLACK, vec3(0.01, 1.8, 2.4));
    let ember = metal(&mut mats, Color::BLACK, vec3(3.2, 0.012, 0.045));
    let steel = metal(&mut mats, Color::srgb(0.117, 0.139, 0.164), Vec3::ZERO);
    let rubber = metal(&mut mats, Color::srgb(0.028, 0.037, 0.065), Vec3::ZERO);
    let chrome = metal(&mut mats, Color::srgb(0.25, 0.29, 0.37), Vec3::ZERO);
    let blue = metal(&mut mats, Color::srgb(0.025, 0.075, 0.23), Vec3::ZERO);
    let spark = metal(&mut mats, Color::BLACK, vec3(9.2, 2.8, 0.28));
    let cable = metal(&mut mats, Color::srgb(0.84, 0.03, 0.04), Vec3::ZERO);
    let glass = mats.add(StandardMaterial {
        base_color: Color::srgba(0.01, 0.49, 0.71, 0.26),
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        perceptual_roughness: 0.21,
        ..default()
    });
    let model = |c: &mut Commands, i: usize, name: &'static str, action: Action, tr: Transform| {
        c.spawn((
            Set(i, action),
            Visibility::Hidden,
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(name))),
            world(i, tr),
        ));
    };
    let shape = |c: &mut Commands,
                 i: usize,
                 mesh: &Handle<Mesh>,
                 mat: &Handle<StandardMaterial>,
                 action: Action,
                 tr: Transform| {
        c.spawn((
            Set(i, action),
            Visibility::Hidden,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            world(i, tr),
        ));
    };
    let lamp =
        |c: &mut Commands, i: usize, p: Vec3, color: Vec3, intensity: f32, action: Action| {
            c.spawn((
                Set(i, action),
                Visibility::Hidden,
                PointLight {
                    color: Color::srgb(color.x, color.y, color.z),
                    intensity,
                    radius: if intensity < 200. { 0.081 } else { 0.56 },
                    range: if intensity > 3000. { 11. } else { 5. },
                    ..default()
                },
                Transform::from_translation(origin(i) + p),
            ));
        };
    use Action::*;
    model(&mut c, 0, "cove.glb", Fixed, Transform::IDENTITY);
    model(&mut c, 0, "shell.glb", Shell, Transform::IDENTITY);
    for hand in [false, true] {
        model(&mut c, 0, "palm.glb", Arm(hand), Transform::IDENTITY);
    }
    for j in [0., 1.43, 2.19] {
        model(&mut c, 0, "gull.glb", Bird(j), Transform::IDENTITY);
    }
    lamp(
        &mut c,
        0,
        vec3(4.8, 6.8, -9.4),
        vec3(1., 0.69, 0.37),
        8500.,
        Fixed,
    );
    lamp(
        &mut c,
        0,
        vec3(2.09, 0.77, 2.77),
        vec3(1., 0.73, 0.45),
        144.,
        Fixed,
    );
    lamp(
        &mut c,
        0,
        vec3(4.12, 1.71, 6.),
        vec3(1., 0.67, 0.42),
        76.,
        Fixed,
    );
    lamp(
        &mut c,
        0,
        vec3(1.34, 1.68, 4.72),
        vec3(1., 0.79, 0.62),
        60.,
        Fixed,
    );
    model(&mut c, 1, "admissions.glb", Fixed, Transform::IDENTITY);
    model(&mut c, 1, "ticket.glb", Ticket, Transform::IDENTITY);
    model(&mut c, 1, "grip.glb", Grip, Transform::IDENTITY);
    let surface = meshes.add(Torus::new(0.672, 0.682));
    let water = metal(&mut mats, Color::BLACK, vec3(0.06, 0.41, 0.8));
    shape(&mut c, 2, &surface, &water, Rim, Transform::IDENTITY);
    lamp(
        &mut c,
        1,
        vec3(-0.44, 1.86, 1.39),
        vec3(0.75, 0.95, 1.),
        860.,
        Fixed,
    );
    lamp(
        &mut c,
        1,
        vec3(2.78, 2.12, -4.03),
        vec3(0.72, 0.96, 1.),
        1050.,
        Fixed,
    );
    lamp(
        &mut c,
        1,
        vec3(3.1, 2.12, -8.1),
        vec3(0.1, 0.8, 1.),
        1250.,
        Fixed,
    );
    lamp(
        &mut c,
        1,
        vec3(-4., 3.25, -1.42),
        vec3(0.96, 0.04, 0.31),
        4200.,
        Fixed,
    );
    // Bay 04 is visible directly, through the control-room port and at the end of the playback aisle.
    for (i, z) in [(2, 0.), (3, -3.6), (4, -7.6), (5, -3.6)] {
        model(
            &mut c,
            i,
            "vessel.glb",
            Fixed,
            Transform::from_xyz(0., 0., z),
        );
        lamp(
            &mut c,
            i,
            vec3(0.28, 2.22, z + 1.5),
            vec3(0.75, 0.92, 1.),
            350.,
            if i == 5 { Light(350.) } else { Fixed },
        );
        lamp(
            &mut c,
            i,
            vec3(-1.04, 1.33, z + 0.32),
            vec3(0.03, 0.87, 1.),
            620.,
            if i == 5 { Light(620.) } else { Fixed },
        );
        lamp(
            &mut c,
            i,
            vec3(0.83, 2.14, z + 0.32),
            vec3(1., 0.028, 0.049),
            1420.,
            Pulse,
        );
    }
    for i in [3, 5] {
        model(&mut c, i, "booth.glb", Fixed, Transform::IDENTITY);
        model(
            &mut c,
            i,
            "film_intercom.glb",
            Fixed,
            form(SPEAKER, Quat::IDENTITY, 0.46),
        );
        lamp(
            &mut c,
            i,
            vec3(-1.05, 2.46, 0.68),
            vec3(0.16, 0.76, 1.),
            930.,
            Light(930.),
        );
        lamp(
            &mut c,
            i,
            vec3(2.6, 2.07, 0.52),
            vec3(1., 0.38, 0.20),
            287.,
            Light(287.),
        );
        lamp(
            &mut c,
            i,
            vec3(0.32, 1.63, 0.46),
            vec3(1., 0.74, 0.44),
            130.,
            Light(130.),
        );
        lamp(
            &mut c,
            i,
            vec3(2.21, 1.48, 0.07),
            vec3(1., 0.48, 0.16),
            0.,
            Signal,
        );
    }
    for i in [2, 4] {
        let end = if i == 2 { -3.1 } else { -10.6 };
        let zhalf = (6. - end) * 0.5;
        let mut block = |mat: &Handle<StandardMaterial>, pos: Vec3, size: Vec3| {
            shape(
                &mut c,
                i,
                &cube,
                mat,
                Fixed,
                Transform::from_translation(pos).with_scale(size),
            );
        };
        block(&rubber, vec3(0., 2.6, end), vec3(12., 6., 0.21));
        for y in [-0.09, 5.1] {
            block(&steel, vec3(0., y, 6. - zhalf), vec3(12., 0.18, zhalf * 2.));
        }
        for k in 0..14 {
            let x = k as f32 * 0.81 - 5.3;
            block(&steel, vec3(x, 2.5, end + 0.15), vec3(0.68, 5., 0.12));
            block(
                if k % 3 == 0 { &ember } else { &cyan },
                vec3(x - 0.28, 2.5, end + 0.221),
                vec3(0.02, 4.6, 0.02),
            );
        }
        for sign in [-1., 1.] {
            block(
                &rubber,
                vec3(sign * 5.4, 2.5, 6. - zhalf),
                vec3(0.29, 5., zhalf * 2.),
            );
            let x = if i == 2 { 1.53 } else { 1.78 };
            for dx in [0., 0.12, 2.2] {
                block(
                    if dx == 0. { &cyan } else { &chrome },
                    vec3(sign * (x + dx), 0.018, 6. - zhalf),
                    vec3(0.032, 0.03, zhalf * 2.),
                );
            }
            for k in 0..9 {
                let z = end + 1. + k as f32 * 1.97;
                block(&steel, vec3(sign * 3.61, 2.48, z), vec3(0.28, 5., 0.22));
                block(&ember, vec3(sign * 3.44, 3.2, z), vec3(0.018, 1.53, 0.08));
                block(&chrome, vec3(sign * 1.91, 4.8, z), vec3(3.6, 0.29, 0.32));
                block(&cyan, vec3(sign * 1.69, 4.63, z), vec3(2.56, 0.047, 0.063));
            }
        }
        for sign in [-1., 1.] {
            for j in 0..if i == 2 { 3 } else { 6 } {
                let (pos, rot) = if i == 2 {
                    (
                        vec3(sign * (1.52 + 2.05 * j as f32), 0., -1.96),
                        -sign * 0.14,
                    )
                } else {
                    (
                        vec3(sign * 2.92, 0., -8.6 + j as f32 * 2.55),
                        -sign * FRAC_PI_2,
                    )
                };
                model(
                    &mut c,
                    i,
                    "bay.glb",
                    Fixed,
                    form(pos, Quat::from_rotation_y(rot), 1.),
                );
            }
        }
        for k in 0..5 {
            let p = vec3(
                if k % 2 == 0 { 2. } else { -2. },
                2.33,
                end + 1. + k as f32 * 2.84,
            );
            lamp(
                &mut c,
                i,
                p,
                if k % 2 == 0 {
                    vec3(0.05, 0.45, 1.)
                } else {
                    vec3(1., 0.025, 0.11)
                },
                1390.,
                Light(1390.),
            );
        }
        let mut seed = Seed(720110);
        for _ in 0..132 {
            let p = vec3(
                seed.range(-3., 3.),
                seed.range(0., 4.5),
                seed.range(end, 3.5),
            );
            shape(
                &mut c,
                i,
                &cube,
                &cyan,
                Mote(p),
                Transform::from_translation(p).with_scale(Vec3::splat(seed.range(0.003, 0.011))),
            );
        }
    }
    model(&mut c, 2, "palm.glb", Glass, Transform::IDENTITY);
    shape(
        &mut c,
        2,
        &meshes.add(Cylinder::new(0.675, 1.).mesh().resolution(56).build()),
        &glass,
        Level,
        Transform::IDENTITY,
    );
    let paper = form(PAPER, Quat::from_rotation_x(-FRAC_PI_2), TABLET);
    model(&mut c, 3, "film_waiver.glb", Fixed, paper);
    model(&mut c, 3, "pen.glb", Stylus, Transform::IDENTITY);
    let path: Vec<_> = include_str!("../../../assets/ink.path")
        .lines()
        .map(|line| {
            let mut f = line.split_whitespace();
            let stroke = f.next().unwrap().parse().unwrap();
            let mut read = || f.next().unwrap().parse::<f32>().unwrap();
            (stroke, paper.transform_point(vec3(read(), read(), read())))
        })
        .collect();
    for (j, pair) in path.windows(2).enumerate() {
        if pair[0].0 == pair[1].0 {
            shape(
                &mut c,
                3,
                &cube,
                &blue,
                Ink(j),
                rod(pair[0].1, pair[1].1, 0.0036),
            );
        }
    }
    c.insert_resource(Handwriting(path));
    model(
        &mut c,
        4,
        "film_recorder.glb",
        Fixed,
        form(TAPE, Quat::IDENTITY, 0.27),
    );
    shape(
        &mut c,
        4,
        &cube,
        &steel,
        Fixed,
        Transform::from_xyz(0., 0.53, -0.08).with_scale(vec3(0.72, 1.06, 0.56)),
    );
    shape(
        &mut c,
        4,
        &cube,
        &cyan,
        Fixed,
        Transform::from_xyz(0., 0.969, 0.21).with_scale(vec3(0.57, 0.013, 0.012)),
    );
    shape(
        &mut c,
        4,
        &cube,
        &rubber,
        Fixed,
        Transform::from_xyz(0., 1.31, -0.13).with_scale(vec3(0.39, 0.54, 0.09)),
    );
    lamp(
        &mut c,
        4,
        vec3(-0.21, 1.67, 0.51),
        vec3(1., 0.88, 0.51),
        124.,
        Fixed,
    );
    for j in 0..4 {
        shape(
            &mut c,
            5,
            &cube,
            if j == 1 { &rubber } else { &cable },
            Lead(j),
            Transform::IDENTITY,
        );
    }
    for j in 0..52 {
        shape(&mut c, 5, &cube, &spark, Arc(j), Transform::IDENTITY);
    }
    model(&mut c, 5, "palm.glb", Glass, Transform::IDENTITY);

    // Contact ripples echo the signal Ren learned at the beach.
    let ripple = meshes.add(
        Torus::new(0.985, 1.015)
            .mesh()
            .major_resolution(40)
            .minor_resolution(6),
    );
    let film = mats.add(StandardMaterial {
        base_color: Color::srgba(0.38, 0.91, 1., 0.22),
        emissive: LinearRgba::rgb(0.04, 0.56, 0.8),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for (i, hits) in [
        (2, &[17.8, 18.37, 18.94, 29.4][..]),
        (5, &[10.8, 11.3, 11.8, 25.3, 25.8, 26.3][..]),
    ] {
        for beat in hits {
            shape(&mut c, i, &ripple, &film, Touch(*beat), Transform::IDENTITY);
        }
    }
    let bubble = meshes.add(Sphere::new(1.).mesh().ico(1).unwrap());
    let mut seed = Seed(0x20b1e);
    for _ in 0..72 {
        let params = vec3(
            seed.range(-0.92, 0.92),
            seed.range(0., 1.),
            seed.range(0., 1.),
        );
        shape(
            &mut c,
            2,
            &bubble,
            &film,
            Bubble(params),
            Transform::IDENTITY,
        );
    }
    for j in 0..4 {
        shape(
            &mut c,
            5,
            &cube,
            if j == 1 { &rubber } else { &cable },
            LooseEnd(j),
            Transform::IDENTITY,
        );
    }
    // Each practical light moves with the object casting its reflection.
    for (i, tint) in [
        vec3(1., 0.58, 0.28),
        vec3(0.04, 0.75, 1.),
        vec3(0.25, 0.88, 1.),
        vec3(1., 0.12, 0.05),
        vec3(1., 0.09, 0.025),
        vec3(1., 0.54, 0.29),
    ]
    .into_iter()
    .enumerate()
    {
        lamp(&mut c, i, Vec3::ZERO, tint, 0., Bounce);
    }
}

pub(super) fn knocks(t: f32, beats: &[f32]) -> f32 {
    beats
        .iter()
        .map(|b| peak(t, *b, 0.079))
        .sum::<f32>()
        .clamp(0., 1.)
}
fn alarm(t: f32) -> f32 {
    peak(t, 13.04, 0.52) + peak(t, 20.23, 0.52) + 0.48 * peak(t, 24.15, 0.8)
}
fn ticket(t: f32) -> Transform {
    if t < 30.35 {
        let feed = progress(t, 10.81, 13.2);
        let lift = progress(t, 16.73, 18.64);
        let mut p = vec3(0., 1.20, -0.112 + 0.211 * feed);
        p += vec3(-0.017, 0.052, 0.234) * lift;
        form(
            p,
            Quat::from_euler(
                EulerRot::XYZ,
                -FRAC_PI_2 + 0.48 * lift,
                0.03 * lift,
                -0.08 * lift,
            ),
            0.25,
        )
    } else {
        let u = progress(t, 30.5, 33.);
        let p = vec3(
            3.052 + 0.021 * (t * 1.43).sin(),
            0.83 + 0.585 * u,
            -5.08 + 0.019 * (t * 1.87).sin(),
        );
        form(
            p,
            Quat::from_euler(
                EulerRot::XYZ,
                -0.33 + 0.14 * u,
                0.074 * (t * 1.2).sin(),
                0.042 * (t * 1.44).sin(),
            ),
            0.25,
        )
    }
}

fn gesture(i: usize, t: f32) -> Transform {
    if i == 2 {
        let u = progress(t, 26.46, 29.38);
        form(
            ARM + vec3(0.37, -0.51, 0.41) * (1. - u),
            Quat::from_euler(
                EulerRot::YXZ,
                0.35 + 0.22 * (1. - u),
                -0.07,
                0.12 + 0.18 * (1. - u),
            ),
            1.,
        )
    } else {
        let enter = progress(t, 19.12, 21.68);
        let pull = progress(t, 22.75, 23.26);
        let p = vec3(2.25, 1.399, -0.139)
            + vec3(0.16, -0.25, 0.18) * (1. - enter)
            + pull * vec3(0.18, -0.28, 0.34);
        form(
            p,
            Quat::from_euler(
                EulerRot::ZXY,
                0.88 + pull * 0.77,
                -0.42 + enter * 0.09,
                -0.37,
            ),
            1.06,
        )
    }
}
fn arm(t: f32, left: bool) -> Option<Transform> {
    if (16.49..22.41).contains(&t) {
        let b = knocks(t, &[17.7, 18.2, 18.7]);
        let ease_away = progress(t, 20.49, 22.4);
        if left {
            Some(form(
                vec3(3.946, 1.609 - 0.080 * b, 5.60 - 0.013 * b)
                    + ease_away * vec3(-0.14, 0.064, 0.025),
                Quat::from_euler(EulerRot::ZXY, -2.65, -0.18 - 0.04 * b, 0.19),
                0.91,
            ))
        } else {
            Some(form(
                vec3(4.018, 1.34 - 0.009 * b, 5.514),
                Quat::from_euler(EulerRot::ZXY, 1.57, 0.081, 0.22),
                1.,
            ))
        }
    } else if !left && t >= 33. {
        Some(form(
            vec3(1.307, 1.29 + 0.065 * progress(t, 33., 34.9), 4.211),
            Quat::from_rotation_x(2.16) * Quat::from_rotation_z(1.64),
            1.,
        ))
    } else {
        None
    }
}
fn node_pose(name: &str, i: usize, t: f32, tr: &mut Transform, v: &mut Visibility, phase: f32) {
    let beat = if i == 4 && t >= 26.87 {
        t - 7.07
    } else {
        shots::recording_time(i, t)
    };
    match name {
        "Beacon" => tr.rotation = Quat::from_rotation_y(t * 0.96),
        "GullL" | "GullR" => {
            let glide = 0.17 + 0.83 * (0.5 + 0.5 * (t * 1.94 + phase).sin());
            tr.rotation = Quat::from_rotation_z(
                if name == "GullL" { 1. } else { -1. }
                    * (0.09 + 0.39 * glide * (t * 13.2 + phase).sin()),
            );
        }
        "GateLeft" | "GateRight" => {
            let sign = if name == "GateLeft" { -1. } else { 1. };
            tr.translation.x = 3.05 + sign * (0.66 + 1.34 * progress(t, 23.3, 25.3));
        }
        "NightRain" => tr.translation.y = -(t * 3.84) % 4.,
        "BoothShutterL" | "BoothShutterR" => {
            let shift = if i == 3 { progress(t, 31.5, 33.2) } else { 0. };
            tr.translation.x = (if name.ends_with('L') { -1. } else { 1. }) * (2.25 - shift * 1.5);
        }
        "BoothBlinkA" | "BoothBlinkB" => {
            let blink = (t * 4.).sin() > 0.;
            *v = if (i == 5 && t >= 22.95) || blink == name.ends_with('A') {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
        }
        "BoothOverride" => tr.rotation = Quat::from_rotation_x(0.74 * progress(t, 28.9, 29.4)),
        "AdaHead" | "AdaLids" | "AdaTear" => {
            if name == "AdaLids" {
                let blink = [3.48, 10.03, 14.12, 17.3, 23.19, 30.47, 35.81]
                    .iter()
                    .any(|time| (beat - time).abs() < 0.082)
                    || i == 5 && (22.97..23.43).contains(&t)
                    || i == 4 && (12.89..13.55).contains(&beat);
                *v = if blink {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if name == "AdaTear" {
                *v = if i != 2 || t >= 20.9 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            let lean = if i == 2 {
                progress(t, 21., 25.)
            } else if i == 5 {
                progress(t, 25., 34.)
            } else {
                0.
            };
            let hand = match i {
                2 => progress(t, 13., 16.1) - progress(t, 18.8, 20.4) + 0.55 * peak(t, 29.4, 1.19),
                3 => progress(t, 13.2, 17.6) - progress(t, 18.6, 20.4),
                4 => 0.68 * peak(beat, 16.8, 1.12),
                _ => progress(t, 8.49, 10.16) - progress(t, 11.8, 13.7),
            };
            let recoil = if i == 5 { peak(t, 23.21, 0.35) } else { 0. };
            let lift = if i == 4 { peak(beat, 13.25, 0.66) } else { 0. };
            tr.rotation = Quat::from_euler(
                EulerRot::YXZ,
                0.066 * (beat * 0.79).sin() + 0.113 * lean + 0.185 * hand,
                0.037 * (beat * 0.91).cos() + 0.038 * lean + 0.13 * recoil + 0.12 * lift,
                0.043 * (beat * 1.23).sin() - 0.019 - 0.065 * hand - 0.041 * lean,
            );
        }
        "AdaHand" => {
            let k = match i {
                2 => knocks(t, &[17.80, 18.37, 18.94]) + progress(t, 25.5, 29.4) * 0.94,
                5 => knocks(t, &[10.8, 11.3, 11.8, 25.3, 25.8, 26.3]),
                4 => peak(beat, 16.9, 1.),
                _ => 0.47 + 0.43 * (t * 1.3).sin(),
            };
            tr.rotation = Quat::from_rotation_x(-0.196 * (1. - k));
        }
        "ScanBand" => {
            tr.translation.y = if i == 2 {
                0.43 + 2.07 * progress(t, 9.7, 16.25) - 1.96 * progress(t, 29.6, 33.52)
            } else if i == 5 {
                0.72 + 0.66 * (1. - progress(t, 22.95, 23.19)) * (0.56 + 0.44 * (t * 0.93).cos())
            } else if i == 4 {
                0.47 + 2.05 * (progress(beat, 12.94, 16.64) - progress(beat, 19.97, 22.21))
            } else {
                1.32 + (beat * 0.99 + 0.64).cos() * 0.92
            }
        }
        "Drift" => {
            tr.translation.y = 1.45 + 0.18 * (beat * 1.74).sin();
            tr.rotation = Quat::from_rotation_y(0.04 * (beat * 1.5).cos());
        }
        "SpoolL" | "SpoolR" => {
            let normal = (t - 1.45).clamp(0., 8.55) + (t - 12.).clamp(0., 20.);
            let reverse = (t - 10.).clamp(0., 2.) + (t - 19.8).clamp(0., 0.45);
            tr.rotation = Quat::from_rotation_z(
                (normal * 4.41 - reverse * 21.) * if name == "SpoolL" { 0.87 } else { 1. },
            );
        }
        "TapeKeys" => {
            tr.translation.y = -0.059 * (progress(t, 1.29, 1.45) - progress(t, 32., 32.2))
        }
        "Approved" => {
            *v = if t >= 28.86 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            }
        }
        "LooseWire" => {
            tr.rotation = Quat::from_rotation_x(
                0.36 * progress(t, 21.57, 22.93) * (1. - progress(t, 22.93, 23.22))
                    + if t > 22.95 {
                        ((t - 22.95) * 18.).sin() * 0.45 * (-3.2 * (t - 22.95)).exp()
                    } else {
                        0.
                    },
            )
        }
        "FuseSpark" => {
            *v = if t > 22.95 && t < 23.34 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            }
        }
        _ => {}
    }
}
// The five authored strokes follow the scratch track. Leave a short lift
// between them so the crossbar never draws a connecting diagonal.
fn pen_position(t: f32, path: &[(u32, Vec3)]) -> f32 {
    let beats = [
        (22., 22.34),
        (22.47, 22.88),
        (23., 23.92),
        (24.06, 24.62),
        (24.67, 25.6),
    ];
    for (stroke, (start, end)) in beats.into_iter().enumerate() {
        let first = path.partition_point(|p| p.0 < stroke as u32);
        let last = path.partition_point(|p| p.0 <= stroke as u32) - 1;
        if t <= end {
            return first as f32 + progress(t, start, end) * (last - first) as f32;
        }
        if let Some((next, _)) = beats.get(stroke + 1)
            && t < *next
        {
            return last as f32 + progress(t, end, *next);
        }
    }
    (path.len() - 1) as f32
}

type RootData<'a> = (
    &'a Set,
    &'a mut Visibility,
    &'a mut Transform,
    Option<&'a mut PointLight>,
    Option<&'a WorldAssetRoot>,
);
type NodeData<'a> = (&'a Name, &'a mut Transform, &'a mut Visibility);
#[expect(
    clippy::too_many_arguments,
    reason = "Bevy injects scene, hierarchy and lens state separately"
)]
pub fn direct(
    mut c: Commands,
    session: Res<Session>,
    ink: Res<Handwriting>,
    mut roots: Query<(Entity, RootData)>,
    links: Query<&Children>,
    mut nodes: Query<NodeData, Without<Set>>,
    lens: Single<(Entity, Option<&mut DepthOfField>), With<Camera3d>>,
    mut was_playing: Local<bool>,
) {
    let playing = session.screen == Screen::Flashback;
    let i = session.arc.selected;
    let t = session.since;
    let (id, blur) = lens.into_inner();
    if playing {
        let (_, _, focus) = shots::frame(i, t);
        let setting = DepthOfField {
            mode: DepthOfFieldMode::Gaussian,
            focal_distance: focus,
            aperture_f_stops: if i == 0 && (16.5..22.4).contains(&t) {
                4.2
            } else if focus < 0.72 {
                3.6
            } else if i == 4 && t >= 32.2 {
                1.15
            } else {
                1.56
            },
            max_circle_of_confusion_diameter: 14.,
            ..default()
        };
        if let Some(mut dof) = blur {
            *dof = setting;
        } else {
            c.entity(id).insert(setting);
        }
    } else if *was_playing
        && blur.is_some()
        && !matches!(session.screen, Screen::Film | Screen::Reply | Screen::Shore)
    {
        c.entity(id).remove::<DepthOfField>();
    }
    if !playing && !*was_playing {
        return;
    }
    *was_playing = playing;
    let progress_ink = pen_position(t, &ink.0);
    for (entity, (&Set(index, role), mut vis, mut tr, light, root)) in &mut roots {
        if !playing || index != i {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
            continue;
        }
        let mut seen = true;
        let mut phase = 0.;
        use Action::*;
        match role {
            Fixed => {}
            Shell => {
                if t < 33. {
                    *tr = world(
                        i,
                        form(
                            vec3(2.2, 0.043, 2.2),
                            Quat::from_euler(EulerRot::YXZ, 0.21, -1.40, -0.20),
                            0.136,
                        ),
                    );
                } else {
                    *tr = world(
                        i,
                        form(
                            vec3(1.22, 1.334 + 0.065 * progress(t, 33., 34.9), 4.245),
                            Quat::from_euler(EulerRot::ZXY, -0.16, -0.996, 0.09),
                            0.087,
                        ),
                    );
                }
            }
            Bird(k) => {
                phase = k;
                let a = 0.55 * t + k;
                let travel = (t * 0.089 + 0.29 + k * 0.18).fract();
                let p = vec3(
                    -17. + travel * 34.,
                    2.54 + 0.81 * (a * 0.94).cos() + k * 0.6,
                    -7. - 3.8 * (a * 0.33).sin(),
                );
                *tr = world(
                    i,
                    form(
                        p,
                        Quat::from_euler(
                            EulerRot::YXZ,
                            1.57 + 0.26 * a.sin(),
                            -0.17 * a.sin(),
                            0.28 * (a * 0.74).cos(),
                        ),
                        1.,
                    ),
                );
            }
            Arm(left) => {
                if let Some(pose) = arm(t, left) {
                    *tr = world(i, pose);
                } else {
                    seen = false;
                }
            }
            Grip => {
                seen = (15.5..19.7).contains(&t) || t >= 30.35;
                let mut hand = ticket(t);
                hand.scale = Vec3::ONE;
                let a = 1. - progress(t, 15.62, 16.79);
                hand.translation += hand.rotation * vec3(0.16 * a, -0.207 * a, 0.018 * a);
                *tr = world(i, hand);
            }
            Rim => {
                let height = 0.468 + 2.12 * progress(t, 9.36, 16.48);
                tr.translation = origin(i) + Vec3::Y * height;
                tr.rotation = Quat::from_rotation_z(0.016 * (t * 5.).sin());
                tr.scale.y = 0.64;
            }
            Ticket => {
                seen = t >= 10.81;
                *tr = world(i, ticket(t));
            }
            Glass => {
                seen = if i == 2 {
                    t > 25.81 && t < 31.45
                } else {
                    t > 18.48 && t < 24.5
                };
                *tr = world(i, gesture(i, t));
            }
            Stylus => {
                seen = (20.4..27.6).contains(&t);
                let k = (progress_ink.floor() as usize).min(ink.0.len() - 2);
                let (a, p) = ink.0[k];
                let (b, q) = ink.0[k + 1];
                let lift = 0.12 * (1. - progress(t, 20.45, 21.99) + progress(t, 25.64, 27.56))
                    + if a != b {
                        0.008 * (progress_ink.fract() * PI).sin()
                    } else {
                        0.
                    };
                let tip = p.lerp(q, progress_ink - k as f32) + Vec3::Y * (lift + 0.0002);
                *tr = world(
                    i,
                    form(tip, Quat::from_rotation_y(0.18 * (t * 2.84).sin()), 1.),
                );
            }
            Ink(j) => seen = (j as f32) < progress_ink,
            Arc(j) => {
                let n = j as f32;
                let age = t - 22.948 - (n * 8.16).sin().abs() * 0.10;
                seen = (0.0..0.53).contains(&age);
                if seen {
                    let drift = vec3(
                        (n * 2.31).sin() * 1.19,
                        0.33 + 0.67 * (n * 43.).cos(),
                        (n * 5.44).sin().abs() * 0.72,
                    );
                    let point = |u: f32| {
                        SPEAKER + vec3(0.13 * (n * 1.72).sin(), -0.31, 0.113) + drift * u
                            - Vec3::Y * (4.91 * u * u)
                    };
                    *tr = world(i, rod(point(age), point(age + 0.018), 0.0029));
                }
            }
            Lead(j) => {
                seen = t < 22.95;
                let tip = [
                    vec3(-0.486, -0.734, 0.317),
                    vec3(-0.209, -0.805, 0.254),
                    vec3(0.294, -0.711, 0.324),
                    vec3(0.503, -0.645, 0.159),
                ][j];
                let a = SPEAKER + (tip + vec3(0.016, 0.05, -0.0525)) * 0.46;
                let b = vec3(a.x, 1., -0.386);
                *tr = world(i, rod(a, b, 0.023));
            }
            Level => {
                let h = 0.078 + 2.12 * progress(t, 9.36, 16.48);
                tr.translation = origin(i) + Vec3::Y * (0.39 + h * 0.5);
                tr.scale.y = h;
            }
            Mote(p) => {
                let t = shots::recording_time(i, t);
                tr.translation = origin(i)
                    + vec3(
                        p.x + 0.22 * (t + p.z).sin(),
                        (p.y + t * 0.138).rem_euclid(4.5),
                        p.z,
                    );
            }
            Touch(at) => {
                let age = t - at;
                seen = (0.0..0.51).contains(&age);
                if seen {
                    let u = age / 0.51;
                    let radius = 0.016 + 0.17 * ease(u);
                    let p = vec3(0.222, 1.886, if i == 2 { 0.643 } else { -2.957 });
                    tr.translation = origin(i) + p + Vec3::Z * (u * 0.009);
                    tr.rotation = Quat::from_rotation_y(0.33) * Quat::from_rotation_x(FRAC_PI_2);
                    tr.scale = vec3(radius, radius * (1. - u), radius);
                    seen = u < 0.91;
                }
            }
            Bubble(a) => {
                let u = (a.y + t * (0.21 + 0.19 * a.z)).fract();
                let y = 0.44 + 2.08 * u;
                let x = a.x * 0.55 + 0.014 * (t * 5.1 + a.z * 13.).sin();
                let z = (0.334 - x * x).max(0.).sqrt();
                let water = 0.468 + 2.12 * progress(t, 9.36, 16.48);
                let rise = (water - y).clamp(0., 0.17) / 0.17;
                seen = rise > 0. && (9.36..39.).contains(&t);
                tr.translation = origin(i) + vec3(x, y, z);
                let size = (0.0023 + 0.0065 * a.z * a.z) * rise;
                tr.scale = vec3(size, size * 1.2, size);
            }
            LooseEnd(j) => {
                let age = t - 22.95;
                seen = (0.0..5.4).contains(&age);
                if seen {
                    let p = vec3(2.2 + (j as f32 - 1.5) * 0.124, 1., -0.386);
                    let swing = 0.64 * (age * 16. + j as f32 * 0.4).sin() * (-2.5 * age).exp();
                    let bend = progress(age, 0., 0.68) * 1.44 + swing;
                    let tip = p + vec3(
                        0.068 * (age * 8. + j as f32).cos(),
                        0.31 * bend.cos(),
                        0.31 * bend.sin() + 0.07,
                    );
                    *tr = world(i, rod(p, tip, 0.022));
                }
            }
            Bounce => {
                let beat = shots::recording_time(i, t);
                let taps = knocks(t, &[17.8, 18.37, 18.94, 29.4]);
                let (p, strength) = match i {
                    0 if t < 16.5 => (
                        vec3(2.13 + 0.21 * (t * 0.93).sin(), 0.24, 2.25),
                        5.1 + 5. * peak(t, 8.47, 1.2),
                    ),
                    0 if t < 33. => (
                        vec3(4., 1.5, 5.85),
                        8. + 7. * knocks(t, &[17.7, 18.2, 18.7]),
                    ),
                    0 => (vec3(1.36, 1.51, 4.43), 5. + 4.2 * progress(t, 34., 36.1)),
                    1 => (
                        vec3(0.04, 1.29, 0.28),
                        5.74 * (progress(t, 10.8, 11.4) - progress(t, 16.77, 17.42)),
                    ),
                    2 => (
                        vec3(0.13, 0.55 + 1.87 * progress(t, 9.36, 16.48), 0.81),
                        22. + 17. * taps,
                    ),
                    3 => (vec3(0.05, 1.24, 0.22), 8.82 * peak(t, 28.9, 0.41)),
                    4 => (
                        vec3(0., 1.59, 0.49),
                        13. * (1. - progress(t, 31.95, 32.12))
                            * (0.33 + 0.67 * (beat * 6.2).sin().abs()),
                    ),
                    _ => (
                        vec3(-0.36, 2.12, -2.48),
                        31. * progress(t, 23.4, 25.) + 161. * progress(t, 30.2, 36.4),
                    ),
                };
                tr.translation = origin(i) + p;
                if let Some(mut l) = light {
                    l.intensity = strength;
                }
                seen = strength > 0.001;
            }
            Light(_) | Pulse | Signal => {
                let active = if i == 5 {
                    1. - progress(t, 22.949, 23.021) * 0.94
                } else if i == 3 {
                    1. - progress(t, 31.52, 33.1) * 0.62
                } else {
                    1.
                };
                if let Some(mut l) = light {
                    l.intensity = match role {
                        Light(base) => {
                            let beat = shots::recording_time(i, t);
                            let pulse = if i == 3 {
                                let phase = beat * (0.86 + 0.018 * beat);
                                0.91 + 0.09 * ((2. * PI) * phase).cos()
                            } else {
                                0.93 + 0.07 * (beat * 7.1).cos()
                            };
                            base * active * pulse
                        }
                        Pulse => match i {
                            2 => 180. + 1960. * progress(t, 30., 36.),
                            3 => 280. + 1870. * peak(t, 28.9, 0.81),
                            4 => 140. + 4110. * alarm(shots::recording_time(i, t)),
                            _ => 55. + 901. * (t * 4.28).sin().abs() * active,
                        },
                        _ => {
                            if i == 5 {
                                620. * peak(t, 22.99, 0.093)
                            } else {
                                0.
                            }
                        }
                    };
                }
            }
        }
        *vis = if seen {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if root.is_some() && seen {
            for part in links.iter_descendants(entity) {
                if let Ok((name, mut local, mut v)) = nodes.get_mut(part) {
                    node_pose(name.as_str(), i, t, &mut local, &mut v, phase);
                }
            }
        }
    }
}
