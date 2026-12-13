//! Miniatures suspended behind Ada's journal crystals. The bridge approaches from +Z.
use super::*;
use std::f32::consts::TAU;

pub(super) fn exhibit(city: &mut City, chapter: usize, k: usize, r: f32) {
    let p = vec3(0., 13.59, -0.527 * r);
    let mut rng = Seed(0x3114_ada0 + (chapter * 17 + k) as u32);
    let light = match chapter {
        1 => Pink,
        2 => Blue,
        _ => Violet,
    };
    // Broken registration marks are flush with the walkable deck. Six stations
    // around the inner seal mark the page number within the current chapter.
    for i in 0..36 {
        let a = TAU * i as f32 / 36.;
        let rot = Quat::from_rotation_y(a);
        let surface = if i % 6 == 0 { light } else { Alloy };
        let size = if i % 6 == 0 { 1.08 } else { 0.267 };
        city.add(
            surface,
            rot * vec3(0., 0.024, 4.32),
            rot,
            Cuboid::new(0.119, 0.023, size).into(),
        );
        if i % 6 != 0 {
            city.add(
                if i % 3 == 0 { light } else { Window },
                rot * vec3(0., 0.031, 3.605),
                rot,
                Cuboid::new(0.529, 0.018, 0.053).into(),
            );
        } else {
            city.add(
                if i / 6 <= k { Ice } else { Alloy },
                rot * vec3(0., 0.037, 2.521),
                rot * Quat::from_rotation_y(PI * 0.25),
                Cuboid::new(0.269, 0.021, 0.269).into(),
            );
        }
    }
    // The distant prismatic shards echo the crystal without occluding its beam.
    for s in [-1., 1.] {
        for j in 0..9 {
            let shard = p + vec3(
                s * rng.range(8.81, 11.57),
                rng.range(-4.36, 5.84),
                rng.range(-0.51, 5.94),
            );
            let tilt = Quat::from_euler(EulerRot::ZXY, s * rng.range(-0.51, 0.37), 0.18, j as f32);
            let height = rng.range(0.32, 1.85);
            city.add(
                if j % 3 == 0 { light } else { Alloy },
                shard,
                tilt,
                Cuboid::new(0.154, height, 0.192).into(),
            );
            if j % 3 == 0 {
                city.beam(Window, shard, shard + Vec3::Y * 1.52, 0.029);
            }
        }
    }
    match chapter {
        1 => station(city, p, k),
        2 => soundings(city, p, k),
        _ => requiem(city, p, k),
    }
}

fn trace(c: &mut City, mat: Surface, w: f32, n: usize, point: impl Fn(f32) -> Vec3) {
    let mut last = point(0.);
    for i in 1..=n {
        let next = point(i as f32 / n as f32);
        c.beam(mat, last, next, w);
        last = next;
    }
}
fn ring(c: &mut City, mat: Surface, p: Vec3, r: f32, w: f32, n: usize) {
    trace(c, mat, w, n, |u| {
        let a = u * TAU;
        p + vec3(a.cos(), a.sin(), 0.) * r
    });
}
fn disc(c: &mut City, mat: Surface, p: Vec3, r: f32, d: f32) {
    c.add(
        mat,
        p,
        Quat::from_rotation_x(FRAC_PI_2),
        Cylinder::new(r, d).mesh().resolution(20).build(),
    );
}
fn jewel(c: &mut City, mat: Surface, p: Vec3, r: f32) {
    c.add(
        mat,
        p,
        Quat::from_rotation_z(PI * 0.25),
        Cuboid::new(r, r, r).into(),
    );
}
fn wire(c: &mut City, mat: Surface, p: Vec3, w: f32, points: &[(f32, f32)]) {
    for pair in points.windows(2) {
        let v = |u: (f32, f32)| p + vec3(u.0, u.1, 0.);
        c.beam(mat, v(pair[0]), v(pair[1]), w);
    }
}
fn border(c: &mut City, mat: Surface, p: Vec3, half: Vec2, w: f32) {
    let (x, y) = (half.x, half.y);
    wire(
        c,
        mat,
        p,
        w,
        &[(-x, -y), (x, -y), (x, y), (-x, y), (-x, -y)],
    );
}
fn digits(c: &mut City, p: Vec3, x: f32, size: f32, mask: u8, mat: Surface) {
    for (i, (a, b)) in [
        ((-0.44, 1.), (0.44, 1.)),
        ((0.5, 0.941), (0.5, 0.063)),
        ((0.5, -0.063), (0.5, -0.941)),
        ((0.44, -1.), (-0.44, -1.)),
        ((-0.5, -0.941), (-0.5, -0.063)),
        ((-0.5, 0.063), (-0.5, 0.941)),
        ((-0.44, 0.), (0.44, 0.)),
    ]
    .into_iter()
    .enumerate()
    {
        let v = |(u, y)| p + vec3(x + u * size, y * size, 0.);
        c.beam(
            if mask & (1 << i) != 0 { mat } else { Alloy },
            v(a),
            v(b),
            size * 0.126,
        );
    }
}
fn timecode(c: &mut City, p: Vec3, s: f32, mat: Surface) {
    for (x, mask) in [(-2.51, 63), (-1.06, 79), (0.82, 6), (2.32, 102)] {
        digits(c, p, x * s, s, mask, mat);
    }
    for y in [-0.378, 0.378] {
        jewel(c, mat, p + Vec3::Y * y * s, s * 0.169);
    }
}

fn skyline(c: &mut City, p: Vec3, repeat: bool) {
    for i in -5_i32..=5 {
        let x = i as f32 * 1.259;
        let h = if repeat {
            6.24 + 1.05 * (i as f32 * 1.7).cos()
        } else {
            2.74 + 1.36 * (i as f32 * 1.92).cos()
        };
        let foot = p + vec3(x, -4.23, 0.149 * i.abs() as f32);
        c.slab(Carbon, foot + Vec3::Y * h * 0.5, vec3(1.16, h, 0.778));
        c.slab(
            Blue,
            foot + vec3(0.519, h * 0.5, 0.418),
            vec3(0.042, h, 0.062),
        );
        c.slab(Alloy, foot + Vec3::Y * (h + 0.5), vec3(0.06, 1., 0.065));
        jewel(c, Pink, foot + Vec3::Y * (h + 1.), 0.143);
        for j in 0..4 {
            c.slab(
                if j == 0 { Ice } else { Window },
                foot + vec3(-0.092, h * (0.857 - 0.161 * j as f32), 0.409),
                vec3(0.656, 0.085, 0.073),
            );
        }
    }
    if repeat {
        for i in -1..=1 {
            let v = p + vec3(4.2 * i as f32, -0.91, 1.462);
            c.slab(Carbon, v, vec3(3.822, 1.66, 0.152));
            timecode(c, v + Vec3::Z * 0.106, 0.553, Pink);
        }
    }
}

fn station(c: &mut City, p: Vec3, k: usize) {
    // Cantilevered departures board. Each scene keeps the corner lights.
    let frame = p - Vec3::Z * 0.982;
    border(c, Carbon, frame, vec2(7.814, 5.319), 0.48);
    border(
        c,
        Window,
        frame + Vec3::Z * 0.282,
        vec2(7.818, 5.313),
        0.074,
    );
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            wire(
                c,
                Pink,
                frame + Vec3::Z * 0.342,
                0.082,
                &[
                    (5.06 * s, 5.16 * t),
                    (7.1 * s, 5.16 * t),
                    (7.61 * s, 4.65 * t),
                    (7.61 * s, 3.23 * t),
                ],
            );
        }
        for j in 0..6 {
            let q = p + vec3((j as f32 - 2.5) * 0.94, s * 5.66, -0.965);
            c.slab(
                if j == k { Ice } else { Alloy },
                q,
                vec3(0.777, 0.132, 0.321),
            );
        }
    }
    match k {
        0 => {
            // Bedroom window and the last train.
            disc(c, Pink, p + vec3(3.51, 2.185, -1.431), 1.68, 0.081);
            for x in [-4.876, 0., 4.876] {
                c.slab(Alloy, p + vec3(x, 0., -0.804), vec3(0.171, 10.42, 0.218));
            }
            c.slab(Alloy, p + vec3(0., 0.812, -0.8), vec3(15.55, 0.131, 0.18));
            c.slab(Carbon, p - Vec3::Y * 2.8, vec3(17.62, 0.43, 1.83));
            c.slab(Blue, p + vec3(0., -2.715, 0.963), vec3(17.3, 0.062, 0.06));
            for i in -1..=1 {
                let v = p + vec3(i as f32 * 5.45, -1.095, 0.248);
                c.slab(Ceramic, v, vec3(5.26, 2.227, 1.195));
                c.slab(Carbon, v + vec3(0., 0.204, 0.603), vec3(5.26, 1.027, 0.075));
                c.slab(Red, v + vec3(0., -0.641, 0.616), vec3(5.266, 0.194, 0.056));
                for j in -2..=2 {
                    c.slab(
                        if j == i { Pink } else { Window },
                        v + vec3(j as f32, 0.204, 0.662),
                        vec3(0.748, 0.773, 0.066),
                    );
                }
                for d in [-1., 1.] {
                    disc(c, Carbon, v + vec3(d * 1.742, -1.139, 0.17), 0.369, 0.57);
                }
            }
        }
        1 => {
            ring(c, Alloy, p, 4.683, 0.347, 32);
            for j in 0..24 {
                let a = TAU * j as f32 / 24.;
                let d = vec3(a.sin(), a.cos(), 0.);
                c.beam(
                    if j % 6 == 0 { Ice } else { Blue },
                    p + 3.934 * d,
                    p + 4.36 * d,
                    0.102,
                );
            }
            c.beam(Pink, p, p + vec3(3.123, -0.373, 0.), 0.204);
            c.beam(Ice, p, p + vec3(3.87, 0.407, 0.), 0.117);
            disc(c, Ceramic, p, 0.42, 0.403);
            let v = p + vec3(0., -1.947, 0.638);
            c.slab(Carbon, v, vec3(6.592, 2.209, 0.51));
            timecode(c, v + Vec3::Z * 0.279, 0.832, Pink);
        }
        2 => {
            let moon = p + vec3(2.32, 1.238, -0.791);
            disc(c, Ember, moon, 2.805, 0.129);
            ring(c, Pink, moon, 2.843, 0.107, 32);
            ring(c, Window, moon, 3.441, 0.031, 32);
            for j in 0..4 {
                c.slab(
                    Pink,
                    moon + vec3(0., -1.476 - j as f32 * 0.323, 0.113),
                    vec3(4.688 - 0.63 * j as f32, 0.061, 0.054),
                );
            }
            skyline(c, p, false);
        }
        3 => {
            // Five folded petals and a strand unspooling from the hem.
            let bud = p + vec3(-0.751, 0.628, 0.);
            for j in 0..5 {
                let a = j as f32 * TAU / 5.;
                let axis = vec3(a.cos(), a.sin(), 0.);
                let side = vec3(-a.sin(), a.cos(), 0.);
                for s in [-1., 1.] {
                    trace(c, Pink, 0.113, 9, |u| {
                        bud + axis * (u * 4.21)
                            + side * (s * (u * PI).sin() * 1.41)
                            + Vec3::Z * (u * u * 1.34)
                    });
                    trace(c, Ember, 0.191, 7, |u| {
                        bud + axis * (u * 3.83)
                            + side * (s * (u * PI).sin() * 0.731)
                            + Vec3::Z * u * 0.81
                    });
                }
                jewel(c, Ice, bud + axis * 0.757 + Vec3::Z * 0.4, 0.183);
            }
            trace(c, Ice, 0.048, 35, |t| {
                p + vec3(
                    1.591 + t * 4.84,
                    -3.58 + 0.818 * (t * 9.2).sin() + t * 2.35,
                    1.58 * t,
                )
            });
            jewel(c, Red, bud, 0.741);
        }
        4 => {
            // An ajar door and the light behind it.
            border(c, Ice, p, vec2(2.736, 4.423), 0.239);
            let hinge = p + Vec3::X * 2.587;
            let yaw = Quat::from_rotation_y(0.794);
            let point = |x, y, z| hinge + yaw * vec3(x, y, z);
            c.add(
                Carbon,
                point(-2.568, 0., 0.),
                yaw,
                Cuboid::new(5.13, 8.55, 0.359).into(),
            );
            c.add(
                Pink,
                point(-5.01, 0., 0.193),
                yaw,
                Cuboid::new(0.095, 8.53, 0.086).into(),
            );
            for y in [-3.894, 3.894] {
                c.add(
                    Alloy,
                    point(-2.545, y, 0.19),
                    yaw,
                    Cuboid::new(4.812, 0.275, 0.251).into(),
                );
            }
            jewel(c, Ice, point(-4.479, -0.216, 0.326), 0.493);
            for j in 0..6 {
                let t = j as f32;
                c.slab(
                    Window,
                    p + vec3(-1.441, -4.54 - 0.124 * t, t * 0.681),
                    vec3(2.369, 0.049, 0.253),
                );
            }
        }
        _ => skyline(c, p, true),
    }
}

fn pulse(c: &mut City, p: Vec3, mat: Surface, scale: f32) {
    let wave = [
        (-6., 0.),
        (-4.6, 0.),
        (-4.2, 0.38),
        (-3.76, 0.),
        (-2.81, 0.),
        (-2.17, -0.7),
        (-1.84, 2.53),
        (-1.21, -1.527),
        (-0.521, 0.1),
        (0.588, 0.06),
        (1.399, 0.821),
        (2.58, 0.),
        (3.894, 0.),
        (4.124, 0.549),
        (4.443, 0.),
        (6., 0.),
    ];
    for v in wave.windows(2) {
        let point = |(x, y)| p + vec3(x, y * scale, 0.);
        c.beam(mat, point(v[0]), point(v[1]), 0.094);
    }
}

fn ripples(c: &mut City, p: Vec3) {
    for i in 0..3 {
        let q = p + vec3(
            (i as f32 - 1.) * 4.54,
            0.764 * (i as f32 - 1.),
            0.42 * i as f32,
        );
        jewel(c, Ice, q, 0.582);
        for j in 1..=3 {
            ring(
                c,
                [Ice, Window, Violet][j - 1],
                q,
                0.724 * j as f32,
                0.073,
                16,
            );
        }
    }
}

fn soundings(c: &mut City, p: Vec3, k: usize) {
    // A tilted sonar cage catches drifting fragments of the patient's voice.
    for band in [-1., 1.] {
        let a = band * 0.429;
        trace(c, if band < 0. { Window } else { Alloy }, 0.107, 30, |t| {
            let q = vec3(
                8.333 * (TAU * t).cos(),
                3.59 * (TAU * t).sin(),
                1.981 * (TAU * t).sin(),
            );
            p + Quat::from_rotation_z(a) * q - Vec3::Z * 2.429
        });
        for i in 0..8 {
            let u = i as f32;
            let pos = p + vec3(
                band * (6.56 + 0.84 * (u * 1.21).sin()),
                -4.079 + u * 1.161,
                u * 0.418 - 1.78,
            );
            jewel(
                c,
                if i == k { Ice } else { Window },
                pos,
                0.172 + 0.067 * (u * 1.538).sin(),
            );
        }
    }
    match k {
        0 => {
            pulse(c, p + Vec3::Y * 1.238, Ice, 1.21);
            pulse(c, p - Vec3::Y * 1.486, Red, 0.76);
            for i in 0..21 {
                c.slab(
                    Alloy,
                    p + vec3((i as f32 - 10.) * 0.522, -0.366, -0.456),
                    vec3(0.283, 0.049, 0.07),
                );
            }
        }
        1 => {
            // Aurelia's bell, radial veins and eight suspended tentacles.
            let bell = p + Vec3::Y * 1.435;
            for i in 0..12 {
                let a = TAU * i as f32 / 12.;
                let d = vec3(a.cos(), 0., a.sin());
                trace(c, if i % 3 == 0 { Red } else { Window }, 0.118, 6, |t| {
                    bell + d * 3.676 * (FRAC_PI_2 * t).sin()
                        + Vec3::Y * 2.766 * (FRAC_PI_2 * t).cos()
                });
            }
            trace(c, Ice, 0.082, 24, |t| {
                bell + vec3(3.705 * (t * TAU).cos(), 0., 3.705 * (t * TAU).sin())
            });
            for j in 0..8 {
                let a = j as f32 * TAU / 8.;
                let root = bell + vec3(2.794 * a.cos(), 0., 2.794 * a.sin());
                trace(c, if j % 2 == 0 { Blue } else { Ember }, 0.089, 10, |t| {
                    root + vec3(
                        0.442 * (t * 7.54 + a).sin(),
                        -t * (5.72 + a.cos()),
                        0.474 * (t * 8.161 + a).cos(),
                    )
                });
                jewel(c, Ice, root, 0.294);
            }
            disc(c, Ember, bell + Vec3::Y * 0.933, 0.796, 0.846);
        }
        2 => {
            let q = p + Vec3::Y * 0.472;
            disc(c, Carbon, q, 3.955, 0.63);
            for (i, r) in [0.743, 1.501, 2.347, 3.182, 3.943].into_iter().enumerate() {
                ring(
                    c,
                    if i % 2 == 0 { Blue } else { Alloy },
                    q + Vec3::Z * 0.431,
                    r,
                    0.124,
                    20,
                );
            }
            for j in 0..3 {
                trace(c, if j == 0 { Ice } else { Ember }, 0.077, 24, |t| {
                    p + vec3(
                        12. * (t - 0.5),
                        -1.927 - j as f32 * 0.725 + 0.519 * (14. * t + j as f32).sin(),
                        1.194,
                    )
                });
            }
        }
        3 => {
            for side in [-1., 1.] {
                let q = p + Vec3::X * (4.124 * side);
                c.slab(Alloy, q, vec3(2.134, 8.431, 0.53));
                c.slab(Carbon, q + Vec3::Z * 0.32, vec3(1.862, 7.918, 0.326));
                for j in 0..9 {
                    c.slab(
                        if j == 8 { Red } else { Window },
                        q + vec3(0., (j as f32 - 4.) * 0.729, 0.492),
                        vec3(1.023, 0.319, 0.11),
                    );
                }
            }
            digits(c, p, -1.235, 1.735, 63, Ice);
            digits(c, p, 1.235, 1.735, 111, Ice);
        }
        4 => {
            c.slab(Alloy, p, vec3(11.23, 7.915, 0.61));
            c.slab(Carbon, p + Vec3::Z * 0.338, vec3(10.916, 7.568, 0.104));
            pulse(c, p + Vec3::Z * 0.452, Blue, 0.889);
            for i in 0..4 {
                c.slab(
                    Window,
                    p + vec3(-0.98, -3.19 + i as f32 * 0.328, 0.412),
                    vec3(7.57, 0.078, 0.047),
                );
            }
            border(
                c,
                Ember,
                p + vec3(3.751, -2.725, 0.477),
                vec2(0.684, 0.693),
                0.058,
            );
            wire(
                c,
                Red,
                p + Vec3::Z * 0.562,
                0.145,
                &[(3.237, -2.694), (3.693, -3.145), (4.672, -1.89)],
            );
        }
        _ => {
            trace(c, Alloy, 0.162, 32, |t| {
                p + vec3((t - 0.5) * 14.78, -2.061 + 1.177 * (t * TAU).cos(), -0.144)
            });
            ripples(c, p);
        }
    }
}

fn requiem(c: &mut City, p: Vec3, k: usize) {
    // Suspended lancet windows share a broken crown of spires.
    let apex = p + Vec3::Y * 7.19 - Vec3::Z * 1.52;
    for s in [-1., 1.] {
        let foot = p + vec3(7.37 * s, -5.12, -1.52);
        let shoulder = p + vec3(7.37 * s, 2.07, -1.52);
        let vault = p + vec3(5.07 * s, 4.74, -1.52);
        for (a, b) in [(foot, shoulder), (shoulder, vault), (vault, apex)] {
            c.beam(Alloy, a, b, 0.487);
            c.beam(Ember, a + Vec3::Z * 0.281, b + Vec3::Z * 0.281, 0.079);
        }
        for j in 0..5 {
            let t = j as f32;
            let q = p + vec3(
                (7.877 + 0.418 * t) * s,
                -2.531 + 0.622 * t,
                -1.263 - 0.252 * t,
            );
            let h = 6.011 + 1.591 * (t + 1.11 * k as f32).sin();
            c.add(
                Carbon,
                q,
                Quat::IDENTITY,
                Cone::new(0.546, h).mesh().resolution(5).build(),
            );
            c.slab(
                if j == k % 5 { Pink } else { Violet },
                q + Vec3::Z * 0.163,
                vec3(0.059, h * 0.777, 0.057),
            );
        }
    }
    jewel(c, Ice, apex, 0.756);
    match k {
        0 => {
            // A hollow bell with a clapper, flared lip and a suspension yoke.
            let section = [
                (-2.56, 3.19),
                (-2.19, 3.004),
                (-1.67, 2.417),
                (0.711, 1.985),
                (2.224, 1.677),
                (2.96, 0.708),
            ];
            c.slab(Alloy, p + Vec3::Y * 4.238, vec3(8.476, 0.601, 0.715));
            c.slab(Carbon, p + Vec3::Y * 3.426, vec3(0.727, 1.724, 0.729));
            for j in 0..16 {
                let a = j as f32 * TAU / 16.;
                let d = vec3(a.sin(), 0., a.cos());
                for e in section.windows(2) {
                    let v = |(y, r)| p + Vec3::Y * y + d * r;
                    c.beam(
                        if j % 4 == 0 { Blue } else { Alloy },
                        v(e[0]),
                        v(e[1]),
                        0.184,
                    );
                }
            }
            for (y, r) in [section[0], section[1], section[4], section[5]] {
                trace(c, Ember, 0.129, 20, |t| {
                    p + vec3(r * (t * TAU).sin(), y, r * (t * TAU).cos())
                });
            }
            c.beam(Alloy, p, p + vec3(0.72, -3.29, 0.), 0.333);
            jewel(c, Ice, p + vec3(0.754, -3.594, 0.), 0.824);
        }
        1 => {
            // A head and sweeping arm crossing three wave crests.
            for j in 0..3 {
                let u = j as f32;
                trace(c, if j == 0 { Violet } else { Ember }, 0.121, 36, |t| {
                    p + vec3(
                        (t - 0.5) * 12.642,
                        -0.628 - u * 0.982 + 0.573 * (t * 16.2 + u * 1.871).sin(),
                        u * 0.53,
                    )
                });
            }
            disc(c, Ice, p + vec3(1.945, 0.846, 0.), 0.952, 0.504);
            wire(
                c,
                Red,
                p,
                0.399,
                &[
                    (-4.726, -0.825),
                    (-1.945, 1.125),
                    (-3.272, 2.364),
                    (-0.779, 3.802),
                    (1.009, 2.391),
                    (1.617, 1.68),
                ],
            );
            for i in 0..4 {
                ring(
                    c,
                    Window,
                    p + vec3(3.947 + 0.384 * (i as f32).sin(), 0.72 + i as f32, 0.),
                    0.21 + i as f32 * 0.078,
                    0.046,
                    10,
                );
            }
        }
        2 => {
            // Empty chair, inset doorway and the last gleam under the door.
            border(c, Violet, p, vec2(3.99, 5.168), 0.156);
            border(c, Alloy, p - Vec3::Z * 0.53, vec2(3.631, 4.913), 0.316);
            let seat = p + vec3(0., -1.92, 0.148);
            c.slab(Carbon, seat, vec3(4.432, 0.582, 2.991));
            c.slab(Ember, seat + Vec3::Z * 1.51, vec3(4.213, 0.117, 0.092));
            for s in [-1., 1.] {
                for t in [-1., 1.] {
                    let u = seat + vec3(s * 1.79, 0., t * 1.272);
                    c.beam(Alloy, u, u + vec3(s * 0.41, -2.921, t * 0.237), 0.244);
                }
                let post = seat + vec3(1.913 * s, 0., -0.933);
                c.beam(Ceramic, post, post + Vec3::Y * 4.826, 0.224);
            }
            for j in 0..6 {
                c.slab(
                    Alloy,
                    seat + vec3(0., 1.819 + j as f32 * 0.579, -0.92),
                    vec3(3.765, 0.363, 0.267),
                );
            }
            c.slab(Ice, p - Vec3::Y * 4.96, vec3(7.926, 0.073, 0.208));
        }
        3 => {
            disc(c, Carbon, p, 2.851, 0.736);
            for (i, r) in [1.772, 2.149, 2.559, 2.924].into_iter().enumerate() {
                ring(
                    c,
                    if i % 2 == 0 { Red } else { Ember },
                    p + Vec3::Z * 0.46,
                    r,
                    0.114,
                    24,
                );
            }
            for s in [-1., 1.] {
                trace(c, Pink, 0.153, 24, |t| {
                    p + vec3((t - 0.5) * 13.212, s * 3.137 * (t * PI).sin(), 0.533)
                });
                let pupil = p + Vec3::Z * 0.609;
                wire(
                    c,
                    Ice,
                    pupil,
                    0.159,
                    &[(0., 1.742), (0.496 * s, 0.085), (0., -1.742)],
                );
                for j in 0..5 {
                    let x = j as f32 * 1.066;
                    let y = 3.72 - 0.057 * x * x;
                    c.beam(
                        Violet,
                        p + vec3(s * x, y, 0.49),
                        p + vec3(s * (x + 0.49), y + 0.86, 0.433),
                        0.117,
                    );
                }
            }
        }
        4 => {
            c.slab(Carbon, p, vec3(12.021, 7.196, 0.803));
            border(c, Ember, p + Vec3::Z * 0.453, vec2(5.821, 3.452), 0.071);
            for s in [-1., 1.] {
                let reel = p + vec3(2.918 * s, 0.592, 0.622);
                disc(c, Alloy, reel, 2.283, 0.334);
                ring(c, Violet, reel + Vec3::Z * 0.244, 2.245, 0.099, 22);
                disc(c, Ice, reel + Vec3::Z * 0.281, 0.312, 0.209);
                for j in 0..5 {
                    let a = j as f32 * TAU / 5. + s;
                    let d = vec3(a.sin(), a.cos(), 0.);
                    c.beam(
                        Carbon,
                        reel + Vec3::Z * 0.212 + d * 0.696,
                        reel + Vec3::Z * 0.212 + d * 1.863,
                        0.59,
                    );
                }
                wire(
                    c,
                    Red,
                    p + Vec3::Z * 0.596,
                    0.066,
                    &[(5.141 * s, 0.269), (1.671 * s, -2.819), (0., -2.819)],
                );
            }
        }
        _ => {
            // Three knocks travel outwards from the room inside the arch.
            border(c, Alloy, p - Vec3::Z * 0.633, vec2(6.692, 4.272), 0.17);
            ripples(c, p);
            for s in [-1., 1.] {
                trace(c, Red, 0.048, 16, |t| {
                    p + vec3(
                        (t - 0.5) * 11.924,
                        s * (3.269 + 0.256 * (t * TAU * 3.).sin()),
                        0.289,
                    )
                });
            }
        }
    }
}
