//! Creature batch 3, undead: the category's three rules (parts in
//! src/creatures/undead_b3.rs).
//!
//! - Incorporeal (`ExtraEffect::Incorporeal`): a hit that would land on the
//!   body passes through it `PASS_THROUGH_CHANCE`% of the time. An elemental
//!   hit always lands unless the body resists its element by the affinity
//!   chart (damage multiplier below 1); a resisted one passes through like
//!   a plain hit. Nothing can grab or swallow it (hook in `grab.rs`).
//!   Hook: `Game::resolve_strike`, right after the hit roll.
//! - Raise dead (`ExtraEffect::RaiseDead`): every `RAISE_TURNS` of its
//!   own turns, a creature with it raises one corpse within
//!   `RAISE_RANGE` tiles (a creature that died on this floor; each
//!   corpse once) as a hostile zombie of the dead creature's species at
//!   half health, bloodless (poison and bleed proof) and slow. Corpses are
//!   noted in `cut_inner` when a creature dies; the raising takes its turn
//!   (hook at the top of `enemy_act`). A raised zombie leaves no corpse.
//! - Limb thief (`ExtraEffect::LimbThief`): when its strike severs a part,
//!   the part (and what hung on it) is grafted onto the thief's own open
//!   slots at once instead of lying on the floor; heads and torsos are
//!   never taken. Killing the thief drops the stolen parts intact. Hooks in
//!   `resolve_strike` (around the sever's `cut`) and `cut_inner`.
//!
//! All numbers GUESS.

use super::*;
use crate::status::StatusKind;

/// Chance a hit passes through an incorporeal body. GUESS (snapshot: 50%).
pub const PASS_THROUGH_CHANCE: i32 = 50;
/// Own turns between two raisings. GUESS (snapshot: every 10 turns).
pub const RAISE_TURNS: u64 = 10;
/// How far a corpse may lie to be raised. GUESS (snapshot: 3 tiles).
pub const RAISE_RANGE: i32 = 3;
/// Speed a raised zombie loses. GUESS.
pub const RAISED_SLOWDOWN: i32 = 30;

/// Per-actor undead state (`Actor::ud3`).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct UndeadState {
    /// It was raised by Raise dead: bloodless and slow, and it leaves no
    /// corpse.
    pub raised: bool,
    /// Its own turn count (`Actor::turns`) when it last raised the dead.
    pub raised_at: Option<u64>,
    /// Parts it stole with Limb thief: they drop intact when it dies.
    pub stolen: Vec<PartId>,
}

/// Where a creature died, for Raise dead.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Corpse {
    pub pos: (i32, i32),
    pub species: Species,
    pub depth: u32,
}

fn has_live_effect(body: &Body, e: ExtraEffect) -> bool {
    body.parts.iter().filter(|p| p.hp > 0).any(|p| p.extras().any(|x| x == e))
}

/// Whether hits may pass through the body (`ExtraEffect::Incorporeal`).
pub fn is_incorporeal(body: &Body) -> bool {
    has_live_effect(body, ExtraEffect::Incorporeal)
}

/// Whether it raises the dead (`ExtraEffect::RaiseDead`).
pub fn raises_dead(body: &Body) -> bool {
    has_live_effect(body, ExtraEffect::RaiseDead)
}

/// Whether it grafts the parts it cuts off (`ExtraEffect::LimbThief`).
pub fn is_limb_thief(body: &Body) -> bool {
    has_live_effect(body, ExtraEffect::LimbThief)
}

/// Speed a raised zombie loses (`Game::actor_speed`).
pub fn raised_slowdown(who: &Actor) -> i32 {
    if who.rules.ud3.raised {
        RAISED_SLOWDOWN
    } else {
        0
    }
}

/// Whether an incorporeal body lets a hit of this element through
/// untouched (before the 50% roll): plain hits, and elements it resists
/// by the affinity chart, may pass; any other element always lands.
pub fn element_may_pass_through(body: &Body, element: Option<crate::element::Element>) -> bool {
    match element {
        None => true,
        Some(e) => body.net_affinity().damage_multiplier(e) < 1.0,
    }
}

/// A free slot for a part of `kind` on the body.
fn free_place_for(body: &Body, kind: Category) -> Option<(PartId, usize)> {
    body.parts.iter().filter(|h| h.hp > 0).find_map(|h| h.free_slot(kind).map(|s| (h.id, s)))
}

/// What `steal_limb` needs from before the sever: the thief's id,
/// where the cut part falls, and the ids of the parts that fall with it.
pub(super) struct LimbTheft {
    thief: u32,
    pos: (i32, i32),
    parts: Vec<PartId>,
}

impl Game {
    /// Hook in `resolve_strike` after a hit roll succeeds: true if the hit
    /// passes through an incorporeal defender (logged; the strike is then
    /// a miss).
    pub(super) fn hit_passes_through(&mut self, att: usize, def: usize, atk: &Attack) -> bool {
        let body = &self.actors[def].body;
        if !is_incorporeal(body) {
            return false;
        }
        let element = attack_element_of(&self.actors[att].body, atk);
        if !element_may_pass_through(body, element) || !self.rng.percent(PASS_THROUGH_CHANCE) {
            return false;
        }
        self.tell_passes_through(att, def, atk, PASS_THROUGH_CHANCE);
        true
    }

    /// The line for a hit that passes through its target.
    pub(super) fn tell_passes_through(&mut self, att: usize, def: usize, atk: &Attack, chance: i32) {
        let subject = self.subject(att);
        let object = self.object(def);
        let verb = if self.actors[att].is_player() { atk.verb.to_string() } else { third_person(atk.verb) };
        let whose = if self.actors[att].is_player() { "your" } else { "its" };
        self.message(format!(
            "{subject} {} {object} with {whose} {}, but it passes through ({chance}%).",
            toward(&verb),
            atk.source_name
        ));
    }

    /// Hook in `cut_inner` just before a dead creature leaves the map: note
    /// its corpse for Raise dead (not a raised zombie's: the dead rise
    /// once).
    pub(super) fn note_corpse(&mut self, idx: usize) {
        let a = &self.actors[idx];
        let Some(species) = a.species.filter(|_| !a.is_player() && !a.rules.ud3.raised) else { return };
        let corpse = Corpse { pos: a.pos, species, depth: self.depth };
        self.rules.ud3_corpses.push(corpse);
    }

    /// Hook at the top of `enemy_act`: a creature with Raise dead whose
    /// time has come raises a corpse near it. True if it used its turn.
    pub(super) fn undead_act(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        if !raises_dead(&a.body) || a.rules.ud3.raised_at.is_some_and(|t| a.turns < t + RAISE_TURNS) {
            return false;
        }
        let me = a.pos;
        let depth = self.depth;
        let pick = self
            .rules
            .ud3_corpses
            .iter()
            .enumerate()
            .filter(|(_, c)| c.depth == depth && distance(c.pos, me) <= RAISE_RANGE)
            .filter(|(_, c)| self.map.is_walkable(c.pos.0, c.pos.1) && !self.occupied(c.pos))
            .min_by_key(|(_, c)| distance(c.pos, me))
            .map(|(i, _)| i);
        let Some(i) = pick else { return false };
        let corpse = self.rules.ud3_corpses.remove(i);
        self.actors[idx].rules.ud3.raised_at = Some(self.actors[idx].turns);
        let raiser = self.subject(idx);
        self.raise_corpse(corpse.species, corpse.pos);
        let name = corpse.species.name();
        let line = format!("{raiser} raises the dead: the {name}'s corpse stands up as a zombie {name}!");
        let hidden = !self.sees(0, corpse.pos) && !self.sees(0, me);
        let was = std::mem::replace(&mut self.mute, hidden);
        self.message(line);
        self.mute = was;
        true
    }

    /// Stand a corpse up: a fresh body of its species at half HP on every
    /// part, always aggressive, bloodless and slow. Returns its id.
    pub(super) fn raise_corpse(&mut self, species: Species, pos: (i32, i32)) -> u32 {
        let mut body = species.body(&mut self.ids);
        for p in &mut body.parts {
            p.hp = (p.hp / 2).max(1);
        }
        let id = self.add_creature(species, body, pos);
        if let Some(i) = self.index_of(id) {
            let z = &mut self.actors[i];
            z.rules.ud3.raised = true;
            z.label = Some(crate::mutate::intern(&format!("zombie {}", species.name())));
            z.mind.fixed = Some(Temperament::Aggressive);
        }
        id
    }

    /// Hook in `inflict`: a raised zombie is bloodless. True if it shrugged
    /// the status off.
    pub(super) fn undead_shrugs(&mut self, victim: usize, kind: StatusKind) -> bool {
        let a = &self.actors[victim];
        if !a.rules.ud3.raised || !matches!(kind, StatusKind::Poison | StatusKind::Bleed) {
            return false;
        }
        if !self.unseen(victim) {
            let line = format!("The {} is bloodless: it shrugs that off.", a.name());
            self.message(line);
        }
        true
    }

    /// Hook in `resolve_strike` just before a sever's `cut`: if the
    /// attacker is a limb thief, what it will try to take.
    pub(super) fn thief_before_sever(&self, att: usize, def: usize, part: PartId) -> Option<LimbTheft> {
        let a = &self.actors[att];
        if att == def || !is_limb_thief(&a.body) {
            return None;
        }
        let parts = self.actors[def].body.branch(part);
        Some(LimbTheft { thief: a.id, pos: self.actors[def].pos, parts })
    }

    /// Hook in `resolve_strike` just after a sever's `cut`: the thief
    /// grafts the parts that fell (the cut part first, then what hung on
    /// it) onto its own open slots. Heads, torsos and seals stay on the
    /// floor, as do parts with no slot to go to.
    pub(super) fn steal_limb(&mut self, theft: Option<LimbTheft>) {
        let Some(theft) = theft else { return };
        let Some(t) = self.index_of(theft.thief) else { return };
        let mut taken = Vec::new();
        for id in theft.parts {
            let Some(i) = self.floor.iter().position(|(p, part)| *p == theft.pos && part.id == id) else { continue };
            let kind = self.floor[i].1.category();
            if matches!(kind, Category::Head | Category::Structural) || self.floor[i].1.left_alone() {
                continue;
            }
            let Some((holder, slot)) = free_place_for(&self.actors[t].body, kind) else { continue };
            let (pos, part) = self.floor.remove(i);
            let name = part.name();
            match self.actors[t].body.attach(holder, slot, part.clone()) {
                Ok(()) => {
                    self.actors[t].rules.ud3.stolen.push(id);
                    taken.push(name);
                }
                Err(_) => self.floor.push((pos, part)),
            }
        }
        if taken.is_empty() {
            return;
        }
        let who = self.subject(t);
        let (verb, own) = if self.actors[t].is_player() { ("stitch", "yourself") } else { ("stitches", "itself") };
        self.message(format!("{who} {verb} the {} onto {own}!", taken.join(" and the ")));
        if self.actors[t].is_player() {
            self.settle_inventory();
        }
    }

    /// Hook in `cut_inner`: a dead limb thief drops what it stole intact.
    pub(super) fn keep_stolen_parts(&self, idx: usize, alive: bool, mut intact: Vec<PartId>) -> Vec<PartId> {
        if !alive {
            intact.extend(self.actors[idx].rules.ud3.stolen.iter().copied());
        }
        intact
    }
}

// ---- Test helpers (src/tests/b3_undead_tests.rs) ----
#[cfg(test)]
impl Game {
    /// A sure hit roll from `att` on `def` with its attack number `n`.
    pub fn test_ud3_strike(&mut self, att: usize, def: usize, n: usize) -> Option<i32> {
        let atk = self.actors[att].body.attacks().remove(n);
        self.strike(att, def, &atk, None, 100)
    }

    /// The Raise dead hook of `enemy_act` for the actor at `idx`.
    pub fn test_ud3_act(&mut self, idx: usize) -> bool {
        self.undead_act(idx)
    }

    /// `att` severs `part` off `def` the way a sharp hit does
    /// (`resolve_strike`'s sever, with the limb thief's hooks).
    pub fn test_ud3_sever(&mut self, att: usize, def: usize, part: PartId) {
        let thief = self.thief_before_sever(att, def, part);
        let name = self.actors[att].name();
        self.cut(def, part, name, Cut::Sever);
        self.steal_limb(thief);
    }

    /// Put a status on the actor at `idx` through `inflict`.
    pub fn test_ud3_inflict(&mut self, idx: usize, kind: StatusKind) -> bool {
        self.inflict(idx, crate::status::Inflict::new(kind, 1, 3), "test", "the test", None)
    }
}
