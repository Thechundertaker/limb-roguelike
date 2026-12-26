//! The Confluence's rooms: each has one of the six elements. A blow with no
//! element of its own, a weapon's too and a creature's as well, counts as that
//! of the room its attacker stands in. Decided by Chig (2026-12-26) unless
//! marked GUESS.
//!
//! - Everything an elemental blow does follows from that: the affinities of
//!   whoever is hit, the chance of its status, what it passes through.
//! - A shot goes by the room it was made in, not the one it lands in (GUESS).
//! - A doorway belongs to no room, so a blow from one has no element (GUESS).
//! - Rooms joined by a door differ, and a floor has all six (GUESS).

use super::status_fx::capitalised;
use super::*;
use crate::element::ELEMENT_COUNT;
use crate::mapgen;

/// Rolls of a floor's elements before one that lacks some is taken as it is.
const TRIES: usize = 50;

/// An element for each of `rooms` rooms, joined by `doors`: one that none of
/// its neighbours has, and among those one the fewest rooms have so far.
pub(crate) fn roll_elements(rooms: usize, doors: &[(usize, usize)], rng: &mut Rng) -> Vec<Element> {
    let mut order: Vec<usize> = (0..rooms).collect();
    for i in (1..rooms).rev() {
        order.swap(i, rng.index(i + 1));
    }
    let mut out: Vec<Option<Element>> = vec![None; rooms];
    for r in order {
        let next_door =
            |e: Element| doors.iter().any(|(a, b)| (*a == r && out[*b] == Some(e)) || (*b == r && out[*a] == Some(e)));
        let used = |e: Element| out.iter().filter(|o| **o == Some(e)).count();
        // Six neighbours may leave none: then a clash has to do.
        let rank = |e: Element| (next_door(e), used(e));
        let best = Element::ALL.into_iter().map(rank).min();
        let fit: Vec<Element> = Element::ALL.into_iter().filter(|e| Some(rank(*e)) == best).collect();
        out[r] = Some(fit[rng.index(fit.len())]);
    }
    out.into_iter().flatten().collect()
}

impl Game {
    /// Hook in `fill_floor`: give each room of a Confluence its element.
    pub(super) fn charge_rooms(&mut self, doors: &[mapgen::Door]) {
        if self.theme != Theme::Confluence {
            return;
        }
        let pairs: Vec<(usize, usize)> = doors.iter().map(|d| (d.a, d.b)).collect();
        for _ in 0..TRIES {
            let elements = roll_elements(self.rooms.len(), &pairs, &mut self.rng);
            let whole = Element::ALL.iter().all(|e| elements.contains(e)) || elements.len() < ELEMENT_COUNT;
            self.rules.room_elements = elements;
            if whole {
                break;
            }
        }
    }

    /// The element of the room `pos` is in: None in a doorway, and on every
    /// floor but a Confluence.
    pub fn room_element(&self, pos: (i32, i32)) -> Option<Element> {
        if self.rules.room_elements.is_empty() {
            return None;
        }
        self.rules.room_elements.get(self.room_at(pos)?).copied()
    }

    /// The element of a blow or a shot `atk` by `attacker`, where it stands:
    /// its own (`attack_element_of`), or else its room's.
    pub fn strike_element(&self, attacker: &Actor, atk: &Attack) -> Option<Element> {
        attack_element_of(&attacker.body, atk).or_else(|| self.room_element(attacker.pos))
    }

    /// The element whose colour a tile of floor has, once the player knows it.
    pub fn floor_element(&self, pos: (i32, i32)) -> Option<Element> {
        (self.known_tile(pos) == Tile::Floor).then(|| self.room_element(pos)).flatten()
    }

    /// What the player's room does to their blows, for the sidebar.
    pub fn room_element_note(&self) -> Option<(Element, String)> {
        let e = self.room_element(self.player().pos)?;
        Some((e, format!("{} room: blows with no element are {} here", capitalised(e.name()), e.name())))
    }
}
