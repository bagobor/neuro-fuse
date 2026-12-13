mod annex;
mod exhibits;
pub mod field;
mod horizon;
mod landmarks;
mod pavilions;
pub mod stage;
pub mod traversal;
use crate::{
    Game,
    sim::{HALF, Kind, RADIUS, pillars},
};
pub use annex::{Portal, interact};
use bevy::{
    prelude::*, reflect::TypePath, render::render_resource::AsBindGroup, shader::ShaderRef,
};
use std::f32::consts::{FRAC_PI_2, PI};
#[derive(Component)]
pub struct Architecture;
#[derive(Component)]
pub(crate) struct Corruptible(pub LinearRgba);
#[derive(Component)]
pub struct Totem;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Network {
    #[uniform(0)]
    state: [Vec4; 32],
}
impl Material for Network {
    fn fragment_shader() -> ShaderRef {
        "network.wesl".into()
    }
}

#[derive(Component)]
pub struct Rain(pub f32);

pub struct Seed(pub u32);
impl Seed {
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + self.unit() * (b - a)
    }
}

#[derive(Clone, Copy)]
enum Surface {
    Carbon,
    Alloy,
    Ceramic,
    Blue,
    Ice,
    Red,
    Pink,
    Violet,
    Window,
    Ember,
}
use Surface::*;

// Merge static architecture by surface so distant pin lights cost one draw.
struct City {
    batches: [Option<Mesh>; 10],
    origin: Vec3,
    rotation: Quat,
}
impl City {
    fn new() -> Self {
        Self {
            batches: Default::default(),
            origin: Vec3::ZERO,
            rotation: Quat::IDENTITY,
        }
    }
    fn place(&mut self, p: Vec3, yaw: f32) {
        self.origin = p;
        self.rotation = Quat::from_rotation_y(yaw);
    }
    fn add(&mut self, s: Surface, p: Vec3, rot: Quat, mesh: Mesh) {
        let mesh = mesh.transformed_by(
            Transform::from_translation(self.origin + self.rotation * p)
                .with_rotation(self.rotation * rot),
        );
        let batch = &mut self.batches[s as usize];
        if let Some(b) = batch {
            b.merge(&mesh).unwrap();
        } else {
            *batch = Some(mesh);
        }
    }
    fn slab(&mut self, s: Surface, p: Vec3, size: Vec3) {
        self.add(s, p, Quat::IDENTITY, Cuboid::from_size(size).into());
    }
    fn beam(&mut self, s: Surface, a: Vec3, b: Vec3, width: f32) {
        let dir = b - a;
        self.add(
            s,
            (a + b) * 0.5,
            Quat::from_rotation_arc(Vec3::Y, dir.normalize()),
            Cuboid::new(width, dir.length() + 0.01, width).into(),
        );
    }
    fn finish(
        self,
        c: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        level: usize,
    ) {
        let mut colors = [
            (0x0e1122, 0.0),
            (0x343953, 0.0),
            (0x697284, 0.0),
            (0x008dff, 2.6),
            (0x58faff, 5.5),
            (0xff1237, 5.2),
            (0xff1279, 2.8),
            (0x753aff, 1.7),
            (0x29a9ff, 0.62),
            (0xff2949, 0.78),
        ];
        if level == 2 {
            for (slot, hex) in [
                0x00ffb3, 0x85ffc1, 0xff9c14, 0xffbd36, 0x02a977, 0x08ad90, 0xffb720,
            ]
            .into_iter()
            .enumerate()
            {
                colors[slot + 3].0 = hex;
            }
        } else if level == 3 {
            for (slot, hex) in [
                0xff1c00, 0xff7a17, 0xff114b, 0xff3308, 0x962cff, 0xa72818, 0xff0f32,
            ]
            .into_iter()
            .enumerate()
            {
                colors[slot + 3].0 = hex;
            }
        }
        for (batch, (hex, strength)) in self.batches.into_iter().zip(colors) {
            let Some(m) = batch else { continue };
            let color = Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
            let mat = materials.add(StandardMaterial {
                base_color: color,
                metallic: 0.58,
                perceptual_roughness: 0.34,
                emissive: color.to_linear() * strength,
                ..default()
            });
            let mut entity = c.spawn((Architecture, Mesh3d(meshes.add(m)), MeshMaterial3d(mat)));
            if strength > 0. {
                entity.insert(Corruptible(color.to_linear() * strength));
            }
        }
    }
}
fn skyline(city: &mut City, rng: &mut Seed, level: usize) {
    for side in 0..4 {
        city.place(Vec3::ZERO, side as f32 * FRAC_PI_2);
        for tier in 0..if level == 1 { 3 } else { 0 } {
            let dist = 25. + tier as f32 * 14.;
            for i in -9..=9 {
                let x = i as f32 * (dist / 8.) + rng.range(-0.9, 0.9);
                if (side == 0 && x.abs() < dist * 0.35)
                    || (side % 2 == 1 && x.abs() < 20. && dist < 45.)
                {
                    continue;
                }
                let z = -dist - rng.range(-1., 4.);
                let h = rng.range(5., 23.) + tier as f32 * 6.;
                let w = rng.range(2.1, 5.4);
                let color = match (i + side * 4 + tier * 8 + 18) % 6 {
                    0 => Violet,
                    1 => Ember,
                    2 => Pink,
                    _ => Window,
                };
                city.slab(Carbon, vec3(x, h * 0.5 - 3., z), vec3(w, h + 6., 3.6));
                city.slab(
                    Alloy,
                    vec3(x - w * 0.25, h * 0.64, z + 1.82),
                    vec3(w * 0.26, h * 0.78, 0.31),
                );
                city.slab(Carbon, vec3(x, h, z), vec3(w * 0.7, 1.3, 2.));
                let needle = rng.range(0.5, 4.);
                city.slab(
                    Alloy,
                    vec3(x, h + needle * 0.5, z),
                    vec3(0.085, needle, 0.085),
                );
                city.slab(Red, vec3(x, h + needle, z), Vec3::splat(0.10));
                city.slab(
                    color,
                    vec3(x + w * 0.397, h * 0.65, z + 1.82),
                    vec3(0.071, h * 0.69, 0.04),
                );
                for _ in 0..22 {
                    let row = rng.range(0., h * 2.).floor() * 0.5;
                    let col = rng.range(0., 4.).floor() * 0.16;
                    city.slab(
                        color,
                        vec3(x + w * (col - 0.13), row, z + 1.84),
                        vec3(w * 0.118, 0.077, 0.04),
                    );
                }
            }
        }
        // Retaining wall, recessed lights, ribs and an elevated cable harness.
        for n in -6..6 {
            let x = n as f32 * 3. + 1.5;
            if level == 1 && side % 2 == 1 && x.abs() < 3. {
                continue;
            }
            let z = -HALF;
            let color = if side == 0 { Red } else { Blue };
            city.slab(Carbon, vec3(x, 0.47, z - 0.31), vec3(2.96, 1.14, 0.62));
            city.slab(Alloy, vec3(x, 0.92, z - 0.24), vec3(2.95, 0.14, 0.63));
            city.slab(color, vec3(x, 0.78, z + 0.01), vec3(2.53, 0.035, 0.046));
            for a in 0..7 {
                city.beam(
                    Alloy,
                    vec3(x - 1.1 + a as f32 * 0.105, 0.25, z),
                    vec3(x - 0.98 + a as f32 * 0.105, 0.55, z),
                    0.06,
                );
            }
            if (side == 0 && x.abs() < 9.)
                || (side % 2 == 1 && x.abs() < if level == 1 { 19. } else { 6. })
            {
                continue;
            }
            let height = rng.range(1.8, 6.8);
            for _ in 0..5 {
                let root = vec3(x + rng.range(-1.5, 1.5), -0.65, z - rng.range(1.5, 3.3));
                let top = root
                    + vec3(
                        rng.range(-1.9, 1.9),
                        rng.range(1.5, height + 1.8),
                        rng.range(-0.8, 0.5),
                    );
                let rot = Quat::from_rotation_arc(Vec3::Y, (top - root).normalize());
                let r = rng.range(0.44, 1.42);
                city.add(
                    Alloy,
                    (root + top) * 0.5,
                    rot,
                    Cone::new(r, top.distance(root))
                        .mesh()
                        .resolution(5)
                        .build(),
                );
                city.beam(
                    if rng.unit() < 0.45 { color } else { Violet },
                    root + rot * Vec3::X * r,
                    top,
                    0.015,
                );
            }
        }
        for i in 0..if level == 1 { 3 } else { 0 } {
            let mut last = vec3(-30., 24., -19.);
            for j in 0..=50 {
                let u = j as f32 / 50.;
                let point = vec3(
                    -30. + 60. * u,
                    24. - (PI * u).sin() * (8. + i as f32 * 0.72),
                    -19. - i as f32 * 0.6,
                );
                if j != 0 {
                    city.beam(Carbon, last, point, 0.06 + i as f32 * 0.036);
                }
                last = point;
            }
        }
    }
}

fn pillar(city: &mut City, x: f32, z: f32, seed: usize) {
    let base = vec3(x, 0., z);
    city.place(base, 0.);
    city.slab(Carbon, vec3(0., 8., 0.), vec3(2.67, 16., 2.67));
    for side in 0..4 {
        city.place(base, side as f32 * FRAC_PI_2);
        let f = RADIUS;
        city.slab(Alloy, vec3(0., 0.12, f - 0.07), vec3(2.91, 0.24, 0.21));
        city.slab(Blue, vec3(0., 0.27, f - 0.04), vec3(2.58, 0.044, 0.1));
        for sign in [-1., 1.] {
            city.slab(
                Alloy,
                vec3(sign * 1.19, 8., f - 0.13),
                vec3(0.37, 16., 0.22),
            );
            city.slab(
                Ice,
                vec3(sign * 1.04, 4., f - 0.015),
                vec3(0.037, 7., 0.062),
            );
            city.slab(
                Blue,
                vec3(sign * 1.23, 8.3, f - 0.01),
                vec3(0.082, 14., 0.05),
            );
            for i in 0..9 {
                let y = i as f32 * 1.82 + 0.45;
                city.slab(
                    Alloy,
                    vec3(sign * 0.82, y + 0.72, f - 0.12),
                    vec3(0.24, 1.4, 0.19),
                );
                city.slab(
                    Carbon,
                    vec3(sign * 1.22, y, f - 0.03),
                    vec3(0.43, 0.17, 0.15),
                );
            }
        }
        for i in 0..4 {
            let y = 0.59 + i as f32 * 3.13;
            city.slab(Alloy, vec3(0., y, f - 0.1), vec3(1.9, 0.33, 0.15));
            for j in 0..13 {
                let material = if (j + seed + side).is_multiple_of(6) {
                    Blue
                } else {
                    Carbon
                };
                city.slab(
                    material,
                    vec3((j as f32 - 6.) * 0.124, y, f - 0.014),
                    vec3(0.069, 0.19, 0.03),
                );
            }
            for j in 0..12 {
                let pos = vec3(0., y + 0.27 + j as f32 * 0.18, f - 0.084);
                city.slab(Alloy, pos, vec3(1.18, 0.147, 0.12));
                city.slab(
                    if j % 4 == 0 { Ice } else { Window },
                    pos + vec3(-0.46, 0., 0.067),
                    vec3(0.12, 0.04, 0.02),
                );
                city.slab(Carbon, pos + vec3(0.14, 0., 0.067), vec3(0.72, 0.07, 0.02));
            }
        }
        city.slab(Ceramic, vec3(0., 3.15, f - 0.03), vec3(1.27, 0.31, 0.08));
        for j in 0..5 {
            let x = j as f32 * 0.17 - 0.42;
            city.beam(
                Carbon,
                vec3(x, 3.025, f + 0.014),
                vec3(x + 0.15, 3.275, f + 0.014),
                0.087,
            );
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Bevy injects one parameter per world resource"
)]
pub fn setup(
    mut commands: Commands,
    game: Res<Game>,
    mut previous: Local<(usize, u32)>,
    old: Query<Entity, With<Architecture>>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut network: ResMut<Assets<Network>>,
    mut skies: ResMut<Assets<field::Firmament>>,
) {
    let level = game.wave;
    let key = (game.circuit.chapter, game.circuit.variant);
    if *previous == key {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    *previous = key;
    let shader = network.add(Network {
        state: [Vec4::ZERO; 32],
    });
    if game.outside() {
        field::build(
            &mut commands,
            &mut meshes,
            &mut mats,
            &server,
            level,
            shader,
            &mut skies,
        );
        return;
    }
    let mut sky = Mesh::from(Cuboid::from_length(260.));
    sky.invert_winding().unwrap();
    commands.spawn((
        Architecture,
        Mesh3d(meshes.add(sky)),
        MeshMaterial3d(shader.clone()),
    ));
    traversal::build(&mut commands, &mut meshes, &mut mats, level, shader.clone());
    if level != 3 {
        commands.spawn((
            Architecture,
            Mesh3d(
                meshes.add(
                    Plane3d::default()
                        .mesh()
                        .size(HALF * 2. + 0.1, HALF * 2. + 0.1),
                ),
            ),
            MeshMaterial3d(shader),
        ));
    }
    let mut city = City::new();
    let mut seed = Seed(39778386);
    skyline(&mut city, &mut seed, level);
    if level > 1 {
        let name = if level == 2 {
            "reactor.glb"
        } else {
            "godhead.glb"
        };
        commands.spawn((
            Architecture,
            Totem,
            WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset(name))),
            Transform::from_xyz(0., 9., -25.),
        ));
        if level == 2 {
            vault(&mut city);
        } else {
            inferno(&mut city, &mut seed);
        }
    }
    for (index, (x, z)) in pillars(level).iter().copied().enumerate() {
        match level {
            1 => pillar(&mut city, x, z, index),
            2 => coil(&mut city, x, z),
            _ => obelisk(&mut city, x, z),
        }
        let glow = match level {
            2 => Color::srgb(0.04, 1., 0.57),
            3 => Color::srgb(1., 0.18, 0.036),
            _ => Color::srgb(0.04, 0.64, 1.),
        };
        commands.spawn((
            Architecture,
            PointLight {
                color: glow,
                intensity: 12300.,
                range: 10.,
                radius: 1.8,
                ..default()
            },
            Transform::from_xyz(x - 2.0 * x.signum(), 3.2, z),
        ));
    }
    annex::build(
        &mut city,
        &mut commands,
        &mut meshes,
        &mut mats,
        &server,
        &game.circuit,
    );
    stage::build(&mut commands, &mut meshes, &mut mats, level);
    city.finish(&mut commands, &mut meshes, &mut mats, level);
    for (dir, color, power) in [
        (vec3(0.6, 0.9, 0.25), Color::srgb(0.48, 0.67, 1.), 2700.),
        (vec3(-0.35, 0.39, -1.), Color::srgb(1., 0.06, 0.2), 6800.),
    ] {
        let color = if level == 2 && power > 4000. {
            Color::srgb(0.12, 1., 0.53)
        } else {
            color
        };
        commands.spawn((
            Architecture,
            DirectionalLight {
                color,
                illuminance: power,
                ..default()
            },
            Transform::from_translation(dir).looking_at(Vec3::ZERO, Vec3::Y),
        ));
    }
    // Suspended data fragments drift at three depths.
    for k in 0..5 {
        let mut layer = City::new();
        for i in 0..160 {
            let p = vec3(
                seed.range(-21., 21.),
                seed.range(-6., 31.),
                seed.range(-22., 22.),
            );
            let s = if i % 4 == 0 { Ember } else { Window };
            let size = seed.range(0.008, 0.026);
            layer.slab(s, p, vec3(size, size * seed.range(1., 6.), size));
        }
        for m in layer.batches.into_iter().flatten() {
            let glow = if level == 2 {
                LinearRgba::rgb(0.07, 1.4, 0.4)
            } else if level == 3 {
                LinearRgba::rgb(3., 0.26, 0.014)
            } else if k % 3 == 1 {
                LinearRgba::rgb(2., 0.014, 0.07)
            } else {
                LinearRgba::rgb(0.012, 0.8, 1.3)
            };
            commands.spawn((
                Architecture,
                Rain(0.75 + k as f32 * 0.53),
                Mesh3d(meshes.add(m)),
                MeshMaterial3d(mats.add(StandardMaterial {
                    emissive: glow,
                    ..default()
                })),
            ));
        }
    }
}
pub fn rain(clock: Res<Time>, mut query: Query<(&Rain, &mut Transform)>) {
    for (r, mut tf) in &mut query {
        tf.translation.y = 4. - (clock.elapsed_secs() * r.0) % 21.;
    }
}

// The floor shader uses the same columns and actor positions as collision.
pub fn shadows(
    session: Res<crate::Session>,
    game: Res<Game>,
    mut materials: ResMut<Assets<Network>>,
) {
    let mut state = [Vec4::ZERO; 32];
    if matches!(
        session.screen,
        crate::Screen::Running | crate::Screen::Pause
    ) {
        state[31] = vec4(game.neural.blend, game.time, game.pos.x, game.pos.z);
    }
    state[12].x = game.wave as f32;
    state[12].y = game.mission.sweep;
    state[12].z = if game.circuit.complete() { 1. } else { 0. };
    state[12].w = if game.mission.shield { 1. } else { 0. };
    if game.outside() {
        state[0].w = 1.;
        let n = &game.region().nodes[game.region().nearest(game.pos.xz())];
        state[1] = vec4(n.p.x, n.p.y, n.r, 0.);
    } else {
        for (i, &(x, z)) in pillars(game.wave).iter().enumerate() {
            state[i] = vec4(x, z, 1., 0.);
        }
    }
    for (i, e) in game.enemies.iter().take(6).enumerate() {
        if session.title() {
            break;
        }
        let scale = if e.kind == Kind::Boss { 1.75 } else { 1. };
        let flyer = e.kind == Kind::Wraith;
        let spider = e.kind == Kind::Widow;
        let lift = e.bob(game.time);
        let alpha = (1. - e.forming)
            * if flyer {
                0.25
            } else {
                0.96 / (1. + lift * 3.6)
            };
        let radius = if flyer {
            0.62
        } else if spider {
            1.8
        } else {
            1.52 / (scale * scale)
        };
        state[6 + i] = vec4(e.pos.x, e.pos.z, alpha, radius);
        let code = match e.kind {
            Kind::Ice => 1.,
            Kind::Widow => 2.,
            Kind::Wraith => 3.,
            Kind::Boss => 4.,
        };
        state[25 + i] = vec4(e.center().y + lift, code, e.flash, e.windup);
        if flyer {
            continue;
        }
        let rig = e.rig(game.time);
        // Foot contacts are separate from the much softer body shadow. The
        // ankle-to-toe offset rotates with the final segment of the limb.
        let feet = |rear: bool| {
            let point = |side: f32| {
                let positive = side > 0.;
                let (part, bind, toe) = if spider && rear {
                    (
                        if positive {
                            "IceTipRearL"
                        } else {
                            "IceTipRearR"
                        },
                        vec3(side * 1.024, 0.428, -0.674),
                        vec3(side * 0.834, 0., -0.952),
                    )
                } else if spider {
                    (
                        if positive {
                            "IceTipFrontL"
                        } else {
                            "IceTipFrontR"
                        },
                        vec3(side * 0.968, 0.42, 0.63),
                        vec3(side * 0.905, 0., 0.918),
                    )
                } else {
                    (
                        if positive { "IceFootL" } else { "IceFootR" },
                        vec3(side * 0.321, 0.164, -0.039),
                        vec3(side * 0.321, 0., 0.094),
                    )
                };
                let local = rig.part(part, bind).unwrap().transform_point(toe - bind);
                (e.pos + e.pose() * (local * scale)).xz()
            };
            let (l, r) = (point(1.), point(-1.));
            vec4(l.x, l.y, r.x, r.y)
        };
        state[13 + i] = feet(false);
        if spider {
            state[19 + i] = feet(true);
        }
    }
    for (_, mat) in materials.iter_mut() {
        mat.state = state;
    }
}

pub fn landmarks(
    time: Res<Time>,
    parts: Query<Entity, With<Totem>>,
    children: Query<&Children>,
    mut transforms: Query<(&Name, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for root in &parts {
        for child in children.iter_descendants(root) {
            let Ok((name, mut tf)) = transforms.get_mut(child) else {
                continue;
            };
            tf.rotation = match name.as_str() {
                "GodJaw" => Quat::from_rotation_x(0.13 + 0.12 * (t * 1.7).sin()),
                "GodHalo" => Quat::from_rotation_z(0.084 * (t * 0.84).sin()),
                "CacheRotor" => Quat::from_rotation_z(0.16 * t),
                "CacheTurbine" => Quat::from_rotation_z(-0.35 * t),
                "CacheVortex" => Quat::from_rotation_z(0.91 * t),
                _ => continue,
            };
        }
    }
}

fn coil(city: &mut City, x: f32, z: f32) {
    city.place(vec3(x, 0., z), 0.);
    city.add(
        Carbon,
        vec3(0., 8., 0.),
        Quat::IDENTITY,
        Cylinder::new(1.41, 16.).mesh().resolution(12).build(),
    );
    for i in 0..18 {
        let y = 0.24 + i as f32 * 0.9;
        let tint = if i % 5 == 0 { Red } else { Blue };
        city.add(
            tint,
            vec3(0., y, 0.),
            Quat::IDENTITY,
            Cylinder::new(1.43, 0.14).mesh().resolution(12).build(),
        );
        city.add(
            Alloy,
            vec3(0., y + 0.25, 0.),
            Quat::IDENTITY,
            Cylinder::new(1.45, 0.31).mesh().resolution(12).build(),
        );
    }
    for i in 0..8 {
        city.place(vec3(x, 0., z), i as f32 * PI / 4.);
        city.slab(Alloy, vec3(0., 8., 1.41), vec3(0.31, 16., 0.1));
        city.slab(
            if i % 2 == 0 { Ice } else { Violet },
            vec3(0., 8., 1.468),
            vec3(0.069, 15.6, 0.029),
        );
    }
}
fn vault(city: &mut City) {
    city.place(Vec3::ZERO, 0.);
    city.slab(Carbon, vec3(0., 18.2, 0.), vec3(60., 1., 60.));
    for s in 0..4 {
        city.place(Vec3::ZERO, FRAC_PI_2 * s as f32);
        for i in -5..=5 {
            let x = i as f32 * 4.;
            if s == 0 && x.abs() < 11. {
                continue;
            }
            city.slab(Carbon, vec3(x, 9., -22.), vec3(4., 18., 4.));
            city.slab(Alloy, vec3(x, 9., -19.7), vec3(0.8, 18., 0.65));
            city.beam(Alloy, vec3(x, 7., -19.6), vec3(x, 17.8, -9.), 0.85);
            city.beam(Blue, vec3(x, 6.7, -19.2), vec3(x, 17.7, -8.4), 0.09);
            for j in 0..4 {
                let y = 2.6 + j as f32 * 4.;
                city.slab(Alloy, vec3(x, y, -19.5), vec3(4., 0.6, 0.64));
                city.slab(
                    if j == 1 { Red } else { Blue },
                    vec3(x + 0.8, y, -19.14),
                    vec3(1.43, 0.13, 0.09),
                );
                city.slab(
                    Ceramic,
                    vec3(x + 1.4, y + 1.89, -19.77),
                    vec3(1.03, 2.87, 0.48),
                );
            }
        }
        if s == 0 || s == 2 {
            for i in 0..6 {
                city.slab(
                    Alloy,
                    vec3(i as f32 * 0.74 + 1.6, 16.5, 0.),
                    vec3(0.57, 0.49, 44.),
                );
                city.slab(
                    if i % 3 == 1 { Red } else { Blue },
                    vec3(i as f32 * 0.74 + 1.6, 16.22, 0.),
                    vec3(0.14, 0.06, 44.),
                );
            }
        }
    }
}
fn obelisk(city: &mut City, x: f32, z: f32) {
    for k in 0..4 {
        city.place(vec3(x, 0., z), k as f32 * FRAC_PI_2);
        city.slab(Carbon, vec3(0., 6., 1.2), vec3(2.76, 12., 0.37));
        city.beam(Red, vec3(1.32, 0., 1.37), vec3(1.32, 10., 1.37), 0.067);
        for j in 0..9 {
            let y = j as f32 * 1.25;
            for d in [-1., 1.] {
                city.beam(
                    Alloy,
                    vec3(0., y, 1.35),
                    vec3(1.17 * d, y + 0.9, 1.35),
                    0.12,
                );
                city.beam(
                    if j % 3 == 0 { Ice } else { Ember },
                    vec3(0., y + 0.24, 1.41),
                    vec3(0.74 * d, y + 0.83, 1.41),
                    0.053,
                );
            }
        }
    }
    city.add(
        Carbon,
        vec3(0., 14., 0.),
        Quat::from_rotation_y(PI / 4.),
        Cone::new(1.99, 4.).mesh().resolution(4).build(),
    );
}

fn inferno(city: &mut City, seed: &mut Seed) {
    for s in 0..4 {
        city.place(Vec3::ZERO, s as f32 * FRAC_PI_2);
        for i in -10..=10 {
            let x = i as f32 * 3.6;
            if (s == 0 && x.abs() < 13.) || (s % 2 == 1 && x.abs() < 16.) {
                continue;
            }
            let p = vec3(x, -5., -seed.range(22., 29.));
            let top = p + vec3(
                seed.range(-6., 6.),
                seed.range(11., 36.),
                seed.range(-5., 2.),
            );
            let r = seed.range(1.4, 4.);
            let q = Quat::from_rotation_arc(Vec3::Y, (top - p).normalize());
            city.add(
                Carbon,
                (p + top) * 0.5,
                q,
                Cone::new(r, p.distance(top)).mesh().resolution(5).build(),
            );
            city.beam(Red, p + q * Vec3::X * r, top, 0.084);
        }
        for _ in 0..110 {
            let p = vec3(
                seed.range(-30., 30.),
                seed.range(0., 32.),
                -seed.range(20., 39.),
            );
            if s % 2 == 1 && p.x.abs() < 10. {
                continue;
            }
            let scale = seed.range(0.09, 0.78);
            city.add(
                if seed.unit() < 0.86 { Carbon } else { Ice },
                p,
                Quat::from_euler(EulerRot::XYZ, seed.unit(), seed.unit(), seed.unit()),
                Cuboid::new(scale, scale * 1.37, scale).into(),
            );
        }
    }
}
