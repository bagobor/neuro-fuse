use super::*;

#[derive(Component)]
pub struct Device(pub Weapon);
#[derive(Component)]
pub struct Dying {
    age: f32,
    kind: Kind,
    force: Vec3,
    spin: f32,
    base: f32,
    height: f32,
}
impl Dying {
    pub fn new(g: &Game, id: u32, kind: Kind, tr: &Transform) -> Self {
        let hit = g.events.iter().find_map(|e| match *e {
            EventFx::Hit(point, _, heavy, target) if target == id => Some((point, heavy)),
            _ => None,
        });
        let (point, heavy) = hit.unwrap_or((tr.translation, true));
        let direction = (point - g.pos).normalize_or(Vec3::Y);
        let lateral = (tr.rotation.inverse() * (point - tr.translation)).x;
        let scale = tr.scale.y;
        let (base, height) = match kind {
            Kind::Wraith => (tr.translation.y - 0.99, 1.99),
            Kind::Widow => (tr.translation.y, 1.54),
            _ => (tr.translation.y, 2.62 * scale),
        };
        let force = direction * (if heavy { 2.54 } else { 1.47 }) / scale;
        Self {
            age: 0.,
            kind,
            force,
            spin: (0.35 - lateral * 1.3).clamp(-1.5, 1.5),
            base,
            height,
        }
    }

    fn scatter(&self, name: &str, joint: &mut Transform, dt: f32) {
        let age = self.age;
        let side = if name.ends_with('L') { 1. } else { -1. };
        let lag = if name.contains("Head") || name.contains("Jaw") {
            0.14
        } else {
            0.065
        };
        if age <= lag {
            return;
        }
        let u = age - lag;
        let pivot = joint.translation;
        let axis = vec3(pivot.x, 0., pivot.z).normalize_or(Vec3::X * side);
        let (lift, split, spin) = if name == "IceCrown" {
            (3.3, 0., -5.7)
        } else if name == "IceBody" || name == "IceEye" {
            (0.32, 0., 0.35)
        } else if name == "IceJaw" || name == "IceHead" || name == "IceIris" {
            (1.55, 0.13, self.spin)
        } else if name.contains("Wing") || name.contains("Tip") || name.contains("Fin") {
            (1.94, 2.85, side * 4.65)
        } else if name.contains("Leg") || name.contains("Shin") || name.contains("Foot") {
            (0.6, 0.82, side * 2.1)
        } else {
            (1.5, 1.72, -side * 3.1)
        };
        let speed = match self.kind {
            Kind::Widow => 1.22,
            Kind::Boss => 0.73,
            _ => 1.,
        };
        joint.translation += (axis * split + Vec3::Y * (lift - u * 6.4)) * dt * speed;
        joint.rotate_local_z(dt * spin * speed);
        joint.rotate_local_x(-dt * (0.84 + 0.4 * split));
    }
}
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Rift {
    #[uniform(0)]
    data: Vec4,
}
impl Material for Rift {
    fn fragment_shader() -> ShaderRef {
        "rift.wesl".into()
    }
}

#[derive(Component)]
pub struct Rebuild(Handle<StandardMaterial>);
#[derive(Component)]
pub struct PulseRing {
    t: f32,
    r: f32,
    inward: bool,
    tilt: f32,
}

pub fn shock(c: &mut Commands, art: &Art, p: Vec3, tint: usize, r: f32, inward: bool) {
    for tilt in [0., 1.16, -1.16] {
        c.spawn((
            PulseRing {
                t: 0.,
                r,
                inward,
                tilt,
            },
            Mesh3d(art.ring.clone()),
            MeshMaterial3d(art.sparks[tint].clone()),
            Transform::from_translation(p).with_scale(Vec3::splat(0.01)),
        ));
    }
    if inward {
        for i in 0..30 {
            let a = i as f32 * 1.713;
            let start = p + vec3(a.cos() * r, 0.15 + a.sin().abs() * 1.56, a.sin() * r);
            let dir = p - start;
            fragment(
                c,
                art,
                tint,
                [start, start + dir * 0.12],
                0.024,
                dir * 1.91 + Vec3::Y * 1.6,
                0.57,
            );
        }
    }
}
pub fn waves(
    mut commands: Commands,
    mut q: Query<(Entity, &mut Transform, &mut PulseRing)>,
    time: Res<Time>,
    session: Res<Session>,
) {
    for (e, mut tr, mut r) in &mut q {
        if session.screen == Screen::Running {
            r.t += time.delta_secs() * if r.inward { 1.7 } else { 2.5 };
        }
        if r.t >= 1. || matches!(session.screen, Screen::Film | Screen::Title) {
            commands.entity(e).despawn();
            continue;
        }
        let radius = r.r
            * if r.inward {
                (1. - r.t).powi(2)
            } else {
                1. - (1. - r.t).powi(3)
            };
        tr.scale = vec3(radius, 2.9 * (1. - r.t), radius);
        tr.rotation = Quat::from_euler(EulerRot::YXZ, r.t * 2.7, r.t * 0.22, r.t * 0.4 + r.tilt);
    }
}

pub fn arc(c: &mut Commands, art: &Art, start: Vec3, end: Vec3) {
    let d = end - start;
    let length = d.length();
    let mut rng = arena::Seed(end.z.to_bits() ^ 0x2ee2);
    let count = (length * 3.).clamp(6., 42.) as usize;
    let mut a = start;
    for j in 1..=count {
        let t = j as f32 / count as f32;
        let offset = vec3(rng.range(-1., 1.), rng.range(-1., 1.), rng.range(-1., 1.))
            * (PI * t).sin()
            * 0.144;
        let b = start + t * d + offset;
        fragment(c, art, 5, [a, b], 0.004 + 0.019 * t, Vec3::ZERO, 0.137);
        if j % 4 == 0 && j > 1 {
            fragment(c, art, 5, [a, b + offset * 2.9], 0.009, Vec3::ZERO, 0.093);
        }
        a = b;
    }
    spray(c, art, end, 5, 13, 3.);
}

pub fn devices(
    game: Res<Game>,
    time: Res<Time>,
    mut models: Query<(&Device, &mut Visibility)>,
    mut nodes: Query<(&Name, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for (device, mut visible) in &mut models {
        *visible = if device.0 == game.weapon {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let axis = vec3(-0.24, 0.2172, 0.9462).normalize();
    let rotor = vec3(-0.065, 0.173, -0.983).normalize();
    for (name, mut tr) in &mut nodes {
        match name.as_str() {
            "PulseRotor" => {
                tr.rotation = Quat::from_axis_angle(rotor, t * 0.9 - (1. - game.recovery) * 1.25664)
            }
            "NullHalo" => tr.rotation = Quat::from_axis_angle(axis, 0.43 * t),
            "NullOrbit" => tr.rotation = Quat::from_axis_angle(axis, -0.72 * t),
            "VoltArc" => tr.scale.y = 0.94 + 0.17 * (t * 39.).sin(),
            "EchoHead" => {
                tr.rotation = Quat::from_euler(
                    EulerRot::YXZ,
                    0.11 * (t * 0.97).sin(),
                    0.08 * (t * 1.6).sin(),
                    -0.086,
                )
            }
            "EchoHalo" => tr.rotation = Quat::from_rotation_z(t * 0.14),
            _ => {}
        }
    }
}

type Detached = (With<RestPivot>, Without<Dying>, Without<Actor>);
type PhaseRoots = Or<(With<Actor>, With<Dying>)>;
type SkinFilter = Or<(
    With<MeshMaterial3d<StandardMaterial>>,
    With<MeshMaterial3d<Fracture>>,
    With<MeshMaterial3d<Rift>>,
)>;
type RootData<'a> = (
    Entity,
    &'a mut Transform,
    Option<&'a Actor>,
    Option<&'a mut Dying>,
);
type SkinData<'a> = (
    Option<&'a MeshMaterial3d<StandardMaterial>>,
    Option<&'a Rebuild>,
    Option<&'a MeshMaterial3d<Rift>>,
);
#[expect(
    clippy::too_many_arguments,
    reason = "Bevy supplies the actor, primitive and hierarchy queries separately"
)]
pub fn phase(
    mut commands: Commands,
    mut roots: Query<RootData, PhaseRoots>,
    children: Query<&Children>,
    mut pieces: Query<(&Name, &mut Transform), Detached>,
    skins: Query<SkinData, SkinFilter>,
    mut materials: ResMut<Assets<Rift>>,
    game: Res<Game>,
    session: Res<Session>,
    time: Res<Time>,
    art: Res<Art>,
) {
    for (entity, mut tf, actor, dying) in &mut roots {
        let data = if let Some(mut timer) = dying {
            let dt = if session.screen == Screen::Running {
                time.delta_secs().min(0.06)
            } else {
                0.
            };
            timer.age += dt;
            if timer.age > 0.83
                || session.title()
                || matches!(session.screen, Screen::Search | Screen::Film)
            {
                commands.entity(entity).despawn();
                continue;
            }
            let u = timer.age / 0.83;
            let base = timer.base;
            let height = timer.height;
            if dt > 0. {
                tf.translation += timer.force * dt;
                timer.force *= (-dt * 4.6).exp();
                tf.rotate_local_x(-dt * 0.39);
                tf.rotate_local_z(dt * timer.spin * 0.5);
                if timer.kind == Kind::Wraith {
                    tf.translation.y -= dt * timer.age * 2.25;
                }
                for node in children.iter_descendants(entity) {
                    if let Ok((name, mut pose)) = pieces.get_mut(node) {
                        timer.scatter(name.as_str(), &mut pose, dt);
                    }
                }
                let p = vec3(tf.translation.x, base + height * u, tf.translation.z);
                spray(&mut commands, &art, p, if u < 0.4 { 4 } else { 1 }, 3, 3.4);
            }
            Some(vec4(base, height, u, -1.))
        } else if let Some(e) = actor.and_then(|a| game.enemies.iter().find(|e| e.id == a.0)) {
            let remaining = if session.screen == Screen::Film
                && game.wave == 1
                && (4.5..5.63).contains(&session.since)
            {
                ((5.63 - session.since) / 1.13).clamp(0., 1.)
            } else {
                e.forming
            };
            let flyer = e.kind == Kind::Wraith;
            (remaining > 0.).then(|| {
                vec4(
                    e.pos.y - if flyer { 0.9 } else { 0. },
                    if flyer {
                        1.95
                    } else if e.kind == Kind::Widow {
                        1.54
                    } else {
                        2.64 * tf.scale.x
                    },
                    1. - remaining,
                    1.,
                )
            })
        } else {
            continue;
        };
        let mut handle = None;
        for child in children.iter_descendants(entity) {
            let Ok((original, backup, current)) = skins.get(child) else {
                continue;
            };
            if let Some(data) = data {
                if let Some(current) = current {
                    if let Some(mut mat) = materials.get_mut(&current.0) {
                        mat.data = data;
                    }
                    continue;
                }
                let target = handle
                    .get_or_insert_with(|| materials.add(Rift { data }))
                    .clone();
                let mut primitive = commands.entity(child);
                if let Some(orig) = original {
                    primitive.insert(Rebuild(orig.0.clone()));
                }
                primitive
                    .remove::<MeshMaterial3d<StandardMaterial>>()
                    .remove::<MeshMaterial3d<Fracture>>()
                    .insert(MeshMaterial3d(target));
            } else if let Some(backup) = backup {
                commands
                    .entity(child)
                    .remove::<MeshMaterial3d<Rift>>()
                    .remove::<Rebuild>()
                    .insert(MeshMaterial3d(backup.0.clone()));
            }
        }
    }
}
