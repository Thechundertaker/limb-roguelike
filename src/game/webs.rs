//! Webs strung between pillars (the Webs floor): what they do to whoever
//! steps in. Decided by Chig (2026-12-26) unless marked GUESS.
//!
//! - A web holds whoever comes onto it, on foot or in the air: no steps,
//!   leaps or stairs, but it can fight. `WEB_BREAK_CHANCE` at the end of each
//!   of its turns to tear free, from the turn after it came (GUESS).
//! - Once whoever it held is out, torn free or dragged, the web is gone.
//! - It doesn't hold a body with `WEB_LEGS` working arthropod legs, the
//!   player's grafts included, nor one without substance (GUESS: like a grab).
//! - Whoever is Burning burns the web they touch and isn't held.
//! - Those it would hold walk round (`Game::ways`), and there always is a
//!   way round (`mapgen::webs`).

use std::collections::HashSet;
use std::sync::OnceLock;

use super::*;
use crate::body::{unelemented, PartDef};
use crate::creatures::roster::Group;
use crate::status::StatusKind;

/// Percent chance a turn to tear free of a web (Chig: like a grab).
pub const WEB_BREAK_CHANCE: i32 = grab::GRAB_BREAK_CHANCE;
/// Working arthropod legs it takes to walk on webs (Chig).
pub const WEB_LEGS: usize = 2;

/// Whether a leg is one that an arthropod is born with. By name, so that a
/// leg grown to another size counts too.
fn is_arthropod_leg(def: &'static PartDef) -> bool {
    static LEGS: OnceLock<HashSet<&'static str>> = OnceLock::new();
    let legs = LEGS.get_or_init(|| {
        let mut ids = IdGen::default();
        let bodies = Species::ALL.iter().filter(|s| s.group() == Group::Arthropod).map(|s| s.body(&mut ids));
        bodies.flat_map(|b| b.parts).filter(is_leg).map(|p| p.def.name).collect()
    });
    legs.contains(unelemented(def).name)
}

fn is_leg(p: &Part) -> bool {
    p.category() == Category::Limb && p.pos == LimbPos::Lower
}

/// Whether a web holds this body.
pub fn holds(body: &Body) -> bool {
    let legs = body.parts.iter().filter(|p| is_leg(p) && p.works() && is_arthropod_leg(p.def)).count();
    legs < WEB_LEGS && !undead_rules::is_incorporeal(body)
}

impl Game {
    /// After every action: whoever is on a web is caught in it or burns it,
    /// and one that somebody got out of is gone.
    pub(crate) fn settle_webs(&mut self) {
        if !self.map.has_webs() {
            return;
        }
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let (pos, gone) = (a.pos, a.swallowed());
            if let Some(web) = a.rules.webbed.filter(|web| *web != pos || gone) {
                self.actors[i].rules.webbed = None;
                self.map.set(web.0, web.1, Tile::Floor);
            }
            if gone || self.map.tile(pos.0, pos.1) != Tile::Web {
                continue;
            }
            let a = &self.actors[i];
            if a.status.has(StatusKind::Burning) {
                self.leave_web(i, ("You burn", "burns"), "through the web");
            } else if a.rules.webbed.is_none() && holds(&a.body) {
                self.actors[i].rules.webbed = Some(pos);
                self.say_of(i, ("You are", "is"), "caught in a web!");
                self.cue_at(i, Sound::Place(Place::WebCatches));
            }
        }
    }

    /// Hook at the end of each of an actor's turns: it may tear free.
    pub(super) fn web_turn(&mut self, idx: usize) {
        let held = self.actors[idx].rules.webbed.is_some() && !self.just_arrived(idx);
        if held && self.rng.percent(WEB_BREAK_CHANCE) {
            self.leave_web(idx, ("You tear", "tears"), "free of the web");
        }
    }

    /// The web under the actor at `idx` is gone, and holds it no more.
    fn leave_web(&mut self, idx: usize, does: (&str, &str), what: &str) {
        let pos = self.actors[idx].pos;
        self.actors[idx].rules.webbed = None;
        self.map.set(pos.0, pos.1, Tile::Floor);
        self.say_of(idx, does, &format!("{what}."));
        self.cue_at(idx, Sound::Place(Place::WebTears));
    }

    /// A log line on what the actor at `idx` does ("You are", "is"), if the
    /// player sees it.
    fn say_of(&mut self, idx: usize, does: (&str, &str), what: &str) {
        if self.unseen(idx) {
            return;
        }
        let a = &self.actors[idx];
        let who = if a.is_player() { does.0.to_string() } else { format!("The {} {}", a.name(), does.1) };
        self.message(format!("{who} {what}"));
    }

    /// Hook in `player_action_cost`: no steps, leaps or stairs out of a web.
    pub(super) fn web_refuses_player(&self, action: &Action) -> Option<Result<Option<i32>, String>> {
        self.player().rules.webbed?;
        let why = format!("You are caught in a web! ({WEB_BREAK_CHANCE}% a turn to tear free)");
        self.refuse_to_leave(action, why)
    }

    /// Hook in `enemy_act`: a creature in a web fights where it stands. True
    /// if this was its turn.
    pub(super) fn act_while_webbed(&mut self, idx: usize) -> bool {
        let held = self.actors[idx].rules.webbed.is_some();
        if held {
            self.fight_in_place(idx);
        }
        held
    }

    /// For the hover panel and the sidebar: whether a web holds `a`.
    pub(super) fn web_line(&self, a: &Actor) -> Option<String> {
        a.rules.webbed.map(|_| {
            let chance =
                if a.is_player() { format!(" ({WEB_BREAK_CHANCE}% a turn to tear free)") } else { String::new() };
            format!("Caught in a web{chance}")
        })
    }

    /// What a web means to the player, in words.
    pub(super) fn web_note(&self) -> String {
        let me = self.player();
        if me.status.has(StatusKind::Burning) {
            "You are on fire: you would burn right through it.".to_string()
        } else if holds(&me.body) {
            format!("It would hold you, with a {WEB_BREAK_CHANCE}% chance a turn to tear free.")
        } else {
            "It can't hold you: walk right over it.".to_string()
        }
    }
}
