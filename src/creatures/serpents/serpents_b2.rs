//! Dragons and serpents from creature batch 2's fantastic group:
//! amphisbaena, vouivre, wyvern and sandworm. Builders and parts shared with
//! other groups stay in `creatures::fantastic_b2`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::fantastic_b2::*;
use crate::creatures::parts::*;
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Amphisbaena: tier 2, size 2. A serpent with a head at each end. ----

/// Venom: its sharp bites poison 1 a turn for 3 turns (on the head
/// itself, so both heads carry it). GUESS.
pub static AMPHISBAENA_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 3))],
    point_bonus: 0.5,
    ..head("amphisbaena head", B2F_BARE_HEAD_SLOTS, 14, 1, 5.0, 8, sharp("bite", 3, 5, 1))
};
/// The serpent body: slithers, holds the tail-end head and its extra.
/// GUESS.
pub static AMPHISBAENA_BODY: PartDef = PartDef {
    lower_speed: 50.0,
    lower_evasion: 2.5,
    point_bonus: 0.5,
    ..torso("amphisbaena body", 15, 2, &[H, H, X], 15)
};
/// Torso extra: amphisbaena. A cut head crawls back and reattaches after
/// 5 turns (new rule, `BoneKnit`, heads only).
pub static TWIN_KNIT: PartDef = extra("twin-end knit", 2, 1, &[BoneKnit { turns: 5, heads_only: true }], 1.0);

/// Re-price pass (2026-12-21): bites 2-5 to 3-5, body 14 to 15 HP. GUESS.
pub fn amphisbaena(ids: &mut IdGen) -> Body {
    assemble_heads(ids, &AMPHISBAENA_HEAD, &AMPHISBAENA_BODY, &[&AMPHISBAENA_HEAD], &[], &[(&TWIN_KNIT, 1)])
}

// ---- Vouivre: tier 3, size 3. A winged serpent with a carbuncle eye. ----

/// Metal (the gem eye), for its affinity only: its bite stays plain.
pub static VOUIVRE_HEAD: PartDef = PartDef {
    element: Some(Element::Metal),
    affinity_only: true,
    ..head("vouivre gem-eyed head", B2F_HEAD_SLOTS, 15, 2, 6.0, 10, sharp("bite", 3, 7, 2))
}; // GUESS
/// A serpent body: it slithers. 14 HP (was 16) now that its wings carry
/// it in a leap (tier re-sim). GUESS.
pub static VOUIVRE_BODY: PartDef = PartDef {
    lower_speed: 55.0,
    lower_evasion: 2.0,
    point_bonus: 0.5,
    ..torso("vouivre body", 14, 3, &[H, L, L, X], 20)
};
/// Wing limbs: they buffet, and they carry it: a leap of up to 3 tiles
/// every 6 turns. No hand slot (consistency audit findings 26 and 30).
/// GUESS.
pub static VOUIVRE_WING: PartDef = PartDef {
    attack: blunt("buffet", 1, 2, 2),
    extra: &[Leap(3, 6), Flies(3)],
    point_bonus: 0.5,
    ..limb("vouivre wing", Upper, 5, 2, false, 1.0, (0.0, 15.0, 1.0))
};
/// Head extra: vouivre. A glare: 3 tiles, 25% to stun 1 turn, every 4
/// turns. Metal (a gem), element-only. GUESS.
pub static CARBUNCLE_EYE: PartDef = PartDef {
    element: Some(Element::Metal),
    ..b2f_shooter(
        "carbuncle eye",
        2,
        b2f_shot("glare", (0, 0), 1, DamageType::Elemental, 3, 4, Some(Inflict::new(Stun, 0, 1).with_chance(25))),
        &[],
        0.0,
    )
};
/// Torso extra: vouivre. Strikes with every bump; a hit slows the target
/// (-30 speed) for 2 turns. GUESS.
/// Point bonus 0.5 (was 1.0): the 2-5 coil; the formula prices the slow.
pub static COIL_TAIL: PartDef = PartDef {
    attack: blunt("coil", 2, 5, 2),
    ..extra("coil tail", 4, 2, &[StrikeInflict(Inflict::new(Slow, 30, 2))], 0.5)
};

pub fn vouivre(ids: &mut IdGen) -> Body {
    let wing = (&VOUIVRE_WING, None, Upper);
    assemble_heads(ids, &VOUIVRE_HEAD, &VOUIVRE_BODY, &[], &[wing, wing], &[(&CARBUNCLE_EYE, 0), (&COIL_TAIL, 1)])
}

// ---- Wyvern: tier 4, size 4. Two legs, two wings, a venomous tail. ----

pub static WYVERN_HEAD: PartDef = head("wyvern head", B2F_BARE_HEAD_SLOTS, 14, 2, 6.0, 10, sharp("bite", 3, 6, 2)); // GUESS
pub static WYVERN_TORSO: PartDef = torso("wyvern torso", 20, 4, B2F_BIPED_SLOTS, 25); // GUESS
pub static WYVERN_LEG: PartDef = limb("wyvern leg", Lower, 8, 2, true, 1.0, (0.0, 26.0, 1.5)); // GUESS
pub static WYVERN_TALON: PartDef = foot("wyvern talon", 4, 2, sharp("rake", 1, 3, 2), 0.15); // GUESS
/// Wing limbs: a buffet knocks the target back 1 tile, and they carry
/// it: a leap of up to 3 tiles every 5 turns. No hand slot (consistency
/// audit findings 26 and 30). GUESS.
pub static WYVERN_WING: PartDef = PartDef {
    attack: blunt("buffet", 2, 3, 2),
    extra: &[Knockback(1), Leap(3, 5), Flies(4)],
    point_bonus: 1.0,
    ..limb("wyvern wing", Upper, 6, 2, false, 1.0, (0.0, 12.0, 1.0))
};
/// Torso extra: wyvern. Strikes with every bump; a hit poisons 2 a turn
/// for 3 turns. GUESS.
/// Point bonus 1.0 (was 1.5): the 2-4 sting (as the scorpion tail); the formula prices the poison.
pub static VENOM_TAIL: PartDef = PartDef {
    attack: sharp("sting", 2, 4, 2),
    ..extra("wyvern venom tail", 4, 2, &[StrikeInflict(Inflict::new(Poison, 2, 3))], 1.0)
};

pub fn wyvern(ids: &mut IdGen) -> Body {
    let wing = (&WYVERN_WING, None, Upper);
    let leg = (&WYVERN_LEG, Some(&WYVERN_TALON), Lower);
    assemble_heads(ids, &WYVERN_HEAD, &WYVERN_TORSO, &[], &[wing, wing, leg, leg], &[(&VENOM_TAIL, 1)])
}

// ---- Sandworm: tier 5, size 5. A maw on three burrowing segments. ----

pub static SANDWORM_MAW: PartDef = PartDef {
    element: Some(Element::Earth),
    affinity_only: true,
    ..head("sandworm maw", B2F_BARE_HEAD_SLOTS, 44, 3, 8.0, 6, sharp("bite", 8, 13, 3))
}; // GUESS
/// The front segment: holds the next segment, the gullet and the
/// burrowing hide. Every segment slithers. GUESS.
pub static SANDWORM_FRONT: PartDef = PartDef {
    element: Some(Element::Earth),
    lower_speed: 50.0,
    lower_evasion: 1.0,
    ..torso("sandworm front segment", 40, 5, &[H, S, X, X], 30)
};
pub static SANDWORM_MIDDLE: PartDef =
    PartDef { element: Some(Element::Earth), lower_speed: 30.0, ..torso("sandworm middle segment", 24, 5, &[S], 20) }; // GUESS
pub static SANDWORM_TAIL: PartDef =
    PartDef { element: Some(Element::Earth), lower_speed: 10.0, ..torso("sandworm tail segment", 20, 4, &[], 15) }; // GUESS
/// Front-segment extra: a bite on a size 1-3 target swallows it into this
/// segment: 3 damage a turn until the segment is cut (new rule, `Swallow`).
pub static SANDWORM_GULLET: PartDef = extra("sandworm gullet", 4, 2, &[Swallow { damage: 4, max_size: 3 }], 1.5);
/// Front-segment extra: out of sight it digs in and surfaces next to its
/// prey (new rule, `Burrow`). Size class 5 makes it travel buried toward
/// prey it senses (`moves_buried`).
pub static BURROWING_HIDE: PartDef =
    PartDef { element: Some(Element::Earth), ..extra("burrowing hide", 4, 2, &[Burrow], 0.5) };

pub fn sandworm(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&SANDWORM_MAW, None, Lower),
            (&SANDWORM_FRONT, Some(0), Lower),
            (&SANDWORM_MIDDLE, Some(1), Lower),
            (&SANDWORM_TAIL, Some(2), Lower),
            (&SANDWORM_GULLET, Some(1), Lower),
            (&BURROWING_HIDE, Some(1), Lower),
        ],
    )
}
