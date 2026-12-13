//! Hard strip reflections for metal and a local rim light on each actor.
use super::*;
use bevy::{
    asset::RenderAssetUsages,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

fn ray(face: usize, u: f32, v: f32) -> Vec3 {
    match face {
        0 => vec3(1., -v, -u),
        1 => vec3(-1., -v, u),
        2 => vec3(u, 1., v),
        3 => vec3(u, -1., -v),
        4 => vec3(u, -v, 1.),
        _ => vec3(-u, -v, -1.),
    }
    .normalize()
}

fn radiance(d: Vec3, rough: f32) -> Vec3 {
    let strip = |distance: f32, width: f32| {
        let w = width + rough * rough * 0.41;
        (-0.5 * (distance / w).powi(2)).exp() * width / w
    };
    let top = strip(d.y - 0.74, 0.098) * strip(d.z - 0.34, 0.27);
    let pillar = strip(d.z.abs() - 0.39, 0.043) * strip(d.y - 0.095, 0.44);
    let red = vec3(1., 0.014, 0.065);
    let cyan = vec3(0.034, 0.63, 1.);
    let hot = if d.x < 0. { cyan } else { red };
    vec3(0.004, 0.007, 0.021)
        + hot * pillar * 0.93
        + vec3(0.62, 0.79, 1.) * top
        + red * strip(d.z + 0.83, 0.19) * strip(d.y - 0.02, 0.127) * 0.39
        + cyan * strip(d.y + 0.37, 0.038) * 0.16
}

pub fn probe(images: &mut Assets<Image>) -> EnvironmentMapLight {
    const SIDE: u32 = 64;
    const MIPS: u32 = SIDE.ilog2() + 1;
    let mut data = Vec::with_capacity(132_000);
    for face in 0..6 {
        for mip in 0..MIPS {
            let n = SIDE >> mip;
            let coord = |x| 2. * (x as f32 + 0.5) / n as f32 - 1.;
            for y in 0..n {
                for x in 0..n {
                    let color = radiance(
                        ray(face, coord(x), coord(y)),
                        mip as f32 / (MIPS - 1) as f32,
                    );
                    data.extend(
                        color
                            .extend(1.)
                            .to_array()
                            .map(|v| (v * 255.).round() as u8),
                    );
                }
            }
        }
    }
    let mut map = Image::new_uninit(
        Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    map.data = Some(data);
    map.texture_descriptor.mip_level_count = MIPS;
    map.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    let mut probe = EnvironmentMapLight::hemispherical_gradient(
        images,
        Color::linear_rgb(0.024, 0.037, 0.064),
        Color::linear_rgb(0.008, 0.009, 0.021),
        Color::linear_rgb(0.006, 0.003, 0.012),
    );
    probe.specular_map = images.add(map);
    probe
}

#[derive(Component)]
pub struct Accent(usize);

pub fn setup(mut commands: Commands) {
    for i in 0..7 {
        commands.spawn((
            Accent(i),
            PointLight {
                intensity: 0.,
                range: 3.85,
                radius: 0.34,
                ..default()
            },
        ));
    }
}

pub fn illuminate(
    game: Res<Game>,
    s: Res<Session>,
    fx: Res<Feedback>,
    camera: Single<(&Transform, &mut EnvironmentMapLight), With<Camera3d>>,
    mut lights: Query<(&Accent, &mut PointLight, &mut Transform), Without<Camera3d>>,
) {
    let (cam, mut image) = camera.into_inner();
    let title = s.title();
    let field = title
        || matches!(s.screen, Screen::Running | Screen::Pause | Screen::Search)
        || s.screen == Screen::Film && game.status != Status::Won;
    image.intensity = if field { 1440. } else { 0. };
    let key = match game.wave {
        2 => Color::srgb(0.28, 1., 0.68),
        3 => Color::srgb(0.46, 0.18, 1.),
        _ => Color::srgb(0.17, 0.78, 1.),
    };
    for (index, mut light, mut tf) in &mut lights {
        if !field {
            light.intensity = 0.;
            continue;
        }
        if index.0 == 6 {
            // A short bounce lights the front of nearby characters and walls.
            tf.translation = cam.transform_point(vec3(0.09, 0.02, -0.77));
            light.color = match game.weapon {
                Weapon::Pulse => Color::srgb(0.12, 0.72, 1.),
                Weapon::Volt => Color::srgb(0.62, 1., 0.054),
                Weapon::Null => Color::srgb(0.78, 0.21, 1.),
            };
            light.radius = 0.28;
            light.range = 5.;
            light.intensity = if s.screen == Screen::Running {
                1284. * fx.kick.powi(2)
            } else {
                0.
            };
        } else if title && index.0 == 1 {
            tf.translation = vec3(1.34, 2.57, 9.65);
            light.color = Color::srgb(0.91, 0.61, 0.56);
            light.intensity = 810.;
        } else if let Some(e) = game.enemies.get(index.0) {
            let scale = if e.kind == Kind::Boss { 1.75 } else { 1. };
            let p = if title {
                vec3(0.09, 1.47, 8.72)
            } else {
                e.center()
            };
            let angle = (cam.translation.x - p.x).atan2(cam.translation.z - p.z);
            tf.translation = p + Quat::from_rotation_y(angle) * vec3(-0.97, 0.84, -0.68) * scale;
            light.color = if e.flash > 0. {
                Color::srgb(1., 0.4, 0.16)
            } else {
                key
            };
            light.radius = 0.3 * scale;
            light.range = 3.27 * scale;
            light.intensity = (if title {
                2800.
            } else {
                1940. + 2380. * e.windup + 13000. * e.flash
            }) * scale
                * scale;
        } else {
            light.intensity = 0.;
        }
    }
}
