//! The conquerors' special parts (Chig): claiming hand, bombardment beacon,
//! siege spine, executioner's arm, leash tendril, tribute gland, oath crown
//! and mirror plate. Each has a rule against whoever fights its owner, which
//! turns on the owner once the part breaks (`body::ConquerorRule`).
//!
//! Nobody else ever gets one, so they are in neither `ALL_PARTS` nor
//! `ALIEN_PARTS`. All numbers are GUESS.

use super::alien_parts::alien;
use crate::body::*;
use crate::creatures::parts::*;
use Category::{Extra as X, Head as H, Limb as L};
use ConquerorRule::*;
use ExtraEffect::Conqueror;
use LimbPos::Upper;

/// Every special part, in the order of `ConquerorRule::ALL`.
pub static CONQUEROR_PARTS: &[&PartDef] = &[
    &CLAIMING_HAND,
    &BOMBARDMENT_BEACON,
    &SIEGE_SPINE,
    &EXECUTIONERS_ARM,
    &LEASH_TENDRIL,
    &TRIBUTE_GLAND,
    &OATH_CROWN,
    &MIRROR_PLATE,
];

pub static CLAIMING_HAND: PartDef = alien(PartDef {
    extra: &[Conqueror(Claims)],
    point_bonus: 2.0,
    ..hand("claiming hand", 14, 2, sharp("claw", 4, 8, 2), 0.2, 2)
});

pub static BOMBARDMENT_BEACON: PartDef = alien(extra("bombardment beacon", 12, 2, &[Conqueror(Bombards)], 2.0));

pub static SIEGE_SPINE: PartDef = alien(PartDef {
    armored: true,
    extra: &[Conqueror(Shields)],
    point_bonus: 2.0,
    ..torso("siege spine", 34, 4, &[H, L, L, L, L, X], 30)
});

pub static EXECUTIONERS_ARM: PartDef = alien(PartDef {
    attack: sharp("cleave", 4, 8, 3),
    extra: &[Conqueror(Executes)],
    point_bonus: 2.0,
    ..limb("executioner's arm", Upper, 16, 3, false, 3.0, (1.0, 12.0, 1.0))
});

pub static LEASH_TENDRIL: PartDef = alien(PartDef {
    attack: blunt("lash", 3, 7, 2),
    extra: &[Conqueror(Leashes)],
    point_bonus: 2.0,
    ..limb("leash tendril", Upper, 14, 2, false, 2.0, (0.0, 12.0, 1.0))
});

pub static TRIBUTE_GLAND: PartDef = alien(extra("tribute gland", 12, 2, &[Conqueror(TakesTribute)], 2.0));
pub static OATH_CROWN: PartDef = alien(extra("oath crown", 12, 2, &[Conqueror(BindsByOath)], 2.0));
pub static MIRROR_PLATE: PartDef = alien(extra("mirror plate", 14, 2, &[Conqueror(Mirrors)], 2.0));
