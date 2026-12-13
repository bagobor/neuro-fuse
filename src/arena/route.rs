//! The same seeded wall spans drive the gallery geometry, ray casts and chases.
use super::*;
use crate::map::{Branch, Gallery};

pub(super) fn build(
    city: &mut City,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    server: &AssetServer,
    circuit: &Circuit,
    index: usize,
) {
    let wing = circuit.layout().wing(index);
    city.place(Vec3::ZERO, 0.);
    let (lo, hi) = wing.bounds();
    let sign = wing.sign;
    let wall = |city: &mut City, mat, x, y, z, w, h, d| {
        city.slab(mat, vec3(x * sign, y, z), vec3(w, h, d));
    };
    let middle = (lo + hi) * 0.5;
    let span = hi - lo;
    let mut south = 3.0_f32;
    let mut north = -3.0_f32;
    for b in wing.branches.into_iter().flatten() {
        south = south.max(b.turn);
        north = north.min(b.turn);
    }
    let center = (wing.outer + wing.inner) * 0.5;
    let width = wing.outer - wing.inner;
    let tint = if sign < 0. { Ice } else { Pink };
    wall(city, Carbon, 22.5, -0.14, middle, 9., 0.28, span);
    wall(city, Carbon, 22.5, 9.18, middle, 9., 0.36, span);
    wall(
        city,
        Carbon,
        center,
        4.5,
        (north + south) * 0.5,
        width,
        9.,
        south - north,
    );
    // The rear wall of each crossing is recessed to protect the playable floor.
    for (z, dir) in [(lo, -1.), (hi, 1.)] {
        wall(city, Carbon, 22.5, 4.5, z + dir * 0.77, 9.42, 9., 0.36);
        wall(city, Alloy, 22.5, 0.036, z + dir * 0.29, 9., 0.08, 0.69);
        wall(city, Carbon, 22.5, 8.87, z + dir * 0.29, 9., 0.26, 0.69);
        wall(city, tint, 22.5, 0.09, z, 8.95, 0.057, 0.058);
        let run = z.abs() - 3.;
        if run > 0. {
            wall(
                city,
                Carbon,
                17.88,
                4.5,
                dir * (3. + 0.5 * run),
                0.24,
                9.,
                run,
            );
            if run > 5. {
                wall(
                    city,
                    Carbon,
                    27.12,
                    4.5,
                    dir * (8. + (run - 5.) * 0.5),
                    0.24,
                    9.,
                    run - 5.,
                );
            }
        }
        for x in [18., 27.] {
            wall(city, Carbon, x, 4.5, z + dir * 0.31, 0.26, 9., 0.76);
            if dir > 0. {
                wall(city, Alloy, x, 7.24, 0., 0.3, 3.52, 6.2);
                wall(city, tint, x, 5.48, 0., 0.31, 0.07, 5.92);
            }
            wall(city, Alloy, x, 2.75, 3.04 * dir, 0.24, 5.5, 0.14);
            wall(city, tint, x, 2.1, 2.95 * dir, 0.21, 3.86, 0.05);
        }
    }
    // Transverse plates catch the floor lighting and keep the bends legible.
    let count = span.ceil() as usize;
    for i in 0..count {
        let z = lo + (i as f32 + 0.5) * span / count as f32;
        wall(city, Alloy, 22.5, 0.004, z, 9., 0.008, 0.018);
        wall(city, Alloy, 22.5, 8.84, z, 9., 0.31, 0.156);
        for (x, dir) in [(18.06, 1.), (26.94, -1.)] {
            if z.abs() > 3.18 {
                wall(city, Alloy, x, 4.5, z, 0.12, 9., 0.13);
                wall(
                    city,
                    if i % 5 == 0 { Red } else { Window },
                    x + dir * 0.07,
                    2.67,
                    z,
                    0.038,
                    2.16,
                    0.052,
                );
                city.beam(
                    Alloy,
                    vec3(sign * x, 6.91, z),
                    vec3(sign * (x + dir * 1.46), 8.8, z),
                    0.126,
                );
                wall(city, Window, x + dir * 0.17, 0.03, z, 0.026, 0.04, 0.75);
            }
        }
        if z > north && z < south {
            for (x, dir) in [(wing.inner, -1.), (wing.outer, 1.)] {
                wall(city, Alloy, x, 4.5, z, 0.159, 8.9, 0.16);
                for h in [0.47, 3.8, 5.6, 6.1] {
                    wall(city, Ceramic, x + dir * 0.058, h, z, 0.132, 0.115, 0.47);
                }
            }
        }
    }
    for x in [wing.inner, wing.outer] {
        wall(
            city,
            tint,
            x,
            0.1,
            (north + south) * 0.5,
            0.1,
            0.058,
            south - north,
        );
        wall(
            city,
            Blue,
            x,
            5.13,
            (north + south) * 0.5,
            0.09,
            0.087,
            south - north,
        );
    }
    // Sigil above the first fork. The arrows point toward the open galleries.
    for i in 0..8 {
        let a = PI * i as f32 * 0.25;
        let edge = |v: f32| {
            vec3(
                (wing.inner - 0.112) * sign,
                2.54 + v.sin() * 1.27,
                v.cos() * 1.27,
            )
        };
        city.beam(
            if i % 2 == 0 { Blue } else { tint },
            edge(a + 0.054),
            edge(a + 0.73),
            0.041,
        );
    }
    let x = (wing.inner - 0.126) * sign;
    let path = circuit.path(index);
    for b in wing.branches.into_iter().flatten() {
        let end = b.end.signum();
        for k in 0..2 {
            let z = end * (0.34 + k as f32 * 0.41);
            for v in [-1., 1.] {
                city.beam(
                    tint,
                    vec3(x, 2.54 + v * 0.34, z - end * 0.36),
                    vec3(x, 2.54, z),
                    0.099,
                );
            }
        }
        let point = |x: f32, z: f32| vec3(sign * x, 0.036, z);
        let near = path[0].x.abs();
        let far = path[3].x.abs();
        let center = b.center();
        for pair in [
            point(17.8, 0.),
            point(near, 0.),
            point(near, center),
            point(far, center),
            point(far, 0.),
            point(27.3, 0.),
        ]
        .windows(2)
        {
            let delta = pair[1] - pair[0];
            let across = delta.normalize().cross(Vec3::Y);
            for step in 0..(delta.length() / 1.72).ceil() as usize {
                let base = pair[0] + delta.normalize() * (0.31 + step as f32 * 1.72);
                for dir in [-1., 1.] {
                    city.beam(
                        tint,
                        base + across * 0.34 * dir,
                        base + delta.normalize() * 0.29,
                        0.035,
                    );
                }
            }
        }
        let face = vec3(22.5 * sign, 0., b.end);
        // Crossbeam and haunches tie the two aisles together.
        for i in 0..3 {
            let z = b.turn + end * i as f32 * 0.31;
            wall(city, Alloy, 22.5, 7.62, z, 8.93, 0.26, 0.21);
            wall(city, tint, 22.5, 7.47, z, 7.48, 0.068, 0.045);
        }
        let height = 6.9;
        for (x, dir) in [(wing.inner, -1.), (wing.outer, 1.)] {
            wall(city, Alloy, x, 3.47, b.turn, 0.21, height, 0.21);
            wall(city, tint, x + dir * 0.12, 2.6, b.turn, 0.047, 5.1, 0.096);
        }
        let color = match b.room {
            Gallery::Dynamo => Color::srgb(1., 0.09, 0.018),
            Gallery::Chapel => Color::srgb(0.69, 0.12, 1.),
            Gallery::Cryostat => Color::srgb(0.0, 0.72, 1.),
        };
        commands.spawn((
            Architecture,
            PointLight {
                color,
                intensity: 4500.,
                range: 8.,
                radius: 1.1,
                ..default()
            },
            Transform::from_xyz(face.x, 4.6, center),
        ));
        let rot = Quat::from_rotation_y(if end > 0. { PI } else { 0. });
        gallery(
            city,
            commands,
            meshes,
            mats,
            server,
            b,
            Transform::from_translation(face).with_rotation(rot),
        );
    }
}

fn gallery(
    city: &mut City,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    server: &AssetServer,
    b: Branch,
    frame: Transform,
) {
    let normal = b.end.signum();
    city.place(frame.translation, if normal > 0. { PI } else { 0. });
    match b.room {
        Gallery::Dynamo => {
            // A spinning turbine behind a protective cage.
            let hub = vec3(0., 3.7, -0.224);
            let plane = Quat::from_rotation_x(FRAC_PI_2);
            for (r, w, s) in [
                (3.23, 0.163, Alloy),
                (3., 0.037, Red),
                (2.76, 0.049, Ember),
                (0.78, 0.045, Red),
            ] {
                city.add(
                    s,
                    hub + Vec3::Z * 0.158,
                    plane,
                    Torus::new(r - w, r + w).into(),
                );
            }
            city.add(
                Red,
                hub,
                plane,
                Cylinder::new(0.52, 0.164).mesh().resolution(20).build(),
            );
            for i in -5..=5 {
                city.slab(
                    Alloy,
                    hub + vec3(i as f32 * 0.59, 0., 0.293),
                    vec3(0.024, 6.4, 0.059),
                );
            }
            let mut rotor = City::new();
            for i in 0..12 {
                let a = i as f32 * PI / 6.;
                let v = Quat::from_rotation_z(a);
                rotor.add(
                    Alloy,
                    v * Vec3::X * 1.62,
                    v * Quat::from_rotation_z(0.26),
                    Cuboid::new(2.17, 0.32, 0.089).into(),
                );
            }
            commands.spawn((
                Architecture,
                Prop::Fan(normal),
                Mesh3d(meshes.add(rotor.batches[Alloy as usize].take().unwrap())),
                MeshMaterial3d(mats.add(StandardMaterial {
                    base_color: Color::srgb(0.43, 0.18, 0.10),
                    metallic: 0.68,
                    emissive: LinearRgba::rgb(0.38, 0.041, 0.008),
                    ..default()
                })),
                Transform::from_translation(frame.transform_point(hub)),
            ));
            for side in [-1., 1.] {
                for n in 0..10 {
                    city.beam(
                        Ember,
                        vec3(3.55 * side, 0.55 + n as f32 * 0.68, -0.14),
                        vec3(4.1 * side, 0.89 + n as f32 * 0.68, -0.14),
                        0.14,
                    );
                }
            }
        }
        Gallery::Chapel => {
            // Faceted lancet windows around an imprisoned, oversized echo.
            for i in -6_i32..=6 {
                let x = i as f32 * 0.647;
                let height = 7.3 - i.abs() as f32 * 0.59;
                city.slab(
                    Alloy,
                    vec3(x, height * 0.5, -0.34),
                    vec3(0.56, height, 0.18),
                );
                city.slab(
                    if i % 2 == 0 { Violet } else { Pink },
                    vec3(x, height * 0.5, -0.239),
                    vec3(0.115, height - 0.22, 0.041),
                );
                for j in 0..3 {
                    city.slab(
                        Carbon,
                        vec3(x, 1.08 + j as f32 * 0.9, -0.18),
                        vec3(0.64, 0.128, 0.059),
                    );
                }
            }
            for i in 0..3 {
                let r = 0.86 + i as f32 * 0.21;
                city.add(
                    if i == 1 { Ice } else { Pink },
                    vec3(0., 4.56, -0.072),
                    Quat::from_rotation_x(FRAC_PI_2),
                    Torus::new(r - 0.022, r + 0.022).into(),
                );
            }
            for s in [-1., 1.] {
                for j in 0..4 {
                    let top = vec3(s * 0.19, 7.82 - j as f32 * 0.41, 0.068);
                    let edge = vec3(s * (4.16 - j as f32 * 0.42), 3.4, 0.068);
                    city.beam(Violet, edge, top, 0.032);
                    city.beam(Alloy, edge, edge.with_y(0.1), 0.113);
                }
            }
            commands.spawn((
                Architecture,
                WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("echo.glb"))),
                Transform::from_translation(frame.transform_point(vec3(0., 0.76, 0.062)))
                    .with_rotation(frame.rotation)
                    .with_scale(vec3(2.15, 2.15, 0.58)),
            ));
        }
        Gallery::Cryostat => {
            // Rows of refrigerated specimen pods and a low, cold strip light.
            for i in 0..5 {
                let x = (i as f32 - 2.) * 1.67;
                for j in 0..2 {
                    let p = vec3(x, 0.15 + j as f32 * 3.45, -0.21);
                    commands.spawn((
                        Architecture,
                        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("bay.glb"))),
                        Transform::from_translation(frame.transform_point(p))
                            .with_rotation(frame.rotation)
                            .with_scale(vec3(0.88, 0.93, 0.4)),
                    ));
                }
            }
            for y in [0.17, 3.53, 7.03] {
                city.slab(Alloy, vec3(0., y, 0.12), vec3(8.7, 0.16, 0.16));
                city.slab(Ice, vec3(0., y, 0.211), vec3(8.45, 0.042, 0.028));
            }
        }
    }
    city.place(Vec3::ZERO, 0.);
}
