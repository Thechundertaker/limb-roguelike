//! Mythic beasts from creature batch 2's fantastic group: peryton, barghest,
//! catoblepas, owlbear and nuckelavee. Builders and parts shared with other
//! groups stay in `creatures::fantastic_b2`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::fantastic_b2::*;
use crate::creatures::parts::*;
use crate::creatures::HORSE_TAIL;
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

/// Two arms, two legs, no extra.
const B2F_BARE_BIPED_SLOTS: &[Category] = &[H, L, L, L, L];

// ---- Peryton: tier 2, size 3. An antlered stag-bird that stoops. ----

pub static PERYTON_HEAD: PartDef = head("peryton head", B2F_HEAD_SLOTS, 8, 2, 5.0, 10, sharp("bite", 1, 2, 1)); // GUESS
pub static PERYTON_TORSO: PartDef = torso("peryton torso", 11, 3, B2F_BARE_BIPED_SLOTS, 20); // GUESS
pub static PERYTON_LEG: PartDef = leg("peryton leg", 5, 2, 25.0, 1.0); // GUESS
pub static PERYTON_HOOF: PartDef = foot("peryton hoof", 3, 1, blunt("kick", 1, 2, 1), 0.15); // GUESS
/// Wing limbs: buffet with their own blunt edge, and stoop onto prey: a
/// leap of up to 3 tiles every 5 turns (it was on a stand-in "stoop
/// feathers" extra, so a peryton with its wings torn off still flew). No
/// hand slot: a wing ends in feathers (consistency audit findings 26, 27
/// and 30). GUESS.
pub static PERYTON_WING: PartDef = PartDef {
    attack: blunt("buffet", 1, 1, 1),
    extra: &[Leap(3, 5), Flies(3)],
    point_bonus: 0.5,
    ..limb("peryton wing", Upper, 4, 2, false, 1.0, (0.0, 10.0, 1.0))
};
/// Head extra: peryton. Gores with every bump and knocks the target back
/// 1 tile. GUESS.
pub static PERYTON_ANTLERS: PartDef =
    PartDef { attack: sharp("gore", 1, 3, 1), ..extra("peryton antlers", 3, 1, &[Knockback(1)], 1.0) };

pub fn peryton(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &PERYTON_HEAD,
        &PERYTON_TORSO,
        &[],
        &[
            (&PERYTON_WING, None, Upper),
            (&PERYTON_WING, None, Upper),
            (&PERYTON_LEG, Some(&PERYTON_HOOF), Lower),
            (&PERYTON_LEG, Some(&PERYTON_HOOF), Lower),
        ],
        &[(&PERYTON_ANTLERS, 0)],
    )
}

// ---- Barghest: tier 3, size 3. A black hound whose howl unnerves. ----

pub static BARGHEST_HEAD: PartDef = head("barghest head", B2F_HEAD_SLOTS, 7, 2, 5.0, 11, sharp("bite", 2, 4, 2)); // GUESS
pub static BARGHEST_TORSO: PartDef = torso("barghest torso", 14, 3, TAILED_TORSO_SLOTS, 20); // GUESS
pub static BARGHEST_LEG: PartDef = limb("barghest leg", Lower, 5, 2, true, 1.0, (0.0, 20.0, 1.0)); // GUESS
pub static BARGHEST_PAW: PartDef = foot("barghest paw", 3, 1, sharp("claw", 1, 2, 1), 0.15); // GUESS
/// Head extra: barghest. Everything hostile within 4 tiles has 30% to
/// freeze (stunned 2 turns), every 8 turns. GUESS: "hesitate for 2
/// turns" in the list; a chance of stun is the nearest status.
pub static GRAVE_HOWL: PartDef =
    extra("grave howl", 2, 1, &[Burst(4, 8, Inflict::new(Stun, 0, 2).with_chance(30))], 0.0);
/// Torso extra: barghest. +2 evasion. GUESS.
pub static SHADOW_COAT: PartDef = extra("shadow coat", 3, 2, &[Evasion(2.0)], 0.0);

pub fn barghest(ids: &mut IdGen) -> Body {
    let leg = (&BARGHEST_LEG, Some(&BARGHEST_PAW), Lower);
    assemble_heads(
        ids,
        &BARGHEST_HEAD,
        &BARGHEST_TORSO,
        &[],
        &[leg, leg, leg, leg],
        &[(&GRAVE_HOWL, 0), (&SHADOW_COAT, 1)],
    )
}

// ---- Catoblepas: tier 3, size 4. Armoured, sluggish, rotten breath. ----

/// Its heavy head droops: it loses about 40% of its turns, played as -25
/// speed (GUESS: no self-hesitate rule exists).
pub static CATOBLEPAS_HEAD: PartDef = PartDef {
    extra: &[Speed(-15.0)],
    ..head("catoblepas drooping head", B2F_HEAD_SLOTS, 18, 3, 5.0, 7, blunt("butt", 3, 6, 2))
}; // GUESS
/// Armour 2: armored (1) plus 1 more on every torso hit. GUESS.
pub static CATOBLEPAS_TORSO: PartDef = PartDef {
    armored: true,
    extra: &[TorsoArmour(1)],
    point_bonus: 1.0,
    ..torso("catoblepas torso", 22, 4, &[H, L, L, L, L], 30)
};
pub static CATOBLEPAS_LEG: PartDef = leg("catoblepas leg", 7, 2, 18.0, 0.5); // GUESS
pub static CATOBLEPAS_HOOF: PartDef = foot("catoblepas hoof", 4, 2, blunt("stamp", 1, 3, 2), 0.15); // GUESS
/// Head extra: catoblepas. 2 tiles, poisons 2 a turn for 3 turns, every 5
/// turns. Wood (rot): element-only, and its poison is Wood poison. GUESS.
pub static ROT_BREATH: PartDef = PartDef {
    element: Some(Element::Wood),
    ..b2f_shooter(
        "rot breath",
        2,
        b2f_shot("breathe", (0, 0), 2, DamageType::Elemental, 2, 5, Some(Inflict::new(Poison, 2, 3))),
        &[],
        0.0,
    )
};

pub fn catoblepas(ids: &mut IdGen) -> Body {
    let leg = (&CATOBLEPAS_LEG, Some(&CATOBLEPAS_HOOF), Lower);
    assemble_heads(ids, &CATOBLEPAS_HEAD, &CATOBLEPAS_TORSO, &[], &[leg, leg, leg, leg], &[(&ROT_BREATH, 0)])
}

// ---- Owlbear: tier 4, size 4. Hugs and does not let go. ----

pub static OWLBEAR_HEAD: PartDef =
    head("owlbear beaked head", B2F_BARE_HEAD_SLOTS, 13, 2, 5.0, 10, sharp("peck", 3, 5, 2)); // GUESS
pub static OWLBEAR_TORSO: PartDef = torso("owlbear torso", 22, 4, B2F_BIPED_SLOTS, 25); // GUESS
pub static OWLBEAR_ARM: PartDef = limb("owlbear arm", Upper, 8, 2, true, 1.5, (1.0, 15.0, 1.0)); // GUESS
/// A held target takes 2 a turn (new rule, `Grab`). GUESS.
pub static OWLBEAR_CLAW: PartDef = PartDef {
    extra: &[Grab { damage: 2 }],
    point_bonus: 1.0,
    ..hand("owlbear clawed paw", 5, 2, sharp("maul", 3, 6, 2), 0.10, 0)
};
pub static OWLBEAR_LEG: PartDef = limb("owlbear leg", Lower, 8, 2, true, 1.0, (0.0, 24.0, 1.0)); // GUESS
pub static OWLBEAR_FOOT: PartDef = foot("owlbear foot", 4, 2, blunt("kick", 1, 2, 2), 0.15); // GUESS
/// Torso extra: owlbear. Below half HP, +30% damage (about +1 a hit).
/// GUESS.
pub static OWLBEAR_FURY: PartDef = extra("owlbear fury", 3, 1, &[WhenHurt(50, &Damage(0.3))], 0.5);

pub fn owlbear(ids: &mut IdGen) -> Body {
    let arm = (&OWLBEAR_ARM, Some(&OWLBEAR_CLAW), Upper);
    let leg = (&OWLBEAR_LEG, Some(&OWLBEAR_FOOT), Lower);
    assemble_heads(ids, &OWLBEAR_HEAD, &OWLBEAR_TORSO, &[], &[arm, arm, leg, leg], &[(&OWLBEAR_FURY, 1)])
}

// ---- Nuckelavee: tier 4, size 4. A horse and its rider grown into one. ----

pub static NUCKELAVEE_HORSE_HEAD: PartDef =
    head("nuckelavee horse head", B2F_HEAD_SLOTS, 11, 2, 5.0, 9, sharp("bite", 2, 3, 2)); // GUESS
/// The rider's head: the only smart head in the batch (tier 2 mind).
pub static NUCKELAVEE_RIDER_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("nuckelavee rider head", ANIMAL_HEAD_SLOTS, 7, 2, 5.0, 10, sharp("bite", 1, 2, 1))
}; // GUESS
/// Joined torso: the horse's head slot (empty: the torso hangs from it),
/// the rider's head, two long arms and four legs.
/// Water (the Orkney sea demon).
pub static NUCKELAVEE_TORSO: PartDef = PartDef {
    element: Some(Element::Water),
    ..torso("nuckelavee joined torso", 22, 4, &[H, H, L, L, L, L, L, L, X], 25)
}; // GUESS
pub static NUCKELAVEE_LEG: PartDef = leg("nuckelavee leg", 7, 2, 20.0, 0.5); // GUESS
pub static NUCKELAVEE_HOOF: PartDef = foot("nuckelavee hoof", 4, 2, blunt("kick", 1, 2, 2), 0.15); // GUESS
/// Long arms: an arm strike hits every adjacent tile (new rule, `Sweep`).
/// GUESS.
pub static NUCKELAVEE_ARM: PartDef = PartDef {
    attack: blunt("sweep", 2, 4, 2),
    extra: &[Sweep],
    point_bonus: 1.0,
    ..limb("nuckelavee long arm", Upper, 7, 2, true, 1.5, (0.5, 12.0, 0.5))
};

pub fn nuckelavee(ids: &mut IdGen) -> Body {
    let leg = (&NUCKELAVEE_LEG, Some(&NUCKELAVEE_HOOF), Lower);
    let arm = (&NUCKELAVEE_ARM, None, Upper);
    assemble_heads(
        ids,
        &NUCKELAVEE_HORSE_HEAD,
        &NUCKELAVEE_TORSO,
        &[&NUCKELAVEE_RIDER_HEAD],
        &[arm, arm, leg, leg, leg, leg],
        // A horse's body has a horse's tail, like every other one.
        &[(&BLIGHT_BREATH, 0), (&HORSE_TAIL, 1)],
    )
}
