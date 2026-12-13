use super::*;
use bevy::{
    audio::Volume, reflect::TypePath, render::render_resource::AsBindGroup, shader::ShaderRef,
};
use std::f32::consts::{PI, TAU};

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Horizon {
    #[uniform(0)]
    center: Vec4,
}
impl Material for Horizon {
    fn fragment_shader() -> ShaderRef {
        "horizon.wesl".into()
    }
}
#[derive(Component)]
pub enum Piece {
    Item(usize),
    Halo(usize),
    Glint(usize, usize),
    Siblings,
}
#[derive(Resource)]
pub struct Audio {
    dialogue: [Handle<AudioSource>; 15],
    recall: Handle<AudioSource>,
    tap: Handle<AudioSource>,
    shore: Handle<AudioSource>,
}
#[derive(Component)]
pub struct Playing;
#[derive(Default)]
pub struct Sync {
    mode: Screen,
    serial: u32,
    last: Option<usize>,
    taps: u8,
    rhythm: usize,
    muted: bool,
}

const ROOM: Vec3 = vec3(0., 425., 0.);
pub(super) const SEA: Vec3 = vec3(0., 820., 0.);

pub fn setup(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut backgrounds: ResMut<Assets<Horizon>>,
) {
    commands.insert_resource(Audio {
        dialogue: std::array::from_fn(|i| server.load(format!("audio/mem{i}.wav"))),
        recall: server.load("audio/recall.wav"),
        tap: server.load("audio/tap.wav"),
        shore: server.load("audio/shore.wav"),
    });
    let mut cube = Mesh::from(Cuboid::from_length(190.));
    cube.invert_winding().unwrap();
    let sky = meshes.add(cube);
    for center in [ROOM, SEA] {
        let mat = backgrounds.add(Horizon {
            center: center.extend(1.),
        });
        commands.spawn((
            Mesh3d(sky.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(center),
        ));
        if center == SEA {
            commands.spawn((
                Mesh3d(meshes.add(Plane3d::default().mesh().size(182., 182.))),
                MeshMaterial3d(mat),
                Transform::from_translation(SEA),
            ));
        }
    }
    // Local lights travel only a few metres so neither set spills into the arena.
    for (p, color, power) in [
        (
            ROOM + vec3(0.22, 1.1, 1.6),
            Color::srgb(1., 0.87, 0.73),
            1740.,
        ),
        (
            ROOM + vec3(2.7, 0.64, -0.35),
            Color::srgb(0.47, 0.19, 1.),
            5400.,
        ),
        (
            ROOM + vec3(1., -1.5, 1.),
            Color::srgb(0.09, 0.62, 1.),
            1450.,
        ),
        (
            SEA + vec3(-3., 2.9, -3.1),
            Color::srgb(1., 0.48, 0.13),
            19500.,
        ),
    ] {
        commands.spawn((
            PointLight {
                intensity: power,
                range: 7.,
                radius: 0.5,
                color,
                ..default()
            },
            Transform::from_translation(p),
        ));
    }
    let asset = |path: &'static str| server.load(GltfAssetLabel::Scene(0).from_asset(path));
    commands.spawn((
        Piece::Siblings,
        WorldAssetRoot(asset("siblings.glb")),
        Transform::from_translation(SEA),
    ));
    let hoop = meshes.add(Torus::new(0.984, 1.016));
    let shard = meshes.add(Cuboid::default());
    let glow = mats.add(StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(2.74, 0.66, 6.4),
        ..default()
    });
    for (i, file) in RELICS.into_iter().enumerate() {
        commands.spawn((
            Piece::Item(i),
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(format!("{file}.glb")))),
            Transform::default(),
        ));
        commands.spawn((
            Piece::Halo(i),
            Mesh3d(hoop.clone()),
            MeshMaterial3d(glow.clone()),
        ));
        for n in 0..13 {
            commands.spawn((
                Piece::Glint(i, n),
                Mesh3d(shard.clone()),
                MeshMaterial3d(glow.clone()),
            ));
        }
    }
}

pub fn camera(s: &Session, cam: &mut Transform, lens: &mut Projection) {
    let t = s.since;
    let (p, target, fov) = match s.screen {
        Screen::Flashback => return super::film::camera(s, cam, lens),
        Screen::Memory => (
            ROOM + vec3(0., 0., 4.25 + 0.43 * (-3. * t).exp()),
            ROOM,
            39.,
        ),
        Screen::Reply => {
            let actor = vec3(-33.5, 2., -3.8);
            let f = (t / 8.).clamp(0., 1.);
            (
                actor + vec3(-0.64 + f * 0.71, 0.08, 3.52 - 1.91 * f),
                actor,
                42.,
            )
        }
        _ => {
            let f = if s.screen == Screen::Over {
                1.
            } else {
                let u = (t / 10.).clamp(0., 1.);
                u * u * (3. - 2. * u)
            };
            (
                SEA + vec3(-0.65 + 1.86 * f, 1.16 + f * 0.66, 3.2 + 4.3 * f),
                SEA + vec3(-0.22 - 0.62 * f, 1.07 + 0.06 * f, -0.21),
                42. + f * 5.,
            )
        }
    };
    *cam = Transform::from_translation(p).looking_at(target, Vec3::Y);
    if let Projection::Perspective(proj) = lens {
        proj.fov = fov.to_radians();
    }
}

type PieceData<'a> = (&'a Piece, &'a mut Transform, &'a mut Visibility);
pub fn place(
    s: Res<Session>,
    game: Res<Game>,
    time: Res<Time>,
    mut pieces: Query<PieceData>,
    mut nodes: Query<(&Name, &mut Transform), Without<Piece>>,
) {
    let gallery = s.screen == Screen::Memory;
    let beach = s.screen == Screen::Shore
        || (s.screen == Screen::Over && s.arc.restored)
        || (s.screen == Screen::Flashback
            && s.arc.selected == 0
            && !(16.5..22.4).contains(&s.since)
            && s.since < 33.);
    let clock = if s.screen == Screen::Flashback {
        s.since
    } else {
        time.elapsed_secs()
    };
    let t = s.since;
    for (part, mut tr, mut vis) in &mut pieces {
        if matches!(part, Piece::Siblings) {
            *vis = if beach {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            continue;
        }
        let i = match *part {
            Piece::Item(i) | Piece::Glint(i, _) | Piece::Halo(i) => i,
            _ => unreachable!(),
        };
        let inspect = gallery && s.arc.selected == i && s.arc.has(i);
        let Some(p) = (if inspect {
            Some(ROOM + vec3(1.19, 0.17, 0.))
        } else if s.explore() {
            s.arc.location(&game, i)
        } else {
            None
        }) else {
            *vis = Visibility::Hidden;
            continue;
        };
        *vis = Visibility::Inherited;
        let phase = clock + i as f32 * 0.88;
        let center = p + Vec3::Y * (phase * 1.83).sin() * if inspect { 0.026 } else { 0.093 };
        let facing = (game.pos.x - p.x).atan2(game.pos.z - p.z);
        match *part {
            Piece::Item(_) => {
                tr.translation = center;
                if inspect {
                    let angle = s.arc.turn + 0.13 * (t * 0.86).sin() - 0.32 * (-2.9 * t).exp();
                    tr.rotation = Quat::from_euler(
                        EulerRot::YXZ,
                        angle - 0.21,
                        0.045 * (t * 1.22).sin(),
                        0.029 * (t * 0.86).cos(),
                    );
                    tr.scale = Vec3::splat(if i == 1 { 1.13 } else { 0.93 });
                } else {
                    tr.rotation = Quat::from_euler(
                        EulerRot::YXZ,
                        facing + 0.33 * phase.sin(),
                        0.12,
                        0.14 * phase.cos(),
                    );
                    tr.scale = Vec3::splat(0.51);
                }
            }
            Piece::Halo(_) => {
                tr.translation = center;
                tr.rotation = Quat::from_euler(EulerRot::YXZ, facing, PI * 0.5, 0.);
                tr.scale = Vec3::splat(0.678 + (phase * 2.6).sin() * 0.018);
                if inspect {
                    *vis = Visibility::Hidden;
                }
            }
            Piece::Glint(_, k) => {
                let a = TAU * k as f32 / 13. + phase * 0.43;
                let radius = if inspect { 1.19 } else { 0.76 };
                let orbit = Quat::from_rotation_y(if inspect { 0. } else { facing });
                tr.translation = center
                    + orbit
                        * vec3(
                            radius * a.cos(),
                            radius * a.sin(),
                            0.06 * (phase + a * 3.).cos() - if inspect { 0.42 } else { 0. },
                        );
                tr.rotation = orbit * Quat::from_rotation_z(a);
                tr.scale = if inspect {
                    vec3(0.035, 0.006, 0.012)
                } else {
                    vec3(0.04 + 0.016 * (a * 3.).sin(), 0.026, 0.023)
                };
            }
            _ => {}
        }
    }
    if beach {
        for (name, mut tr) in &mut nodes {
            if name.as_str() == "SeaScarf" {
                tr.rotation = Quat::from_rotation_z(0.096 * (clock * 2.65).sin());
            }
        }
    }
}

pub fn dialogue(s: &Session) -> Option<usize> {
    let t = s.since;
    match s.screen {
        Screen::Memory => s.arc.line(t),
        Screen::Reply if (0.31..4.42).contains(&t) => Some(12),
        Screen::Reply if (4.57..7.12).contains(&t) => Some(13),
        Screen::Shore if (1.15..5.7).contains(&t) => Some(14),
        Screen::Shore if (6.17..10.97).contains(&t) => Some(15),
        _ => None,
    }
}

pub fn sound(
    mut commands: Commands,
    s: Res<Session>,
    bank: Res<Audio>,
    playing: Query<Entity, With<Playing>>,
    mut sync: Local<Sync>,
    server: Res<AssetServer>,
) {
    let change = s.screen != sync.mode || s.arc.serial != sync.serial || sync.muted != s.muted;
    let speak = |c: &mut Commands, h: Handle<AudioSource>, gain: f32| {
        c.spawn((
            Playing,
            AudioPlayer::new(h),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(gain)),
        ));
    };
    if change {
        for e in &playing {
            commands.entity(e).despawn();
        }
        *sync = Sync {
            mode: s.screen,
            serial: s.arc.serial,
            muted: s.muted,
            ..default()
        };
        if !s.muted {
            if s.screen == Screen::Memory && s.arc.has(s.arc.selected) && s.since < DURATION {
                speak(&mut commands, bank.recall.clone(), 0.31);
            }
            if s.screen == Screen::Shore {
                speak(&mut commands, bank.shore.clone(), 0.27);
            }
        }
    }
    if s.muted {
        return;
    }
    let line = dialogue(&s);
    if line != sync.last {
        if let Some(n) = line {
            let voice = if n == 15 {
                server.load("audio/ada8.wav")
            } else {
                bank.dialogue[n].clone()
            };
            speak(&mut commands, voice, 0.68);
        }
        sync.last = line;
    }
    if s.screen == Screen::Reply && s.arc.taps != sync.taps || s.screen == Screen::Shore && change {
        sync.taps = s.arc.taps;
        speak(&mut commands, bank.tap.clone(), 0.55);
    }
    if s.screen == Screen::Memory && s.arc.selected == 2 && s.arc.has(2) {
        let heard = [3.19, 3.57, 3.95]
            .iter()
            .filter(|&&at| s.since >= at)
            .count();
        if heard > sync.rhythm {
            sync.rhythm = heard;
            speak(&mut commands, bank.tap.clone(), 0.46);
        }
    }
}
