//! The six memory films use their own clock. No simulation step runs during playback.
use super::*;
use bevy::{
    audio::Volume,
    post_process::dof::{DepthOfField, DepthOfFieldMode},
};
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::LazyLock;
mod shots;
mod staging;
pub use staging::{direct, setup};

pub const LENGTH: f32 = 39.;
#[derive(Default)]
pub struct Playback {
    pub replay: bool,
    pub paused: bool,
    pub unfocused: bool,
}
impl Playback {
    pub fn held(&self) -> bool {
        self.paused || self.unfocused
    }
}
fn origin(film: usize) -> Vec3 {
    match film {
        0 => scene::SEA,
        1 => Vec3::Y * 1220.,
        2 => Vec3::Y * 1620.,
        3 | 5 => Vec3::Y * 2020.,
        _ => Vec3::Y * 2420.,
    }
}
fn ease(v: f32) -> f32 {
    let t = v.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn progress(t: f32, a: f32, b: f32) -> f32 {
    ease((t - a) / (b - a))
}
fn peak(t: f32, when: f32, width: f32) -> f32 {
    (-((t - when) / width).powi(2)).exp()
}

pub fn camera(s: &Session, tf: &mut Transform, proj: &mut Projection) {
    let (pose, fov, _) = shots::frame(s.arc.selected, s.since);
    *tf = pose;
    if let Projection::Perspective(p) = proj {
        p.fov = fov.to_radians();
    }
}

static LINES: LazyLock<Vec<(usize, f32, f32)>> = LazyLock::new(|| {
    let lengths = include_str!("../../art/voice_lengths.txt")
        .lines()
        .map(|x| x.parse::<f32>().unwrap());
    include_str!("../../art/flashbacks.tsv")
        .lines()
        .zip(lengths)
        .map(|(row, len)| {
            let mut fields = row.split('\t');
            let film = fields.next().unwrap().parse::<usize>().unwrap();
            let start = fields.next().unwrap().parse::<f32>().unwrap();
            (film, start, start + len + 0.39)
        })
        .collect()
});
pub fn caption(i: usize, t: f32) -> Option<usize> {
    LINES
        .iter()
        .position(|&(film, a, b)| i == film && (a..b).contains(&t))
}

pub fn flash(i: usize, t: f32) -> (f32, Color) {
    let amber = Color::srgb(1., 0.73, 0.42);
    let blue = Color::srgb(0.62, 0.88, 1.);
    match i {
        0 => (0.20 * peak(t, 16.5, 0.29), amber),
        1 => (0.27 * peak(t, 30.35, 0.31), blue),
        2 => (0.12 * peak(t, 16.45, 0.18), blue),
        3 => (0.24 * peak(t, 28.9, 0.16), Color::srgb(1., 0.08, 0.11)),
        4 => (
            0.43 * peak(t, 19.88, 0.25) + 0.23 * peak(t, 32.25, 0.28),
            blue,
        ),
        _ => (
            0.58 * peak(t, 22.98, 0.108) + 0.12 * peak(t, 33.7, 0.44),
            amber,
        ),
    }
}

#[derive(Resource)]
pub struct Tracks([Handle<AudioSource>; 6]);
#[derive(Component)]
pub struct Score;
type SoundData<'a> = (Entity, Option<&'a mut AudioSink>);

type GameSound = (
    With<AudioPlayer>,
    Without<Score>,
    Without<scene::Playing>,
    Without<cinema::Sting>,
);
pub fn sound(
    mut commands: Commands,
    s: Res<Session>,
    audio: Res<Tracks>,
    mut track: Query<SoundData, With<Score>>,
    effects: Query<Entity, GameSound>,
) {
    if s.screen != Screen::Flashback {
        for (id, _) in &mut track {
            commands.entity(id).despawn();
        }
        return;
    }
    if s.capture {
        return;
    }
    if track.is_empty() {
        for e in &effects {
            commands.entity(e).despawn();
        }
        let settings = PlaybackSettings {
            volume: Volume::Linear(if s.muted { 0. } else { 0.69 }),
            paused: s.flash.held(),
            ..PlaybackSettings::ONCE
        };
        commands.spawn((
            Score,
            AudioPlayer::new(audio.0[s.arc.selected].clone()),
            settings,
        ));
    }
    for (_, sink) in &mut track {
        let Some(mut sink) = sink else {
            continue;
        };
        sink.set_volume(Volume::Linear(if s.muted { 0. } else { 0.69 }));
        if s.flash.held() {
            if !sink.is_paused() {
                sink.pause();
            }
            continue;
        }
        if sink.is_paused() {
            sink.play();
        }
        // Bring the soundtrack back to picture after a stalled render or a device change.
        let pos = sink.position().as_secs_f32();
        if !sink.empty() && pos > 0. && (pos - s.since).abs() > 0.15 {
            let _ = sink.try_seek(std::time::Duration::from_secs_f32(s.since));
        }
    }
}

/// Sample the live camera on the sound and action beats. The movie export option
/// steps that same timeline at a fixed 24 fps, independent of the host GPU.
pub fn inspect(
    mut c: Commands,
    mut s: ResMut<Session>,
    target: Res<Capture>,
    mut frame: Local<usize>,
    mut exit: MessageWriter<AppExit>,
) {
    const CUTS: [[f32; 12]; 6] = [
        [3., 6.3, 9., 13., 15.8, 17., 18.2, 21., 25., 30., 34.7, 37.],
        [2., 5., 8., 11.8, 14., 17., 18.8, 21., 24., 27., 29., 35.],
        [2., 5., 7.9, 11., 14.6, 17.8, 19.6, 23., 27., 30., 33., 37.],
        [3., 6., 8., 13., 17., 21., 23., 25., 27., 30., 34., 37.],
        [2., 4.7, 8., 11., 12., 14., 17., 19.5, 21., 26., 30., 36.],
        [3., 6., 9., 11.3, 15., 19., 22., 23.1, 26., 29., 32., 36.],
    ];
    *frame += 1;
    let one = std::env::args()
        .find_map(|a| {
            a.strip_prefix("--film=")
                .and_then(|s| s.parse::<usize>().ok())
        })
        .filter(|n| (1..=6).contains(n));
    let (film, t, path, end) = if let Some(n) = one {
        let k = frame.saturating_sub(120);
        let limit = (LENGTH * 24.) as usize;
        (
            n - 1,
            k as f32 / 24.,
            (*frame >= 120 && k < limit).then(|| format!("take{k:04}.png")),
            k > limit + 40,
        )
    } else {
        let k = frame.saturating_sub(84);
        let index = k / 8;
        let n = (index / 12).min(5);
        (
            n,
            CUTS[n][index % 12],
            (*frame >= 84 && index < 72 && k % 8 == 7)
                .then(|| format!("m{n}_{:02}.png", index % 12)),
            index > 75,
        )
    };
    if *frame == 1 || s.arc.selected != film {
        s.arc.recover(film);
        s.start_flashback(false);
    }
    s.since = t;
    if let Some(path) = path {
        c.spawn(Screenshot::image(target.0.clone()))
            .observe(save_to_disk(path));
    }
    if end {
        exit.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_shot_and_caption_is_inside_its_reel() {
        assert!((30.0..=50.).contains(&LENGTH));
        for (n, shots) in shots::SHOTS.iter().enumerate() {
            assert!(shots.len() >= 7);
            assert_eq!(shots[0].start, 0.);
            assert!(shots.windows(2).all(|w| w[0].end == w[1].start));
            assert_eq!(shots.last().unwrap().end, LENGTH);
            let lines: Vec<_> = LINES.iter().enumerate().filter(|(_, l)| l.0 == n).collect();
            assert_eq!(lines.len(), 6);
            for (j, &(_, start, end)) in lines {
                assert!(end > start && end < LENGTH);
                assert_eq!(caption(n, (start + end) * 0.5), Some(j));
            }
            for k in 0..=2340 {
                let (cam, fov, dist) = shots::frame(n, k as f32 / 60.);
                assert!(cam.rotation.is_finite() && cam.translation.is_finite());
                assert!(dist > 0.1 && (10.0..60.).contains(&fov));
            }
        }
    }
}
