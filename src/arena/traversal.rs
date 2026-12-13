//! Grapple routes and the breakaway court use the same positions as player contact.
use super::{Architecture, Network};
use crate::{
    Game, Screen, Session,
    sim::{Status, traversal::*},
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Component)]
pub enum Device {
    Pad(usize),
    Beacon(usize),
    Cache,
    Cable,
    Signal(f32),
    Tile(usize),
    Warning(usize),
    Well(usize),
    Tide,
    Crest(f32),
    Wake(usize),
}

fn neon(mats: &mut Assets<StandardMaterial>, rgb: Vec3) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(rgb.x, rgb.y, rgb.z),
        ..default()
    })
}

// Render a complete array of strips with one draw. The local X axis follows each segment.
fn strips(parts: impl IntoIterator<Item = (Vec3, Vec3, f32)>) -> Mesh {
    parts
        .into_iter()
        .map(|(a, b, w)| {
            let delta = b - a;
            let t = Transform::from_translation((a + b) * 0.5)
                .with_rotation(Quat::from_rotation_arc(Vec3::X, delta.normalize()));
            Mesh::from(Cuboid::new(delta.length(), w, w)).transformed_by(t)
        })
        .reduce(|mut a, b| {
            a.merge(&b).unwrap();
            a
        })
        .unwrap()
}

fn rim(count: usize, r: f32, y: f32, w: f32, span: f32) -> Mesh {
    strips((0..count).map(|i| {
        let point = |d: f32| {
            let a = (i as f32 + d) * TAU / count as f32;
            vec3(r * a.sin(), y, r * a.cos())
        };
        (point(-span * 0.5), point(span * 0.5), w)
    }))
}

fn bracket() -> Mesh {
    strips((0..4).flat_map(|i| {
        let rev = Quat::from_rotation_z(i as f32 * PI * 0.5);
        [-1., 1.].map(|s| {
            (
                rev * vec3(0., 0.53, 0.),
                rev * vec3(0.196 * s, 0.334, 0.),
                0.046,
            )
        })
    }))
}

fn halo_lines() -> Mesh {
    let mut parts = Vec::new();
    for i in 0..16 {
        let rot = Quat::from_rotation_y(i as f32 * TAU / 16.);
        let r = if i % 2 == 0 { 1.84 } else { 1.65 };
        parts.push((rot * vec3(0., 0.018, 1.48), rot * vec3(0., 0.018, r), 0.035));
        parts.push((
            rot * vec3(-0.15, -0.19, 2.13),
            rot * vec3(0.15, -0.19, 2.13),
            0.047,
        ));
    }
    strips(parts)
}

fn rope() -> Mesh {
    strips((0..2).flat_map(|s| {
        (0..64).map(move |j| {
            let p = |i: usize| {
                let u = i as f32 / 64.;
                let a = u * TAU * 6. + PI * s as f32;
                vec3(a.cos() * 0.016, a.sin() * 0.016, u - 0.5)
            };
            (p(j), p(j + 1), 0.0056)
        })
    }))
}

pub(super) fn build(
    c: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    level: usize,
    network: Handle<Network>,
) {
    let carbon = mats.add(StandardMaterial {
        base_color: Color::srgb(0.052, 0.081, 0.145),
        metallic: 0.62,
        perceptual_roughness: 0.26,
        ..default()
    });
    let titanium = mats.add(StandardMaterial {
        base_color: Color::srgb(0.26, 0.35, 0.47),
        metallic: 0.79,
        perceptual_roughness: 0.29,
        ..default()
    });
    let cyan = neon(mats, vec3(0.014, 3.64, 5.5));
    let white = neon(mats, vec3(2.13, 4.73, 5.22));
    let pink = neon(mats, vec3(3.85, 0.071, 5.34));
    let gold = neon(mats, vec3(6.24, 2.39, 0.04));
    let edge = meshes.add(rim(32, 2.13, -0.036, 0.047, 0.97));
    let under = meshes.add(rim(16, 1.58, -0.39, 0.089, 0.62));
    let stamp = meshes.add(halo_lines());
    let casing = meshes.add(rim(16, 1.922, -0.233, 0.305, 0.846));
    let top = meshes.add(
        Cylinder::new(PAD_RADIUS, 0.182)
            .mesh()
            .resolution(32)
            .build(),
    );
    let bottom = meshes.add(Cylinder::new(1.713, 0.246).mesh().resolution(16).build());
    let ring = meshes.add(Torus::new(0.995, 1.005));
    let diamond = meshes.add(bracket());
    let prism = meshes.add(Sphere::new(1.).mesh().ico(0).unwrap());
    let small = meshes.add(Cuboid::default());
    for (i, p) in landings(level).into_iter().enumerate() {
        let color = if i >= ROUTE { &pink } else { &cyan };
        if !(level == 2 && i == 0) {
            c.spawn((
                Architecture,
                Device::Pad(i),
                Transform::from_translation(p),
                Visibility::Inherited,
            ))
            .with_children(|parent| {
                for (shape, material, y) in [
                    (&top, &carbon, -0.094),
                    (&bottom, &carbon, -0.277),
                    (&casing, &titanium, 0.),
                    (&under, color, 0.),
                    (&edge, color, 0.),
                    (&stamp, color, 0.),
                ] {
                    parent.spawn((
                        Mesh3d(shape.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::from_xyz(0., y, 0.),
                    ));
                }
                for radius in [0.73, 1.38, 1.94] {
                    parent.spawn((
                        Mesh3d(ring.clone()),
                        MeshMaterial3d(color.clone()),
                        Transform::from_xyz(0., 0.012, 0.).with_scale(vec3(radius, 1.8, radius)),
                    ));
                }
            });
        }
        c.spawn((
            Architecture,
            Device::Beacon(i),
            Mesh3d(diamond.clone()),
            MeshMaterial3d(color.clone()),
            Transform::from_translation(anchor(p)),
        ))
        .with_children(|parent| {
            for s in [-1., 1.] {
                parent.spawn((
                    Mesh3d(small.clone()),
                    MeshMaterial3d(white.clone()),
                    Transform::from_xyz(0.079 * s, 0.034, 0.015)
                        .with_rotation(Quat::from_rotation_z(s * PI * 0.25))
                        .with_scale(vec3(0.226, 0.051, 0.05)),
                ));
            }
            parent.spawn((
                Mesh3d(small.clone()),
                MeshMaterial3d(color.clone()),
                Transform::from_xyz(0., -0.069, 0.018).with_scale(vec3(0.048, 0.251, 0.047)),
            ));
        });
    }
    c.spawn((
        Architecture,
        Device::Cache,
        Mesh3d(prism.clone()),
        MeshMaterial3d(gold),
        Transform::from_translation(anchor(landings(level)[CACHE])),
    ))
    .with_children(|parent| {
        for i in 0..2 {
            parent.spawn((
                Mesh3d(ring.clone()),
                MeshMaterial3d(pink.clone()),
                Transform::from_rotation(Quat::from_euler(
                    EulerRot::XZY,
                    0.44,
                    1.23 * i as f32,
                    0.407,
                ))
                .with_scale(vec3(1.95, 3.2, 1.95)),
            ));
        }
    });
    c.spawn((
        Architecture,
        Device::Cable,
        Mesh3d(meshes.add(rope())),
        MeshMaterial3d(cyan.clone()),
        Visibility::Hidden,
    ))
    .with_child((
        Mesh3d(small.clone()),
        MeshMaterial3d(white.clone()),
        Transform::from_scale(vec3(0.007, 0.007, 1.)),
    ));
    for i in 0..5 {
        c.spawn((
            Architecture,
            Device::Signal(i as f32 / 5.),
            Mesh3d(prism.clone()),
            MeshMaterial3d(white.clone()),
            Visibility::Hidden,
        ));
    }
    if level == 3 {
        deck(c, meshes, mats, network, carbon);
    }
}

fn deck(
    c: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    network: Handle<Network>,
    carbon: Handle<StandardMaterial>,
) {
    let alarm = neon(mats, vec3(5.46, 0.025, 0.119));
    let amber = neon(mats, vec3(5.8, 1.38, 0.028));
    let arc = neon(mats, vec3(1.59, 0.038, 2.81));
    let spark = neon(mats, vec3(5.61, 0.84, 0.13));
    let fire = mats.add(StandardMaterial {
        base_color: Color::srgb(0.45, 0.005, 0.02),
        emissive: LinearRgba::rgb(1.14, 0.006, 0.023),
        ..default()
    });
    let veil = mats.add(StandardMaterial {
        base_color: Color::srgba(0.72, 0.006, 0.06, 0.34),
        emissive: LinearRgba::rgb(1.67, 0.013, 0.06),
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    let square = meshes.add(Plane3d::default().mesh().size(TILE, TILE));
    let shell = meshes.add(Cuboid::new(TILE - 0.03, 0.561, TILE - 0.03));
    let mut perimeter = Vec::new();
    let mut hatches = Vec::new();
    for side in 0..4 {
        let rot = Quat::from_rotation_y(PI * 0.5 * side as f32);
        perimeter.push((
            rot * vec3(-2.94, 0., 2.94),
            rot * vec3(2.94, 0., 2.94),
            0.073,
        ));
        for i in 0..13 {
            let x = -2.66 + i as f32 * 0.425;
            hatches.push((
                rot * vec3(x, 0., 2.78),
                rot * vec3(x + 0.239, 0., 2.47),
                0.104,
            ));
        }
        perimeter.push((
            rot * vec3(0.18, 0., 0.18),
            rot * vec3(1.92, 0., 1.92),
            0.123,
        ));
    }
    let frame = meshes.add(strips(perimeter));
    let stripe = meshes.add(strips(hatches));
    let ribs = meshes.add(strips((0..19).map(|j| {
        let x = -2.76 + j as f32 * 0.306;
        (vec3(x, 0., -2.993), vec3(x, 0., 2.993), 0.037)
    })));
    for i in 0..36 {
        let p = tile_center(i);
        let at = |y| Transform::from_xyz(p.x, y, p.y);
        c.spawn((
            Architecture,
            Device::Tile(i),
            Mesh3d(square.clone()),
            MeshMaterial3d(network.clone()),
            at(0.),
        ))
        .with_child((
            Mesh3d(shell.clone()),
            MeshMaterial3d(carbon.clone()),
            Transform::from_xyz(0., -0.291, 0.),
        ));
        if let Some(group) = fault(i) {
            c.spawn((
                Architecture,
                Device::Warning(group),
                Mesh3d(frame.clone()),
                MeshMaterial3d(alarm.clone()),
                at(0.069),
                Visibility::Hidden,
            ))
            .with_child((Mesh3d(stripe.clone()), MeshMaterial3d(amber.clone())));
            c.spawn((
                Architecture,
                Device::Well(i),
                Mesh3d(square.clone()),
                MeshMaterial3d(fire.clone()),
                at(-2.69),
                Visibility::Hidden,
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(ribs.clone()),
                    MeshMaterial3d(arc.clone()),
                    Transform::from_xyz(0., 0.036, 0.),
                ));
                parent.spawn((
                    Mesh3d(ribs.clone()),
                    MeshMaterial3d(amber.clone()),
                    Transform::from_xyz(0., 0.042, 0.)
                        .with_rotation(Quat::from_rotation_y(PI * 0.5)),
                ));
            });
        }
    }
    // The hazard is a moving horizontal sheet. Its rim glows during the warning.
    let lattice = meshes.add(strips((0..33).flat_map(|k| {
        let q = -17.6 + 1.1 * k as f32;
        [
            (vec3(-17.94, 0.017, q), vec3(17.94, 0.017, q), 0.014),
            (vec3(q, 0.016, -17.94), vec3(q, 0.016, 17.94), 0.014),
        ]
    })));
    c.spawn((
        Architecture,
        Device::Tide,
        Mesh3d(square),
        MeshMaterial3d(veil),
        Visibility::Hidden,
        Transform::from_scale(vec3(6., 1., 6.)),
    ))
    .with_child((
        Mesh3d(lattice),
        MeshMaterial3d(alarm.clone()),
        Transform::from_scale(vec3(1. / 6., 1., 1. / 6.)),
    ));
    let wave = meshes.add(Torus::new(0.996, 1.004));
    for i in 0..3 {
        c.spawn((
            Architecture,
            Device::Crest(i as f32 / 3.),
            Mesh3d(wave.clone()),
            MeshMaterial3d(if i == 0 { spark.clone() } else { alarm.clone() }),
            Visibility::Hidden,
        ));
    }
    // Enemy silhouettes retain a contact point when the floor beneath them drops.
    let wake = meshes.add(rim(12, 1., 0., 0.057, 0.71));
    for i in 0..5 {
        c.spawn((
            Architecture,
            Device::Wake(i),
            Mesh3d(wake.clone()),
            MeshMaterial3d(arc.clone()),
            Visibility::Hidden,
        ));
    }
}

pub fn update(
    g: Res<Game>,
    s: Res<Session>,
    mut objects: Query<(&Device, &mut Transform, &mut Visibility)>,
) {
    let now = g.time;
    let pads = landings(g.wave);
    let show_routes = g.status == Status::Playing && !s.title() && s.screen != Screen::Film;
    let locked = g.grapple_target();
    let live = g.traversal.hook;
    let hand =
        g.pos + Quat::from_euler(EulerRot::YXZ, g.yaw, g.pitch, 0.) * vec3(-0.183, -0.129, -0.312);
    let current = g.current();
    for (kind, mut tr, mut vis) in &mut objects {
        let show = match *kind {
            Device::Pad(i) => {
                let p = pads[i];
                let crossing = g.pos.xz().distance_squared(p.xz()) < 2.44 * 2.44
                    && (g.pos.y - p.y + 0.19).abs() < 0.29;
                if i >= ROUTE {
                    tr.scale = Vec3::splat(g.neural.blend.clamp(0.01, 1.));
                }
                show_routes && !crossing && (i < ROUTE || g.neural.active)
            }
            Device::Beacon(i) => {
                let p = anchor(pads[i]);
                let d = g.pos - p;
                tr.rotation = Quat::from_rotation_y(d.x.atan2(d.z));
                tr.translation.y = p.y + 0.055 * (now * 3.47 + i as f32).sin();
                let selected = live == Some(p) || locked == Some(p);
                tr.scale = Vec3::splat(if selected {
                    1.14 + 0.12 * (now * 9.).sin()
                } else {
                    0.79
                });
                show_routes
                    && (i < ROUTE || g.neural.active)
                    && d.length_squared() > 3.7
                    && (i != CACHE || g.traversal.taken)
            }
            Device::Cache => {
                tr.rotation = Quat::from_euler(EulerRot::YXZ, now * 1.84, 0.17, 0.29);
                tr.translation.y = g.cache().y + 0.105 * (now * 2.83).sin();
                tr.scale = vec3(0.315, 0.651, 0.315);
                show_routes && g.neural.active && !g.traversal.taken
            }
            Device::Cable => {
                if let Some(hook) = live {
                    let d = hook - hand;
                    tr.translation = 0.5 * (hand + hook);
                    tr.rotation = Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z))
                        * Quat::from_rotation_z(now * 13.);
                    tr.scale = vec3(1., 1., d.length().max(0.001));
                }
                show_routes && live.is_some()
            }
            Device::Signal(offset) => {
                if let Some(hook) = live {
                    let u = (now * 2.16 + offset).fract();
                    tr.translation = hand.lerp(hook, u);
                    tr.scale = Vec3::splat(0.017 + 0.029 * u);
                }
                show_routes && live.is_some()
            }
            Device::Tile(i) => {
                tr.translation.y = g.tile_height(i);
                true
            }
            Device::Warning(group) => {
                if let Some(age) = g.collapse_age(group) {
                    tr.translation.y = 0.076 + 0.03 * (age * 15.).sin();
                    tr.scale.y = 1. + (age / BREAK_DELAY).min(1.) * 1.3;
                    age < BREAK_DELAY
                } else {
                    false
                }
            }
            Device::Well(i) => {
                tr.translation.y = -2.53 + 0.152 * (now * 4. + i as f32).sin();
                g.tile_height(i) < 0.
            }
            Device::Tide => {
                tr.translation.y = current.height;
                current.height > 0.
            }
            Device::Crest(offset) => {
                let warning = current.warning;
                let u = if warning > 0. {
                    (warning + offset).fract()
                } else {
                    (now * 0.75 + offset).fract()
                };
                let radius = if warning > 0. {
                    24. - u * 23.8
                } else {
                    u * 23.8 + 0.2
                };
                tr.translation.y = current.height + 0.062;
                tr.scale = vec3(radius, 6., radius);
                warning > 0. || current.height > 0.
            }
            Device::Wake(i) => {
                if let Some(e) = g.enemies.get(i) {
                    tr.translation = e.pos + Vec3::Y * 0.027;
                    tr.rotation = Quat::from_rotation_y(now * 1.9);
                    tr.scale = Vec3::splat(if e.kind == crate::sim::Kind::Boss {
                        1.32
                    } else {
                        0.76
                    });
                    e.pos.y < 0.2 && g.deck_missing(e.pos.xz())
                } else {
                    false
                }
            }
        };
        *vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}
