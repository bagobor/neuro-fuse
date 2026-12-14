//! Recovered objects, replayable testimony and the last call from Ada.
use super::*;
use std::path::PathBuf;
pub mod film;
pub mod scene;
pub const RELICS: [&str; 6] = [
    "shell", "ticket", "bracelet", "waiver", "recorder", "intercom",
];
pub const DURATION: f32 = 9.5;
pub const REPLY_AT: f32 = cinema::duration(5);
pub const SHORE_END: f32 = cinema::duration(6);
const ALL: u8 = 0b111111;
const FOUND: [Vec2; 6] = [
    vec2(1.76, 7.6),
    vec2(-31.4, 2.4),
    vec2(-10.8, 8.6),
    vec2(4.1, -10.4),
    vec2(-7.6, 6.3),
    vec2(8.1, -5.5),
];
const SECOND_CHANCE: [Vec2; 6] = [
    vec2(-5., 5.),
    vec2(5., 5.),
    vec2(-8., 0.),
    vec2(8., 0.),
    vec2(-4., -5.),
    vec2(4., -5.),
];

#[derive(Default)]
pub struct Archive {
    mask: u8,
    file: Option<PathBuf>,
    pub selected: usize,
    pub back: Screen,
    pub serial: u32,
    pub fresh: bool,
    pub taps: u8,
    pub last_tap: f32,
    pub restored: bool,
    pub turn: f32,
    pub save_failed: bool,
}
impl Archive {
    pub fn load(capture: bool) -> Self {
        if capture {
            return Self::default();
        }
        let Some(home) = std::env::var_os("HOME") else {
            return Self::default();
        };
        let file = PathBuf::from(home)
            .join(if cfg!(target_os = "macos") {
                "Library/Application Support/Neuro Fuse"
            } else {
                ".local/share/neuro-fuse"
            })
            .join("fragments.v1");
        Self::open(file)
    }
    fn open(file: PathBuf) -> Self {
        let mask = std::fs::read(&file)
            .ok()
            .and_then(|d| d.first().copied())
            .unwrap_or(0)
            & ALL;
        Self {
            mask,
            file: Some(file),
            ..default()
        }
    }
    pub fn has(&self, index: usize) -> bool {
        self.mask & (1 << index) != 0
    }
    pub fn complete(&self) -> bool {
        self.mask == ALL
    }
    pub fn count(&self) -> u32 {
        self.mask.count_ones()
    }
    pub fn recover(&mut self, index: usize) {
        self.mask |= 1 << index;
        self.selected = index;
        if let Some(file) = &self.file {
            let save = || -> std::io::Result<()> {
                if let Some(dir) = file.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                let tmp = file.with_extension("part");
                std::fs::write(&tmp, [self.mask])?;
                std::fs::rename(tmp, file)?;
                Ok(())
            };
            self.save_failed = save().is_err();
        }
    }
    pub fn location(&self, g: &Game, i: usize) -> Option<Vec3> {
        if g.drill.is_some() {
            return None;
        }
        if self.has(i) {
            return None;
        }
        let p = if g.status == Status::Won {
            SECOND_CHANCE[i]
        } else if g.wave == i / 2 + 1 {
            if g.outside() {
                g.region().nodes[if i.is_multiple_of(2) { 7 } else { 41 }].p + vec2(-3.8, 2.4)
            } else {
                FOUND[i]
            }
        } else {
            return None;
        };
        Some(vec3(p.x, 1.42, p.y))
    }
    pub fn nearby(&self, g: &Game) -> Option<usize> {
        (0..6).find(|&i| {
            self.location(g, i)
                .is_some_and(|p| p.distance(g.pos) < 2.52)
        })
    }
    pub fn line(&self, t: f32) -> Option<usize> {
        (self.has(self.selected) && (0.28..DURATION).contains(&t))
            .then_some(self.selected * 2 + usize::from(t >= 4.86))
    }
}
impl Session {
    pub fn explore(&self) -> bool {
        matches!(self.screen, Screen::Running | Screen::Search)
    }
    pub fn review(&mut self, recovered: Option<usize>) {
        self.arc.back = self.screen;
        self.arc.fresh = recovered.is_some();
        if let Some(index) = recovered {
            self.arc.recover(index);
            self.start_flashback(false);
            return;
        } else if !self.arc.has(self.arc.selected) && self.arc.count() > 0 {
            self.arc.selected = (0..6).find(|&i| self.arc.has(i)).unwrap_or(0);
        }
        self.select_memory(self.arc.selected);
    }
    pub fn start_flashback(&mut self, replay: bool) {
        if !self.arc.has(self.arc.selected) {
            return;
        }
        self.flash = film::Playback {
            replay,
            ..default()
        };
        self.show(Screen::Flashback);
    }
    pub fn end_flashback(&mut self, game: &mut Game, focused: bool) {
        if self.flash.replay {
            self.show(Screen::Memory);
            self.since = DURATION;
        } else {
            self.close_memory(game, focused);
        }
        self.flash = film::Playback::default();
    }
    pub fn select_memory(&mut self, i: usize) {
        self.arc.selected = i;
        self.arc.turn = 0.;
        self.arc.serial = self.arc.serial.wrapping_add(1);
        self.show(Screen::Memory);
    }
    pub fn finish_story(&mut self) {
        self.arc.taps = 0;
        self.arc.last_tap = -1.;
        self.show(if self.arc.complete() {
            Screen::Reply
        } else {
            Screen::Film
        });
    }
    pub fn reply(&mut self) {
        if self.since < REPLY_AT || self.since - self.arc.last_tap < 0.13 {
            return;
        }
        self.arc.taps += 1;
        self.arc.last_tap = self.since;
        if self.arc.taps == 3 {
            self.arc.restored = true;
            self.show(Screen::Shore);
        }
    }
    pub fn close_memory(&mut self, game: &mut Game, focused: bool) {
        let dest = self.arc.back;
        if dest == Screen::Running && self.arc.fresh {
            game.immunity = game.immunity.max(0.85);
        }
        if !focused && dest == Screen::Running {
            self.show(Screen::Pause);
        } else {
            self.show(dest);
        }
    }
    pub fn archive_keys(
        &mut self,
        game: &mut Game,
        input: &ButtonInput<KeyCode>,
        window: &Window,
        click: bool,
        dt: f32,
    ) {
        use KeyCode::*;
        let mut next = None;
        if input.any_just_pressed([Escape, Tab, Space]) {
            self.close_memory(game, window.focused);
            return;
        }
        if input.any_just_pressed([ArrowRight, KeyD]) {
            next = Some((self.arc.selected + 1) % 6);
        }
        if input.any_just_pressed([ArrowLeft, KeyA]) {
            next = Some((self.arc.selected + 5) % 6);
        }
        for (i, key) in [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6]
            .into_iter()
            .enumerate()
        {
            if input.just_pressed(key) {
                next = Some(i);
            }
        }
        if input.just_pressed(Enter) {
            self.start_flashback(true);
            return;
        }
        if click && let Some(pos) = window.cursor_position() {
            if ui::film_replay(window.size(), pos) {
                self.start_flashback(true);
                return;
            }
            if let Some(i) = ui::memory_hover(window.size(), pos) {
                next = Some(i);
            } else if ui::memory_close(window.size(), pos) {
                self.close_memory(game, window.focused);
                return;
            }
        }
        if let Some(i) = next {
            self.select_memory(i);
        }
        self.arc.turn +=
            (input.pressed(KeyE) as i32 - input.pressed(KeyQ) as i32) as f32 * dt * 1.63;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_at(screen: Screen, game: Game) -> App {
        let mut app = App::new();
        app.world_mut()
            .spawn((Window::default(), CursorOptions::default()));
        let mut t: Time = Time::default();
        t.advance_by(std::time::Duration::from_secs_f32(1. / 60.));
        app.insert_resource(t)
            .insert_resource(Session {
                screen,
                ..default()
            })
            .insert_resource(game)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .add_systems(Update, controls);
        app
    }
    fn key(app: &mut App, key: KeyCode, expect: Screen) {
        let mut input = ButtonInput::<KeyCode>::default();
        input.press(key);
        app.insert_resource(input);
        app.update();
        assert_eq!(app.world().resource::<Session>().screen, expect);
    }

    #[test]
    fn unlocks_survive_reopening_and_retry() {
        let dir = std::env::temp_dir().join(format!(
            "neuro-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let file = dir.join("fragments.v1");
        let mut arc = Archive::open(file.clone());
        assert_eq!(arc.count(), 0);
        for i in [5, 2, 0, 2] {
            arc.recover(i);
        }
        assert!(!arc.save_failed);
        assert_eq!(std::fs::metadata(&file).unwrap().len(), 1);
        let mut session = Session {
            arc: Archive::open(file.clone()),
            ..default()
        };
        let mut g = Game::level(2);
        session.enter(&mut g, 2);
        assert_eq!(session.arc.count(), 3);
        assert!(session.arc.has(5) && session.arc.has(2) && session.arc.has(0));
        assert!(session.arc.location(&g, 2).is_none());
        assert!(session.arc.location(&g, 3).is_some());
        assert_eq!(Archive::load(true).count(), 0);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn pickups_pause_combat_and_locked_slots_do_not_reveal_dialogue() {
        use KeyCode::*;
        let mut g = Game::new();
        g.pos = Archive::default().location(&g, 0).unwrap();
        let mut app = app_at(Screen::Running, g);
        key(&mut app, KeyR, Screen::Flashback);
        assert_eq!(app.world().resource::<Session>().arc.count(), 1);
        key(&mut app, KeyP, Screen::Flashback);
        let at = app.world().resource::<Session>().since;
        key(&mut app, KeyW, Screen::Flashback);
        assert_eq!(app.world().resource::<Session>().since, at);
        key(&mut app, KeyP, Screen::Flashback);
        key(&mut app, Escape, Screen::Running);
        key(&mut app, Tab, Screen::Memory);
        key(&mut app, ArrowRight, Screen::Memory);
        assert_eq!(app.world().resource::<Session>().arc.line(2.), None);
        assert_eq!(app.world().resource::<Game>().time, 0.);
        key(&mut app, Digit1, Screen::Memory);
        let arc = &app.world().resource::<Session>().arc;
        assert_eq!(arc.line(1.), Some(0));
        assert_eq!(arc.line(6.), Some(1));
        key(&mut app, Enter, Screen::Flashback);
        key(&mut app, Space, Screen::Memory);
        key(&mut app, Escape, Screen::Running);
        assert!(app.world().resource::<Game>().immunity > 0.);
        key(&mut app, KeyR, Screen::Running);
        key(&mut app, Tab, Screen::Memory);
        key(&mut app, Tab, Screen::Running);
    }

    #[test]
    fn partial_call_can_return_for_missing_fragments_and_answer_once() {
        use KeyCode::*;
        let mut g = Game::level(3);
        g.status = Status::Won;
        g.enemies.clear();
        let mut app = app_at(Screen::Search, g);
        key(&mut app, Enter, Screen::Film);
        key(&mut app, Space, Screen::Over);
        app.world_mut().resource_mut::<Session>().since = 1.;
        key(&mut app, ArrowUp, Screen::Over);
        key(&mut app, Enter, Screen::Search);
        for spot in SECOND_CHANCE {
            app.world_mut().resource_mut::<Game>().pos = vec3(spot.x, 1.65, spot.y);
            key(&mut app, KeyR, Screen::Flashback);
            key(&mut app, Space, Screen::Search);
        }
        key(&mut app, Enter, Screen::Reply);
        key(&mut app, Space, Screen::Reply);
        assert_eq!(app.world().resource::<Session>().arc.taps, 0);
        for n in 0..3 {
            app.world_mut().resource_mut::<Session>().since = REPLY_AT + 0.1 + n as f32 * 0.42;
            key(
                &mut app,
                Space,
                if n < 2 { Screen::Reply } else { Screen::Shore },
            );
        }
        assert!(app.world().resource::<Session>().arc.restored);
        app.world_mut().resource_mut::<Session>().since = SHORE_END;
        key(&mut app, KeyW, Screen::Over);
    }

    #[test]
    fn every_recovery_freezes_the_encounter_until_the_movie_ends() {
        use KeyCode::*;
        for index in 0..6 {
            let mut game = Game::level(index / 2 + 1);
            game.pos = Archive::default().location(&game, index).unwrap();
            let state = (
                game.pos,
                game.hp,
                game.time,
                game.enemies[0].pos,
                game.dash,
                game.shatter,
            );
            let mut app = app_at(Screen::Running, game);
            key(&mut app, KeyR, Screen::Flashback);
            assert_eq!(app.world().resource::<Session>().arc.selected, index);
            for _ in 0..2338 {
                key(&mut app, ShiftLeft, Screen::Flashback);
            }
            let g = app.world().resource::<Game>();
            assert_eq!(
                (g.pos, g.hp, g.time, g.enemies[0].pos, g.dash, g.shatter),
                state
            );
            assert_eq!(g.kills, 0);
            let mut count = 2338;
            while app.world().resource::<Session>().screen == Screen::Flashback && count < 2343 {
                app.update();
                count += 1;
            }
            assert!((2340..=2341).contains(&count));
            assert_eq!(app.world().resource::<Session>().screen, Screen::Running);
            let g = app.world().resource::<Game>();
            assert_eq!(g.time, state.2);
            assert!(g.immunity >= 0.85);
        }
    }

    #[test]
    fn six_objects_are_accessible_in_their_chapters() {
        let arc = Archive::default();
        for chapter in 1..=3 {
            let g = Game::level(chapter);
            let locations: Vec<_> = (0..6).filter_map(|i| arc.location(&g, i)).collect();
            assert_eq!(locations.len(), 2);
            for item in locations {
                let mut p = item;
                g.circuit.layout().constrain(&mut p, 0.4);
                assert_eq!(p, item);
                assert!(sim::pillars(chapter).iter().all(|&(x, z)| {
                    (item.xz() - vec2(x, z)).abs().max_element() > sim::RADIUS + 0.4
                }));
                assert!(g.circuit.keys().iter().all(|v| v.distance(item.xz()) > 5.1));
            }
        }
    }
}
