mod arena;
mod atlas;
mod cinema;
mod collapse;
mod journey;
mod map;
mod music;
mod sfx;
mod sim;
mod story;
mod ui;
mod vault;
mod view;

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::{CursorGrabMode, CursorOptions, MonitorSelection, WindowMode, WindowResolution},
};
use sim::{Game, InputFrame, Status};

#[derive(PartialEq, Eq, Default, Clone, Copy, Debug)]
enum Screen {
    #[default]
    Title,
    Chart,
    Vault,
    Echo,
    Film,
    Running,
    Search,
    Memory,
    Flashback,
    Reply,
    Shore,
    Pause,
    Controls,
    Over,
}
#[derive(Resource, Default)]
struct Session {
    screen: Screen,
    back: Screen,
    selection: usize,
    pointer: Option<Vec2>,
    muted: bool,
    scenic: bool,
    slow: bool,
    music_level: u8,
    music_notice: f32,
    sensitivity: f32,
    since: f32,
    capture: bool,
    checkpoint: (u32, u32),
    generation: u32,
    clear_time: f32,
    seed: u32,
    gift: sim::mission::Gift,
    arc: story::Archive,
    flash: story::film::Playback,
    vault: vault::Vault,
}
impl Session {
    fn show(&mut self, screen: Screen) {
        if matches!(self.screen, Screen::Film | Screen::Reply | Screen::Shore) {
            self.flash = default();
        }
        self.screen = screen;
        self.since = 0.;
        self.selection = 0;
    }
    fn enter(&mut self, game: &mut Game, n: usize) {
        let retry = game.status == Status::Lost
            && game.wave == n
            && (self.screen == Screen::Over
                || (self.screen == Screen::Vault && self.vault.origin == vault::Origin::Results));
        let respawn = (retry && game.outside()).then_some((game.survey, game.score, game.kills));
        if n == 1 && !retry {
            self.checkpoint = (0, 0);
            self.gift = sim::mission::Gift::None;
            if !self.capture {
                let seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .subsec_nanos();
                self.seed = (seed.rotate_left(11) ^ seed)
                    .wrapping_mul(0x9e3779b9)
                    .max(1);
            }
        }
        self.scenic = false;
        self.arc.restored = false;
        self.arc.taps = 0;
        self.generation += 1;
        self.clear_time = 0.;
        *game = Game::level(n);
        (game.score, game.kills) = self.checkpoint;
        game.configure(self.seed, self.gift);
        self.vault.earned = 0;
        self.vault.apply(game, true);
        if n == 2 {
            game.pos.x = -9.;
        }
        if let Some((survey, score, kills)) = respawn {
            game.depart(Some(survey));
            game.score = score;
            game.kills = kills;
        }
        self.show(if retry { Screen::Running } else { Screen::Film });
    }
    fn result(&mut self, game: &mut Game, dt: f32) {
        match game.status {
            Status::Cleared => {
                self.clear_time += dt;
                if self.clear_time >= 0.85 {
                    self.checkpoint = (game.score, game.kills);
                    self.gift = game.mission.gift;
                    self.open_vault(vault::Origin::Between, game.wave + 1);
                }
            }
            Status::Lost => self.show(Screen::Over),
            Status::Won => {
                self.clear_time += dt;
                if self.clear_time >= 0.89 {
                    game.enemies.clear();
                    game.bolts.clear();
                    game.drops.clear();
                    if self.arc.complete() {
                        self.finish_story();
                    } else {
                        self.show(Screen::Search);
                    }
                }
            }
            _ => {}
        }
    }
    fn start_lab(&mut self, g: &mut Game, i: usize) {
        self.generation += 1;
        self.clear_time = 0.;
        self.scenic = false;
        *g = Game::lab(i);
        self.show(Screen::Running);
    }
    fn title(&self) -> bool {
        self.screen == Screen::Title
            || (self.screen == Screen::Controls && self.back == Screen::Title)
    }
}
fn main() {
    let capture = std::env::args().any(|arg| arg == "--capture");
    let mut app = App::new();
    let exe = std::env::current_exe().unwrap();
    let bin = exe.parent().unwrap();
    // Both the installed Arch package and the portable build use a bin/share layout.
    let assets = [
        bin.join("../share/neuro-fuse/assets"),
        bin.join("../Resources/assets"),
    ]
    .into_iter()
    .find(|p| p.join("network.wesl").is_file())
    .unwrap_or_else(|| {
        std::path::PathBuf::from(
            std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_else(|| ".".into()),
        )
        .join("assets")
    });
    let plugins = DefaultPlugins.build();
    // A hidden Cocoa window must be released on the main thread when capture finishes.
    #[cfg(target_os = "macos")]
    let plugins = if capture {
        plugins.disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>()
    } else {
        plugins
    };
    app.insert_resource(Session {
        sensitivity: 1.,
        arc: story::Archive::load(capture),
        vault: vault::Vault::load(capture),
        muted: capture,
        music_level: 8,
        capture,
        ..default()
    })
    .insert_resource(Game::new())
    .insert_resource(GlobalAmbientLight {
        brightness: 145.,
        color: Color::srgb(0.55, 0.65, 1.),
        ..default()
    })
    .insert_resource(ClearColor(Color::srgb(0.009, 0.01, 0.02)))
    .add_plugins(
        plugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "NEURO FUSE".into(),
                    visible: !capture,
                    resolution: WindowResolution::new(1280, 720),
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: assets.to_string_lossy().into_owned(),
                ..default()
            }),
    )
    .add_plugins((
        music::ScorePlugin,
        cinema::CinemaPlugin,
        sfx::SoundPlugin,
        journey::JourneyPlugin,
        MaterialPlugin::<arena::Network>::default(),
        MaterialPlugin::<arena::Portal>::default(),
        MaterialPlugin::<view::Fracture>::default(),
        MaterialPlugin::<view::effects::Rift>::default(),
        MaterialPlugin::<story::scene::Horizon>::default(),
    ))
    .add_systems(
        Startup,
        (
            view::setup,
            ui::setup,
            view::tells::setup,
            view::lighting::setup,
            story::scene::setup,
            story::film::setup,
            vault::setup,
            collapse::setup,
        ),
    )
    .add_systems(
        Update,
        (
            controls,
            arena::setup,
            arena::shadows,
            cinema::score,
            view::update,
            view::sync_entities,
            (view::animate, view::lighting::illuminate).chain(),
            view::effects::phase,
            view::effects::devices,
            view::effects::waves,
            view::tells::draw,
            arena::landmarks,
            arena::interact,
            (
                arena::stage::update,
                arena::traversal::update,
                collapse::update,
                vault::update,
            )
                .chain(),
            story::scene::place,
            story::scene::sound,
            (story::film::sound, story::film::direct).chain(),
            ui::draw,
        )
            .chain(),
    )
    .add_systems(Update, arena::rain);
    if capture {
        app.add_systems(PostStartup, capture_target);
        if std::env::args().any(|arg| arg == "--cinema" || arg.starts_with("--reel=")) {
            app.add_systems(PreUpdate, cinema::inspect);
        } else if std::env::args().any(|arg| arg == "--worlds") {
            app.add_systems(PreUpdate, journey::inspect);
        } else if std::env::args().any(|arg| arg == "--reels" || arg.starts_with("--film=")) {
            app.add_systems(PreUpdate, story::film::inspect);
        } else {
            app.add_systems(PreUpdate, showcase);
        }
    }
    app.run();
}

#[expect(
    clippy::too_many_arguments,
    reason = "Bevy supplies window, keyboard and pointer input separately"
)]
fn controls(
    mut session: ResMut<Session>,
    mut game: ResMut<Game>,
    clock: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    window: Single<(&mut Window, &mut CursorOptions)>,
    mut exit: MessageWriter<AppExit>,
) {
    use KeyCode::*;
    let (mut window, mut cursor) = window.into_inner();
    let dt = clock.delta_secs().min(0.1);
    let cinematic = cinema::current(&session, &game).is_some();
    if cinematic && !session.capture {
        session.flash.unfocused = !window.focused;
        if keys.just_pressed(KeyP) {
            session.flash.paused = !session.flash.paused;
        }
    }
    if session.screen != Screen::Flashback && (!cinematic || !session.flash.held()) {
        session.since += if cinematic || session.screen == Screen::Memory {
            clock.delta_secs()
        } else {
            dt
        };
    }
    if session.capture {
        return;
    }
    game.events.clear();
    let footer = if matches!(
        session.screen,
        Screen::Title | Screen::Pause | Screen::Over | Screen::Controls
    ) && mouse.just_pressed(MouseButton::Left)
    {
        window
            .cursor_position()
            .and_then(|p| ui::footer(window.size(), p))
    } else {
        None
    };
    session.music_notice = (session.music_notice - dt).max(0.);
    if keys.just_pressed(BracketLeft) || keys.just_pressed(BracketRight) {
        session.music_level = if keys.just_pressed(BracketLeft) {
            session.music_level.saturating_sub(1)
        } else {
            (session.music_level + 1).min(10)
        };
        session.music_notice = 1.55;
    }
    if keys.just_pressed(KeyM) || footer == Some(false) {
        session.muted = !session.muted;
    }
    if keys.just_pressed(F11) || keys.just_pressed(KeyF) || footer == Some(true) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
    if keys.just_pressed(Equal) {
        session.sensitivity = (session.sensitivity + 0.1).min(2.5);
    }
    if keys.just_pressed(Minus) {
        session.sensitivity = (session.sensitivity - 0.1).max(0.2);
    }
    if session.screen == Screen::Running && game.outside() && keys.just_pressed(F8) {
        session.scenic = !session.scenic;
    }
    let escape = keys.just_pressed(Escape);
    let left = mouse.just_pressed(MouseButton::Left);
    let screen = session.screen;
    let enter = keys.just_pressed(Enter);
    let collect = if session.explore() && keys.just_pressed(KeyR) {
        session.arc.nearby(&game)
    } else {
        None
    };
    if cinematic && session.flash.held() && !escape {
        return;
    }
    if screen == Screen::Title && keys.just_pressed(F6) {
        session.slow = false;
        session.start_lab(&mut game, 0);
    } else if let Some(i) = game.drill
        && (escape || !window.focused || keys.just_pressed(F6))
    {
        if escape || !window.focused {
            *game = Game::new();
            session.slow = false;
            session.generation += 1;
            session.show(Screen::Title);
        } else {
            session.start_lab(&mut game, (i + 1) % 5);
        }
    } else if screen == Screen::Chart {
        if !window.focused {
            session.show(Screen::Pause);
        } else if escape || keys.just_pressed(KeyT) {
            session.show(Screen::Running);
        } else {
            session.chart_keys(&mut game, &keys, &window, left);
        }
    } else if screen == Screen::Running && game.outside() && keys.just_pressed(KeyT) {
        game.survey.chart = game.survey.goal();
        session.show(Screen::Chart);
    } else if screen == Screen::Vault {
        session.manage(&mut game, &keys, &window, left, dt);
    } else if screen == Screen::Echo {
        if session.since >= 6.7 || escape || enter || keys.just_pressed(Space) {
            session.vault.echo = None;
            game.immunity = game.immunity.max(0.85);
            session.show(if window.focused {
                Screen::Running
            } else {
                Screen::Pause
            });
        }
    } else if game.drill.is_none()
        && keys.just_pressed(KeyV)
        && matches!(
            screen,
            Screen::Title | Screen::Pause | Screen::Over | Screen::Running | Screen::Search
        )
    {
        let origin = match screen {
            Screen::Title => vault::Origin::Title,
            Screen::Pause => vault::Origin::Paused,
            Screen::Over => vault::Origin::Results,
            _ => vault::Origin::Live,
        };
        let level = if screen == Screen::Title {
            session.vault.data.reached
        } else {
            game.wave
        };
        session.open_vault(origin, level);
    } else if screen == Screen::Flashback {
        if keys.just_pressed(KeyP) {
            session.flash.paused = !session.flash.paused;
        }
        session.flash.unfocused = !window.focused;
        if !session.flash.held() {
            session.since += clock.delta_secs();
        }
        if escape || keys.just_pressed(Space) || session.since >= story::film::LENGTH {
            session.end_flashback(&mut game, window.focused);
        }
    } else if screen == Screen::Memory {
        session.archive_keys(&mut game, &keys, &window, left, dt);
    } else if game.drill.is_none()
        && keys.just_pressed(Tab)
        && matches!(
            screen,
            Screen::Title | Screen::Pause | Screen::Over | Screen::Running | Screen::Search
        )
    {
        session.review(None);
    } else if collect.is_some() {
        session.review(collect);
    } else if screen == Screen::Search {
        if enter {
            session.finish_story();
        } else if escape || !window.focused {
            session.show(Screen::Pause);
        } else {
            let axis = |a, b| keys.pressed(a) as i8 as f32 - keys.pressed(b) as i8 as f32;
            let turn = -motion.delta * 0.0022 * session.sensitivity
                + vec2(axis(ArrowLeft, ArrowRight), axis(ArrowUp, ArrowDown)) * dt * 2.1;
            game.explore_after_battle(vec2(axis(KeyD, KeyA), axis(KeyW, KeyS)), turn, dt);
        }
    } else if screen == Screen::Reply {
        if escape {
            session.arc.restored = true;
            session.show(Screen::Shore);
        } else if keys.just_pressed(Space) || left || enter {
            session.reply();
        }
    } else if screen == Screen::Shore {
        if session.since >= story::SHORE_END
            || escape
            || session.since > 0.65 && (keys.just_pressed(Space) || enter || left)
        {
            session.show(Screen::Over);
        }
    } else if screen == Screen::Film {
        if game.status == Status::Playing && !game.outside() && session.since >= 28. {
            game.depart(None);
        }
        if session.since >= cinema::duration(cinema::reel(&game))
            || escape
            || keys.just_pressed(Space)
            || keys.just_pressed(Enter)
            || left
        {
            if game.status == Status::Playing && !game.outside() {
                game.depart(None);
            }
            session.show(if game.status == Status::Won {
                Screen::Over
            } else if window.focused {
                Screen::Running
            } else {
                Screen::Pause
            });
        }
    } else if screen == Screen::Running {
        if escape || !window.focused {
            session.show(Screen::Pause);
        } else {
            let axis = |a, b| keys.pressed(a) as i8 as f32 - keys.pressed(b) as i8 as f32;
            if game.drill.is_some() && keys.just_pressed(F7) {
                session.slow = !session.slow;
            }
            let sim_dt = if session.slow && game.drill.is_some() {
                dt * 0.32
            } else {
                dt
            };
            game.step(
                InputFrame {
                    select: if keys.just_pressed(Digit1) {
                        Some(sim::Weapon::Pulse)
                    } else if keys.just_pressed(Digit2) {
                        Some(sim::Weapon::Volt)
                    } else if keys.just_pressed(Digit3) {
                        Some(sim::Weapon::Null)
                    } else {
                        None
                    },
                    interact: keys.just_pressed(KeyR),
                    guard: keys.pressed(KeyQ),
                    release: keys.just_pressed(KeyX),
                    grapple: keys.just_pressed(KeyG) || mouse.just_pressed(MouseButton::Middle),
                    collapse: keys.just_pressed(KeyC),
                    movement: vec2(axis(KeyD, KeyA), axis(KeyW, KeyS)),
                    look: -motion.delta * 0.0022 * session.sensitivity
                        + vec2(axis(ArrowLeft, ArrowRight), axis(ArrowUp, ArrowDown)) * dt * 2.1,
                    jump: keys.just_pressed(Space),
                    dash: keys.just_pressed(ShiftLeft) || keys.just_pressed(ShiftRight),
                    fire: mouse.pressed(MouseButton::Left) || keys.pressed(KeyJ),
                    shatter: mouse.pressed(MouseButton::Right)
                        || keys.pressed(KeyE)
                        || keys.pressed(KeyK),
                },
                sim_dt,
            );
            if let Some(i) = game.drill {
                if game.status == Status::Lost || game.enemies.is_empty() {
                    session.clear_time += dt;
                    if session.clear_time > 1.45 {
                        session.start_lab(&mut game, i);
                    }
                }
            } else {
                session.bank(&mut game);
                if game.survey.exit {
                    session.core(&mut game);
                }
                session.result(&mut game, dt);
            }
        }
    } else {
        let count = ui::button_count(screen);
        let point = window.cursor_position();
        let hover = point.and_then(|p| ui::hover(window.size(), p, count));
        if point != session.pointer {
            session.pointer = point;
            if let Some(i) = hover {
                session.selection = i;
            }
        }
        if keys.just_pressed(ArrowDown) || keys.just_pressed(KeyS) {
            session.selection = (session.selection + 1) % count;
        }
        if keys.just_pressed(ArrowUp) || keys.just_pressed(KeyW) {
            session.selection = (session.selection + count - 1) % count;
        }
        let back = session.back;
        let select = if left {
            hover
        } else if keys.just_pressed(Enter) || keys.just_pressed(Space) {
            Some(session.selection)
        } else {
            None
        };
        if escape {
            match screen {
                Screen::Controls => session.show(back),
                Screen::Pause => session.show(if game.status == Status::Won {
                    Screen::Search
                } else {
                    Screen::Running
                }),
                Screen::Over => {
                    *game = Game::new();
                    session.show(Screen::Title);
                }
                _ => {}
            }
        } else if let Some(i) = select.filter(|_| screen != Screen::Over || session.since > 0.42) {
            match (screen, i) {
                (Screen::Title | Screen::Over, 0) => {
                    let level = if screen == Screen::Over && game.status == Status::Lost {
                        game.wave
                    } else {
                        1
                    };
                    session.enter(&mut game, level);
                }
                (Screen::Pause, 0) => session.show(if game.status == Status::Won {
                    Screen::Search
                } else {
                    Screen::Running
                }),
                (Screen::Pause | Screen::Title, 1) => {
                    session.back = screen;
                    session.show(Screen::Controls);
                }
                (Screen::Controls, _) => session.show(back),
                (Screen::Title | Screen::Pause, 2) => session.review(None),
                (Screen::Title, 3) => {
                    let level = session.vault.data.reached;
                    session.open_vault(vault::Origin::Title, level);
                }
                (Screen::Pause, 3) => session.open_vault(vault::Origin::Paused, game.wave),
                (Screen::Over, 1) => session.open_vault(vault::Origin::Results, game.wave),
                (Screen::Over, 3) if game.status == Status::Won && !session.arc.restored => {
                    session.show(Screen::Search)
                }
                (Screen::Over, 3) => session.review(None),
                (Screen::Title, 4) => {
                    exit.write(AppExit::Success);
                }
                _ => {
                    *game = Game::new();
                    session.show(Screen::Title);
                }
            }
        }
    }
    if screen != session.screen {
        let lock = matches!(
            session.screen,
            Screen::Running
                | Screen::Search
                | Screen::Echo
                | Screen::Film
                | Screen::Flashback
                | Screen::Reply
                | Screen::Shore
        );
        cursor.grab_mode = if lock {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
        cursor.visible = !lock;
    }
}

#[derive(Resource)]
struct Capture(Handle<Image>);

fn capture_target(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
) {
    use bevy::{camera::RenderTarget, render::render_resource::TextureFormat};
    let target = images.add(Image::new_target_texture(
        1600,
        900,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    commands.entity(*camera).insert((
        RenderTarget::Image(target.clone().into()),
        IsDefaultUiCamera,
        bevy::camera::ShadowLodOrigin,
    ));
    commands.insert_resource(Capture(target));
}

// A muted graphics check that never captures the cursor.
fn showcase(
    mut commands: Commands,
    mut game: ResMut<Game>,
    mut session: ResMut<Session>,
    target: Res<Capture>,
    mut frame: Local<usize>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    if *frame == 105 && std::env::args().any(|a| a == "--smoke") {
        exit.write(AppExit::Success);
        return;
    }
    if *frame == 100 && std::env::args().any(|a| a == "--story-only") {
        *frame = 936;
    } else if *frame == 100 && std::env::args().any(|a| a == "--collapse-only") {
        *frame = 1274;
    }
    game.events.clear();
    match *frame {
        95 => {
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk("title.png"));
        }
        105 => {
            session.show(Screen::Running);
        }
        140 => {
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk("play.png"));
        }
        141..=205 => {
            let n = *frame;
            game.step(
                InputFrame {
                    look: vec2(if n < 172 { 0.0082 } else { 0. }, -0.00032),
                    fire: n >= 194,
                    ..default()
                },
                1. / 60.,
            );
            if n == 204 {
                commands
                    .spawn(Screenshot::image(target.0.clone()))
                    .observe(save_to_disk("fire.png"));
            }
        }
        209 => {
            session.back = Screen::Pause;
            session.show(Screen::Controls);
        }
        222 => {
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk("controls.png"));
        }
        233 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.pos = vec3(-1.96, 1.65, 7.65);
        }
        234..=258 => {
            let delta = game.enemies[0].pos + Vec3::Y * 1.4 - game.pos;
            let look = vec2(
                (-delta.x).atan2(-delta.z) - game.yaw,
                delta.y.atan2(delta.xz().length()) - game.pitch,
            );
            game.step(
                InputFrame {
                    look,
                    fire: true,
                    ..default()
                },
                1. / 60.,
            );
        }
        262 => {
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk("wounds.png"));
        }
        268 | 322 | 386 => {
            let n = if *frame == 268 {
                1
            } else if *frame == 322 {
                2
            } else {
                3
            };
            session.enter(&mut game, n);
            session.since = 0.92;
        }
        290 | 344 | 410 => {
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk(format!("film{}.png", game.wave)));
        }
        291 => {
            session.since = 5.2;
        }
        300 => {
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk("intro.png"));
        }
        349 | 415 => {
            session.show(Screen::Running);
        }
        372 | 438 => {
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk(format!("level{}.png", game.wave)));
        }
        445 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
        }
        446..=453 => {
            game.pos = vec3(-33.8, 1.65, 2.6);
            game.weapon = sim::Weapon::Volt;
        }
        461 | 482 | 505 | 529 | 555 | 575 | 600 | 628 | 650 | 683 => {
            let name = match *frame {
                461 => "ward",
                482 => "console",
                505 => "hall",
                529 => "volt",
                555 => "null",
                575 => "spawn",
                600 => "dying",
                628 => "outro",
                650 => "complete",
                _ => "gate",
            };
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk(format!("{name}.png")));
        }
        466 => {
            game.pos = vec3(35., 1.65, 0.);
            game.yaw = -std::f32::consts::FRAC_PI_2;
            game.weapon = sim::Weapon::Null;
        }
        488 => {
            game.pos = vec3(15., 1.65, 0.);
            game.yaw = -std::f32::consts::FRAC_PI_2;
        }
        510 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.weapon = sim::Weapon::Volt;
        }
        527 | 552 => {
            game.step(
                InputFrame {
                    fire: true,
                    ..default()
                },
                1. / 60.,
            );
        }
        535 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.weapon = sim::Weapon::Null;
        }
        560 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.pos = vec3(-2., 1.65, 7.9);
            game.enemies[0].forming = 0.41;
            game.events.push(sim::EventFx::Spawn(vec3(-2., 0., 4.)));
        }
        580 => {
            game.enemies[0].forming = 0.;
        }
        587 => {
            game.enemies[0].hp = 1;
            game.step(
                InputFrame {
                    fire: true,
                    ..default()
                },
                1. / 60.,
            );
        }
        615 => {
            session.enter(&mut game, 3);
            game.status = Status::Won;
            game.score = 5580;
            game.kills = 41;
            game.enemies.clear();
            session.since = 2.4;
        }
        637 => {
            session.show(Screen::Over);
        }
        660 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.pos = vec3(9., 1.65, 11.);
            game.circuit.open[1] = true;
            game.yaw = -std::f32::consts::FRAC_PI_2;
        }
        696 => {
            session.enter(&mut game, 2);
            session.show(Screen::Running);
            game.pos = vec3(-9., 4.2, -6.);
            game.yaw = -1.43;
            game.mission.charge = 1.;
            game.circuit.open[0] = true;
            game.weapon = sim::Weapon::Volt;
        }
        724 | 758 | 797 | 828 | 855 => {
            let tag = match *frame {
                724 => "reactor",
                758 => "tether",
                797 => "widow",
                828 => "exit",
                _ => "boss",
            };
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk(format!("{tag}.png")));
        }
        730 => {
            session.enter(&mut game, 3);
            session.show(Screen::Running);
            game.pos = vec3(2., 1.65, 7.9);
            game.yaw = -0.19;
            game.mission.shield = true;
            game.mission.cores[0] = 6;
            game.enemies[0].hp = 1570;
            game.weapon = sim::Weapon::Null;
        }
        769 => {
            session.enter(&mut game, 2);
            session.show(Screen::Running);
            game.pos = vec3(7.5, 1.65, 4.2);
            game.pitch = -0.13;
            let target = game
                .enemies
                .iter_mut()
                .find(|e| e.kind == sim::Kind::Widow)
                .unwrap();
            target.yaw = 0.;
        }
        808 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.pos = vec3(0., 1.65, -7.5);
            game.circuit.open = [true, true];
        }
        837 => {
            session.enter(&mut game, 3);
            session.show(Screen::Running);
            game.pos = vec3(0., 2.41, 1.6);
            game.mission.blast = Some((vec2(1., 1.), 0.85));
        }
        866 => {
            session.enter(&mut game, 2);
            session.show(Screen::Running);
            game.pos = vec3(7.5, 1.65, 5.8);
            game.pitch = -0.12;
            let e = game
                .enemies
                .iter_mut()
                .find(|e| e.kind == sim::Kind::Widow)
                .unwrap();
            e.yaw = 0.;
            e.windup = 0.71;
        }
        880 | 905 | 927 => {
            let tag = match *frame {
                880 => "pounce",
                905 => "fuse",
                _ => "ring",
            };
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk(format!("{tag}.png")));
        }
        891 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.pos = vec3(-2., 1.65, 9.);
            game.enemies[0].hp = 28;
        }
        912 => {
            session.enter(&mut game, 3);
            session.show(Screen::Running);
            game.enemies[0].hp = 1100;
            game.pos = vec3(0., 1.65, 4.5);
            game.enemies[0].windup = 0.72;
        }
        936 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.pos = vec3(0.85, 1.65, 9.67);
        }
        956 | 989 | 1130 | 1154 | 1172 | 1190 | 1212 | 1232 | 1253 => {
            let name = match *frame {
                956 => "keepsake",
                989 => "unknown",
                1130 => "search",
                1154 => "answer",
                1172 => "apology",
                1190 => "knock",
                1212 => "beach",
                1232 => "sunset",
                _ => "restored",
            };
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk(format!("{name}.png")));
        }
        970 => {
            session.review(None);
        }
        991..=1110 => {
            let index = (*frame - 991) / 20;
            match (*frame - 991) % 20 {
                0 => {
                    session.arc.recover(index);
                    session.select_memory(index);
                    session.since = 6.12;
                }
                16 => {
                    commands
                        .spawn(Screenshot::image(target.0.clone()))
                        .observe(save_to_disk(format!("memory{index}.png")));
                }
                _ => {}
            }
        }
        1114 => {
            session.enter(&mut game, 3);
            game.status = Status::Won;
            game.enemies.clear();
            session.arc = story::Archive::default();
            session.arc.recover(0);
            session.arc.recover(1);
            session.show(Screen::Search);
        }
        1137 => {
            for i in 0..6 {
                session.arc.recover(i);
            }
        }
        1160 => {
            session.finish_story();
            session.since = 1.2;
        }
        1177 => {
            session.since = story::REPLY_AT + 0.2;
            session.reply();
        }
        1195 => {
            session.since = story::REPLY_AT + 0.86;
            session.reply();
            session.since = story::REPLY_AT + 1.3;
            session.reply();
            session.since = 12.45;
        }
        1216 => {
            session.since = 23.2;
        }
        1238 => {
            session.show(Screen::Over);
        }
        1274 => {
            session.open_vault(vault::Origin::Title, 1);
            session.since = 1.;
        }
        1300 | 1315 | 1330 | 1347 | 1374 | 1398 | 1422 | 1445 | 1468 | 1499 | 1522 | 1542
        | 1562 | 1592 | 1618 | 1643 | 1667 | 1690 | 1710 => {
            let name = match *frame {
                1300 => "vault",
                1315 => "gear",
                1330 => "echoes",
                1347 => "trials",
                1374 => "collapse",
                1398 => "mutation",
                1422 => "shield",
                1445 => "gallery",
                1468 => "echo",
                1499 => "court",
                1522 => "tide",
                1542 => "grapple",
                1562 => "sky",
                1592 => "chapel",
                1618 => "cryo",
                1643 => "mutant-wraith",
                1667 => "mutant-widow",
                1690 => "mutant-boss",
                _ => "between",
            };
            commands
                .spawn(Screenshot::image(target.0.clone()))
                .observe(save_to_disk(format!("{name}.png")));
        }
        1303 => {
            session.vault.page = 1;
            session.vault.item = 1;
        }
        1318 => {
            session.vault.page = 2;
            session.vault.item = 0;
            session.vault.data.echoes = 1;
            session.vault.echo = Some(0);
        }
        1333 => {
            session.vault.page = 3;
            session.vault.echo = None;
            session.vault.data.cleared = true;
        }
        1352 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.neural.active = true;
            game.neural.blend = 1.;
            game.time = 3.15;
            game.pitch = 0.16;
        }
        1376 => {
            game.pos = game.enemies[0].pos + vec3(0.55, 1.65, 3.7);
            game.pitch = -0.092;
            game.yaw = 0.;
        }
        1400 => {
            game.neural.guarding = true;
            game.neural.charge = 1.;
            game.neural.corruption = 20;
            game.hp = 72;
            for (i, flavor) in [
                sim::neural::Flavor::Flux,
                sim::neural::Flavor::Nova,
                sim::neural::Flavor::Blight,
            ]
            .into_iter()
            .enumerate()
            {
                let delta = vec3((i as f32 - 1.) * 1.29, -0.46 + (i % 2) as f32 * 0.66, -2.9);
                let pos = game.pos + delta;
                game.bolts.push(sim::Bolt {
                    id: 4722 + i as u32,
                    pos,
                    vel: -delta * 3.,
                    flavor,
                });
            }
        }
        1425 => {
            session.seed = 39;
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            let b = game.circuit.layout().wing(1).branches[0].unwrap();
            game.pos = vec3(19.13, 1.65, b.turn + b.end.signum() * 0.2);
            game.pitch = 0.21;
            game.yaw = -std::f32::consts::FRAC_PI_2 - b.end.signum() * 0.66;
            game.time = 15.;
        }
        1447 => {
            session.show(Screen::Echo);
            session.vault.echo = Some(0);
            session.since = 2.95;
        }
        1471 => {
            session.vault.echo = None;
            session.enter(&mut game, 3);
            session.show(Screen::Running);
            game.circuit.open = [true, true];
            game.enemies[0].hp = game.enemies[0].max_hp / 4;
            game.step(InputFrame::default(), 0.04);
            game.time += 3.58;
            game.pos = vec3(-3.4, 7.55, 11.5);
            game.yaw = -0.27;
            game.pitch = -0.48;
        }
        1501 => {
            game.time = 5.08;
            game.neural.active = true;
            game.neural.blend = 1.;
        }
        1525 => {
            session.enter(&mut game, 2);
            session.show(Screen::Running);
            let d = game.cache() - game.pos;
            game.neural.active = true;
            game.neural.blend = 1.;
            game.yaw = (-d.x).atan2(-d.z);
            game.pitch = d.y.atan2(d.xz().length());
        }
        1545 => {
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            game.neural.active = true;
            game.neural.blend = 1.;
            game.traversal.taken = true;
            game.pos = game.cache() + Vec3::Y * 0.33;
            game.time = 15.;
            game.pitch = -0.19;
            game.yaw = 0.127;
        }
        1571 | 1597 => {
            session.seed = if *frame == 1571 { 3 } else { 4 };
            session.enter(&mut game, 1);
            session.show(Screen::Running);
            let b = game.circuit.layout().wing(1).branches[0].unwrap();
            game.pos = vec3(19.67, 1.65, b.turn - b.end.signum() * 1.5);
            game.pitch = 0.164;
            game.time = 12.;
            game.yaw = if b.end > 0. {
                std::f32::consts::PI + 0.31
            } else {
                -0.31
            };
        }
        1623 | 1648 | 1672 => {
            let chapter = if *frame == 1672 { 3 } else { 2 };
            session.enter(&mut game, chapter);
            session.show(Screen::Running);
            game.neural.active = true;
            game.neural.blend = 1.;
            game.time = 6.2;
            let index = usize::from(*frame == 1648);
            let enemy = &mut game.enemies[index];
            enemy.windup = if *frame == 1623 { 0.45 } else { 0. };
            let d = if chapter == 3 { 6.9 } else { 4.6 };
            game.pos = enemy.center() + vec3(1., 0.54, d);
            game.yaw = 0.16;
            game.pitch = -0.095;
        }
        1694 => {
            session.open_vault(vault::Origin::Between, 2);
            session.vault.data.upgrades = 3;
            session.vault.data.bits = 15;
            session.vault.earned = 18;
            session.vault.item = 3;
        }
        1725 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

#[cfg(test)]
mod campaign_tests {
    use super::*;

    #[test]
    fn launch_skip_play_pause_and_return() {
        let mut app = App::new();
        let window = app
            .world_mut()
            .spawn((Window::default(), CursorOptions::default()))
            .id();
        let mut time: Time = Time::default();
        time.advance_by(std::time::Duration::from_secs_f32(1. / 60.));
        app.insert_resource(time)
            .init_resource::<Session>()
            .init_resource::<Game>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .add_systems(Update, controls);
        let press = |app: &mut App, key, expected| {
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(key);
            app.insert_resource(keys);
            app.update();
            assert_eq!(app.world().resource::<Session>().screen, expected);
        };
        let profile = app.world().resource::<Session>().vault.data;
        press(&mut app, KeyCode::F6, Screen::Running);
        assert_eq!(app.world().resource::<Game>().drill, Some(0));
        assert!(!app.world().get::<CursorOptions>(window).unwrap().visible);
        press(&mut app, KeyCode::F7, Screen::Running);
        assert!(app.world().resource::<Session>().slow);
        press(&mut app, KeyCode::KeyV, Screen::Running);
        press(&mut app, KeyCode::Tab, Screen::Running);
        for i in 1..=5 {
            press(&mut app, KeyCode::F6, Screen::Running);
            assert_eq!(app.world().resource::<Game>().drill, Some(i % 5));
        }
        app.world_mut().resource_mut::<Game>().enemies.clear();
        for _ in 0..100 {
            press(&mut app, KeyCode::KeyW, Screen::Running);
        }
        assert!(!app.world().resource::<Game>().enemies.is_empty());
        press(&mut app, KeyCode::Escape, Screen::Title);
        assert!(app.world().resource::<Game>().drill.is_none());
        assert_eq!(profile, app.world().resource::<Session>().vault.data);
        assert!(!app.world().resource::<Session>().slow);
        press(&mut app, KeyCode::Enter, Screen::Film);
        assert!(!app.world().get::<CursorOptions>(window).unwrap().visible);
        press(&mut app, KeyCode::KeyP, Screen::Film);
        let frozen = app.world().resource::<Session>().since;
        press(&mut app, KeyCode::Space, Screen::Film);
        assert_eq!(app.world().resource::<Session>().since, frozen);
        press(&mut app, KeyCode::KeyP, Screen::Film);
        assert!(app.world().resource::<Session>().since > frozen);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        let frozen = app.world().resource::<Session>().since;
        press(&mut app, KeyCode::Enter, Screen::Film);
        assert_eq!(app.world().resource::<Session>().since, frozen);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
        press(&mut app, KeyCode::Space, Screen::Running);
        press(&mut app, KeyCode::KeyW, Screen::Running);
        assert!(app.world().resource::<Game>().pos.z < 12.);
        press(&mut app, KeyCode::KeyC, Screen::Running);
        press(&mut app, KeyCode::KeyQ, Screen::Running);
        let g = app.world().resource::<Game>();
        let time = g.time;
        assert!(g.neural.active && g.neural.guarding);
        press(&mut app, KeyCode::KeyV, Screen::Vault);
        assert!(app.world().get::<CursorOptions>(window).unwrap().visible);
        press(&mut app, KeyCode::Enter, Screen::Vault);
        assert_eq!(app.world().resource::<Game>().max_hp(), 120);
        press(&mut app, KeyCode::Digit2, Screen::Vault);
        press(&mut app, KeyCode::Tab, Screen::Memory);
        press(&mut app, KeyCode::Escape, Screen::Vault);
        assert_eq!(app.world().resource::<Session>().vault.page, 1);
        press(&mut app, KeyCode::Space, Screen::Running);
        assert_eq!(app.world().resource::<Game>().time, time);
        assert!(!app.world().get::<CursorOptions>(window).unwrap().visible);
        press(&mut app, KeyCode::Escape, Screen::Pause);
        assert!(app.world().get::<CursorOptions>(window).unwrap().visible);
        let paused = app.world().resource::<Game>().time;
        press(&mut app, KeyCode::ArrowDown, Screen::Pause);
        press(&mut app, KeyCode::Enter, Screen::Controls);
        press(&mut app, KeyCode::Escape, Screen::Pause);
        assert_eq!(app.world().resource::<Game>().time, paused);
        press(&mut app, KeyCode::Enter, Screen::Running);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        app.update();
        assert_eq!(app.world().resource::<Session>().screen, Screen::Pause);
    }

    #[test]
    fn carry_score_through_films_and_rewind_only_failed_level() {
        let mut session = Session::default();
        let mut game = Game::new();
        session.enter(&mut game, 1);
        for level in 1..=3 {
            assert_eq!(game.wave, level);
            assert_eq!(session.screen, Screen::Film);
            assert_eq!(game.hp, 100);
            assert_eq!(game.score, ((level - 1) * 1200) as u32);
            for frame in 0..=600 {
                let mut transform = Transform::default();
                let mut lens = Projection::Perspective(PerspectiveProjection::default());
                cinema::shot(
                    &game,
                    frame as f32 / 600. * cinema::duration(level),
                    &mut transform,
                    &mut lens,
                );
                assert!(transform.rotation.is_finite());
                if frame == 600 {
                    assert!(transform.translation.distance(game.pos) < 0.001);
                }
            }
            session.show(Screen::Running);
            if level == 2 {
                game.score += 400;
                game.status = Status::Lost;
                session.result(&mut game, 0.01);
                assert_eq!(session.screen, Screen::Over);
                session.enter(&mut game, level);
                assert_eq!(game.score, 1200);
                assert_eq!(game.kills, 3);
                session.show(Screen::Running);
            }
            game.score += 1200;
            game.kills += [3, 7, 2][level - 1];
            game.status = if level == 3 {
                Status::Won
            } else {
                Status::Cleared
            };
            for _ in 0..10 {
                session.result(&mut game, 0.1);
                if session.screen == Screen::Vault {
                    assert_eq!(session.vault.origin, vault::Origin::Between);
                    session.leave_vault(&mut game, true);
                    break;
                }
            }
        }
        assert_eq!(session.screen, Screen::Search);
        session.finish_story();
        assert_eq!(session.screen, Screen::Film);
        assert_eq!(cinema::reel(&game), 4);
        assert_eq!(game.kills, 12);
        session.enter(&mut game, 1);
        assert_eq!((game.kills, game.score), (0, 0));
    }

    #[test]
    fn mouse_targets_scale_with_the_window() {
        let size = vec2(1600., 900.);
        for scale in [0.55, 1., 1.5, 2.] {
            for i in 0..3 {
                assert_eq!(
                    ui::hover(scale * size, vec2(251., 529. + 74. * i as f32) * scale, 3),
                    Some(i)
                );
            }
            assert_eq!(ui::hover(scale * size, vec2(1100., 580.) * scale, 3), None);
        }
    }
}

#[cfg(test)]
mod route_tests {
    use super::*;
    fn walk(game: &mut Game, point: Vec2) {
        let dt = 1. / 60.;
        for _ in 0..240 {
            let delta = point - game.pos.xz();
            if delta.length() < 0.3 || game.status == Status::Cleared {
                return;
            }
            let before = game.pos;
            let turn = (-delta.x).atan2(-delta.y) - game.yaw;
            game.step(
                InputFrame {
                    look: vec2(turn, 0.),
                    movement: Vec2::Y,
                    ..default()
                },
                dt,
            );
            if before.distance(game.pos) > 8. {
                return;
            }
        }
        panic!(
            "Player stalled at {:?} on approach to {point:?} in level {}",
            game.pos, game.wave
        );
    }
    #[test]
    fn both_first_key_choices_reach_extraction_without_a_kill_quota() {
        for seed in 0..8 {
            let mut g = Game::level(1);
            g.configure(seed, sim::mission::Gift::None);
            for i in [seed as usize % 2, 1 - seed as usize % 2] {
                let sign = if i == 0 { -1. } else { 1. };
                let entry = vec2(0., 0.);
                walk(&mut g, entry);
                for point in g.circuit.path(i) {
                    walk(&mut g, point);
                }
                let console = g.circuit.keys()[i];
                walk(&mut g, console);
                g.step(
                    InputFrame {
                        interact: true,
                        ..default()
                    },
                    1. / 60.,
                );
                assert!(g.circuit.open[i]);
                walk(&mut g, map::GATES[i + 2]);
                assert!(g.pos.x.abs() < 18.);
                walk(&mut g, vec2(14. * sign, 0.));
            }
            assert_eq!(
                g.mission.gift,
                if seed % 2 == 0 {
                    sim::mission::Gift::Siphon
                } else {
                    sim::mission::Gift::Haste
                }
            );
            walk(&mut g, vec2(0., 0.));
            walk(&mut g, sim::mission::EXIT);
            assert_eq!(g.status, Status::Cleared);
            assert_eq!(g.kills, 0);
        }
    }
}
