//! The mutation extras (extras pass, section 4; draft
//! handoff/notes/mutation-extras-draft.md, M1-M25). The 18 in
//! `MUTATION_ONLY_EXTRAS` are on no species: mutated creatures roll them
//! (rarer than catalogue extras, see `mutate::MUTATION_ONLY_EXTRA_WEIGHT`)
//! and the player grafts them off a kill. The consistency audit gave four
//! to the species they are named after, so those are ordinary catalogue
//! extras now: the ink gland (rock kraken), phoenix feathers (phoenix),
//! hellhound maw (cerberus) and cyclops eye (cyclops). Others of the 25
//! drafted moved out of this file or were dropped. "Head" or "torso" in
//! each comment is where the draft puts it; like every other extra, the
//! code does not restrict it.
//!
//! `point_bonus` is 0.0 on every extra with a status or a natural ranged
//! attack: the status/ranged point formula prices those. The plain ones
//! carry a hand bonus in 0.5 steps, compared with similar catalogue
//! extras. Every number is a GUESS.

use crate::body::{DamageType, ExtraEffect, NaturalRanged, PartDef};
use crate::creatures::parts::*;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use ExtraEffect::*;

/// Natural shots lose this much hit chance per tile past the first, like
/// the other natural shots. GUESS.
const ONE_SHOT_FALLOFF: f32 = 5.0;

/// A one-shot natural attack out to `max` tiles, recharged every
/// `recharge` turns. `damage` (0, 0) carries only its status.
const fn one_shot_attack(
    verb: &'static str,
    damage: (i32, i32),
    kind: DamageType,
    max: i32,
    recharge: u32,
    inflict: Inflict,
) -> Option<NaturalRanged> {
    Some(NaturalRanged {
        verb,
        damage,
        size: 1,
        kind,
        range: RangeDef { min: 1, max, falloff: ONE_SHOT_FALLOFF },
        charges: 1,
        recharge,
        inflict: Some(inflict),
    })
}

// ---- Real animals (M1-M13) ----

/// M1, torso: octopus ink. A cloud that blinds and distracts nearby foes,
/// every 10 turns. No longer mutation only: the rock kraken carries it
/// (consistency audit finding 7).
/// Water (sea ink); its statuses stay neutral.
pub static INK_SAC: PartDef = PartDef {
    element: Some(Element::Water),
    ..extra(
        "ink gland",
        2,
        1,
        &[Burst(2, 10, Inflict::new(AccuracyDown, 3, 3)), Burst(2, 10, Inflict::new(Blinded, 3, 3))],
        0.0,
    )
};
/// M2, torso: electric eel. Shocks what hits it.
pub static ELECTRIC_ORGAN: PartDef = PartDef {
    element: Some(Element::Lightning),
    ..extra("electric organ", 3, 1, &[OnStruck(Inflict::new(Stun, 0, 1).with_chance(20))], 0.0)
};
// M3 (charging tusks) is the boar's own part now: `mundane::BOAR_TUSKS`
// (consistency audit, finding 4).
/// M4, torso: rattlesnake. Attackers hesitate; foes next to it back off.
/// Hesitate 20: hand point_bonus for the non-status part (formula prices the status), review 3. GUESS.
pub static RATTLE: PartDef = PartDef {
    point_bonus: 0.5,
    ..extra("rattle", 1, 1, &[Hesitate(20), Aura(1, Inflict::new(Frightened, 10, 1))], 0.0)
};
/// M5, torso: chameleon. Hard to hit while it holds still.
pub static CHAMELEON_SKIN: PartDef =
    PartDef { point_bonus: 0.5, ..extra("chameleon skin", 2, 1, &[WhenStill(&Evasion(3.0))], 0.0) };
/// M6, torso: adrenaline when badly hurt: faster, but shaky.
pub static ADRENAL_GLAND: PartDef =
    extra("adrenal gland", 2, 1, &[WhenHurt(40, &Speed(25.0)), WhenHurt(40, &Accuracy(-1.0))], 0.0);
// M7 (bombardier gland) is the giant bombardier beetle's own part now:
// `creatures::BOMBARDIER_GLAND` in `extras_c` (consistency audit, finding 3).
/// M8, torso: tortoise. A heavy armoured torso, slow to carry.
pub static HEAVY_SHELL: PartDef =
    PartDef { size: 3, point_bonus: 0.5, ..extra("heavy shell", 6, 1, &[TorsoArmour(2), Speed(-20.0)], 0.0) };
/// M9, torso: pufferfish. Below half HP it puffs up: armoured and spiny,
/// but slow.
pub static PUFFER_SAC: PartDef = PartDef {
    size: 2,
    point_bonus: 1.0,
    ..extra(
        "puffer sac",
        3,
        1,
        &[WhenHurt(50, &Armour(1)), WhenHurt(50, &Thorns { damage: 2, sharp: true }), WhenHurt(50, &Speed(-15.0))],
        0.0,
    )
};
/// M10, torso: hagfish. Slime saps what hits it, and makes its own grip
/// slip.
pub static SLIME_GLANDS: PartDef = PartDef {
    element: Some(Element::Water),
    ..extra("slime glands", 2, 1, &[OnStruck(Inflict::new(Weakened, 1, 3)), Grip(-1)], 0.0)
};
// M11 (roaring larynx) is the lion's own part now: `extras_c::ROARING_LARYNX`
// (consistency audit, finding 5).
/// M12, head: bighorn sheep. A thick skull that also rams on a charge.
pub static BIGHORN_SKULL: PartDef =
    PartDef { size: 2, point_bonus: 1.0, ..extra("bighorn skull", 5, 1, &[Protection(2), Charge(2)], 0.0) };
/// M13, head: horned lizard. Squirts blood in a foe's eyes, every 7 turns.
pub static BLOOD_SQUIRTING_EYES: PartDef = PartDef {
    ranged: one_shot_attack("squirt", (0, 0), DamageType::Blunt, 3, 7, Inflict::new(Blinded, 3, 4)),
    ..extra("blood-squirting eyes", 1, 1, &[], 0.0)
};

// ---- Fantastic (M14-M25) ----

/// M14, torso: burning plumage. Faster, and sets attackers alight. Fire.
/// No longer mutation only: the phoenix carries it (consistency audit
/// finding 2).
/// +10 speed: hand point_bonus for the non-status part (formula prices the status), review 3. GUESS.
pub static PHOENIX_FEATHERS: PartDef = PartDef {
    size: 2,
    point_bonus: 0.5,
    element: Some(Element::Fire),
    ..extra("phoenix feathers", 2, 1, &[Speed(10.0), OnStruck(Inflict::new(Burning, 1, 3).with_chance(50))], 0.0)
};
/// M15, head: the bites of the head it grows on (not of every head on
/// the body) may set the target burning: 35%, like other fire parts
/// (finding 45). Fire. No longer mutation only: one cerberus head carries
/// it (consistency audit finding 6).
pub static HELLHOUND_MAW: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra("hellhound maw", 3, 1, &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(35))], 0.0)
};
/// M16, torso: hard to hit, but every hit that lands goes deeper.
pub static WRAITH_SHROUD: PartDef =
    PartDef { size: 2, ..extra("wraith shroud", 2, 1, &[Evasion(2.0), RangedEvasion(2.0), Armour(-1)], 0.0) };
/// M17, head: foes near it lose their nerve.
pub static DREAD_MASK: PartDef = extra("dread mask", 3, 1, &[Aura(2, Inflict::new(Frightened, 15, 1))], 0.0);
/// M18, head: a wail that frightens one foe, every 8 turns.
pub static BANSHEE_THROAT: PartDef = PartDef {
    ranged: one_shot_attack("wail", (0, 0), DamageType::Blunt, 4, 8, Inflict::new(Frightened, 40, 3)),
    ..extra("banshee throat", 2, 1, &[], 0.0)
};
/// M19, head: a hex that leaves one foe open to every blow, every 7 turns.
pub static HEXING_EYE: PartDef = PartDef {
    ranged: one_shot_attack("hex", (0, 0), DamageType::Blunt, 4, 7, Inflict::new(Exposed, 2, 4)),
    ..extra("hexing eye", 1, 1, &[], 0.0)
};
/// M20, head: acid bites leave the wound rotting (Wood: Rotting 1 for 3
/// turns, was Exposed 1 for 3).
pub static ACID_DROOL: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("acid drool", 2, 1, &[BiteInflict(Inflict::new(Rotting, 1, 3))], 0.0)
};
/// M21, torso: a cold that freezes foes next to it (Water: a Freezing 1
/// aura, was Weakened 1), and slows its own blood.
pub static GRAVECOLD_HEART: PartDef = PartDef {
    element: Some(Element::Water),
    ..extra("gravecold heart", 3, 1, &[Aura(1, Inflict::new(Freezing, 1, 1)), Speed(-5.0)], 0.0)
};
/// M22, torso: hard to shoot, and dazzles whatever strikes it.
/// +3 ranged evasion: hand point_bonus for the non-status part (formula prices the status), review 3. GUESS.
pub static MIRROR_SCALES: PartDef = PartDef {
    element: Some(Element::Metal),
    size: 2,
    point_bonus: 0.5,
    ..extra("mirror scales", 3, 1, &[RangedEvasion(3.0), OnStruck(Inflict::new(Blinded, 2, 2).with_chance(33))], 0.0)
};
/// M23, torso: every attack hits harder, at the cost of its guard.
pub static BERSERKER_HEART: PartDef =
    PartDef { point_bonus: 0.5, ..extra("berserker heart", 3, 1, &[Damage(0.2), Evasion(-2.0)], 0.0) };
/// M24, head: a charge hits 3 harder and terrifies the target.
/// Charge 3: hand point_bonus for the non-status part (formula prices the status), review 3. GUESS.
pub static NIGHTMARE_HORN: PartDef = PartDef {
    size: 2,
    point_bonus: 0.5,
    ..extra("nightmare horn", 4, 1, &[Charge(3), ChargeInflict(Inflict::new(Frightened, 40, 3))], 0.0)
};
/// M25, head: one great eye. Sure aim, no depth perception. No longer
/// mutation only: the cyclops carries it (consistency audit finding 1).
pub static CYCLOPS_EYE: PartDef =
    PartDef { point_bonus: 0.5, ..extra("cyclops eye", 2, 1, &[Accuracy(3.0), Vision(-2)], 0.0) };

/// The 18 that are on no species, in draft order. They are in
/// `body::ALL_PARTS` too; mutation keeps them in their own, rarer list.
pub static MUTATION_ONLY_EXTRAS: &[&PartDef] = &[
    &ELECTRIC_ORGAN,
    &RATTLE,
    &CHAMELEON_SKIN,
    &ADRENAL_GLAND,
    &HEAVY_SHELL,
    &PUFFER_SAC,
    &SLIME_GLANDS,
    &BIGHORN_SKULL,
    &BLOOD_SQUIRTING_EYES,
    &WRAITH_SHROUD,
    &DREAD_MASK,
    &BANSHEE_THROAT,
    &HEXING_EYE,
    &ACID_DROOL,
    &GRAVECOLD_HEART,
    &MIRROR_SCALES,
    &BERSERKER_HEART,
    &NIGHTMARE_HORN,
    // Creature batch 3: new rules join at the rare weight.
    &crate::creatures::arthropods_b3::CORROSIVE_SALIVA,
];

/// Whether a part template is one of the mutation-only extras.
pub fn is_mutation_only(def: &PartDef) -> bool {
    MUTATION_ONLY_EXTRAS.iter().any(|d| std::ptr::eq(*d, def))
}
