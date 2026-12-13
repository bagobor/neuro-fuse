//! A district's crest floats above the bridge axis. All dimensions are local.
use super::*;
use std::f32::consts::TAU;

const O: Vec3 = vec3(0., 24., 0.);

fn radial(i: usize, n: usize) -> Vec3 {
    let t = i as f32 * TAU / n as f32;
    vec3(t.cos(), 0., t.sin())
}

fn loop_xy(i: usize, n: usize) -> Vec3 {
    let a = i as f32 * TAU / n as f32;
    vec3(a.sin(), a.cos(), 0.)
}

fn ring(c: &mut City, mat: Surface, p: Vec3, axis: Vec3, r: f32, w: f32) {
    c.add(
        mat,
        p,
        Quat::from_rotation_arc(Vec3::Y, axis.normalize()),
        Torus::new(r - w, r + w)
            .mesh()
            .major_resolution(28)
            .minor_resolution(5)
            .build(),
    );
}

fn shell(c: &mut City, mat: Surface, p: Vec3, r: Vec3) {
    c.add(
        mat,
        p,
        Quat::IDENTITY,
        Sphere::new(1.).mesh().ico(1).unwrap().scaled_by(r),
    );
}

fn fang(c: &mut City, mat: Surface, root: Vec3, tip: Vec3, r: f32) {
    c.add(
        mat,
        (root + tip) * 0.5,
        Quat::from_rotation_arc(Vec3::Y, (tip - root).normalize()),
        Cone::new(r, tip.distance(root))
            .mesh()
            .resolution(7)
            .build(),
    );
}

fn fin(c: &mut City, mat: Surface, a: Vec3, b: Vec3, d: Vec3, h: Vec3) {
    c.add(
        mat,
        Vec3::ZERO,
        Quat::IDENTITY,
        Tetrahedron::new(a, b, d, h).into(),
    );
}

fn strut(c: &mut City, mat: Surface, points: &[Vec3], w: f32) {
    for p in points.windows(2) {
        c.beam(mat, p[0], p[1], w);
    }
}

// Frostline / Whiteout. Layered dendrites and a spiral of exposed emitter vanes.
fn snow(c: &mut City, whiteout: bool) {
    let (glow, n) = if whiteout { (Violet, 10) } else { (Blue, 6) };
    ring(c, Alloy, O, Vec3::Z, 8.1, 0.68);
    ring(c, glow, O, Vec3::Z, 8.85, 0.19);
    ring(c, Ice, O, vec3(0.1, 1., 0.21), 14.9, 0.13);
    shell(c, Carbon, O, vec3(4.15, 4.15, 4.15));
    for sign in [-1., 1.] {
        let p = O + Vec3::Z * sign * 3.57;
        ring(c, glow, p, Vec3::Z, 2.44, 0.25);
        shell(c, Ice, p, vec3(1.17, 1.17, 0.98));
    }
    for i in 0..n {
        let d = loop_xy(i, n);
        let side = d.cross(Vec3::Z);
        let end = O + d * 13.86;
        if whiteout {
            let corner = O + d * 8.5 + side * 4.8;
            fin(c, Ceramic, O + d * 3.3, corner, end, corner + Vec3::Z * 2.1);
            strut(c, Ice, &[O + d * 3.9, corner, end], 0.24);
        } else {
            c.beam(Ceramic, O + d * 3., end, 0.92);
            for sign in [-1., 1.] {
                c.beam(
                    Ice,
                    O + d * 3. + Vec3::Z * sign * 0.51,
                    end + Vec3::Z * sign * 0.51,
                    0.19,
                );
                for (t, w) in [(5., 2.7), (9.7, 2.1)] {
                    let v = O + d * t;
                    let branch = v + (d + side * sign) * w;
                    c.beam(glow, v, branch, 0.47);
                    fang(c, Alloy, branch, branch + d * 1.7, 0.58);
                }
            }
        }
    }
}

// Neon Quay. A long-haul dirigible above its suspended cabin and induction fans.
fn ferry(c: &mut City) {
    shell(c, Alloy, O, vec3(18.4, 5.66, 5.82));
    for i in -4..=4 {
        let x = i as f32 * 3.24;
        let r = 5.84 * (1. - (x / 18.4).powi(2)).sqrt();
        ring(
            c,
            if i % 3 == 0 { Pink } else { Carbon },
            O + Vec3::X * x,
            Vec3::X,
            r,
            0.155,
        );
    }
    let cabin = O + vec3(1., -6.55, 0.);
    c.slab(Carbon, cabin, vec3(15., 2.6, 3.3));
    c.slab(Ice, cabin - Vec3::Y * 1.34, vec3(10.75, 0.16, 2.18));
    for side in [-1., 1.] {
        let wing = O + vec3(-19.3, 8.6 * side, 0.);
        fin(
            c,
            Carbon,
            O - Vec3::X * 9.,
            wing,
            O - Vec3::X * 17.,
            wing + Vec3::Z * 1.1,
        );
        c.beam(Pink, O - Vec3::X * 9., wing, 0.29);
        let z = Vec3::Z * side;
        for j in -5..=5 {
            c.slab(
                Window,
                cabin + z * 1.71 + vec3(j as f32 * 1.17, 0.18, 0.),
                vec3(0.79, 0.77, 0.14),
            );
        }
        for x in [-8., 6.] {
            let p = O + z * 7.4 + vec3(x, -4.7, 0.);
            c.beam(Ceramic, cabin + Vec3::X * x, p, 0.62);
            ring(c, Carbon, p, Vec3::Y, 2.83, 0.52);
            ring(c, Ice, p - Vec3::Y * 0.36, Vec3::Y, 2.37, 0.145);
            for k in 0..6 {
                c.beam(Alloy, p, p + radial(k, 6) * 2.38, 0.31);
            }
        }
        for k in 0..3 {
            c.beam(
                Ice,
                O + vec3(-7. + k as f32 * 1.73, 1.6, 5.7 * side),
                O + vec3(-5. + k as f32 * 1.73, -1.6, 5.7 * side),
                0.36,
            );
        }
    }
}

fn rail(c: &mut City) {
    let road = |x: f32| O + vec3(x, -1.65 + x * x * 0.009, 0.012 * x * x - 2.);
    for s in [-1., 1.] {
        let d = Vec3::Z * s * 2.44;
        for i in -10..10 {
            let a = road(i as f32 * 2.16);
            let b = road((i + 1) as f32 * 2.16);
            c.beam(Carbon, a + d, b + d, 0.81);
            c.beam(
                if s < 0. { Pink } else { Ice },
                a + d * 1.19,
                b + d * 1.19,
                0.18,
            );
            c.beam(Alloy, a, a + d, 0.29);
        }
    }
    for i in -2..=2 {
        let x = i as f32 * 6.65;
        let p = road(x) + Vec3::Y * 2.49;
        let rot = Quat::from_euler(EulerRot::YXZ, -x * 0.024, 0., x * 0.018);
        c.add(Ceramic, p, rot, Cuboid::new(6.26, 3.63, 4.12).into());
        c.add(
            Carbon,
            p + Vec3::Y * 0.24,
            rot,
            Cuboid::new(6.39, 1.74, 4.22).into(),
        );
        c.add(
            Blue,
            p - Vec3::Y * 1.28,
            rot,
            Cuboid::new(6.29, 0.22, 4.23).into(),
        );
        for sign in [-1., 1.] {
            for k in -2..=2 {
                let q = p + rot * vec3(k as f32 * 1.15, 0.3, sign * 2.15);
                c.add(
                    if k == 0 { Pink } else { Window },
                    q,
                    rot,
                    Cuboid::new(0.83, 1.13, 0.12).into(),
                );
            }
        }
    }
    for sign in [-1., 1.] {
        let p = road(sign * 16.3);
        ring(c, Alloy, p, Vec3::X, 7.84, 0.76);
        ring(c, Pink, p, Vec3::X, 8.64, 0.18);
        fang(c, Carbon, p - Vec3::Y * 6.8, p - Vec3::Y * 13.3, 1.93);
    }
}

fn facets(c: &mut City, apex: bool) {
    let glow = if apex { Red } else { Violet };
    let n = if apex { 4 } else { 7 };
    for i in 0..n {
        let d = radial(i, n);
        let p = O
            + d * if apex { 11. } else { 13. }
            + Vec3::Y
                * if apex {
                    0.
                } else {
                    (i as f32 * 2.8).sin() * 4.3
                };
        let axis = if apex {
            Vec3::Y - d * 0.68
        } else {
            Vec3::Y + d * 0.15
        };
        for s in [-1., 1.] {
            fang(
                c,
                if s > 0. { Ceramic } else { Alloy },
                p,
                p + axis * s * 7.4,
                2.91,
            );
            c.beam(glow, p + d * 2.87, p + axis * s * 7.4, 0.22);
        }
        ring(c, Ice, p, axis, 3.03, 0.17);
        c.beam(Window, p - d * 2., O, 0.15);
    }
    ring(c, glow, O, Vec3::Y, 16., 0.16);
    if apex {
        for s in [-1., 1.] {
            fang(c, Alloy, O, O + Vec3::Y * 13.64 * s, 4.63);
        }
        for j in -2..=2 {
            ring(
                c,
                Red,
                O + Vec3::Y * j as f32 * 1.81,
                Vec3::Y,
                6.1 - 0.69 * (j as f32).abs(),
                0.14,
            );
        }
    } else {
        let q = Quat::from_euler(EulerRot::YXZ, 0.69, 0.60, 0.77);
        c.add(Carbon, O, q, Cuboid::from_length(9.6).into());
        for d in [Vec3::X, Vec3::Y, Vec3::Z] {
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    let a = q * (d.yzx() * i + d.zxy() * j) * 4.85;
                    c.beam(Pink, O + a - q * d * 4.85, O + a + q * d * 4.85, 0.31);
                }
            }
        }
    }
}

fn jelly(c: &mut City, p: Vec3, scale: f32, tint: Surface) {
    let at = |x: f32, y: f32, z: f32| p + vec3(x, y, z) * scale;
    shell(c, Alloy, p, vec3(8.56, 4.3, 8.56) * scale);
    shell(c, Ice, at(0., -2.2, 0.), vec3(5.3, 3.4, 5.3) * scale);
    for (h, r, w, m) in [
        (1., 8.48, 0.34, tint),
        (-0.7, 8.69, 0.14, Ice),
        (-2., 7.56, 0.39, Carbon),
    ] {
        ring(c, m, at(0., h, 0.), Vec3::Y, r * scale, w * scale);
    }
    for k in 0..10 {
        let d = radial(k, 10);
        let mat = if k % 2 == 0 { tint } else { Blue };
        let peak = at(0., 4.3, 0.);
        let rim = at(0., -0.66, 0.) + d * 8.72 * scale;
        strut(
            c,
            mat,
            &[peak, at(0., 3., 0.) + d * 6.5 * scale, rim],
            0.18 * scale,
        );
        let mut prev = rim;
        for j in 1..=8 {
            let t = j as f32 / 8.;
            let phase = k as f32 * 0.86;
            let u = d * (7.8 - t * 3.1) + (Vec3::Y.cross(d)) * (t * 6.6 + phase).sin() * 2.7;
            let next = p + (u - Vec3::Y * t * (15.6 + phase.sin() * 2.8)) * scale;
            c.beam(mat, prev, next, (0.24 - t * 0.14) * scale);
            prev = next;
        }
    }
}

// The Weir. A mechanical ammonite encloses a clockwork iris.
fn spiral(c: &mut City) {
    let point = |i: usize| {
        let a = i as f32 * 0.205;
        let r = 1.75 + 0.84 * a;
        O + vec3(r * a.cos(), r * a.sin(), 1.86 * (a * 0.5).cos())
    };
    for i in 0..60 {
        let p = point(i);
        let q = point(i + 1);
        let r = 0.61 + 0.025 * i as f32;
        c.beam(Alloy, p, q, r * 1.71);
        let axis = (p - O).normalize();
        c.beam(
            if i % 5 == 0 { Pink } else { Blue },
            p + axis * r,
            q + axis * r,
            0.34,
        );
        if i % 2 == 0 {
            for sign in [-1., 1.] {
                let z = Vec3::Z * r * sign;
                c.beam(Ceramic, p + z - axis * r, p + z + axis * r, 0.26);
            }
        }
    }
    ring(c, Ice, O, Vec3::Z, 2.47, 0.4);
    shell(c, Red, O, vec3(1.49, 1.49, 4.11));
    for i in 0..5 {
        let d = radial(i, 5);
        let p = O + Vec3::X * 11.;
        let mid = p + vec3(2., -5., 0.) + d * 3.;
        strut(
            c,
            Blue,
            &[
                p,
                mid,
                mid + vec3(4., -4., 0.) + d * 3.,
                mid + vec3(5.38, 1., 0.) + d * 4.,
            ],
            0.18,
        );
    }
}

fn leviathan(c: &mut City, fossil: bool) {
    let spine = |u: f32| O + vec3(3.5 * (u * 4.).sin(), 2.14 * (u * 5.).sin(), 11. - u * 31.);
    shell(c, Alloy, spine(0.), vec3(4.6, 2.8, 4.5));
    for side in [-1., 1.] {
        shell(
            c,
            Red,
            spine(0.) + vec3(3.36 * side, 0.4, 2.45),
            Vec3::splat(0.84),
        );
        fang(
            c,
            Ceramic,
            spine(0.) + Vec3::X * side * 2.5,
            O + vec3(7.3 * side, -2., 18.),
            1.18,
        );
    }
    for i in 0..16 {
        let t = i as f32 / 16.;
        let p = spine(t);
        let q = spine(t + 1. / 16.);
        c.beam(Carbon, p, q, 1.56 - t * 1.19);
        let w = (PI * (t + 0.12)).sin().max(0.1);
        for s in [-1., 1.] {
            let axis = Vec3::X * s;
            if fossil {
                let base = p + axis * 1.21;
                let a = p + axis * (2.1 + w * 5.5) + Vec3::Y * 2.;
                let b = a + axis * 1.49 - Vec3::Y * (4. + w * 1.83) - Vec3::Z * 2.;
                strut(c, Ceramic, &[p, a, b], 0.69);
                fang(c, Alloy, b, b - axis * 4. - Vec3::Y * 4., 0.59);
                c.beam(Red, base, a + Vec3::Y * 0.44, 0.22);
            } else if i < 10 {
                let corner = O + vec3(20. * s, 7., -3.);
                let tip = corner.lerp(p, (t * 1.1 - 0.36).abs() * 1.47);
                fin(
                    c,
                    if i % 3 == 0 { Window } else { Alloy },
                    p,
                    q,
                    tip,
                    p + Vec3::Y * 1.09,
                );
                c.beam(Blue, p + Vec3::Y * 1.2, tip, 0.24);
                fang(c, Ice, tip, tip - Vec3::Z * (3. + t * 7.), 0.22);
            }
            c.beam(
                Blue,
                p + axis * (1. - t * 0.74),
                q + axis * (1. - t * 0.74),
                0.19,
            );
        }
    }
    let tail = spine(1.);
    for side in [-1., 1.] {
        fin(
            c,
            Alloy,
            tail,
            tail + Vec3::Z * 4.,
            tail + vec3(6.3 * side, 2., -2.),
            tail + Vec3::Y * 0.7,
        );
        c.beam(Ice, tail, tail + vec3(6.3 * side, 2., -2.), 0.27);
    }
}

fn aperture(c: &mut City, choir: bool) {
    let (main, inner) = if choir { (Red, Ice) } else { (Blue, Pink) };
    for (r, w, mat) in [
        (12., 0.85, Carbon),
        (12.93, 0.22, main),
        (9.4, 0.34, Ceramic),
        (4., 0.46, inner),
    ] {
        ring(c, mat, O, Vec3::Z, r, w);
    }
    for i in 0..16 {
        let d = loop_xy(i, 16);
        let u = loop_xy(i + 1, 16);
        let k = O + d * 11.;
        let q = O + u * 4.12;
        if choir {
            let p = O + (d + u) * 4.;
            strut(c, Alloy, &[O + d * 4., p, O + u * 4.], 0.48);
            c.beam(
                if i % 2 == 0 { Ice } else { Violet },
                p,
                O + (d + u) * 6.,
                0.24,
            );
            fang(c, Red, k, k + d * 3.05, 0.54);
        } else {
            fin(c, Alloy, k, q, O + u * 8.3, k + Vec3::Z * 1.37);
            c.beam(main, k + Vec3::Z * 1.37, q, 0.21);
            c.beam(Ceramic, k - Vec3::Z * 1.41, q, 0.26);
        }
    }
    shell(c, Carbon, O, vec3(3.91, 3.91, 4.44));
    for s in [-1., 1.] {
        shell(c, inner, O + Vec3::Z * 3.9 * s, vec3(1.13, 1.91, 0.82));
    }
}

fn arch(c: &mut City, bell: bool) {
    let glow = if bell { Ice } else { Red };
    let foot = O - Vec3::Y * 10.;
    for s in [-1., 1.] {
        for z in [-3.7, 3.7] {
            let base = foot + vec3(s * 10., 0., z);
            let path = [
                base,
                base + Vec3::Y * 11.,
                base + vec3(-2. * s, 17., 0.),
                base + vec3(-6. * s, 21., 0.),
                O + vec3(0., 13.3, z),
            ];
            strut(c, Alloy, &path, 1.48);
            strut(
                c,
                glow,
                &path.map(|p| p + Vec3::Z * z.signum() * 0.84),
                0.22,
            );
            fang(c, Carbon, base + Vec3::Y * 9., base + Vec3::Y * 22., 1.79);
            fang(c, Red, base, base - Vec3::Y * 3.66, 1.14);
            for j in 0..7 {
                let p = base + Vec3::Y * (j as f32 * 1.91);
                c.slab(
                    if j % 2 == 0 { Carbon } else { Ceramic },
                    p,
                    vec3(2.19, 0.34, 2.19),
                );
            }
        }
        for y in [-9., 1., 6.] {
            let p = O + vec3(s * 10., y, 0.);
            c.beam(Carbon, p - Vec3::Z * 4., p + Vec3::Z * 4., 1.5);
        }
    }
    c.beam(Carbon, O + vec3(0., 13., -4.), O + vec3(0., 13., 4.), 1.4);
    if bell {
        let base = O - Vec3::Y * 6.;
        c.beam(Ceramic, O + Vec3::Y * 12.8, O + Vec3::Y * 5., 1.1);
        shell(c, Alloy, O, vec3(4.73, 6.71, 4.73));
        fang(c, Alloy, base, O + Vec3::Y * 6., 7.6);
        for (y, r) in [(-6., 7.76), (-5., 7.24), (-1.5, 4.83), (3., 4.35)] {
            ring(c, glow, O + Vec3::Y * y, Vec3::Y, r, 0.24);
        }
        c.beam(Carbon, base, foot, 0.68);
        shell(c, Red, foot, Vec3::splat(1.91));
    } else {
        ring(c, Violet, O, Vec3::Z, 6.96, 0.26);
        c.beam(Ember, O + Vec3::Y * 12., O - Vec3::Y * 10., 0.79);
        c.beam(glow, O + vec3(-5., 1.5, 0.), O + vec3(5., 1.5, 0.), 0.75);
        for i in 0..6 {
            fang(c, Ice, O, O + loop_xy(i, 6) * 4.3, 0.55);
        }
    }
}

fn choir(c: &mut City, east: bool) {
    let glow = if east { Violet } else { Ice };
    ring(c, glow, O, Vec3::Z, 5., 0.36);
    shell(c, Carbon, O, Vec3::splat(3.7));
    for s in [-1., 1.] {
        shell(c, Red, O + Vec3::Z * s * 3.4, vec3(0.73, 2.1, 0.85));
        let mut last = O;
        for i in 0..11 {
            let t = i as f32 / 10.;
            let x = (5.8 + 13. * t) * s;
            let y = (t * 2.2).sin() * 6. * if east { 1. } else { -1. };
            let base = O + vec3(x, y, -4. * t * t);
            let axis = vec3(s * t * 0.44, 1., 0.);
            let size = 3.55 + 3.5 * (t * 4.2).sin().abs();
            let a = base - axis * size;
            let b = base + axis * size;
            c.beam(Carbon, a, b, 1.31);
            c.beam(Ceramic, last, base, 0.82);
            for z in [-0.71, 0.71] {
                c.beam(glow, a + Vec3::Z * z, b + Vec3::Z * z, 0.155);
            }
            let tip = if east { b } else { a };
            fang(
                c,
                Alloy,
                tip,
                tip + axis * (if east { 1.5 } else { -1.5 }),
                0.7,
            );
            last = base;
        }
    }
}

fn crown(c: &mut City) {
    let band = O - Vec3::Y * 4.3;
    for (h, r, w, m) in [
        (0., 10., 1., Alloy),
        (1.1, 10., 0.26, Ice),
        (-1.1, 10.2, 0.24, Red),
        (4., 11., 0.21, Red),
    ] {
        ring(c, m, band + Vec3::Y * h, Vec3::Y, r, w);
    }
    for i in 0..12 {
        let d = radial(i, 12);
        let root = band + d * 10.;
        let peak = O + d * 14. + Vec3::Y * if i % 2 == 0 { 13.1 } else { 7. };
        let q = O + radial(i + 1, 12) * 10.;
        fin(c, Carbon, root, q, peak, root + d * 1.64);
        c.beam(
            if i % 2 == 0 { Red } else { Ice },
            peak,
            root + d * 1.64,
            0.26,
        );
        fang(
            c,
            Alloy,
            root,
            root - Vec3::Y * (if i % 2 == 0 { 8.3 } else { 4. }),
            1.25,
        );
    }
    shell(c, Ember, O + Vec3::Y * 2.3, Vec3::splat(4.5));
    for s in [-1., 1.] {
        let p = O + vec3(0., 2.1, 4.4 * s);
        ring(c, Ice, p, Vec3::Z, 2.1, 0.25);
        shell(c, Violet, p, vec3(0.64, 1.94, 0.91));
    }
}

pub(super) fn district(city: &mut City, chapter: usize, k: usize, r: f32) {
    // A new local batch prevents the surrounding island's geometry being cloned.
    let mut c = City::new();
    match (chapter, k) {
        (1, 0) => snow(&mut c, false),
        (1, 1) => ferry(&mut c),
        (1, 2) => facets(&mut c, false),
        (1, 3) => rail(&mut c),
        (1, 4) => snow(&mut c, true),
        (1, 5) => facets(&mut c, true),
        (2, 0) => jelly(&mut c, O + Vec3::Y * 6., 1.03, Blue),
        (2, 1) => {
            jelly(&mut c, O + vec3(-9., 4., -3.), 0.79, Red);
            jelly(&mut c, O + vec3(8., 0., 2.), 0.63, Blue);
        }
        (2, 2) => spiral(&mut c),
        (2, 3) => leviathan(&mut c, false),
        (2, 4) => leviathan(&mut c, true),
        (2, 5) => aperture(&mut c, false),
        (3, 0) => arch(&mut c, false),
        (3, 1) => choir(&mut c, false),
        (3, 2) => aperture(&mut c, true),
        (3, 3) => choir(&mut c, true),
        (3, 4) => arch(&mut c, true),
        (3, 5) => crown(&mut c),
        _ => return,
    }
    let scale = (r / 31.).min(1.);
    for (batch, surface) in c.batches.into_iter().zip([
        Carbon, Alloy, Ceramic, Blue, Ice, Red, Pink, Violet, Window, Ember,
    ]) {
        if let Some(mesh) = batch {
            city.add(
                surface,
                O * (1. - scale),
                Quat::IDENTITY,
                mesh.scaled_by(Vec3::splat(scale)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_districts_clear_the_floor_and_fit_their_airspace() {
        for chapter in 1..=3 {
            for k in 0..6 {
                let mut c = City::new();
                district(&mut c, chapter, k, 31.);
                let mut triangles = 0;
                for mesh in c.batches.iter().flatten() {
                    triangles += mesh.indices().unwrap().len() / 3;
                    for &[x, y, z] in mesh
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                        .unwrap()
                        .as_float3()
                        .unwrap()
                    {
                        assert!(
                            (9.0..=39.0).contains(&y) && x.hypot(z) <= 26.,
                            "district {chapter}/{k}"
                        );
                    }
                }
                assert!((1..6000).contains(&triangles));
            }
        }
    }
}
