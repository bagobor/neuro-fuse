//! The squad shares one sighting, divides approach lanes and hands off attacks.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Rally,
    Answer,
    Loss,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub(super) enum Post {
    #[default]
    Solo,
    Point,
    Wing(Vec2),
    Overwatch(Vec2),
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum Formation {
    #[default]
    Advance,
    Pinch,
    Surround,
    Screen,
}

#[derive(Default)]
pub(super) struct Squad {
    formation: Formation,
    // Estimating an escape route changes approach lanes, never a locked aim.
    escape: Vec2,
    assigned_escape: Vec2,
    strafe: f32,
    high: bool,
    shielded: Option<u32>,
    point: Option<u32>,
    members: usize,
    rethink: f32,
    hold: f32,
    radio: f32,
    reply: Option<(u32, f32)>,
    pub report: Option<Vec3>,
    last_strike: Option<u32>,
    pub follow: Option<u32>,
    window: f32,
    spacing: f32,
}

impl Enemy {
    pub(super) fn awake(&self, sentry: bool) -> bool {
        self.hp > 0 && self.forming <= 0. && !(sentry && self.kind == Kind::Ice && self.id == 1)
    }

    fn signal(&mut self, call: Call, events: &mut Vec<EventFx>) {
        self.calling = 1.;
        events.push(EventFx::Pack(self.center(), call));
    }

    fn bid(&self, target: Vec3) -> f32 {
        let rank = match self.kind {
            Kind::Boss => 18.,
            Kind::Ice => 8.,
            Kind::Widow => 2.,
            Kind::Wraith => 4.,
        };
        rank + if self.visible { 5. } else { 0. }
            - self.pos.xz().distance(target.xz()) * 0.43
            - if self.exposed() { 6. } else { 0. }
            - if self.stagger > 0. || self.relief > 0. {
                10.
            } else {
                0.
            }
    }
}

impl Game {
    // Take one snapshot before anyone moves. A report can steer a hidden
    // ally toward a sighting, but only personal sight can authorize a hit.
    pub(super) fn assemble(&mut self, dt: f32) {
        let dormant = self.circuit.chapter == 1 && !self.circuit.open.contains(&true);
        let layout = self.circuit.layout();
        let mut count = 0;
        let mut sighted = false;
        for e in &mut self.enemies {
            e.calling = (e.calling - dt / 0.65).max(0.);
            e.relief = (e.relief - dt).max(0.);
            if !e.awake(dormant) {
                e.post = Post::Solo;
                e.visible = false;
                e.awareness = 0.;
                continue;
            }
            count += 1;
            e.visible = sightline(layout, e.pos.xz(), self.pos.xz());
            sighted |= e.visible;
        }
        let squad = &mut self.squad;
        squad.report = (count > 1 && sighted).then_some(self.pos);
        for e in &mut self.enemies {
            if !e.awake(dormant) {
                continue;
            }
            let confidence = if e.visible {
                1.
            } else if squad.report.is_some() {
                0.66
            } else if self.trail.fire > 0.37 && e.pos.distance(self.pos) < 17. {
                0.51
            } else {
                0.
            };
            e.awareness += (confidence - e.awareness).clamp(-0.44 * dt, 4.8 * dt);
        }
        squad.radio -= dt;
        squad.rethink -= dt;
        squad.hold -= dt;
        squad.spacing -= dt;
        squad.window -= dt;
        if squad.window <= 0.
            || count < 2
            || !sighted
            || squad.follow.is_some_and(|id| {
                !self
                    .enemies
                    .iter()
                    .any(|e| e.id == id && e.visible && e.stagger == 0.)
            })
        {
            squad.follow = None;
        }
        let active = |e: &&Enemy| e.awake(dormant);
        let loss = squad
            .point
            .is_some_and(|id| !self.enemies.iter().any(|e| e.id == id && e.awake(dormant)));
        if loss {
            squad.reply = None;
            squad.follow = None;
            squad.spacing = squad.spacing.max(0.49);
            squad.hold = 0.;
            squad.rethink = 0.;
        }
        if count < 2 {
            if loss && let Some(e) = self.enemies.iter_mut().find(|e| e.awake(dormant)) {
                e.signal(Call::Loss, &mut self.events);
            }
            squad.point = None;
            squad.members = count;
            squad.reply = None;
            squad.escape = Vec2::ZERO;
            squad.assigned_escape = Vec2::ZERO;
            squad.high = false;
            squad.strafe = 0.;
            squad.shielded = None;
            squad.formation = Formation::Advance;
            for e in &mut self.enemies {
                e.post = Post::Solo;
                e.relief = 0.;
            }
            return;
        }
        if let Some((id, seconds)) = &mut squad.reply {
            *seconds -= dt;
            if *seconds <= 0. {
                if let Some(e) = self
                    .enemies
                    .iter_mut()
                    .find(|e| e.id == *id && e.awake(dormant) && e.stagger == 0. && e.surge <= 0.)
                {
                    e.signal(Call::Answer, &mut self.events);
                }
                squad.reply = None;
            }
        }
        // A single step or dash cannot trigger a surround. Sustained lateral
        // movement builds confidence. Reversing or hiding drains it.
        let right = vec2(self.yaw.cos(), -self.yaw.sin());
        let lateral = if sighted {
            (self.trail.velocity.xz().dot(right) / 8.6).clamp(-1., 1.)
        } else {
            0.
        };
        squad.strafe += (lateral - squad.strafe) * (1. - (-dt * 2.1).exp());
        if squad.members == count && squad.rethink > 0. && !loss {
            return;
        }
        squad.rethink = 0.18;
        let first = squad.members < 2;
        let resized = squad.members != count;
        squad.members = count;
        let previous = squad
            .point
            .and_then(|id| self.enemies.iter().find(|e| e.id == id));
        let target = squad
            .report
            .or_else(|| previous.map(|e| e.mind.last))
            .unwrap_or_else(|| self.enemies.iter().find(active).unwrap().mind.last);
        let compromised = previous.is_some_and(|p| p.stagger > 0. || p.exposed() || p.relief > 0.);
        let wound = previous.filter(|e| {
            sighted
                && e.exposed()
                && e.surge <= 0.
                && e.windup <= 0.
                && self
                    .enemies
                    .iter()
                    .filter(active)
                    .any(|ally| !ally.exposed() && ally.stagger <= 0. && ally.surge <= 0.)
        });
        let primary = previous.map_or(Vec2::Y, |p| (p.pos - target).xz().normalize_or(Vec2::Y));
        let pressure = self.habits.caution;
        let bias = self.habits.dodge_bias;
        squad.high = sighted && self.habits.height > 0.45;
        if sighted {
            let projected = if squad.strafe.abs() > 0.58 {
                squad.strafe
            } else {
                bias
            };
            squad.escape = right * (4.7 * projected);
        }
        let score = |e: &Enemy| {
            let mut value = e.bid(target);
            if Some(e.id) == squad.point && !compromised && squad.hold > 0. {
                value += 8.;
            }
            if squad.high && e.kind == Kind::Wraith {
                value += 10.;
            }
            if let Some(ally) = wound {
                if e.id == ally.id {
                    value -= 14.;
                } else if !e.exposed() {
                    // Favor a replacement already between the injured actor and the player.
                    let screen = target.xz().lerp(ally.pos.xz(), 0.62);
                    value += 8. - (e.pos.xz().distance(screen) * 0.58).min(7.);
                }
            }
            value
        };
        let point = self
            .enemies
            .iter()
            .filter(active)
            .max_by(|a, b| score(a).total_cmp(&score(b)).then_with(|| b.id.cmp(&a.id)))
            .unwrap();
        let id = point.id;
        let changed = squad.point != Some(id);
        let injured = wound.filter(|e| e.id != id).map(|e| e.id);
        let forward = (point.pos - target).xz().normalize_or(primary);
        let center = point.center();
        let desired =
            if injured.is_some() || (squad.shielded.is_some() && squad.hold > 0. && !changed) {
                Formation::Screen
            } else if sighted && squad.strafe.abs() > 0.58 {
                Formation::Surround
            } else if sighted && (bias.abs() > 0.36 || pressure > 0.58 || squad.high) {
                Formation::Pinch
            } else {
                Formation::Advance
            };
        // Give the group time to actually reach its posts. Do not mirror lanes
        // back and forth with every mouse movement.
        let reacted = squad.hold < 1.3
            && (desired != squad.formation || squad.assigned_escape.dot(squad.escape) < -3.);
        if changed || resized || squad.hold <= 0. || reacted {
            squad.point = Some(id);
            squad.formation = desired;
            squad.assigned_escape = squad.escape;
            squad.shielded = if desired == Formation::Screen {
                injured.or(squad.shielded)
            } else {
                None
            };
            squad.hold = match desired {
                Formation::Advance => 2.7,
                Formation::Pinch => 2.25,
                Formation::Surround => 1.95,
                Formation::Screen => 1.62,
            };
            let mut others: Vec<_> = self
                .enemies
                .iter_mut()
                .filter(|e| e.awake(dormant) && e.id != id)
                .collect();
            squad.assign(&mut others, target.xz(), forward);
            let leader = self.enemies.iter_mut().find(|e| e.id == id).unwrap();
            leader.post = Post::Point;
            if loss {
                leader.signal(Call::Loss, &mut self.events);
                squad.radio = 3.;
            } else if sighted && squad.radio <= 0. && (first || changed || squad.radio < -2.) {
                leader.signal(Call::Rally, &mut self.events);
                let peer = self
                    .enemies
                    .iter()
                    .filter(active)
                    .filter(|e| e.id != id && e.surge <= 0.)
                    .max_by(|a, b| {
                        a.pos
                            .distance_squared(center)
                            .total_cmp(&b.pos.distance_squared(center))
                            .then_with(|| b.id.cmp(&a.id))
                    });
                squad.reply = peer.map(|e| (e.id, 0.39));
                squad.radio = 5.1;
            }
        }
    }

    pub(super) fn commit(&mut self, choice: Option<(usize, f32)>) {
        let Some((index, _)) = choice else {
            return;
        };
        let e = &mut self.enemies[index];
        e.windup = 0.001;
        e.mind.aim = None;
        e.choose_style(self.pos, self.yaw, &self.habits, self.neural.active);
        let cue = e.cue();
        self.events.push(EventFx::Warning(e.center(), cue));
        let squad = &mut self.squad;
        squad.last_strike = Some(e.id);
        let paired = squad.follow.take() == Some(e.id);
        let style = e.style;
        let source = e.id;
        let space = match cue {
            Cue::Focus => 0.68,
            Cue::Volley | Cue::Nova => 0.81,
            Cue::Skitter => 0.72,
            _ => 0.56,
        };
        let breathing = if self.hp <= 35 || !self.mission.director.allow() {
            0.27
        } else {
            0.
        };
        // Let a coordinated pair breathe. Space the next warning further
        // apart when a live projectile is about to cross the player's path.
        let incoming = self.bolts.iter().any(|bolt| {
            if bolt.flavor == Flavor::Return {
                return false;
            }
            let to = self.pos - bolt.pos;
            let time = to.dot(bolt.vel) / bolt.vel.length_squared().max(0.001);
            (0.0..0.64).contains(&time) && (to - bolt.vel * time).length_squared() < 3.24
        });
        let beat = 0.14 * f32::from(paired) + 0.17 * f32::from(incoming);
        let floor = match style {
            Style::Rush => 1.13,
            Style::Scythe => 0.88,
            Style::Spiral => 0.89,
            Style::Quake => 1.58,
            Style::Standard => 0.47,
        };
        squad.spacing = ((space + beat + breathing) / self.neural.aggression().sqrt())
            .max(floor + breathing * 0.5);
        // Keep the gap even when a fresh reinforcement arrives mid-attack.
        if squad.members < 2 {
            return;
        }
        let ranged = matches!(cue, Cue::Focus | Cue::Volley | Cue::Nova);
        let projected = self.pos.xz() + squad.escape;
        // A reservation only gives priority once the partner earns a valid
        // attack. Use a ground partner on the escape side after covering fire.
        let cost = |ally: &Enemy| {
            let reach = match ally.kind {
                Kind::Widow => 7.8,
                Kind::Wraith => 25.,
                Kind::Ice => 2.05,
                Kind::Boss => 3.25,
            };
            let distance = ally.pos.xz().distance(projected);
            let same = if (ally.kind == Kind::Wraith) == ranged {
                1.45
            } else {
                0.
            };
            let protected = if Some(ally.id) == squad.shielded {
                2.
            } else {
                0.
            };
            let angle = (ally.pos - self.pos)
                .xz()
                .normalize_or_zero()
                .dot(squad.escape);
            let placement = if ally.kind == Kind::Wraith {
                angle * 0.12
            } else {
                -angle * 0.14
            };
            ally.recovery.max(0.) + (distance - reach).max(0.) / 4.5 + same + protected + placement
        };
        squad.follow = self
            .enemies
            .iter()
            .filter(|a| {
                a.id != source
                    && a.visible
                    && a.stagger <= 0.
                    && a.windup == 0.
                    && a.lunge == Vec2::ZERO
                    && a.surge <= 0.
            })
            .min_by(|a, b| cost(a).total_cmp(&cost(b)).then_with(|| a.id.cmp(&b.id)))
            .map(|e| e.id);
        squad.window = squad.spacing + 0.78;
    }
}

impl Squad {
    fn assign(&self, others: &mut [&mut Enemy], target: Vec2, forward: Vec2) {
        let flank = forward.perp();
        let escape = self.escape.normalize_or(flank);
        let offset = |e: &Enemy| (e.pos.xz() - target).dot(flank);
        let order = |e: &Enemy| {
            if self.formation == Formation::Pinch {
                let side = (e.pos.xz() - target).dot(escape);
                if e.kind == Kind::Wraith { side } else { -side }
            } else {
                offset(e)
            }
        };
        others.sort_by(|a, b| order(a).total_cmp(&order(b)).then_with(|| a.id.cmp(&b.id)));
        let n = others.len();
        let mut air = 0;
        let mut ground = 0;
        for (i, e) in others.iter_mut().enumerate() {
            let side = match (2 * i + 1).cmp(&n) {
                std::cmp::Ordering::Greater => 1.,
                std::cmp::Ordering::Less => -1.,
                _ if offset(e).abs() > 0.25 => offset(e).signum(),
                _ if e.id.is_multiple_of(2) => 1.,
                _ => -1.,
            };
            let flying = e.kind == Kind::Wraith;
            let lane = match self.formation {
                Formation::Advance => flank * side,
                Formation::Screen if self.shielded == Some(e.id) => {
                    e.relief = e.relief.max(1.24);
                    (forward + flank * side).normalize_or(flank)
                }
                Formation::Screen => flank * side,
                Formation::Surround if n == 1 => (escape - forward * 0.72).normalize_or(flank),
                Formation::Surround => {
                    let angle = -std::f32::consts::TAU * (i + 1) as f32 / (n + 1) as f32;
                    forward.rotate(Vec2::from_angle(angle))
                }
                Formation::Pinch => {
                    // A second airborne ally takes the other side. The first
                    // flanker intercepts the player's preferred exit.
                    let rank = if flying {
                        air += 1;
                        air
                    } else {
                        ground += 1;
                        ground
                    };
                    let reverse = (rank % 2 == 1) == flying;
                    let bearing = if reverse { -escape } else { escape };
                    (bearing - forward * if flying { -0.36 } else { 0.22 })
                        .normalize_or(flank * side)
                }
            };
            e.post = if flying {
                Post::Overwatch(lane)
            } else {
                Post::Wing(lane)
            };
        }
    }

    pub(super) fn recover(&mut self, hp: i32) -> bool {
        if self.members < 2 {
            return false;
        }
        self.spacing = self.spacing.max(if hp <= 45 { 0.93 } else { 0.72 });
        true
    }
    // Every candidate has already passed sight, range, posture and cooldown checks.
    pub(super) fn offer(
        &self,
        choice: &mut Option<(usize, f32)>,
        i: usize,
        e: &Enemy,
        guard: bool,
    ) {
        if self.spacing > 0. || e.surge > 0. {
            return;
        }
        let ranged = e.kind == Kind::Wraith;
        let mut score = match e.kind {
            Kind::Boss => 5.,
            Kind::Wraith if guard => 0.,
            Kind::Wraith => 3.,
            Kind::Widow => 2.,
            Kind::Ice => 2.5,
        };
        if self.high && ranged {
            score += 2.;
        }
        if self.shielded == Some(e.id) {
            score -= 2.;
        }
        if self.follow == Some(e.id) {
            score += 5.;
        }
        if self.last_strike == Some(e.id) {
            score -= 4.;
        }
        if self.last_strike.is_none() && ranged && !guard {
            score += 1.;
        }
        if guard && !ranged {
            score += 1.;
        }
        // Only reachable, cooldown-ready actors submit offers. Their wait
        // eventually outweighs role preference and reservations.
        score += (-e.recovery).max(0.);
        if choice.is_none_or(|(_, other)| score > other) {
            *choice = Some((i, score));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(positions: &[(Kind, Vec3)]) -> Game {
        let mut g = Game::new();
        g.enemies.clear();
        for &(k, p) in positions {
            g.spawn(k, p);
        }
        g.events.clear();
        g
    }
    #[test]
    fn point_and_wings_take_different_lanes_and_replace_a_casualty() {
        let mut g = group(&[
            (Kind::Ice, vec3(0., 0., 7.)),
            (Kind::Ice, vec3(-1.5, 0., 2.)),
            (Kind::Ice, vec3(1.5, 0., 2.)),
            (Kind::Wraith, vec3(3., 3., 1.)),
        ]);
        g.foes(0.01);
        assert_eq!(g.enemies[0].post, Post::Point);
        assert!(matches!(g.enemies[1].post,Post::Wing(v) if v.x<0.));
        assert!(matches!(g.enemies[2].post,Post::Wing(v) if v.x>0.));
        assert!(matches!(g.enemies[3].post, Post::Overwatch(_)));
        for _ in 0..40 {
            g.foes(0.012);
        }
        let calls: Vec<_> = g
            .events
            .iter()
            .filter_map(|ev| match ev {
                EventFx::Pack(pos, c) => Some((*pos, *c)),
                _ => None,
            })
            .collect();
        assert_eq!((calls[0].1, calls[1].1), (Call::Rally, Call::Answer));
        assert!(calls[0].0.distance(calls[1].0) > 3.);
        let previous = g.enemies.remove(0).id;
        g.foes(0.01);
        assert_ne!(g.squad.point, Some(previous));
        assert_eq!(
            g.enemies.iter().filter(|e| e.post == Post::Point).count(),
            1
        );
        assert!(matches!(
            g.events.last(),
            Some(EventFx::Pack(_, Call::Loss))
        ));
    }
    #[test]
    fn hidden_allies_follow_a_report_but_cannot_shoot_through_cover() {
        let mut g = group(&[
            (Kind::Wraith, vec3(8., 3., 3.)),
            (Kind::Ice, vec3(2., 0., 11.)),
        ]);
        g.pos.x = 8.;
        g.enemies[0].recovery = 0.;
        g.foes(0.01);
        assert_eq!(g.enemies[0].mind.last, g.pos);
        assert!(!g.enemies[0].visible);
        assert_eq!(g.enemies[0].windup, 0.);
        let reported = g.pos;
        g.enemies[1].pos = vec3(8., 0., 2.);
        g.pos.x = 9.;
        for _ in 0..190 {
            for e in &mut g.enemies {
                e.stagger = 0.1;
            }
            g.foes(0.01);
        }
        assert!(g.squad.report.is_none());
        assert_eq!(g.enemies[0].mind.last, reported);
        assert!(g.bolts.is_empty());
        g.trail.fire = 0.4;
        g.foes(0.01);
        assert_eq!(g.enemies[0].mind.last, g.pos);
    }
    #[test]
    fn a_volley_sets_up_a_flank_without_skipping_the_widows_tell() {
        let mut g = group(&[
            (Kind::Wraith, vec3(-4., 3., 2.)),
            (Kind::Wraith, vec3(4., 3., 2.)),
            (Kind::Widow, vec3(5., 0., 10.)),
        ]);
        for e in &mut g.enemies {
            e.recovery = 0.;
        }
        g.foes(0.01);
        assert_eq!(g.squad.follow, Some(g.enemies[2].id));
        assert_eq!(g.enemies[2].windup, 0.);
        assert!(matches!(
            g.events.last(),
            Some(EventFx::Warning(_, Cue::Focus))
        ));
        g.events.clear();
        for _ in 0..72 {
            g.foes(0.01);
        }
        assert!(g.enemies[2].windup > 0. && g.enemies[2].windup < 0.2);
        assert!(matches!(
            g.events.last(),
            Some(EventFx::Warning(_, Cue::Skitter))
        ));
        assert_eq!(g.hp, 100);
    }

    #[test]
    fn clustered_attackers_space_warnings_even_in_collapse() {
        for rate in [30, 60, 144] {
            let mut g = group(&[-1.7, -0.55, 0.55, 1.7].map(|x| (Kind::Ice, vec3(x, 0., 8.))));
            g.neural.active = true;
            let mut last = -1.;
            let mut warnings = 0;
            for _ in 0..(rate * 8) {
                g.step(InputFrame::default(), 1. / rate as f32);
                for evt in &g.events {
                    if matches!(evt, EventFx::Warning(_, _)) {
                        assert!(g.time - last > 0.36);
                        last = g.time;
                        warnings += 1;
                    }
                }
            }
            assert!(warnings >= 4 && g.hp < 100);
        }
    }

    #[test]
    fn habitual_dodges_reverse_the_pincer_and_air_cover() {
        for sign in [-1., 1.] {
            let mut g = group(&[
                (Kind::Ice, vec3(0., 0., 7.)),
                (Kind::Widow, vec3(2., 0., 4.)),
                (Kind::Wraith, vec3(-3., 3., 2.)),
            ]);
            g.habits.dodge_bias = 0.9 * sign;
            g.assemble(0.01);
            assert_eq!(g.squad.formation, Formation::Pinch);
            assert!(matches!(g.enemies[1].post,Post::Wing(v) if v.x*sign>0.8));
            assert!(matches!(g.enemies[2].post,Post::Overwatch(v) if v.x*sign< -0.8));
            let first = g.enemies[1].post;
            g.habits.dodge_bias = -0.9 * sign;
            g.assemble(0.2);
            assert_eq!(first, g.enemies[1].post);
            for _ in 0..7 {
                g.assemble(0.2);
            }
            assert!(matches!(g.enemies[1].post,Post::Wing(v) if v.x*sign< -0.8));
        }
    }

    #[test]
    fn sustained_strafe_posts_an_interceptor_beyond_the_player_at_all_frame_rates() {
        for hz in [30, 60, 144] {
            let mut g = group(&[
                (Kind::Ice, vec3(0., 0., 7.)),
                (Kind::Ice, vec3(1., 0., 2.)),
                (Kind::Ice, vec3(-2., 0., 2.)),
                (Kind::Ice, vec3(3., 0., 2.)),
            ]);
            let dt = 1. / hz as f32;
            g.trail.velocity = Vec3::X * 8.6;
            for _ in 0..hz / 5 {
                g.assemble(dt);
            }
            assert_eq!(g.squad.formation, Formation::Advance);
            for _ in 0..hz * 2 {
                g.assemble(dt);
            }
            assert_eq!(g.squad.formation, Formation::Surround);
            let lanes: Vec<_> = g
                .enemies
                .iter()
                .filter_map(|e| {
                    if let Post::Wing(v) = e.post {
                        Some(v)
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(lanes.len(), 3);
            assert!(lanes.iter().any(|v| v.y > 0.9));
            assert!(lanes.iter().any(|v| v.x > 0.9));
            assert!(lanes.iter().any(|v| v.x < -0.9));
        }
    }

    #[test]
    fn an_exposed_leader_yields_to_an_ally_and_signals_expire() {
        let mut g = group(&[
            (Kind::Ice, vec3(0., 0., 7.)),
            (Kind::Ice, vec3(2., 0., 2.)),
            (Kind::Wraith, vec3(-1., 3., -1.)),
        ]);
        g.assemble(0.01);
        assert_eq!(g.enemies[0].calling, 1.);
        let leader = g.enemies[0].id;
        g.enemies[0].hp = 14;
        for _ in 0..4 {
            g.assemble(0.11);
        }
        assert_eq!(g.squad.shielded, Some(leader));
        assert_eq!(g.squad.formation, Formation::Screen);
        assert_eq!(g.enemies[1].post, Post::Point);
        assert!(g.enemies[0].relief > 0.7);
        assert!(g.enemies[2].calling > 0.8);
        for _ in 0..19 {
            g.assemble(0.1);
        }
        assert_eq!(g.squad.shielded, None);
        assert!(
            g.enemies
                .iter()
                .all(|e| e.calling == 0. && e.awareness > 0.98)
        );
    }

    #[test]
    fn reservations_track_escape_without_skipping_spacing_or_recovery() {
        for sign in [-1., 1.] {
            let mut g = group(&[
                (Kind::Wraith, vec3(0., 3., 2.)),
                (Kind::Ice, vec3(-4., 0., 7.)),
                (Kind::Ice, vec3(4., 0., 7.)),
            ]);
            g.habits.dodge_bias = 0.95 * sign;
            g.assemble(0.01);
            g.enemies[0].ranged = true;
            g.commit(Some((0, 1.)));
            let chosen = if sign < 0. { 1 } else { 2 };
            assert_eq!(g.squad.follow, Some(g.enemies[chosen].id));
            let mut choice = None;
            g.squad
                .offer(&mut choice, chosen, &g.enemies[chosen], false);
            assert!(choice.is_none());
            g.squad.spacing = 0.;
            let waiting = 3 - chosen;
            g.enemies[waiting].recovery = -12.;
            g.enemies[chosen].recovery = 0.;
            for i in [chosen, waiting] {
                g.squad.offer(&mut choice, i, &g.enemies[i], false);
            }
            assert_eq!(choice.unwrap().0, waiting);
            g.enemies[chosen].stagger = 0.7;
            g.assemble(0.01);
            assert_eq!(g.squad.follow, None);
        }
    }

    #[test]
    fn pending_bolts_extend_the_gap_and_reinforcements_honor_it() {
        fn delay(flavor: Flavor) -> f32 {
            let mut g = group(&[(Kind::Ice, vec3(0., 0., 10.5))]);
            g.assemble(0.01);
            g.bolts.push(Bolt {
                id: 99,
                pos: g.pos - Vec3::Z * 3.,
                vel: Vec3::Z * 10.,
                flavor,
            });
            g.commit(Some((0, 1.)));
            g.spawn(Kind::Wraith, vec3(2., 3., 0.));
            g.assemble(0.01);
            let mut choice = None;
            g.squad.offer(&mut choice, 1, &g.enemies[1], false);
            assert!(choice.is_none());
            g.squad.spacing
        }
        assert!(delay(Flavor::Flux) > delay(Flavor::Return) + 0.12);
    }
}
