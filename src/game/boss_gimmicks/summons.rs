//! The creatures a boss's arena gives it. Arthropods: an egg hatches every
//! few turns until the player has smashed the rest. Undead: the dead climb
//! out by the tombs, and the boss itself gets up once more.
//!
//! What comes is a plain, cheap creature of the boss's type, the same all
//! fight. It and the boss count as a brood and its young
//! (`NatureState::parent`), so they leave each other alone.

use super::super::floors::budgets;
use super::super::grips_and_rising::PlannedRise;
use super::*;

/// Turns of the fight from one egg hatching to the next. GUESS.
pub const HATCH_EVERY: u32 = 8;
/// Turns from one of the dead to the next, and how many a graveyard holds.
/// GUESS.
pub const DEAD_EVERY: u32 = 10;
pub const GRAVEYARD_DEAD: u32 = 6;
/// Each is worth at most this share of the floor's low budget. GUESS.
pub const SUMMONED_SHARE: f32 = 0.5;

impl Game {
    /// Which creature of the boss's type comes to help it: one worth between
    /// half of what it may be and all of it, if there is any, and with a
    /// letter of its own (Chig: one letter, one species).
    pub(super) fn roll_summoned(&mut self, boss: Species) -> Species {
        let most = budgets(self.depth).0 * SUMMONED_SHARE;
        let points = |s: &Species| crate::mutate::species_points(*s);
        let kin: Vec<Species> =
            Species::ALL.into_iter().filter(|s| s.group() == boss.group() && s.glyph() != boss.glyph()).collect();
        let worth = |least: f32| -> Vec<Species> {
            kin.iter().copied().filter(|s| (least..=most).contains(&points(s))).collect()
        };
        let mut fits = worth(most / 2.0);
        if fits.is_empty() {
            fits = worth(0.0);
        }
        if fits.is_empty() {
            return kin.into_iter().min_by(|a, b| points(a).total_cmp(&points(b))).unwrap_or(boss);
        }
        self.pick(&fits)
    }

    /// A creature that fights for the boss appears on a free tile.
    fn summon(&mut self, species: Species, at: (i32, i32)) {
        let Some(boss) = self.boss.as_ref().map(|b| b.id) else { return };
        let id = self.add_enemy(species, at);
        if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
            a.mind.fixed = Some(Temperament::Aggressive);
            a.mind.room = Some(ARENA);
            // It knows whom to go for before it has seen them.
            a.mind.foe = Some(PLAYER_ID);
            a.rules.b2.parent = Some(boss);
        }
    }

    /// Whether both are the floor's boss or its helpers: a stray blow
    /// between them turns nobody.
    pub(in crate::game) fn both_for_boss(&self, a: u32, b: u32) -> bool {
        let Some(boss) = self.boss.as_ref().map(|b| b.id) else { return false };
        let on_its_side = |id: u32| id == boss || self.actor(id).is_some_and(|a| a.rules.b2.parent == Some(boss));
        on_its_side(a) && on_its_side(b)
    }

    // ---- Eggs ----

    pub(super) fn hatch_egg(&mut self, hatchling: Species) {
        let eggs = self.map.tiles_of(Tile::Egg);
        if eggs.is_empty() {
            return;
        }
        let at = self.pick(&eggs);
        self.open_arena_tile(at);
        self.summon(hatchling, at);
        let line = if self.player_sees(at) {
            format!("An egg hatches: a {} crawls out!", hatchling.name())
        } else {
            "Somewhere in the pit an egg hatches.".to_string()
        };
        self.message(line);
    }

    pub(super) fn smash_egg(&mut self, at: (i32, i32)) {
        self.open_arena_tile(at);
        let left = self.map.tiles_of(Tile::Egg).len();
        self.message(match left {
            0 => "You smash the last egg.".to_string(),
            n => format!("You smash the egg. {n} left."),
        });
        self.cue_shatter(at);
    }

    // ---- The dead ----

    /// One of the graveyard's dead climbs out next to a tomb.
    pub(super) fn call_dead(&mut self, dead: Species) {
        let free = |t: &(i32, i32)| {
            self.map.is_walkable(t.0, t.1)
                && self.rooms.get(ARENA).is_some_and(|r| r.contains(*t))
                && !self.occupied(*t)
        };
        let by_tombs: Vec<(i32, i32)> = self
            .map
            .tiles_of(Tile::Tomb)
            .into_iter()
            .flat_map(|t| DIRECTIONS.map(|d| (t.0 + d.0, t.1 + d.1)))
            .filter(free)
            .collect();
        if by_tombs.is_empty() {
            return;
        }
        let at = self.pick(&by_tombs);
        if let Some(Gimmick::Graveyard { left, .. }) = self.boss.as_mut().map(|b| &mut b.gimmick) {
            *left -= 1;
        }
        self.summon(dead, at);
        let line = if self.player_sees(at) {
            format!("The ground by a tomb breaks open: a {} climbs out!", dead.name())
        } else {
            "Somewhere among the tombs the ground breaks open.".to_string()
        };
        self.message(line);
    }

    /// Asked in `second_life`: a graveyard's boss that hasn't risen by this
    /// or a rule of its own gets up once more.
    pub(in crate::game) fn boss_rises_once(&self, idx: usize) -> Option<PlannedRise> {
        let a = &self.actors[idx];
        let undead = matches!(self.boss.as_ref()?.gimmick, Gimmick::Graveyard { .. });
        let first = a.rules.rl3.risen == 0 && !a.rules.d3.risen;
        (undead && first && self.is_floor_boss(a.id)).then_some(PlannedRise::Rises { seals: 0 })
    }
}
