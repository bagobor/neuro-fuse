//! Shared positions and timing for the elevated routes and the breakaway floor.
use super::*;
use mission::{DAIS, DECK};

pub const RECHARGE: f32 = 1.65;
pub const TILE: f32 = 6.;
pub const BREAK_DELAY: f32 = 2.25;
pub const BREAK_TIME: f32 = 0.79;
pub const ROUTE: usize = 4;
pub const CACHE: usize = 5;
pub const PAD_RADIUS: f32 = 2.15;
const REACH: f32 = 26.5;
const HOOK_HEIGHT: f32 = 1.32;

#[derive(Default)]
pub struct Traversal {
    pub hook: Option<Vec3>,
    pub cooldown: f32,
    pub taken: bool,
    from: Vec3,
    elapsed: f32,
    duration: f32,
    // Time of the first and second structural failure, in simulation seconds.
    breaks: [Option<f32>; 2],
    next_shock: f32,
    warned: bool,
}

/// Each point is the top of a landing. The two high landings only exist in Collapse.
pub fn landings(level: usize) -> [Vec3; CACHE + 1] {
    match level {
        1 => [
            vec3(-12.8, 2.63, -1.),
            vec3(12.8, 2.63, -1.),
            vec3(-3.7, 2.76, -10.5),
            vec3(4.4, 2.70, 10.9),
            vec3(-2.6, 4.9, 3.4),
            vec3(3.1, 7.25, -3.1),
        ],
        2 => [
            vec3(DAIS.x, DECK, DAIS.y),
            vec3(11.7, 2.66, 3.),
            vec3(-3.1, 2.66, 9.9),
            vec3(1.3, 2.72, -8.6),
            vec3(-5., 4.95, 3.),
            vec3(1., 7.25, -1.9),
        ],
        _ => [
            vec3(-9.35, 2.95, 0.),
            vec3(9.35, 2.95, 0.),
            vec3(3.4, 2.95, -11.5),
            vec3(-3.4, 2.95, 11.5),
            vec3(3.7, 5.15, 5.6),
            vec3(-2., 7.55, -2.5),
        ],
    }
}

pub fn anchor(top: Vec3) -> Vec3 {
    top + Vec3::Y * HOOK_HEIGHT
}

pub fn tile_center(index: usize) -> Vec2 {
    (vec2((index % 6) as f32, (index / 6) as f32) - Vec2::splat(2.5)) * TILE
}

// Leave an intact central court, two approach lanes and ground under the obelisks.
// Split both lateral approaches first, then the inner banks beneath the high ledges.
pub fn fault(index: usize) -> Option<usize> {
    let cell = tile_center(index).abs();
    if cell.x > 12. && !(6.0..=12.0).contains(&cell.y) {
        Some(0)
    } else if cell.x < 6. && cell.y > 12. || (6.0..12.0).contains(&cell.x) && cell.y < 6. {
        Some(1)
    } else {
        None
    }
}

fn tile_at(p: Vec2) -> usize {
    let q = ((p + Vec2::splat(HALF)) / TILE)
        .floor()
        .clamp(Vec2::ZERO, Vec2::splat(5.));
    q.x as usize + 6 * q.y as usize
}

#[derive(Copy, Clone, Default)]
pub struct Current {
    pub warning: f32,
    pub height: f32,
}

impl Game {
    pub fn cache(&self) -> Vec3 {
        anchor(landings(self.wave)[CACHE])
    }

    fn route_clear(&self, p: Vec2) -> bool {
        let from = self.pos.xz();
        // Grapples stay in the main chamber. This also rules out a diagonal
        // shortcut through the wall of one of the side galleries.
        from.abs().max_element() <= HALF - PLAYER_RADIUS + 0.001
            && wall(self.circuit.layout(), from, p - from) >= 1.0
            && obstacle(self.wave, from, p, PLAYER_RADIUS).is_none()
    }

    fn aim_pad(&self) -> Option<Vec3> {
        if self.traversal.cooldown > 0.
            || self.traversal.hook.is_some()
            || self.status != Status::Playing
        {
            return None;
        }
        let look = Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.) * Vec3::NEG_Z;
        if self.outside() {
            let i = self.region().nearest(self.pos.xz());
            let top = field::platform(self.wave, i);
            let ray = anchor(top) - self.pos;
            let dist = ray.length();
            return (i != 0
                && i < 35
                && (2.1..=34.).contains(&dist)
                && look.dot(ray / dist) > 0.963
                && wall(self.circuit.layout(), self.pos.xz(), ray.xz()) >= 1.)
                .then_some(top);
        }
        landings(self.wave)
            .into_iter()
            .take(if self.neural.active { CACHE + 1 } else { ROUTE })
            .filter_map(|top| {
                let ray = anchor(top) - self.pos;
                let distance = ray.length();
                if !(2.1..=REACH).contains(&distance) {
                    return None;
                }
                let dot = look.dot(ray / distance);
                let width = (2.45 / distance).clamp(0.18, 0.41);
                if dot < (1. - width * width).sqrt() || !self.route_clear(top.xz()) {
                    return None;
                }
                Some((top, dot - 0.0004 * distance))
            })
            .max_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(p, _)| p)
    }

    pub fn grapple_target(&self) -> Option<Vec3> {
        self.aim_pad().map(anchor)
    }

    pub(super) fn start_grapple(&mut self) {
        if let Some(top) = self.aim_pad() {
            self.latch(top);
            self.traversal.cooldown = RECHARGE;
        }
    }

    fn latch(&mut self, top: Vec3) {
        self.traversal.hook = Some(anchor(top));
        self.traversal.from = self.pos;
        self.traversal.elapsed = 0.;
        self.traversal.duration = (self.pos.distance(anchor(top)) / 27. + 0.12).clamp(0.32, 1.08);
        self.immunity = self.immunity.max(0.18);
        self.vertical = 0.;
        self.launch_left = 0.;
        self.dash_left = 0.;
        self.dashing = false;
        self.jumps = 1;
        self.events.push(EventFx::Grapple(anchor(top)));
    }

    pub(super) fn gravity(&self) -> f32 {
        // The pump's launch pad uses the same timed ballistic arc in both worlds.
        if self.neural.active && !(self.wave == 2 && self.pos.x < 0. && self.launch_left > 0.) {
            13.5
        } else {
            24.
        }
    }

    pub(super) fn travel(&mut self, dt: f32) {
        let t = &mut self.traversal;
        t.cooldown = (t.cooldown - dt).max(0.);
        if let Some(hook) = t.hook {
            if self.vertical > 0. || self.dashing {
                // Jump or dash to break away at the current height.
                t.hook = None;
            } else {
                t.elapsed += dt;
                let u = (t.elapsed / t.duration).min(1.);
                let dest = hook + Vec3::Y * (EYE - HOOK_HEIGHT);
                let ease = u * u * (3. - 2. * u);
                let lift = (1.17 + t.from.xz().distance(dest.xz()) * 0.10).min(3.65);
                // Lift the camera before the pull accelerates toward the perch.
                self.pos = t.from.lerp(dest, ease);
                self.pos.y += lift * 4. * u * (1. - u);
                self.vertical = 0.;
                if u >= 1. {
                    t.hook = None;
                    self.pos = dest;
                    self.jumps = 0;
                }
            }
        }
        // Launch pads and extra jumps can exceed the ceiling in low gravity.
        let ceiling = if self.circuit.chapter == 1 && self.pos.x.abs() > HALF {
            8.35
        } else {
            15.45
        };
        if self.pos.y > ceiling {
            self.pos.y = ceiling;
            self.vertical = self.vertical.min(0.);
        }
        if self.wave == 3 && self.pos.y < EYE - 1.18 && self.traversal.hook.is_none() {
            self.catch_fall();
        }
    }

    pub fn collapse_age(&self, group: usize) -> Option<f32> {
        if self.status == Status::Won {
            return None;
        }
        self.traversal.breaks[group].map(|start| self.time - start)
    }

    pub fn tile_height(&self, index: usize) -> f32 {
        let Some(age) = fault(index).and_then(|i| self.collapse_age(i)) else {
            return 0.;
        };
        let fall = ((age - BREAK_DELAY) / BREAK_TIME).clamp(0., 1.);
        -7.5 * fall * fall
    }

    pub fn deck_missing(&self, p: Vec2) -> bool {
        self.wave == 3 && self.tile_height(tile_at(p)) < -0.25
    }

    pub(super) fn floor(&self) -> f32 {
        let foot = self.pos.y - EYE;
        if self.outside() {
            let i = self.region().nearest(self.pos.xz());
            let top = field::platform(self.wave, i);
            if (1..35).contains(&i)
                && self.vertical <= 0.
                && foot >= top.y - 0.34
                && self.pos.xz().distance(top.xz()) <= PAD_RADIUS
            {
                return top.y + EYE;
            }
            return EYE;
        }
        let p = self.pos.xz();
        let mut deck = if self.wave == 3 {
            self.tile_height(tile_at(p))
        } else {
            0.
        };
        // A player partly over the lip of a hole can still stand or jump.
        if deck < 0. {
            for dir in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                deck = deck.max(self.tile_height(tile_at(p + dir * (PLAYER_RADIUS * 0.55))));
            }
        }
        if self.vertical <= 0. {
            for (i, top) in landings(self.wave).into_iter().enumerate() {
                if i >= ROUTE && !self.neural.active {
                    continue;
                }
                let r = if self.wave == 2 && i == 0 {
                    mission::RADIUS
                } else {
                    PAD_RADIUS
                };
                if foot >= top.y - 0.34 && p.distance_squared(top.xz()) <= r * r {
                    deck = deck.max(top.y);
                }
            }
        }
        deck + EYE
    }

    fn catch_fall(&mut self) {
        let here = self.pos.xz();
        let nearest = |points: &[Vec3]| {
            points
                .iter()
                .copied()
                .filter(|top| self.route_clear(top.xz()))
                .min_by(|a, b| {
                    here.distance_squared(a.xz())
                        .total_cmp(&here.distance_squared(b.xz()))
                })
        };
        let pads = landings(3);
        let landing = nearest(&pads[..ROUTE]).or_else(|| {
            // At a far corner both nearby pads can be hidden by a column.
            (0..36)
                .filter(|&i| fault(i).is_none())
                .map(tile_center)
                .filter(|&p| self.route_clear(p))
                .min_by(|a, b| {
                    here.distance_squared(*a)
                        .total_cmp(&here.distance_squared(*b))
                })
                .map(|v| vec3(v.x, 0., v.y))
        });
        self.events.push(EventFx::Fall);
        if self.hp > 1 {
            self.hurt(8.min(self.hp - 1));
        }
        self.immunity = self.immunity.max(1.45);
        self.dash = 1.;
        if let Some(top) = landing {
            self.latch(top);
        } else {
            // Reconstruct on the central court if an edge contact blocks every ray.
            self.pos = vec3(0., EYE, 0.);
            self.vertical = 0.;
            self.jumps = 0;
        }
    }

    /// A brief electrical tide follows the warning on each later boss phase.
    pub fn current(&self) -> Current {
        let Some((phase, age)) = (0..2)
            .rev()
            .find_map(|j| self.collapse_age(j).map(|a| (j, a)))
        else {
            return Current::default();
        };
        let cycle = age % if phase == 0 { 9.0 } else { 7.35 };
        let warning = ((cycle - 2.46) / 1.9).clamp(0., 1.);
        let rise = ((cycle - 4.36) / 0.71).clamp(0., 1.);
        let drain = ((6.49 - cycle) / 0.76).clamp(0., 1.);
        let height = rise.min(drain) * if phase == 0 { 0.84 } else { 1.28 };
        Current {
            warning: if height > 0. { 0. } else { warning * drain },
            height,
        }
    }

    pub fn hazard_warning(&self) -> Option<&'static str> {
        if (0..2).any(|i| self.collapse_age(i).is_some_and(|a| a < BREAK_DELAY)) {
            Some("DECK COLLAPSE • MOVE")
        } else if self.current().height > 0. {
            Some("RISING CURRENT • STAY HIGH")
        } else if self.current().warning > 0. {
            Some("SURGE • SEEK HIGH GROUND")
        } else {
            None
        }
    }

    pub(super) fn shift_arena(&mut self, phase: u8) {
        for n in 0..usize::from(phase.saturating_sub(1)) {
            self.traversal.breaks[n].get_or_insert(self.time);
        }
        let current = self.current();
        if current.warning > 0. && !self.traversal.warned {
            self.events.push(EventFx::Surge);
        }
        self.traversal.warned = current.warning > 0.;
        if current.height > 0.
            && self.pos.y < EYE + current.height
            && !self.dashing
            && self.traversal.hook.is_none()
            && self.time >= self.traversal.next_shock
        {
            self.hurt(7);
            self.traversal.next_shock = self.time + 0.96;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aim(game: &mut Game, point: Vec3) {
        let delta = point - game.pos;
        game.yaw = (-delta.x).atan2(-delta.z);
        game.pitch = delta.y.atan2(delta.xz().length());
    }

    #[test]
    fn all_three_cache_routes_unlock_and_land_at_any_frame_rate() {
        for level in 1..=3 {
            for rate in [30, 60, 144] {
                let mut g = Game::level(level);
                if level == 2 {
                    g.pos.x = DAIS.x;
                }
                let cache = g.cache();
                aim(&mut g, cache);
                assert_ne!(g.grapple_target(), Some(cache));
                let dt = 1. / rate as f32;
                g.step(
                    InputFrame {
                        grapple: true,
                        collapse: true,
                        ..default()
                    },
                    dt,
                );
                assert_eq!(g.traversal.hook, Some(cache), "level {level}");
                assert!(
                    g.events
                        .iter()
                        .any(|ev| matches!(ev,EventFx::Grapple(p) if *p==cache))
                );
                assert!(g.gravity() < 24.);
                for _ in 0..2 * rate {
                    if g.traversal.hook.is_none() {
                        break;
                    }
                    g.step(InputFrame::default(), dt);
                    assert!(g.pos.is_finite());
                    for &(x, z) in pillars(level) {
                        assert!(
                            (g.pos.xz() - vec2(x, z)).abs().max_element()
                                >= RADIUS + PLAYER_RADIUS - 0.001
                        );
                    }
                }
                assert!(g.traversal.hook.is_none());
                assert!(g.traversal.cooldown > 0.);
                let expected = landings(level)[CACHE] + Vec3::Y * EYE;
                assert!(
                    g.pos.distance(expected) < 0.005,
                    "level {level} at {rate}: {:?}",
                    g.pos
                );
                assert_eq!(g.jumps, 0);
                g.neural.active = false;
                assert_eq!(g.floor(), EYE);
            }
        }
    }

    #[test]
    fn hooks_reject_pillars_and_release_on_dash_or_jump() {
        for dash in [false, true] {
            let mut g = Game::level(1);
            let p = anchor(landings(1)[1]);
            // Project the target behind the north-east corner of the nearest pillar.
            g.pos = vec3(5.6, EYE, 11.);
            aim(&mut g, p);
            assert!(!g.route_clear(p.xz()));
            assert_ne!(g.grapple_target(), Some(p));
            g.pos = vec3(5., EYE, 0.);
            aim(&mut g, p);
            g.step(
                InputFrame {
                    grapple: true,
                    ..default()
                },
                0.05,
            );
            assert!(g.traversal.hook.is_some());
            g.step(
                InputFrame {
                    jump: !dash,
                    dash,
                    ..default()
                },
                0.02,
            );
            assert!(g.traversal.hook.is_none());
            assert!(g.traversal.cooldown > 0.);
            assert!(if dash { g.dashing } else { g.vertical > 0. });
        }
    }

    #[test]
    fn both_shocks_break_real_tiles_after_warning_and_rescue_a_fall() {
        for group in [0, 1] {
            let mut g = Game::level(3);
            let tile = (0..36).find(|&i| fault(i) == Some(group)).unwrap();
            let p = tile_center(tile);
            g.pos = vec3(p.x, EYE, p.y);
            g.shift_arena(group as u8 + 2);
            assert!(g.hazard_warning().is_some());
            g.time = BREAK_DELAY - 0.001;
            assert_eq!(g.floor(), EYE);
            g.time += BREAK_TIME + 0.05;
            assert!(g.deck_missing(p));
            assert!(g.floor() < 0.);
            assert_eq!(g.tile_height(tile_at(Vec2::ZERO)), 0.);
            for _ in 0..250 {
                g.move_player(Vec2::ZERO, 0.01);
                g.travel(0.01);
            }
            assert_eq!(
                g.events
                    .iter()
                    .filter(|e| matches!(e, EventFx::Fall))
                    .count(),
                1
            );
            assert!(g.traversal.hook.is_none());
            assert!((g.pos.y - g.floor()).abs() < 0.001);
            assert!(g.pos.y >= EYE && g.hp > 0);
            g.status = Status::Won;
            assert!(!g.deck_missing(p));
        }
    }

    #[test]
    fn boosted_jumps_in_collapse_stay_below_gallery_and_world_ceilings() {
        let mut g = Game::level(1);
        g.neural.active = true;
        for (x, top) in [(0., 15.45), (31., 8.35)] {
            g.pos = vec3(x, top - 0.04, 0.);
            g.vertical = 8.8;
            g.move_player(Vec2::ZERO, 0.01);
            g.travel(0.01);
            assert_eq!(g.pos.y, top);
            assert_eq!(g.vertical, 0.);
        }
    }

    #[test]
    fn double_jump_reaches_cover_and_current_only_hits_the_low_route() {
        let mut g = Game::level(3);
        let top = landings(3)[2];
        g.pos = vec3(top.x, EYE, top.z);
        for i in 0..150 {
            if i == 0 || i == 36 {
                g.jumps += 1;
                g.vertical = 8.8;
            }
            g.move_player(Vec2::ZERO, 0.01);
        }
        assert!((g.pos.y - top.y - EYE).abs() < 0.001);
        g.shift_arena(3);
        g.time = 3.;
        g.shift_arena(3);
        assert!(g.current().warning > 0. && g.current().height == 0.);
        g.time = 5.25;
        g.shift_arena(3);
        assert!(g.current().height > 1.);
        assert_eq!(g.hp, 100);
        g.pos = Vec3::Y * EYE;
        g.shift_arena(3);
        assert!(g.hp < 100);
        let hp = g.hp;
        g.shift_arena(3);
        assert_eq!(g.hp, hp);
    }
}
