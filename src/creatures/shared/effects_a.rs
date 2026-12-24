//! Group A extra effects on the body side: extras that attack (their own
//! `PartDef::attack` joins every bump, see `Game::bump_attacks`) and extras
//! that move (charge, leap, knockback, reach). The game side (bumps,
//! knockback, leaps, enemy AI) lives in `src/game/strike_move.rs`.

use crate::body::{Body, Category, ExtraEffect, PartDef, PartId};

impl PartDef {
    /// `ExtraEffect::describe_all` for effects of this extra. With no
    /// attack of its own, a `StrikeInflict` is on the hits of the part it
    /// grows on (the hellhound maw), and the text says so.
    pub fn describe_extra_effects(&self, effects: &[ExtraEffect]) -> String {
        let one = |e: &ExtraEffect| match e {
            ExtraEffect::StrikeInflict(i) if self.attack.is_none() => {
                format!("hits of the part it grows on: {}", i.describe())
            }
            _ => e.describe(),
        };
        effects.iter().map(one).collect::<Vec<_>>().join(", ")
    }

    /// What an extra does, in plain words for the part info panel: its
    /// effects, then its own attacks ("no effect" if nothing).
    #[cfg_attr(not(test), allow(dead_code))] // the panel uses `upside_text` (extras pass)
    pub fn extra_text(&self) -> String {
        let mut out = Vec::new();
        if !self.extra.is_empty() {
            out.push(self.describe_extra_effects(self.extra));
        }
        if self.attack.is_some() {
            out.push("its attack joins every bump".to_string());
        }
        if let Some(r) = &self.ranged {
            out.push(format!("{} (fire with T)", r.describe_el(self.attack_element())));
        }
        if out.is_empty() {
            "no effect".to_string()
        } else {
            out.join(", ")
        }
    }
}

impl Body {
    /// An extra that works as a hand (`ExtraEffect::Hand`, an elephant's
    /// trunk): it holds weapons with its own grip.
    pub fn is_hand_extra(&self, id: PartId) -> bool {
        self.part(id).is_some_and(|p| p.category() == Category::Extra && p.def.extra.contains(&ExtraEffect::Hand))
    }

    /// Damage a charge adds to its first hit (`ExtraEffect::Charge`).
    pub fn charge_bonus(&self) -> i32 {
        crate::body::extra_total!(self, Charge) as i32
    }

    /// Whether a charge's first hit knocks the target back.
    pub fn charge_knocks_back(&self) -> bool {
        self.extra_sum(|e| if e == ExtraEffect::ChargeKnockback { 1.0 } else { 0.0 }) > 0.0
    }

    /// The body's leap as (tiles, turns between leaps): the longest of its
    /// leaping extras, or None.
    pub fn leap(&self) -> Option<(i32, i32)> {
        self.parts
            .iter()
            .flat_map(|p| p.working_effects())
            .filter_map(|e| if let ExtraEffect::Leap(r, t) = e { Some((r, t)) } else { None })
            .max_by_key(|(r, t)| (*r, -*t))
    }
}

/// The effects of the part making an attack: those on the attacking part
/// itself (a horn's knockback), or none if it is gone (or doused by fire,
/// extras pass).
/// Extras an organ gave the part count as its own (`Part::extras`).
pub fn own_effects(body: &Body, part: PartId) -> Vec<ExtraEffect> {
    body.part(part).filter(|p| !p.is_shut_down()).map_or_else(Vec::new, |p| p.extras().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::IdGen;
    use crate::creatures::{bugs, humanoids_b1, mundane};

    #[test]
    fn group_a_effects_read_in_plain_words() {
        assert_eq!(ExtraEffect::Knockback(1).describe(), "its hits knock the target back 1 tile");
        assert_eq!(ExtraEffect::Charge(3).describe(), "+3 damage on a bump after 2+ straight steps");
        assert_eq!(ExtraEffect::Leap(4, 6).describe(), "leap up to 4 tiles every 6 turns (J)");
        assert_eq!(ExtraEffect::OneShot.describe(), "strikes once, then tears off");
        assert_eq!(ExtraEffect::HealOnHit(2).describe(), "each hit heals its owner 2 HP");
        assert_eq!(ExtraEffect::Hand.describe(), "holds gear like a hand");
        assert_eq!(
            mundane::BOAR_TUSKS.extra_text(),
            "+1 damage on a bump after 2+ straight steps, its attack joins every bump"
        );
        assert_eq!(
            bugs::RHINO_HORN.extra_text(),
            "its hits knock the target back 1 tile, -10 speed, its attack joins every bump"
        );
        assert_eq!(mundane::FROG_TONGUE.extra_text(), "lash: 2 tiles, 1-2 blunt (fire with T)");
        assert_eq!(
            crate::creatures::GAUZY_WINGS.extra_text(),
            "+15 speed, downside: hits on it deal 2 more damage, flies up to size 2"
        );
    }

    #[test]
    fn leap_charge_and_hand_come_from_extras() {
        let mut ids = IdGen::default();
        assert_eq!(bugs::giant_flea(&mut ids).leap(), Some((4, 6)));
        assert_eq!(bugs::giant_grasshopper(&mut ids).leap(), Some((2, 3)));
        assert_eq!(mundane::boar(&mut ids).leap(), None);
        let goat = mundane::goat(&mut ids);
        assert_eq!(goat.charge_bonus(), 3);
        assert!(!goat.charge_knocks_back());
        let bull = mundane::bull(&mut ids);
        assert_eq!(bull.charge_bonus(), 5);
        assert!(bull.charge_knocks_back());
        assert_eq!(humanoids_b1::minotaur(&mut ids).charge_bonus(), 5);
        let elephant = mundane::elephant(&mut ids);
        let trunk = elephant.parts.iter().find(|p| std::ptr::eq(p.def, &mundane::ELEPHANT_TRUNK)).unwrap().id;
        assert!(elephant.is_hand(trunk));
        assert_eq!(elephant.hands(), vec![trunk]);
        assert_eq!(elephant.grip(trunk), 3);
        assert!(elephant.can_carry());
    }

    #[test]
    fn attacking_extras_show_in_the_body_attacks() {
        let mut ids = IdGen::default();
        let boar = mundane::boar(&mut ids);
        assert!(boar.attacks().iter().any(|a| a.verb == "gore" && a.source_name == "charging tusks"));
        let frog = mundane::frog(&mut ids);
        let r = frog.ranged_attacks();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].range.map(|r| r.max), Some(2));
    }
}
