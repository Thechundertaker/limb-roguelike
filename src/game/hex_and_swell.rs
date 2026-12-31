//! Creature batch 3, humanoids: the two new rules and the weapons the
//! humanoids spawn holding.
//!
//! - Hex (`ExtraEffect::Hex`, the witch): the part's natural ranged hit
//!   puts one random status on its target, from Slow, Weakened,
//!   AccuracyDown, Frightened and Rotting, and the log names it.
//! - Swell (`ExtraEffect::Swell`, the spriggan): the first time the
//!   torso drops below half its HP, the body grows one size for good: the
//!   torso's part becomes a copy one size larger (so the size class goes
//!   up), it heals 2, and every hit it lands deals 1 more. The grown torso
//!   is how the game remembers it swelled, so it happens once per body.
//! - Given weapons (`humanoids_b3::given_weapons`,
//!   `celestials_shared::given_weapon`): a creature the doc
//!   says "holds" a weapon spawns holding that gear, like the ogre's maul,
//!   and never drops it for its bare hands (`Body::given_gear`, first
//!   weapon only).
//!
//! Hooks (one line each in the shared code):
//! - `Game::fire_natural`: `hex_after_shot` (a hex lands; a shot may make
//!   its target swell).
//! - `Game::strike_with`: `swell_after_strike` (either side may swell).
//! - The end of each actor's turn, beside `tick_natural_rules`: `tick_swell` (status
//!   damage may make it swell).
//! - `Game::damage_after_statuses`: `swell_damage_bonus` (+1 a hit once swollen).
//! - `Game::add_creature`: `hand_out_weapon` (given weapons).

use super::status_fx::{capitalised, owned_text};
use super::*;
use crate::body::organ_variant;
use crate::status::{Inflict, StatusKind};

/// The statuses a hex picks from, each with its (power, turns). GUESS.
pub const HEX_CURSES: [(StatusKind, i32, i32); 5] = [
    (StatusKind::Slow, 30, 3),
    (StatusKind::Weakened, 1, 3),
    (StatusKind::AccuracyDown, 2, 3),
    (StatusKind::Frightened, 30, 3),
    (StatusKind::Rotting, 1, 3),
];
/// HP the torso heals when it swells (the doc).
pub const SWELL_HEAL: i32 = 2;
/// Extra damage each hit of a swollen body deals ("hits as a size
/// larger"). GUESS.
pub const SWELL_DAMAGE: i32 = 1;

/// Whether part `part` carries a hex.
pub fn part_hexes(body: &Body, part: PartId) -> bool {
    body.part(part).is_some_and(|p| p.extras().any(|e| matches!(e, ExtraEffect::Hex(_))))
}

/// Whether the body can swell (a live Swell extra).
fn can_swell(body: &Body) -> bool {
    body.parts.iter().any(|p| p.extras().any(|e| e == ExtraEffect::Swell))
}

/// The body's torso: its biggest structural part.
fn biggest_torso(body: &Body) -> Option<&Part> {
    body.parts.iter().filter(|p| p.category() == Category::Structural).max_by_key(|p| p.def.size)
}

/// Whether the body has swollen: its torso is a grown copy of its
/// template.
pub fn has_swollen(body: &Body) -> bool {
    biggest_torso(body).is_some_and(|t| t.organ.value_def.is_some_and(|v| t.def.size > v.size)) && can_swell(body)
}

/// Extra damage each hit of this body deals: `SWELL_DAMAGE` once it
/// has swollen.
pub fn swell_damage_bonus(body: &Body) -> i32 {
    if has_swollen(body) {
        SWELL_DAMAGE
    } else {
        0
    }
}

impl Game {
    /// Hook at the end of `fire_natural`: a hex that hit puts a random
    /// curse on whoever it landed on, and the log names it; whoever a shot
    /// landed on may swell.
    pub(super) fn hex_after_shot(&mut self, att_id: u32, part: PartId, hit: Option<u32>) {
        if self.state != RunState::Playing {
            return;
        }
        let Some(v) = hit.and_then(|id| self.index_of(id)) else { return };
        self.swell_up(v);
        let Some(a) = self.index_of(att_id) else { return };
        if !part_hexes(&self.actors[a].body, part) {
            return;
        }
        let (kind, power, turns) = HEX_CURSES[self.rng.index(HEX_CURSES.len())];
        let part_name = self.actors[a].body.part(part).map_or("hex", |p| p.name());
        let hex = capitalised(&owned_text(self.actors[a].is_player(), self.actors[a].name(), part_name));
        let whom = self.object(v);
        self.message(format!("{hex} curses {whom}: {}.", kind.adjective()));
        let source = self.actors[a].name();
        let cause = self.cause(a, part_name);
        self.inflict(v, Inflict::new(kind, power, turns), source, &cause, None);
    }

    /// Hook in `strike_with` after a strike rolls: either side, hurt, may
    /// swell.
    pub(super) fn swell_after_strike(&mut self, att: u32, def: u32) {
        for id in [att, def] {
            if let Some(i) = self.index_of(id) {
                self.swell_up(i);
            }
        }
    }

    /// Hook at the end of each of an actor's turns, beside `tick_natural_rules`:
    /// status damage may make it swell.
    pub fn tick_swell(&mut self, idx: usize) {
        if idx < self.actors.len() && self.state == RunState::Playing {
            self.swell_up(idx);
        }
    }

    /// Swell: the first time a body with a Swell extra has its torso under
    /// half HP, the torso grows a size and heals `SWELL_HEAL`.
    fn swell_up(&mut self, idx: usize) {
        let a = &self.actors[idx];
        if !a.body.is_alive() || !can_swell(&a.body) || has_swollen(&a.body) {
            return;
        }
        let Some(t) = biggest_torso(&a.body) else { return };
        if t.hp * 2 >= t.max_hp() || t.organ.value_def.is_some() {
            return;
        }
        let tid = t.id;
        let Some(t) = self.actors[idx].body.part_mut(tid) else { return };
        let old = t.def;
        t.organ.value_def = Some(old);
        t.def = organ_variant(old, old.element, old.size + 1);
        t.hp = (t.hp + SWELL_HEAL).min(t.max_hp());
        if !self.unseen(idx) {
            let a = &self.actors[idx];
            let line = if a.is_player() {
                "You swell to a larger size!".to_string()
            } else {
                format!("The {} swells to a larger size!", a.name())
            };
            self.message(line);
        }
        self.note_limbs(idx);
    }

    /// Hook in `add_creature`: a creature that holds a weapon in the doc
    /// spawns holding it (one in each of its first `n` hands that can),
    /// whatever it was given to hold going in its pack. The first is its
    /// own (`Body::given_gear`): it never drops it for its bare hands.
    pub(super) fn hand_out_weapon(&mut self, id: u32) {
        let weapons =
            |s| creatures::humanoids_b3::given_weapons(s).or_else(|| creatures::celestials_shared::given_weapon(s));
        let Some(idx) = self.index_of(id) else { return };
        let Some((def, n)) = self.actors[idx].species.and_then(weapons) else {
            return;
        };
        let held: Vec<GearId> = self.actors[idx].body.grips.iter().map(|g| g.gear.id).collect();
        for g in held {
            if let Some(g) = self.actors[idx].body.release(g) {
                self.actors[idx].mind.pack.push(g);
            }
        }
        for i in 0..n {
            let gear = Gear::new(self.ids.next(), def);
            let gid = gear.id;
            let a = &mut self.actors[idx];
            let free: Vec<PartId> = a.body.hands().into_iter().filter(|h| a.body.grip_of(*h).is_none()).collect();
            let Some(hand) = free.into_iter().find(|h| {
                a.body.hands_for(*h, def.size).is_ok_and(|hs| hs.iter().all(|x| a.body.grip_of(*x).is_none()))
            }) else {
                return;
            };
            if let Ok(back) = a.body.hold(hand, gear) {
                a.mind.pack.extend(back);
                if i == 0 {
                    a.body.given_gear = Some(gid);
                }
            }
        }
    }
}
