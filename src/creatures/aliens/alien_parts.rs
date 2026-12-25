//! Alien parts: bulb skull, lamprey crown, grey trunk, saucer hull,
//! backward leg, probe finger, spore vents.
//!
//! A first few of the design's pool, enough to try the rules for alien
//! parts on every kind of part. All numbers are GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::status::{Inflict, StatusKind};
use Category::{Extra as X, Head as H, Limb as L};
use ExtraEffect::{Evasion, Flies, HealOnHit, Leap, OnStruck, StrikeInflict};

/// Every alien part. Not in `ALL_PARTS` on purpose (see `NOTES.md`).
pub static ALIEN_PARTS: &[&PartDef] =
    &[&BULB_SKULL, &LAMPREY_CROWN, &GREY_TRUNK, &SAUCER_HULL, &BACKWARD_LEG, &PROBE_FINGER, &SPORE_VENTS];

/// Make a template an alien part.
const fn alien(def: PartDef) -> PartDef {
    PartDef { alien: Some(Share::Full), ..def }
}

/// Sees far and aims well, but has no attack.
pub static BULB_SKULL: PartDef = alien(smart_head("bulb skull", &[], 12, 3, 9.0, 14, ALIEN_INTELLIGENCE, None));

pub static LAMPREY_CROWN: PartDef = alien(PartDef {
    extra: &[HealOnHit(2)],
    ..smart_head("lamprey crown", &[], 14, 2, 6.0, 9, ALIEN_INTELLIGENCE, sharp("latch onto", 3, 7, 2))
});

pub static GREY_TRUNK: PartDef =
    alien(PartDef { extra: &[Evasion(4.0)], ..torso("grey trunk", 18, 2, &[H, L, L, L, L, X], 25) });

pub static SAUCER_HULL: PartDef =
    alien(PartDef { extra: &[Flies(4)], ..torso("saucer hull", 30, 4, &[H, L, L, L, L, X], 35) });

pub static BACKWARD_LEG: PartDef = alien(PartDef { extra: &[Leap(3, 8)], ..leg("backward leg", 12, 2, 32.0, 3.0) });

pub static PROBE_FINGER: PartDef = alien(PartDef {
    extra: &[StrikeInflict(Inflict::new(StatusKind::Numbed, 0, 3).with_chance(50))],
    ..hand("probe finger", 8, 1, sharp("probe", 2, 6, 1), 0.2, 2)
});

pub static SPORE_VENTS: PartDef =
    alien(extra("spore vents", 6, 1, &[OnStruck(Inflict::new(StatusKind::Blinded, 2, 2).with_chance(50))], 0.0));
