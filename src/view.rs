use super::*;
pub mod effects;
pub mod lighting;
pub mod tells;
use crate::sim::{
    EventFx, Kind, Zone,
    neural::{Flavor, Signal},
};
use crate::{map::Action, sim::Weapon};
use bevy::{
    gltf::GltfMaterialName, reflect::TypePath, render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Fracture {
    #[uniform(0)]
    data: [Vec4; 3],
    total: i32,
}
impl Material for Fracture {
    fn fragment_shader() -> ShaderRef {
        "fracture.wesl".into()
    }
}
use bevy::{
    anti_alias::fxaa::Fxaa, core_pipeline::tonemapping::Tonemapping, post_process::bloom::Bloom,
};
use std::collections::HashMap;
use std::f32::consts::PI;

#[derive(Resource, Default)]
pub struct Feedback {
    tremor: f32,
    pub hit: f32,
    pub damage: f32,
    pub heal: f32,
    pub dash: f32,
    pub kill: f32,
    pub rip: f32,
    health: HashMap<u32, i32>,
    pub loss: u32,
    pub message: Option<(&'static str, f32)>,
    pub warp: f32,
    pub toggle: f32,
    pub whisper: f32,
    kick: f32,
    stride: f32,
    step: f32,
    tilt: f32,
    pub target: Option<(u32, Zone, f32)>,
}
#[derive(Component)]
pub struct Driver;
#[derive(Component)]
pub struct Actor(u32);
#[derive(Component)]
pub struct Anatomy(Kind);
#[derive(Component)]
pub struct RestPivot(Vec3);
#[derive(Component)]
pub struct Particle {
    life: f32,
    velocity: Vec3,
    shrink: f32,
}
#[derive(Resource)]
pub struct Art {
    armor: [Handle<WorldAsset>; 4],
    mutants: [Handle<WorldAsset>; 4],
    ice: Handle<WorldAsset>,
    wraith: Handle<WorldAsset>,
    widow: Handle<WorldAsset>,
    boss: Handle<WorldAsset>,
    cube: Handle<Mesh>,
    ball: Handle<Mesh>,
    ring: Handle<Mesh>,
    sparks: Vec<Handle<StandardMaterial>>,
    actors: HashMap<u32, (Entity, u8)>,
    generation: u32,
}
const HERO: u32 = u32::MAX;
const GRIP: f32 = 0.21;

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    server: Res<AssetServer>,
) {
    let load = |name: &'static str| server.load(GltfAssetLabel::Scene(0).from_asset(name));
    let emissive = [
        (0.03, 5.5, 9.),
        (11., 0.035, 0.11),
        (7.5, 0.14, 4.5),
        (0.018, 6., 2.1),
        (12., 4., 1.4),
        (0.41, 9., 0.025),
        (2.37, 0.023, 8.8),
        (7., 4.7, 0.01),
    ];
    let art = Art {
        armor: [
            "carapace_ice.glb",
            "carapace_wraith.glb",
            "carapace_overlord.glb",
            "carapace_widow.glb",
        ]
        .map(load),
        mutants: [
            "mutant_ice.glb",
            "mutant_wraith.glb",
            "mutant_overlord.glb",
            "mutant_widow.glb",
        ]
        .map(load),
        ice: load("ice.glb"),
        wraith: load("wraith.glb"),
        widow: load("widow.glb"),
        boss: load("overlord.glb"),
        cube: meshes.add(Cuboid::default()),
        ball: meshes.add(Sphere::new(1.).mesh().ico(2).unwrap()),
        ring: meshes.add(Torus::new(0.98, 1.02)),
        sparks: emissive
            .into_iter()
            .map(|(r, g, b)| {
                mats.add(StandardMaterial {
                    base_color: Color::BLACK,
                    emissive: LinearRgba::rgb(r, g, b),
                    ..default()
                })
            })
            .collect(),
        actors: default(),
        generation: 0,
    };
    commands
        .spawn((
            Camera3d::default(),
            lighting::probe(&mut images),
            Projection::Perspective(PerspectiveProjection {
                fov: 70f32.to_radians(),
                near: 0.009,
                far: 340.,
                ..default()
            }),
            bevy::render::view::ColorGrading {
                shadows: bevy::render::view::ColorGradingSection {
                    gamma: 1.13,
                    ..default()
                },
                global: bevy::render::view::ColorGradingGlobal {
                    post_saturation: 1.12,
                    ..default()
                },
                ..default()
            },
            Msaa::Off,
            Fxaa::default(),
            Tonemapping::TonyMcMapface,
            Bloom {
                intensity: 0.121,
                scale: Vec2::new(1.45, 1.),
                ..Bloom::NATURAL
            },
            DistanceFog {
                color: Color::srgb(0.17, 0.125, 0.37),
                falloff: FogFalloff::ExponentialSquared { density: 0.021 },
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn((
                Driver,
                Visibility::Inherited,
                Transform::from_scale(Vec3::splat(GRIP)),
            ))
            .with_children(|parent| {
                for (weapon, filename) in [
                    (Weapon::Pulse, "driver.glb"),
                    (Weapon::Volt, "volt.glb"),
                    (Weapon::Null, "null.glb"),
                ] {
                    parent.spawn((effects::Device(weapon), WorldAssetRoot(load(filename))));
                }
            });
            p.spawn((
                PointLight {
                    color: Color::srgb(0.32, 0.79, 1.),
                    intensity: 23.,
                    radius: 0.18,
                    range: 1.5,
                    ..default()
                },
                Transform::from_xyz(-0.24, 0.15, 0.04),
            ));
        });
    commands.insert_resource(art);
    commands.init_resource::<Feedback>();
}

fn fragment(
    c: &mut Commands,
    art: &Art,
    color: usize,
    [from, to]: [Vec3; 2],
    radius: f32,
    velocity: Vec3,
    life: f32,
) {
    let line = to - from;
    c.spawn((
        Particle {
            life,
            velocity,
            shrink: radius / life,
        },
        Mesh3d(art.cube.clone()),
        MeshMaterial3d(art.sparks[color].clone()),
        Transform::from_translation((from + to) * 0.5)
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, line.normalize_or(Vec3::Z)))
            .with_scale(vec3(radius, radius, line.length().max(radius))),
    ));
}
fn spray(c: &mut Commands, art: &Art, pos: Vec3, color: usize, count: usize, speed: f32) {
    let mut seed = arena::Seed(pos.x.to_bits() ^ pos.y.to_bits() ^ 0x274d3);
    for _ in 0..count {
        let dir = vec3(
            seed.range(-1., 1.),
            seed.range(-0.65, 1.2),
            seed.range(-1., 1.),
        )
        .normalize_or_zero();
        let end = pos + dir * seed.range(0.02, 0.21);
        let v = dir * seed.range(0.45 * speed, speed);
        fragment(
            c,
            art,
            color,
            [pos, end],
            seed.range(0.009, 0.038),
            v,
            seed.range(0.1, 0.58),
        );
    }
}
type CamFilter = (With<Camera3d>, Without<Driver>, Without<Particle>);

type GunFilter = (With<Driver>, Without<Particle>);
#[expect(
    clippy::too_many_arguments,
    reason = "Bevy supplies scene queries and frame resources separately"
)]
pub fn update(
    mut commands: Commands,
    session: Res<Session>,
    game: Res<Game>,
    art: Res<Art>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut fx: ResMut<Feedback>,
    camera: Single<(&mut Transform, &mut Projection), CamFilter>,
    driver: Single<(&mut Transform, &mut Visibility), GunFilter>,
    mut particles: Query<(Entity, &mut Transform, &mut Particle)>,
) {
    let title = session.title();
    let dt = time.delta_secs().min(0.06);
    let t = time.elapsed_secs();
    let running = session.screen == Screen::Running;
    let film = session.screen == Screen::Film;
    let memory = matches!(
        session.screen,
        Screen::Memory | Screen::Flashback | Screen::Reply | Screen::Shore
    ) || (session.screen == Screen::Over && session.arc.restored);
    if title {
        *fx = Feedback::default();
    }
    for (entity, mut tr, mut p) in &mut particles {
        if title || film || p.life < dt {
            commands.entity(entity).despawn();
            continue;
        }
        if running {
            tr.translation += p.velocity * dt;
            if p.velocity.length_squared() > 0.01 {
                if tr.translation.distance_squared(game.pos) < 0.10 {
                    commands.entity(entity).despawn();
                    continue;
                }
                p.velocity.y -= dt * 6.;
            }
            p.life -= dt;
            tr.scale.x = p.shrink * p.life;
            tr.scale.y = tr.scale.x;
        }
    }
    fx.tremor *= (-10. * dt).exp();
    fx.rip = (fx.rip - dt).max(0.);
    fx.kick *= (-dt * 16.).exp();
    fx.hit = (fx.hit - 8. * dt).max(0.);
    fx.damage = (fx.damage - 2.4 * dt).max(0.);
    fx.heal = (fx.heal - 2.6 * dt).max(0.);
    fx.dash = (fx.dash - 3.8 * dt).max(0.);
    fx.kill = (fx.kill - 2.8 * dt).max(0.);
    if let Some((_, _, seconds)) = &mut fx.target {
        *seconds -= dt;
        if *seconds <= 0. {
            fx.target = None;
        }
    }
    fx.warp = (fx.warp - dt * 1.8).max(0.);
    fx.toggle = (fx.toggle - dt).max(0.);
    fx.whisper = (fx.whisper - dt).max(0.);
    if let Some((_, t)) = &mut fx.message {
        *t -= dt;
        if *t <= 0. {
            fx.message = None;
        }
    }
    for &event in &game.events {
        match event {
            EventFx::Shot(_, alt) => {
                fx.kick = if alt { 1.35 } else { 0.63 };
            }
            EventFx::Hit(p, zone, heavy, id) => {
                fx.target = Some((id, zone, 0.94));
                let hp = game.enemies.iter().find(|e| e.id == id).map_or(0, |e| e.hp);
                fx.loss = (fx.health.get(&id).copied().unwrap_or(hp) - hp).max(0) as u32;
                fx.hit = 1.;
                let tint = match zone {
                    Zone::Head => 4,
                    Zone::Core => 1,
                    _ => 2,
                };
                spray(
                    &mut commands,
                    &art,
                    p,
                    tint,
                    if heavy { 23 } else { 10 },
                    if heavy { 7.4 } else { 4.8 },
                );
            }
            EventFx::Map(action) => match action {
                Action::Launch => {
                    fx.dash = 1.;
                }
                Action::Warp => {
                    fx.warp = 1.;
                }
                Action::Ghost(_) => {
                    fx.whisper = 1.85;
                }
                Action::Switch(_) => {
                    fx.toggle = 2.45;
                    fx.heal = 1.;
                }
            },
            EventFx::Arc(a, b) => {
                effects::arc(&mut commands, &art, a, b);
                continue;
            }
            EventFx::Implode(p) => {
                effects::shock(&mut commands, &art, p, 6, 4.4, true);
                continue;
            }
            EventFx::Kill(_, p) => {
                effects::shock(&mut commands, &art, p, 4, 1.65, false);
                fx.kill = 1.;
                spray(&mut commands, &art, p, 1, 38, 7.);
                spray(&mut commands, &art, p, 2, 19, 4.);
            }
            EventFx::Shard(p) => {
                spray(&mut commands, &art, p, 4, 38, 8.4);
                effects::shock(&mut commands, &art, p, 3, 1.75, false);
                fx.hit = 1.;
            }
            EventFx::Hurt => {
                fx.damage = (game.received as f32 / 18.).clamp(0.27, 1.);
            }
            EventFx::Dash => {
                fx.dash = 1.;
            }
            EventFx::Pickup => {
                fx.heal = 1.;
            }
            EventFx::Spawn(p) => {
                if !film {
                    effects::shock(&mut commands, &art, p + Vec3::Y * 0.14, 1, 1.86, true);
                    spray(&mut commands, &art, p + Vec3::Y, 2, 19, 3.8);
                }
            }
            EventFx::Gesture(p, gesture) => {
                use sim::Gesture;
                match gesture {
                    Gesture::Deflect => {
                        spray(&mut commands, &art, p, 0, 13, 3.9);
                        fx.message = Some(("f-deflect", 0.58));
                    }
                    Gesture::Break => {
                        spray(&mut commands, &art, p, 5, 26, 6.);
                        effects::shock(&mut commands, &art, p, 5, 1.74, false);
                        fx.message = Some(("f-unlocked", 0.66));
                    }
                    Gesture::Veil => spray(&mut commands, &art, p, 6, 8, 1.9),
                    Gesture::Land => {
                        spray(&mut commands, &art, p + Vec3::Y * 0.14, 4, 75, 9.8);
                        effects::shock(&mut commands, &art, p + Vec3::Y * 0.15, 1, 2.5, false);
                        fx.tremor = (1. - game.pos.distance(p) / 22.).clamp(0., 1.);
                    }
                    Gesture::Crash | Gesture::Shear => {
                        spray(&mut commands, &art, p + Vec3::Y * 0.43, 4, 19, 4.5);
                        if gesture == Gesture::Crash {
                            fx.tremor = 0.49 * (1. - game.pos.distance(p) / 10.).clamp(0., 1.);
                        }
                    }
                }
            }
            EventFx::Warning(p, _) => {
                spray(&mut commands, &art, p, 4, 5, 2.);
            }
            EventFx::Rip(p) => {
                fx.rip = 1.28;
                fx.heal = 1.;
                effects::shock(&mut commands, &art, p, 3, 2.98, false);
                spray(&mut commands, &art, p, 3, 28, 6.);
            }
            EventFx::Grapple(p) => {
                effects::shock(&mut commands, &art, p, 0, 1.1, true);
                fx.dash = 0.82;
            }
            EventFx::Fall => {
                fx.warp = 1.;
            }
            EventFx::Neural(signal) => {
                let (msg, color) = match signal {
                    Signal::Enter => ("v-enter", 1),
                    Signal::Leave => ("v-leave", 0),
                    Signal::Absorb => ("v-absorbed", 0),
                    Signal::Parry => ("v-return", 3),
                    Signal::Blight => ("v-corrupt", 7),
                    Signal::Burst => ("v-burst", 0),
                    Signal::Revive => ("v-revive", 3),
                    Signal::Denied => ("v-wait", 6),
                };
                fx.message = Some((
                    msg,
                    if matches!(signal, Signal::Absorb | Signal::Parry) {
                        0.72
                    } else {
                        1.6
                    },
                ));
                if matches!(
                    signal,
                    Signal::Burst | Signal::Enter | Signal::Leave | Signal::Revive
                ) {
                    fx.warp = 1.;
                    effects::shock(
                        &mut commands,
                        &art,
                        game.pos - Vec3::Y * 0.8,
                        color,
                        12.,
                        false,
                    );
                    for e in &game.enemies {
                        spray(&mut commands, &art, e.center(), color, 17, 4.);
                    }
                } else if signal != Signal::Denied {
                    let dir =
                        Quat::from_euler(EulerRot::YXZ, game.yaw, game.pitch, 0.) * Vec3::NEG_Z;
                    spray(&mut commands, &art, game.pos + dir * 1.4, color, 12, 3.1);
                }
            }
            EventFx::Field(_)
            | EventFx::Pack(..)
            | EventFx::Won
            | EventFx::Lost
            | EventFx::Chime
            | EventFx::Surge => {}
        }
    }
    if running {
        fx.health.clear();
        for e in &game.enemies {
            fx.health.insert(e.id, e.hp);
        }
    }
    let (mut cam, mut proj) = camera.into_inner();
    let (mut gun, mut visible) = driver.into_inner();
    if matches!(session.screen, Screen::Vault | Screen::Echo) {
        *visible = Visibility::Hidden;
        vault::camera(&session, &mut cam, &mut proj);
        return;
    }
    *visible = if title
        || film
        || memory
        || session.screen == Screen::Search
        || (session.scenic && running && game.outside())
    {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    if matches!(session.screen, Screen::Reply | Screen::Shore) {
        let n = if session.screen == Screen::Reply {
            5
        } else {
            6
        };
        cinema::frame(n, &game, session.since, &mut cam, &mut proj);
        return;
    }
    if memory {
        story::scene::camera(&session, &mut cam, &mut proj);
        return;
    }
    if film {
        *fx = Feedback::default();
        cinema::shot(&game, session.since, &mut cam, &mut proj);
        return;
    }
    let fov = if title {
        47.
    } else {
        70. + fx.dash * 9. + fx.warp * 18.
    };
    if let Projection::Perspective(p) = &mut *proj {
        p.fov = fov.to_radians();
    }
    if title {
        let yaw = 0.295 + 0.023 * (t * 0.29).sin();
        cam.translation = vec3(0., 1.42 + 0.014 * (t * 0.74).sin(), 11.);
        cam.rotation = Quat::from_euler(EulerRot::YXZ, yaw, 0.085, 0.);
        return;
    }
    let moving =
        keys.any_pressed([KeyCode::KeyA, KeyCode::KeyD, KeyCode::KeyW, KeyCode::KeyS]) && running;
    let strafe =
        keys.pressed(KeyCode::KeyD) as u8 as f32 - keys.pressed(KeyCode::KeyA) as u8 as f32;
    fx.stride += (moving as i32 as f32 - fx.stride) * (dt * 14.).min(1.);
    fx.tilt += (strafe - fx.tilt) * (dt * 10.).min(1.);
    fx.step += dt * 12. * fx.stride;
    let bob = fx.stride * (fx.step * 2.).sin();
    let kick = fx.kick;
    cam.translation = game.pos + vec3((t * 103.).sin(), (t * 82.).cos(), 0.) * fx.tremor * 0.077;
    cam.rotation = Quat::from_euler(
        EulerRot::YXZ,
        game.yaw,
        game.pitch,
        -0.021 * fx.tilt + 0.011 * fx.damage * (t * 41.).cos(),
    );
    gun.translation = GRIP
        * vec3(
            (fx.step).sin() * fx.stride * 0.013 - 0.009 * fx.tilt,
            bob * 0.009 + (t * 1.75).sin() * 0.003 - 0.037 * fx.dash,
            0.085 * kick,
        );
    gun.rotation = Quat::from_euler(
        EulerRot::XYZ,
        kick * 0.076,
        0.013 * fx.tilt,
        0.027 * fx.tilt - fx.dash * 0.21,
    );
    let local = match game.weapon {
        Weapon::Pulse => vec3(0.2115, -0.177, -0.9698),
        Weapon::Volt => vec3(0.214, -0.0814, -0.932),
        Weapon::Null => vec3(0.2255, -0.1432, -0.7583),
    };
    let anchor = cam.transform_point(gun.transform_point(local));
    for &event in &game.events {
        if let EventFx::Shot(end, alt) = event {
            if !alt && game.weapon == Weapon::Volt {
                effects::arc(&mut commands, &art, anchor, end);
                continue;
            }
            let tint = if alt {
                2
            } else if game.weapon == Weapon::Null {
                6
            } else {
                0
            };
            let dir = (end - anchor).normalize_or_zero();
            fragment(
                &mut commands,
                &art,
                tint,
                [anchor, anchor + dir * 0.088],
                0.018,
                Vec3::ZERO,
                0.055,
            );
            fragment(
                &mut commands,
                &art,
                tint,
                [anchor + dir * 0.066, end],
                0.005,
                Vec3::ZERO,
                0.064,
            );
            spray(&mut commands, &art, end, tint, if alt { 3 } else { 6 }, 2.9);
        }
    }
}

pub fn sync_entities(
    mut commands: Commands,
    mut art: ResMut<Art>,
    game: Res<Game>,
    session: Res<Session>,
    time: Res<Time>,
    mut actors: Query<(&mut Transform, Option<&Anatomy>), With<Actor>>,
) {
    let title = session.title();
    let t = if title || session.screen == Screen::Film {
        time.elapsed_secs()
    } else {
        game.time
    };
    let mut old = std::mem::take(&mut art.actors);
    if art.generation != session.generation {
        for (_, (entity, _)) in old.drain() {
            commands.entity(entity).despawn();
        }
        art.generation = session.generation;
    }
    let mut poses = Vec::new();
    if title {
        poses.push((
            HERO,
            Transform::from_xyz(0.09, 0.011 * (t * 2.).sin(), 8.72)
                .with_rotation(Quat::from_rotation_y(-0.36)),
            0,
        ));
    } else {
        for e in &game.enemies {
            let tr = Transform::from_translation(e.pos + Vec3::Y * e.bob(t))
                .with_rotation(e.pose())
                .with_scale(Vec3::splat(if e.kind == Kind::Boss { 1.75 } else { 1. }));
            poses.push((
                e.id,
                tr,
                match e.kind {
                    Kind::Wraith => 1,
                    Kind::Boss => 4,
                    Kind::Widow => 5,
                    _ => 0,
                },
            ));
        }
        for b in &game.bolts {
            poses.push((
                b.id,
                Transform::from_translation(b.pos).looking_to(b.vel, Vec3::Y),
                match b.flavor {
                    Flavor::Flux => 2,
                    Flavor::Blight => 6,
                    Flavor::Nova => 7,
                    Flavor::Return => 8,
                },
            ));
        }
        for d in &game.drops {
            poses.push((
                d.id,
                Transform::from_translation(
                    d.pos + Vec3::Y * (d.id as f32 + t * 3.7).sin() * 0.085,
                )
                .with_rotation(Quat::from_rotation_y(
                    (game.pos.x - d.pos.x).atan2(game.pos.z - d.pos.z),
                )),
                3,
            ));
        }
    }
    for (id, tf, kind) in poses {
        let existing = old.remove(&id).and_then(|(entity, old_kind)| {
            if old_kind == kind {
                Some(entity)
            } else {
                commands.entity(entity).despawn();
                None
            }
        });
        let entity = if let Some(entity) = existing {
            if let Ok((mut pose, _)) = actors.get_mut(entity) {
                *pose = tf;
            }
            entity
        } else {
            let mut root = commands.spawn((Actor(id), tf, Visibility::Inherited));
            match kind {
                0 | 1 | 4 | 5 => {
                    let i = match kind {
                        1 => 1,
                        4 => 2,
                        5 => 3,
                        _ => 0,
                    };
                    root.with_child((
                        WorldAssetRoot(art.armor[i].clone()),
                        Transform::IDENTITY,
                        Visibility::Inherited,
                    ));
                    if id != HERO {
                        root.with_child((
                            collapse::Mutation,
                            WorldAssetRoot(art.mutants[i].clone()),
                            Transform::IDENTITY,
                            Visibility::Hidden,
                        ));
                    }
                    root.insert(Anatomy(match kind {
                        1 => Kind::Wraith,
                        4 => Kind::Boss,
                        5 => Kind::Widow,
                        _ => Kind::Ice,
                    }));
                    root.insert(WorldAssetRoot(match kind {
                        1 => art.wraith.clone(),
                        4 => art.boss.clone(),
                        5 => art.widow.clone(),
                        _ => art.ice.clone(),
                    }));
                }
                2 | 6..=8 => {
                    let color = match kind {
                        6 => 7,
                        7 => 1,
                        8 => 3,
                        _ => 0,
                    };
                    let mat = art.sparks[color].clone();
                    let gem = kind == 6;
                    let core = if gem { &art.cube } else { &art.ball };
                    root.with_child((
                        Mesh3d(core.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(PI * 0.25))
                            .with_scale(Vec3::splat(if gem { 0.32 } else { 0.14 })),
                    ));
                    root.with_child((
                        Mesh3d(art.ball.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(0., 0., 0.29).with_scale(vec3(0.08, 0.08, 0.47)),
                    ));
                    if !gem {
                        for r in if kind == 7 {
                            &[0.23, 0.34][..]
                        } else {
                            &[0.22][..]
                        } {
                            root.with_child((
                                Mesh3d(art.ring.clone()),
                                MeshMaterial3d(mat.clone()),
                                Transform::from_rotation(Quat::from_rotation_x(PI * 0.5))
                                    .with_scale(Vec3::splat(*r)),
                            ));
                        }
                    }
                }
                _ => {
                    for size in [vec3(0.34, 0.11, 0.09), vec3(0.11, 0.34, 0.09)] {
                        root.with_child((
                            Mesh3d(art.cube.clone()),
                            MeshMaterial3d(art.sparks[3].clone()),
                            Transform::from_scale(size),
                        ));
                    }
                    root.with_child((
                        Mesh3d(art.ring.clone()),
                        MeshMaterial3d(art.sparks[3].clone()),
                        Transform::from_rotation(Quat::from_rotation_x(PI * 0.5))
                            .with_scale(Vec3::splat(0.26)),
                    ));
                }
            }
            root.id()
        };
        art.actors.insert(id, (entity, kind));
    }
    for (id, (entity, _)) in old {
        if game
            .events
            .iter()
            .any(|ev| matches!(ev,EventFx::Kill(n,_) if *n==id))
        {
            if let Ok((tr, Some(body))) = actors.get(entity) {
                let death = effects::Dying::new(&game, id, body.0, tr);
                commands.entity(entity).remove::<Actor>().insert(death);
            } else {
                commands.entity(entity).despawn();
            }
        } else {
            commands.entity(entity).despawn();
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Bevy injects the hierarchy, primitive and animation queries"
)]
pub fn animate(
    mut commands: Commands,
    actors: Query<(Entity, &Actor)>,
    children: Query<&Children>,
    mut parts: Query<(&Name, &mut Transform, Option<&RestPivot>)>,
    skins: Query<(&GltfMaterialName, Option<&MeshMaterial3d<Fracture>>)>,
    mut scars: ResMut<Assets<Fracture>>,
    game: Res<Game>,
    time: Res<Time>,
    session: Res<Session>,
) {
    for (entity, Actor(id)) in &actors {
        let hero = *id == HERO;
        let film = session.screen == Screen::Film;
        let t = if hero || film {
            time.elapsed_secs()
        } else {
            game.time
        };
        let foe = if hero {
            game.enemies.first()
        } else {
            game.enemies.iter().find(|e| e.id == *id)
        };
        let Some(e) = foe else {
            continue;
        };
        let rig = if hero {
            let growl = (0.5 + 0.5 * (t * 1.23).cos()).powi(7);
            e.display_rig(t, 0.28 + 0.077 * (t * 0.81).sin(), growl * 0.26)
        } else if film {
            let u = session.since / cinema::duration(game.wave);
            let attack =
                ((u - 0.53) * 6.1).clamp(0., 0.89) * (1. - ((u - 0.70) * 9.).clamp(0., 1.));
            e.display_rig(session.since, 0., attack)
        } else {
            e.rig(t)
        };
        for node in children.iter_descendants(entity) {
            let Ok((name, mut joint, rest)) = parts.get_mut(node) else {
                continue;
            };
            let name = name.as_str();
            if name == "CarapaceRotor" {
                let spin = if e.kind == Kind::Boss { 1.35 } else { 0.69 };
                joint.rotation = Quat::from_rotation_z(t * spin + e.windup * 2.1 + e.calling * 0.6);
                continue;
            }
            let Some(zone) = sim::rig::zone(name) else {
                continue;
            };
            // Store the bind position before writing the first pose. All joint
            // transforms are absolute within the Blender model.
            let bind = if let Some(p) = rest {
                p.0
            } else {
                let p = joint.translation;
                commands.entity(node).insert(RestPivot(p));
                p
            };
            let Some(pose) = rig.part(name, bind) else {
                continue;
            };
            *joint = pose;
            if !hero && !film && e.forming > 0. {
                let outward = vec3(bind.x, 0., bind.z).normalize_or_zero();
                let amount = e.forming.powi(2);
                joint.translation += outward * amount * 0.35;
                joint.rotate_local_z(bind.x.signum() * 0.28 * amount);
            }
            if !hero && !film {
                let side = bind.x.signum();
                let hit = if name == "IceEye" && e.wounds[0] > e.wounds[1] {
                    Zone::Head
                } else {
                    zone
                };
                let wound = if name == "IceEye" {
                    e.wounds[0] + e.wounds[1]
                } else {
                    e.wounds[hit as usize]
                };
                if wound == 0 {
                    continue;
                }
                let limit = if e.kind == Kind::Boss { 160. } else { 50. };
                let severity = (wound as f32 / limit).clamp(0.05, 1.7);
                let contact =
                    joint.rotation.inverse() * (e.impacts[hit as usize] - joint.translation);
                if hit == Zone::Legs && e.impacts[hit as usize].x.signum() != side
                    || (e.impacts[hit as usize] - joint.translation).length()
                        > 0.97 + 0.28 * severity
                {
                    continue;
                }
                let Ok(primitives) = children.get(node) else {
                    continue;
                };
                for child in primitives.iter() {
                    let Ok((surface, existing)) = skins.get(child) else {
                        continue;
                    };
                    if surface.0.ends_with("Breach") {
                        continue;
                    }
                    if severity > 1.2
                        && surface.0.ends_with("Porcelain")
                        && matches!(zone, Zone::Left | Zone::Right | Zone::Core)
                    {
                        commands.entity(child).insert(Visibility::Hidden);
                        continue;
                    }
                    let old = existing.and_then(|h| scars.get(&h.0));
                    if old.is_some_and(|s| s.total == wound) {
                        continue;
                    }
                    let first = old.map_or(contact.extend(1.), |s| s.data[2]);
                    let tint = if e.heavy {
                        vec3(4.8, 0.35, 0.74)
                    } else {
                        match game.weapon {
                            Weapon::Volt => vec3(1.1, 4.3, 0.23),
                            Weapon::Null => vec3(2.48, 0.15, 5.),
                            Weapon::Pulse => vec3(3.6, 0.49, 0.03),
                        }
                    };
                    let plate = Fracture {
                        data: [
                            tint.extend(0.61 + severity),
                            contact.extend(0.29 + severity * 0.65),
                            first,
                        ],
                        total: wound,
                    };
                    let mut part = commands.entity(child);
                    part.remove::<MeshMaterial3d<StandardMaterial>>()
                        .insert(MeshMaterial3d(scars.add(plate)));
                }
            }
        }
    }
}
