//! Render the same simulation on either side of the collapse.
use super::*;
use arena::Corruptible;
use std::f32::consts::TAU;

#[derive(Component)]
pub struct Mutation;

#[derive(Component)]
pub struct Splinter {
    home: Vec3,
    size: Vec3,
    seed: f32,
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let shard = meshes.add(Sphere::new(1.).mesh().ico(0).unwrap());
    let glass = mats.add(StandardMaterial {
        base_color: Color::srgb(0.095, 0.02, 0.09),
        metallic: 0.85,
        perceptual_roughness: 0.17,
        emissive: LinearRgba::rgb(0.06, 0.001, 0.028),
        ..default()
    });
    let crack = mats.add(StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(3.45, 0.013, 0.22),
        ..default()
    });
    let mut rng = arena::Seed(0x1441);
    for i in 0..120 {
        let a = TAU * (i as f32 / 120. + 0.032 * rng.unit());
        let r = 10. + 12. * rng.unit();
        let p = vec3(r * a.cos(), 6.2 + 8. * rng.unit(), r * a.sin());
        let l = 0.3 + 2.52 * rng.unit().powi(2);
        let w = l * (0.075 + 0.15 * rng.unit());
        c.spawn((
            Splinter {
                home: p,
                size: vec3(w, l, w * 0.45),
                seed: a * 14.,
            },
            Mesh3d(shard.clone()),
            MeshMaterial3d(if i % 7 == 0 {
                crack.clone()
            } else {
                glass.clone()
            }),
            Visibility::Hidden,
            Transform::from_translation(p),
        ));
    }
}

pub fn update(
    s: Res<Session>,
    g: Res<Game>,
    mut material: ResMut<Assets<StandardMaterial>>,
    city: Query<(&MeshMaterial3d<StandardMaterial>, &Corruptible)>,
    mut bodies: Query<&mut Visibility, With<Mutation>>,
    mut glass: Query<(&Splinter, &mut Transform, &mut Visibility), Without<Mutation>>,
) {
    let amount = if matches!(s.screen, Screen::Running | Screen::Pause) {
        g.neural.blend
    } else {
        0.
    };
    for (handle, &Corruptible(rgb)) in &city {
        let Some(current) = material.get(handle) else {
            continue;
        };
        let strength = rgb.red.max(rgb.blue).max(rgb.green);
        let red = if rgb.blue > rgb.green * 1.6 {
            LinearRgba::rgb(strength * 0.94, 0.009, strength * 0.64)
        } else {
            LinearRgba::rgb(strength * 1.05, 0.018, strength * 0.065)
        };
        let result = rgb.mix(&red, amount);
        if current.emissive != result {
            material.get_mut(handle).unwrap().emissive = result;
        }
    }
    for mut visible in &mut bodies {
        *visible = if amount > 0.37 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (splinter, mut tr, mut vis) in &mut glass {
        *vis = if amount > 0. {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if amount == 0. {
            continue;
        }
        let a = splinter.seed;
        let b = a + g.time * 0.39;
        tr.translation = (if g.outside() {
            g.pos.with_y(0.)
        } else {
            Vec3::ZERO
        }) + splinter.home
            + vec3(
                b.cos() * 0.7,
                0.83 * (b * 1.4).sin() - 3. * (1. - amount),
                b.sin() * 0.7,
            );
        tr.scale = splinter.size * amount;
        tr.rotation = Quat::from_euler(
            EulerRot::YXZ,
            b * 0.3,
            0.39 * a.sin(),
            0.52 + (a + b * 0.6).cos() * 0.42,
        );
    }
}
