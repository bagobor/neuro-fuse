//! A single stereo stream owns all stems. Frame-level automation cannot drift
//! percussion away from the riffs, even while the renderer changes frame rate.
use super::*;
use bevy::{
    audio::{AddAudioSource, ChannelCount, SampleRate, Source},
    reflect::TypePath,
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering::Relaxed},
    },
    time::Duration,
};

const RATE: u32 = 32_000;
const NAMES: [&str; 8] = [
    "descent_theme",
    "action0",
    "rush0",
    "action1",
    "rush1",
    "action2",
    "rush2",
    "distortion",
];
const TEMPO: [u32; 4] = [80, 120, 140, 160];
const DISTORTION: usize = NAMES.len() - 1;
const COLLAPSE_GAIN: f32 = 0.185;
type Channels = [f32; NAMES.len()];
type Pcm = [Box<[f32]>; NAMES.len()];

pub struct ScorePlugin;
impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Score>()
            .init_resource::<Mix>()
            .add_systems(Startup, queue)
            .add_systems(Update, (decode, automate).chain().after(controls));
    }
}

#[derive(Default)]
struct Knobs {
    gains: [AtomicU32; NAMES.len()],
    chapter: AtomicU32,
}
impl Knobs {
    fn publish(&self, levels: Channels, chapter: usize) {
        for (slot, v) in self.gains.iter().zip(levels) {
            slot.store(v.to_bits(), Relaxed);
        }
        self.chapter.store(chapter as u32, Relaxed);
    }
}

#[derive(Asset, TypePath, Clone)]
struct Score {
    clips: Arc<Pcm>,
    control: Arc<Knobs>,
}
impl Decodable for Score {
    type Decoder = Console;
    fn decoder(&self) -> Console {
        Console {
            bank: self.clone(),
            offset: [0; 4],
            gain: Channels::default(),
            target: Channels::default(),
            next_right: None,
            chapter: 0,
        }
    }
}
struct Console {
    bank: Score,
    offset: [usize; 4],
    gain: Channels,
    target: Channels,
    next_right: Option<f32>,
    chapter: usize,
}

impl Console {
    fn frame(&mut self) -> [f32; 2] {
        // New chapters start at the beginning of their first bar. A quieter
        // passage within the same chapter leaves the arrangement running.
        let controls = &*self.bank.control;
        let chapter = controls.chapter.load(Relaxed) as usize;
        if chapter != self.chapter {
            self.chapter = chapter;
            self.offset[chapter] = 0;
        }
        let mut out = [0.; 2];
        for (pair, (frame, bpm)) in self.offset.iter_mut().zip(TEMPO).enumerate() {
            let index = pair.saturating_mul(2).saturating_sub(1);
            // Open the percussion bus on an eighth-note boundary.
            let beat = (*frame as u64 * bpm as u64) % (RATE as u64 * 30) < bpm as u64;
            // Collapse borrows the active chapter's frame, even after a quiet passage.
            let collapse = (pair == chapter).then_some(DISTORTION);
            for i in (index..=pair * 2).chain(collapse) {
                let percussion = i != index && i != DISTORTION;
                if *frame % 32 == 0 || beat {
                    let target = f32::from_bits(controls.gains[i].load(Relaxed));
                    if !percussion || target < self.target[i] || beat {
                        self.target[i] = target;
                    }
                }
                let factor = if self.target[i] == 0. {
                    0.00115
                } else if percussion {
                    0.00041
                } else {
                    0.00032
                };
                self.gain[i] += (self.target[i] - self.gain[i]) * factor;
                if self.gain[i] < 0.00001 && self.target[i] == 0. {
                    self.gain[i] = 0.;
                    continue;
                }
                let pcm = &self.bank.clips[i];
                out[0] += pcm[*frame * 2] * self.gain[i];
                out[1] += pcm[*frame * 2 + 1] * self.gain[i];
            }
            *frame = (*frame + 1) % (self.bank.clips[index].len() / 2);
        }
        out
    }
}
impl Iterator for Console {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(right) = self.next_right.take() {
            return Some(right);
        }
        let [left, right] = self.frame();
        self.next_right = Some(right);
        Some(left)
    }
}
impl Source for Console {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap()
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[derive(Resource, Default)]
struct Mix {
    controls: Arc<Knobs>,
    pending: Option<[Handle<AudioSource>; NAMES.len()]>,
    task: Option<Task<Pcm>>,
    drive: f32,
    surge: f32,
    duck: f32,
    generation: u32,
}
fn queue(server: Res<AssetServer>, mut mix: ResMut<Mix>, s: Res<Session>) {
    if !s.capture {
        mix.pending = Some(NAMES.map(|name| server.load(format!("audio/{name}.wav"))));
    }
}
fn load_stems(sources: [AudioSource; NAMES.len()]) -> Pcm {
    let clips = sources.map(|src| {
        let stream = src.decoder();
        assert_eq!(stream.channels().get(), 2);
        assert_eq!(stream.sample_rate().get(), RATE);
        stream.collect::<Vec<_>>().into_boxed_slice()
    });
    for clip in &clips[..DISTORTION] {
        assert_eq!(
            clip.len(),
            clips[DISTORTION].len(),
            "Every music loop must share the Collapse stem's frame count"
        );
    }
    clips
}
fn decode(
    mut c: Commands,
    mut mix: ResMut<Mix>,
    samples: Res<Assets<AudioSource>>,
    mut scores: ResMut<Assets<Score>>,
) {
    if let Some(handles) = &mix.pending {
        if !handles.iter().all(|h| samples.contains(h)) {
            return;
        }
        let sources = mix
            .pending
            .take()
            .unwrap()
            .map(|h| samples.get(&h).unwrap().clone());
        mix.task = Some(AsyncComputeTaskPool::get().spawn(async move { load_stems(sources) }));
    }
    if let Some(task) = &mut mix.task
        && let Some(clips) = check_ready(task)
    {
        mix.task = None;
        let handle = scores.add(Score {
            clips: Arc::new(clips),
            control: mix.controls.clone(),
        });
        c.spawn(AudioPlayer::<Score>(handle));
    }
}

impl Mix {
    fn levels(&mut self, s: &Session, g: &Game, dt: f32) -> Channels {
        let mut levels = Channels::default();
        if self.generation != s.generation {
            self.drive = 0.;
            self.surge = 0.;
            self.duck = 0.;
            self.generation = s.generation;
        }
        if s.muted || s.capture {
            return levels;
        }
        let master = s.music_level as f32 / 8.;
        match s.screen {
            Screen::Title => levels[0] = 0.157,
            Screen::Pause | Screen::Controls => levels[0] = 0.082,
            Screen::Search => levels[0] = 0.103,
            Screen::Over if !s.arc.restored => levels[0] = 0.09,
            Screen::Running => {
                use sim::EventFx;
                for ev in &g.events {
                    match ev {
                        EventFx::Kill(..) | EventFx::Rip(_) | EventFx::Shard(_) => self.surge = 1.,
                        EventFx::Hurt | EventFx::Dash => self.surge = self.surge.max(0.63),
                        EventFx::Warning(..) | EventFx::Surge => self.duck = 0.32,
                        EventFx::Pack(..) => self.duck = self.duck.max(0.23),
                        _ => {}
                    }
                }
                self.duck = (self.duck - dt).max(0.);
                self.surge = (self.surge - dt * 0.42).max(0.);
                let boss = g.enemies.iter().find(|e| e.kind == sim::Kind::Boss);
                let exposed = g
                    .enemies
                    .iter()
                    .any(|e| e.pos.distance_squared(g.pos) < 36. || e.windup > 0.);
                let threat = if let Some(b) = boss {
                    [0., 0.3, 0.67, 1.][b.phase() as usize] + 0.2 * f32::from(g.mission.shield)
                } else {
                    g.mission.director.pressure
                };
                let power =
                    (0.80 * threat + 0.48 * self.surge + 0.2 * f32::from(exposed)).clamp(0., 1.);
                let speed = if power > self.drive { 4.5 } else { 0.68 };
                self.drive += (power - self.drive) * (1. - (-dt * speed).exp());
                let tension = (g.outside() && g.enemies.is_empty())
                    || (g.circuit.chapter == 1 && !g.circuit.open.contains(&true))
                    || (g.wave < 3 && g.mission.director.phase == sim::director::Phase::Rest);
                if tension {
                    levels[0] = 0.245;
                } else {
                    let layer = 2 * g.wave - 1;
                    levels[layer] = 0.298 + 0.043 * self.drive;
                    levels[layer + 1] = 0.241 * self.drive;
                }
                levels[DISTORTION] = COLLAPSE_GAIN * g.neural.blend;
                let duck = 1. - 0.26 * (self.duck / 0.14).min(1.);
                for gain in &mut levels {
                    *gain *= duck;
                }
            }
            _ => {}
        }
        levels.map(|v| v * master)
    }
}
fn automate(mut mix: ResMut<Mix>, s: Res<Session>, g: Res<Game>, time: Res<Time>) {
    let levels = mix.levels(&s, &g, time.delta_secs().min(0.1));
    mix.controls
        .publish(levels, if s.title() { 0 } else { g.wave });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paired_tracks_share_the_downbeat_and_wrap_in_sync() {
        let clips = std::array::from_fn(|i| {
            (0..32)
                .map(|j| {
                    if i == 2 || i == 1 || i == DISTORTION {
                        0.0003 * (j + 1) as f32
                    } else {
                        0.
                    }
                })
                .collect::<Vec<_>>()
                .into_boxed_slice()
        });
        let score = Score {
            clips: Arc::new(clips),
            control: default(),
        };
        let mut decoder = score.decoder();
        // Start mid-loop on the title screen so only the selected chapter resets.
        for _ in 0..9 {
            decoder.frame();
        }
        let mut gains = Channels::default();
        gains[1] = 0.36;
        gains[2] = 0.24;
        gains[DISTORTION] = COLLAPSE_GAIN;
        score.control.publish(gains, 1);
        for i in 0..3200 {
            let output = decoder.frame();
            let m = decoder.gain[1] + decoder.gain[2] + decoder.gain[DISTORTION];
            let sample = (i * 2 % 32) as f32;
            assert!((output[0] - 0.0003 * (sample + 1.) * m).abs() < 1e-7);
            assert!((output[1] - 0.0003 * (sample + 2.) * m).abs() < 1e-7);
        }
        assert!(decoder.gain[DISTORTION] > 0.09);
    }
    #[test]
    fn collapse_uses_live_blend_and_stays_out_of_other_screens() {
        let mut session = Session {
            screen: Screen::Running,
            music_level: 8,
            ..default()
        };
        let mut game = Game::new();
        let mut mix = Mix::default();
        for blend in [0., 0.5, 1.] {
            game.neural.blend = blend;
            assert_eq!(
                mix.levels(&session, &game, 0.02)[DISTORTION],
                COLLAPSE_GAIN * blend
            );
        }
        game.events.push(sim::EventFx::Surge);
        assert!(mix.levels(&session, &game, 0.02)[DISTORTION] < COLLAPSE_GAIN);
        for screen in [
            Screen::Title,
            Screen::Pause,
            Screen::Vault,
            Screen::Echo,
            Screen::Flashback,
            Screen::Search,
        ] {
            session.screen = screen;
            assert_eq!(mix.levels(&session, &game, 0.02)[DISTORTION], 0.);
        }
    }
    #[test]
    fn score_follows_damage_and_ducks_under_cues() {
        let mut s = Session {
            screen: Screen::Running,
            music_level: 8,
            ..default()
        };
        let mut g = Game::new();
        let mut mix = Mix::default();
        let quiet = mix.levels(&s, &g, 0.02);
        assert!(quiet[0] > 0. && quiet[1] == 0.);
        g.circuit.open[0] = true;
        let calm = mix.levels(&s, &g, 0.02);
        g.mission.director.pressure = 1.;
        g.events.push(sim::EventFx::Hurt);
        for _ in 0..60 {
            mix.levels(&s, &g, 1. / 60.);
        }
        let loud = mix.levels(&s, &g, 0.02);
        assert!(loud[2] > calm[2] + 0.2);
        g.events = vec![sim::EventFx::Surge];
        let duck = mix.levels(&s, &g, 0.02);
        assert!(duck[1] < loud[1] * 0.82 && duck[2] < loud[2]);
        s.screen = Screen::Flashback;
        assert_eq!(mix.levels(&s, &g, 0.1), Channels::default());
        s.screen = Screen::Running;
        s.muted = true;
        assert_eq!(mix.levels(&s, &g, 0.1), Channels::default());
    }
    #[test]
    fn decoded_stems_are_full_length_with_headroom() {
        let clips = load_stems(NAMES.map(|name| {
            AudioSource {
                bytes: std::fs::read(format!("assets/audio/{name}.wav"))
                    .unwrap()
                    .into(),
            }
        }));
        for track in &clips {
            assert_eq!(track.len(), 48 * RATE as usize * 2);
        }
        for pair in clips[1..DISTORTION].as_chunks::<2>().0 {
            let peak = pair[0]
                .iter()
                .zip(&pair[1])
                .zip(&clips[DISTORTION])
                .map(|((a, b), d)| (0.341 * a + 0.241 * b + COLLAPSE_GAIN * d).abs())
                .fold(0., f32::max);
            assert!((0.15..0.70).contains(&peak), "peak {peak}");
        }
    }
}
