use super::*;
use bevy::audio::Volume;

#[derive(Resource)]
pub struct Cues {
    score: [Handle<AudioSource>; 3],
    voice: [Handle<AudioSource>; 9],
}
#[derive(Component)]
pub struct Sting;
pub fn load(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Cues {
        score: ["intro", "descent", "core"].map(|s| server.load(format!("audio/{s}.wav"))),
        voice: std::array::from_fn(|i| server.load(format!("audio/ada{i}.wav"))),
    });
}
pub fn reel(g: &Game) -> usize {
    if g.status == Status::Won { 4 } else { g.wave }
}
pub fn duration(n: usize) -> f32 {
    match n {
        4 => 5.7,
        3 => 9.6,
        _ => 13.6,
    }
}
pub fn line(n: usize, t: f32) -> usize {
    match n {
        4 => 8,
        3 => 6 + usize::from(t >= 4.5),
        _ => (n - 1) * 3 + (t / 4.5).floor().min(2.) as usize,
    }
}
pub fn score(
    mut commands: Commands,
    session: Res<Session>,
    game: Res<Game>,
    cues: Res<Cues>,
    active: Query<Entity, With<Sting>>,
    mut state: Local<(usize, usize)>,
) {
    let n = if session.screen == Screen::Film && !session.muted {
        reel(&game)
    } else {
        0
    };
    if n != state.0 {
        for e in &active {
            commands.entity(e).despawn();
        }
        if n > 0 && n < 4 {
            commands.spawn((
                Sting,
                AudioPlayer::new(cues.score[n - 1].clone()),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.22)),
            ));
        }
        *state = (n, usize::MAX);
    }
    if n == 0 {
        return;
    }
    let index = line(n, session.since);
    if index != state.1 && session.since > 0.15 {
        state.1 = index;
        commands.spawn((
            Sting,
            AudioPlayer::new(cues.voice[index].clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.68)),
        ));
    }
}
fn ease(x: f32) -> f32 {
    let a = x.clamp(0., 1.);
    a * a * (3. - 2. * a)
}
pub fn shot(g: &Game, t: f32, tf: &mut Transform, proj: &mut Projection) {
    let n = reel(g);
    let u = ease(t / 4.5);
    let v = ease((t - 4.5) / 4.5);
    let end = ease((t - duration(n) + 1.5) / 1.5);
    let ada = vec3(-33.5, 2., -3.8);
    let (eye, focus, roll, fov) = match n {
        4 => (
            ada + vec3(0.4, 0., 1.54).lerp(vec3(-0.6, 0.02, 5.1), u),
            ada - Vec3::Y * 0.36 * u,
            -0.03 * u,
            44.,
        ),
        1 if t < 4.5 => (
            ada + vec3(-2.2, -0.44, 4.8).lerp(vec3(0.5, 0.11, 1.87), u),
            ada - Vec3::Y * (0.29 - 0.29 * u),
            0.084 - 0.10 * u,
            48.,
        ),
        2 if t < 4.5 => (
            vec3(-29., 1.04, -2.7).lerp(vec3(-34., 2.01, -4.85), u),
            vec3(-31. - 2.58 * u, 1.64, -7.),
            -0.055,
            57.,
        ),
        3 if t < 4.5 => (
            vec3(3.6, 4., -16.).lerp(vec3(-1.1, 9., -10.), u),
            vec3(0., 7. + u * 2., -25.),
            0.085 - u * 0.055,
            56. + u * 7.,
        ),
        1 if t < 9. => {
            let base = g.enemies[0].pos;
            (
                base + vec3(-1.2, 0.5, 4.).lerp(vec3(0.64, 1.7, 1.61), v),
                base + vec3(0., 1.72, 0.23),
                0.08 * (1. - v),
                53. - v * 8.,
            )
        }
        2 if t < 9. => (
            vec3(3.2, 3.5, -16.).lerp(vec3(-2.9, 10., -15.), v),
            vec3(0., 9., -25.),
            0.22 - v * 0.28,
            66.,
        ),
        3 if t < 7.85 => (
            ada + vec3(0.69, 0.37, 2.5).lerp(vec3(-0.35, -0.04, 1.36), v),
            ada,
            0.06 - 0.08 * v,
            46.,
        ),
        _ => {
            let p = ease((t - 9.) / 3.15);
            (
                vec3(-2., 6., 12.)
                    .lerp(vec3(0., 3.4, 15.8), p)
                    .lerp(g.pos, end),
                vec3(0., 3.85, -10.).lerp(vec3(0., g.pos.y, -10.), end),
                -0.056 * (1. - p) * (1. - end),
                57. + 13. * end,
            )
        }
    };
    *tf = Transform::from_translation(eye).looking_at(focus, Vec3::Y);
    tf.rotate_local_z(roll);
    if let Projection::Perspective(p) = proj {
        p.fov = fov.to_radians();
    }
}
