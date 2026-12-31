//! The Megaforge: a new piece of gear rolls off the line every 15 turns (Chig's
//! floor, Claude's numbers). If the player doesn't take it, the nearest
//! creature with hands does. Molten channels run between, which burn as embers
//! do, until the great hammer is stopped. Numbers are GUESS.

use super::super::special_rooms::prize_bases;
use super::super::*;

/// Turns from one piece to the next.
pub const FORGE_EVERY: u64 = 15;
/// It is this many quality steps better than what the floor rolls.
const FORGED_BETTER: usize = 1;
/// The line waits while this many pieces lie about.
const FORGED_MOST: usize = 6;
/// How far a creature goes for a piece, and how near the player keeps it from
/// thinking of that.
const FETCH_FAR: i32 = 9;
const PLAYER_NEAR: i32 = 2;

impl Game {
    /// Turns until the next piece.
    pub(super) fn forge_wait(&self) -> u64 {
        FORGE_EVERY - self.floor_turns % FORGE_EVERY
    }

    pub(super) fn forge_tick(&mut self) {
        let lying: Vec<u32> = self.floor_gear.iter().map(|(_, g)| g.id).collect();
        let forged = &mut self.rules.trial.floor.forged;
        forged.retain(|id| lying.contains(id));
        let full = forged.len() >= FORGED_MOST;
        if self.machine_runs() && !full && self.floor_turns.is_multiple_of(FORGE_EVERY) {
            self.forge();
        }
    }

    /// A piece drops out of one of the mouths of the line.
    fn forge(&mut self) {
        let mouths = self.map.tiles_of(Tile::Chute);
        if mouths.is_empty() {
            return;
        }
        let from = self.pick(&mouths);
        let mut out: Vec<(i32, i32)> = DIRECTIONS.iter().map(|d| (from.0 + d.0, from.1 + d.1)).collect();
        out.retain(|t| self.map.tile(t.0, t.1) == Tile::Floor);
        if out.is_empty() {
            return;
        }
        let at = self.pick(&out);
        let def = self.pick(&prize_bases());
        let piece = self.roll_better_gear(def, FORGED_BETTER);
        self.rules.trial.floor.forged.push(piece.id);
        if self.in_view(at) {
            self.message(format!("Still glowing hot, {} drops off the chute.", floors::with_article(&piece.label())));
            self.cue_own(Sound::Place(Place::ChainWorked));
        }
        self.floor_gear.push((at, piece));
    }

    /// Hook in `rules_ai_act`: the creature at `idx` goes for a forged piece it
    /// is the nearest to, or takes it. True if that was its turn.
    pub(in crate::game) fn fetch_forged(&mut self, idx: usize) -> bool {
        if self.rules.trial.floor.forged.is_empty() || !self.may_fetch(idx) {
            return false;
        }
        let me = self.actors[idx].pos;
        let forged = &self.rules.trial.floor.forged;
        let pieces = self.floor_gear.iter().filter(|(_, g)| forged.contains(&g.id));
        let nearest = pieces.map(|(at, g)| (distance(me, *at), *at, g.id)).filter(|p| p.0 <= FETCH_FAR).min();
        let Some((away, at, piece)) = nearest else { return false };
        if away == 0 {
            self.take_forged(idx, piece);
            return true;
        }
        let nearer = |i: usize| i != idx && distance(self.actors[i].pos, at) < away && self.may_fetch(i);
        if self.occupied(at) || (1..self.actors.len()).any(nearer) {
            return false;
        }
        self.path_step(idx, at)
    }

    /// Whether the creature at `idx` has hands, and time for this.
    fn may_fetch(&self, idx: usize) -> bool {
        let a = &self.actors[idx];
        let busy = a.allied() || a.mind.bound || a.swallowed() || self.is_hidden(a) || !a.rules.grab.held.is_empty();
        !busy && distance(a.pos, self.actors[0].pos) > PLAYER_NEAR && !a.body.hands().is_empty()
    }

    /// It puts the piece on or takes it in hand, or else carries it off, to be
    /// won back from it.
    fn take_forged(&mut self, idx: usize, piece: u32) {
        let Some(i) = self.floor_gear.iter().position(|(_, g)| g.id == piece) else { return };
        let (_, gear) = self.floor_gear.remove(i);
        if !self.unseen(idx) {
            self.message(format!("{} takes the {}.", self.subject(idx), gear.label()));
        }
        let mut body = self.actors[idx].body.clone();
        let packed = self.fit_gear(gear.clone(), &mut body);
        let a = &mut self.actors[idx];
        match packed {
            Some(ammo) => {
                a.body = body;
                a.mind.pack.extend(ammo);
            }
            None => a.mind.pack.push(gear),
        }
    }

    /// The great hammer has stopped: the channels cool.
    pub(super) fn cool_channels(&mut self) {
        for t in self.map.tiles_of(Tile::Embers) {
            self.change_tile(t, Tile::Floor);
        }
    }
}
