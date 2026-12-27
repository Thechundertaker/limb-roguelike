//! The bombardment beacon (`ConquerorRule::Bombards`, Chig): every few turns
//! it lights up tiles round its owner's enemy, and a turn later the ship fires
//! on them. A step is always enough to get off them (`way_out`), or it waits.
//! Once the beacon breaks the ship fires at its owner, wherever it stands.
//!
//! Hook: `tick_floor`. The marks are drawn with a boss's (`blow_marks`).

use super::boss_gimmicks::marks::{star_hits, Blow, STAR_SHAPES};
use super::*;
use crate::body::ConquerorRule as Rule;
use crate::body::RuleSide;

/// Turns from one shelling to the next (Chig).
pub const SHELLING_EVERY: u64 = 6;
/// How far from the player tiles light up. GUESS.
const SHELLING_REACH: i32 = 3;
/// For whoever points at a marked tile.
pub const SHELLING_WARNING: &str = "The ship fires here next turn";

/// Tiles the ship fires on at the end of the player's turn (`WorldRules`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Shelling {
    pub tiles: Vec<(i32, i32)>,
    owner: u32,
}

impl Game {
    /// Hook once per player turn: the ship fires, and beacons call for more.
    pub(super) fn tick_shelling(&mut self) {
        if let Some(shelling) = self.rules.shelling.take() {
            self.ship_fires(&shelling);
        }
        if self.state != RunState::Playing {
            return;
        }
        let found = self.actors.iter().enumerate().skip(1).find_map(|(i, a)| {
            let side = a.body.conqueror_side(Rule::Bombards)?;
            self.hostile(a, self.player()).then_some((i, side))
        });
        let Some((idx, side)) = found else { return };
        let now = self.player_turns;
        let next = *self.actors[idx].rules.conqueror.next_shelling.get_or_insert(now + SHELLING_EVERY);
        if now < next {
            return;
        }
        let owner = self.actors[idx].id;
        let done = match side {
            RuleSide::Owner => self.light_up_tiles(idx),
            RuleSide::Enemy => {
                self.message("The ship fires at its own!".to_string());
                self.shell_hits(owner, owner);
                true
            }
        };
        if let Some(idx) = self.index_of(owner).filter(|_| done) {
            self.actors[idx].rules.conqueror.next_shelling = Some(now + SHELLING_EVERY);
        }
    }

    /// Mark the tiles round the player for next turn, if one shape leaves them
    /// a way out.
    fn light_up_tiles(&mut self, idx: usize) -> bool {
        if self.actors[0].swallowed() {
            return false;
        }
        let me = self.player().pos;
        let r = SHELLING_REACH;
        let near = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (me.0 + dx, me.1 + dy)));
        let open: Vec<(i32, i32)> = near.filter(|t| !self.map.is_solid(*t)).collect();
        let first = self.rng.index(STAR_SHAPES);
        let shape = |n: usize| -> Vec<(i32, i32)> {
            open.iter().copied().filter(|t| star_hits(n % STAR_SHAPES, me, *t)).collect()
        };
        let Some(tiles) = (first..first + STAR_SHAPES).map(shape).find(|tiles| self.way_out(tiles)) else {
            return false;
        };
        self.rules.shelling = Some(Shelling { tiles, owner: self.actors[idx].id });
        let what = self.conqueror_part_name(idx, Rule::Bombards);
        self.message(format!("{what} flashes, and tiles light up around you."));
        let line = "The ship outside fires on them at the end of your next turn. Get off them!".to_string();
        self.tell_rule(idx, Rule::Bombards, line);
        self.cue_warning(cues::Warning::Status);
        true
    }

    fn ship_fires(&mut self, shelling: &Shelling) {
        // Nobody is left to call for it.
        let Some(owner) = self.index_of(shelling.owner) else { return };
        if self.actors[owner].body.conqueror_side(Rule::Bombards) == Some(RuleSide::Enemy) {
            self.message("The ship fires at its own!".to_string());
            self.shell_hits(shelling.owner, shelling.owner);
            return;
        }
        self.message("The ship fires!".to_string());
        let side = |a: &Actor| a.rules.alien.sides_with_aliens;
        let hit: Vec<u32> = self
            .actors
            .iter()
            .filter(|a| !side(a) && !a.swallowed() && shelling.tiles.contains(&a.pos))
            .map(|a| a.id)
            .collect();
        for id in hit {
            self.shell_hits(shelling.owner, id);
        }
    }

    fn shell_hits(&mut self, owner: u32, victim: u32) {
        let Some(v) = self.index_of(victim).filter(|_| self.state == RunState::Playing) else { return };
        let Some(target) = self.working_part_by_size(v, &[]) else { return };
        let ((low, high), _) = Blow::Stars.damage(self.depth);
        let roll = self.rng.range(low, high);
        self.hit_from_outside(v, target, roll, None, (owner, "a warship"), "The ship's fire hits");
    }

    /// The tiles the player sees that the ship is about to fire on.
    pub fn shelled_tiles(&self) -> Vec<(i32, i32)> {
        let tiles = self.rules.shelling.iter().flat_map(|s| s.tiles.iter().copied());
        tiles.filter(|t| self.in_view(*t)).collect()
    }
}
