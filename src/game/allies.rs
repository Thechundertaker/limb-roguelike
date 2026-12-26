//! Player allies (build handoff section 2): brood young, stitched horrors and
//! freed prisoners (`prison`).
//!
//! An ally is a creature whose brood parent, stitcher or rescuer is the player
//! (`Actor::allied`). It and the player are never hostile to each other;
//! creatures treat it like the player. Its mind is its own (`ally_act`,
//! asked before temperament, leash and rally): stay near the player, fight
//! the nearest hostile it sees, else whatever the player last hit or what
//! last hit the player. Bumping an ally swaps places. Allies next to the
//! player on the stairs come along; the rest stay behind as ordinary
//! creatures. Their kills don't score, and nor does killing one.

use super::abilities::AbilityRow;
use super::natural_rules::BROOD_YOUNG;
use super::tier3::{STITCH_RANGE, STITCH_TURNS};
use super::*;
use crate::creatures::rules_b2::brood_threshold_hp;

/// Mulch each brood after the floor's free one costs. GUESS: half the
/// cheapest slot; tune in sims.
pub const BROOD_MULCH: u32 = 50;
/// How far an ally strays from the player with nothing to fight. GUESS
/// (handoff: "stay within 2 tiles of you").
pub const ALLY_FOLLOW: i32 = 2;
/// An ally only goes for a creature this close to the player, and only
/// fights while it is itself this close. GUESS.
pub const ALLY_FIGHT_RANGE: i32 = 5;
/// Most stitched horrors of the player's alive at once.
pub const MAX_PLAYER_HORRORS: usize = 1;

/// The player's ally state for the run.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct AllyState {
    /// The floor's free brood is spent (reset on each new floor).
    pub brood_used: bool,
    /// Whoever the player last hit, or who last hit the player, by id:
    /// what allies go for when they see nothing else to fight.
    pub mark: Option<u32>,
}

/// A brood effect's (pct, torso, young), through `WhenHurt` / `WhenStill`.
fn brood_of(e: ExtraEffect) -> Option<(i32, bool, Species)> {
    match e {
        ExtraEffect::Brood { pct, torso, young } => Some((pct, torso, young)),
        ExtraEffect::WhenHurt(_, inner) | ExtraEffect::WhenStill(inner) => brood_of(*inner),
        _ => None,
    }
}

impl Game {
    /// Turns until this row can be used again (None: ready or no wait).
    pub(super) fn ally_wait(&self, row: &AbilityRow) -> Option<u32> {
        let _ = row;
        None
    }

    /// Why this row can't be used now (None: usable).
    pub(super) fn ally_blocked(&self, row: &AbilityRow) -> Option<String> {
        match row.kind {
            AbilityKind::Brood => {
                if self.brood_tiles().is_empty() {
                    return Some("no room".to_string());
                }
                if self.allies.brood_used && self.mulch < BROOD_MULCH {
                    return Some(format!("need {BROOD_MULCH} mulch"));
                }
                None
            }
            AbilityKind::Stitch => {
                if self.count_horrors_of(PLAYER_ID) >= MAX_PLAYER_HORRORS {
                    return Some("your horror still lives".to_string());
                }
                if !self.stitch_parts_near() {
                    return Some(format!("need a loose head and torso within {STITCH_RANGE}"));
                }
                None
            }
            _ => None,
        }
    }

    /// Use this keyed row now; the turn cost like `player_action_cost`.
    pub(super) fn ally_use(&mut self, row: &AbilityRow) -> Result<Option<i32>, String> {
        match row.kind {
            AbilityKind::Brood => {
                let (_, _, young) = row.effect.and_then(brood_of).ok_or("You can't brood.")?;
                let paid = self.allies.brood_used;
                if self.spawn_young(young) == 0 {
                    return Err("There is no room to brood.".to_string());
                }
                if paid {
                    self.mulch -= BROOD_MULCH;
                } else {
                    self.allies.brood_used = true;
                }
                Ok(Some(TURN))
            }
            AbilityKind::Stitch => {
                self.stitch_horror().ok_or("There is no room to stitch.")?;
                Ok(Some(STITCH_TURNS * TURN))
            }
            _ => Err(format!("You can't {} yet.", row.kind.name())),
        }
    }

    /// Once per player turn: this file's Automatic abilities. Automatic
    /// brood is checked whenever the player is hurt (`ally_auto_brood`,
    /// through `scatter_brood`); here, stitching with no hostile in view.
    /// Returns the extra turns it took (`tick_player_abilities` ticks
    /// them, so statuses and regeneration run through the stitching).
    pub(super) fn ally_tick(&mut self) -> u64 {
        let auto =
            self.ability_rows().into_iter().find(|r| r.kind == AbilityKind::Stitch && r.mode == AbilityMode::Auto);
        let Some(row) = auto else { return 0 };
        if self.ally_blocked(&row).is_some() || !self.restless_enemies().is_empty() {
            return 0;
        }
        if self.stitch_horror().is_none() {
            return 0;
        }
        // The stitching takes its turns: this one and the rest.
        self.actors[0].energy -= (STITCH_TURNS - 1) * TURN;
        (STITCH_TURNS - 1) as u64
    }

    // ---- Brood ----

    /// Free tiles next to the player for young, at most `BROOD_YOUNG`.
    fn brood_tiles(&self) -> Vec<(i32, i32)> {
        let pos = self.actors[0].pos;
        DIRECTIONS
            .iter()
            .map(|(dx, dy)| (pos.0 + dx, pos.1 + dy))
            .filter(|p| self.map.is_walkable(p.0, p.1) && !self.occupied(*p))
            .take(BROOD_YOUNG)
            .collect()
    }

    /// Young of `species` on the free tiles next to the player, as allies.
    /// Returns how many hatched.
    fn spawn_young(&mut self, species: Species) -> usize {
        let tiles = self.brood_tiles();
        for p in &tiles {
            self.add_young(0, species, *p);
        }
        let n = tiles.len();
        if n > 0 {
            let name = species.name();
            self.message(if n == 1 {
                format!("A {name} hatches beside you.")
            } else {
                format!("{n} {name}s hatch beside you.")
            });
        }
        n
    }

    /// Automatic brood (hook in `scatter_brood` for the player): the first time
    /// on a floor the player is under the part's threshold, using only the
    /// floor's free brood (never mulch).
    pub(super) fn ally_auto_brood(&mut self) {
        if self.allies.brood_used || !self.actors[0].body.is_alive() || self.actors[0].swallowed() {
            return;
        }
        let rows = self.ability_rows();
        let Some((pct, torso, young)) = rows
            .iter()
            .filter(|r| r.kind == AbilityKind::Brood && r.mode == AbilityMode::Auto)
            .find_map(|r| r.effect.and_then(brood_of))
        else {
            return;
        };
        let a = &self.actors[0];
        let Some((hp, max)) = brood_threshold_hp(&a.body, torso, a.rules.b2.full_hp) else { return };
        if hp * 100 >= pct * max {
            return;
        }
        if self.spawn_young(young) > 0 {
            self.allies.brood_used = true;
        }
    }

    // ---- Stitch a horror ----

    /// A loose head and a loose torso both within `STITCH_RANGE` of the
    /// player.
    fn stitch_parts_near(&self) -> bool {
        let me = self.actors[0].pos;
        let near = |c: Category| {
            let fits = |p: &Part| p.category() == c && !p.is_alien();
            self.floor.iter().any(|(p, part)| fits(part) && distance(*p, me) <= STITCH_RANGE)
        };
        near(Category::Head) && near(Category::Structural)
    }

    /// Stitch the loose parts round the player into a horror of the
    /// player's (the lich's builder). Returns its id.
    fn stitch_horror(&mut self) -> Option<u32> {
        let me = self.actors[0].pos;
        self.make_horror(0, me)
    }

    // ---- Sides and score ----

    /// Hook in `strike_with` on a hit: remember what the player hit, or
    /// what hit the player, for the allies to go for.
    pub(super) fn ally_note_hit(&mut self, att: u32, def: u32) {
        let other = if att == PLAYER_ID {
            def
        } else if def == PLAYER_ID {
            att
        } else {
            return;
        };
        if self.actor(other).is_some_and(|a| !a.allied() && !a.is_player()) {
            self.allies.mark = Some(other);
        }
    }

    /// Hook in `cut` as the creature at `idx` dies: no score when it is
    /// the player's ally or a prisoner in chains, or an ally is the one
    /// acting (an ally's kill).
    pub(super) fn ally_no_score(&self, idx: usize) -> bool {
        // Nor does anything in the tutorial.
        self.tutorial.is_some()
            || self.actors[idx].allied()
            || self.actors[idx].in_chains()
            || self.acting.and_then(|id| self.actor(id)).is_some_and(|a| a.allied())
    }

    /// Hook in the player's move: bumping an ally swaps places (1 turn).
    /// None: `id` is not an ally (bump it as usual).
    pub(super) fn ally_swap(&mut self, id: u32) -> Option<Result<Option<i32>, String>> {
        let i = self.index_of(id).filter(|i| self.actors[*i].allied())?;
        let name = self.actors[i].name();
        if !self.actors[0].rules.grab.held.is_empty() {
            return Some(Err("You are held: you can't swap places.".to_string()));
        }
        let holding = self.actors.iter().any(|a| a.rules.grab.held.iter().any(|g| g.by == id));
        if !self.actors[i].rules.grab.held.is_empty() || holding {
            return Some(Err(format!("Your {name} can't move from there.")));
        }
        let (mine, theirs) = (self.actors[0].pos, self.actors[i].pos);
        if !self.can_stand(0, theirs) || !self.can_stand(i, mine) {
            return Some(Err(format!("You can't swap places with your {name} here: one of you can't cross that.")));
        }
        self.actors[0].pos = theirs;
        self.actors[i].pos = mine;
        self.gather_mulch();
        self.message(format!("You swap places with your {name}."));
        self.cue_step();
        self.special_step();
        Some(Ok(Some(TURN)))
    }

    // ---- Stairs ----

    /// Hook in `descend`, before the floor is left: allies next to the
    /// player (not swallowed or held) are taken off the floor to come
    /// along. Every other ally stays behind as an ordinary creature.
    pub(super) fn ally_take_along(&mut self) -> Vec<Actor> {
        let me = self.actors[0].pos;
        let mut along = Vec::new();
        let mut i = 1;
        while i < self.actors.len() {
            let a = &self.actors[i];
            if !a.allied() {
                i += 1;
                continue;
            }
            let stuck = a.swallowed() || !a.rules.grab.held.is_empty() || a.rules.webbed.is_some();
            if distance(a.pos, me) <= 1 && !stuck {
                let mut a = self.actors.remove(i);
                a.rules.grab = Default::default();
                along.push(a);
                continue;
            }
            let a = &mut self.actors[i];
            if a.rules.b2.parent == Some(PLAYER_ID) {
                a.rules.b2.parent = None;
            }
            if a.rules.t3.stitched_by == Some(PLAYER_ID) {
                a.rules.t3.stitched_by = None;
            }
            a.rules.freed = false;
            i += 1;
        }
        along
    }

    /// Hook in `descend`, on the new floor: the allies that came along
    /// step off next to the player (else the nearest free tile), and the
    /// floor's free brood is back.
    pub(super) fn ally_arrive(&mut self, allies: Vec<Actor>) {
        self.allies.brood_used = false;
        self.allies.mark = None;
        let me = self.actors[0].pos;
        let dist = crate::mapgen::walk_distances(&self.map, me);
        let w = self.map.width;
        for mut a in allies {
            let tile = (0..dist.len() as i32)
                .filter_map(|i| dist[i as usize].map(|d| ((i % w, i / w), d)))
                .filter(|(p, d)| *d > 0 && !self.occupied(*p))
                .min_by_key(|(p, d)| (*d, p.1, p.0))
                .map(|(p, _)| p);
            let Some(pos) = tile else { continue };
            a.pos = pos;
            a.energy = 0;
            a.motion = Motion::default();
            a.mind.home = pos;
            a.mind.room = None;
            a.mind.bound = false;
            a.mind.foe = None;
            a.mind.target = None;
            a.mind.goal = None;
            self.actors.push(a);
        }
    }

    // ---- The ally's turn ----

    /// Whether an ally at `idx` may go for the actor at `t`: a creature
    /// on the map, not hidden, not on the player's side, near the player.
    fn ally_may_fight(&self, idx: usize, t: usize) -> bool {
        let (you, a) = (self.actors[0].pos, &self.actors[t]);
        t != idx
            && !a.is_player()
            && !a.allied()
            && !a.swallowed()
            && !a.is_at_peace()
            && !self.out_of_sight(a)
            && distance(a.pos, you) <= ALLY_FIGHT_RANGE
    }

    /// An ally's turn (hook at the top of `enemy_act`): fight the nearest
    /// hostile it sees, else what the player last hit or what last hit
    /// the player, else what hit it; with nothing to fight, keep within
    /// `ALLY_FOLLOW` of the player. Temperament, leash and rally don't
    /// apply.
    pub(super) fn ally_act(&mut self, idx: usize) {
        let me = self.actors[idx].pos;
        let you = self.actors[0].pos;
        let seen = (1..self.actors.len())
            .filter(|t| self.ally_may_fight(idx, *t) && self.can_target(idx, *t))
            .min_by_key(|t| (distance(me, self.actors[*t].pos), *t));
        let remembered = |id: Option<u32>| id.and_then(|id| self.index_of(id)).filter(|t| self.ally_may_fight(idx, *t));
        let target = seen.or_else(|| remembered(self.allies.mark)).or_else(|| remembered(self.actors[idx].mind.foe));
        let target = target.filter(|_| distance(me, you) <= ALLY_FIGHT_RANGE);
        self.actors[idx].mind.target = target.map(|t| self.actors[t].id);
        self.mute = !self.sees(0, me) && target.is_none_or(|t| self.unseen(t));
        match target {
            Some(t) => self.fight(idx, t),
            None => {
                if distance(me, you) > ALLY_FOLLOW {
                    self.step_toward(idx, you);
                } else {
                    self.step_off_embers(idx);
                }
            }
        }
    }
}

/// Hooks for `pcr_allies_tests`, which sits outside `game`.
#[cfg(test)]
impl Game {
    /// `ally_take_along` as the stairs run it.
    pub fn test_ally_take_along(&mut self) -> Vec<Actor> {
        self.ally_take_along()
    }
}
