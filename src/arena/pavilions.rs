//! Covered spans in bridge-local space. Only the upper vault crosses the walkable width.
use super::*;

pub(super) fn gallery(city: &mut City, chapter: usize, index: usize, w: f32, len: f32) {
    let route = index / 3;
    let mut rng = Seed(0xb3ad41 ^ (route as u32).wrapping_mul(0xa351b331));
    let bays = ((len / 10.5).round() as usize).clamp(3, 5);
    let mut hall = Hall {
        c: city,
        w,
        length: len - 0.3,
        bays,
    };
    match (chapter, route % 2) {
        (1, 1) => hall.arcade(&mut rng),
        (1, _) => hall.temple(),
        (2, 1) => hall.conservatory(&mut rng),
        (2, _) => hall.sluice(),
        (_, 1) => hall.transept(),
        _ => hall.ossuary(),
    }
}

struct Hall<'a> {
    c: &'a mut City,
    w: f32,
    length: f32,
    bays: usize,
}

fn facet(c: &mut City, mat: Surface, a: Vec3, b: Vec3, thickness: f32, depth: f32) {
    let v = b - a;
    c.add(
        mat,
        (a + b) * 0.5,
        Quat::from_rotation_z(v.y.atan2(v.x)),
        Cuboid::new(v.length() + 0.013, thickness, depth).into(),
    );
}

// A polygonal rosette lies in a transverse frame, visible from either approach.
fn rose(c: &mut City, center: Vec3, r: f32, tint: Surface) {
    let petal = |i: f32, rho: f32| {
        let a = i * PI / 4.;
        center + vec3(a.sin(), a.cos(), 0.) * (r * rho)
    };
    for i in 0..8 {
        let t = i as f32;
        c.beam(Alloy, petal(t, 1.05), petal(t + 1., 1.05), r * 0.115);
        c.beam(tint, petal(t, 0.94), petal(t + 1., 0.94), r * 0.039);
        let inner = petal(t, 0.241);
        let outer = petal(t + 0.5, 0.854);
        c.beam(Ember, inner, outer, r * 0.062);
        c.beam(Ember, outer, petal(t + 1., 0.241), r * 0.062);
    }
    c.add(
        tint,
        center,
        Quat::from_rotation_z(PI * 0.25),
        Cuboid::new(r * 0.246, r * 0.246, r * 0.18).into(),
    );
}

impl Hall<'_> {
    fn step(&self) -> f32 {
        (self.length - 1.51) / self.bays as f32
    }
    fn at(&self, i: f32) -> f32 {
        (i - self.bays as f32 * 0.5) * self.step()
    }

    // Distance from centerline, height and panel finish for half the roof.
    fn canopy(&mut self, profile: &[(f32, f32, Surface)]) {
        for pair in profile.windows(2) {
            let (x, y, _) = pair[0];
            let (u, v, surface) = pair[1];
            for s in [-1., 1.] {
                facet(
                    self.c,
                    surface,
                    vec3(x * s, y, 0.),
                    vec3(u * s, v, 0.),
                    0.224,
                    self.length,
                );
            }
        }
    }

    fn ribs(&mut self, z: f32, profile: &[(f32, f32, Surface)], depth: f32) {
        for pair in profile.windows(2) {
            let (x, y, _) = pair[0];
            let (u, v, _) = pair[1];
            for s in [-1., 1.] {
                facet(
                    self.c,
                    Alloy,
                    vec3(s * x, y - 0.25, z),
                    vec3(s * u, v - 0.25, z),
                    0.324,
                    depth,
                );
            }
        }
    }

    fn arcade(&mut self, rng: &mut Seed) {
        let w = self.w;
        let roof = [
            (0., 11.1, Carbon),
            (0.22 * w, 11.1, Alloy),
            (0.46 * w, 11.1, Carbon),
            (w + 0.72, 10.18, Carbon),
        ];
        self.canopy(&roof);
        for s in [-1., 1.] {
            self.c.slab(
                Violet,
                vec3(s * w * 0.299, 10.959, 0.),
                vec3(0.081, 0.069, self.length),
            );
            self.c.slab(
                Carbon,
                vec3(s * (w + 2.19), 4.92, 0.),
                vec3(0.48, 10.31, self.length),
            );
            self.c.slab(
                Alloy,
                vec3(s * (w + 1.21), 0.496, 0.),
                vec3(1.95, 1., self.length),
            );
            self.c.slab(
                Window,
                vec3(s * (w + 0.197), 0.85, 0.),
                vec3(0.036, 0.062, self.length),
            );
        }
        for i in 0..=self.bays {
            let z = self.at(i as f32);
            self.ribs(z, &roof, 0.38);
            self.c
                .slab(Window, vec3(0., 10.65, z), vec3(w * 0.604, 0.076, 0.191));
            for s in [-1., 1.] {
                let x = s * (w + 0.49);
                self.c
                    .slab(Alloy, vec3(x, 5.01, z), vec3(0.75, 10.39, 0.67));
                self.c
                    .slab(Blue, vec3(x - 0.399 * s, 5.78, z), vec3(0.042, 5.7, 0.058));
                if i == self.bays {
                    continue;
                }
                let pitch = self.step();
                let az = z + pitch * 0.5;
                let glow = match (rng.unit() * 5.) as u32 {
                    0 => Pink,
                    1 => Blue,
                    2 => Red,
                    3 => Violet,
                    _ => Ice,
                };
                // Recessed shopfront with a roller shutter, striped valance and lightbox.
                self.c.slab(
                    Carbon,
                    vec3(x + s * 0.72, 2.29, az),
                    vec3(1.32, 2.85, pitch - 0.66),
                );
                for j in 0..5 {
                    self.c.slab(
                        Alloy,
                        vec3(x + s * 0.028, 1.44 + 0.394 * j as f32, az),
                        vec3(0.12, 0.237, pitch - 1.28),
                    );
                }
                self.c.slab(
                    glow,
                    vec3(x + s * 0.027, 1.157, az),
                    vec3(0.147, 0.052, pitch - 1.24),
                );
                facet(
                    self.c,
                    Alloy,
                    vec3(x, 3.36, az),
                    vec3(x + 1.44 * s, 4.18, az),
                    0.125,
                    pitch - 0.66,
                );
                self.c
                    .slab(glow, vec3(x, 3.32, az), vec3(0.16, 0.081, pitch - 0.66));
                let lightbox = vec3(x + s * 0.06, rng.range(5.62, 6.92), z + 1.04);
                self.c.slab(Carbon, lightbox, vec3(0.88, 2.97, 0.35));
                for d in [-1., 1.] {
                    self.c.slab(
                        glow,
                        lightbox + Vec3::X * (d * 0.403),
                        vec3(0.047, 2.923, 0.434),
                    );
                }
                for j in 0..3 {
                    let p = lightbox + Vec3::Y * (j as f32 - 1.) * 0.81;
                    self.c.add(
                        glow,
                        p,
                        Quat::from_rotation_z(PI * 0.25 + 0.18 * j as f32),
                        Cuboid::new(0.377, 0.377, 0.391).into(),
                    );
                }
                let y = rng.range(5.72, 7.19);
                for j in 0..3 {
                    self.c.slab(
                        if j == 0 { glow } else { Window },
                        vec3(x + s * 1.392, y + j as f32 * 0.311, az),
                        vec3(0.17, 0.11, pitch * rng.range(0.23, 0.63)),
                    );
                }
                self.c.slab(
                    accent(i),
                    vec3(x + 1.271 * s, 8.82, az),
                    vec3(1.376, 0.43, pitch - 0.91),
                );
                for j in 0..4 {
                    self.c.slab(
                        Alloy,
                        vec3(x + 1.414 * s, 7.424, z + pitch * (0.33 + j as f32 * 0.132)),
                        vec3(0.16, 2.54, 0.093),
                    );
                }
            }
        }
    }

    fn temple(&mut self) {
        let w = self.w;
        // A tiled ridge with curved-up eaves, layered lintels and paired shrine lamps.
        let roof = [
            (0., 13.38, Carbon),
            (w * 0.67, 11.8, Carbon),
            (w + 1.21, 11.39, Alloy),
            (w + 2.12, 11.72, Carbon),
        ];
        self.canopy(&roof);
        self.c
            .slab(Alloy, vec3(0., 13.487, 0.), vec3(0.37, 0.28, self.length));
        for s in [-1., 1.] {
            self.c.slab(
                Ember,
                vec3(s * (w + 1.224), 11.237, 0.),
                vec3(0.136, 0.095, self.length),
            );
            self.c.slab(
                Carbon,
                vec3(s * (w + 0.617), 0.426, 0.),
                vec3(0.59, 0.91, self.length),
            );
            self.c.slab(
                Alloy,
                vec3(s * (w + 0.617), 1.47, 0.),
                vec3(0.258, 0.141, self.length),
            );
            self.c.slab(
                Red,
                vec3(s * (w + 0.617), 1.56, 0.),
                vec3(0.062, 0.037, self.length),
            );
            for j in 0..self.bays * 5 {
                let z = self.at((j as f32 + 0.5) / 5.);
                self.c.slab(
                    Alloy,
                    vec3(s * (w + 0.617), 1.134, z),
                    vec3(0.123, 0.578, 0.14),
                );
            }
        }
        for i in 0..=self.bays {
            let z = self.at(i as f32);
            self.ribs(z, &roof, 0.959);
            self.c.slab(
                Carbon,
                vec3(0., 10.84, z),
                vec3(2. * w + 3.59, 0.635, 1.192),
            );
            self.c
                .slab(Red, vec3(0., 10.486, z), vec3(2. * w + 3.16, 0.069, 0.782));
            self.c.slab(
                Alloy,
                vec3(0., 9.571, z),
                vec3(2. * w + 2.792, 0.283, 0.492),
            );
            self.c
                .slab(Ember, vec3(0., 9.397, z), vec3(2. * w + 2.63, 0.074, 0.253));
            self.c
                .slab(Carbon, vec3(0., 10.061, z), vec3(0.89, 1.087, 0.564));
            if i == 0 || i == self.bays {
                rose(self.c, vec3(0., 10.04, z + 0.68 * z.signum()), 0.72, Pink);
            }
            for s in [-1., 1.] {
                let x = (w + 0.63) * s;
                self.c.beam(
                    Carbon,
                    vec3(x + s * 0.46, -0.31, z),
                    vec3(x, 11.44, z),
                    0.821,
                );
                self.c.beam(
                    Ember,
                    vec3(x + s * 0.012, 0.14, z),
                    vec3(x - s * 0.467, 10.35, z),
                    0.096,
                );
                self.c.slab(
                    Alloy,
                    vec3(x + s * 0.41, 0.672, z),
                    vec3(1.31, 1.399, 1.326),
                );
                self.c
                    .slab(Red, vec3(x + s * 0.41, 1.388, z), vec3(1.234, 0.076, 1.293));
                self.c
                    .slab(Alloy, vec3(x, 10.18, z), vec3(1.101, 0.474, 0.932));
                self.c
                    .slab(Carbon, vec3(x, 9.808, z), vec3(0.941, 0.232, 0.841));
                if i == self.bays {
                    continue;
                }
                let az = z + 0.5 * self.step();
                let y = 4.02 + 1.233 * ((i % 2) as f32);
                let p = vec3(x, y, az);
                self.c.beam(Alloy, p, vec3(x, 11.412, az), 0.061);
                let shape = Cylinder::new(0.458, 1.58).mesh().resolution(8).build();
                self.c.add(Ember, p, Quat::IDENTITY, shape);
                for d in [-1., 1.] {
                    self.c
                        .slab(Carbon, p + Vec3::Y * (d * 0.867), vec3(0.846, 0.18, 0.846));
                    self.c
                        .slab(Pink, p + Vec3::Y * (d * 0.567), vec3(0.921, 0.058, 0.484));
                }
                self.c
                    .slab(Red, p - Vec3::Y * 1.317, vec3(0.04, 0.728, 0.041));
                self.c
                    .slab(Alloy, p - Vec3::X * (s * 0.431), vec3(0.096, 1.586, 0.062));
            }
        }
    }

    fn conservatory(&mut self, rng: &mut Seed) {
        let w = self.w;
        // Paired leaves grow up each pier into a faceted barrel roof.
        let roof = [
            (0., 14.75, Carbon),
            (w * 0.391, 14.345, Carbon),
            (w * 0.726, 13.213, Alloy),
            (w * 0.934, 11.62, Carbon),
            (w + 0.51, 9.517, Alloy),
        ];
        self.canopy(&roof);
        for s in [-1., 1.] {
            for &(x, y, _) in &roof[1..4] {
                self.c.slab(
                    if x > w * 0.88 { Blue } else { Window },
                    vec3(s * x, y - 0.129, 0.),
                    vec3(0.064, 0.09, self.length),
                );
            }
            let x = s * (w + 1.106);
            self.c
                .slab(Carbon, vec3(x, 0.262, 0.), vec3(1.86, 0.526, self.length));
            self.c
                .slab(Window, vec3(x, 0.551, 0.), vec3(1.68, 0.049, self.length));
            for j in 0..self.bays * 3 {
                let p = vec3(x, 0.48, self.at((j as f32 + 0.5) / 3.));
                let h = rng.range(0.895, 2.256);
                let tint = if j % 4 == 0 { Ember } else { Window };
                for k in [-1., 1.] {
                    let tip = p + vec3(s * rng.range(-0.46, 0.54), h, k * 0.341);
                    let bend = p.lerp(tip, 0.68) + vec3(-s * 0.18, 0., k * 0.169);
                    self.c.beam(tint, p, bend, 0.112);
                    self.c.beam(tint, bend, tip + Vec3::Z * k * 0.247, 0.061);
                    self.c.beam(
                        Alloy,
                        p - Vec3::Z * (k * 0.181),
                        tip + Vec3::Y * 0.393,
                        0.183,
                    );
                }
            }
        }
        for i in 0..=self.bays {
            let z = self.at(i as f32);
            self.ribs(z, &roof, 0.321);
            for s in [-1., 1.] {
                let x = (w + 0.48) * s;
                let stem = vec3(x, 0., z);
                self.c
                    .slab(Alloy, stem + Vec3::Y * 4.728, vec3(0.516, 9.61, 0.587));
                self.c.slab(
                    Window,
                    stem + vec3(-0.283 * s, 5., 0.),
                    vec3(0.042, 8.689, 0.116),
                );
                self.c
                    .slab(Carbon, stem + Vec3::Y * 1.27, vec3(0.89, 2.618, 0.889));
                if i == self.bays {
                    continue;
                }
                let pitch = self.step();
                for d in [-1., 1.] {
                    let a = vec3(x, 3.21, z + pitch * (0.5 + d * 0.469));
                    let b = vec3(x, 6.14, z + pitch * (0.5 + d * 0.267));
                    let p = vec3(x, 8.887, z + pitch * 0.5);
                    self.c.beam(Alloy, a, b, 0.185);
                    self.c.beam(Alloy, b, p, 0.139);
                    let tip = vec3(x, 7.92, z + pitch * 0.5);
                    self.c.beam(Window, a, tip, 0.061);
                    self.c.beam(Ember, tip, b, 0.049);
                    self.c.beam(
                        Alloy,
                        b,
                        vec3(x, 9.546, z + pitch * (0.5 + d * 0.412)),
                        0.142,
                    );
                }
                let center = vec3(x, 6.474, z + pitch * 0.5);
                self.c.beam(Alloy, center, center + Vec3::Y * 3.237, 0.043);
                self.c.add(
                    Ice,
                    center,
                    Quat::from_rotation_x(PI * 0.25),
                    Cuboid::new(0.271, 0.579, 0.576).into(),
                );
            }
        }
    }

    fn sluice(&mut self) {
        let w = self.w;
        // A low octagonal pipe chamber, flanked by illuminated pressure columns.
        let roof = [
            (0., 12.41, Carbon),
            (0.64 * w, 12.41, Carbon),
            (w + 0.622, 9.721, Alloy),
        ];
        self.canopy(&roof);
        for s in [-1., 1.] {
            let x = s * (w + 0.78);
            self.c.slab(
                Carbon,
                vec3(x + s * 1.494, 4.845, 0.),
                vec3(0.315, 9.784, self.length),
            );
            self.c
                .slab(Alloy, vec3(x, 1.022, 0.), vec3(1.212, 2.18, self.length));
            self.c.slab(
                Window,
                vec3(x - 0.633 * s, 1.695, 0.),
                vec3(0.059, 0.105, self.length),
            );
            for j in 0..3 {
                let pipe = Cylinder::new(0.254, self.length)
                    .mesh()
                    .resolution(8)
                    .build();
                let u = s * w * (0.187 + 0.124 * j as f32);
                self.c.add(
                    if j == 1 { Window } else { Alloy },
                    vec3(u, 11.69, 0.),
                    Quat::from_rotation_x(FRAC_PI_2),
                    pipe,
                );
            }
            for j in 0..self.bays {
                let az = self.at(j as f32 + 0.5);
                let p = vec3(x, 5.391, az);
                let tank = Cylinder::new(0.733, 5.62).mesh().resolution(10).build();
                self.c.add(Carbon, p, Quat::IDENTITY, tank);
                for d in [-1., 1.] {
                    self.c
                        .slab(Alloy, p + Vec3::Y * (d * 2.947), vec3(1.477, 0.419, 1.508));
                    self.c
                        .slab(Ember, p + Vec3::Y * (d * 2.716), vec3(1.514, 0.092, 1.472));
                    let a = p + vec3(-0.613 * s, -2.71, d * 0.404);
                    let b = p + vec3(-0.698 * s, 0., -d * 0.368);
                    let e = p + vec3(-0.613 * s, 2.71, d * 0.404);
                    self.c.beam(Blue, a, b, 0.074);
                    self.c.beam(Blue, b, e, 0.074);
                    for k in 0..3 {
                        self.c.slab(
                            accent(j + k),
                            p + vec3(-0.104 * s, k as f32 * 0.52 - 0.51, d * 1.347),
                            vec3(0.168, 0.172, 0.598),
                        );
                    }
                }
                self.c
                    .slab(Alloy, p + Vec3::Y * 3.892, vec3(0.636, 1.491, 0.636));
            }
        }
        for i in 0..=self.bays {
            let z = self.at(i as f32);
            self.ribs(z, &roof, 0.736);
            self.c
                .slab(Carbon, vec3(0., 11.12, z), vec3(w * 1.464, 0.396, 0.74));
            self.c
                .slab(Red, vec3(0., 10.91, z), vec3(w * 0.712, 0.062, 0.402));
            for s in [-1., 1.] {
                let x = s * (w + 0.73);
                self.c
                    .slab(Alloy, vec3(x, 4.92, z), vec3(1.204, 9.885, 1.284));
                self.c.slab(
                    Carbon,
                    vec3(x - s * 0.611, 5.191, z),
                    vec3(0.134, 7.62, 0.787),
                );
                self.c.slab(
                    Window,
                    vec3(x - s * 0.699, 5.191, z),
                    vec3(0.029, 7.315, 0.102),
                );
                self.c.beam(
                    Alloy,
                    vec3(s * w * 0.646, 11.204, z),
                    vec3(x, 9.427, z),
                    0.484,
                );
            }
        }
    }

    fn transept(&mut self) {
        let w = self.w;
        let roof = [
            (0., 17.305, Carbon),
            (w * 0.495, 14.719, Carbon),
            (w * 0.812, 12.226, Carbon),
            (w + 0.66, 9.636, Alloy),
        ];
        self.canopy(&roof);
        for s in [-1., 1.] {
            let x = (w + 0.725) * s;
            self.c
                .slab(Carbon, vec3(x, 0.677, 0.), vec3(1.291, 1.403, self.length));
            self.c.slab(
                Ember,
                vec3(x - s * 0.679, 1.195, 0.),
                vec3(0.042, 0.064, self.length),
            );
            self.c.slab(
                Violet,
                vec3(s * w * 0.496, 14.576, 0.),
                vec3(0.074, 0.092, self.length),
            );
        }
        for i in 0..=self.bays {
            let z = self.at(i as f32);
            self.ribs(z, &roof, 0.674);
            if i == 0 || i == self.bays {
                rose(self.c, vec3(0., 12.764, z), 2.617, Red);
            }
            for s in [-1., 1.] {
                let x = (w + 0.64) * s;
                self.c
                    .slab(Alloy, vec3(x, 4.956, z), vec3(0.846, 9.958, 0.946));
                self.c
                    .slab(Carbon, vec3(x, 1.466, z), vec3(1.247, 3.112, 1.37));
                self.c.slab(
                    Ember,
                    vec3(x - 0.455 * s, 5.974, z),
                    vec3(0.087, 5.867, 0.096),
                );
                self.c
                    .beam(Ember, vec3(x, 9.24, z), vec3(0.294 * s, 16.676, z), 0.069);
                // Slender paired lancets leave the red sunset visible beyond the rail.
                if i == self.bays {
                    continue;
                }
                let pitch = self.step();
                let a = z + 0.5 * pitch;
                for d in [-1., 1.] {
                    let base = vec3(x, 1.297, a + d * 0.344 * pitch);
                    let joint = vec3(x, 6.553, base.z);
                    let knuckle = vec3(x, 8.738, a + d * 0.19 * pitch);
                    let keystone = vec3(x, 9.809, a);
                    self.c.beam(Carbon, base, joint, 0.382);
                    self.c.beam(Alloy, joint, knuckle, 0.281);
                    self.c.beam(Carbon, knuckle, keystone, 0.317);
                    self.c.beam(Violet, joint, keystone, 0.061);
                    self.c.beam(Ember, vec3(x, 2.07, a), knuckle, 0.059);
                    self.c.beam(Alloy, vec3(x, 5.12, a), joint, 0.16);
                    self.c
                        .slab(Ceramic, vec3(x, 2.136, base.z), vec3(0.361, 0.295, 0.636));
                }
                self.c
                    .slab(Alloy, vec3(x, 4.05, a), vec3(0.21, 6.145, 0.21));
                self.c.add(
                    Pink,
                    vec3(x, 7.31, a),
                    Quat::from_rotation_x(PI * 0.25),
                    Cuboid::new(0.45, 0.633, 0.633).into(),
                );
            }
        }
    }

    fn ossuary(&mut self) {
        let w = self.w;
        let roof = [
            (0., 13.563, Carbon),
            (w * 0.5, 11.116, Carbon),
            (w + 0.552, 11.116, Alloy),
        ];
        self.canopy(&roof);
        for s in [-1., 1.] {
            let x = (w + 1.51) * s;
            self.c
                .slab(Carbon, vec3(x, 5.382, 0.), vec3(1.533, 11.09, self.length));
            self.c.slab(
                Ember,
                vec3(x - 0.799 * s, 1.361, 0.),
                vec3(0.08, 0.043, self.length),
            );
            self.c.slab(
                Alloy,
                vec3(x - 0.58 * s, 0.395, 0.),
                vec3(1.609, 0.871, self.length),
            );
            self.c.slab(
                Violet,
                vec3(s * 0.491 * w, 10.978, 0.),
                vec3(0.065, 0.143, self.length),
            );
            for i in 0..self.bays {
                let z = self.at(i as f32 + 0.5);
                for k in [-1., 0., 1.] {
                    let p = vec3(x - s * 0.737, 5.947, z + k * self.step() * 0.238);
                    let length = if k == 0. { 7.138 } else { 4.704 };
                    self.c.add(
                        Alloy,
                        p,
                        Quat::from_rotation_y(PI * 0.25),
                        Cone::new(0.664, length).mesh().resolution(4).build(),
                    );
                    self.c.slab(
                        if k == 0. { Pink } else { Ember },
                        p - Vec3::X * s * 0.461,
                        vec3(0.112, length * 0.49, 0.087),
                    );
                    self.c.add(
                        if k == 0. { Violet } else { Ceramic },
                        p + vec3(-0.448 * s, -1.761, 0.),
                        Quat::from_rotation_x(PI * 0.25),
                        Cuboid::new(0.265, 0.535, 0.535).into(),
                    );
                }
            }
        }
        for i in 0..=self.bays {
            let z = self.at(i as f32);
            self.ribs(z, &roof, 0.739);
            self.c.slab(
                Carbon,
                vec3(0., 10.391, z),
                vec3(w * 2. + 1.71, 0.781, 0.715),
            );
            self.c
                .slab(Blue, vec3(0., 9.963, z), vec3(w * 1.931, 0.065, 0.543));
            if i % 2 == 0 {
                rose(self.c, vec3(0., 11.539, z), 1.233, Violet);
            }
            for s in [-1., 1.] {
                let x = (w + 0.681) * s;
                self.c
                    .slab(Alloy, vec3(x, 5.413, z), vec3(1.283, 11., 1.21));
                self.c.slab(
                    Carbon,
                    vec3(x - 0.391 * s, 5.418, z),
                    vec3(0.539, 10.19, 0.767),
                );
                self.c.slab(
                    Ember,
                    vec3(x - 0.647 * s, 5.536, z),
                    vec3(0.053, 8.906, 0.227),
                );
                let pendant = Cone::new(0.55, 2.039).mesh().resolution(5).build();
                self.c.add(
                    Alloy,
                    vec3(s * w * 0.61, 10.16, z),
                    Quat::from_rotation_x(PI),
                    pendant,
                );
                self.c.slab(
                    Pink,
                    vec3(s * w * 0.61, 10.216, z),
                    vec3(0.095, 1.38, 0.093),
                );
            }
        }
    }
}

fn accent(i: usize) -> Surface {
    if i.is_multiple_of(3) { Window } else { Alloy }
}

// Local +Z points out of the district. The facade stays on the far side of the rail.
pub(super) fn frontage(c: &mut City, chapter: usize, site: usize, half: f32) {
    let mut rng = Seed(0x3eda_9bc2 ^ (site as u32).wrapping_mul(0xd48a_1941));
    let bays = (half / 3.1).round() as usize;
    let pitch = half * 2. / bays as f32;
    let edge = |j: usize| -half + pitch * j as f32;
    match chapter {
        1 => {
            // Street addresses stagger in height and setback around the block.
            let lamps = [Pink, Blue, Ice, Violet, Ember];
            for j in 0..bays {
                let x = edge(j) + pitch * 0.5;
                let z = rng.range(0.88, 2.33);
                let levels = (rng.unit() * 5.) as usize + 2;
                let height = 5.5 + levels as f32 * 3.28;
                let lamp = lamps[(j + site) % lamps.len()];
                c.slab(
                    Carbon,
                    vec3(x, height * 0.5 - 3., z + 1.73),
                    vec3(pitch - 0.13, height + 6., 3.46),
                );
                for floor in 0..levels {
                    let y = 5.72 + floor as f32 * 3.28;
                    c.slab(
                        Alloy,
                        vec3(x, y - 1.08, z - 0.11),
                        vec3(pitch - 0.03, 0.35, 0.81),
                    );
                    for side in [-1., 1.] {
                        let panel = vec3(x + pitch * side * 0.229, y + 0.27, z - 0.05);
                        c.slab(
                            if rng.unit() > 0.54 { Window } else { Alloy },
                            panel,
                            vec3(pitch * 0.38, 1.75, 0.15),
                        );
                    }
                }
                c.slab(
                    lamp,
                    vec3(x, height - 0.22, z - 0.04),
                    vec3(pitch - 0.14, 0.15, 0.16),
                );
                c.slab(Alloy, vec3(x, 2., z - 0.12), vec3(pitch - 0.7, 3.82, 0.3));
                c.slab(
                    Carbon,
                    vec3(x, 3.88, z - 0.42),
                    vec3(pitch - 0.17, 0.34, 1.36),
                );
                c.slab(
                    lamp,
                    vec3(x, 3.87, z - 1.12),
                    vec3(pitch - 0.18, 0.137, 0.12),
                );
                if (site + j).is_multiple_of(2) {
                    let sign = vec3(x - pitch * 0.32, 7.34, z - 0.65);
                    c.slab(Carbon, sign, vec3(1.53, 5.81, 1.1));
                    for k in 0..5 {
                        let mark = sign + vec3(0., k as f32 * 1.04 - 2.08, -0.59);
                        c.add(
                            lamp,
                            mark,
                            Quat::from_rotation_z((k as f32 + 0.6) * 1.17),
                            Cuboid::new(0.68, 0.31, 0.1).into(),
                        );
                    }
                }
            }
        }
        2 => {
            // Spillways descend past the deck into the lower reservoir.
            let h = rng.range(6.2, 12.8);
            c.slab(Carbon, vec3(0., h - 0.82, 2.55), vec3(half * 2., 1.61, 4.1));
            for j in 0..=bays {
                let x = edge(j).clamp(0.84 - half, half - 0.84);
                c.slab(Alloy, vec3(x, h * 0.5 - 8., 2.2), vec3(1.61, h + 19., 3.9));
                c.slab(Ember, vec3(x, h - 1.7, 0.19), vec3(1.37, 0.26, 0.19));
                if j == bays {
                    break;
                }
                let mid = edge(j) + pitch * 0.5;
                let fall = rng.range(0.56, 1.0) * (h - 1.66);
                c.slab(
                    Carbon,
                    vec3(mid, fall + (h - fall - 1.5) * 0.5, 1.93),
                    vec3(pitch, h - fall - 1.5, 1.32),
                );
                c.slab(Blue, vec3(mid, fall, 1.71), vec3(pitch - 1.79, 0.24, 1.44));
                for k in -3..=3 {
                    let x = mid + k as f32 * (pitch - 2.36) / 7.;
                    let length = fall + rng.range(9., 20.);
                    c.slab(
                        if k == 1 { Blue } else { Window },
                        vec3(x, fall - length * 0.5, 1.11 + rng.unit() * 0.3),
                        vec3(rng.range(0.14, 0.42), length, 0.14),
                    );
                }
            }
        }
        _ => {
            // One broken bay opens the nave to the sky.
            let breach = site % bays;
            let h = rng.range(12.5, 20.4);
            for j in 0..=bays {
                let x = edge(j).clamp(0.76 - half, half - 0.76);
                let height = if j == breach {
                    rng.range(2.3, 5.8)
                } else {
                    h + rng.range(0.1, 3.)
                };
                c.slab(
                    Carbon,
                    vec3(x, height * 0.5 - 3., 1.48),
                    vec3(1.48, height + 6., 2.89),
                );
                c.slab(
                    Violet,
                    vec3(x, height * 0.48, 0.),
                    vec3(0.15, height * 0.91, 0.12),
                );
                c.add(
                    Alloy,
                    vec3(x, height + 1.9, 1.48),
                    Quat::IDENTITY,
                    Cone::new(0.86, 3.8).mesh().resolution(4).build(),
                );
                if j == bays || j == breach || j + 1 == breach {
                    continue;
                }
                let top = vec3(edge(j) + pitch * 0.5, h, 1.29);
                for dx in [-1., 1.] {
                    let base_x = (top.x + dx * pitch * 0.5).clamp(0.76 - half, half - 0.76);
                    let start = vec3(base_x, h * 0.54, 1.29);
                    let elbow = vec3(top.x + dx * pitch * 0.38, h * 0.83, 1.29);
                    c.beam(Alloy, start, elbow, 0.53);
                    c.beam(Alloy, elbow, top, 0.64);
                    c.beam(Ember, start, top, 0.13);
                }
                rose(c, top - vec3(0., h * 0.27, 0.), pitch * 0.24, Red);
            }
        }
    }
}

// Break up the floor at the actual exits so the markings follow a fork in either direction.
pub(super) fn threshold(c: &mut City, chapter: usize, w: f32, edge: f32) {
    match chapter {
        1 => {
            for k in -4..=4 {
                c.slab(
                    Ceramic,
                    vec3(w * 0.19 * k as f32, 0.007, edge - 3.6),
                    vec3(w * 0.097, 0.012, 3.26),
                );
            }
            c.slab(
                Window,
                vec3(0., 0.012, edge - 6.1),
                vec3(w * 1.91, 0.014, 0.084),
            );
        }
        2 => {
            for side in [-1., 1.] {
                let x = side * (w - 1.09);
                c.slab(Carbon, vec3(x, 0.007, edge - 3.64), vec3(1.36, 0.012, 7.28));
                for k in 0usize..8 {
                    c.slab(
                        if k.is_multiple_of(3) { Blue } else { Window },
                        vec3(x, 0.018, edge - 0.56 - k as f32 * 0.91),
                        vec3(1.1, 0.01, 0.18),
                    );
                }
            }
        }
        _ => {
            for k in 0..3 {
                let p = vec3(0., 0.009, edge - 2. - k as f32 * 1.94);
                c.add(
                    if k == 1 { Ember } else { Alloy },
                    p,
                    Quat::from_rotation_y(PI * 0.25),
                    Cuboid::new(1.21, 0.014, 1.21).into(),
                );
            }
        }
    }
}

pub(super) fn causeway(c: &mut City, chapter: usize, site: usize, w: f32, len: f32) {
    let side = if site.is_multiple_of(2) { 1. } else { -1. };
    let bays = (len / 13.).ceil() as usize;
    let x = side * (w + 1.6);
    match chapter {
        1 if site % 3 == 2 => {
            // The commuter rail hugs one bank, with gaps between the carriages.
            c.slab(Alloy, vec3(x, 7.93, 0.), vec3(2.37, 0.47, len));
            c.slab(Blue, vec3(x, 7.65, 0.), vec3(2.16, 0.12, len));
            for j in 0..bays {
                let pitch = len / bays as f32;
                let z = (j as f32 + 0.5) * pitch - len * 0.5;
                c.slab(Carbon, vec3(x, 3.5, z), vec3(1.37, 8.68, 1.08));
                if (j + site).is_multiple_of(4) {
                    continue;
                }
                c.slab(Carbon, vec3(x, 10.02, z), vec3(2.79, 3.4, pitch * 0.95));
                c.slab(Pink, vec3(x, 8.92, z), vec3(2.86, 0.16, pitch * 0.95));
                for k in -2..=2 {
                    c.slab(
                        Window,
                        vec3(x - side * 1.4, 10.4, z + pitch * 0.18 * k as f32),
                        vec3(0.11, 1.34, pitch * 0.15),
                    );
                }
            }
        }
        2 => {
            let trough = if site % 3 == 1 { 2.8 } else { -1.3 };
            c.slab(Alloy, vec3(x, trough - 0.46, 0.), vec3(2.36, 0.85, len));
            c.slab(Window, vec3(x, trough, 0.), vec3(2.21, 0.13, len));
            for j in 0..bays {
                let z = ((j as f32 + 0.5) / bays as f32 - 0.5) * len;
                c.slab(Carbon, vec3(x, -4., z), vec3(2.72, 9. + 2. * trough, 0.72));
                c.slab(Ice, vec3(x, trough + 0.56, z), vec3(2.84, 0.09, 0.61));
                c.beam(Alloy, vec3(-x, -2.2, z), vec3(-x * 1.52, 7.6, z), 0.64);
            }
        }
        3 => {
            for j in 0..bays {
                let z = ((j as f32 + 0.5) / bays as f32 - 0.5) * len;
                let h = 10.5 + 1.7 * ((site + j) % 3) as f32;
                let foot = vec3(x, -2., z);
                let crown = vec3(x, h, z);
                let tip = vec3(-0.13 * x, h + 2.4, z);
                c.beam(Carbon, foot, crown, 1.75);
                c.beam(Alloy, crown, tip, 0.97);
                c.beam(Ember, crown - Vec3::Y * 0.59, tip - Vec3::Y * 0.59, 0.12);
                c.beam(Alloy, crown - Vec3::Y * 3.7, tip, 0.47);
                c.beam(Carbon, tip, tip - Vec3::Y * 2.2, 0.09);
                c.add(
                    Red,
                    tip - Vec3::Y * 2.6,
                    Quat::from_rotation_z(0.61),
                    Cuboid::new(0.62, 0.62, 0.62).into(),
                );
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertices(city: &City) -> impl Iterator<Item = &[f32; 3]> {
        city.batches.iter().flatten().flat_map(|mesh| {
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
        })
    }

    #[test]
    fn facades_and_open_spans_keep_the_walkable_width_clear() {
        for chapter in 1..=3 {
            for i in 2..35 {
                let mut wall = City::new();
                let half = (crate::atlas::world(chapter).nodes[i].r * 0.59).min(17.);
                frontage(&mut wall, chapter, i, half);
                assert!(
                    vertices(&wall).all(|&[x, _, z]| x.abs() <= half + 0.15 && z >= -0.8),
                    "chapter {chapter}, facade {i}"
                );
            }
            for i in [1, 2, 4, 5] {
                let mut span = City::new();
                causeway(&mut span, chapter, i, 7., 40.);
                assert!(
                    vertices(&span).all(|&[x, y, _]| y >= 6. || x.abs() >= 7.),
                    "chapter {chapter}, open span {i}"
                );
            }
        }
    }
}
