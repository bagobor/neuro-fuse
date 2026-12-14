use super::*;
mod archive;
mod chart;
mod field;
mod vault_ui;
use crate::sim::{Kind, Zone};
use crate::view::Feedback;
pub use archive::{film_replay, memory_close, memory_hover};
use std::collections::HashMap;
pub use vault_ui::vault_hit;

const GOLD: Color = Color::srgb(1., 0.78, 0.16);
const WHITE: Color = Color::srgb(0.95, 0.98, 1.);
const INK: Color = Color::srgb(0.012, 0.022, 0.055);
const CYAN: Color = Color::srgb(0.21, 1., 0.94);
const RED: Color = Color::srgb(1., 0.13, 0.25);
const PINK: Color = Color::srgb(1., 0.22, 0.58);
const SOFT: Color = Color::srgb(0.66, 0.73, 0.82);
const LABELS: [&str; 10] = ["d0", "d1", "d2", "d3", "d4", "d5", "d6", "d7", "d8", "d9"];

#[derive(Resource)]
pub struct Atlas {
    image: Handle<Image>,
    extra: Handle<Image>,
    chart: Handle<Image>,
    field: Handle<Image>,
    cinema: Handle<Image>,
    frames: HashMap<&'static str, Rect>,
}

#[derive(Component)]
pub struct Cell(usize);
pub fn setup(mut commands: Commands, server: Res<AssetServer>) {
    let mut frames = HashMap::new();
    for line in include_str!("../assets/interface.txt")
        .lines()
        .chain(include_str!("../assets/vault.txt").lines())
        .chain(include_str!("../assets/chart.txt").lines())
        .chain(include_str!("../assets/field.txt").lines())
        .chain(include_str!("../assets/screenplay.txt").lines())
    {
        let mut tokens = line.split_whitespace();
        let name = tokens.next().unwrap();
        let mut n = || tokens.next().unwrap().parse::<f32>().unwrap() * 2.;
        let (x, y) = (n(), n());
        let inset = if name == "pixel" { 4. } else { 0.65 };
        frames.insert(
            name,
            Rect::new(x + inset, y + inset, x + n() - inset, y + n() - inset),
        );
    }
    commands.insert_resource(Atlas {
        image: server.load("interface.png"),
        extra: server.load("vault.png"),
        chart: server.load("chart.png"),
        field: server.load("field.png"),
        cinema: server.load("screenplay.png"),
        frames,
    });
    for i in 0..290 {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            ImageNode {
                image_mode: bevy::ui::widget::NodeImageMode::Stretch,
                ..default()
            },
            Cell(i),
            ZIndex(i as i32),
        ));
    }
}

fn options(screen: Screen) -> &'static [&'static str] {
    match screen {
        Screen::Title => &["start", "controls", "archive", "v-hub", "quit"],
        Screen::Pause => &["resume", "controls", "archive", "v-hub", "return"],
        Screen::Over => &["again", "v-hub", "return", "archive"],
        _ => &["back"],
    }
}
pub fn button_count(s: Screen) -> usize {
    options(s).len()
}

struct Layout {
    scale: f32,
    w: f32,
    h: f32,
    x: f32,
    y: f32,
}
impl Layout {
    fn new(size: Vec2) -> Self {
        let scale = (size.x / 1330.).min(size.y / 900.).max(0.01);
        let w = size.x / scale;
        let h = size.y / scale;
        Self {
            scale,
            w,
            h,
            x: w * 0.078,
            y: (h - 900.) * 0.5,
        }
    }
    fn button(&self, count: usize, i: usize) -> Vec2 {
        vec2(
            self.x,
            self.y
                + if count == 1 {
                    655.
                } else {
                    if count == 5 {
                        472. + i as f32 * 63.
                    } else {
                        504. + i as f32 * 74.
                    }
                },
        )
    }
}
pub fn hover(size: Vec2, pos: Vec2, count: usize) -> Option<usize> {
    let l = Layout::new(size);
    (0..count).find(|i| {
        let p = pos / l.scale - l.button(count, *i);
        (0.0..346.).contains(&p.x) && (0.0..60.).contains(&p.y)
    })
}
pub fn footer(size: Vec2, pos: Vec2) -> Option<bool> {
    let l = Layout::new(size);
    let p = pos / l.scale - vec2(l.x, l.h - 86.);
    if !(0.0..39.).contains(&p.y) {
        return None;
    }
    if (0.0..155.).contains(&p.x) {
        Some(false)
    } else if (190.0..365.).contains(&p.x) {
        Some(true)
    } else {
        None
    }
}

struct Quad {
    sheet: u8,
    angle: f32,
    src: Rect,
    pos: Vec2,
    size: Vec2,
    color: Color,
}
struct Canvas<'a> {
    art: &'a Atlas,
    list: Vec<Quad>,
}
impl Canvas<'_> {
    fn sheet(key: &str) -> u8 {
        match key.get(..2) {
            Some("v-") => 1,
            Some("m-") => 2,
            Some("f-") => 3,
            Some("c-") => 4,
            _ => 0,
        }
    }
    fn line(&mut self, from: Vec2, to: Vec2, width: f32, color: Color) {
        let d = to - from;
        let size = vec2(d.length().max(0.8), width);
        self.list.push(Quad {
            sheet: 0,
            src: self.art.frames["pixel"],
            angle: d.y.atan2(d.x),
            size,
            pos: (from + to - size) * 0.5,
            color,
        });
    }
    fn put(&mut self, key: &str, x: f32, y: f32, scale: f32, color: Color) {
        let rect = self.art.frames[key];
        self.list.push(Quad {
            sheet: Self::sheet(key),
            angle: 0.,
            src: rect,
            pos: vec2(x, y),
            size: rect.size() * 0.5 * scale,
            color,
        });
    }
    fn stretch(&mut self, key: &str, x: f32, y: f32, w: f32, h: f32, color: Color) {
        self.list.push(Quad {
            sheet: Self::sheet(key),
            angle: 0.,
            src: self.art.frames[key],
            pos: vec2(x, y),
            size: vec2(w, h),
            color,
        });
    }
    fn number(&mut self, value: u32, digits: usize, x: f32, y: f32, scale: f32, color: Color) {
        for (i, d) in format!("{value:0digits$}").bytes().enumerate() {
            self.put(
                LABELS[(d - b'0') as usize],
                x + i as f32 * 39. * scale,
                y,
                scale,
                color,
            );
        }
    }
    fn meter(&mut self, x: f32, y: f32, w: f32, h: f32, fraction: f32, c: Color) {
        self.stretch("pixel", x, y, w, h, WHITE.with_alpha(0.25));
        self.stretch("pixel", x, y, w * fraction, h, c);
    }
    fn menu(&mut self, l: &Layout, s: &Session, game: &Game) {
        let (x, y) = (l.x, l.y);
        if !s.title() {
            self.stretch("pixel", 0., 0., l.w, l.h, INK.with_alpha(0.52));
        }
        self.stretch("fade", 0., 0., l.w, l.h, Color::WHITE);
        if s.screen == Screen::Controls {
            self.put("bindings", x, y + 110., 1., Color::WHITE);
            self.put("music", x + 385., y + 650., 1., SOFT);
            self.meter(
                x + 460.,
                y + 658.,
                104.,
                8.,
                s.music_level as f32 * 0.1,
                CYAN,
            );
            self.put("sensitivity", x + 385., y + 686., 1., SOFT);
            self.meter(x + 460., y + 694., 104., 8., s.sensitivity / 2.5, CYAN);
        } else {
            self.put(
                if s.screen == Screen::Title {
                    "sector"
                } else {
                    ["sector", "sector2", "sector3"][game.wave - 1]
                },
                x,
                y + 122.,
                1.,
                Color::WHITE,
            );
            if s.screen == Screen::Title {
                self.put("logo", x - 10., y + 174., 1., Color::WHITE);
            } else {
                let (key, c) = if s.screen == Screen::Pause {
                    ("paused", WHITE)
                } else if game.status == Status::Won {
                    (if s.arc.restored { "trueEnd" } else { "won" }, CYAN)
                } else {
                    ("lost", RED)
                };
                self.put(key, x, y + 199., 1., c);
                self.put("score", x + 2., y + 332., 1., SOFT);
                self.put("kills", x + 255., y + 332., 1., SOFT);
                self.put("wave", x + 416., y + 332., 1., SOFT);
                self.number(game.score, 6, x, y + 355., 0.69, WHITE);
                self.number(game.kills, 2, x + 251., y + 355., 0.69, WHITE);
                self.number(game.wave as u32, 2, x + 413., y + 355., 0.69, WHITE);
            }
        }
        if s.screen != Screen::Controls {
            let lilac = Color::srgb(0.79, 0.66, 1.);
            let count = s.arc.count();
            let row =
                l.button(
                    options(s.screen).len(),
                    if s.screen == Screen::Over { 3 } else { 2 },
                )
                .y - y
                    + 17.;
            self.put("glyph", x + 369., y + row, 0.53, lilac);
            self.number(count, 1, x + 400., y + row, 0.36, WHITE);
            self.stretch("pixel", x + 422., y + row + 8., 1.5, 16., SOFT);
            self.number(6, 1, x + 429., y + row, 0.36, SOFT);
            if s.screen == Screen::Over && game.status == Status::Won {
                self.put(
                    if s.arc.restored { "restored" } else { "miss" },
                    x + 1.,
                    y + 432.,
                    0.75,
                    lilac,
                );
            }
        }
        let opts = options(s.screen);
        for (i, key) in opts.iter().enumerate() {
            let key = if *key == "again" && game.status == Status::Won {
                "replay"
            } else if *key == "archive"
                && s.screen == Screen::Over
                && game.status == Status::Won
                && !s.arc.restored
            {
                "seek"
            } else {
                key
            };
            let p = l.button(opts.len(), i);
            if s.selection == i {
                self.put("action", p.x - 2., p.y, 1., CYAN);
                self.put(
                    "arrows",
                    p.x + 275. + (s.since * 4.).sin() * 2.,
                    p.y + 18.,
                    1.,
                    INK,
                );
                self.put(key, p.x + 24., p.y + 10., 1., INK);
            } else {
                self.stretch("pixel", p.x, p.y + 17., 3., 25., SOFT.with_alpha(0.43));
                self.put(key, p.x + 24., p.y + 10., 1., WHITE);
            }
        }
        let y = l.h - 80.;
        let hover = s.pointer.and_then(|p| footer(vec2(l.w, l.h) * l.scale, p));
        let sound = if hover == Some(false) { CYAN } else { SOFT };
        let screen = if hover == Some(true) { CYAN } else { SOFT };
        self.put("m", x, y, 1., sound);
        self.put(
            if s.muted { "mute" } else { "sound" },
            x + 40.,
            y + 1.,
            1.,
            sound,
        );
        self.put("f", x + 190., y, 1., screen);
        self.put("screen", x + 230., y + 1., 1., screen);
        if s.screen == Screen::Title {
            self.stretch("pixel", x + 388., y - 3., 202., 38., INK.with_alpha(0.79));
            self.put("f-try", x + 401., y + 4., 1., CYAN);
        }
    }
    fn film(&mut self, l: &Layout, s: &Session, n: usize) {
        let t = s.since;
        let (w, h) = (l.w, l.h);
        let len = cinema::duration(n);
        let ramp = |x: f32| (x.clamp(0., 1.)).powi(2);
        let curtain = if n <= 3 {
            1. - ramp((t - len + 0.74) / 0.74)
        } else {
            1.
        };
        let bar = h * 0.104 * curtain;
        let flash = |at: f32, span: f32| (-((t - at) / span).powi(2)).exp();
        let cut = match n {
            1 => flash(24.97, 0.11) * 0.27 + flash(32.63, 0.19) * 0.67,
            2 => flash(24.82, 0.14) * 0.70 + flash(32.50, 0.25) * 0.42,
            3 => flash(16.57, 0.14) * 0.72 + flash(32.51, 0.24) * 0.84,
            4 => flash(8.82, 0.09) * 0.54,
            6 => flash(3.1, 0.19) * 0.31 + flash(3.75, 0.27) * 0.54 + flash(11.44, 0.42) * 0.84,
            _ => 0.,
        };
        if cut > 0.002 {
            self.stretch(
                "pixel",
                0.,
                0.,
                w,
                h,
                if n == 3 {
                    Color::srgba(1., 0.36, 0.22, cut)
                } else {
                    WHITE.with_alpha(cut)
                },
            );
        }
        self.stretch("pixel", 0., 0., w, bar, Color::BLACK);
        self.stretch("pixel", 0., h - bar, w, bar, Color::BLACK);
        let title = match n {
            1..=3 => 32.65,
            4 => 12.92,
            6 => 21.53,
            _ => f32::INFINITY,
        };
        let alpha = ((t - title) * 1.6).clamp(0., 1.) * ((len - t - 0.49) * 1.41).clamp(0., 1.);
        if alpha > 0. {
            self.stretch("fade", 0., 0., w, h, Color::WHITE.with_alpha(alpha * 0.54));
            self.put(
                &format!("c-title{n}"),
                l.x - 15. * (1. - alpha),
                h - 245.,
                1.,
                Color::WHITE.with_alpha(alpha),
            );
        }
        if let Some(index) = cinema::caption(n, t) {
            let key = format!("c-line{index}");
            let half = self.art.frames[key.as_str()].width() * 0.25;
            self.put(&key, w * 0.5 - half, h - bar * 0.5 - 21., 1., Color::WHITE);
        }
        let held = s.flash.held();
        if held || t < 4.6 {
            let a = if held { 1. } else { (4.6 - t).clamp(0., 1.) };
            let help = if held {
                "c-wait"
            } else if n == 5 {
                "c-answer"
            } else {
                "c-help"
            };
            self.put(
                help,
                w - self.art.frames[help].width() * 0.44 - 44.,
                bar * 0.5 - 14.,
                0.88,
                SOFT.with_alpha(a),
            );
        }
        if n == 5 && t >= story::REPLY_AT {
            self.sign("c-reply", vec2(w * 0.5, h * 0.73), 1., WHITE);
            for i in 0..3 {
                let x = w * 0.5 - 66. + i as f32 * 52.;
                self.put(
                    "glyph",
                    x,
                    h * 0.79,
                    0.66,
                    if i < s.arc.taps {
                        CYAN
                    } else {
                        SOFT.with_alpha(0.6)
                    },
                );
            }
            self.stretch(
                "edges",
                0.,
                0.,
                w,
                h,
                CYAN.with_alpha((1. - (t - s.arc.last_tap) * 3.75).clamp(0., 1.)),
            );
        }
        if held {
            self.stretch("pixel", 0., bar, w, h - 2. * bar, INK.with_alpha(0.49));
            self.put("paused", w * 0.5 - 151., h * 0.5 - 61., 0.89, WHITE);
            self.meter(
                w * 0.5 - 191.,
                h * 0.5 + 62.,
                382.,
                3.,
                (t / len).min(1.),
                CYAN,
            );
        }
        let closing = if n == 4 || n == 6 {
            ramp((t - len + 1.08) / 1.08)
        } else {
            0.
        };
        let opening = if n == 6 { 0. } else { ramp(1. - t / 0.69) };
        self.stretch(
            "pixel",
            0.,
            0.,
            w,
            h,
            Color::BLACK.with_alpha(opening.max(closing)),
        );
    }
    fn sign(&mut self, key: &str, center: Vec2, scale: f32, color: Color) {
        let width = self.art.frames[key].width() * 0.5 * scale;
        self.stretch(
            "pixel",
            center.x - width * 0.5 - 11.,
            center.y - 3.,
            width + 22.,
            32. * scale + 6.,
            INK.with_alpha(0.84),
        );
        self.put(key, center.x - width * 0.5, center.y, scale, color);
    }
    fn waypoint(&mut self, l: &Layout, g: &Game, p: Vec3, color: Color, caption: Option<&str>) {
        let rel = p - g.pos;
        let flat = (Quat::from_rotation_y(-g.yaw) * rel).xz();
        let r = (flat * 3.2).clamp_length_max(57.) + vec2(101.7, 96.7);
        self.put("blip", r.x - 7., r.y - 7., 0.7, color);
        if rel.length() < 2.6 {
            return;
        }
        let lens = Quat::from_euler(EulerRot::YXZ, g.yaw, g.pitch, 0.).inverse() * rel;
        let offset = lens.xy() * l.h * 0.714 / (-lens.z).max(0.001);
        let x = (l.w * 0.5 + offset.x).clamp(54., l.w - 54.);
        let y = if lens.z >= 0. {
            l.h * 0.48
        } else {
            (l.h * 0.5 - offset.y - 51.).clamp(l.h * 0.22, l.h * 0.69)
        };
        self.put("blip", x - 10., y - 10., 1., color);
        if let Some(tag) = caption {
            let u = x.clamp(182., l.w - 182.);
            self.sign(tag, vec2(u, y + 14.), 0.78, color);
        } else {
            self.number(
                rel.length().round() as u32,
                2,
                x - 12.,
                y - 34.,
                0.27,
                WHITE,
            );
        }
    }
    fn objectives(&mut self, l: &Layout, g: &Game, fx: &Feedback, reading: bool) {
        use crate::{
            map::GATES,
            sim::mission::{DAIS, DECK, EXIT, Gift, Task},
        };
        let gold = Color::srgb(1., 0.79, 0.28);
        let m = &g.mission;
        let p = g.pos.xz();
        let task = g.task();
        let mut prompt = None;
        let mut accent = CYAN;
        let (label, meter) = match task {
            Task::Keys => {
                let mut unread = 0;
                for (i, sw) in g.circuit.keys().into_iter().enumerate() {
                    if g.circuit.open[i] {
                        continue;
                    }
                    unread += 1;
                    let v = vec3(sw.x, 1.65, sw.y);
                    if g.pos.distance(v) <= 2.55 {
                        prompt = Some("key1");
                        accent = gold;
                    } else {
                        let target = if p.x.abs() <= 18. && p.y.abs() > 2.85 {
                            vec3(sw.x.signum() * 17.7, 1.65, 0.)
                        } else {
                            let pt = g.circuit.layout().route(p, sw, 0.4);
                            vec3(pt.x, 1.65, pt.y)
                        };
                        self.waypoint(
                            l,
                            g,
                            target,
                            gold,
                            (m.gift == Gift::None).then_some(if i == 0 {
                                "crypt"
                            } else {
                                "server"
                            }),
                        );
                    }
                }
                if prompt.is_none() && g.time < 6. && unread == 2 {
                    prompt = Some("path");
                }
                if fx.whisper > 0. && prompt != Some("key1") {
                    prompt = Some("echo");
                }
                ("objective1", 1. - unread as f32 * 0.5)
            }
            Task::Escape => {
                self.waypoint(l, g, vec3(EXIT.x, 2., EXIT.y), CYAN, None);
                prompt = Some("exfiltip");
                ("exfil", 1.)
            }
            Task::Lift => {
                let pad = g.circuit.pads()[0];
                let board = g.on_dais();
                if board {
                    prompt = Some("pumping");
                } else {
                    prompt = Some("dais");
                    let dest = if g.pos.y > 3.6 || p.distance(pad) < 2.8 {
                        vec3(DAIS.x, DECK, DAIS.y)
                    } else {
                        vec3(pad.x, 0.5, pad.y)
                    };
                    self.waypoint(l, g, dest, gold, None);
                }
                ("objective2", m.charge)
            }
            Task::Cores | Task::Tether => {
                let boss = g.wave == 3;
                let mut done = 0;
                let mut shown = false;
                for i in 0..if boss { 1 } else { 3 } {
                    if let Some(v) = g.node(i) {
                        if !shown || !boss {
                            self.waypoint(l, g, v, gold, None);
                            shown = true;
                        }
                    } else {
                        done += 1;
                    }
                }
                prompt = Some(if boss { "break" } else { "rotating" });
                accent = gold;
                if boss {
                    ("shatter1", 1. - m.cores[0] as f32 / 6.)
                } else {
                    ("seize", done as f32 / 3.)
                }
            }
            Task::Boss => {
                if m.notice > 0. {
                    prompt = Some("survive");
                }
                let count = g.circuit.open.iter().filter(|s| **s).count();
                ("objective3", count as f32 * 0.5)
            }
        };
        if g.wave == 1 && p.x.abs() >= 26.9 && g.circuit.open[usize::from(p.x > 0.)] {
            let gate = GATES[2 + usize::from(p.x > 0.)];
            self.waypoint(l, g, vec3(gate.x, 1.62, gate.y), PINK, None);
            prompt = Some("near");
        }
        if m.blackout > 0. {
            self.stretch(
                "edges",
                0.,
                0.,
                l.w,
                l.h,
                Color::BLACK.with_alpha((m.blackout * 0.52).min(1.)),
            );
            self.stretch(
                "pixel",
                0.,
                0.,
                l.w,
                l.h,
                INK.with_alpha((m.blackout - 1.72).clamp(0., 0.64)),
            );
        }
        if m.notice > 0. && g.wave == 1 && !g.circuit.complete() {
            prompt = Some(if m.gift == Gift::Siphon {
                "drain"
            } else {
                "speed"
            });
        }
        if g.wave == 2 && task != Task::Escape && g.pos.y < 2.5 {
            let beam = vec2(m.sweep.cos(), m.sweep.sin());
            if p.dot(beam) > 0. && p.perp_dot(beam).abs() < 2.3 {
                prompt = Some("beam");
                accent = RED;
            }
        }
        let direction = Quat::from_euler(EulerRot::YXZ, g.yaw, g.pitch, 0.) * Vec3::NEG_Z;
        if g.enemies.iter().any(|e| {
            let diff = e.center() - g.pos;
            e.exposed()
                && g.dash >= 1.
                && diff.length() < 6.2
                && diff.dot(direction) > 0.
                && (diff - direction * diff.dot(direction)).length() < 1.5
                && sim::sightline(g.circuit.layout(), g.pos.xz(), e.pos.xz())
        }) {
            prompt = Some("finish");
            accent = Color::srgb(0.28, 1., 0.65);
        }
        if fx.rip > 0. {
            prompt = Some("refund");
            accent = Color::srgb(0.29, 1., 0.62);
        }
        if let Some((at, remain)) = m.blast
            && p.distance(at) < 3.6
        {
            prompt = Some("dodge");
            accent = WHITE;
            self.meter(
                l.w * 0.5 - 93.,
                l.h * 0.713 + 36.,
                186.,
                6.,
                remain / sim::mission::WARNING,
                RED,
            );
        }
        self.stretch("pixel", 39., 177., 201., 39., INK.with_alpha(0.79));
        self.put(
            label,
            50.,
            181.,
            0.82,
            if meter == 1. { CYAN } else { gold },
        );
        self.meter(39., 216., 201., 4., meter, gold);
        if m.gift != Gift::None {
            self.put(
                if m.gift == Gift::Siphon {
                    "siphon"
                } else {
                    "haste"
                },
                42.,
                229.,
                0.74,
                CYAN,
            );
        }
        if let Some(tag) = prompt
            && (!reading || matches!(tag, "dodge" | "beam" | "finish"))
        {
            self.sign(tag, vec2(l.w * 0.5, l.h * 0.713), 0.95, accent);
        }
    }
    fn attack_cue(&mut self, l: &Layout, g: &Game) {
        use sim::{Cue, Style};
        let warning = g
            .enemies
            .iter()
            .filter(|e| e.windup > 0. && sim::sightline(g.circuit.layout(), g.pos.xz(), e.pos.xz()))
            .max_by(|a, b| a.windup.total_cmp(&b.windup));
        let (label, amount, angle) = if let Some(e) = g
            .enemies
            .iter()
            .find(|e| e.style == Style::Quake && e.surge > 0.)
        {
            ("f-pulse", 1. - e.surge, 0.)
        } else if let Some(e) = warning {
            let rel = Quat::from_rotation_y(-g.yaw) * (e.center() - g.pos);
            let key = match e.style {
                Style::Rush => "f-rush",
                Style::Scythe => "f-sweep",
                Style::Quake => "f-quake",
                Style::Spiral => "f-spin",
                Style::Standard => match e.cue() {
                    Cue::Skitter => "leap",
                    Cue::Focus => "strafe",
                    Cue::Volley => "fan",
                    Cue::Nova => "hop",
                    _ => "swipe",
                },
            };
            (key, e.windup, rel.x.atan2(-rel.z))
        } else {
            return;
        };
        let (sin, cos) = angle.sin_cos();
        let mut point = if angle.abs() < 0.78 {
            vec2(l.w * 0.5, l.h * 0.5 - 114.)
        } else {
            vec2(l.w * 0.5 + l.w * 0.365 * sin, l.h * 0.5 - l.h * 0.26 * cos)
        };
        point.x = point.x.clamp(168., l.w - 168.);
        self.sign(label, point, 0.86, if amount < 0.42 { GOLD } else { WHITE });
        self.meter(point.x - 59., point.y + 28., 118., 4., amount, RED);
    }
    fn hud(&mut self, l: &Layout, game: &Game, fx: &Feedback, reading: bool) {
        let (w, h) = (l.w, l.h);
        let (cx, cy) = (w * 0.5, h * 0.5);
        let low = game.hp <= 25;
        let accent = if low { RED } else { CYAN };
        if low || fx.damage > 0. || fx.dash > 0. || fx.heal > 0. {
            let color = if fx.damage > 0. {
                RED.with_alpha(fx.damage)
            } else if fx.heal > 0. {
                Color::srgba(0., 1., 0.55, 0.61 * fx.heal)
            } else if fx.dash > 0. {
                CYAN.with_alpha(0.57 * fx.dash)
            } else {
                RED.with_alpha(0.35 + 0.2 * (game.time * 7.).sin())
            };
            self.stretch("edges", 0., 0., w, h, color);
        }
        if fx.warp > 0. {
            self.stretch("edges", 0., 0., w, h, Color::srgba(0.69, 0.24, 1., fx.warp));
        }
        if fx.whisper > 0. {
            self.stretch(
                "edges",
                0.,
                0.,
                w,
                h,
                INK.with_alpha((fx.whisper * 1.3).min(1.)),
            );
        }
        self.put("radar", 33., 28., 0.87, Color::WHITE);
        self.stretch("pixel", cx - 108., 30., 216., 55., INK.with_alpha(0.68));
        if let Some(i) = game.drill {
            self.sign(&format!("f-lab{i}"), vec2(cx, 44.), 1.03, CYAN);
            self.meter(cx - 108., 84., 216., 3., 1., CYAN);
        } else {
            self.put("wave", cx - 90., 45., 1., CYAN);
            self.number(game.wave as u32, 2, cx - 18., 38., 0.49, WHITE);
            self.put("total", cx + 35., 45., 1., SOFT);
            for i in 0..3 {
                self.stretch(
                    "pixel",
                    cx - 108. + i as f32 * 73.,
                    85.,
                    70.,
                    3.,
                    if i < game.wave {
                        CYAN
                    } else {
                        SOFT.with_alpha(0.43)
                    },
                );
            }
        }
        self.stretch("pixel", cx - 76., 88., 152., 32., INK.with_alpha(0.72));
        self.put("hostiles", cx - 62., 94., 0.85, WHITE);
        self.number(game.remaining() as u32, 2, cx + 29., 90., 0.34, RED);
        self.stretch("pixel", w - 182., 30., 149., 70., INK.with_alpha(0.57));
        self.put("score", w - 114., 33., 1., CYAN);
        self.number(game.score, 6, w - 172., 54., 0.51, WHITE);
        if game.outside() {
            self.field(l, game, reading);
        } else if game.drill.is_none() {
            self.objectives(l, game, fx, reading);
        }
        self.attack_cue(l, game);
        for e in &game.enemies {
            let diff = (Quat::from_rotation_y(-game.yaw) * (e.pos - game.pos)).xz();
            let p = (diff * 3.2).clamp_length_max(57.) + vec2(101.7, 96.7);
            let r = if e.kind == Kind::Boss { 8. } else { 5.4 };
            self.put(
                "blip",
                p.x - r,
                p.y - r,
                r / 10.,
                if e.windup > 0.4 { WHITE } else { RED },
            );
            if e.kind == Kind::Boss {
                let label = if game.mission.shield {
                    "barrier"
                } else {
                    ["phase1", "phase2", "phase3"][e.phase() as usize - 1]
                };
                self.sign(
                    label,
                    vec2(cx, 124.),
                    0.87,
                    if game.mission.shield { CYAN } else { WHITE },
                );
                self.meter(
                    cx - 230.,
                    157.,
                    460.,
                    7.,
                    e.hp as f32 / e.max_hp as f32,
                    if game.mission.shield { CYAN } else { PINK },
                );
            }
        }
        if game.status == Status::Cleared {
            self.put("clear", cx - 144., cy - 140., 1., CYAN);
        }
        if let Some((id, zone, seconds)) = fx.target
            && let Some(target) = game.enemies.iter().find(|e| e.id == id)
        {
            let key = match zone {
                Zone::Head => "critical",
                Zone::Core => "core",
                Zone::Legs => "legs",
                _ if target.kind == Kind::Wraith => "wing",
                _ => "arm",
            };
            let alpha = (seconds * 4.).min(1.);
            let accent = if zone == Zone::Head { CYAN } else { WHITE };
            if fx.loss > 0 && seconds > 0.48 {
                self.number(
                    fx.loss,
                    1,
                    cx + 29.,
                    cy - 78. + seconds * 31.,
                    0.35,
                    accent.with_alpha(((seconds - 0.48) * 5.).min(1.)),
                );
            }
            self.stretch(
                "pixel",
                cx - 60.,
                cy + 37.,
                120.,
                28.,
                INK.with_alpha(alpha * 0.76),
            );
            self.put(
                key,
                cx - self.art.frames[key].width() * 0.204,
                cy + 40.,
                0.82,
                accent.with_alpha(alpha),
            );
            self.meter(
                cx - 60.,
                cy + 65.,
                120.,
                3.,
                target.hp as f32 / target.max_hp as f32,
                RED.with_alpha(alpha),
            );
        }
        self.put("reticle", cx - 27., cy - 27., 1., Color::WHITE);
        if fx.hit > 0. || fx.kill > 0. {
            self.put(
                "hit",
                cx - 27.,
                cy - 27.,
                1.,
                if fx.kill > 0. {
                    RED.with_alpha(fx.kill)
                } else {
                    WHITE.with_alpha(fx.hit)
                },
            );
        }
        self.put("plus", 51., h - 122., 0.84, accent);
        self.number(game.hp as u32, 1, 95., h - 149., 1., WHITE);
        if low {
            self.put("warning", 48., h - 174., 1., RED);
        }
        let capacity = game.max_hp() + game.neural.corruption;
        for i in 0..10 {
            let c = if i * capacity >= game.max_hp() * 10 {
                GOLD
            } else if game.hp * 10 > i * capacity {
                accent
            } else {
                SOFT.with_alpha(0.38)
            };
            self.put("segment", 48. + i as f32 * 28., h - 68., 1., c);
        }
        let (title, dye) = match game.weapon {
            sim::Weapon::Pulse => ("equip1", CYAN),
            sim::Weapon::Volt => ("equip2", Color::srgb(0.66, 1., 0.16)),
            sim::Weapon::Null => ("equip3", Color::srgb(0.87, 0.45, 1.)),
        };
        self.stretch("pixel", cx - 120., h - 103., 240., 63., INK.with_alpha(0.6));
        self.put(
            title,
            cx - self.art.frames[title].width() * 0.25,
            h - 99.,
            1.,
            dye,
        );
        self.put("relics", cx - 105., h - 70., 0.65, SOFT);
        self.meter(cx - 120., h - 45., 240., 4., game.recovery, dye);
        let x = w - 300.;
        self.put("arrows", x, h - 136., 0.8, CYAN);
        self.put("dash", x + 43., h - 138., 1., WHITE);
        self.put("shift", w - 110., h - 138., 1., SOFT);
        self.meter(x, h - 107., 250., 5., game.dash, CYAN);
        self.put("burst", x - 3., h - 89., 0.8, PINK);
        self.put("shatter", x + 43., h - 85., 1., WHITE);
        self.put("rmb", w - 87., h - 85., 1., SOFT);
        self.meter(x, h - 53., 250., 5., game.shatter, PINK);
    }
}

pub fn draw(
    atlas: Res<Atlas>,
    session: Res<Session>,
    game: Res<Game>,
    feedback: Res<Feedback>,
    window: Single<&Window>,
    mut cells: Query<(&Cell, &mut ImageNode, &mut Node, &mut UiTransform)>,
) {
    let l = Layout::new(if session.capture {
        vec2(1600., 900.)
    } else {
        window.size()
    });
    let mut c = Canvas {
        art: &atlas,
        list: Vec::with_capacity(80),
    };
    let running = session.explore();
    c.stretch(
        "edges",
        0.,
        0.,
        l.w,
        l.h,
        INK.with_alpha(if running { 0.64 } else { 0.78 }),
    );
    match session.screen {
        Screen::Running if session.scenic && game.outside() => {}
        Screen::Running => {
            c.hud(&l, &game, &feedback, session.arc.nearby(&game).is_some());
            if game.drill.is_none() {
                c.fragments(&l, &session, &game);
            }
            c.neural(&l, &session, &game, &feedback);
        }
        Screen::Chart => c.chart(&l, &session, &game),
        Screen::Vault => c.vault(&l, &session),
        Screen::Echo => c.echo(&l, &session),
        Screen::Memory => c.archive(&l, &session),
        Screen::Flashback => c.flashback(&l, &session),

        Screen::Search => c.fragments(&l, &session, &game),
        Screen::Film | Screen::Reply | Screen::Shore => {
            c.film(&l, &session, cinema::current(&session, &game).unwrap())
        }
        _ => c.menu(&l, &session, &game),
    }
    if session.music_notice > 0. && session.screen != Screen::Controls {
        let y = l.h - 186.;
        c.stretch("pixel", l.w - 299., y, 251., 34., INK.with_alpha(0.9));
        c.put("music", l.w - 289., y + 4., 0.96, WHITE);
        for i in 0..10 {
            c.stretch(
                "pixel",
                l.w - 214. + 16. * i as f32,
                y + 10.,
                12.,
                14.,
                if i < session.music_level {
                    CYAN
                } else {
                    SOFT.with_alpha(0.3)
                },
            );
        }
    }
    for (cell, mut image, mut node, mut transform) in &mut cells {
        let Some(q) = c.list.get(cell.0) else {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        };
        let pos = q.pos * l.scale;
        let size = q.size * l.scale;
        if node.display == Display::None
            || node.left != px(pos.x)
            || node.top != px(pos.y)
            || node.width != px(size.x)
            || node.height != px(size.y)
        {
            node.display = Display::Flex;
            node.left = px(pos.x);
            node.top = px(pos.y);
            node.width = px(size.x);
            node.height = px(size.y);
        }
        let rotation = Rot2::radians(q.angle);
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
        let sheet = match q.sheet {
            1 => &atlas.extra,
            2 => &atlas.chart,
            3 => &atlas.field,
            4 => &atlas.cinema,
            _ => &atlas.image,
        };
        if image.rect != Some(q.src) || image.color != q.color || &image.image != sheet {
            image.image = sheet.clone();
            image.rect = Some(q.src);
            image.color = q.color;
        }
    }
}
