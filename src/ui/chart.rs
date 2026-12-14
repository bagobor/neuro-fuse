//! Route preview and manual waypoints on the same graph used for bridge collision.
use super::*;
use crate::sim::field::{self, GATE, LORE, RELAYS, Trial};

const LILAC: Color = Color::srgb(0.80, 0.61, 1.);
const MINT: Color = Color::srgb(0.53, 1., 0.65);
const STEEL: Color = Color::srgb(0.41, 0.56, 0.69);
const LEGEND: [Color; 7] = [GOLD, LILAC, MINT, PINK, CYAN, STEEL, WHITE];

struct Projection2D {
    rect: Rect,
    center: Vec2,
    scale: f32,
    north_right: bool,
}

impl Projection2D {
    fn new(l: &Layout, g: &Game) -> Self {
        let left = ((l.w - 1630.) * 0.5).max(0.) + 55.;
        let rect = Rect::new(left + 420., l.y + 96., l.w - left, l.y + 769.);
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = -lo;
        for n in &g.region().nodes {
            lo = lo.min(n.p);
            hi = hi.max(n.p);
        }
        // Rotate the two long chapters to fit the display. Rotate north and facing too.
        let span = hi - lo;
        let north_right = span.y > span.x * 1.3;
        let size = if north_right { span.yx() } else { span };
        let scale = ((rect.size() - vec2(116., 114.)) / size).min_element();
        Self {
            rect,
            center: (lo + hi) * 0.5,
            scale,
            north_right,
        }
    }

    fn orient(&self, p: Vec2) -> Vec2 {
        if self.north_right { vec2(-p.y, p.x) } else { p }
    }

    fn pixel(&self, p: Vec2) -> Vec2 {
        self.rect.center() + self.orient(p - self.center) * self.scale
    }

    fn hit(&self, g: &Game, p: Vec2) -> Option<usize> {
        g.region()
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (i, self.pixel(n.p).distance_squared(p)))
            .filter(|&(_, d)| d <= 21. * 21.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
}

fn sector(i: usize) -> usize {
    if i <= GATE { i / 6 } else { (i - 36) / 2 }
}

fn kind(i: usize) -> usize {
    if RELAYS.contains(&i) {
        0
    } else if i == GATE {
        3
    } else if i < GATE {
        4
    } else if LORE.contains(&i) {
        1
    } else {
        2
    }
}

// Follow the first visit to each site, even where a trail doubles back.
fn cycle(order: &[usize], current: usize, forward: bool, landmarks: bool) -> usize {
    let start = order.iter().position(|&i| i == current).unwrap();
    let step = if forward { 1 } else { order.len() - 1 };
    (1..=order.len())
        .map(|n| order[(start + n * step) % order.len()])
        .find(|&i| !landmarks || kind(i) != 4)
        .unwrap()
}

impl Session {
    pub fn chart_keys(
        &mut self,
        g: &mut Game,
        keys: &ButtonInput<KeyCode>,
        window: &Window,
        left: bool,
    ) {
        use KeyCode::*;
        let pos = window.cursor_position();
        let moved = pos != self.pointer && self.selection != 0;
        self.pointer = pos;
        self.selection = 1;
        let hover = pos.and_then(|p| {
            let l = Layout::new(window.size());
            Projection2D::new(&l, g).hit(g, p / l.scale)
        });
        if (left || moved)
            && let Some(i) = hover
        {
            g.survey.chart = i;
        }
        if keys.just_pressed(Backspace) {
            g.survey.marked = None;
            self.show(Screen::Running);
        } else if keys.just_pressed(Enter)
            || keys.just_pressed(NumpadEnter)
            || (left && hover.is_some())
        {
            g.survey.marked = Some(g.survey.chart);
            self.show(Screen::Running);
        } else {
            for (key, forward, landmark) in [
                (ArrowRight, true, true),
                (ArrowLeft, false, true),
                (ArrowDown, true, false),
                (ArrowUp, false, false),
            ] {
                if keys.just_pressed(key) {
                    g.survey.chart = cycle(&g.region().order, g.survey.chart, forward, landmark);
                    break;
                }
            }
        }
    }
}

impl Canvas<'_> {
    fn map_icon(&mut self, key: &str, point: Vec2, scale: f32, color: Color) {
        let p = point - self.art.frames[key].size() * (scale * 0.25);
        self.put(key, p.x, p.y, scale, color);
    }

    fn chart_details(&mut self, g: &Game, x: f32, y: f32, distance: f32) {
        let q = &g.survey;
        let i = q.chart;
        let k = kind(i);
        let done = q.done(i);
        let hue = LEGEND[k];
        let open = q.relays == 31;
        let status = match k {
            0 if done => "m-online",
            1 | 2 if done => "m-claimed",
            3 if open => "m-ready",
            3 => "m-sealed",
            4 if done => "m-visited",
            4 => "m-unknown",
            _ => "m-active",
        };
        let hint = match field::trial(g.wave, i) {
            Some(_) if done => 10,
            Some(Trial::Link) => 0,
            Some(Trial::Ring) => 1,
            Some(Trial::Tower) => 2,
            Some(Trial::Locks) => 3,
            Some(Trial::Circuit) => 4,
            _ => match k {
                1 if done => 11,
                2 if done => 12,
                1 => 5,
                2 => 6,
                3 if open => 8,
                3 => 7,
                _ => 9,
            },
        };
        let title = ["m-relay", "m-log", "m-cache", "m-gate", "m-site"][k];
        self.put("m-card", x, y, 1., WHITE);
        self.stretch("pixel", x, y, 4., 241., hue);
        self.map_icon(&format!("m-sym{k}"), vec2(x + 33., y + 29.), 0.78, hue);
        self.put(title, x + 53., y + 18., 1., hue);
        if k != 3 {
            let n = if k == 4 { i + 1 } else { sector(i) + 1 };
            self.number(
                n as u32,
                2,
                x + 57. + self.art.frames[title].width() * 0.5,
                y + 16.,
                0.33,
                hue,
            );
        }
        self.put(
            status,
            x + 344. - self.art.frames[status].width() * 0.5,
            y + 18.,
            1.,
            SOFT,
        );
        let district = 6 * (g.wave - 1) + sector(i);
        self.put(&format!("m-d{district}"), x + 19., y + 43., 1., WHITE);
        for row in 0..2 {
            let label = format!("m-hint{hint}-{row}");
            if self.art.frames.contains_key(label.as_str()) {
                self.put(&label, x + 21., y + 108. + row as f32 * 26., 1., WHITE);
            }
        }
        let range = distance.round() as u32;
        self.put("m-range", x + 21., y + 190., 1., SOFT);
        self.number(range, 4, x + 94., y + 182., 0.46, WHITE);
        self.put("m-m", x + 174., y + 190., 1., SOFT);
        if q.marked == Some(i) {
            self.put("m-pinpoint", x + 269., y + 188., 0.73, CYAN);
            self.put("m-pin", x + 291., y + 190., 1., CYAN);
        }
    }

    fn chart_legend(&mut self, g: &Game, x: f32, y: f32) {
        const SYMBOLS: [&str; 7] = [
            "m-sym0", "m-sym1", "m-sym2", "m-sym3", "m-you0", "m-sym4", "m-sym5",
        ];
        self.put("m-legend", x, y, 1., SOFT);
        self.stretch("pixel", x + 99., y + 11., 270., 1., STEEL.with_alpha(0.5));
        let progress = [
            g.survey.relays.count_ones(),
            (g.survey.rewards & 0xaaa).count_ones(),
            (g.survey.rewards & 0x555).count_ones(),
        ];
        for (j, &color) in LEGEND.iter().enumerate() {
            let a = y + 52. + j as f32 * 40.;
            self.map_icon(
                SYMBOLS[j],
                vec2(x + 16., a),
                if j == 4 { 0.57 } else { 0.82 },
                color,
            );
            self.put(&format!("m-row{j}"), x + 46., a - 14., 1., WHITE);
            if let Some(&count) = progress.get(j) {
                self.number(count, 1, x + 301., a - 14., 0.37, color);
                self.stretch("pixel", x + 326., a - 7., 1.3, 14., STEEL);
                self.number(if j == 0 { 5 } else { 6 }, 1, x + 340., a - 14., 0.37, SOFT);
            } else if j == 3 {
                let key = if g.survey.relays == 31 {
                    "m-ready"
                } else {
                    "m-sealed"
                };
                self.put(
                    key,
                    x + 357. - self.art.frames[key].width() * 0.5,
                    a - 11.,
                    1.,
                    color,
                );
            }
        }
    }

    pub(super) fn chart(&mut self, l: &Layout, s: &Session, g: &Game) {
        let map = Projection2D::new(l, g);
        let rect = map.rect;
        let x = rect.min.x - 420.;
        let y = l.y;
        let right = rect.max.x;
        let q = &g.survey;
        let w = g.region();
        self.stretch("pixel", 0., 0., l.w, l.h, INK.with_alpha(0.91));
        self.stretch("fade", 0., 0., l.w * 1.19, l.h, WHITE);
        self.put(&format!("m-tag{}", g.wave - 1), x, y + 48., 1., CYAN);
        self.put(&format!("m-ch{}", g.wave - 1), x - 2., y + 76., 1., WHITE);
        let (route, distance) = w.itinerary(g.pos.xz(), q.chart);
        self.chart_details(g, x, y + 161., distance);
        self.chart_legend(g, x, y + 438.);
        self.stretch(
            "m-paper",
            rect.min.x,
            rect.min.y,
            rect.width(),
            rect.height(),
            WHITE,
        );
        self.put(
            if map.north_right {
                "m-north1"
            } else {
                "m-north0"
            },
            right - 82.,
            rect.min.y + 13.,
            0.9,
            SOFT,
        );

        self.stretch("pixel", rect.min.x, y + 63., 44., 3., CYAN);
        self.put("m-line", rect.min.x + 56., y + 53., 1., CYAN);
        self.put("m-charted", right - 241., y + 53., 1., SOFT);
        self.number(q.visited.count_ones(), 2, right - 89., y + 48., 0.4, WHITE);
        self.stretch("pixel", right - 47., y + 54., 1.2, 19., STEEL);
        self.number(48, 2, right - 33., y + 48., 0.4, SOFT);

        let point = |i: usize| map.pixel(w.nodes[i].p);
        let seen = |i: usize| q.visited & (1 << i) != 0;
        for e in &w.edges {
            let a = point(e.a);
            let b = point(e.b);
            let highlighted = route
                .windows(2)
                .any(|ab| ab == [e.a, e.b] || ab == [e.b, e.a]);
            if highlighted {
                self.line(a, b, 10., CYAN.with_alpha(0.115));
                self.line(a, b, 3.4, CYAN);
            } else if seen(e.a) && seen(e.b) {
                self.line(a, b, 2.7, SOFT.with_alpha(0.76));
            } else {
                self.line(a, b, 2.1, STEEL.with_alpha(0.55));
            }
        }
        let first = point(route[0]);
        let from = map.pixel(g.pos.xz());
        if from.distance(first) > 5. {
            self.line(from, first, 3.4, CYAN);
        }
        for i in 0..w.nodes.len() {
            let k = kind(i);
            let pos = point(i);
            if k < 4 {
                let color = LEGEND[k];
                if q.done(i) && k != 3 {
                    self.map_icon("m-done", pos, 0.92, color);
                } else {
                    self.map_icon("m-shine", pos, 0.84, color.with_alpha(0.46));
                    self.map_icon(
                        &format!("m-sym{k}"),
                        pos,
                        if k == 3 { 1.13 } else { 0.92 },
                        color,
                    );
                }
            } else if seen(i) {
                self.map_icon("m-sym5", pos, 1., WHITE);
            } else {
                self.map_icon("m-sym4", pos, 0.94, STEEL);
            }
        }
        if let Some(pin) = q.marked {
            self.map_icon("m-pinpoint", point(pin) - vec2(0., 26.), 0.69, CYAN);
        }
        let player = map.pixel(g.pos.xz());
        let aim = map.orient(vec2(-g.yaw.sin(), -g.yaw.cos()));
        let heading = (aim.x.atan2(-aim.y) * 8. / std::f32::consts::PI).round() as i32;
        self.map_icon("m-shine", player, 0.91, CYAN);
        self.map_icon(
            &format!("m-you{}", heading.rem_euclid(16)),
            player,
            1.,
            CYAN,
        );
        self.map_icon(
            "m-cursor",
            point(q.chart),
            0.99 + 0.046 * (4. * s.since).sin(),
            WHITE,
        );

        if let Some(k) = crate::sim::field::LORE.iter().position(|&n| n == q.chart)
            && q.done(q.chart)
        {
            let label = format!("f-journal{}", 6 * (g.wave - 1) + k);
            self.sign(&label, vec2(l.w * 0.5, y + 754.), 0.91, WHITE);
        }
        self.stretch("pixel", x, y + 791., right - x, 1., STEEL.with_alpha(0.47));
        let spacing = (right - x - 843.) / 4.;
        let mut origin = x;
        for j in 0..5 {
            let key = format!("m-key{j}");
            self.put(
                &key,
                origin,
                y + 816.,
                1.,
                if j == 2 { CYAN } else { WHITE },
            );
            origin += spacing + self.art.frames[key.as_str()].width() * 0.5;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_node_is_selectable_at_common_window_sizes() {
        for chapter in 1..=3 {
            let g = Game::level(chapter);
            for size in [vec2(1024., 768.), vec2(1440., 900.), vec2(3440., 1440.)] {
                let l = Layout::new(size);
                let map = Projection2D::new(&l, &g);
                for (i, n) in g.region().nodes.iter().enumerate() {
                    let center = map.pixel(n.p);
                    assert!(map.rect.contains(center));
                    assert_eq!(map.hit(&g, center), Some(i));
                }
            }
        }
    }

    #[test]
    fn keyboard_cycles_reach_every_landmark_and_site() {
        for chapter in 1..=3 {
            let order = &crate::atlas::world(chapter).order;
            for (landmarks, count) in [(true, 18), (false, 48)] {
                let mut i = GATE;
                let mut seen = 0_u64;
                for _ in 0..count {
                    let next = cycle(order, i, true, landmarks);
                    assert_eq!(cycle(order, next, false, landmarks), i);
                    seen |= 1 << next;
                    i = next;
                }
                assert_eq!(i, GATE);
                assert_eq!(seen.count_ones(), count);
            }
        }
    }

    #[test]
    fn mouse_pin_keyboard_pin_and_auto_route() {
        let mut g = Game::new();
        let mut session = Session::default();
        let mut window = Window::default();
        let l = Layout::new(window.size());
        let map = Projection2D::new(&l, &g);
        let mut keys = ButtonInput::default();
        session.show(Screen::Chart);
        window.set_cursor_position(Some(map.pixel(g.region().nodes[37].p) * l.scale));
        session.chart_keys(&mut g, &keys, &window, true);
        assert_eq!(g.survey.marked, Some(37));
        assert_eq!(session.screen, Screen::Running);
        session.show(Screen::Chart);
        keys.press(KeyCode::ArrowRight);
        session.chart_keys(&mut g, &keys, &window, false);
        keys.reset_all();
        keys.press(KeyCode::Enter);
        session.chart_keys(&mut g, &keys, &window, false);
        assert_eq!(g.survey.marked, Some(5));
        session.show(Screen::Chart);
        keys.reset_all();
        keys.press(KeyCode::Backspace);
        session.chart_keys(&mut g, &keys, &window, false);
        assert_eq!(g.survey.marked, None);
        assert_eq!(session.screen, Screen::Running);
    }
}
