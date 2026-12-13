//! One stereo source plays the short effects. Decode and allocate before playback.
use super::NAMES;
use crate::Session;
use bevy::{
    audio::{AddAudioSource, ChannelCount, SampleRate, Source},
    prelude::*,
    reflect::TypePath,
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{
            AtomicBool, AtomicU64,
            Ordering::{Acquire, Release},
        },
        mpsc::{Receiver, SyncSender, sync_channel},
    },
    time::Duration,
};

const RATE: u32 = 32_000;
const VOICES: usize = 32;
const QUEUE: usize = VOICES * 2;
type Stereo = [f32; 2];

pub(super) struct MixerPlugin;

impl Plugin for MixerPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Bank>()
            .init_resource::<Bus>()
            .add_systems(Startup, preload)
            .add_systems(Update, load);
    }
}

#[derive(Resource, Default)]
pub(super) struct Bus(Arc<Control>);

#[derive(Default)]
struct Control {
    // Only the producer and decoder constructor access the sender. The audio
    // callback owns its receiver and never has to acquire this mutex.
    sender: Mutex<Option<SyncSender<Play>>>,
    epoch: AtomicU64,
    changed: AtomicBool,
}

struct Play {
    epoch: u64,
    index: usize,
    gain: Stereo,
    speed: f32,
    alpha: f32,
}

impl Bus {
    pub(super) fn play(&self, name: &'static str, gain: f32, pan: f32, rate: f32, muffled: f32) {
        if gain <= 0. || rate <= 0. || ![gain, pan, rate, muffled].iter().all(|x| x.is_finite()) {
            return;
        }
        let Some(index) = NAMES.iter().position(|&key| key == name) else {
            return;
        };
        let sender = self.0.sender.lock().unwrap();
        let Some(tx) = sender.as_ref() else { return };
        let pan = pan.clamp(-1., 1.);
        let g = gain.min(8.) * std::f32::consts::FRAC_1_SQRT_2;
        let play = Play {
            epoch: self.0.epoch.load(Acquire),
            index,
            gain: [g * (1. - pan).sqrt(), g * (1. + pan).sqrt()],
            speed: rate.clamp(0.125, 4.),
            // One-pole low-pass, from bypass to about 750 Hz at full occlusion.
            alpha: 0.137_f32.powf(muffled.clamp(0., 1.)),
        };
        if tx.try_send(play).is_ok() {
            self.0.changed.store(true, Release);
        }
    }

    pub(super) fn clear(&self) {
        // Clearing must succeed even if an effect storm has filled the channel.
        self.0.epoch.fetch_add(1, Release);
        self.0.changed.store(true, Release);
    }
}

struct Clip {
    pcm: Box<[Stereo]>,
    step: f64,
}

impl Clip {
    fn decode(source: &AudioSource) -> Self {
        let mut samples = source.decoder();
        let channels = samples.channels().get();
        assert!(matches!(channels, 1 | 2));
        let step = f64::from(samples.sample_rate().get()) / f64::from(RATE);
        let pcm = std::iter::from_fn(|| {
            let left = samples.next()?;
            let right = if channels == 1 { left } else { samples.next()? };
            Some([left, right])
        })
        .collect();
        Self { pcm, step }
    }
}

#[derive(Resource)]
struct Loading {
    pending: Vec<Handle<AudioSource>>,
    task: Option<Task<Vec<Clip>>>,
}

fn preload(mut commands: Commands, server: Res<AssetServer>, session: Res<Session>) {
    if !session.capture {
        commands.insert_resource(Loading {
            pending: NAMES
                .iter()
                .map(|name| server.load(format!("audio/{name}.wav")))
                .collect(),
            task: None,
        });
    }
}

fn load(
    mut commands: Commands,
    loading: Option<ResMut<Loading>>,
    assets: Res<Assets<AudioSource>>,
    server: Res<AssetServer>,
    mut banks: ResMut<Assets<Bank>>,
    bus: Res<Bus>,
) {
    let Some(mut loading) = loading else { return };
    if loading.task.is_none() {
        if loading
            .pending
            .iter()
            .any(|h| !assets.contains(h) && !server.load_state(h.id()).is_failed())
        {
            return;
        }
        let sources: Vec<_> = loading
            .pending
            .drain(..)
            .map(|h| assets.get(&h).cloned())
            .collect();
        loading.task = Some(AsyncComputeTaskPool::get().spawn(async move {
            sources
                .iter()
                .map(|src| match src {
                    Some(source) => Clip::decode(source),
                    None => Clip {
                        pcm: Box::default(),
                        step: 1.,
                    },
                })
                .collect()
        }));
    }
    if let Some(task) = &mut loading.task
        && let Some(clips) = check_ready(task)
    {
        let bank = banks.add(Bank {
            clips: clips.into(),
            controls: bus.0.clone(),
        });
        commands.spawn(AudioPlayer::<Bank>(bank));
        commands.remove_resource::<Loading>();
    }
}

#[derive(Asset, TypePath, Clone)]
struct Bank {
    clips: Arc<[Clip]>,
    controls: Arc<Control>,
}

impl Decodable for Bank {
    type Decoder = Mixer;

    fn decoder(&self) -> Mixer {
        let (tx, rx) = sync_channel(QUEUE);
        *self.controls.sender.lock().unwrap() = Some(tx);
        Mixer {
            bank: self.clone(),
            rx,
            epoch: self.controls.epoch.load(Acquire),
            voices: Vec::with_capacity(VOICES),
            right: None,
        }
    }
}

struct Voice {
    play: Play,
    frame: f64,
    filtered: Stereo,
}

impl Voice {
    fn mix(&mut self, clip: &Clip, out: &mut Stereo) -> bool {
        let i = self.frame as usize;
        let Some(a) = clip.pcm.get(i) else {
            return false;
        };
        let b = clip.pcm.get(i + 1).unwrap_or(&[0.; 2]);
        let frac = self.frame.fract() as f32;
        for (ch, sum) in out.iter_mut().enumerate() {
            let x = a[ch] + (b[ch] - a[ch]) * frac;
            self.filtered[ch] += self.play.alpha * (x - self.filtered[ch]);
            *sum += self.filtered[ch] * self.play.gain[ch];
        }
        self.frame += clip.step * f64::from(self.play.speed);
        self.frame < clip.pcm.len() as f64
    }
}

struct Mixer {
    bank: Bank,
    rx: Receiver<Play>,
    epoch: u64,
    voices: Vec<Voice>,
    right: Option<f32>,
}

// Keep quiet cues linear and reserve headroom for music and dialogue.
fn limit(x: f32) -> f32 {
    let over = x.abs() - 0.52;
    if over <= 0. {
        x
    } else {
        (0.52 + 0.34 * over / (0.34 + over)).copysign(x)
    }
}

impl Mixer {
    fn receive(&mut self) {
        let controls = &self.bank.controls;
        if !controls.changed.load(Acquire) || !controls.changed.swap(false, Acquire) {
            return;
        }
        self.epoch = controls.epoch.load(Acquire);
        self.voices.retain(|v| v.play.epoch == self.epoch);
        for play in self.rx.try_iter().take(QUEUE) {
            if play.epoch != self.epoch {
                continue;
            }
            if self.voices.len() == VOICES {
                // Prefer a new attack to the oldest decay.
                self.voices.remove(0);
            }
            self.voices.push(Voice {
                play,
                frame: 0.,
                filtered: [0.; 2],
            });
        }
    }

    fn frame(&mut self) -> Stereo {
        self.receive();
        let mut out = [0.; 2];
        self.voices
            .retain_mut(|v| v.mix(&self.bank.clips[v.play.index], &mut out));
        out.map(limit)
    }
}

impl Iterator for Mixer {
    type Item = f32;
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(right) = self.right.take() {
            return Some(right);
        }
        let [left, right] = self.frame();
        self.right = Some(right);
        Some(left)
    }
}

impl Source for Mixer {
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

#[cfg(test)]
pub(super) fn offline() -> (Bus, impl Iterator<Item = f32>) {
    let bus = Bus::default();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/audio");
    let clips = NAMES
        .iter()
        .map(|name| {
            let path = dir.join(format!("{name}.wav"));
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            Clip::decode(&AudioSource {
                bytes: bytes.into(),
            })
        })
        .collect();
    let mixer = Bank {
        clips,
        controls: bus.0.clone(),
    }
    .decoder();
    (bus, mixer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(pcm: &[Stereo], step: f64) -> (Bus, Mixer) {
        let bus = Bus::default();
        let mixer = Bank {
            controls: bus.0.clone(),
            clips: Arc::from([Clip {
                pcm: pcm.into(),
                step,
            }]),
        }
        .decoder();
        (bus, mixer)
    }

    #[test]
    fn bundled_effects_decode_and_play_through_the_preview_stream() {
        let (bus, mut samples) = offline();
        bus.play(NAMES[0], 0.4, 0., 1., 0.);
        let mut peak = 0_f32;
        for v in samples.by_ref().take(RATE as usize * 2) {
            assert!(v.is_finite());
            peak = peak.max(v.abs());
        }
        assert!(peak > 0.0001);
        bus.clear();
        assert!(samples.take(128).all(|v| v == 0.));
    }

    #[test]
    fn stereo_and_resampling_preserve_interleaving() {
        let (bus, mut m) = setup(&[[0., 0.], [0.2, -0.1], [0.4, -0.2]], 1.5);
        bus.play(NAMES[0], 1., 0., 1. / 3., 0.);
        assert_eq!(m.frame(), [0.; 2]);
        let gain = std::f32::consts::FRAC_1_SQRT_2;
        assert!((m.next().unwrap() - 0.1 * gain).abs() < 1e-6);
        assert!((m.next().unwrap() + 0.05 * gain).abs() < 1e-6);
        assert!((m.frame()[0] - 0.2 * gain).abs() < 1e-6);
        for _ in 0..4 {
            m.frame();
        }
        assert!(m.voices.is_empty());
    }

    #[test]
    fn clearing_discards_queued_and_playing_voices_without_muting_later_events() {
        let (bus, mut m) = setup(&[[0.25; 2]; 8], 1.);
        bus.play(NAMES[0], 1., -1., 1., 0.);
        let [l, r] = m.frame();
        assert!(l > 0.2 && r == 0.);
        bus.play(NAMES[0], 1., -1., 1., 0.);
        bus.clear();
        bus.play(NAMES[0], 1., 1., 1., 1.);
        let [l, r] = m.frame();
        assert!(l == 0. && r > 0. && r < 0.05);
        bus.clear();
        assert_eq!(m.frame(), [0.; 2]);
    }

    #[test]
    fn voice_limit_and_clear_survive_a_saturated_queue() {
        let (bus, mut m) = setup(&[[1.; 2]; 8], 1.);
        for _ in 0..QUEUE * 3 {
            bus.play(NAMES[0], 1., 0., 1., 0.);
        }
        let [l, r] = m.frame();
        assert!(l == r && (0.52..0.861).contains(&l));
        assert_eq!(m.voices.len(), VOICES);
        for _ in 0..QUEUE * 3 {
            bus.play(NAMES[0], 1., 0., 1., 0.);
        }
        bus.clear();
        assert_eq!(m.frame(), [0.; 2]);
        assert!(m.voices.is_empty());
    }
}
