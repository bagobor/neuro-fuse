use super::*;
use bevy::audio::Volume;

pub struct JourneyPlugin;
impl Plugin for JourneyPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<arena::field::Firmament>::default())
            .add_systems(
                Update,
                (arena::field::animate, ambience).after(arena::setup),
            );
    }
}

impl Session {
    pub fn core(&mut self, game: &mut Game) {
        self.scenic = false;
        self.checkpoint = (game.score, game.kills);
        self.generation += 1;
        let mut inner = Game::level(game.wave);
        (inner.score, inner.kills) = self.checkpoint;
        inner.configure(self.seed, self.gift);
        self.vault.apply(&mut inner, true);
        if inner.wave == 2 {
            inner.pos.x = -9.;
        }
        inner.weapon = game.weapon;
        inner.neural.charge = game.neural.charge;
        inner.neural.revived = game.neural.revived;
        inner.immunity = 2.;
        inner.events = vec![sim::EventFx::Map(map::Action::Warp)];
        *game = inner;
        self.show(Screen::Running);
    }
}

#[derive(Component)]
struct Ambience(usize);
fn ambience(
    mut commands: Commands,
    server: Res<AssetServer>,
    s: Res<Session>,
    g: Res<Game>,
    mut old: Query<(Entity, &Ambience, Option<&mut AudioSink>)>,
) {
    let enabled = g.outside()
        && !s.muted
        && !s.capture
        && matches!(s.screen, Screen::Running | Screen::Chart);
    let gain = if s.screen == Screen::Chart {
        0.105
    } else if g.enemies.is_empty() {
        0.31
    } else {
        0.18
    };
    for (e, sound, sink) in &mut old {
        if !enabled || sound.0 != g.wave {
            commands.entity(e).despawn();
            continue;
        }
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(gain));
        }
        return;
    }
    if enabled {
        commands.spawn((
            Ambience(g.wave),
            AudioPlayer::new(server.load(format!("audio/field_{}.wav", g.wave))),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(gain)),
        ));
    }
}

pub fn inspect(
    mut c: Commands,
    mut s: ResMut<Session>,
    mut g: ResMut<Game>,
    target: Res<Capture>,
    mut f: Local<usize>,
    mut quit: MessageWriter<AppExit>,
) {
    const FRAMES: usize = 412;
    let chapter = 1 + *f / FRAMES;
    let step = *f % FRAMES;
    *f += 1;
    if chapter > 3 {
        if *f > 3 * FRAMES + 16 {
            quit.write(AppExit::Success);
        }
        return;
    }
    use sim::field::{RELAYS, Trial, at, trial};
    if step == 0 {
        s.show(Screen::Title);
        s.enter(&mut g, chapter);
        g.depart(None);
        s.show(Screen::Running);
        s.arc = story::Archive::default();
    }
    if step < 270 {
        g.time += 1. / 30.;
    }
    g.events.clear();
    let view = |g: &mut Game, pos: Vec3, dir: Vec2, pitch: f32| {
        g.pos = pos;
        g.yaw = (-dir.x).atan2(-dir.y);
        g.pitch = pitch;
    };
    let w = crate::atlas::world(chapter);
    if step == 60 {
        s.scenic = true;
        g.survey.notice = None;
        view(&mut g, vec3(0., 1.65, -27.), Vec2::NEG_Y, 0.21);
    } else if step == 78 {
        s.scenic = false;
        g.survey.chart = 5;
        s.show(Screen::Chart);
    } else if step == 92 || step == 109 {
        s.show(Screen::Running);
        let j = if step == 92 { 3 } else { 6 };
        let a = w.nodes[j];
        let b = w.nodes[w.inbound(j)];
        let dir = (a.p - b.p).normalize();
        view(&mut g, at(b.p + dir * (b.r - 4.5), 1.65), dir, 0.057);
    } else if step == 126 || step == 143 {
        let which = if step == 126 {
            Trial::Locks
        } else {
            Trial::Tower
        };
        let i = RELAYS
            .into_iter()
            .find(|&i| trial(chapter, i) == Some(which))
            .unwrap();
        g.survey.last = i;
        let n = w.nodes[i];
        let p = n.p + vec2(1., n.r * 0.75);
        let target = g.field_target(i);
        view(&mut g, at(p, 1.65), target.xz() - p, 0.08);
    } else if step == 160 {
        let i = 37;
        let n = w.nodes[i];
        let dir = (n.p - w.nodes[w.inbound(i)].p).normalize();
        view(&mut g, at(n.p - dir * 16., 1.65), dir, 0.21);
        g.survey.marked = Some(i);
    } else if step == 177 {
        let i = 35;
        let n = w.nodes[i];
        g.survey.marked = None;
        g.survey.relays = 31;
        let dir = (n.p - w.nodes[w.inbound(i)].p).normalize();
        view(&mut g, at(n.p - dir * 18., 1.65), dir, 0.16);
    } else if step == 197 || step == 216 || step == 235 || step == 254 {
        s.scenic = step != 254;
        let i = match step {
            197 => 2,
            216 => 14,
            235 => 36,
            _ => 41,
        };
        let n = w.nodes[i];
        let d = (n.p - w.nodes[w.inbound(i)].p).normalize();
        let length = if i >= 36 { 16. } else { 47. };
        view(
            &mut g,
            at(n.p - d * length, 1.65),
            d,
            if i == 36 { 0.12 } else { 0.32 },
        );
        if step == 254 {
            g.survey.rewards |= 1 << 5;
            g.survey.visited |= 1 << 41;
            g.survey.alert(sim::field::Notice::Log(2), 8.);
        }
    }
    if step >= 270 {
        if step == 270 {
            g.depart(None);
            g.pitch = 0.;
            s.scenic = false;
        }
        // Walk onto the first span using live patrol and pursuit logic.
        for _ in 0..3 {
            g.step(
                InputFrame {
                    movement: Vec2::Y,
                    ..default()
                },
                1. / 60.,
            );
        }
    }
    let key = match step {
        54 => "entry",
        72 => "vista",
        86 => "map",
        103 => "hall",
        121 => "tunnel",
        136 => "locks",
        154 => "tower",
        171 => "log",
        193 => "exit",
        210 => "junction",
        228 => "hub",
        248 => "supply",
        268 => "journal",
        352 => "breach",
        375 => "patrol",
        394 => "rush",
        _ => return,
    };
    c.spawn(Screenshot::image(target.0.clone()))
        .observe(save_to_disk(format!("{key}{chapter}.png")));
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::field::{self, GATE, RELAYS, Trial};

    fn interact(g: &mut Game, p: Vec3) {
        g.pos = p;
        g.step(
            InputFrame {
                interact: true,
                ..default()
            },
            1. / 60.,
        );
    }

    #[test]
    fn every_region_requires_the_five_actual_interactions() {
        for chapter in 1..=3 {
            let mut g = Game::level(chapter);
            g.depart(None);
            let gate = field::console(chapter, GATE);
            interact(&mut g, gate);
            assert!(!g.survey.exit);
            for i in RELAYS {
                let goal = field::console(chapter, i);
                let center = field::at(g.region().nodes[i].p, 1.65);
                g.pos = center;
                g.immunity = 20.;
                g.step(InputFrame::default(), 1. / 60.);
                match field::trial(chapter, i).unwrap() {
                    Trial::Link => interact(&mut g, center),
                    Trial::Circuit => {
                        for k in 0..3 {
                            interact(&mut g, field::satellite(chapter, i, k).with_y(1.65));
                        }
                    }
                    Trial::Locks => {
                        for k in 0..3 {
                            let d = field::satellite(chapter, i, k) - g.pos;
                            g.yaw = (-d.x).atan2(-d.z);
                            g.pitch = d.y.atan2(d.xz().length());
                            for _ in 0..45 {
                                if g.survey.contacts & (1 << k) != 0 {
                                    break;
                                }
                                g.step(
                                    InputFrame {
                                        fire: true,
                                        ..default()
                                    },
                                    1. / 60.,
                                );
                            }
                        }
                    }
                    Trial::Ring => {
                        for _ in 0..310 {
                            g.step(InputFrame::default(), 1. / 60.);
                        }
                    }
                    Trial::Tower => {
                        let d = goal - g.pos;
                        g.yaw = (-d.x).atan2(-d.z);
                        g.pitch = d.y.atan2(d.xz().length());
                        g.step(
                            InputFrame {
                                grapple: true,
                                ..default()
                            },
                            1. / 60.,
                        );
                        for _ in 0..68 {
                            g.step(InputFrame::default(), 1. / 60.);
                        }
                        assert!(g.pos.distance(goal) < 0.6);
                        g.step(
                            InputFrame {
                                interact: true,
                                ..default()
                            },
                            1. / 60.,
                        );
                    }
                }
                assert!(g.survey.done(i), "chapter {chapter}, relay {i}");
                assert_eq!(g.survey.checkpoint, i);
            }
            assert_eq!(g.survey.relays, 31);
            interact(&mut g, gate);
            assert!(g.survey.exit);
            let mut s = Session::default();
            let score = g.score;
            s.core(&mut g);
            assert_eq!(
                (g.wave, g.score, g.outside(), s.screen),
                (chapter, score, false, Screen::Running)
            );
            assert!(!g.enemies.is_empty());
        }
    }

    #[test]
    fn journal_rewards_and_checkpoint_survive_retry_without_farming() {
        let mut s = Session {
            capture: true,
            ..default()
        };
        let mut g = Game::new();
        s.enter(&mut g, 1);
        g.depart(None);
        s.show(Screen::Running);
        interact(&mut g, field::console(1, 5));
        s.bank(&mut g);
        interact(&mut g, field::console(1, 37));
        s.bank(&mut g);
        let balance = s.vault.data.bits;
        assert!(g.survey.done(37) && g.survey.done(5));
        g.status = Status::Lost;
        s.result(&mut g, 0.01);
        s.enter(&mut g, 1);
        assert!(g.outside());
        assert_eq!(g.pos.xz(), g.region().nodes[5].p);
        assert_eq!(g.survey.goal(), 11);
        interact(&mut g, field::console(1, 37));
        s.bank(&mut g);
        assert_eq!(s.vault.data.bits, balance);
    }
}
