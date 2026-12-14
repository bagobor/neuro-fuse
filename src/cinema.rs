//! Direction, dialogue and the six campaign reels share one clock.
use super::*;
use bevy::audio::Volume;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;
mod cast;
mod inspect;
mod sets;
mod shots;
pub use inspect::inspect;

pub struct CinemaPlugin;
impl Plugin for CinemaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<sets::WindowFilm>::default(),
            MaterialPlugin::<sets::Air>::default(),
        ))
        .add_systems(Startup, (load, sets::build))
        .add_systems(
            Update,
            (sets::stage, cast::act, shots::lens)
                .chain()
                .after(story::film::direct)
                .before(ui::draw),
        );
    }
}
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Room {
    Train,
    Lab,
    Clock,
    Sea,
    Arrival,
}
impl Room {
    fn origin(self) -> Vec3 {
        Vec3::Y
            * match self {
                Self::Train => 3410.,
                Self::Lab => 4010.,
                Self::Clock => 4610.,
                Self::Sea => 820.,
                Self::Arrival => 0.,
            }
    }
}
#[derive(Resource)]
pub struct Cues([Handle<AudioSource>; 6]);
#[derive(Component)]
pub struct Sting(usize);
fn load(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Cues(std::array::from_fn(|i| {
        server.load(format!("audio/reel_{}.wav", i + 1))
    })));
}
pub fn reel(g: &Game) -> usize {
    if g.status == Status::Won { 4 } else { g.wave }
}
pub fn current(s: &Session, g: &Game) -> Option<usize> {
    match s.screen {
        Screen::Film => Some(reel(g)),
        Screen::Reply => Some(5),
        Screen::Shore => Some(6),
        _ => None,
    }
}
pub const fn duration(n: usize) -> f32 {
    [0., 36., 36., 36., 18., 14., 28.][n]
}
pub struct Line {
    reel: usize,
    start: f32,
    end: f32,
    ren: bool,
    offset: usize,
}
static SCRIPT: LazyLock<Vec<Line>> = LazyLock::new(|| {
    include_str!("../art/screenplay.tsv")
        .lines()
        .map(|row| {
            let mut f = row.split('\t');
            let reel = f.next().unwrap().parse().unwrap();
            let start: f32 = f.next().unwrap().parse().unwrap();
            let ren = f.next() == Some("Ren");
            let _text = f.next();
            let offset = f.next().unwrap().parse().unwrap();
            let samples: f32 = f.next().unwrap().parse().unwrap();
            Line {
                reel,
                start,
                end: start + samples / 24000.,
                ren,
                offset,
            }
        })
        .collect()
});
pub fn caption(n: usize, t: f32) -> Option<usize> {
    SCRIPT
        .iter()
        .position(|line| line.reel == n && (line.start - 0.07..line.end + 0.32).contains(&t))
}
// Follow the recorded syllables. Attack, sustain and release come from short PCM windows.
fn voice(n: usize, t: f32, ren: bool) -> f32 {
    let Some(line) = SCRIPT
        .iter()
        .find(|l| l.ren == ren && l.reel == n && (l.start..l.end).contains(&t))
    else {
        return 0.;
    };
    let pcm = include_bytes!("../art/lines.wav");
    let index = ((t - line.start) * 24000.) as usize;
    let first = 44 + (line.offset + index.saturating_sub(336)) * 2;
    let last = (first + 1740)
        .min(44 + (line.offset + ((line.end - line.start) * 24000.) as usize) * 2)
        .min(pcm.len());
    let sum = pcm[first..last]
        .as_chunks::<2>()
        .0
        .iter()
        .step_by(4)
        .map(|p| f32::from(i16::from_le_bytes([p[0], p[1]])).abs())
        .sum::<f32>();
    (sum / 620000.).clamp(0., 1.)
}
pub fn score(
    mut commands: Commands,
    s: Res<Session>,
    g: Res<Game>,
    bank: Res<Cues>,
    mut active: Query<(Entity, &Sting, Option<&mut AudioSink>)>,
) {
    let now = current(&s, &g);
    let mut playing = false;
    for (e, track, sink) in &mut active {
        if Some(track.0) != now {
            commands.entity(e).despawn();
            continue;
        }
        playing = true;
        if let Some(mut sink) = sink {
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
            let pos = sink.position().as_secs_f32();
            if !sink.empty()
                && pos > 0.
                && (pos - s.since).abs() > 0.15
                && s.since < duration(track.0)
            {
                let _ = sink.try_seek(std::time::Duration::from_secs_f32(s.since));
            }
        }
    }
    if let Some(n) = now
        && !playing
        && !s.capture
        && s.since < duration(n)
    {
        commands.spawn((
            Sting(n),
            AudioPlayer::new(bank.0[n - 1].clone()),
            PlaybackSettings {
                paused: s.flash.held(),
                volume: Volume::Linear(if s.muted { 0. } else { 0.69 }),
                ..PlaybackSettings::ONCE
            },
        ));
    }
}
fn ease(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn pulse(t: f32, at: f32, width: f32) -> f32 {
    (-((t - at) / width).powi(2)).exp()
}
pub fn shot(g: &Game, t: f32, tf: &mut Transform, proj: &mut Projection) {
    frame(reel(g), g, t, tf, proj);
}
pub fn frame(n: usize, g: &Game, t: f32, tf: &mut Transform, proj: &mut Projection) {
    let shot = shots::sample(n, g, t);
    *tf = shot.camera;
    if let Projection::Perspective(p) = proj {
        p.fov = shot.lens.to_radians();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapter_cameras_reach_the_playable_view_without_a_jump() {
        for n in 1..=3 {
            let mut g = Game::new();
            Session {
                capture: true,
                ..default()
            }
            .enter(&mut g, n);
            g.depart(None);
            let view = shots::sample(n, &g, duration(n));
            assert_eq!(view.room, Room::Arrival);
            assert!(view.camera.translation.abs_diff_eq(g.pos, 0.00001));
            let facing = Quat::from_euler(EulerRot::YXZ, g.yaw, g.pitch, 0.);
            assert!(view.camera.rotation.angle_between(facing).abs() < 0.001);
            assert_eq!(view.lens, 70.);
        }
    }

    #[test]
    fn cues_match_the_mixes_and_each_spoken_line_has_a_caption() {
        let g = Game::new();
        let atlas = include_str!("../assets/screenplay.txt");
        let mut samples = 0;
        for (i, line) in SCRIPT.iter().enumerate() {
            assert_eq!(line.offset, samples);
            samples += ((line.end - line.start) * 24000.).round() as usize;
            assert!(line.start >= 0. && line.start < line.end && line.end <= duration(line.reel));
            assert_eq!(caption(line.reel, line.start), Some(i));
            assert!(atlas.contains(&format!("c-line{i} ")));
        }
        assert_eq!(44 + samples * 2, include_bytes!("../art/lines.wav").len());
        for n in 1..=6 {
            let path = format!("assets/audio/reel_{n}.wav");
            let audio = std::fs::read(path).unwrap();
            assert_eq!(&audio[8..12], b"WAVE");
            assert_eq!(u32::from_le_bytes(audio[24..28].try_into().unwrap()), 24000);
            assert_eq!(audio.len(), 44 + duration(n) as usize * 24000 * 4);
            let mut levels = [0.0_f32; 2];
            for i in 0..(duration(n) * 24.) as usize {
                let t = i as f32 / 24.;
                let view = shots::sample(n, &g, t);
                assert!(
                    view.camera.translation.is_finite() && view.camera.rotation.is_normalized()
                );
                for (index, ren) in [true, false].into_iter().enumerate() {
                    let v = voice(n, t, ren);
                    assert!((0.0..=1.0).contains(&v));
                    levels[index] = levels[index].max(v);
                }
            }
            assert!(levels.iter().all(|&peak| peak > 0.1));
        }
    }
}
