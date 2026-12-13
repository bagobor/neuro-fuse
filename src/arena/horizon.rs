//! Shared skyline meshes. One atlas-independent set of silhouettes per chapter,
//! with the deck, bridges and main sight lines reserved at placement time.
use super::{Architecture, Seed};
use crate::atlas;
use bevy::{
    asset::RenderAssetUsages, camera::visibility::VisibilityRange, light::NotShadowCaster,
    mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use std::f32::consts::{PI, TAU};

const NIGHT: Vec3 = vec3(0.006, 0.009, 0.026);
const STEEL: Vec3 = vec3(0.043, 0.059, 0.105);
const CYAN: Vec3 = vec3(0.035, 1.78, 3.10);
const ROSE: Vec3 = vec3(3.03, 0.022, 0.53);
const LILAC: Vec3 = vec3(0.89, 0.095, 3.58);
const GOLD: Vec3 = vec3(3.2, 0.72, 0.049);
const MINT: Vec3 = vec3(0.036, 3.06, 1.74);
const COPPER: Vec3 = vec3(0.32, 0.12, 0.046);
const OBSIDIAN: Vec3 = vec3(0.018, 0.005, 0.020);
const RED: Vec3 = vec3(3.72, 0.025, 0.014);

fn radial(angle: f32) -> Vec3 {
    vec3(angle.cos(), 0., -angle.sin())
}

// Flat shading, haze at the foot of each tower and HDR trim share one draw.
#[derive(Default)]
struct Form {
    pos: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Form {
    fn face(&mut self, tint: Vec3, pts: &[Vec3]) {
        let normal = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
        if normal == Vec3::ZERO {
            return;
        }
        let shade = if tint.max_element() > 0.50 {
            1.
        } else {
            0.86 + normal.dot(vec3(-0.28, 0.39, 0.18))
        };
        let first = self.pos.len() as u32;
        for p in pts {
            let value = tint * shade * (1. + p.y * 0.016).clamp(0.12, 1.20);
            self.pos.push(p.to_array());
            self.normal.push(normal.to_array());
            self.colors.push(value.extend(1.).to_array());
        }
        for i in 2..pts.len() as u32 {
            self.indices.extend([first, first + i - 1, first + i]);
        }
    }

    fn plate(&mut self, p: Vec3, u: Vec3, v: Vec3, color: Vec3) {
        let (a, b) = (u * 0.5, v * 0.5);
        self.face(color, &[p - a - b, p + a - b, p + a + b, p - a + b]);
    }

    fn loft(&mut self, low: &[Vec3], high: &[Vec3], color: Vec3) {
        for i in 0..low.len() {
            let j = (i + 1) % low.len();
            self.face(color, &[low[i], low[j], high[j], high[i]]);
        }
    }

    // Close both ends of the tapered shaft so it reads from any angle.
    fn pipe(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, n: usize, c: Vec3) {
        let dir = (b - a).normalize();
        let u = dir.any_orthonormal_vector();
        let v = dir.cross(u);
        let ring = |p: Vec3, radius: f32| {
            (0..n)
                .map(|i| {
                    let t = TAU * i as f32 / n as f32;
                    p + (u * t.cos() + v * t.sin()) * radius
                })
                .collect::<Vec<_>>()
        };
        let mut lo = ring(a, r);
        let hi = ring(b, s);
        self.loft(&lo, &hi, c);
        lo.reverse();
        self.face(c, &lo);
        self.face(c, &hi);
    }

    fn line(&mut self, a: Vec3, b: Vec3, width: f32, c: Vec3) {
        self.pipe(a, b, width, width, 4, c);
    }

    fn prism(&mut self, p: Vec3, size: Vec3, c: f32, tint: Vec3) {
        let (w, d) = (size.x * 0.5, size.z * 0.5);
        let ring = [
            (-w + c, d),
            (w - c, d),
            (w, d - c),
            (w, -d + c),
            (w - c, -d),
            (-w + c, -d),
            (-w, -d + c),
            (-w, d - c),
        ];
        let mut low = ring.map(|(x, z)| p + vec3(x, -size.y * 0.5, z));
        let high = low.map(|v| v + Vec3::Y * size.y);
        self.loft(&low, &high, tint);
        low.reverse();
        self.face(tint * 0.6, &low);
        self.face(tint * 1.28, &high);
    }

    fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

fn city(form: &mut Form, rng: &mut Seed, variant: usize) {
    let tint = [CYAN, ROSE, LILAC, CYAN, ROSE, GOLD][variant % 6];
    let edge = [ROSE, CYAN, CYAN, LILAC, GOLD, CYAN][variant % 6];
    let w = rng.range(4.4, 6.4);
    let center = vec3(0., -172., 0.);
    form.prism(center, vec3(2. * w, 426., 2. * w), 1.02, NIGHT);
    let step = rng.range(-2., 2.);
    form.prism(
        vec3(step, 43., 0.),
        vec3(1.49 * w, 6., 1.51 * w),
        0.74,
        STEEL * 0.46,
    );
    form.prism(
        vec3(step, 46., 0.),
        vec3(1.46 * w, 0.26, 1.48 * w),
        0.71,
        tint * 0.28,
    );
    form.prism(vec3(step, 47.45, 0.), vec3(w, 2.71, w), 0.65, NIGHT);
    for _ in 0..2 + variant % 3 {
        let p = vec3(
            step + rng.range(-0.34, 0.34) * w,
            48.5,
            rng.range(-1.5, 1.5),
        );
        let q = p + Vec3::Y * rng.range(2.5, 12.);
        form.pipe(p, q, 0.19, 0.045, 5, STEEL);
        form.pipe(q, q + Vec3::Y * 0.38, 0.18, 0.10, 5, ROSE);
    }
    if variant % 3 == 1 {
        let base = vec3(step, 46., 0.);
        let mast = base + Vec3::Y * 14.;
        form.pipe(base, mast, w * 0.49, 0.56, 8, STEEL * 0.74);
        for (height, r) in [(1.2, 0.65), (4., 0.50), (6.1, 0.35)] {
            form.pipe(
                base + Vec3::Y * height,
                base + Vec3::Y * (height + 0.28),
                w * r,
                w * r,
                12,
                edge * 0.57,
            );
        }
        form.pipe(mast, mast + Vec3::Y * 9., 0.15, 0.042, 6, edge);
    } else if variant.is_multiple_of(3) {
        // Hoist frame, with a luminous diagonal rising above the parapet.
        for sign in [-1., 1.] {
            let p = vec3(sign * (w - 0.41), 40.7, 0.);
            let top = vec3(sign * (w - 0.41), if sign > 0. { 49. } else { 58. }, 0.);
            form.prism((p + top) * 0.5, vec3(0.76, top.y - p.y, 2.8), 0.22, STEEL);
            form.line(p + Vec3::Z * 1.44, top + Vec3::Z * 1.44, 0.078, tint);
        }
        form.line(
            vec3(0.41 - w, 58., 0.),
            vec3(w - 0.41, 49., 0.),
            0.39,
            STEEL,
        );
        form.line(
            vec3(0.41 - w, 58., 0.41),
            vec3(w - 0.41, 49., 0.41),
            0.093,
            tint,
        );
    }
    if variant.is_multiple_of(2) {
        let shaft = vec3(
            if variant == 2 { -w * 0.8 } else { w * 0.8 },
            -12.,
            w * 0.45,
        );
        form.prism(shaft, vec3(w * 0.92, 82., w * 1.04), 0.65, STEEL * 0.42);
        for j in 0..8 {
            form.prism(
                shaft + Vec3::Y * (41. - j as f32 * 3.8),
                vec3(w * 0.94, 0.23, w * 1.07),
                0.74,
                if j % 3 == 0 { tint * 0.32 } else { NIGHT },
            );
        }
    }
    for i in 0..4 {
        let normal = radial(i as f32 * PI * 0.5);
        let right = Vec3::Y.cross(normal);
        let face = |x: f32, y: f32, d: f32| normal * (w + d) + right * x + Vec3::Y * y;
        let ad = match variant {
            0 => i == 2,
            2 => i == 0,
            _ => (i + 2 * variant).is_multiple_of(6),
        };
        let strip = if i % 2 == 0 { edge } else { tint };
        form.plate(
            face(0., 40.2, 0.08),
            right * (2. * w - 2.1),
            Vec3::Y * 0.18,
            strip,
        );
        form.plate(
            face(-w + 1.31, 12., 0.085),
            right * 0.22,
            Vec3::Y * 56.,
            tint * 0.69,
        );
        form.plate(
            face(-w + 1.79, 21., 0.055),
            right * 0.36,
            Vec3::Y * 37.,
            STEEL * 0.87,
        );
        let bands = if variant % 3 == 1 { 4 } else { 6 };
        let pitch = (2. * w - 3.4) / bands as f32;
        for k in 0..43 {
            let y = 38.7 - k as f32 * 1.22;
            if ad && (6.0..30.0).contains(&y) {
                continue;
            }
            if k % 8 == 0 {
                form.plate(
                    face(0., y, 0.04),
                    right * (2. * w - 2.12),
                    Vec3::Y * 0.38,
                    STEEL * 0.85,
                );
                continue;
            }
            for j in 0..bands {
                if rng.unit() < 0.49 {
                    continue;
                }
                let x = 2.23 - w + (j as f32 + 0.5) * pitch;
                let color = if (j + k) % 17 == 0 {
                    GOLD * 0.23
                } else if (variant + i).is_multiple_of(2) {
                    CYAN * rng.range(0.045, 0.39)
                } else {
                    strip * rng.range(0.03, 0.21)
                };
                form.plate(
                    face(x, y, 0.049),
                    right * pitch * 0.77,
                    Vec3::Y * rng.range(0.18, 0.41),
                    color,
                );
            }
        }
        for row in 0..19 {
            let y = -15.6 - row as f32 * 2.25;
            let length = 0.52 * w + (row % 3) as f32;
            form.plate(
                face(-0.62, y, 0.088),
                right * length,
                Vec3::Y * 0.13,
                if row % 6 == 0 {
                    strip * 0.26
                } else {
                    STEEL * 1.1
                },
            );
        }
        form.plate(
            face(w - 1.28, -15.7, 0.09),
            right * 0.084,
            Vec3::Y * 74.,
            edge * 0.45,
        );
        if !ad {
            continue;
        }
        let pad = |x: f32, y: f32| face(x + 0.47, y, 0.18);
        form.plate(
            face(0.47, 18., 0.11),
            right * 5.8,
            Vec3::Y * 23.,
            strip * 0.055,
        );
        for sign in [-1., 1.] {
            form.plate(pad(2.75 * sign, 18.), right * 0.116, Vec3::Y * 22.3, strip);
        }
        // Backlit vertical stencils. The three graphics are NF, 04 and an eye.
        let glyphs = [
            [17, 25, 21, 19, 17, 0, 31, 16, 30, 16, 16],
            [14, 17, 17, 17, 14, 0, 18, 18, 31, 2, 2],
            [4, 14, 17, 21, 17, 14, 4, 0, 31, 0, 31],
        ];
        for (row, mask) in glyphs[(variant / 2) % 3].iter().enumerate() {
            for column in 0..5 {
                if mask & (16 >> column) != 0 {
                    form.plate(
                        pad((column as f32 - 2.) * 0.82, 25.8 - row as f32 * 1.47),
                        right * 0.79,
                        Vec3::Y * 1.41,
                        strip,
                    );
                }
            }
        }
        for n in 0..7 {
            form.plate(
                pad(-1.88 + n as f32 * 0.63, 8.21),
                right * 0.37,
                Vec3::Y * 0.45,
                edge * 0.62,
            );
        }
    }
}

fn foundry(form: &mut Form, rng: &mut Seed, variant: usize) {
    let stone = vec3(0.012, 0.040, 0.042);
    // Columnar basalt with sheared faces, unequal caps and bright mineral seams.
    let cooling = variant.is_multiple_of(3);
    for j in 0..if cooling { 6 } else { 11 } {
        let angle = TAU * j as f32 / 9. + rng.range(-0.27, 0.27);
        let axis = radial(angle);
        let center = axis * rng.range(3.6, 7.8);
        let peak = if cooling {
            rng.range(-11., 6.)
        } else {
            rng.range(8., 45.)
        };
        let radius = rng.range(1.7, 3.8);
        let disc = |height: f32, scale: f32, lean: f32| {
            std::array::from_fn::<_, 6, _>(|i| {
                let u = radial(angle + TAU * i as f32 / 6.);
                center + axis * lean + u * radius * scale + Vec3::Y * (height + u.x * scale * 2.1)
            })
        };
        let base = disc(-334., 1.19, -0.57);
        let root = disc(if cooling { -27. } else { -17. }, 1.06, 0.72);
        let joint = disc(if cooling { -22. } else { -13. }, 0.96, 0.19);
        let shoulder = disc(if cooling { peak - 7. } else { peak * 0.24 }, 1.08, 0.28);
        let mid = disc(if cooling { peak - 4. } else { peak * 0.45 }, 1., 0.);
        let cap = disc(peak, 0.62, rng.range(-2., 1.7));
        let c = stone * rng.range(0.64, 2.3);
        form.loft(&base, &root, c);
        form.loft(&root, &joint, c * 1.34);
        form.loft(&joint, &shoulder, c * 0.74);
        form.loft(&shoulder, &mid, c * 1.28);
        form.loft(&mid, &cap, c);
        form.face(c * 1.6, &cap);
        if !cooling && j % 2 == 0 {
            let seam = [root[0], joint[0], shoulder[0], mid[0], cap[0]];
            for segment in seam.windows(2) {
                form.line(segment[0], segment[1], 0.075, MINT * 0.72);
            }
            // Suspended strands wind out from a cap and converge near the lower ledge.
            let point = |step: usize| {
                let u = step as f32 / 8.;
                let ripple = (u * 6.3 + variant as f32).sin();
                cap[0].lerp(root[0], u)
                    + (axis * 2.2 + Vec3::Y.cross(axis) * ripple * 1.6) * (u * PI).sin()
            };
            for k in 0..8 {
                form.line(
                    point(k),
                    point(k + 1),
                    0.032,
                    if j == 0 { GOLD * 0.73 } else { MINT * 0.26 },
                );
            }
        }
    }
    if !cooling {
        for i in 0..5 {
            let p = radial(i as f32 * 2.43) * rng.range(0.5, 3.8);
            let q = p + vec3(rng.range(-3., 3.), rng.range(22., 54.), rng.range(-2., 2.));
            form.pipe(
                p - Vec3::Y * 335.,
                q,
                4.,
                1.22,
                6,
                stone * rng.range(1., 3.),
            );
            form.pipe(q, q + Vec3::Y * 1.7, 1.23, 0.18, 6, stone * 2.2);
        }
        return;
    }
    // A lower service gallery, vents and paired return mains below the rim.
    for j in 0..12 {
        let axis = radial(TAU * j as f32 / 12.);
        let across = Vec3::Y.cross(axis);
        for k in 0..7 {
            let y = 3.9 + k as f32 * 0.38;
            let a = axis * (8.45 - y * 0.16) + Vec3::Y * y;
            form.plate(
                a,
                across * 1.78,
                Vec3::Y * 0.24,
                if k == 4 && j % 2 == 0 {
                    GOLD * 0.7
                } else {
                    NIGHT
                },
            );
        }
        if j % 3 == 1 {
            let bottom = axis * 10.57 - Vec3::Y * 24.;
            let elbow = axis * 10.57 + Vec3::Y * 8.;
            for offset in [-0.39, 0.39] {
                let delta = across * offset;
                form.pipe(bottom + delta, elbow + delta, 0.31, 0.31, 6, COPPER * 0.8);
                form.pipe(
                    elbow + delta,
                    axis * 6.72 + Vec3::Y * 11. + delta,
                    0.32,
                    0.32,
                    6,
                    COPPER,
                );
                form.pipe(
                    bottom + delta,
                    axis * 7.98 - Vec3::Y * 26. + delta,
                    0.31,
                    0.31,
                    6,
                    COPPER,
                );
                for y in [0., 1.1, 8., 16., 27., 31.] {
                    let a = bottom + delta + Vec3::Y * y;
                    form.pipe(
                        a,
                        a + Vec3::Y * 0.24,
                        0.36,
                        0.36,
                        6,
                        if y == 16. { MINT } else { STEEL },
                    );
                }
            }
        }
    }
    let profile = [
        (-338., 8.3),
        (-12., 8.7),
        (0., 8.3),
        (13., 6.2),
        (23., 4.9),
        (32., 5.2),
        (42., 6.6),
        (46., 7.1),
    ];
    for (j, pair) in profile.windows(2).enumerate() {
        let [(y, r), (h, s)] = [pair[0], pair[1]];
        form.pipe(
            Vec3::Y * y,
            Vec3::Y * h,
            r,
            s,
            16,
            COPPER * if j % 3 == 1 { 0.62 } else { 0.43 },
        );
        for i in 0..12 {
            let axis = radial(i as f32 * TAU / 12.);
            let light = i % 4 == 0;
            form.line(
                axis * (r + 0.12) + Vec3::Y * y,
                axis * (s + 0.12) + Vec3::Y * h,
                if light { 0.13 } else { 0.22 },
                if light { MINT * 0.84 } else { COPPER * 0.82 },
            );
        }
    }
    for (y, r) in [
        (-26., 8.86),
        (-25., 8.86),
        (-14., 8.85),
        (-8., 8.8),
        (1., 8.6),
        (14., 6.5),
        (28., 5.6),
        (41., 6.9),
        (44.5, 7.4),
        (46., 7.65),
    ] {
        form.pipe(Vec3::Y * (y - 0.71), Vec3::Y * y, r, r, 20, stone * 1.3);
        form.pipe(
            Vec3::Y * y,
            Vec3::Y * (y + 0.17),
            r,
            r,
            20,
            if y > 36. { GOLD } else { MINT },
        );
    }
    form.pipe(Vec3::Y * 46.18, Vec3::Y * 46.52, 6.98, 6.87, 20, COPPER);
    form.pipe(Vec3::Y * 46.54, Vec3::Y * 46.57, 6.44, 6.44, 20, MINT * 0.7);
    for i in 0..6 {
        let u = radial(i as f32 * TAU / 6.);
        let p = u * 8.1 + Vec3::Y * 36.;
        form.line(u * 4.7 + Vec3::Y * 38.1, p, 0.44, COPPER);
        form.line(p, p - Vec3::Y * 18., 0.46, stone);
        form.line(p - Vec3::Y * 18., u * 5.9 + Vec3::Y * 14., 0.43, COPPER);
        form.line(p + u * 0.45, p - Vec3::Y * 16., 0.082, GOLD * 0.7);
    }
}

fn cathedral(form: &mut Form, rng: &mut Seed, variant: usize) {
    let trim = if variant % 3 == 1 { ROSE } else { RED };
    let dark = vec3(0.085, 0.022, 0.052);
    // Unmoored keels end in long, irregular talons below the walking plane.
    for i in 0..8 {
        let root = radial(i as f32 * TAU / 8.) * rng.range(1.6, 5.6);
        let tip = root * 0.51 - Vec3::Y * rng.range(16., 46.);
        form.pipe(
            tip,
            root + Vec3::Y * rng.range(0., 6.),
            0.11,
            3.6,
            5,
            OBSIDIAN * rng.range(0.61, 2.5),
        );
        if i % 3 == 1 {
            form.line(
                tip + root.normalize() * 0.18,
                root + root.normalize() * 3.95,
                0.07,
                RED * 0.84,
            );
        }
    }
    for j in 0..if variant.is_multiple_of(3) { 3 } else { 5 } {
        let axis = radial(
            (j as f32 - 1.) * PI * 0.5
                + if variant.is_multiple_of(3) {
                    PI * 0.25
                } else {
                    0.
                },
        );
        let p = if j == 0 { Vec3::ZERO } else { axis * 6.3 };
        let h = if j == 0 {
            if variant % 3 == 1 { 23. } else { 34. }
        } else if variant % 3 == 1 {
            rng.range(18., 34.)
        } else {
            rng.range(7., 23.)
        };
        let r = if j == 0 { 4.8 } else { 1.63 };
        let crown = p + Vec3::Y * h;
        form.pipe(p - Vec3::Y * 3.5, crown, r, r * 0.94, 8, OBSIDIAN * 1.24);
        form.pipe(
            crown - Vec3::Y * 0.43,
            crown + Vec3::Y * 0.2,
            r * 1.06,
            r * 1.06,
            8,
            trim * 0.43,
        );
        form.pipe(
            crown + Vec3::Y * 0.21,
            crown + Vec3::Y * 0.83,
            r * 1.08,
            r * 1.08,
            8,
            dark,
        );
        let finial = crown + Vec3::Y * (r * 3.1 + 3.);
        form.pipe(
            crown + Vec3::Y * 0.83,
            finial,
            r * 1.03,
            0.11,
            8,
            OBSIDIAN * 1.52,
        );
        form.line(finial, finial + Vec3::Y * 1.88, 0.084, trim);
        for i in 0..4 {
            let dir = radial(i as f32 * 0.5 * PI);
            let u = Vec3::Y.cross(dir);
            let q = crown + dir * r;
            let q1 = q - Vec3::Y * (0.16 * h);
            let bottom = q - Vec3::Y * (0.84 * h);
            let gap = 0.16 * r * u;
            let light = trim * if i == j % 4 { 0.72 } else { 0.34 };
            form.face(light, &[bottom - gap, bottom + gap, q1 + gap, q1 - gap]);
            form.face(light, &[q1 - gap, q1 + gap, q - Vec3::Y * 0.05 * h]);
            if j == 0 {
                form.line(bottom, q1, 0.091, OBSIDIAN);
                // Gothic window mullions, split lancets and small outer pinnacles.
                let fin = crown + dir * 5.4;
                form.pipe(fin - Vec3::Y * 2., fin + Vec3::Y * 7.1, 0.79, 0.06, 5, dark);
                form.line(fin + Vec3::Y * 2., fin + Vec3::Y * 6.9, 0.075, GOLD);
                for sign in [-1., 1.] {
                    let col = gap * sign * 1.43;
                    form.line(bottom + col, q1 + col, 0.145, dark);
                    form.line(q1 + col, q, 0.147, dark);
                    let start = bottom + col + dir * 0.084;
                    form.line(start, start + Vec3::Y * (h * 0.55), 0.041, GOLD * 0.82);
                }
                for k in 1..5 {
                    let start = bottom + Vec3::Y * (k as f32 * h * 0.051) + dir * 0.11;
                    form.line(start - gap, start + gap, 0.09, OBSIDIAN);
                }
                let start = dir * 7.4 + Vec3::Y * 3.;
                let mid = dir * 7.05 + Vec3::Y * 10.;
                form.line(start, mid, 0.35, dark);
                form.line(mid, dir * 4.2 + Vec3::Y * 17., 0.31, dark);
            }
        }
    }
    if variant.is_multiple_of(2) {
        // An incomplete halo faces the nearest island. Dark segments carry fine hot edges.
        let p = vec3(0., rng.range(22., 31.), 7.43);
        let radius = rng.range(8.2, 11.3);
        let rot = Quat::from_rotation_x(rng.range(-0.39, 0.23));
        let ring = |j: usize, r: f32| {
            let angle = j as f32 * TAU / 42.;
            p + rot * vec3(angle.cos() * r, angle.sin() * r, 0.)
        };
        for j in 0..42 {
            if rng.unit() < 0.17 {
                continue;
            }
            form.line(ring(j, radius), ring(j + 1, radius), 0.39, dark);
            form.line(
                ring(j, radius + 0.42),
                ring(j + 1, radius + 0.42),
                0.093,
                trim,
            );
            if j % 3 == 0 {
                form.line(ring(j, radius - 0.47), ring(j, radius - 1.42), 0.12, GOLD);
            }
        }
    } else {
        let p = vec3(0., 26., 7.98);
        for dir in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
            let far = if dir == Vec3::NEG_Y { 14. } else { 7.5 };
            form.pipe(p + dir * 0.65, p + dir * far, 1.32, 0.52, 5, dark);
            form.line(
                p + Vec3::Z * 1.35,
                p + dir * far + Vec3::Z * 0.58,
                0.115,
                GOLD,
            );
            form.pipe(
                p + dir * (far + 1.2),
                p + dir * (far + 3.8),
                0.55,
                0.04,
                5,
                trim * 0.63,
            );
        }
    }
    for _ in 0..13 {
        let p = radial(rng.range(0., TAU)) * rng.range(7., 12.) + Vec3::Y * rng.range(-18., 25.);
        let tip = p + vec3(0.8, rng.range(1., 4.), 0.);
        form.pipe(
            p,
            tip,
            rng.range(0.3, 0.95),
            0.058,
            4,
            if rng.unit() < 0.16 { trim * 0.62 } else { dark },
        );
    }
}

// Span a pair of towers with two rapid-transit lines, or a sagging pipe bundle.
// Local X is along the span. The control points don't depend on the chapter path.
fn span(chapter: usize) -> Form {
    let mut m = Form::default();
    let rail = chapter == 1;
    let path = |i: usize, offset: f32| {
        let u = i as f32 / 18.;
        vec3(
            80. * (u - 0.5),
            if rail { 2.6 } else { -8.5 } * (PI * u).sin(),
            if rail {
                4.4 * (u * PI).sin() + offset
            } else {
                offset
            },
        )
    };
    for i in 0..18 {
        let p = path(i, 0.);
        let q = path(i + 1, 0.);
        if rail {
            m.line(p, q, 0.66, NIGHT);
            for side in [-1., 1.] {
                m.line(
                    path(i, side * 0.67),
                    path(i + 1, side * 0.67),
                    0.089,
                    if side > 0. { CYAN } else { ROSE },
                );
            }
            if (4..8).contains(&i) {
                m.line(p + Vec3::Y * 0.91, q + Vec3::Y * 0.91, 0.63, STEEL);
                for k in 0..3 {
                    let t = k as f32 / 3.;
                    m.line(
                        p.lerp(q, t) + vec3(0., 1., 0.62),
                        p.lerp(q, t + 0.24) + vec3(0., 1., 0.62),
                        0.086,
                        GOLD,
                    );
                }
            }
        } else {
            m.pipe(p, q, 0.88, 0.88, 8, COPPER * 0.66);
            m.pipe(
                p,
                p.lerp(q, 0.137),
                1.04,
                1.04,
                8,
                if i % 4 == 0 { MINT } else { STEEL },
            );
            for side in [-1., 1.] {
                let a = path(i, side * 1.4);
                let b = path(i + 1, side * 1.4);
                m.line(a, b, 0.18, if side > 0. { MINT * 0.61 } else { COPPER });
            }
        }
    }
    m
}

#[derive(Clone, Copy)]
struct Site {
    p: Vec2,
    radius: f32,
    height: f32,
    yaw: f32,
    variant: usize,
}

const VARIANTS: usize = 12;

fn sites(chapter: usize) -> Vec<Site> {
    let world = atlas::world(chapter);
    let mut rng = Seed(0x84ad5681 ^ chapter as u32);
    let mut sites: Vec<Site> = Vec::new();
    let lo = world.nodes.iter().map(|n| n.p).reduce(Vec2::min).unwrap() - Vec2::splat(190.);
    let hi = world.nodes.iter().map(|n| n.p).reduce(Vec2::max).unwrap() + Vec2::splat(190.);
    let pitch = [0., 25., 29., 33.][chapter];
    let mut plant = |p: Vec2, r: f32, h: f32, yaw_delta: f32, variant: usize| {
        let Some(nearest) = world
            .nodes
            .iter()
            .min_by(|a, b| p.distance_squared(a.p).total_cmp(&p.distance_squared(b.p)))
        else {
            return;
        };
        let dist = p.distance(nearest.p);
        if dist > 192.
            || world
                .nodes
                .iter()
                .any(|n| p.distance_squared(n.p) < (n.r + r + 8.).powi(2))
        {
            return;
        }
        if world.edges.iter().any(|e| {
            let a = world.nodes[e.a].p;
            let ab = world.nodes[e.b].p - a;
            let foot = a + ab * ((p - a).dot(ab) / ab.length_squared()).clamp(0., 1.);
            p.distance_squared(foot) < (e.w + r + 9.).powi(2)
        }) {
            return;
        }
        if sites
            .iter()
            .any(|s| s.p.distance_squared(p) < (s.radius + r + 0.8).powi(2))
        {
            return;
        }
        // Step the skyline down under the moon and the first landmark.
        let d = -p.y;
        let portal = d > 0.
            && d < 351.
            && (p.x.abs() < r + 0.17 * d
                || match chapter {
                    3 => (p.x + 0.248 * d).abs() < r + 0.219 * d,
                    _ => (p.x - 0.36 * d).abs() < r + 0.153 * d,
                });
        let height = if portal {
            h.min(0.043 * d - 2. - (p.x * 0.12).cos() * 4.)
        } else {
            h.min(1.23 * dist)
        };
        let dir = nearest.p - p;
        let yaw = dir.x.atan2(dir.y) + yaw_delta;
        sites.push(Site {
            p,
            radius: r,
            height,
            yaw,
            variant,
        });
    };
    for (i, (x, z, r, h)) in [
        (-49., -57., 10., 48.),
        (47., -43., 9., 32.),
        (-68., -103., 13., 83.),
        (79., -108., 12., 69.),
        (-114., -174., 14., 58.),
        (139., -141., 13., 99.),
    ]
    .into_iter()
    .enumerate()
    {
        plant(vec2(x, z), r, h, 0., [0, 2, 3, 6, 5, 9][i]);
    }
    for iz in 0..((hi.y - lo.y) / pitch).ceil() as usize {
        for ix in 0..((hi.x - lo.x) / pitch).ceil() as usize {
            let p = lo
                + vec2(
                    ix as f32 + rng.range(-0.31, 0.31),
                    iz as f32 + rng.range(-0.31, 0.31),
                ) * pitch;
            let radius = pitch * rng.range(0.246, 0.48);
            let h = if rng.unit() < 0.26 {
                rng.range(-19., 6.)
            } else {
                rng.range(13., 94.)
            };
            plant(
                p,
                radius,
                h,
                rng.range(-0.64, 0.64),
                rng.0 as usize % VARIANTS,
            );
        }
    }
    sites
}

fn place(
    c: &mut Commands,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    transform: Transform,
) {
    c.spawn((
        Architecture,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        transform,
        VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: 330.0..336.0,
            use_aabb: false,
        },
        NotShadowCaster,
    ));
}

pub(super) fn build(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    chapter: usize,
) {
    let mut rng = Seed(0x38d08c41 ^ chapter as u32);
    let paint = mats.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        ..default()
    });
    let models: [_; VARIANTS] = std::array::from_fn(|i| {
        let mut f = Form::default();
        match chapter {
            1 => city(&mut f, &mut rng, i),
            2 => foundry(&mut f, &mut rng, i),
            _ => cathedral(&mut f, &mut rng, i),
        }
        let mut radius = 0_f32;
        let mut top = 0_f32;
        for &[x, y, z] in &f.pos {
            radius = radius.max(x.hypot(z));
            top = top.max(y);
        }
        (meshes.add(f.finish()), radius, top)
    });
    let field = sites(chapter);
    for site in &field {
        let (mesh, r, h) = &models[site.variant];
        let xz = site.radius / r;
        let sy = if chapter == 3 {
            0.65 + 0.63 * xz
        } else {
            ((site.height + 44.) / (h + 44.)).max(0.63)
        };
        let base = site.height - sy * h;
        place(
            commands,
            mesh,
            &paint,
            Transform::from_xyz(site.p.x, base, site.p.y)
                .with_rotation(Quat::from_rotation_y(site.yaw))
                .with_scale(vec3(xz, sy, xz)),
        );
    }
    if chapter == 3 {
        return;
    }
    let link = meshes.add(span(chapter).finish());
    let mut connected = vec![false; field.len()];
    for (i, site) in field.iter().enumerate() {
        if connected[i] || site.height < 9. || !i.is_multiple_of(3) {
            continue;
        }
        let partner = field.iter().enumerate().skip(i + 1).find(|(j, q)| {
            let d = site.p.distance(q.p);
            !connected[*j] && q.height > 9. && (49.0..96.0).contains(&d)
        });
        let Some((j, other)) = partner else {
            continue;
        };
        connected[j] = true;
        let mid = (site.p + other.p) * 0.5;
        let d = other.p - site.p;
        let sy = if chapter == 1 { 1. } else { 1.4 };
        let above = site.height.min(other.height) > 38.
            && site.p.x.signum() == other.p.x.signum()
            && i.is_multiple_of(6)
            && (0..=10).all(|k| {
                let p = site.p.lerp(other.p, k as f32 * 0.1);
                let depth = -p.y;
                depth <= 0.
                    || depth > 330.
                    || (p.x.abs() > depth * 0.22 + 6.
                        && (p.x - depth * 0.36).abs() > 0.18 * depth + 6.)
            });
        let altitude = match (above, chapter) {
            (true, 1) => 19.,
            (true, _) => 32.,
            (false, 1) => -10.,
            _ => -6.,
        };
        place(
            commands,
            &link,
            &paint,
            Transform::from_xyz(mid.x, altitude, mid.y)
                .with_rotation(Quat::from_rotation_y((-d.y).atan2(d.x)))
                .with_scale(vec3(d.length() / 80., sy, 1.)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skyline_clears_every_island_and_bridge() {
        for chapter in 1..=3 {
            let world = atlas::world(chapter);
            let field = sites(chapter);
            assert!(!field.is_empty());
            for site in field {
                for n in &world.nodes {
                    assert!(site.p.distance(n.p) >= n.r + site.radius + 7.99);
                }
                for edge in &world.edges {
                    let a = world.nodes[edge.a].p;
                    let axis = world.nodes[edge.b].p - a;
                    let t = ((site.p - a).dot(axis) / axis.length_squared()).clamp(0., 1.);
                    assert!(site.p.distance(a + t * axis) >= edge.w + site.radius + 8.99);
                }
            }
        }
    }
}
