//! Undead, creature batch 4 (groups to 75, Chig 2026-12-21): bloody
//! bones, bhoot, skeletal horse, gjenganger and sluagh. None of them has
//! tier 3 intelligence. Bodies are head-rooted like batch 3's undead
//! (index 0 the root head, index 1 the torso hanging from it).
//!
//! Every rule here already exists: Burrow, Incorporeal (`GHOSTLY_FORM`),
//! Charge, strike-inflicted poison and wing speed. Every number is a
//! GUESS, tuned in the bump sim (`sim_only`) to the power tiers.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::undead_b2::BLOODLESS_BONES;
use crate::creatures::undead_b3::{
    COLD_BLOOD, ECTOPLASM, GAUNT_ARM, GAUNT_FOOT, GAUNT_HAND, GAUNT_LEG, GHOSTLY_FORM, GRAVE_ARM, GRAVE_BANE,
    GRAVE_FOOT, GRAVE_LEG, SPECTRAL_ARM,
};
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

// Slot lists.
const UN4_H: &[Category] = &[S];
const UN4_FOUR_X2: &[Category] = &[H, L, L, L, L, X, X];
const UN4_FOUR_X3: &[Category] = &[H, L, L, L, L, X, X, X];
const UN4_TWO_X4: &[Category] = &[H, L, L, X, X, X, X];

// ---- Bloody bones: tier 1, size 2, Water. A skinned skeleton that
// lurks in ponds and under the stairs. ----

pub static BLOODY_BONES_SKULL: PartDef = head("bloody bones skull", UN4_H, 4, 1, 4.0, 8, sharp("bite", 1, 2, 1));
pub static BLOODY_BONES_RIBS: PartDef = torso("bloody bones ribcage", 7, 2, UN4_FOUR_X2, 20);
/// Pond water and old blood: it waits hidden (Burrow) until something is
/// next to it, then strikes first. Water: it lives in ponds. GUESS
/// (Burrow's once-per-body 0.5).
pub static BLOODY_BONES_LURK: PartDef =
    PartDef { element: Some(Element::Water), ..extra("bloody bones lurk", 2, 1, &[Burrow], 0.5) };

pub fn bloody_bones(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BLOODY_BONES_SKULL,
        &BLOODY_BONES_RIBS,
        &biped(&GAUNT_ARM, Some(&GAUNT_HAND), &GAUNT_LEG, Some(&GAUNT_FOOT)),
        &[(&BLOODY_BONES_LURK, 1)],
    )
}

// ---- Bhoot: tier 2, size 3. A restless ghost with backward feet. ----

pub static BHOOT_HEAD: PartDef = head("bhoot head", UN4_H, 8, 2, 5.0, 10, sharp("bite", 1, 3, 1));
pub static BHOOT_TORSO: PartDef = torso("bhoot torso", 16, 3, UN4_FOUR_X3, 20);
pub static BHOOT_HAND: PartDef = hand("bhoot clawed hand", 3, 1, sharp("claw", 1, 2, 1), 0.10, 1);
/// Its feet point backward. GUESS.
pub static BHOOT_FOOT: PartDef = foot("bhoot backward foot", 2, 1, blunt("kick", 1, 2, 1), 0.10);
/// Backward tracks: it is never quite where it seems to be. GUESS: +2
/// evasion (priced as the cat whiskers, the same effect).
pub static BHOOT_TRACKS: PartDef = extra("bhoot backward tracks", 2, 1, &[Evasion(2.0)], 0.0);

/// A ghost: incorporeal (the shared `GHOSTLY_FORM`), bloodless.
pub fn bhoot(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BHOOT_HEAD,
        &BHOOT_TORSO,
        &biped(&GRAVE_ARM, Some(&BHOOT_HAND), &GRAVE_LEG, Some(&BHOOT_FOOT)),
        &[(&BHOOT_TRACKS, 1), (&GHOSTLY_FORM, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Skeletal horse: tier 2, size 3. A bony steed that charges. ----

pub static SKELETAL_HORSE_SKULL: PartDef = head("skeletal horse skull", UN4_H, 8, 2, 5.0, 9, sharp("bite", 1, 3, 1));
pub static SKELETAL_HORSE_RIBS: PartDef = torso("skeletal horse ribcage", 18, 3, UN4_FOUR_X2, 25);
/// Fast bare legs. GUESS.
pub static SKELETAL_HORSE_LEG: PartDef = leg("skeletal horse leg", 4, 2, 26.0, 0.8);
pub static SKELETAL_HORSE_HOOF: PartDef = foot("skeletal horse hoof", 3, 1, blunt("kick", 1, 3, 1), 0.10);
/// A charge after two straight steps hits 3 harder. GUESS (priced as the
/// wendigo antlers' Charge 3).
pub static BONE_GALLOP: PartDef = extra("bone gallop", 2, 1, &[Charge(3)], 0.5);

pub fn skeletal_horse(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SKELETAL_HORSE_SKULL,
        &SKELETAL_HORSE_RIBS,
        &[(&SKELETAL_HORSE_LEG, Some(&SKELETAL_HORSE_HOOF), Lower); 4],
        &[(&BONE_GALLOP, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Gjenganger: tier 2, size 3. A revenant whose pinch sickens. ----

pub static GJENGANGER_HEAD: PartDef = head("gjenganger head", UN4_H, 13, 2, 5.0, 9, sharp("bite", 2, 3, 1));
pub static GJENGANGER_TORSO: PartDef = torso("gjenganger torso", 20, 3, UN4_FOUR_X3, 20);
/// Its pinch leaves a sickness: poison 1 for 4 turns (50%) and weakened
/// 1 for 2 turns (30%). GUESS.
pub static GJENGANGER_HAND: PartDef = PartDef {
    extra: &[
        StrikeInflict(Inflict::new(Poison, 1, 4).with_chance(50)),
        StrikeInflict(Inflict::new(Weakened, 1, 2).with_chance(30)),
    ],
    ..hand("gjenganger pinching hand", 3, 1, sharp("pinch", 2, 5, 1), 0.10, 1)
};

/// Element-less riser: weak to fire by its grave-dust bane; its own
/// sickness can't touch it (cold blood).
pub fn gjenganger(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GJENGANGER_HEAD,
        &GJENGANGER_TORSO,
        &biped(&GRAVE_ARM, Some(&GJENGANGER_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&COLD_BLOOD, 1), (&GRAVE_BANE, 1)],
    )
}

// ---- Sluagh: tier 3, size 3. A flock of the restless dead; it flies. ----

pub static SLUAGH_FACE: PartDef = head("sluagh shrieking face", UN4_H, 10, 2, 5.0, 11, sharp("bite", 2, 4, 1));
/// The flock itself: many small dead in one dark swirl, no legs.
pub static SLUAGH_FLOCK: PartDef = torso("sluagh flock", 28, 3, UN4_TWO_X4, 20);
pub static SLUAGH_TALON: PartDef = hand("sluagh talon", 3, 1, sharp("claw", 2, 5, 1), 0.10, 1);
/// Flight on a thousand ragged wings. GUESS: +30 speed, +2 evasion, -1
/// ranged evasion (a big dark cloud to shoot at).
pub static SLUAGH_WINGS: PartDef =
    extra("sluagh ragged wings", 3, 1, &[Speed(30.0), Evasion(2.0), RangedEvasion(-1.0), Flies(3)], 1.5);

pub fn sluagh(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SLUAGH_FACE,
        &SLUAGH_FLOCK,
        &[(&SPECTRAL_ARM, Some(&SLUAGH_TALON), Upper), (&SPECTRAL_ARM, Some(&SLUAGH_TALON), Upper)],
        &[(&SLUAGH_WINGS, 1), (&GHOSTLY_FORM, 1), (&ECTOPLASM, 1)],
    )
}
