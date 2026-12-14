use super::*;
use crate::vault::{COST, Origin, Target, Vault};

const PURPLE: Color = Color::srgb(0.77, 0.63, 1.);
const DIM: Color = Color::srgb(0.39, 0.47, 0.62);

fn box_for(v: &Vault, target: Target) -> Rect {
    match target {
        Target::Tab(i) => Rect::from_corners(
            vec2(198. * i as f32, 180.),
            vec2(198. * i as f32 + 192., 231.),
        ),
        Target::Item(i) if v.page == 0 => {
            let p = vec2((i % 3) as f32 * 266., 265. + (i / 3) as f32 * 172.);
            Rect::from_corners(p, p + vec2(250., 138.))
        }
        Target::Item(i) => {
            let p = vec2(0., 257. + i as f32 * 111.);
            Rect::from_corners(p, p + vec2(782., 99.))
        }
        Target::Launch => Rect::new(0., 756., 235., 810.),
        Target::Archive => Rect::new(490., 756., 650., 810.),
        Target::Chapter => Rect::new(250., 756., 478., 810.),
        Target::Exit => Rect::new(669., 756., 794., 810.),
    }
}
pub fn vault_hit(size: Vec2, pos: Vec2, v: &Vault) -> Option<Target> {
    let l = Layout::new(size);
    let local = pos / l.scale - vec2(l.x * 0.81, l.y);
    (0..4)
        .map(Target::Tab)
        .chain((0..v.items()).map(Target::Item))
        .chain([
            Target::Launch,
            Target::Archive,
            Target::Exit,
            Target::Chapter,
        ])
        .find(|t| {
            box_for(v, *t).contains(local)
                && (*t != Target::Chapter || v.safe_to_choose())
                && (*t != Target::Exit || v.origin != Origin::Between)
        })
}
impl Canvas<'_> {
    fn center_label(&mut self, key: &str, x: f32, y: f32, scale: f32, c: Color) {
        self.put(
            key,
            x - self.art.frames[key].width() * 0.25 * scale,
            y,
            scale,
            c,
        );
    }
    pub(super) fn vault(&mut self, l: &Layout, s: &Session) {
        let v = &s.vault;
        let (x, y) = (l.x * 0.81, l.y);
        let p = &v.data;
        let hover = s
            .pointer
            .and_then(|cursor| vault_hit(vec2(l.w, l.h) * l.scale, cursor, v));
        self.stretch("fade", 0., 0., (l.w * 1.24).max(1950.), l.h, Color::WHITE);
        self.put("v-subtitle", x, y + 50., 1., CYAN);
        self.put("v-title", x - 2., y + 74., 1., WHITE);
        self.number(p.bits, 5, x + 584., y + 104., 0.62, CYAN);
        self.put("v-bits", x + 723., y + 115., 1., WHITE);
        if v.earned > 0 && v.origin != Origin::Title {
            self.put("v-earned", x + 557., y + 70., 0.91, SOFT);
            self.number(v.earned, 1, x + 699., y + 66., 0.31, WHITE);
        }
        for i in 0..4 {
            let target = Target::Tab(i);
            let r = box_for(v, target);
            let a = x + r.min.x;
            let b = y + r.min.y;
            let c = if i == v.page {
                CYAN
            } else if hover == Some(target) {
                WHITE
            } else {
                SOFT
            };
            self.stretch("pixel", a, b, r.width(), r.height(), INK.with_alpha(0.66));
            self.center_label(&format!("v-tab{i}"), a + r.width() / 2., b + 12., 1., c);
            self.stretch(
                "pixel",
                a,
                b + r.height() - 3.,
                r.width(),
                3.,
                if i == v.page {
                    CYAN
                } else {
                    DIM.with_alpha(0.4)
                },
            );
        }
        for (i, &cost) in COST.iter().enumerate().take(v.items()) {
            let r = box_for(v, Target::Item(i));
            let (a, b) = (x + r.min.x, y + r.min.y);
            let selected = i == v.item;
            let found = p.echoes & (1 << i) != 0;
            let active = match v.page {
                0 => p.owned(i),
                1 => i == p.gear,
                2 => found,
                _ => p.trials & (1 << i) != 0,
            };
            let locked = match v.page {
                0 => p.locked(i),
                2 => !found,
                3 => !p.cleared,
                _ => false,
            };
            let color = if selected {
                CYAN
            } else if active {
                PURPLE
            } else if locked {
                DIM
            } else {
                SOFT
            };
            let bg = if selected {
                Color::srgba(0.033, 0.16, 0.20, 0.92)
            } else {
                Color::srgba(0.034, 0.047, 0.101, 0.94)
            };
            self.stretch("pixel", a, b, r.width(), r.height(), bg);
            self.stretch(
                "pixel",
                a,
                b,
                if selected { 5. } else { 2. },
                r.height(),
                color,
            );
            if selected {
                for edge in [0., r.height() - 1.5] {
                    self.stretch("pixel", a, b + edge, r.width(), 1.5, color);
                }
                self.stretch("pixel", a + r.width() - 1.5, b, 1.5, r.height(), color);
            }
            let index = if v.page == 0 { i } else { v.page * 3 + 3 + i };
            let name = format!("v-name{index}");
            if v.page == 0 {
                if i < 3 {
                    let hue = if p.owned(i) { PURPLE } else { DIM };
                    self.stretch("pixel", a + 124., b + 138., 2., 34., hue);
                    self.put("blip", a + 116., b + 146., 0.9, hue);
                }
                self.put(&format!("v-icon{i}"), a + 18., b + 13., 0.8, color);
                self.put(
                    &name,
                    a + 19.,
                    b + 62.,
                    1.,
                    if locked { SOFT } else { WHITE },
                );
                if locked || active {
                    self.put(
                        if locked { "v-locked" } else { "v-installed" },
                        a + 20.,
                        b + 101.,
                        0.94,
                        color,
                    );
                } else {
                    self.number(cost, 1, a + 20., b + 99., 0.32, color);
                    self.put("v-bits", a + 39., b + 100., 0.92, color);
                }
            } else {
                self.put(
                    if v.page == 2 && locked {
                        "v-none"
                    } else {
                        &name
                    },
                    a + 24.,
                    b + 13.,
                    1.,
                    WHITE,
                );
                self.put(&format!("v-desc{index}"), a + 24., b + 52., 0.97, SOFT);
                let action = match v.page {
                    1 if active => "v-equipped",
                    1 => "v-equip",
                    2 if found => "v-listenRow",
                    _ if locked => "v-locked",
                    _ if active => "v-enabledRow",
                    _ => "v-disabledRow",
                };
                self.put(
                    action,
                    a + r.width() - self.art.frames[action].width() * 0.5 - 24.,
                    b + 17.,
                    1.,
                    color,
                );
            }
        }
        self.stretch("pixel", x, y + 604., 782., 105., INK.with_alpha(0.88));
        let legend = match v.page {
            0 => format!("v-desc{}", v.item),
            1 => "v-effects".into(),
            2 => "v-routes".into(),
            _ => "v-trials".into(),
        };
        self.put(&legend, x + 18., y + 619., 1., WHITE);
        let action = match v.page {
            0 if p.owned(v.item) => "v-installed",
            0 if p.locked(v.item) => "v-need",
            0 => "v-buy",
            1 => "v-equip",
            2 if p.echoes & (1 << v.item) != 0 => "v-listen",
            2 => "v-notFound",
            _ if !p.cleared => "v-winFirst",
            _ if !v.safe_to_choose() => "v-trialLock",
            _ => "v-toggle",
        };
        let (msg, c) = if v.failed {
            ("v-failed", RED)
        } else if let Some((msg, _)) = v.feedback {
            (msg, GOLD)
        } else {
            (action, CYAN)
        };
        self.put(msg, x + 18., y + 664., 1., c);
        if v.page == 0 && action == "v-buy" {
            self.put("v-learn", x + 284., y + 662., 0.92, SOFT);
        }
        let main = if v.live() {
            "v-resume"
        } else if v.origin == Origin::Between {
            "v-continue"
        } else {
            "v-play"
        };
        self.stretch(
            "pixel",
            x,
            y + 756.,
            235.,
            54.,
            if hover == Some(Target::Launch) {
                WHITE
            } else {
                CYAN
            },
        );
        self.center_label(main, x + 117., y + 770., 1., INK);
        let tint = |t| if Some(t) == hover { CYAN } else { WHITE };
        let chapter = if v.safe_to_choose() {
            "v-chapter"
        } else if v.live() {
            "v-current"
        } else {
            "v-next"
        };
        self.put(chapter, x + 266., y + 770., 0.94, tint(Target::Chapter));
        self.number(v.chapter as u32, 2, x + 408., y + 768., 0.38, CYAN);
        self.put("v-archive", x + 493., y + 770., 0.94, tint(Target::Archive));
        if v.origin != Origin::Between {
            self.put("v-back", x + 674., y + 770., 0.94, tint(Target::Exit));
        }
        if v.echo.is_some() {
            self.caption(l, s, l.h - 65.);
        }
    }
    fn caption(&mut self, l: &Layout, s: &Session, y: f32) {
        if let Some(index) = s.vault.echo {
            let key = format!("v-line{index}");
            let w = self.art.frames[key.as_str()].width() * 0.5 + 42.;
            self.stretch(
                "pixel",
                (l.w - w) * 0.5,
                y - 8.,
                w,
                54.,
                INK.with_alpha(0.91),
            );
            self.center_label(&key, l.w * 0.5, y, 1., WHITE);
            self.meter(
                (l.w - w) * 0.5,
                y + 45.,
                w,
                2.,
                (s.since / 6.7).min(1.),
                CYAN,
            );
        }
    }
    pub(super) fn echo(&mut self, l: &Layout, s: &Session) {
        for y in [0., l.h - 93.] {
            self.stretch("pixel", 0., y, l.w, 93., Color::BLACK);
        }
        self.put("v-line", l.x, 34., 1., CYAN);
        self.put("v-skip", l.w - l.x - 150., 35., 1., SOFT);
        self.put("v-found", l.x, l.h - 178., 1., WHITE);
        self.caption(l, s, l.h - 66.);
    }
    pub(super) fn neural(&mut self, l: &Layout, s: &Session, g: &Game, fx: &Feedback) {
        let n = &g.neural;
        let (x, y) = (l.w - 266., l.h);
        if n.guarding {
            let color = if n.parry > 0. { PINK } else { CYAN };
            self.stretch("edges", 0., 0., l.w, y, color.with_alpha(0.26));
            self.stretch("v-visor", 0., 0., l.w, y, color.with_alpha(0.67));
        }
        if g.drill.is_some() {
            self.stretch("pixel", x, 111., 233., 110., INK.with_alpha(0.80));
            self.put("f-next", x + 14., 120., 0.94, CYAN);
            self.put(
                if s.slow { "f-real" } else { "f-slow" },
                x + 14.,
                154.,
                0.94,
                if s.slow { GOLD } else { WHITE },
            );
            self.put("f-leaveLab", x + 14., 188., 0.94, SOFT);
            if s.clear_time > 0. {
                self.sign("f-replay", vec2(l.w * 0.5, l.h * 0.694), 0.91, CYAN);
            }
        } else {
            self.stretch("pixel", x, 164., 233., 37., INK.with_alpha(0.77));
            self.put("v-small", x + 9., 172., 0.93, WHITE);
            self.number(s.vault.data.bits, 4, x + 115., 172., 0.30, CYAN);
            self.put("v-balance", x + 178., 172., 0.91, SOFT);
        }
        let row = if g.mission.gift == sim::mission::Gift::None {
            231.
        } else {
            261.
        };
        self.stretch("pixel", 39., row, 201., 37., INK.with_alpha(0.8));
        let c = if n.active { PINK } else { CYAN };
        let name = if n.trials & 4 != 0 {
            "v-forced"
        } else if n.active {
            "v-active"
        } else {
            "v-hold"
        };
        self.put(name, 49., row + 7., 0.91, c);
        if n.lock > 0. {
            self.number(n.lock.ceil() as u32, 1, 208., row + 7., 0.32, WHITE);
        }
        self.meter(39., row + 37., 201., 3., 1. - n.lock / 8., c);
        if n.active {
            self.stretch("pixel", 39., row + 42., 201., 60., INK.with_alpha(0.67));
            self.put("v-danger", 48., row + 48., 1., GOLD);
            self.put(&format!("v-gear{}", n.gear), 48., row + 75., 0.9, WHITE);
            if !g.traversal.taken && !g.outside() {
                self.waypoint(l, g, g.cache(), GOLD, Some("v-cache"));
            }
        }
        let target = g.grapple_target();
        let hook = target.is_some();
        let in_focus = target.is_some_and(|p| {
            let dir = Quat::from_euler(EulerRot::YXZ, g.yaw, g.pitch, 0.) * Vec3::NEG_Z;
            dir.dot((p - g.pos).normalize_or_zero()) > 0.991
        });
        let cue_pos = vec2(l.w * 0.5, y * 0.5 + 50.);
        if let Some((key, c, t)) = incoming(g) {
            self.sign(key, cue_pos, 0.9, c);
            self.meter(cue_pos.x - 66., cue_pos.y + 28., 132., 3., 1. - t / 0.62, c);
        } else if !g.outside() && in_focus && !g.enemies.iter().any(|e| e.windup > 0.) {
            self.sign("v-hook", cue_pos, 0.91, CYAN);
        }
        let h = y - 197.;
        let a = l.w - 300.;
        if s.music_notice <= 0. {
            self.put("v-hook", a, h + 5., 1., if hook { CYAN } else { WHITE });
            self.meter(
                a,
                h + 36.,
                250.,
                5.,
                1. - g.traversal.cooldown / sim::traversal::RECHARGE,
                CYAN,
            );
        }
        for (x, lbl, fill, tint) in [
            (48., "v-guard", n.shield, CYAN),
            (
                177.,
                if n.charge >= 1. {
                    "v-ready"
                } else {
                    "v-charge"
                },
                n.charge,
                if n.charge >= 1. { GOLD } else { PURPLE },
            ),
        ] {
            let width = if x < 100. { 112. } else { 149. };
            self.stretch("pixel", x, h - 5., width, 33., INK.with_alpha(0.72));
            self.put(lbl, x + 4., h + 1., 0.83, tint);
            self.meter(x, h + 27., width, 4., fill, tint);
        }
        if let Some(alert) = g.hazard_warning() {
            let key = match alert {
                "DECK COLLAPSE • MOVE" => "v-h0",
                "RISING CURRENT • STAY HIGH" => "v-h1",
                _ => "v-h2",
            };
            self.sign(key, vec2(l.w * 0.5, 176.), 1., GOLD);
        } else if let Some((msg, _)) = fx.message {
            self.sign(
                msg,
                vec2(l.w * 0.5, l.h * 0.31),
                0.92,
                if msg == "v-corrupt" { GOLD } else { CYAN },
            );
        }
    }
}

// Warn only about the first incoming shot whose path crosses the player.
fn incoming(g: &Game) -> Option<(&'static str, Color, f32)> {
    use sim::neural::Flavor;
    g.bolts
        .iter()
        .filter_map(|b| {
            let (label, c) = match b.flavor {
                Flavor::Blight => ("v-p2", GOLD),
                Flavor::Nova => ("v-p1", Color::srgb(1., 0.36, 0.35)),
                Flavor::Flux if !g.neural.guarding => ("v-p0", CYAN),
                _ => return None,
            };
            let delta = g.pos - Vec3::Y * 0.46 - b.pos;
            let speed = b.vel.length();
            let dir = b.vel.normalize_or_zero();
            let d = delta.dot(dir);
            let t = d / speed.max(0.01);
            if !(0.0..=0.62).contains(&t)
                || (delta - dir * d).length_squared() > 1.18
                || !sim::sightline(g.circuit.layout(), b.pos.xz(), g.pos.xz())
            {
                return None;
            }
            Some((label, c, t))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

#[cfg(test)]
mod checks {
    use super::*;
    use sim::neural::Flavor;
    #[test]
    fn vault_targets_match_at_each_scale() {
        let mut v = Vault::load(true);
        for scale in [0.5, 1., 1.8] {
            for aspect in [1.33, 1.6, 2.4] {
                let size = vec2(900. * aspect, 900.) * scale;
                let l = Layout::new(size);
                for page in 0..4 {
                    v.page = page;
                    for target in (0..v.items())
                        .map(Target::Item)
                        .chain((0..4).map(Target::Tab))
                        .chain([
                            Target::Launch,
                            Target::Archive,
                            Target::Chapter,
                            Target::Exit,
                        ])
                    {
                        let cursor =
                            (box_for(&v, target).center() + vec2(l.x * 0.81, l.y)) * l.scale;
                        assert_eq!(vault_hit(size, cursor, &v), Some(target));
                    }
                }
            }
        }
    }
    #[test]
    fn cue_ignores_misses_and_prioritizes_next_impact() {
        let mut g = Game::new();
        for (id, flavor, d) in [
            (80, Flavor::Blight, vec3(0., 0., -5.)),
            (81, Flavor::Nova, vec3(0., 0., -3.)),
            (82, Flavor::Flux, vec3(4., 0., -1.)),
        ] {
            g.bolts.push(sim::Bolt {
                id,
                flavor,
                pos: g.pos + d,
                vel: Vec3::Z * 10.,
            });
        }
        assert_eq!(incoming(&g).unwrap().0, "v-p1");
        g.bolts[1].flavor = Flavor::Return;
        assert_eq!(incoming(&g).unwrap().0, "v-p2");
        g.bolts[0].vel = -Vec3::Z;
        assert!(incoming(&g).is_none());
    }
}
