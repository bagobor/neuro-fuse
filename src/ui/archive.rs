use super::*;
use crate::story::{DURATION, RELICS, REPLY_AT};
const LILAC: Color = Color::srgb(0.78, 0.64, 1.);
const DIM: Color = Color::srgb(0.42, 0.44, 0.62);

fn track(l: &Layout) -> (Vec2, f32) {
    (vec2(l.x, l.y + 654.), (l.w - l.x * 2.) / 6.)
}
pub fn memory_hover(size: Vec2, p: Vec2) -> Option<usize> {
    let l = Layout::new(size);
    let (origin, step) = track(&l);
    let d = p / l.scale - origin;
    if (0.0..step * 6.).contains(&d.x) && (0.0..76.).contains(&d.y) {
        Some((d.x / step).floor() as usize)
    } else {
        None
    }
}
pub fn film_replay(size: Vec2, p: Vec2) -> bool {
    let l = Layout::new(size);
    let d = p / l.scale - vec2(l.x + 198., l.y + 777.);
    (0.0..211.).contains(&d.x) && (0.0..42.).contains(&d.y)
}
pub fn memory_close(size: Vec2, p: Vec2) -> bool {
    let l = Layout::new(size);
    let d = p / l.scale - vec2(l.w - l.x - 202., l.y + 59.);
    (0.0..213.).contains(&d.x) && (0.0..55.).contains(&d.y)
}
impl Canvas<'_> {
    pub(super) fn flashback(&mut self, l: &Layout, s: &Session) {
        use crate::story::film::{LENGTH, caption, flash};
        let (w, h) = (l.w, l.h);
        let t = s.since;
        let bar = h * 0.091;
        let (wash, color) = flash(s.arc.selected, t);
        if wash > 0. {
            self.stretch("pixel", 0., 0., w, h, color.with_alpha(wash));
        }
        self.stretch("pixel", 0., 0., w, bar, Color::BLACK);
        self.stretch("pixel", 0., h - bar, w, bar, Color::BLACK);
        if let Some(n) = caption(s.arc.selected, t) {
            let key = format!("voice{n}");
            let width = self.art.frames[key.as_str()].width() * 0.5;
            self.put(
                &key,
                (w - width) * 0.5,
                h - bar * 0.5 - 23.,
                1.,
                Color::WHITE,
            );
        }
        let alpha = (5.8 - t).clamp(0., 1.);
        if alpha > 0. || s.flash.held() {
            let a = if s.flash.held() { 1. } else { alpha };
            self.put(
                &format!("reel{}", s.arc.selected),
                45.,
                bar * 0.5 - 18.,
                0.95,
                Color::WHITE.with_alpha(a),
            );
            self.put(
                if s.flash.held() {
                    "movieHold"
                } else {
                    "movieHelp"
                },
                w - 351.,
                bar * 0.5 - 16.,
                0.9,
                SOFT.with_alpha(a),
            );
        }
        if s.flash.held() {
            self.stretch("pixel", 0., bar, w, h - 2. * bar, INK.with_alpha(0.48));
            self.put("paused", w * 0.5 - 151., h * 0.5 - 61., 0.89, WHITE);
            self.meter(w * 0.5 - 191., h * 0.5 + 62., 382., 3., t / LENGTH, LILAC);
        }
        self.stretch(
            "pixel",
            0.,
            0.,
            w,
            h,
            Color::BLACK.with_alpha(
                ((0.62 - t) / 0.62)
                    .max((t - LENGTH + 0.88) / 0.88)
                    .clamp(0., 1.),
            ),
        );
    }
    pub(super) fn archive(&mut self, l: &Layout, s: &Session) {
        let a = &s.arc;
        let i = a.selected;
        let t = s.since;
        let (x, y) = (l.x, l.y);
        let w = l.w - x * 2.;
        let magnify = (w / 1380.).min(0.95);
        let active = if a.fresh && a.has(i) {
            "newPiece"
        } else {
            "mem"
        };
        self.put("glyph", x, y + 64., 0.75, LILAC);
        self.put(active, x + 46., y + 67., 1., WHITE);
        self.put("returnKey", l.w - x - 177., y + 69., 0.94, SOFT);
        self.stretch("pixel", x, y + 132., w, 1., DIM.with_alpha(0.55));
        self.stretch("pixel", x, y + 131., 64., 3., LILAC);
        let sec = if a.has(i) { i } else { 6 };
        let heading = format!("heading{sec}");
        self.put(&heading, x - 1., y + 217., magnify, Color::WHITE);
        if a.has(i) {
            self.put(&format!("where{i}"), x, y + 176., magnify, Color::WHITE);
            for j in 0..2 {
                let yy = y + 351. + j as f32 * 118.;
                let spoken = t >= if j == 0 { 0.2 } else { 4.86 };
                let live = spoken && a.line(t) == Some(i * 2 + j);
                let tint = if live {
                    1.
                } else if spoken {
                    0.81
                } else {
                    0.24
                };
                self.stretch(
                    "pixel",
                    x,
                    yy + 4.,
                    3.,
                    if live { 68. } else { 25. },
                    LILAC.with_alpha(tint),
                );
                self.put(
                    &format!("line{}", i * 2 + j),
                    x + 19.,
                    yy,
                    magnify,
                    Color::WHITE.with_alpha(tint),
                );
            }
            let line = w * 0.48;
            let p = (t / DURATION).min(1.);
            self.meter(x, y + 592., line, 2., p, LILAC);
            for k in 0..28 {
                let position = k as f32 / 28.;
                let strength = if p < 1. {
                    (t * 8.2 + k as f32 * 3.41).sin().abs()
                } else {
                    0.
                };
                let h = 3. + strength * 9.;
                self.stretch(
                    "pixel",
                    x + position * line,
                    y + 592. - h,
                    2.,
                    h,
                    if position < p { LILAC } else { DIM },
                );
            }
        } else {
            self.put("locked", x, y + 176., 0.99, LILAC);
            self.put(&format!("clue{i}"), x, y + 355., magnify, Color::WHITE);
            self.put("unknown", l.w * 0.70 - 93., y + 278., 1., Color::WHITE);
        }
        let (base, col) = track(l);
        for (j, &label) in RELICS.iter().enumerate() {
            let known = a.has(j);
            let here = j == i;
            let point = base + Vec2::X * (j as f32 * col);
            let ink = if here {
                INK
            } else if known {
                WHITE
            } else {
                DIM
            };
            let tile = if here {
                LILAC
            } else {
                Color::srgba(0.087, 0.079, 0.164, 0.88)
            };
            self.stretch("pixel", point.x, point.y, col - 7., 76., tile);
            self.stretch(
                "pixel",
                point.x,
                point.y,
                col - 7.,
                2.,
                if known { LILAC } else { DIM },
            );
            self.number(j as u32 + 1, 2, point.x + 11., point.y + 6., 0.38, ink);
            if known {
                self.put(label, point.x + 12., point.y + 40., 0.80, ink);
                self.put("glyph", point.x + col - 43., point.y + 12., 0.42, ink);
            } else {
                for k in 0..4 {
                    self.stretch(
                        "pixel",
                        point.x + 14. + 12. * k as f32,
                        point.y + 54.,
                        7.,
                        2.,
                        ink,
                    );
                }
            }
        }
        self.put("helpNav", x, y + 786., 0.81, SOFT);
        if a.has(i) {
            self.put("helpReplay", x + 212., y + 786., 0.81, SOFT);
            self.put("rotate", x + 449., y + 786., 0.81, SOFT);
        }
        self.number(a.count(), 1, l.w - x - 214., y + 780., 0.45, LILAC);
        self.stretch("pixel", l.w - x - 185., y + 787., 1., 24., DIM);
        self.number(6, 1, l.w - x - 174., y + 780., 0.45, WHITE);
        self.put("recovered", l.w - x - 136., y + 785., 0.91, SOFT);
        if a.save_failed {
            self.put("saveError", x, y + 836., 0.74, RED);
        }
    }
    pub(super) fn fragments(&mut self, l: &Layout, s: &Session, g: &Game) {
        let search = s.screen == Screen::Search;
        let x = l.w - 266.;
        let y = if search { 38. } else { 112. };
        self.stretch("pixel", x, y, 233., 48., INK.with_alpha(0.78));
        self.put("glyph", x + 8., y + 7., 0.53, LILAC);
        self.put("hintTab", x + 39., y + 5., 0.78, WHITE);
        for i in 0..6 {
            self.stretch(
                "pixel",
                x + 41. + 29. * i as f32,
                y + 34.,
                25.,
                3.,
                if s.arc.has(i) { LILAC } else { DIM },
            );
        }
        let nearby = s.arc.nearby(g);
        if search {
            self.put("reticle", l.w / 2. - 27., l.h / 2. - 27., 1., Color::WHITE);
            self.sign(
                if s.arc.complete() {
                    "restored"
                } else {
                    "seekHint"
                },
                vec2(l.w / 2., 52.),
                1.,
                LILAC,
            );
            self.sign(
                if s.arc.complete() {
                    "send"
                } else {
                    "finishCall"
                },
                vec2(l.w / 2., l.h - 98.),
                0.88,
                WHITE,
            );
        }
        if nearby.is_some() {
            self.sign("readKey", vec2(l.w * 0.5, l.h * 0.618), 0.99, LILAC);
        }
        for i in 0..6 {
            let Some(point) = s.arc.location(g, i) else {
                continue;
            };
            let d = point - g.pos;
            let flat = (Quat::from_rotation_y(-g.yaw) * d).xz();
            if !search && (!g.outside() || d.length() < 42.) {
                let marker = (flat * 3.2).clamp_length_max(56.) + vec2(101.7, 96.7);
                self.put("glyph", marker.x - 5., marker.y - 6., 0.245, LILAC);
            }
            if nearby == Some(i) {
                continue;
            }
            let v = Quat::from_euler(EulerRot::YXZ, g.yaw, g.pitch, 0.).inverse() * d;
            if !search
                && (v.z >= 0.
                    || d.length() > 15.
                    || !sim::sightline(g.circuit.layout(), point.xz(), g.pos.xz()))
            {
                continue;
            }
            let x = (l.w * 0.5 + v.x * l.h * 0.714 / (-v.z).max(0.02)).clamp(31., l.w - 31.);
            let y = if v.z >= 0. {
                l.h * 0.69
            } else {
                (l.h * 0.5 - (v.y + 1.12) * l.h * 0.714 / (-v.z).max(0.02)).clamp(150., l.h * 0.76)
            };
            self.put("glyph", x - 11., y - 13., 0.53, LILAC);
        }
    }
    pub(super) fn final_call(&mut self, l: &Layout, s: &Session) {
        let (w, h) = (l.w, l.h);
        let t = s.since;
        let shore = s.screen == Screen::Shore;
        self.stretch("pixel", 0., 0., w, h * 0.095, Color::BLACK);
        self.stretch("pixel", 0., h * 0.905, w, h * 0.095, Color::BLACK);
        if let Some(line) = story::scene::dialogue(s) {
            let key = format!("line{line}");
            let width = self.art.frames[key.as_str()].width() * 0.5;
            self.put(&key, (w - width) * 0.5, h * 0.953 - 22., 1., Color::WHITE);
        }
        if !shore && t >= REPLY_AT {
            self.sign("taps", vec2(w * 0.5, h * 0.71), 1.1, WHITE);
            for n in 0..3 {
                let x = w * 0.5 - 66. + n as f32 * 52.;
                self.put(
                    "glyph",
                    x,
                    h * 0.77,
                    0.66,
                    if n < s.arc.taps { LILAC } else { DIM },
                );
            }
            self.stretch(
                "edges",
                0.,
                0.,
                w,
                h,
                LILAC.with_alpha((1. - (t - s.arc.last_tap) * 4.1).clamp(0., 1.)),
            );
        }
        if shore {
            self.stretch(
                "pixel",
                0.,
                0.,
                w,
                h,
                Color::WHITE.with_alpha((1. - t * 0.92).max(0.)),
            );
        }
    }
}
