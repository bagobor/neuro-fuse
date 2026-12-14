//! Floating districts. Render and collision share the island and bridge coordinates.
use super::*;
use crate::{Screen, Session, atlas, sim::field::*};
use bevy::camera::visibility::VisibilityRange;
use std::f32::consts::TAU;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Firmament {
    #[uniform(0)]
    scene: Vec4,
}
impl Material for Firmament {
    fn fragment_shader() -> ShaderRef {
        "firmament.wesl".into()
    }
}
#[derive(Component)]
pub enum Detail {
    Sky,
    Plant(f32),
    Monument(Vec3, f32),
    Marker(usize),
    Orb(usize, usize),
    Pad(usize),
    Beacon(usize),
    Gate,
    Swarm(usize),
}
fn hoop(r: f32, w: f32) -> Mesh {
    Torus::new(r - w, r + w)
        .mesh()
        .major_resolution(if r < 3. { 32 } else { 72 })
        .minor_resolution(5)
        .build()
}
fn range(limit: f32) -> VisibilityRange {
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: limit * 0.9..limit,
        use_aabb: true,
    }
}

// Project both ends of the facade onto each nearby bridge normal.
fn front_clear(dir: Vec2, spokes: &[(Vec2, f32)], radius: f32, half: f32) -> bool {
    spokes.iter().all(|&(path, width)| {
        let dot = dir.dot(path);
        dot <= 0. || radius * dir.perp_dot(path).abs() - half * dot > width + 1.5
    })
}

struct Kit {
    road: Handle<Mesh>,
    plaza: Handle<Mesh>,
    bead: Handle<Mesh>,
    cube: Handle<Mesh>,
    ring: Handle<Mesh>,
    landmark: Handle<WorldAsset>,
    flora: Handle<WorldAsset>,
    bloom: Handle<WorldAsset>,
    gold: Handle<StandardMaterial>,
    pink: Handle<StandardMaterial>,
    jade: Handle<StandardMaterial>,
    ice: Handle<StandardMaterial>,
    floor: Handle<Network>,
    level: usize,
}
impl Kit {
    fn new(
        meshes: &mut Assets<Mesh>,
        mats: &mut Assets<StandardMaterial>,
        server: &AssetServer,
        level: usize,
        floor: Handle<Network>,
    ) -> Self {
        let mut neon = |r, g, b| {
            mats.add(StandardMaterial {
                base_color: Color::BLACK,
                emissive: LinearRgba::rgb(r, g, b),
                ..default()
            })
        };
        let load =
            |s: &str| server.load(GltfAssetLabel::Scene(0).from_asset(format!("{s}_{level}.glb")));
        Self {
            road: meshes.add(Plane3d::default().mesh().size(1., 1.)),
            plaza: meshes.add(Circle::new(1.).mesh().resolution(96)),
            cube: meshes.add(Cuboid::default()),
            bead: meshes.add(Sphere::new(1.).mesh().ico(0).unwrap()),
            ring: meshes.add(hoop(1., 0.016)),
            landmark: load("vista"),
            flora: load("flora"),
            bloom: load("bloom"),
            gold: neon(7.2, 3.75, 0.12),
            pink: neon(3.7, 0.18, 5.6),
            jade: neon(0.1, 5.8, 2.4),
            ice: neon(0.04, 3.8, 5.),
            level,
            floor,
        }
    }
    fn plant(&self, c: &mut Commands, p: Vec3, size: f32, angle: f32, large: bool) {
        let mesh = if large { &self.flora } else { &self.bloom };
        c.spawn((
            Architecture,
            Detail::Plant(if large { 170. } else { 92. }),
            WorldAssetRoot(mesh.clone()),
            Transform::from_translation(p)
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(Vec3::splat(size)),
        ));
    }
    fn beacon(&self, c: &mut Commands, i: usize, p: Vec3) {
        let tint = if i < GATE {
            &self.gold
        } else if i % 2 == 1 {
            &self.pink
        } else {
            &self.jade
        };
        c.spawn((
            Architecture,
            Detail::Marker(i),
            Transform::from_translation(p),
            Visibility::Inherited,
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(self.bead.clone()),
                MeshMaterial3d(tint.clone()),
                Transform::from_scale(vec3(0.51, 1.08, 0.51)),
            ));
            for a in [-0.68, 0.68] {
                parent.spawn((
                    Mesh3d(self.ring.clone()),
                    MeshMaterial3d(tint.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(a))
                        .with_scale(Vec3::splat(1.06)),
                ));
            }
            parent.spawn((
                Mesh3d(self.cube.clone()),
                MeshMaterial3d(tint.clone()),
                Transform::from_xyz(0., 4.8, 0.).with_scale(vec3(0.026, 9.6, 0.026)),
            ));
        });
    }
    fn island(&self, c: &mut Commands, i: usize, city: &mut City, rng: &mut Seed) {
        let chapter = self.level;
        let map = atlas::world(chapter);
        let n = map.nodes[i];
        let p = at(n.p, 0.);
        let r = n.r;
        c.spawn((
            Architecture,
            Mesh3d(self.plaza.clone()),
            MeshMaterial3d(self.floor.clone()),
            Transform::from_translation(p)
                .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
                .with_scale(Vec3::splat(r + 0.08)),
            range(265.),
        ));
        city.place(p, 0.);
        let height = if i % 4 == 2 { 21. } else { 4.4 };
        city.add(
            Carbon,
            vec3(0., -height * 0.5 - 0.04, 0.),
            Quat::IDENTITY,
            Cylinder::new(r, height).mesh().resolution(80).build(),
        );
        for (depth, radius, w, material) in [
            (0.17, r, 0.14, Alloy),
            (0.41, r, 0.062, Blue),
            (1.62, r + 0.12, 0.094, Violet),
            (2.6, r, 0.46, Alloy),
            (3.3, r, 0.052, Ice),
        ] {
            city.add(
                material,
                vec3(0., -depth, 0.),
                Quat::IDENTITY,
                hoop(radius, w),
            );
        }
        let mut spokes = Vec::new();
        for e in &map.edges {
            let dest = if e.a == i {
                e.b
            } else if e.b == i {
                e.a
            } else {
                continue;
            };
            spokes.push(((map.nodes[dest].p - n.p).normalize(), e.w));
        }
        // Frame the approach on one bank. Only the market blocks and ruins can wrap a corner.
        let mut fronts = Vec::new();
        if (2..GATE).contains(&i) {
            let entry = (map.nodes[map.inbound(i)].p - n.p).normalize();
            let primary = if i.is_multiple_of(2) {
                entry.perp()
            } else {
                -entry.perp()
            };
            let mut candidates = [
                primary,
                -entry,
                -primary,
                (primary - entry).normalize(),
                (-primary - entry).normalize(),
            ];
            if i.is_multiple_of(3) {
                candidates.swap(0, 1);
            }
            let half = (0.59 * r).min(17.);
            for dir in candidates {
                if fronts.iter().any(|v: &Vec2| v.dot(dir) > 0.1)
                    || !front_clear(dir, &spokes, r, half)
                {
                    continue;
                }
                city.place(p + at(dir * (r + 0.8), 0.), dir.x.atan2(dir.y));
                super::pavilions::frontage(city, chapter, i + fronts.len(), half);
                fronts.push(dir);
                if chapter == 2 || i % 4 == 1 || fronts.len() == 2 {
                    break;
                }
            }
            for &(dir, w) in &spokes {
                city.place(p, dir.x.atan2(dir.y));
                super::pavilions::threshold(city, chapter, w, (r * r - w * w).sqrt());
            }
            city.place(p, 0.);
        }
        // Keep a clear cut at each opening and an uninterrupted fighting floor.
        for k in 0..48 {
            let a = k as f32 * TAU / 48.;
            let v = vec2(a.sin(), a.cos());
            let clear = spokes
                .iter()
                .all(|(dir, w)| v.dot(*dir) < 0. || v.perp_dot(*dir).abs() * r > *w + 2.1);
            let point = |rad: f32, y: f32| at(v * rad, y);
            let rot = Quat::from_rotation_y(a);
            let width = 0.13 * r;
            if clear {
                city.add(
                    Alloy,
                    point(r - 0.14, 0.22),
                    rot,
                    Cuboid::new(width, 0.46, 0.66).into(),
                );
                city.add(
                    if i >= 36 { Violet } else { Blue },
                    point(r - 0.47, 0.33),
                    rot,
                    Cuboid::new(width * 0.89, 0.067, 0.084).into(),
                );
                if k % 3 == 0 {
                    let h = if (k + i).is_multiple_of(5) {
                        1.54
                    } else {
                        0.80
                    };
                    city.slab(Carbon, point(r - 0.13, h * 0.5), vec3(0.39, h, 0.39));
                    city.slab(Ice, point(r - 0.13, h), vec3(0.235, 0.15, 0.235));
                    if (k + i).is_multiple_of(2) {
                        self.plant(
                            c,
                            p + point(r - 0.84, 0.23),
                            rng.range(0.72, 1.6),
                            a * 2.,
                            false,
                        );
                    }
                }
                if k % 8 == 0 && i != 0 && fronts.iter().all(|dir| dir.dot(v) < 0.78) {
                    let size = rng.range(0.82, 1.44);
                    let base = point(r + 1.54, -0.18);
                    city.add(
                        Alloy,
                        base - Vec3::Y,
                        Quat::IDENTITY,
                        Cylinder::new(3.35, 2.).mesh().resolution(16).build(),
                    );
                    self.plant(c, p + base, size, a, true);
                }
            }
            if k % 2 == 0 {
                city.add(
                    Alloy,
                    point(r + 0.06, -height * 0.5),
                    rot,
                    Cuboid::new(0.82, height, 0.88).into(),
                );
                city.add(
                    Window,
                    point(r + 0.55, -height * 0.52),
                    rot,
                    Cuboid::new(0.07, height * 0.77, 0.056).into(),
                );
            }
        }
        if i == 0 {
            for side in [-1., 1.] {
                let row = match chapter {
                    1 => [(9.2, -12., 1.28), (14., -18., 0.87), (7.4, -21., 0.89)],
                    2 => [(9.6, -11., 0.94), (13.7, -16., 1.22), (6.8, -22., 0.64)],
                    _ => [(10.9, -13.4, 1.34), (14.2, -17.7, 0.92), (7.4, -21., 0.65)],
                };
                for (x, z, s) in row {
                    let t = vec3(side * x, 0., z);
                    city.add(
                        Alloy,
                        t + Vec3::Y * 0.17,
                        Quat::IDENTITY,
                        Cylinder::new(1.75, 0.33).mesh().resolution(24).build(),
                    );
                    city.add(
                        if chapter == 1 { Pink } else { Blue },
                        t + Vec3::Y * 0.17,
                        Quat::IDENTITY,
                        hoop(1.76, 0.058),
                    );
                    self.plant(c, t + Vec3::Y * 0.3, s, side * 0.47, true);
                }
                for _ in 0..11 {
                    let t = vec3(side * rng.range(4.3, 7.1), 0., -rng.range(5.2, 20.));
                    self.plant(c, t, rng.range(0.48, 1.18), rng.range(0., TAU), false);
                }
                for x in [2.4, 3.34] {
                    city.slab(Alloy, vec3(x * side, 0.007, -13.), vec3(0.18, 0.014, 26.));
                    for j in 0..9 {
                        city.slab(
                            if x < 3. { Blue } else { Window },
                            vec3(x * side, 0.018, -1.5 - j as f32 * 3.),
                            vec3(0.063, 0.012, 2.47),
                        );
                    }
                }
            }
        }
        if (1..GATE).contains(&i) {
            let top = platform(chapter, i);
            let tint = if trial(chapter, i) == Some(Trial::Tower) {
                &self.gold
            } else {
                &self.ice
            };
            city.add(
                Carbon,
                top - p - Vec3::Y * 0.18,
                Quat::IDENTITY,
                Cylinder::new(2.15, 0.36).mesh().resolution(30).build(),
            );
            city.add(
                Alloy,
                top - p - Vec3::Y * 0.39,
                Quat::IDENTITY,
                Cylinder::new(1.76, 0.18).mesh().resolution(30).build(),
            );
            for rad in [2.16, 1.68] {
                c.spawn((
                    Architecture,
                    Mesh3d(self.ring.clone()),
                    MeshMaterial3d(tint.clone()),
                    Transform::from_translation(top - Vec3::Y * 0.07)
                        .with_scale(vec3(rad, 1.4, rad)),
                    range(125.),
                ));
            }
            c.spawn((
                Architecture,
                Detail::Pad(i),
                Mesh3d(self.ring.clone()),
                MeshMaterial3d(tint.clone()),
                Transform::from_translation(top + Vec3::Y * 1.35),
            ));
        }
        if let Some(t) = trial(chapter, i) {
            if matches!(t, Trial::Link | Trial::Tower) {
                self.beacon(c, i, console(chapter, i));
            }
            if matches!(t, Trial::Circuit | Trial::Locks) {
                for k in 0..3 {
                    let pos = satellite(chapter, i, k);
                    c.spawn((
                        Architecture,
                        Detail::Orb(i, k),
                        Transform::from_translation(pos),
                        Visibility::Inherited,
                    ))
                    .with_children(|group| {
                        if t == Trial::Locks {
                            group.spawn((
                                Mesh3d(self.bead.clone()),
                                MeshMaterial3d(self.gold.clone()),
                                Transform::from_scale(Vec3::splat(1.04)),
                            ));
                            group.spawn((
                                Mesh3d(self.ring.clone()),
                                MeshMaterial3d(self.pink.clone()),
                                Transform::from_scale(Vec3::splat(1.47)),
                            ));
                        } else {
                            group.spawn((
                                Mesh3d(self.ring.clone()),
                                MeshMaterial3d(self.gold.clone()),
                                Transform::from_scale(vec3(2.42, 3., 2.42)),
                            ));
                            group.spawn((
                                Mesh3d(self.bead.clone()),
                                MeshMaterial3d(self.gold.clone()),
                                Transform::from_xyz(0., 0.8, 0.).with_scale(vec3(0.34, 0.68, 0.34)),
                            ));
                        }
                    });
                }
            }
            c.spawn((
                Architecture,
                Detail::Beacon(i),
                Mesh3d(self.ring.clone()),
                MeshMaterial3d(self.gold.clone()),
                Transform::from_translation(p + Vec3::Y * 0.062).with_scale(vec3(5.38, 3., 5.38)),
            ));
        }
        if let Some(k) = LORE.iter().position(|&id| id == i) {
            let entry = (map.nodes[map.inbound(i)].p - n.p).normalize();
            city.place(p, entry.x.atan2(entry.y));
            super::exhibits::exhibit(city, chapter, k, r);
        } else if matches!(i, 2 | 8 | 14 | 20 | 26 | 32) {
            let entry = (map.nodes[map.inbound(i)].p - n.p).normalize();
            city.place(p, entry.x.atan2(entry.y));
            super::landmarks::district(city, chapter, i / 6, r);
        }
        if i > GATE {
            self.beacon(c, i, console(chapter, i));
        }
        if i > GATE && i.is_multiple_of(2) {
            // A break in each arc frames the supply cell from the arriving bridge.
            let inbound = map.nodes[map.inbound(i)].p - n.p;
            city.place(p, inbound.x.atan2(inbound.y));
            for q in 0..20 {
                let a = TAU * q as f32 / 20.;
                let rot = Quat::from_rotation_y(a);
                if a.cos() < 0.65 {
                    let lift = 3.2 + 2.5 * (a * 3.).sin().abs();
                    let axis = rot * Vec3::Z;
                    city.add(
                        Alloy,
                        axis * 5.3 + Vec3::Y * 0.08,
                        rot,
                        Cuboid::new(1.3, 0.15, 0.6).into(),
                    );
                    city.beam(
                        Blue,
                        axis * 5.3 + Vec3::Y * 0.1,
                        axis * 5.3 + Vec3::Y * lift,
                        0.035,
                    );
                    city.add(
                        Window,
                        axis * 5.3 + Vec3::Y * lift,
                        rot,
                        Cuboid::new(0.65, 0.22, 0.33).into(),
                    );
                }
            }
            for h in [7.5, 8.4] {
                city.add(Blue, Vec3::Y * h, Quat::IDENTITY, hoop(5.25, 0.085));
            }
        }
        if i == GATE {
            let to = map.nodes[GATE - 1].p - n.p;
            let angle = to.x.atan2(to.y);
            city.place(p, angle);
            for j in 0..3 {
                let d = 5.5 + j as f32 * 0.57;
                city.add(
                    Alloy,
                    Vec3::Y * 5.,
                    Quat::from_rotation_x(FRAC_PI_2),
                    hoop(d, 0.21),
                );
                city.add(
                    if j == 1 { Pink } else { Ice },
                    Vec3::Y * 5.12,
                    Quat::from_rotation_x(FRAC_PI_2),
                    hoop(d + 0.22, 0.04),
                );
            }
            let portal = c
                .spawn((
                    Architecture,
                    Detail::Gate,
                    Mesh3d(self.ring.clone()),
                    MeshMaterial3d(self.jade.clone()),
                    Transform::from_translation(p + Vec3::Y * 5.),
                ))
                .id();
            c.queue(move |world: &mut World| {
                let mat = world.resource_mut::<Assets<Portal>>().add(Portal {
                    color: vec4(0.04, 3.1, 1.97, 1.),
                });
                let face = world
                    .resource_mut::<Assets<Mesh>>()
                    .add(Circle::new(1.058).mesh().resolution(64));
                for angle in [-FRAC_PI_2, FRAC_PI_2] {
                    world.entity_mut(portal).with_child((
                        Mesh3d(face.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(angle)),
                    ));
                }
            });
        }
    }

    fn bridge(&self, c: &mut Commands, e: &atlas::Edge, city: &mut City) {
        let i = if e.a.abs_diff(e.b) == 1 {
            e.a.min(e.b)
        } else {
            1 + e.a.min(e.b) * 19 + e.a.max(e.b)
        };
        let map = atlas::world(self.level);
        let (a, b) = (map.nodes[e.a], map.nodes[e.b]);
        let delta = b.p - a.p;
        let axis = delta.normalize();
        let yaw = axis.x.atan2(axis.y);
        let rot = Quat::from_rotation_y(yaw);
        let w = e.w;
        let start = (a.r * a.r - w * w).sqrt() - 0.26;
        let end = delta.length() - (b.r * b.r - w * w).sqrt() + 0.26;
        let len = end - start;
        let p = at(a.p + axis * ((start + end) * 0.5), 0.);
        city.place(p, yaw);
        let side = e.a >= 36 || e.b >= 36;
        let edge = if side { Violet } else { Blue };
        c.spawn((
            Architecture,
            Mesh3d(self.road.clone()),
            MeshMaterial3d(self.floor.clone()),
            Transform::from_translation(p - Vec3::Y * 0.019)
                .with_rotation(rot)
                .with_scale(vec3(w * 2. + 0.04, 1., len)),
            range(260.),
        ));
        city.slab(Carbon, vec3(0., -0.85, 0.), vec3(w * 2. + 0.16, 1.63, len));
        for sign in [-1., 1.] {
            let x = w * sign;
            for (s, y, h, depth) in [
                (Alloy, -0.36, 0.74, 0.79),
                (edge, -0.51, 0.11, 0.86),
                (Window, -1.2, 0.36, 0.94),
            ] {
                city.slab(s, vec3(x, y, 0.), vec3(depth, h, len));
            }
            city.slab(
                edge,
                vec3(x - sign * 0.61, 0.003, 0.),
                vec3(0.076, 0.021, len),
            );
            let count = (len / 5.).ceil() as usize;
            for j in 0..count {
                let part = len / count as f32;
                let z = (j as f32 + 0.5) * part - len * 0.5;
                city.slab(Alloy, vec3(x, 0.28, z), vec3(0.34, 0.59, part - 0.1));
                city.slab(Carbon, vec3(x, 0.57, z), vec3(0.45, 0.12, part - 0.025));
                city.slab(
                    if side { Pink } else { Ice },
                    vec3(x - sign * 0.17, 0.45, z),
                    vec3(0.045, 0.05, part * 0.93),
                );
                city.slab(Alloy, vec3(x, 0.3, z - part * 0.48), vec3(0.67, 1.36, 0.23));
                city.slab(
                    Window,
                    vec3(x, 1.007, z - part * 0.48),
                    vec3(0.56, 0.08, 0.16),
                );
                city.beam(
                    Alloy,
                    vec3(x, -2.6, z - part * 0.48),
                    vec3(x, -1.6, z + part * 0.48),
                    0.38,
                );
                if (j + i).is_multiple_of(2) && !i.is_multiple_of(3) {
                    self.plant(
                        c,
                        p + rot * vec3(x - sign * 0.47, 0., z),
                        0.77,
                        sign * z,
                        false,
                    );
                }
                if i == 0
                    && (j + usize::from(sign > 0.)).is_multiple_of(if self.level == 2 {
                        3
                    } else {
                        2
                    })
                {
                    self.plant(
                        c,
                        p + rot * vec3(x + sign * 0.75, 0., z),
                        0.75,
                        yaw + z,
                        true,
                    );
                    city.add(
                        Alloy,
                        vec3(x + sign * 0.75, -0.55, z),
                        Quat::IDENTITY,
                        Cylinder::new(1.83, 1.).mesh().resolution(12).build(),
                    );
                }
            }
            if i % 3 == 1 && self.level == 1 {
                let length = (len / 17.).ceil() as usize;
                for j in 0..=length {
                    let z = len * (j as f32 / length as f32 - 0.5);
                    let foot = vec3(x, -1., z);
                    let high = vec3(x * 1.23, 12.5, z);
                    city.beam(Alloy, foot, high, 0.54);
                    city.beam(
                        edge,
                        foot - Vec3::X * sign * 0.26,
                        high - Vec3::X * sign * 0.26,
                        0.068,
                    );
                    let mut last = high;
                    if j < length {
                        for k in 1usize..=12 {
                            let f = k as f32 / 12.;
                            let next =
                                high + vec3(0., -4. * (PI * f).sin(), f * len / length as f32);
                            city.beam(Carbon, last, next, 0.175);
                            if k.is_multiple_of(2) {
                                city.beam(Window, next, next - Vec3::Y * 1.7, 0.07);
                            }
                            last = next;
                        }
                    }
                }
            }
        }
        // Violet routes lead to the off-axis exhibits. The gold turnstiles lie ahead.
        for j in 0..(len / 12.).floor() as usize {
            let z = -len * 0.5 + 4. + j as f32 * 12.;
            for s in [-1., 1.] {
                city.beam(
                    if side { Pink } else { Ice },
                    vec3(s * 0.45, 0.016, z),
                    vec3(0., 0.016, z + 0.4),
                    0.042,
                );
            }
        }
        if i > 0 && i.is_multiple_of(3) && len > 11. {
            super::pavilions::gallery(city, self.level, i, w, len);
        } else if i > 0 {
            super::pavilions::causeway(city, self.level, i, w, len);
        }
    }
}

pub(super) fn build(
    c: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    server: &AssetServer,
    level: usize,
    shader: Handle<Network>,
    skies: &mut Assets<Firmament>,
) {
    let kit = Kit::new(meshes, mats, server, level, shader);
    let mut sky = Mesh::from(Cuboid::from_length(660.));
    sky.invert_winding().unwrap();
    c.spawn((
        Architecture,
        Detail::Sky,
        Mesh3d(meshes.add(sky)),
        MeshMaterial3d(skies.add(Firmament {
            scene: vec4(level as f32, 0., 0., 0.),
        })),
    ));
    super::horizon::build(c, meshes, mats, level);
    let mut rng = Seed(7931 + level as u32 * 5423);
    let world = atlas::world(level);
    for i in 0..48 {
        let mut city = City::new();
        kit.island(c, i, &mut city, &mut rng);
        city.finish(c, meshes, mats, level);
    }
    for e in &world.edges {
        let mut city = City::new();
        kit.bridge(c, e, &mut city);
        city.finish(c, meshes, mats, level);
    }
    for (id, i) in [1, 11, 23, 35].into_iter().enumerate() {
        let n = world.nodes[i];
        let delta = (n.p - world.nodes[world.inbound(i)].p).normalize();
        let shift = if id == 0 {
            [-10., -8., 26.][level - 1]
        } else {
            if id % 2 == 1 { 41. } else { -41. }
        };
        let mut pos = at(
            n.p + delta * 19. + delta.perp() * shift,
            if level == 2 { 9. } else { 8. },
        );
        if id == 0 && level == 3 {
            pos.y = 6.;
        }
        let yaw = (-delta.x).atan2(-delta.y);
        let size = if id == 0 {
            [0.87, 0.88, 0.92][level - 1]
        } else {
            [1., 0.74, 1.08, 1.33][id]
        };
        c.spawn((
            Architecture,
            Detail::Monument(pos, id as f32),
            WorldAssetRoot(kit.landmark.clone()),
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(size)),
        ));
    }
    let colors = match level {
        1 => [Color::srgb(0.69, 0.77, 1.), Color::srgb(1., 0.16, 0.48)],
        2 => [Color::srgb(0.49, 0.96, 1.), Color::srgb(1., 0.62, 0.18)],
        _ => [Color::srgb(0.86, 0.64, 1.), Color::srgb(1., 0.29, 0.07)],
    };
    for (index, dir) in [vec3(0.43, 0.76, 0.51), vec3(-0.56, 0.33, -0.81)]
        .into_iter()
        .enumerate()
    {
        c.spawn((
            Architecture,
            DirectionalLight {
                color: colors[index],
                illuminance: if index == 0 { 5200. } else { 8800. },
                ..default()
            },
            Transform::from_translation(dir).looking_at(Vec3::ZERO, Vec3::Y),
        ));
    }
    // Slow petals, spores and cinders drift at several depths around the player.
    for j in 0..6 {
        let mut pieces = City::new();

        for _ in 0..55 {
            let p = vec3(
                rng.range(-34., 34.),
                rng.range(-12., 27.),
                rng.range(-34., 34.),
            );
            let s = rng.range(0.012, 0.086);
            pieces.add(
                Pink,
                p,
                Quat::from_euler(EulerRot::XYZ, p.x, p.y, p.z),
                Cuboid::new(s * 1.65, s, 0.015).into(),
            );
        }
        let dye = match level {
            1 => LinearRgba::rgb(2.7, 0.26, 0.84),
            2 => LinearRgba::rgb(0.19, 2.41, 1.85),
            _ => LinearRgba::rgb(4.2, 0.68, 0.03),
        };
        c.spawn((
            Architecture,
            Detail::Swarm(j),
            Mesh3d(meshes.add(pieces.batches[Pink as usize].take().unwrap())),
            MeshMaterial3d(mats.add(StandardMaterial {
                emissive: dye,
                ..default()
            })),
        ));
    }
}

pub fn animate(
    g: Res<Game>,
    s: Res<Session>,
    mut items: Query<(&Detail, &mut Transform, &mut Visibility)>,
    mut skies: ResMut<Assets<Firmament>>,
    mut lens: Single<(&mut DistanceFog, &mut Projection), With<Camera3d>>,
) {
    let active = g.outside()
        && matches!(
            s.screen,
            Screen::Running
                | Screen::Pause
                | Screen::Chart
                | Screen::Over
                | Screen::Controls
                | Screen::Film
        );
    let fog = if active {
        [
            Color::srgb(0.23, 0.139, 0.42),
            Color::srgb(0.04, 0.295, 0.31),
            Color::srgb(0.36, 0.105, 0.196),
        ][g.wave - 1]
    } else {
        Color::srgb(0.17, 0.125, 0.37)
    };
    if lens.0.color != fog {
        lens.0.color = fog;
        lens.0.falloff = FogFalloff::ExponentialSquared {
            density: if active { 0.0051 } else { 0.021 },
        };
    }
    if let Projection::Perspective(p) = &mut *lens.1 {
        let far = if active { 660. } else { 340. };
        if p.far != far {
            p.far = far;
        }
    }
    if !g.outside() {
        return;
    }
    let t = g.time;
    for (_, material) in skies.iter_mut() {
        material.scene = vec4(g.wave as f32, t, g.neural.blend, 0.);
    }
    for (item, mut tr, mut vis) in &mut items {
        let delta = g.pos - tr.translation;
        let dist = delta.length_squared();
        let show = match *item {
            Detail::Sky => {
                tr.translation = g.pos;
                active
            }
            Detail::Plant(limit) => dist < limit * limit,
            Detail::Monument(base, id) => {
                tr.translation = base + Vec3::Y * ((t * 0.49 + id).sin() * 1.64);
                dist < 295. * 295.
            }
            Detail::Marker(i) => {
                tr.rotation = Quat::from_euler(EulerRot::YXZ, t * 0.99, 0., 0.13 * (t * 2.).sin());
                tr.translation.y = console(g.wave, i).y + (t * 1.7).sin() * 0.16;
                !g.survey.done(i) && dist < 145. * 145.
            }
            Detail::Orb(i, k) => {
                let high = trial(g.wave, i) == Some(Trial::Locks);
                if high {
                    tr.rotation = Quat::from_euler(EulerRot::XYZ, t * 0.57, t * 0.23, t * 0.92);
                }
                let mask = if high {
                    g.survey.contacts
                } else {
                    g.survey.circuits
                };
                mask & (1 << k) == 0 && dist < 150. * 150.
            }
            Detail::Pad(i) => {
                tr.rotation = Quat::from_rotation_y(delta.x.atan2(delta.z))
                    * Quat::from_rotation_x(FRAC_PI_2);
                tr.scale = Vec3::splat(0.44 + 0.065 * (t * 3.).sin());
                dist < 55. * 55.
                    && dist > 4.
                    && (trial(g.wave, i) != Some(Trial::Tower) || g.survey.done(i))
            }
            Detail::Beacon(i) => !g.survey.done(i) && dist < 120. * 120.,
            Detail::Gate => {
                let v = g.region().nodes[GATE - 1].p - g.region().nodes[GATE].p;
                tr.rotation = Quat::from_rotation_y(v.x.atan2(v.y))
                    * Quat::from_rotation_x(FRAC_PI_2)
                    * Quat::from_rotation_y(t * 0.28);
                tr.scale = Vec3::splat(4.35 + 0.45 * (t * 1.52).sin());
                g.survey.relays == 31
            }
            Detail::Swarm(j) => {
                let a = t * (0.22 + j as f32 * 0.022) + j as f32;
                let mut drift = g.pos * 0.95;
                drift.y = (((t * 0.13 + 1.25 * j as f32) % 2.) - 1.)
                    * 7.
                    * if g.wave == 1 { -1. } else { 1. };
                drift.x = g.pos.x + 1.1 * a.sin();
                drift.z = g.pos.z + 1.3 * a.cos();
                tr.translation = drift;
                tr.rotation = Quat::from_rotation_y(a * 0.11);
                active
            }
        };
        let next = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != next {
            *vis = next;
        }
    }
}
