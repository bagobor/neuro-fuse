//! Short sounds in player space. The music and story have separate playback clocks.
use super::*;
use map::Action;
use sim::{
    Call, Cue, EventFx, Kind, Weapon, Zone,
    neural::{Flavor, Signal},
};
mod mixer;
use mixer::Bus;

const NAMES: &[&str] = &[
    "hunt_rush",
    "hunt_scythe",
    "hunt_quake",
    "hunt_spiral",
    "hunt_slam",
    "hunt_crash",
    "hunt_shear",
    "hunt_veil",
    "hunt_block",
    "field_clue",
    "field_open",
    "field_lore",
    "fx_pulse0",
    "fx_pulse1",
    "fx_pulse2",
    "fx_volt",
    "fx_null",
    "fx_shatter",
    "fx_head",
    "fx_core",
    "fx_plate0",
    "fx_plate1",
    "fx_break0",
    "fx_break1",
    "fx_step0",
    "fx_step1",
    "fx_land",
    "fx_flyby",
    "pack_call0",
    "pack_call1",
    "pack_reply0",
    "pack_reply1",
    "pack_loss",
    "pack_wraith",
    "pack_boss0",
    "pack_boss1",
    "pack_ice0",
    "pack_ice1",
    "pack_widow0",
    "pack_widow1",
    "pack_slash",
    "pack_skitter",
    "pack_focus",
    "pack_volley",
    "pack_nova",
    "hurt",
    "dash",
    "pickup",
    "manifest",
    "warning",
    "win",
    "lose",
    "warp",
    "launch",
    "switch",
    "ghost",
    "surge",
    "shard",
    "chime",
    "impact",
    "phase_in",
    "phase_out",
    "absorb",
    "counter",
    "blight",
    "discharge",
    "grapple",
];

pub struct SoundPlugin;
impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(mixer::MixerPlugin)
            .add_systems(Update, play.after(controls));
    }
}

#[derive(Default)]
struct Track {
    id: u32,
    left: bool,
    next: f32,
}

#[derive(Default)]
struct Ear {
    generation: u32,
    last: Option<(Vec3, f32)>,
    steps: Vec<Track>,
    travel: f32,
    airborne: f32,
    foot: bool,
    flyby: f32,
    seed: u32,
    active: bool,
    pulse: usize,
    quiet_until: f32,
}

fn play(s: Res<Session>, g: Res<Game>, bus: Res<Bus>, mut ear: Local<Ear>) {
    let live = matches!(s.screen, Screen::Running | Screen::Over | Screen::Search);
    if !live || s.capture || s.muted {
        if ear.active {
            bus.clear();
            *ear = Ear::default();
        }
        return;
    }
    if ear.generation != s.generation {
        bus.clear();
        *ear = Ear {
            generation: s.generation,
            ..default()
        };
    }
    ear.active = true;
    ear.process(&g, &bus);
}

#[derive(Clone, Copy)]
struct ImageField {
    gain: f32,
    pan: f32,
    filter: f32,
}

fn field(g: &Game, p: Vec3, critical: bool) -> ImageField {
    let delta = p - g.pos;
    let facing = Quat::from_rotation_y(-g.yaw) * delta;
    let d = facing.length();
    let dir = facing.xz().normalize_or_zero();
    let behind = dir.y.max(0.);
    let blocked = !sim::sightline(g.circuit.layout(), g.pos.xz(), p.xz());
    let attenuation = 1. / (1. + ((d - 2.).max(0.) / 11.).powi(2));
    let gain = if critical {
        attenuation.max(0.62)
    } else {
        attenuation
    };
    ImageField {
        gain: gain * if blocked { 0.46 } else { 1. },
        pan: dir.x * 0.92 * (d / 1.15).min(1.),
        filter: if blocked {
            0.92
        } else {
            (0.33 * behind + 0.006 * d).min(0.57)
        },
    }
}

fn world(bus: &Bus, g: &Game, p: Vec3, name: &'static str, level: f32, rate: f32, critical: bool) {
    let ear = field(g, p, critical);
    if ear.gain * level > 0.015 {
        bus.play(name, ear.gain * level, ear.pan, rate, ear.filter);
    }
}

impl Ear {
    fn variation(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        0.954 + 0.092 * ((self.seed >> 16) as f32 / 65535.)
    }

    fn process(&mut self, g: &Game, bus: &Bus) {
        let centered = |name, level, rate| bus.play(name, level, 0., rate, 0.);
        let mut fired = false;
        let mut impacts = 0;
        let mut breaks = 0;
        let mut bursts = 0;
        let mut urgent = false;
        if g.events
            .iter()
            .any(|ev| matches!(ev,EventFx::Warning(_,c) if *c!=Cue::Impact))
        {
            self.quiet_until = g.time + 0.36;
        }
        let bed = if g.time < self.quiet_until { 0.56 } else { 1. };
        let tone = 1. - 0.115 * g.neural.blend;
        for &event in &g.events {
            match event {
                EventFx::Shot(_, alt) if !fired => {
                    fired = true;
                    let (name, gain) = if alt {
                        ("fx_shatter", 0.56)
                    } else {
                        match g.weapon {
                            Weapon::Pulse => {
                                let shot = ["fx_pulse0", "fx_pulse1", "fx_pulse2"][self.pulse % 3];
                                self.pulse = self.pulse.wrapping_add(1);
                                (shot, 0.48)
                            }
                            Weapon::Volt => ("fx_volt", 0.44),
                            Weapon::Null => ("fx_null", 0.57),
                        }
                    };
                    centered(name, gain * (0.54 + 0.46 * bed), self.variation());
                }
                EventFx::Hit(p, zone, heavy, _) if impacts < 3 => {
                    let (name, gain) = match zone {
                        Zone::Head => ("fx_head", 0.42),
                        Zone::Core => ("fx_core", 0.40),
                        _ => (
                            if self.seed & 1 == 0 {
                                "fx_plate0"
                            } else {
                                "fx_plate1"
                            },
                            0.35,
                        ),
                    };
                    let tail = if impacts == 0 { 1. } else { 0.48 };
                    world(
                        bus,
                        g,
                        p,
                        name,
                        gain * tail * bed,
                        self.variation() * if heavy { 0.9 } else { 1. },
                        true,
                    );
                    impacts += 1;
                }
                EventFx::Kill(_, p) if breaks < 3 => {
                    let name = if self.seed & 1 == 0 {
                        "fx_break0"
                    } else {
                        "fx_break1"
                    };
                    world(
                        bus,
                        g,
                        p,
                        name,
                        if breaks == 0 { 0.48 } else { 0.28 },
                        self.variation() * tone,
                        true,
                    );
                    breaks += 1;
                }
                EventFx::Pack(p, call) => {
                    let (name, level) = match call {
                        Call::Rally => (
                            if self.seed & 1 == 0 {
                                "pack_call0"
                            } else {
                                "pack_call1"
                            },
                            0.53,
                        ),
                        Call::Answer => (
                            if self.seed & 1 == 0 {
                                "pack_reply0"
                            } else {
                                "pack_reply1"
                            },
                            0.48,
                        ),
                        Call::Loss => ("pack_loss", 0.48),
                    };
                    world(bus, g, p, name, level * bed, self.variation() * tone, true);
                }
                EventFx::Gesture(p, gesture) => {
                    use sim::Gesture;
                    let (name, gain) = match gesture {
                        Gesture::Deflect => ("hunt_block", 0.32),
                        Gesture::Break => ("fx_break1", 0.38),
                        Gesture::Crash => ("hunt_crash", 0.49),
                        Gesture::Land => ("hunt_slam", 0.58),
                        Gesture::Shear => ("hunt_shear", 0.44),
                        Gesture::Veil => ("hunt_veil", 0.34 * bed),
                    };
                    world(bus, g, p, name, gain, self.variation(), false);
                }
                EventFx::Warning(p, cue) => {
                    use sim::Style;
                    let style = g
                        .enemies
                        .iter()
                        .find(|e| {
                            e.windup > 0. && e.center().distance_squared(p) < 0.09 && e.cue() == cue
                        })
                        .map_or(Style::Standard, |e| e.style);
                    let (name, level) = match style {
                        Style::Rush => ("hunt_rush", 0.57),
                        Style::Scythe => ("hunt_scythe", 0.49),
                        Style::Quake => ("hunt_quake", 0.60),
                        Style::Spiral => ("hunt_spiral", 0.53),
                        Style::Standard => match cue {
                            Cue::Slash => ("pack_slash", 0.56),
                            Cue::Skitter => ("pack_skitter", 0.55),
                            Cue::Focus => ("pack_focus", 0.56),
                            Cue::Volley => ("pack_volley", 0.57),
                            Cue::Nova => ("pack_nova", 0.60),
                            Cue::Impact => ("fx_plate0", 0.35),
                        },
                    };
                    let rate = if style == Style::Standard
                        && cue == Cue::Volley
                        && g.enemies
                            .iter()
                            .any(|e| e.kind == Kind::Boss && e.phase() == 2)
                    {
                        0.94 / 0.74
                    } else {
                        1.
                    };
                    world(bus, g, p, name, level, rate * self.variation(), true);
                }
                EventFx::Map(a) => {
                    let (name, level) = match a {
                        Action::Launch => ("launch", 0.49),
                        Action::Warp => ("warp", 0.51),
                        Action::Switch(_) => ("switch", 0.46),
                        Action::Ghost(_) => ("ghost", 0.35),
                    };
                    centered(name, level, 1.);
                }
                EventFx::Hurt => centered(
                    "hurt",
                    0.45 + 0.17 * (g.received as f32 / 24.).min(1.),
                    self.variation(),
                ),
                EventFx::Dash => centered("dash", 0.44, self.variation()),
                EventFx::Pickup => centered("pickup", 0.42, 1.),
                EventFx::Spawn(p) => {
                    world(bus, g, p, "manifest", 0.44, self.variation() * tone, true)
                }
                EventFx::Surge => centered("surge", 0.49, 1.),
                EventFx::Rip(_) | EventFx::Shard(_) if !urgent => {
                    urgent = true;
                    if g.wave == 3 || matches!(event, EventFx::Rip(_)) {
                        centered("impact", 0.43, 1.);
                    }
                    centered(
                        if matches!(event, EventFx::Rip(_)) {
                            "chime"
                        } else {
                            "shard"
                        },
                        0.4,
                        1.,
                    );
                }
                EventFx::Chime => centered("chime", 0.42, 1.),
                EventFx::Grapple(_) => centered("grapple", 0.49, self.variation()),
                EventFx::Fall => centered("impact", 0.45, 1.),
                EventFx::Neural(signal) => {
                    let (name, gain) = match signal {
                        Signal::Enter => ("phase_in", 0.60),
                        Signal::Leave => ("phase_out", 0.49),
                        Signal::Absorb => ("absorb", 0.39),
                        Signal::Parry => ("counter", 0.61),
                        Signal::Blight => ("blight", 0.48),
                        Signal::Burst => ("discharge", 0.66),
                        Signal::Revive => ("chime", 0.52),
                        Signal::Denied => ("warning", 0.21),
                    };
                    if !matches!(signal, Signal::Parry | Signal::Absorb) || bursts == 0 {
                        centered(name, gain, 1.);
                    }
                    if matches!(signal, Signal::Parry | Signal::Absorb) {
                        bursts += 1;
                    }
                }
                EventFx::Field(which) => {
                    use sim::field::Notice::*;
                    match which {
                        Pin => centered("field_clue", 0.35, 1.),
                        Relay => centered("switch", 0.44, 1.),
                        Cache => centered("pickup", 0.47, 1.),
                        Log(_) => centered("field_lore", 0.52, 1.),
                        Open => centered("field_open", 0.56, 1.),
                        _ => {}
                    }
                }
                EventFx::Won => centered("win", 0.63, 1.),
                EventFx::Lost => centered("lose", 0.6, 1.),
                _ => {}
            }
        }
        if g.status == Status::Playing {
            self.motion(g, bus, bed, tone);
        }
    }

    fn motion(&mut self, g: &Game, bus: &Bus, bed: f32, tone: f32) {
        let Some((p, t)) = self.last.replace((g.pos, g.time)) else {
            return;
        };
        let dt = g.time - t;
        if dt <= 0. || dt > 0.2 {
            return;
        }
        let moved = p.xz().distance(g.pos.xz());
        if !g.grounded() {
            self.airborne += dt;
        } else {
            if self.airborne > 0.25 {
                bus.play("fx_land", 0.33 * bed, 0., self.variation(), 0.);
                self.travel = 0.;
            } else if !g.dashing && moved < dt * 10. {
                self.travel += moved;
                if self.travel >= 2.17 {
                    self.travel %= 2.17;
                    self.foot = !self.foot;
                    let (name, pan) = if self.foot {
                        ("fx_step0", -0.17)
                    } else {
                        ("fx_step1", 0.17)
                    };
                    bus.play(name, 0.18 * bed, pan, self.variation(), 0.);
                }
            }
            self.airborne = 0.;
        }
        self.steps
            .retain(|a| g.enemies.iter().any(|e| a.id == e.id));
        for e in &g.enemies {
            if e.forming > 0. {
                continue;
            }
            let foot = e.left_planted();
            let Some(track) = self.steps.iter_mut().find(|a| a.id == e.id) else {
                self.steps.push(Track {
                    id: e.id,
                    left: foot,
                    next: g.time + 0.18,
                });
                continue;
            };
            let changed = track.left != foot;
            track.left = foot;
            if g.time < track.next || e.velocity.xz().length() < 0.9 {
                continue;
            }
            let (name, level, interval) = match e.kind {
                Kind::Wraith => ("pack_wraith", 0.38, 1.28),
                _ if !changed => continue,
                Kind::Boss => (if foot { "pack_boss0" } else { "pack_boss1" }, 0.44, 0.18),
                Kind::Ice => (if foot { "pack_ice0" } else { "pack_ice1" }, 0.32, 0.13),
                Kind::Widow => (
                    if foot { "pack_widow0" } else { "pack_widow1" },
                    0.28,
                    0.095,
                ),
            };
            track.next = g.time + interval;
            world(
                bus,
                g,
                e.center(),
                name,
                level * bed,
                self.variation() * tone,
                false,
            );
        }
        if g.time >= self.flyby {
            for b in &g.bolts {
                if b.flavor == Flavor::Return {
                    continue;
                }
                let offset = b.pos - g.pos;
                let dist = offset.length();
                let along = offset.dot(b.vel.normalize_or_zero());
                if along >= 0. && along < b.vel.length() * dt && (0.92..2.9).contains(&dist) {
                    world(
                        bus,
                        g,
                        b.pos,
                        "fx_flyby",
                        0.29 * bed,
                        self.variation(),
                        false,
                    );
                    self.flyby = g.time + 0.27;
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sound_turns_with_player_and_cover_dampens_it() {
        let mut g = Game::new();
        let right = g.pos + Vec3::X * 4.;
        assert!(field(&g, right, false).pan > 0.8);
        g.yaw = std::f32::consts::PI;
        assert!(field(&g, right, false).pan < -0.8);
        g.yaw = 0.;
        g.pos.x = 8.;
        let wall = field(&g, vec3(8., 1.65, 3.), false);
        let clear = field(&g, vec3(-1., 1.65, 12.), false);
        assert!(wall.gain < clear.gain * 0.6 && wall.filter > clear.filter + 0.5);
    }

    fn rms(stream: &mut impl Iterator<Item = f32>) -> [f32; 2] {
        let mut sum = [0.; 2];
        for _ in 0..5400 {
            for s in &mut sum {
                *s += stream.next().unwrap().powi(2);
            }
        }
        sum.map(|x| (x / 5400.).sqrt())
    }
    #[test]
    fn attack_and_reply_reach_opposite_ears() {
        let (bus, mut stream) = mixer::offline();
        let mut ear = Ear::default();
        let mut g = Game::new();
        g.events = vec![EventFx::Warning(g.pos + Vec3::X * 6., Cue::Focus)];
        ear.process(&g, &bus);
        let [left, right] = rms(&mut stream);
        assert!(right > left * 3. && right > 0.01);
        bus.clear();
        g.events = vec![EventFx::Pack(g.pos - Vec3::X * 6., Call::Answer)];
        ear.process(&g, &bus);
        let [left, right] = rms(&mut stream);
        assert!(left > right * 3. && left > 0.01);
    }

    #[test]
    fn nine_shatter_rays_have_one_report() {
        let mut g = Game::new();
        let render = |game: &Game| {
            let (bus, mut stream) = mixer::offline();
            Ear::default().process(game, &bus);
            rms(&mut stream)
        };
        g.events = vec![EventFx::Shot(Vec3::ZERO, true)];
        let single = render(&g);
        assert!(single[0] > 0.01);
        g.events = vec![g.events[0]; 9];
        assert_eq!(render(&g), single);
    }
}
