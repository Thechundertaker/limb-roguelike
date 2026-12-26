//! The Jungle's trails: big bodies flatten the tall plants they walk through.
//! Decided by Chig (2026-12-26) unless marked GUESS.
//!
//! - Whoever is of size `TRAIL_SIZE` or more flattens the plants it stands on,
//!   the player too, and fliers as well (GUESS). Sight and shots pass there.
//! - They stand up again `TRAIL_TURNS` turns after the last such body left.
//! - Only in the Jungle: other floors' plants don't mind who walks there.
//! - A trail made out of the player's sight doesn't show on the map they
//!   remember until they have seen it (`known_tile`).

use super::*;

/// The smallest size class that leaves a trail (Chig).
pub const TRAIL_SIZE: i32 = 4;
/// Turns a trail stays open once nobody big stands on it (Chig).
pub const TRAIL_TURNS: u32 = 20;

/// One flattened tile (`Game::rules`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Trail {
    at: (i32, i32),
    /// Turns until the plants stand up again.
    turns: u32,
    /// The player has seen it.
    seen: bool,
}

/// Whether a body leaves a trail.
pub fn leaves_trail(body: &Body) -> bool {
    body.size_class() >= TRAIL_SIZE
}

impl Game {
    /// After every action: the plants under big bodies are flattened.
    pub(super) fn settle_trails(&mut self) {
        if self.theme != Theme::Jungle {
            return;
        }
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let at = a.pos;
            if self.map.tile(at.0, at.1) != Tile::Plants || a.swallowed() || !leaves_trail(&a.body) {
                continue;
            }
            self.map.set(at.0, at.1, Tile::Trampled);
            self.rules.trails.push(Trail { at, turns: TRAIL_TURNS, seen: false });
            self.cue_at(i, Sound::Place(Place::PlantsCrushed));
        }
    }

    /// Once per player turn: plants that nobody big stands on straighten up.
    pub(super) fn tick_trails(&mut self) {
        if self.rules.trails.is_empty() {
            return;
        }
        let mut trails = std::mem::take(&mut self.rules.trails);
        for t in &mut trails {
            let held = self.actors.iter().any(|a| a.pos == t.at && !a.swallowed() && leaves_trail(&a.body));
            t.turns = if held { TRAIL_TURNS } else { t.turns.saturating_sub(1) };
        }
        let (grown, open): (Vec<Trail>, Vec<Trail>) = trails.into_iter().partition(|t| t.turns == 0);
        for t in grown {
            self.map.set(t.at.0, t.at.1, Tile::Plants);
        }
        self.rules.trails = open;
    }

    /// The trails in view are known from now on.
    pub(super) fn note_trails(&mut self) {
        let mut trails = std::mem::take(&mut self.rules.trails);
        for t in &mut trails {
            t.seen |= self.in_view(t.at);
        }
        self.rules.trails = trails;
    }

    /// The tile at `pos` as far as the player knows: a trail they haven't
    /// seen is still the plants they remember.
    pub fn known_tile(&self, pos: (i32, i32)) -> Tile {
        let tile = self.map.tile(pos.0, pos.1);
        let unseen = || !self.in_view(pos) && self.rules.trails.iter().any(|t| t.at == pos && !t.seen);
        if tile == Tile::Trampled && unseen() {
            Tile::Plants
        } else {
            tile
        }
    }
}
