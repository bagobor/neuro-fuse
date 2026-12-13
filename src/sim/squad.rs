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

#[derive(Default)]
pub(super) struct Squad {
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
    // Take one snapshot before anyone moves. An ally can relay a sighting
    // behind a pillar, but only the attacker's own sight can authorize a hit.
    pub(super) fn assemble(&mut self, dt: f32) {
        let dormant = self.circuit.chapter == 1 && !self.circuit.open.contains(&true);
        let layout = self.circuit.layout();
        let mut count = 0;
        let mut sighted = false;
        for e in &mut self.enemies {
            e.relief = (e.relief - dt).max(0.);
            if !e.awake(dormant) {
                e.post = Post::Solo;
                e.visible = false;
                continue;
            }
            count += 1;
            e.visible = sightline(layout, e.pos.xz(), self.pos.xz());
            sighted |= e.visible;
        }
        let squad = &mut self.squad;
        squad.report = (count > 1 && sighted).then_some(self.pos);
        squad.radio -= dt;
        squad.rethink -= dt;
        squad.hold -= dt;
        squad.spacing -= dt;
        squad.window -= dt;
        if squad.window <= 0. || count < 2 || !sighted {
            squad.follow = None;
        }
        let active = |e: &&Enemy| e.awake(dormant);
        let previous = squad
            .point
            .and_then(|id| self.enemies.iter().find(|e| e.id == id));
        let loss = squad.point.is_some() && previous.is_none();
        if loss {
            squad.reply = None;
            squad.follow = None;
            squad.spacing = squad.spacing.max(0.49);
            squad.hold = 0.;
            squad.rethink = 0.;
        }
        if count < 2 {
            if loss && let Some(e) = self.enemies.iter().find(active) {
                self.events.push(EventFx::Pack(e.center(), Call::Loss));
            }
            squad.point = None;
            squad.members = count;
            squad.reply = None;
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
                    .iter()
                    .filter(active)
                    .find(|e| e.id == *id && e.stagger == 0.)
                {
                    self.events.push(EventFx::Pack(e.center(), Call::Answer));
                }
                squad.reply = None;
            }
        }
        let compromised = previous.is_some_and(|p| p.stagger > 0. || p.exposed() || p.relief > 0.);
        if squad.members == count && squad.rethink > 0. && !loss {
            return;
        }
        squad.rethink = 0.18;
        let first = squad.members < 2;
        squad.members = count;
        // Look only at the last reported position if the whole group loses sight.
        let target = squad
            .report
            .or_else(|| previous.map(|e| e.mind.last))
            .unwrap_or_else(|| self.enemies.iter().find(active).unwrap().mind.last);
        let score = |e: &Enemy| {
            e.bid(target)
                + if Some(e.id) == squad.point && !compromised && squad.hold > 0. {
                    8.
                } else {
                    0.
                }
        };
        let point = self
            .enemies
            .iter()
            .filter(active)
            .max_by(|a, b| score(a).total_cmp(&score(b)).then_with(|| b.id.cmp(&a.id)))
            .unwrap();
        let id = point.id;
        let changed = squad.point != Some(id);
        let axis = (point.pos - target).xz().normalize_or(Vec2::Y).perp();
        let center = point.center();
        if changed
            || squad.hold <= 0.
            || self
                .enemies
                .iter()
                .filter(active)
                .any(|e| e.post == Post::Solo)
        {
            squad.point = Some(id);
            squad.hold = 2.7;
            // Match current positions to opposite lanes. A tie goes to the
            // same monster regardless of the order in the entity vector.
            let mut others: Vec<_> = self
                .enemies
                .iter_mut()
                .filter(|e| e.awake(dormant) && e.id != id)
                .collect();
            let offset = |e: &Enemy| (e.pos - target).xz().dot(axis);
            others.sort_by(|a, b| {
                offset(a)
                    .total_cmp(&offset(b))
                    .then_with(|| a.id.cmp(&b.id))
            });
            let n = others.len();
            for (i, e) in others.into_iter().enumerate() {
                let side = match (2 * i + 1).cmp(&n) {
                    std::cmp::Ordering::Greater => 1.,
                    std::cmp::Ordering::Less => -1.,
                    _ if offset(e).abs() > 0.25 => offset(e).signum(),
                    _ if e.id.is_multiple_of(2) => 1.,
                    _ => -1.,
                };
                let lane = axis * side;
                e.post = if e.kind == Kind::Wraith {
                    Post::Overwatch(lane)
                } else {
                    Post::Wing(lane)
                };
            }
            for e in &mut self.enemies {
                if e.id == id {
                    e.post = Post::Point;
                }
            }
        }
        if loss {
            self.events.push(EventFx::Pack(center, Call::Loss));
            squad.radio = 3.;
        } else if sighted && squad.radio <= 0. && (first || changed || squad.radio < -2.) {
            let peer = self
                .enemies
                .iter()
                .filter(active)
                .filter(|e| e.id != id)
                .max_by(|a, b| {
                    a.pos
                        .distance_squared(center)
                        .total_cmp(&b.pos.distance_squared(center))
                });
            if let Some(e) = peer {
                self.events.push(EventFx::Pack(center, Call::Rally));
                squad.reply = Some((e.id, 0.39));
                squad.radio = 5.1;
            }
        }
    }

    pub(super) fn commit(&mut self, choice: Option<(usize, f32)>) {
        let Some((index, _)) = choice else { return };
        let e = &mut self.enemies[index];
        e.windup = 0.001;
        e.mind.aim = None;
        let cue = e.cue();
        self.events.push(EventFx::Warning(e.center(), cue));
        self.squad.last_strike = Some(e.id);
        if self.squad.members > 1 {
            // A ranged cue opens the approach. Give the player time to react
            // before the next strike, especially at low health.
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
            self.squad.spacing = (space + breathing) / self.neural.aggression().sqrt();
            // Pair pressure from the air with an approach on the ground. This
            // reservation changes priority only. Never bypass range or recovery.
            let air = matches!(cue, Cue::Volley | Cue::Nova | Cue::Focus);
            let source = e.id;
            let cost = |ally: &Enemy| {
                let distance = ally.pos.xz().distance(self.pos.xz());
                let reach = match ally.kind {
                    Kind::Widow => 7.8,
                    Kind::Wraith => 25.,
                    Kind::Ice => 2.05,
                    Kind::Boss => 3.25,
                };
                ally.recovery.max(0.) + (distance - reach).max(0.) / 4.5
            };
            self.squad.follow = self
                .enemies
                .iter()
                .filter(|a| {
                    a.id != source
                        && a.visible
                        && a.stagger <= 0.
                        && a.windup == 0.
                        && a.lunge == Vec2::ZERO
                        && (a.kind == Kind::Wraith) != air
                })
                .min_by(|a, b| cost(a).total_cmp(&cost(b)).then_with(|| a.id.cmp(&b.id)))
                .map(|e| e.id);
            self.squad.window = self.squad.spacing + 0.78;
        }
    }
}

impl Squad {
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
        if self.spacing > 0. {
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
        score += (-e.recovery).clamp(0., 4.);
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
}
