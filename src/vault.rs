//! Persistent rewards live outside the disposable combat simulation.
use super::*;
use crate::sim::{EventFx, neural::Signal};
use bevy::audio::Volume;
use std::path::PathBuf;
pub const COST: [u32; 6] = [3, 3, 3, 6, 5, 9];
pub const CENTER: Vec3 = vec3(0., 2860., 0.);
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Origin {
    #[default]
    Title,
    Paused,
    Between,
    Results,
    Live,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Tab(usize),
    Item(usize),
    Launch,
    Chapter,
    Archive,
    Exit,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Profile {
    pub bits: u32,
    pub upgrades: u16,
    pub reached: usize,
    pub gear: usize,
    pub trials: u8,
    pub cleared: bool,
    pub echoes: u8,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            bits: 3,
            upgrades: 0,
            reached: 1,
            gear: 0,
            trials: 0,
            cleared: false,
            echoes: 0,
        }
    }
}
impl Profile {
    fn parse(text: &str) -> Option<Self> {
        let mut v = text.split_ascii_whitespace();
        if v.next()? != "NF1" {
            return None;
        }
        let p = Self {
            bits: v.next()?.parse().ok()?,
            upgrades: v.next()?.parse().ok()?,
            reached: v.next()?.parse().ok()?,
            gear: v.next()?.parse().ok()?,
            trials: v.next()?.parse().ok()?,
            cleared: v.next()?.parse().ok()?,
            echoes: v.next()?.parse().ok()?,
        };
        (p.bits <= 99999
            && v.next().is_none()
            && p.upgrades < 64
            && (p.upgrades >> 3) & !p.upgrades == 0
            && (1..=3).contains(&p.reached)
            && p.gear < 3
            && p.trials < 8
            && (p.cleared || p.trials == 0)
            && p.echoes < 8)
            .then_some(p)
    }
    fn encode(&self) -> String {
        format!(
            "NF1 {} {} {} {} {} {} {}\n",
            self.bits,
            self.upgrades,
            self.reached,
            self.gear,
            self.trials,
            self.cleared,
            self.echoes
        )
    }
    pub fn owned(&self, i: usize) -> bool {
        self.upgrades & (1 << i) != 0
    }
    pub fn locked(&self, i: usize) -> bool {
        i >= 3 && !self.owned(i - 3)
    }
    fn buy(&mut self, i: usize) -> bool {
        if i >= COST.len() || self.owned(i) || self.locked(i) || self.bits < COST[i] {
            return false;
        }
        self.bits -= COST[i];
        self.upgrades |= 1 << i;
        true
    }
}
#[derive(Default)]
pub struct Vault {
    pub origin: Origin,
    pub data: Profile,
    file: Option<PathBuf>,
    pub page: usize,
    pub item: usize,
    pub chapter: usize,
    pub serial: u32,
    pub echo: Option<usize>,
    pub feedback: Option<(&'static str, f32)>,
    pub earned: u32,
    pub failed: bool,
}
impl Vault {
    pub fn load(capture: bool) -> Self {
        let file = if capture {
            None
        } else {
            std::env::var_os("HOME").map(PathBuf::from).map(|h| {
                h.join(if cfg!(target_os = "macos") {
                    "Library/Application Support/Neuro Fuse"
                } else {
                    ".local/share/neuro-fuse"
                })
                .join("vault.v1")
            })
        };
        let data = file
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| Profile::parse(&s))
            .unwrap_or_default();
        Self {
            file,
            data,
            chapter: 1,
            ..default()
        }
    }
    fn save(&mut self) {
        if let Some(file) = &self.file {
            let write = || -> std::io::Result<()> {
                if let Some(folder) = file.parent() {
                    std::fs::create_dir_all(folder)?;
                }
                let tmp = file.with_extension("saving");
                std::fs::write(&tmp, self.data.encode())?;
                std::fs::rename(tmp, file)
            };
            self.failed = write().is_err();
        }
    }
    pub fn safe_to_choose(&self) -> bool {
        matches!(self.origin, Origin::Title | Origin::Results)
    }
    pub fn live(&self) -> bool {
        matches!(self.origin, Origin::Live | Origin::Paused)
    }
    pub fn items(&self) -> usize {
        if self.page == 0 { 6 } else { 3 }
    }
    pub fn apply(&self, g: &mut Game, fresh: bool) {
        let previous = g.max_hp();
        g.neural.upgrades = self.data.upgrades;
        g.neural.gear = self.data.gear;
        g.neural.trials = self.data.trials;
        if fresh {
            g.hp = g.max_hp();
            if self.data.trials & 4 != 0 {
                g.neural.active = true;
                g.neural.blend = 1.;
            }
        } else if g.hp > 0 {
            g.hp += g.max_hp() - previous;
        }
    }
    fn inform(&mut self, msg: &'static str, success: bool) {
        self.feedback = Some((msg, 2.));
        if success {
            self.serial = self.serial.wrapping_add(1);
            self.save();
        }
    }
    fn select(&mut self, i: usize, g: &mut Game) {
        self.item = i;
        match self.page {
            0 => {
                if self.data.owned(i) {
                    self.inform("v-installed", false);
                } else if self.data.locked(i) {
                    self.inform("v-need", false);
                } else if self.data.buy(i) {
                    if self.live() {
                        self.apply(g, false);
                    }
                    self.inform("v-purchased", true);
                } else {
                    self.inform("v-funds", false);
                }
            }
            1 => {
                if self.live() && g.neural.active {
                    self.inform("v-noSwap", false);
                    return;
                }
                self.data.gear = i;
                if self.live() {
                    self.apply(g, false);
                }
                self.inform("v-equipped", true);
            }
            2 => {
                if self.data.echoes & (1 << i) == 0 {
                    self.inform("v-notFound", false);
                } else {
                    self.echo = Some(i);
                    self.feedback = None;
                    self.serial = self.serial.wrapping_add(1);
                }
            }
            _ => {
                if !self.data.cleared {
                    self.inform("v-winFirst", false);
                } else if !self.safe_to_choose() {
                    self.inform("v-trialLock", false);
                } else {
                    self.data.trials ^= 1 << i;
                    self.inform(
                        if self.data.trials & (1 << i) != 0 {
                            "v-enabled"
                        } else {
                            "v-disabled"
                        },
                        true,
                    );
                }
            }
        }
    }
    fn award(&mut self, base: u32) {
        let bits = base + base * self.data.trials.count_ones();
        self.earned = self.earned.saturating_add(bits);
        self.data.bits = self.data.bits.saturating_add(bits).min(99999);
    }
}
impl Session {
    pub fn bank(&mut self, g: &mut Game) {
        let old = self.vault.data;
        let v = &mut self.vault;
        let multiplier = if g.neural.active { 2 } else { 1 };
        for event in &g.events {
            match event {
                EventFx::Kill(..) => v.award(multiplier),
                EventFx::Field(sim::field::Notice::Relay | sim::field::Notice::Log(_)) => {
                    v.award(3 * multiplier)
                }
                EventFx::Field(sim::field::Notice::Cache) => v.award(2 * multiplier),
                EventFx::Map(map::Action::Switch(_)) | EventFx::Shard(_) => v.award(2 * multiplier),
                EventFx::Neural(Signal::Parry) => v.award(multiplier),
                EventFx::Won => {
                    v.data.cleared = true;
                    v.data.reached = 3;
                    v.award(6 * multiplier);
                }
                _ => {}
            }
        }
        if g.status == Status::Cleared && self.clear_time == 0. {
            v.data.reached = v.data.reached.max((g.wave + 1).min(3));
            v.award(4 * multiplier);
        }
        if g.status == Status::Playing
            && g.neural.active
            && !g.outside()
            && !g.traversal.taken
            && g.pos.distance(g.cache()) < 2.0
        {
            g.traversal.taken = true;
            v.award(5);
            v.data.echoes |= 1 << (g.wave - 1);
            v.echo = Some(g.wave - 1);
            v.serial = v.serial.wrapping_add(1);
            self.since = 0.;
            self.screen = Screen::Echo;
        }
        if v.data != old {
            v.save();
        }
    }
    pub fn open_vault(&mut self, origin: Origin, chapter: usize) {
        self.vault.origin = origin;
        self.vault.page = 0;
        self.vault.item = 0;
        self.vault.chapter = chapter;
        self.vault.echo = None;
        self.vault.feedback = None;
        self.show(Screen::Vault);
    }
    pub fn leave_vault(&mut self, g: &mut Game, launch: bool) {
        self.vault.echo = None;
        match self.vault.origin {
            Origin::Between => self.enter(g, self.vault.chapter),
            Origin::Live | Origin::Paused => {
                self.vault.apply(g, false);
                self.show(if !launch && self.vault.origin == Origin::Paused {
                    Screen::Pause
                } else if g.status == Status::Won {
                    Screen::Search
                } else {
                    Screen::Running
                });
            }
            Origin::Title | Origin::Results if launch => {
                let n = self.vault.chapter;
                if self.vault.origin == Origin::Title || n != g.wave || g.status == Status::Won {
                    self.checkpoint = (0, 0);
                    self.gift = sim::mission::Gift::None;
                    self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
                }
                self.enter(g, n);
            }
            Origin::Title => self.show(Screen::Title),
            Origin::Results => self.show(Screen::Over),
        }
    }
    pub fn manage(
        &mut self,
        g: &mut Game,
        keys: &ButtonInput<KeyCode>,
        window: &Window,
        left: bool,
        dt: f32,
    ) {
        use KeyCode::*;
        if self.vault.live() && !window.focused {
            self.vault.echo = None;
            self.show(Screen::Pause);
            return;
        }
        if let Some((_, t)) = &mut self.vault.feedback {
            *t -= dt;
            if *t <= 0. {
                self.vault.feedback = None;
            }
        }
        if self.vault.echo.is_some() && self.since > 6.7 {
            self.vault.echo = None;
        }
        let mut action = None;
        let pos = window.cursor_position();
        let over = pos.and_then(|p| ui::vault_hit(window.size(), p, &self.vault));
        if pos != self.pointer {
            self.pointer = pos;
            if let Some(Target::Item(i)) = over {
                self.vault.item = i;
            }
        }
        if left {
            action = over;
        }
        if keys.any_just_pressed([Escape, KeyV]) {
            action = Some(Target::Exit);
        }
        if keys.just_pressed(Space) {
            action = Some(Target::Launch);
        }
        if keys.just_pressed(Tab) {
            action = Some(Target::Archive);
        }
        if keys.just_pressed(KeyZ) {
            action = Some(Target::Chapter);
        }
        for (i, k) in [Digit1, Digit2, Digit3, Digit4].into_iter().enumerate() {
            if keys.just_pressed(k) {
                action = Some(Target::Tab(i));
            }
        }
        let total = self.vault.items();
        let v = &mut self.vault;
        if keys.any_just_pressed([ArrowLeft, KeyA]) {
            v.item = (v.item + total - 1) % total;
            v.feedback = None;
        }
        if keys.any_just_pressed([ArrowRight, KeyD]) {
            v.item = (v.item + 1) % total;
            v.feedback = None;
        }
        if keys.any_just_pressed([ArrowDown, ArrowUp, KeyW, KeyS]) {
            v.item = if total == 6 {
                (v.item + 3) % 6
            } else if keys.any_just_pressed([ArrowUp, KeyW]) {
                (v.item + 2) % 3
            } else {
                (v.item + 1) % 3
            };
            v.feedback = None;
        }
        if keys.just_pressed(Enter) {
            action = Some(Target::Item(v.item));
        }
        match action {
            Some(Target::Exit) => self.leave_vault(g, false),
            Some(Target::Launch) => self.leave_vault(g, true),
            Some(Target::Archive) => {
                self.vault.echo = None;
                self.review(None);
            }
            Some(Target::Chapter) if v.safe_to_choose() => {
                v.chapter = v.chapter % v.data.reached + 1;
                v.feedback = None;
            }
            Some(Target::Tab(i)) => {
                v.page = i;
                v.item = if i == 1 { v.data.gear } else { 0 };
                v.feedback = None;
                v.echo = None;
            }
            Some(Target::Item(i)) => {
                v.select(i, g);
                if v.echo.is_some() {
                    self.since = 0.;
                }
            }
            _ => {}
        }
    }
}

#[derive(Component)]
pub struct Sanctuary;
#[derive(Resource)]
pub struct VaultSound {
    air: Handle<AudioSource>,
    node: Handle<AudioSource>,
    echoes: [Handle<AudioSource>; 3],
}
#[derive(Component)]
pub struct Voice;
#[derive(Component)]
pub struct VaultMusic;
#[derive(Default)]
pub struct State {
    serial: u32,
    echo: Option<usize>,
    playing: bool,
}
pub fn setup(mut commands: Commands, server: Res<AssetServer>) {
    commands.spawn((
        Sanctuary,
        WorldAssetRoot(server.load(GltfAssetLabel::Scene(0).from_asset("sanctum.glb"))),
        Transform::from_translation(CENTER),
        Visibility::Hidden,
    ));
    commands.insert_resource(VaultSound {
        air: server.load("audio/vault.wav"),
        node: server.load("audio/node.wav"),
        echoes: std::array::from_fn(|i| server.load(format!("audio/lost{i}.wav"))),
    });
    for (p, color, power) in [
        (vec3(1.84, 4.2, 1.4), vec3(0.68, 0.21, 1.), 4600.),
        (vec3(-2., 3.9, 1.53), vec3(0.13, 0.84, 1.), 4060.),
        (vec3(0.46, 1.4, 0.64), vec3(0.67, 0.13, 0.89), 1660.),
    ] {
        commands.spawn((
            PointLight {
                color: Color::srgb(color.x, color.y, color.z),
                intensity: power,
                range: 7.,
                radius: 1.0,
                ..default()
            },
            Transform::from_translation(CENTER + p),
        ));
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Scene, audio and UI state are independent Bevy queries"
)]
pub fn update(
    mut commands: Commands,
    s: Res<Session>,
    clock: Res<Time>,
    bank: Res<VaultSound>,
    root: Single<(Entity, &mut Visibility), With<Sanctuary>>,
    children: Query<&Children>,
    mut nodes: Query<(&Name, &mut Transform)>,
    voices: Query<Entity, With<Voice>>,
    mut music: Query<(Entity, Option<&mut AudioSink>), With<VaultMusic>>,
    mut state: Local<State>,
) {
    let vault = s.screen == Screen::Vault;
    let visible = vault || s.screen == Screen::Echo;
    let (id, mut visibility) = root.into_inner();
    *visibility = if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if !visible || s.muted || s.capture {
        for (entity, _) in &mut music {
            commands.entity(entity).despawn();
        }
        for entity in &voices {
            commands.entity(entity).despawn();
        }
        state.playing = false;
    } else {
        let volume = Volume::Linear(
            if s.vault.echo.is_some() { 0.12 } else { 0.30 } * s.music_level as f32 / 8.,
        );
        if music.is_empty() {
            commands.spawn((
                VaultMusic,
                AudioPlayer::new(bank.air.clone()),
                PlaybackSettings::LOOP.with_volume(volume),
            ));
        }
        for (_, sink) in &mut music {
            if let Some(mut sink) = sink {
                sink.set_volume(volume);
            }
        }
        if !state.playing || state.serial != s.vault.serial || state.echo != s.vault.echo {
            for entity in &voices {
                commands.entity(entity).despawn();
            }
            if let Some(n) = s.vault.echo {
                commands.spawn((
                    Voice,
                    AudioPlayer::new(bank.echoes[n].clone()),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.68)),
                ));
            } else if state.playing && state.serial != s.vault.serial {
                commands.spawn((
                    Voice,
                    AudioPlayer::new(bank.node.clone()),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.42)),
                ));
            }
            *state = State {
                playing: true,
                serial: s.vault.serial,
                echo: s.vault.echo,
            };
        }
    }
    if !visible {
        return;
    }
    let t = clock.elapsed_secs();
    for child in children.iter_descendants(id) {
        let Ok((name, mut tr)) = nodes.get_mut(child) else {
            continue;
        };
        match name.as_str() {
            "Synapse" => {
                tr.translation.y = 2.8 + 0.068 * (t * 1.42).sin();
                tr.rotation = Quat::from_rotation_y(0.11 + 0.35 * (t * 0.44).sin());
            }
            "GyroOuter" => tr.rotation = Quat::from_rotation_z(t * 0.32),
            "GyroInner" => tr.rotation = Quat::from_rotation_y(-t * 0.54),
            "OrbitShards" => tr.rotation = Quat::from_rotation_y(t * 0.28),
            _ => {}
        }
    }
}
pub fn camera(s: &Session, tf: &mut Transform, proj: &mut Projection) {
    let t = s.since;
    let close = s.screen == Screen::Echo;
    let x = if close {
        0.37 * (t * 0.68).sin()
    } else {
        -3.25
    };
    let p = vec3(
        x,
        2.16,
        if close {
            6.3 - 0.34 * t.min(6.)
        } else {
            7.55 + 0.48 * (-2.25 * t).exp()
        },
    );
    *tf = Transform::from_translation(CENTER + p).looking_at(
        CENTER + vec3(x, if close { 2.81 } else { 2.43 }, 0.),
        Vec3::Y,
    );
    if let Projection::Perspective(lens) = proj {
        lens.fov = 45f32.to_radians();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn purchases_persist_and_obey_prerequisites() {
        let dir = std::env::temp_dir().join(format!("neuro-vault-test-{}", std::process::id()));
        let file = dir.join("vault.v1");
        let mut v = Vault {
            file: Some(file.clone()),
            origin: Origin::Live,
            ..default()
        };
        let mut g = Game::new();
        g.hp = 39;
        v.select(3, &mut g);
        assert_eq!(v.data, Profile::default());
        v.select(0, &mut g);
        assert_eq!((g.hp, g.max_hp(), v.data.bits), (59, 120, 0));
        v.select(0, &mut g);
        v.select(1, &mut g);
        assert_eq!((g.hp, g.max_hp(), v.data.bits), (59, 120, 0));
        v.award(6);
        v.select(3, &mut g);
        assert_eq!(v.data.upgrades, 9);
        assert_eq!(v.data.bits, 0);
        let reopened = Profile::parse(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(reopened, v.data);
        assert!(!file.with_extension("saving").exists());
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
        for bad in [
            "NF1 8 8 2 1 0 false 0",
            "NF1 3 7 0 0 0 false 0",
            "NF1 8 7 2 1 6 false 0",
            "NF1 3 0 1 8 0 false 0",
            "NF1 1",
        ] {
            assert_eq!(Profile::parse(bad), None);
        }
    }

    #[test]
    fn cache_rewards_require_collapse_and_stop_the_game() {
        for i in 1..=3 {
            let mut session = Session::default();
            let mut game = Game::level(i);
            session.show(Screen::Running);
            game.pos = game.cache();
            session.bank(&mut game);
            assert_eq!(session.screen, Screen::Running);
            assert_eq!(session.vault.data.bits, 3);
            game.neural.active = true;
            session.bank(&mut game);
            assert_eq!(session.screen, Screen::Echo);
            assert_eq!(session.vault.echo, Some(i - 1));
            assert_eq!(session.vault.data.echoes, 1 << (i - 1));
            assert_eq!(session.vault.data.bits, 8);
            session.show(Screen::Running);
            session.bank(&mut game);
            assert_eq!(
                (session.screen, session.vault.data.bits),
                (Screen::Running, 8)
            );
        }
    }
    #[test]
    fn collapse_parry_and_clear_pay_once_and_vault_retries_keep_the_seed() {
        let mut s = Session::default();
        let mut g = Game::new();
        s.enter(&mut g, 1);
        let original = g.circuit.variant;
        g.status = Status::Lost;
        s.open_vault(Origin::Results, 1);
        s.leave_vault(&mut g, true);
        assert_eq!(original, g.circuit.variant);
        assert_ne!(original, 0);
        s.show(Screen::Running);
        g.neural.active = true;
        g.events = vec![EventFx::Neural(Signal::Parry)];
        g.status = Status::Cleared;
        for _ in 0..9 {
            s.bank(&mut g);
            s.result(&mut g, 0.1);
            g.events.clear();
        }
        assert_eq!(s.screen, Screen::Vault);
        assert_eq!((s.vault.data.bits, s.vault.data.reached), (13, 2));
        s.leave_vault(&mut g, true);
        assert_eq!((s.screen, g.wave), (Screen::Film, 2));
        assert_eq!(s.vault.earned, 0);
    }
    #[test]
    fn trials_unlock_after_victory_and_cant_be_enabled_during_combat() {
        let mut s = Session::default();
        let mut g = Game::level(3);
        s.open_vault(Origin::Title, 1);
        s.vault.page = 3;
        s.vault.select(2, &mut g);
        assert_eq!(s.vault.data.trials, 0);
        g.events = vec![EventFx::Won];
        s.bank(&mut g);
        s.open_vault(Origin::Live, 3);
        s.vault.page = 3;
        s.vault.select(2, &mut g);
        assert_eq!(s.vault.data.trials, 0);
        s.open_vault(Origin::Results, 1);
        s.vault.page = 3;
        s.vault.select(0, &mut g);
        s.vault.select(2, &mut g);
        s.leave_vault(&mut g, true);
        assert!(g.neural.active);
        assert_eq!(g.neural.trials, 5);
        g.events = vec![EventFx::Kill(6, Vec3::ZERO)];
        s.bank(&mut g);
        assert_eq!(s.vault.earned, 6);
        s.open_vault(Origin::Live, 1);
        s.vault.page = 1;
        s.vault.select(1, &mut g);
        assert_eq!(g.neural.gear, 0);
        assert_eq!(s.vault.data.gear, 0);
    }

    #[test]
    fn activated_gate_and_pad_take_priority_over_grappling() {
        for portal in [true, false] {
            let mut game = Game::new();
            game.circuit.open[0] = true;
            let p = if portal {
                map::GATES[0]
            } else {
                game.circuit.pads()[0]
            };
            game.pos = vec3(p.x, 1.65, p.y);
            let landing = sim::traversal::landings(1)[0];
            let d = sim::traversal::anchor(landing) - game.pos;
            game.yaw = (-d.x).atan2(-d.z);
            game.pitch = d.y.atan2(d.xz().length());
            assert!(game.grapple_target().is_some());
            game.step(
                InputFrame {
                    grapple: true,
                    ..default()
                },
                1. / 60.,
            );
            assert!(game.traversal.hook.is_none());
            if portal {
                assert!(game.pos.x < -27.)
            } else {
                assert!(game.pos.y > 1.65)
            }
        }
    }
}
