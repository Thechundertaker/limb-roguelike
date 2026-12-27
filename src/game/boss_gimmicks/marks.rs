//! Blows that are marked one turn ahead: a dinosaur's charge, a dragon's
//! breath and the stars that fall in a celestial's temple.
//!
//! The marks go up at the end of one of the player's turns and the blow falls
//! at the end of the next, so the player has one turn to get off them. There
//! is always a tile within a step that is safe (`way_out`), or the boss waits.
//! A blow spares the boss and whoever fights for it. All numbers are GUESS.
//!
//! Hooks: `gimmick_tick`, `rules_ai_act` (`boss_goes_its_way`).

use super::*;
use crate::status::{Status, StatusKind};

/// Turns of the fight from one mark to the next.
/// (Charges need time between them for the boss to come back and fight.)
pub const CHARGE_EVERY: u32 = 10;
pub const BREATH_EVERY: u32 = 7;
pub const STARS_EVERY: u32 = 5;
/// What a charge does to whoever it hits, besides the damage.
const CHARGE_KNOCKS: i32 = 2;
/// Turns a boss is stunned that ran into the arena's wall.
pub const CHARGE_STUN: i32 = 2;
/// How far breath reaches, and half its angle in degrees.
pub const BREATH_REACH: i32 = 7;
const BREATH_HALF_ANGLE: f32 = 30.0;
/// How far, in degrees, breath may be aimed past the player so that they
/// have somewhere to step.
const BREATH_ASIDE: [f32; 7] = [0.0, 8.0, -8.0, 16.0, -16.0, 24.0, -24.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Blow {
    Charge,
    Breath,
    Stars,
}

/// Where a blow is about to fall.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    pub blow: Blow,
    /// A charge's tiles are in the order it runs over them.
    pub tiles: Vec<(i32, i32)>,
    /// Where the boss stood: knocked away from there, it has to start again.
    from: (i32, i32),
}

impl Blow {
    fn every(self) -> u32 {
        match self {
            Blow::Charge => CHARGE_EVERY,
            Blow::Breath => BREATH_EVERY,
            Blow::Stars => STARS_EVERY,
        }
    }

    /// Damage of one hit on floor `depth`, and how many parts it hits.
    pub fn damage(self, depth: u32) -> ((i32, i32), usize) {
        let d = depth as i32;
        match self {
            Blow::Charge => ((5 + d, 9 + 2 * d), 1),
            Blow::Breath => ((3 + d / 2, 5 + d), 3),
            Blow::Stars => ((3 + d / 2, 6 + d), 1),
        }
    }

    /// Whether the boss does it with its own body, and so stands still for it.
    fn is_bodily(self) -> bool {
        self != Blow::Stars
    }

    /// For whoever points at a marked tile.
    pub fn warning(self) -> &'static str {
        match self {
            Blow::Charge => "It charges over here next turn",
            Blow::Breath => "Its breath hits here next turn",
            Blow::Stars => "A star falls here next turn",
        }
    }
}

/// The straight way from one tile through another and on to the first solid
/// tile, which is the last one given.
fn lane(map: &Map, from: (i32, i32), through: (i32, i32)) -> Vec<(i32, i32)> {
    let (dx, dy) = (through.0 - from.0, through.1 - from.1);
    let far = map.width.max(map.height);
    let end = (from.0 + dx * far, from.1 + dy * far);
    let mut out = Vec::new();
    for t in crate::map::line_between(from, end) {
        out.push(t);
        if map.is_solid(t) {
            break;
        }
    }
    out
}

/// The tiles of a cone of breath from `from`, towards `at` and `aside`
/// degrees past it, that nothing hides.
fn cone(map: &Map, from: (i32, i32), at: (i32, i32), aside: f32) -> Vec<(i32, i32)> {
    let angle = |t: (i32, i32)| ((t.1 - from.1) as f32).atan2((t.0 - from.0) as f32);
    let axis = angle(at) + aside.to_radians();
    let inside = |t: &(i32, i32)| {
        let (dx, dy) = ((t.0 - from.0) as f32, (t.1 - from.1) as f32);
        let near = *t != from && dx.hypot(dy) <= BREATH_REACH as f32 + 0.5;
        let off = (angle(*t) - axis).cos();
        near && off >= BREATH_HALF_ANGLE.to_radians().cos() && !map.is_solid(*t) && map.line_of_sight(from, *t)
    };
    let r = BREATH_REACH;
    (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (from.0 + dx, from.1 + dy))).filter(inside).collect()
}

/// The shapes stars fall in, each of which leaves the player at `me` a step
/// (or none) from a tile without one.
pub(in crate::game) const STAR_SHAPES: usize = 4;
pub(in crate::game) fn star_hits(shape: usize, me: (i32, i32), t: (i32, i32)) -> bool {
    let (dx, dy) = (t.0 - me.0, t.1 - me.1);
    match shape {
        // A great cross through the player.
        0 => dx == 0 || dy == 0,
        // Every other tile, the player's too.
        1 => (dx + dy).rem_euclid(2) == 0,
        // Two of every three columns.
        2 => dx.rem_euclid(3) != 1,
        // Rings round the player, who does best to stand still.
        _ => dx.abs().max(dy.abs()).rem_euclid(3) != 0,
    }
}

impl Game {
    /// The tiles the player sees that are about to be hit, and by what.
    pub fn blow_marks(&self) -> Option<(Blow, Vec<(i32, i32)>)> {
        let fight = self.boss.as_ref().filter(|b| b.phase == Phase::Fighting)?;
        let mark = fight.mark.as_ref()?;
        let seen = mark.tiles.iter().copied().filter(|t| self.in_view(*t) && !self.map.is_solid(*t));
        Some((mark.blow, seen.collect()))
    }

    /// The boss at `idx` readies a charge or its breath and does nothing else.
    pub(super) fn gathers_for_blow(&self, idx: usize) -> bool {
        self.boss
            .as_ref()
            .is_some_and(|b| b.id == self.actors[idx].id && b.mark.as_ref().is_some_and(|m| m.blow.is_bodily()))
    }

    /// Once per turn of the fight: the marked blow falls, or the next one is
    /// marked once it is time (`ready`).
    pub(super) fn blow_tick(&mut self, blow: Blow, ready: u32) {
        let Some(fight) = self.boss.as_mut() else { return };
        let (id, turn, mark) = (fight.id, fight.turns, fight.mark.take());
        // (Dead for now: it will rise again.)
        let Some(idx) = self.index_of(id) else { return };
        if let Some(mark) = mark {
            self.blow_falls(idx, &mark);
            return;
        }
        if turn < ready || self.actors[0].swallowed() {
            return;
        }
        let Some(tiles) = self.choose_marks(idx, blow) else { return };
        let from = self.actors[idx].pos;
        if let Some(fight) = self.boss.as_mut() {
            fight.mark = Some(Mark { blow, tiles, from });
            fight.gimmick = Gimmick::Marks { blow, ready: turn + blow.every() };
        }
        let name = self.actors[idx].name();
        self.message(match blow {
            Blow::Charge => format!("The {name} lowers its head to charge. Get out of its way!"),
            Blow::Breath => format!("The {name} draws a deep breath. Get out of its way!"),
            Blow::Stars => "The sky over the temple lights up: stars are about to fall!".to_string(),
        });
        self.cue_warning(cues::Warning::Status);
    }

    /// Where the blow would fall now, if the boss can deal it and the player
    /// can get away from it.
    fn choose_marks(&mut self, idx: usize, blow: Blow) -> Option<Vec<(i32, i32)>> {
        let (from, me) = (self.actors[idx].pos, self.actors[0].pos);
        if blow.is_bodily() && self.boss_is_kept_from_blow(idx) {
            return None;
        }
        let shapes: Vec<Vec<(i32, i32)>> = match blow {
            // From right next to the player too: it runs past one who steps aside.
            Blow::Charge => vec![lane(&self.map, from, me)],
            Blow::Breath if self.sees(idx, me) => {
                let cones = BREATH_ASIDE.iter().map(|aside| cone(&self.map, from, me, *aside));
                cones.filter(|c| c.contains(&me)).collect()
            }
            Blow::Breath => return None,
            Blow::Stars => {
                let first = self.rng.index(STAR_SHAPES);
                let open: Vec<(i32, i32)> =
                    self.rooms.get(ARENA)?.tiles().into_iter().filter(|t| !self.map.is_solid(*t)).collect();
                let shape = |n: usize| open.iter().copied().filter(|t| star_hits(n % STAR_SHAPES, me, *t)).collect();
                (first..first + STAR_SHAPES).map(shape).collect()
            }
        };
        shapes.into_iter().find(|tiles| self.way_out(tiles))
    }

    /// Whether the player can be off these tiles after one step.
    pub(in crate::game) fn way_out(&self, tiles: &[(i32, i32)]) -> bool {
        let me = self.actors[0].pos;
        let free = |t: (i32, i32)| self.can_step(0, t) && !self.occupied(t);
        !tiles.contains(&me)
            || DIRECTIONS.iter().map(|d| (me.0 + d.0, me.1 + d.1)).any(|t| !tiles.contains(&t) && free(t))
    }

    /// Whether the boss is in no state to charge or breathe.
    fn boss_is_kept_from_blow(&self, idx: usize) -> bool {
        let a = &self.actors[idx];
        a.swallowed()
            || self.is_hidden(a) // dug in
            || a.reactive.cocoon > 0
            || !a.rules.grab.held.is_empty()
            || a.status.list.iter().any(|s| s.kind.loses_turns())
    }

    fn blow_falls(&mut self, idx: usize, mark: &Mark) {
        if mark.blow.is_bodily() && (self.boss_is_kept_from_blow(idx) || self.actors[idx].pos != mark.from) {
            let name = self.actors[idx].name();
            let what = if mark.blow == Blow::Charge { "charge" } else { "breath" };
            self.message(format!("The {name}'s {what} comes to nothing."));
            return;
        }
        match mark.blow {
            Blow::Charge => self.charge(idx, &mark.tiles),
            Blow::Breath => {
                self.message(format!("The {} breathes out!", self.actors[idx].name()));
                self.hit_marked(idx, mark, "The breath hits");
            }
            Blow::Stars => {
                self.message("Stars fall on the temple!".to_string());
                self.hit_marked(idx, mark, "A star hits");
            }
        }
    }

    /// Everyone on the marked tiles is hit, but for the boss and its own.
    fn hit_marked(&mut self, boss: usize, mark: &Mark, what: &str) {
        let boss = self.actors[boss].id;
        let on_marks = |a: &&Actor| !a.swallowed() && mark.tiles.contains(&a.pos) && !self.both_for_boss(a.id, boss);
        let hit: Vec<u32> = self.actors.iter().filter(on_marks).map(|a| a.id).collect();
        for id in hit {
            self.blow_hits(boss, id, mark.blow, what);
        }
    }

    /// One creature is hit, by ids: either may be dead by now.
    fn blow_hits(&mut self, boss: u32, victim: u32, blow: Blow, what: &str) {
        let Some(b) = self.index_of(boss) else { return };
        let (source, element) = (self.actors[b].name(), self.actors[b].body.main_element());
        let ((low, high), parts) = blow.damage(self.depth);
        for _ in 0..parts {
            let Some(v) = self.index_of(victim).filter(|_| self.state == RunState::Playing) else { return };
            let Some(target) = self.random_part_by_size(v) else { return };
            let roll = self.rng.range(low, high);
            self.hit_from_outside(v, target, roll, element, (boss, source), what);
        }
    }

    /// The boss runs down the lane until something stops it.
    fn charge(&mut self, idx: usize, lane: &[(i32, i32)]) {
        let (boss, name) = (self.actors[idx].id, self.actors[idx].name());
        self.message(format!("The {name} charges!"));
        for t in lane {
            let there = self.actors.iter().find(|a| a.pos == *t && !a.swallowed()).map(|a| a.id);
            if let Some(victim) = there {
                self.blow_hits(boss, victim, Blow::Charge, "The charge hits");
                if self.state == RunState::Playing {
                    self.knock_back(boss, victim, CHARGE_KNOCKS);
                }
                return;
            }
            if matches!(self.map.tile(t.0, t.1), Tile::Pillar | Tile::Bone) {
                let what = self.map.tile(t.0, t.1).name().to_lowercase();
                self.open_arena_tile(*t);
                self.message(format!("The {name} smashes a {what} to pieces."));
                self.cue_shatter(*t);
                return;
            }
            if self.map.is_solid(*t) {
                self.run_into_wall(idx);
                return;
            }
            if !self.can_stand(idx, *t) || !self.may_enter(idx, *t) {
                return;
            }
            self.actors[idx].pos = *t;
        }
    }

    fn run_into_wall(&mut self, idx: usize) {
        let a = &mut self.actors[idx];
        let name = a.name();
        let source = name;
        a.status.add(Status {
            kind: StatusKind::Stun,
            power: 1,
            turns: CHARGE_STUN,
            source,
            part: None,
            fresh: true,
            uses: 0,
        });
        self.message(format!("The {name} runs into the wall and is stunned!"));
        self.cue_shatter(self.actors[idx].pos);
    }
}
