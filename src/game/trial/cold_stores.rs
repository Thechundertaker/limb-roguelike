//! Cold Stores: shelves with loose parts of strong creatures by them, free to
//! take. Each one the player takes sends a porter after them (Chig), as long
//! as the cooling plant runs. Once it is stopped nobody comes any more, but
//! what is left thaws, and rots. Numbers and the thaw are a GUESS.

use super::super::*;
use crate::creatures::trial_machines::TrialMachine;

/// Parts on a new floor.
pub const STOCK: usize = 10;
/// Turns from the cooling plant's end until what is left has rotted.
pub const THAW_TURNS: u32 = 50;

impl Game {
    /// Lay the stock out, each part on the floor beside a shelf.
    pub(super) fn stock_shelves(&mut self) {
        let beside = |t: &(i32, i32)| DIRECTIONS.iter().map(|d| (t.0 + d.0, t.1 + d.1)).collect::<Vec<_>>();
        let mut free: Vec<(i32, i32)> = self.map.tiles_of(Tile::Shelf).iter().flat_map(beside).collect();
        free.retain(|t| self.map.tile(t.0, t.1) == Tile::Floor);
        free.sort();
        free.dedup();
        for at in self.shuffled(free).into_iter().take(STOCK) {
            let part = self.strong_part(&[]);
            self.rules.trial.floor.stock.push((part.id, at));
            self.floor.push((at, part));
        }
    }

    pub(super) fn stock_tick(&mut self) {
        if !self.machine_runs() {
            self.thaw();
            return;
        }
        let me = self.actors[0].pos;
        let (here, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.rules.trial.floor.stock)
            .into_iter()
            .partition(|(id, _)| self.floor.iter().any(|(_, p)| p.id == *id));
        self.rules.trial.floor.stock = here;
        // What a creature took or the floor destroyed is nobody's fault.
        for _ in gone.iter().filter(|(_, at)| distance(*at, me) <= 1) {
            if self.send_machine(TrialMachine::Porter) {
                let line = "A bell rings in the dark, and heavy boots start running. Somebody wants that back.";
                self.message(line.to_string());
                self.cue_own(Sound::Place(Place::Alarm));
            }
        }
    }

    /// The stock lies in the warm now.
    fn thaw(&mut self) {
        if self.rules.trial.floor.stock.is_empty() {
            return;
        }
        self.rules.trial.floor.thawing += 1;
        if self.rules.trial.floor.thawing < THAW_TURNS {
            return;
        }
        let stock = std::mem::take(&mut self.rules.trial.floor.stock);
        let (rotten, rest): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.floor).into_iter().partition(|(_, p)| stock.iter().any(|(id, _)| *id == p.id));
        self.floor = rest;
        if !rotten.is_empty() {
            self.message("Everything left on the shelves has thawed and slumps into mulch.".to_string());
        }
        for (at, p) in rotten {
            self.add_mulch(at, p.mulch_value());
        }
    }
}
