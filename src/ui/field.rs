use super::*;
use crate::sim::field::*;
const VIOLET: Color = Color::srgb(0.78, 0.56, 1.);
impl Canvas<'_> {
    pub(super) fn field(&mut self, l: &Layout, g: &Game, reading: bool) {
        let field = &g.survey;
        let map = g.region();
        let goal = field.goal();
        let local = map.nearest(g.pos.xz());
        let n = map.nodes[local];
        let d = g.pos.xz().distance(n.p);
        let here = d < n.r + 2.;
        let district = if local >= 36 {
            (local - 36) / 2
        } else {
            local / 6
        } + (g.wave - 1) * 6;
        let cx = l.w * 0.5;
        let x = l.w - 266.;
        self.stretch("pixel", x, 205., 233., 65., INK.with_alpha(0.82));
        self.put("f-map", x + 12., 210., 0.82, CYAN);
        self.stretch("pixel", 39., 177., 201., 39., INK.with_alpha(0.79));
        self.put("f-route", 49., 185., 0.91, GOLD);
        self.number(field.relays.count_ones(), 1, 123., 184., 0.33, WHITE);
        self.line(vec2(147., 188.), vec2(140., 203.), 1.5, SOFT);
        self.number(5, 1, 153., 184., 0.33, SOFT);
        for k in 0..5 {
            self.stretch(
                "pixel",
                39. + k as f32 * 41.,
                216.,
                38.,
                4.,
                if field.relays & (1 << k) != 0 {
                    CYAN
                } else {
                    GOLD.with_alpha(0.6)
                },
            );
        }
        self.put(&format!("m-d{district}"), x + 12., 234., 0.56, WHITE);
        let mut prompt = None;
        let mut accent = GOLD;
        if here {
            if local == GATE && d < 7. {
                prompt = Some(if field.relays == 31 {
                    "f-leave"
                } else {
                    "f-access"
                });
            } else if !field.done(local) {
                if local > GATE && !local.is_multiple_of(2) && d < 5. {
                    prompt = Some("f-read");
                    accent = VIOLET;
                }
                if let Some(kind) = trial(g.wave, local) {
                    prompt = match kind {
                        Trial::Tower if g.pos.distance(console(g.wave, local)) >= 3.1 => {
                            Some("f-up")
                        }
                        Trial::Link | Trial::Tower => {
                            Some(if g.pos.distance(console(g.wave, local)) < 3.1 {
                                "f-interact"
                            } else {
                                "f-link"
                            })
                        }
                        Trial::Circuit => Some("f-touch"),
                        Trial::Locks => Some("f-shoot"),
                        Trial::Ring => {
                            self.meter(
                                cx - 118.,
                                l.h * 0.707 + 36.,
                                236.,
                                5.,
                                field.hold / HOLD,
                                GOLD,
                            );
                            Some("f-shield")
                        }
                    };
                }
            }
        }
        let next = if here && !field.done(local) && (local >= 36 || trial(g.wave, local).is_some())
        {
            local
        } else {
            goal
        };
        let target = g.field_target(next);
        let point = map.route(g.pos.xz(), target.xz(), 0.39);
        let close = point.distance(target.xz()) < 1.;
        let actual = if close { target } else { at(point, 1.44) };
        let hue = if next >= 36 || field.marked.is_some() {
            VIOLET
        } else {
            GOLD
        };
        let flat = (Quat::from_rotation_y(-g.yaw) * (actual - g.pos)).xz();
        let dist = g.pos.distance(actual);
        if dist > 3.1 {
            let dot = (flat * 1.64).clamp_length_max(56.) + vec2(101.7, 96.7);
            self.put("blip", dot.x - 7., dot.y - 7., 0.7, hue);
            let bearing = flat.x.atan2(-flat.y);
            let pos = vec2((cx + bearing * l.h * 0.71).clamp(62., l.w - 62.), l.h * 0.5);
            let py = if (pos.x - cx).abs() < 165. {
                l.h * 0.632
            } else {
                pos.y - 27.
            };
            self.put("blip", pos.x - 10., py - 10., 1., hue);
            let digits = if dist >= 99.5 { 3 } else { 2 };
            self.stretch(
                "pixel",
                pos.x - 30.,
                py - 38.,
                60.,
                25.,
                INK.with_alpha(0.77),
            );
            self.number(
                dist.round() as u32,
                digits,
                pos.x - 5.65 * digits as f32 - 5.,
                py - 36.,
                0.29,
                WHITE,
            );
            self.put(
                "f-meter",
                pos.x + 5.65 * digits as f32 - 3.,
                py - 33.,
                0.63,
                hue,
            );
        }
        if let Some(warning) = g
            .enemies
            .iter()
            .filter(|e| e.windup > 0. && sim::sightline(g.circuit.layout(), g.pos.xz(), e.pos.xz()))
            .max_by(|a, b| a.windup.total_cmp(&b.windup))
        {
            use sim::Cue;
            let r = Quat::from_rotation_y(-g.yaw) * (warning.center() - g.pos);
            let a = r.x.atan2(-r.z);
            let key = match warning.cue() {
                Cue::Skitter => "leap",
                Cue::Focus => "strafe",
                Cue::Volley => "fan",
                Cue::Nova => "hop",
                _ => "swipe",
            };
            let p = if a.abs() < 0.74 {
                vec2(cx, l.h * 0.5 - 111.)
            } else {
                vec2(cx + l.w * 0.36 * a.sin(), l.h * 0.5 - l.h * 0.24 * a.cos())
            };
            self.sign(key, p, 0.85, WHITE);
            self.meter(p.x - 51., p.y + 28., 102., 4., warning.windup, RED);
        }
        if !reading && let Some(key) = prompt {
            self.sign(key, vec2(cx, l.h * 0.707), 0.93, accent);
        }
        if let Some((notice, time)) = field.notice {
            let c = WHITE.with_alpha((time * 1.7).min(1.));
            let label = match notice {
                Notice::Log(k) => {
                    let label = format!("f-journal{}", k + 6 * (g.wave - 1));
                    self.sign(&label, vec2(cx, l.h - 178.), 1., WHITE);
                    "f-log"
                }
                Notice::Arrival => "f-clue",
                Notice::Gate => "f-access",
                Notice::Cache => "f-cache",
                Notice::Return => "f-return",
                Notice::Open => "f-open",
                Notice::Relay => "f-rel",
                _ => return,
            };
            self.sign(
                label,
                vec2(
                    cx,
                    if matches!(notice, Notice::Log(_)) {
                        l.h - 214.
                    } else {
                        149.
                    },
                ),
                0.91,
                c,
            );
        } else if matches!(local, 2 | 8 | 14 | 20 | 26 | 32)
            && here
            && g.enemies.is_empty()
            && !field.done(37 + (local / 6) * 2)
        {
            self.sign("f-side", vec2(cx, 150.), 0.85, VIOLET);
        }
    }
}
