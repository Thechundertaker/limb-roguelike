//! The Prison's prisoners: two of its cells hold one in chains, and whoever
//! breaks those has an ally. Decided by Chig (2026-12-26) unless marked GUESS.
//!
//! - A prisoner is as strong as the floor's medium creatures, at half health,
//!   with no gear (GUESS). It is no main type, stays where it is and fights
//!   nobody, and no creature attacks it.
//! - Walking into one works on its chains, a turn at a time; they break after
//!   `CHAIN_TURNS`. What was done stays done if you leave (GUESS).
//! - Then it is an ally like any other (`allies`): it follows, fights, comes
//!   down the stairs when next to you, and nothing it does scores.
//! - Whoever sees you at the chains comes for you, as when a Hive calls.
//! - Killing one in its chains scores nothing (GUESS).

use super::floors::budgets;
use super::hive::ALARM_TURNS;
use super::*;
use crate::mutate;

/// Turns it takes to break a prisoner's chains (Chig).
pub const CHAIN_TURNS: u32 = 3;
/// A prisoner's share of its health, in percent (Chig).
pub const PRISONER_HEALTH: i32 = 50;

/// A type for a prisoner: on the floor's medium budget and with a letter of
/// its own if it can, never with a tier 3 mind (GUESS).
pub fn prisoner_kind(depth: u32, taken: &[char], rng: &mut Rng) -> Kind {
    mutate::make_kind_with(Role::Prisoner, budgets(depth).1, 1.0, false, taken, Theme::Prison.home(), rng)
}

impl Actor {
    /// Whether it is a prisoner nobody has freed.
    pub fn in_chains(&self) -> bool {
        self.rules.chains > 0
    }

    /// Whether it fights nobody and nobody has a reason to fight it.
    pub fn is_at_peace(&self) -> bool {
        self.is_calm() || self.in_chains() || self.at_ease()
    }
}

impl Game {
    /// Hook in `fill_floor`: a prisoner, each of a type of its own, in chains
    /// on each of these tiles.
    pub(super) fn lock_up(&mut self, cells: &[(i32, i32)]) {
        for pos in cells {
            let taken: Vec<char> = self.kinds.iter().map(Kind::letter).collect();
            let kind = prisoner_kind(self.depth, &taken, &mut self.rng);
            self.spawn_prisoner(&kind, *pos);
            self.kinds.push(kind);
        }
    }

    /// One prisoner in its chains. Returns its id.
    pub(crate) fn spawn_prisoner(&mut self, kind: &Kind, pos: (i32, i32)) -> u32 {
        let room = self.room_at(pos);
        let id = self.spawn_kind(kind, pos, room);
        if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
            a.body.strip_gear();
            a.mind.pack.clear();
            a.potion = None;
            a.rules.b2.buried = false;
            for p in &mut a.body.parts {
                p.hp = (p.max_hp() * PRISONER_HEALTH / 100).max(1);
            }
            a.rules.chains = CHAIN_TURNS;
        }
        id
    }

    /// Whether a prisoner sits in this room: its guards live next door.
    pub(super) fn holds_prisoner(&self, room: usize) -> bool {
        self.actors.iter().any(|a| a.in_chains() && a.mind.room == Some(room))
    }

    /// Hook at the top of `enemy_act`: one in chains does nothing. True if
    /// that was its turn.
    pub(super) fn act_in_chains(&mut self, idx: usize) -> bool {
        let held = self.actors[idx].in_chains();
        if held {
            self.actors[idx].mind.target = None;
        }
        held
    }

    /// Hook in the player's move: walking into a prisoner works on its chains.
    /// None if `id` is not in any.
    pub(super) fn work_on_chains(&mut self, id: u32) -> Option<Result<Option<i32>, String>> {
        let i = self.index_of(id).filter(|i| self.actors[*i].in_chains())?;
        let name = self.actors[i].name();
        self.actors[i].rules.chains -= 1;
        let left = self.actors[i].rules.chains;
        if left > 0 {
            self.message(format!("You work on the {name}'s chains. ({} more)", turns_text(left)));
            self.cue_at(i, Sound::Place(Place::ChainWorked));
        } else {
            self.free_prisoner(i);
            self.message(format!("The {name}'s chains break! It is your ally now."));
            self.cue_at(i, Sound::Place(Place::ChainBreaks));
        }
        self.caught_at_chains();
        Some(Ok(Some(TURN)))
    }

    /// Its chains are gone, and it is the player's ally.
    pub(crate) fn free_prisoner(&mut self, idx: usize) {
        let a = &mut self.actors[idx];
        a.rules.chains = 0;
        a.rules.freed = true;
        a.mind.room = None;
        a.mind.foe = None;
        a.mind.goal = None;
    }

    /// Every creature that sees the player at a prisoner's chains comes for
    /// them. Not the guardian, nor a refill creature, which never leave their
    /// rooms (GUESS).
    fn caught_at_chains(&mut self) {
        let me = self.actors[0].pos;
        let mut news = Vec::new();
        for i in 1..self.actors.len() {
            let a = &self.actors[i];
            let stays = a.allied() || a.is_at_peace() || a.mind.bound || a.role == Some(Role::Guardian);
            if stays || self.overlooks(i, 0) || !self.sees(i, me) {
                continue;
            }
            if self.actors[i].rules.alarmed == 0 && !self.unseen(i) {
                news.push(self.actors[i].name());
            }
            self.actors[i].rules.alarmed = ALARM_TURNS;
        }
        match news.as_slice() {
            [] => {}
            [one] => self.message(format!("The {one} sees you at the chains, and comes for you!")),
            more => self.message(format!("{} of them see you at the chains, and come for you!", more.len())),
        }
    }
}
