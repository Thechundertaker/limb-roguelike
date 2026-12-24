//! bugs creatures. See `creatures` (mod.rs) for the roster.
//!
//! Giant bugs: head-rooted bodies (head, then a thorax or shell hanging
//! from it), bare legs with no feet. All stats GUESS.

use crate::body::*;
use crate::creatures::effects_d1;
use crate::creatures::parts::*;
use crate::creatures::{
    ANTENNAE, ANTICOAGULANT_SPIT, BOMBARDIER_GLAND, COMPOUND_EYES, CURLING_PLATES, DRAGONFLY_WINGS, DUST_WINGS,
    EYESPOT_WINGS, GAUZY_WINGS, GLOW_LANTERN, SENSORY_LEGS, SPINNERETS, STRONGBACK, TYMBAL, TYMPANAL_EARS,
};
use Category::{Extra as X, Head as H, Limb as L};
use LimbPos::{Lower, Upper};

// ---- Slot lists ----

/// A bug thorax with six legs and no natural extra.
const SIX_LEG_SLOTS: &[Category] = &[H, L, L, L, L, L, L];
/// A dung beetle's shell: six legs, wings and the strongback.
const DUNG_SHELL_SLOTS: &[Category] = &[H, L, L, L, L, L, L, X, X];
/// A centipede's trunk: fourteen legs and its sensory legs.
const CENTIPEDE_TRUNK_SLOTS: &[Category] = &[H, L, L, L, L, L, L, L, L, L, L, L, L, L, L, X];

// ---- Giant ant: small, quick, nippy. Tier 1, size 1. ----

pub static ANT_HEAD: PartDef = PartDef {
    name: "giant ant head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 3,
    accuracy: 5.0,
    vision: 6,
    attack: Some(AttackDef { verb: "bite", damage: (1, 3), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static ANT_THORAX: PartDef = PartDef {
    name: "giant ant thorax",
    category: Category::Structural,
    max_hp: 4,
    size: 1,
    slots: SIX_LEG_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static ANT_LEG: PartDef = bare_leg("giant ant leg", 1, 1, 12.0, 0.4);

/// Giant ant: mandibles, six quick legs, antennae.
pub fn giant_ant(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &ANT_HEAD, &ANT_THORAX, &[(&ANT_LEG, 6)], &[], &[(&ANTENNAE, 0)])
}

// ---- Giant dung beetle: slow, armored, strong. Tier 1, size 2. ----

pub static DUNG_BEETLE_HEAD: PartDef = PartDef {
    name: "giant dung beetle head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 3,
    accuracy: 4.0,
    vision: 4,
    attack: Some(AttackDef { verb: "nip", damage: (1, 3), size: 1, kind: DamageType::Sharp }),
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static DUNG_BEETLE_SHELL: PartDef = PartDef {
    name: "giant dung beetle shell",
    category: Category::Structural,
    max_hp: 6,
    size: 2,
    slots: DUNG_SHELL_SLOTS,
    redirect: 30,
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
/// Strong legs: built for rolling dung balls, they kick a little.
pub static DUNG_BEETLE_LEG: PartDef =
    PartDef { lower_damage: 0.5, ..bare_leg("giant dung beetle leg", 2, 1, 7.0, 0.3) };

/// Giant dung beetle: armored shell, strong legs, wings and a strongback.
pub fn giant_dung_beetle(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &DUNG_BEETLE_HEAD,
        &DUNG_BEETLE_SHELL,
        &[(&DUNG_BEETLE_LEG, 6)],
        &[],
        &[(&BEETLE_WINGS, 1), (&STRONGBACK, 1)],
    )
}

// ---- Giant stag beetle: big armored pincers. Tier 2, size 2. ----

pub static STAG_BEETLE_HEAD: PartDef = PartDef {
    name: "giant stag beetle head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 10,
    size: 2,
    accuracy: 5.0,
    vision: 5,
    attack: Some(AttackDef { verb: "pinch", damage: (5, 8), size: 2, kind: DamageType::Sharp }),
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static STAG_BEETLE_SHELL: PartDef = PartDef {
    name: "giant stag beetle shell",
    category: Category::Structural,
    max_hp: 16,
    size: 2,
    slots: SHELL_SLOTS,
    redirect: 30,
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static STAG_BEETLE_LEG: PartDef = bare_leg("giant stag beetle leg", 2, 1, 10.0, 0.4);

/// Giant stag beetle: a big armored head with pincers, armored shell, wings.
/// Batch 3 balance pass: pinch 3-5 to 5-8, more head and shell HP. GUESS.
pub fn giant_stag_beetle(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &STAG_BEETLE_HEAD, &STAG_BEETLE_SHELL, &[(&STAG_BEETLE_LEG, 6)], &[], &[(&BEETLE_WINGS, 1)])
}

// ---- Giant cricket: fragile, jumps. Tier 1, size 1. ----

pub static CRICKET_HEAD: PartDef = PartDef {
    name: "giant cricket head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 4.0,
    vision: 7,
    attack: Some(AttackDef { verb: "bite", damage: (1, 3), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static CRICKET_THORAX: PartDef = PartDef {
    name: "giant cricket thorax",
    category: Category::Structural,
    max_hp: 4,
    size: 1,
    slots: SHELL_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static CRICKET_LEG: PartDef = bare_leg("giant cricket leg", 1, 1, 7.0, 0.3);
/// The big back legs: fast, springy, and they kick.
pub static CRICKET_JUMPING_LEG: PartDef =
    PartDef { lower_damage: 1.5, ..bare_leg("giant cricket jumping leg", 2, 1, 18.0, 1.0) };

/// Giant cricket: four walking legs, two jumping legs, tympanal ears.
pub fn giant_cricket(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &CRICKET_HEAD,
        &CRICKET_THORAX,
        &[(&CRICKET_LEG, 4), (&CRICKET_JUMPING_LEG, 2)],
        &[],
        &[(&TYMPANAL_EARS, 1)],
    )
}

// ---- Giant centipede: long, many-legged, venomous. Tier 2, size 2. ----

/// Venom fangs: its bites poison 1 a turn for 3 turns, so the bite itself
/// is a little lighter than the old plain "sting 4-7" (consistency audit,
/// finding 12). GUESS.
pub static CENTIPEDE_HEAD: PartDef = PartDef {
    name: "giant centipede head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 9,
    accuracy: 6.0,
    vision: 5,
    attack: Some(AttackDef { verb: "bite", damage: (3, 6), size: 1, kind: DamageType::Sharp }),
    extra: &[ExtraEffect::BiteInflict(crate::status::Inflict::new(crate::status::StatusKind::Poison, 1, 3))],
    // The formula does not price a status on a head. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static CENTIPEDE_TRUNK: PartDef = PartDef {
    name: "giant centipede trunk",
    category: Category::Structural,
    max_hp: 24,
    size: 2,
    slots: CENTIPEDE_TRUNK_SLOTS,
    redirect: 25,
    ..BLANK
};
pub static CENTIPEDE_LEG: PartDef = bare_leg("giant centipede leg", 2, 1, 10.0, 0.3);

/// Giant centipede: venom fangs, a long trunk on fourteen legs, sensory legs.
/// Batch 3 balance pass: harder bite, tougher head and trunk, sturdier and
/// quicker legs. Re-price pass (2026-12-21): trunk 18 to 24 HP. GUESS.
pub fn giant_centipede(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &CENTIPEDE_HEAD, &CENTIPEDE_TRUNK, &[(&CENTIPEDE_LEG, 14)], &[], &[(&SENSORY_LEGS, 1)])
}

// ---- Giant dragonfly: a sharp-eyed flier on weak legs. Tier 2, size 2. ----

pub static DRAGONFLY_HEAD: PartDef = PartDef {
    name: "giant dragonfly head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 8,
    accuracy: 5.0,
    vision: 10,
    attack: Some(AttackDef { verb: "bite", damage: (4, 7), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static DRAGONFLY_THORAX: PartDef = PartDef {
    name: "giant dragonfly thorax",
    category: Category::Structural,
    max_hp: 17,
    size: 2,
    slots: SHELL_SLOTS,
    redirect: 15,
    ..BLANK
};
/// Perching legs: poor walkers, the wings do the moving.
pub static DRAGONFLY_LEG: PartDef = bare_leg("giant dragonfly leg", 2, 1, 9.0, 0.8);

/// Giant dragonfly: compound eyes, six thin legs, dragonfly wings. Batch 3
/// balance pass: a harder bite, tougher head and thorax, nimbler legs. GUESS.
pub fn giant_dragonfly(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &DRAGONFLY_HEAD,
        &DRAGONFLY_THORAX,
        &[(&DRAGONFLY_LEG, 6)],
        &[],
        &[(&COMPOUND_EYES, 0), (&DRAGONFLY_WINGS, 1)],
    )
}

// ---- Giant termite: an armored soldier head on a soft body. Tier 1, size 1. ----

pub static TERMITE_HEAD: PartDef = PartDef {
    name: "giant termite soldier head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 4,
    accuracy: 4.0,
    vision: 3,
    attack: Some(AttackDef { verb: "bite", damage: (2, 3), size: 1, kind: DamageType::Sharp }),
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static TERMITE_THORAX: PartDef = PartDef {
    name: "giant termite thorax",
    category: Category::Structural,
    max_hp: 3,
    size: 1,
    slots: SIX_LEG_SLOTS,
    redirect: 5,
    ..BLANK
};
pub static TERMITE_LEG: PartDef = bare_leg("giant termite leg", 1, 1, 10.0, 0.4);

/// Giant termite: soldier head with mandibles, soft thorax, antennae.
pub fn giant_termite(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &TERMITE_HEAD, &TERMITE_THORAX, &[(&TERMITE_LEG, 6)], &[], &[(&ANTENNAE, 0)])
}

// ---- Giant mantis: scythe-armed ambusher. Tier 3, size 3. ----

/// A mantis thorax: a head, four walking legs, two raptor arms, wings.
const MANTIS_THORAX_SLOTS: &[Category] = &[H, L, L, L, L, L, L, X];

pub static MANTIS_HEAD: PartDef = PartDef {
    name: "giant mantis head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 7,
    accuracy: 6.0,
    vision: 10,
    attack: Some(AttackDef { verb: "bite", damage: (1, 3), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static MANTIS_THORAX: PartDef = PartDef {
    name: "giant mantis thorax",
    category: Category::Structural,
    max_hp: 26,
    size: 3,
    slots: MANTIS_THORAX_SLOTS,
    redirect: 35,
    ..BLANK
};
pub static MANTIS_LEG: PartDef = bare_leg("giant mantis leg", 2, 1, 11.0, 0.6);
/// Folded up in front, built for snatching.
pub static MANTIS_RAPTOR_ARM: PartDef = PartDef {
    name: "giant mantis raptor arm",
    category: Category::Limb,
    natural: LimbPos::Upper,
    max_hp: 5,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 1.5,
    lower_speed: 5.0,
    lower_evasion: 0.3,
    ..BLANK
};
pub static MANTIS_SCYTHE_CLAW: PartDef = PartDef {
    name: "giant mantis scythe claw",
    natural: LimbPos::Upper,
    max_hp: 4,
    attack: Some(AttackDef { verb: "slash", damage: (3, 6), size: 2, kind: DamageType::Sharp }),
    upper_eff: 0.10,
    ..BLANK
};

/// Giant mantis: compound eyes, four legs, two raptor arms with scythe
/// claws, gauzy wings.
pub fn giant_mantis(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&MANTIS_HEAD, None, Lower), (&MANTIS_THORAX, Some(0), Lower)];
    spec.extend((0..4).map(|_| (&MANTIS_LEG, Some(1), Lower)));
    spec.extend((0..2).map(|_| (&MANTIS_RAPTOR_ARM, Some(1), Upper)));
    spec.extend((6..8).map(|i| (&MANTIS_SCYTHE_CLAW, Some(i), Upper)));
    spec.push((&COMPOUND_EYES, Some(0), Lower));
    spec.push((&GAUZY_WINGS, Some(1), Lower));
    build(ids, &spec)
}

// ---- Giant bee: a one-sting wonder. Tier 1, size 1. ----

/// A bee thorax: six legs, wings and the stinger.
const BEE_THORAX_SLOTS: &[Category] = &[H, L, L, L, L, L, L, X, X];

pub static BEE_HEAD: PartDef = PartDef {
    name: "giant bee head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 5.0,
    vision: 8,
    attack: Some(AttackDef { verb: "bite", damage: (1, 2), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static BEE_THORAX: PartDef = PartDef {
    name: "giant bee thorax",
    category: Category::Structural,
    max_hp: 4,
    size: 1,
    slots: BEE_THORAX_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static BEE_LEG: PartDef = bare_leg("giant bee leg", 1, 1, 7.0, 0.3);
/// Stings hard once; the barbs keep it in the wound and it tears off.
pub static BARBED_STINGER: PartDef = PartDef {
    name: "barbed stinger",
    category: Category::Extra,
    max_hp: 1,
    attack: Some(AttackDef { verb: "sting", damage: (4, 7), size: 1, kind: DamageType::Sharp }),
    extra: &[ExtraEffect::OneShot],
    // A big hit, but only one. GUESS.
    point_bonus: 0.5,
    ..BLANK
};

/// Giant bee: six legs, gauzy wings and a barbed stinger.
pub fn giant_bee(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &BEE_HEAD, &BEE_THORAX, &[(&BEE_LEG, 6)], &[], &[(&GAUZY_WINGS, 1), (&BARBED_STINGER, 1)])
}

// ---- Giant rhinoceros beetle: a horned tank. Tier 3, size 3. ----

pub static RHINO_BEETLE_HEAD: PartDef = PartDef {
    name: "giant rhinoceros beetle head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 8,
    accuracy: 5.0,
    vision: 5,
    attack: Some(AttackDef { verb: "nip", damage: (2, 4), size: 1, kind: DamageType::Sharp }),
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static RHINO_BEETLE_SHELL: PartDef = PartDef {
    name: "giant rhinoceros beetle shell",
    category: Category::Structural,
    max_hp: 26,
    size: 3,
    slots: SHELL_SLOTS,
    redirect: 40,
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static RHINO_BEETLE_LEG: PartDef = bare_leg("giant rhinoceros beetle leg", 3, 1, 8.0, 0.3);
/// Head extra: a great horn that gores with every bump and throws the
/// target back. Named "beetle horn" so it is not confused with the
/// rhinoceros's own "rhinoceros horn"; a gore is sharp, like every other
/// gore (consistency audit, findings 38 and 41).
pub static RHINO_HORN: PartDef = PartDef {
    name: "beetle horn",
    category: Category::Extra,
    max_hp: 6,
    size: 2,
    attack: Some(AttackDef { verb: "gore", damage: (4, 7), size: 2, kind: DamageType::Sharp }),
    extra: &[ExtraEffect::Knockback(1), ExtraEffect::Speed(-10.0)],
    // An attack in every bump plus knockback. GUESS.
    point_bonus: 1.5,
    ..BLANK
};

/// Giant rhinoceros beetle: beetle horn on the head, armored shell, beetle
/// wings. Ranged-sim balance pass (5-tile starts): it was too easy, so a
/// harder gore and nip and a tougher shell. GUESS.
pub fn giant_rhinoceros_beetle(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &RHINO_BEETLE_HEAD,
        &RHINO_BEETLE_SHELL,
        &[(&RHINO_BEETLE_LEG, 6)],
        &[],
        &[(&RHINO_HORN, 0), (&BEETLE_WINGS, 1)],
    )
}

// ---- Giant earwig: pinches from behind. Tier 1, size 1. ----

/// A bug thorax with six legs and one natural extra.
const SIX_LEG_EXTRA_SLOTS: &[Category] = &[H, L, L, L, L, L, L, X];

pub static EARWIG_HEAD: PartDef = PartDef {
    name: "giant earwig head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 4.0,
    vision: 6,
    attack: Some(AttackDef { verb: "bite", damage: (1, 2), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static EARWIG_THORAX: PartDef = PartDef {
    name: "giant earwig thorax",
    category: Category::Structural,
    max_hp: 4,
    size: 1,
    slots: SIX_LEG_EXTRA_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static EARWIG_LEG: PartDef = bare_leg("giant earwig leg", 1, 1, 9.0, 0.3);
/// Torso extra: pincers on the tail end, joining every bump.
pub static FORCEPS: PartDef = PartDef {
    name: "forceps",
    category: Category::Extra,
    max_hp: 2,
    attack: Some(AttackDef { verb: "pinch", damage: (1, 3), size: 1, kind: DamageType::Sharp }),
    // An attack that joins every bump. GUESS.
    point_bonus: 0.5,
    ..BLANK
};

/// Giant earwig: six legs and forceps.
pub fn giant_earwig(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &EARWIG_HEAD, &EARWIG_THORAX, &[(&EARWIG_LEG, 6)], &[], &[(&FORCEPS, 1)])
}

// ---- Giant flea: tiny, armored, jumps far. Tier 1, size 1. ----

pub static FLEA_HEAD: PartDef = PartDef {
    name: "giant flea head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 4.0,
    vision: 6,
    attack: Some(AttackDef { verb: "bite", damage: (1, 2), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static FLEA_THORAX: PartDef = PartDef {
    name: "giant flea thorax",
    category: Category::Structural,
    max_hp: 4,
    size: 1,
    slots: SIX_LEG_EXTRA_SLOTS,
    redirect: 15,
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static FLEA_LEG: PartDef = bare_leg("giant flea leg", 1, 1, 8.0, 0.3);
/// The big back legs: springy like the cricket's, and they kick a little
/// (consistency audit, finding 44: they were barely better than its
/// walking legs).
pub static FLEA_JUMPING_LEG: PartDef =
    PartDef { lower_damage: 0.5, ..bare_leg("giant flea jumping leg", 1, 1, 18.0, 1.0) };
/// Torso extra: a springy pad that flings the flea across the room.
pub static RESILIN_PAD: PartDef = PartDef {
    name: "resilin pad",
    category: Category::Extra,
    max_hp: 1,
    // Downside: a hard landing slows it for a turn after each leap.
    extra: &[
        ExtraEffect::Leap(4, 6),
        ExtraEffect::OnUse(crate::status::Inflict::new(crate::status::StatusKind::Slow, 20, 1)),
    ],
    // A free 4-tile move. GUESS.
    point_bonus: 0.5,
    ..BLANK
};

/// Giant flea: armored thorax, four legs and two jumping legs, a resilin
/// pad to leap with.
pub fn giant_flea(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &FLEA_HEAD,
        &FLEA_THORAX,
        &[(&FLEA_LEG, 4), (&FLEA_JUMPING_LEG, 2)],
        &[],
        &[(&RESILIN_PAD, 1)],
    )
}

// ---- Giant grasshopper: a bigger, hoppier cricket. Tier 1, size 2. ----

pub static GRASSHOPPER_HEAD: PartDef = PartDef {
    name: "giant grasshopper head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 3,
    accuracy: 4.0,
    vision: 7,
    attack: Some(AttackDef { verb: "bite", damage: (1, 2), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static GRASSHOPPER_THORAX: PartDef = PartDef {
    name: "giant grasshopper thorax",
    category: Category::Structural,
    max_hp: 6,
    size: 2,
    slots: SIX_LEG_EXTRA_SLOTS,
    redirect: 15,
    ..BLANK
};
pub static GRASSHOPPER_LEG: PartDef = bare_leg("giant grasshopper leg", 1, 1, 7.0, 0.3);
/// The big back legs: springy, and they kick. They are what it hops
/// with: a leap of 2 tiles every 3 turns, a free short move (the leap sat
/// on its wings until the consistency audit, finding 27). GUESS.
pub static GRASSHOPPER_JUMPING_LEG: PartDef = PartDef {
    lower_damage: 1.0,
    extra: &[ExtraEffect::Leap(2, 3)],
    point_bonus: 0.5,
    ..bare_leg("giant grasshopper jumping leg", 2, 1, 16.0, 0.8)
};
/// Torso extra: short wings that carry each hop a little further: +5
/// speed (a third of what the fliers' gauzy wings give). GUESS.
pub static HOPPER_WINGS: PartDef =
    PartDef { name: "hopper wings", category: Category::Extra, max_hp: 2, extra: &[ExtraEffect::Speed(5.0)], ..BLANK };

/// Giant grasshopper: four legs, two jumping legs that leap, hopper wings.
pub fn giant_grasshopper(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &GRASSHOPPER_HEAD,
        &GRASSHOPPER_THORAX,
        &[(&GRASSHOPPER_LEG, 4), (&GRASSHOPPER_JUMPING_LEG, 2)],
        &[],
        &[(&HOPPER_WINGS, 1)],
    )
}

// ---- Group B (roster batch 2): bugs with reactive extras. ----

/// A bug torso with eight legs and a natural extra slot.
const EIGHT_LEG_SLOTS: &[Category] = &[H, L, L, L, L, L, L, L, L, X];
/// A caterpillar's soft body: six true legs, ten prolegs (five pairs; it
/// had eight, consistency audit, finding 24), an extra.
const CATERPILLAR_SLOTS: &[Category] = &[H, L, L, L, L, L, L, L, L, L, L, L, L, L, L, L, L, X];
/// A millipede's trunk: twenty legs and an extra.
const MILLIPEDE_SLOTS: &[Category] = &[H, L, L, L, L, L, L, L, L, L, L, L, L, L, L, L, L, L, L, L, L, X];
/// A woodlouse's shell: fourteen legs and an extra.
const WOODLOUSE_SLOTS: &[Category] = &[H, L, L, L, L, L, L, L, L, L, L, L, L, L, L, X];

// ---- Giant cockroach: quick, and bolts when hurt. Tier 1, size 1. ----

pub static COCKROACH_HEAD: PartDef =
    head("giant cockroach head", ANIMAL_HEAD_SLOTS, 3, 1, 4.0, 6, sharp("bite", 1, 2, 1));
/// Not armoured, so a thorax like the cricket's and the earwig's, not a
/// "shell" (consistency audit, finding 49).
pub static COCKROACH_THORAX: PartDef = torso("giant cockroach thorax", 5, 1, SHELL_SLOTS, 15);
pub static COCKROACH_LEG: PartDef = bare_leg("giant cockroach leg", 1, 1, 14.0, 0.5);
/// Torso extra: below half HP, +3 evasion and +20 speed. GUESS.
pub static CERCI: PartDef = extra(
    "cerci",
    1,
    1,
    &[ExtraEffect::WhenHurt(50, &ExtraEffect::Evasion(3.0)), ExtraEffect::WhenHurt(50, &ExtraEffect::Speed(20.0))],
    0.5,
);

/// Giant cockroach: a flat thorax on six fast legs, cerci that sense danger.
pub fn giant_cockroach(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &COCKROACH_HEAD, &COCKROACH_THORAX, &[(&COCKROACH_LEG, 6)], &[], &[(&CERCI, 1)])
}

// ---- Giant caterpillar: soft and slow, cocoons when hurt. Tier 1, size 2. ----

pub static CATERPILLAR_HEAD: PartDef =
    head("giant caterpillar head", ANIMAL_HEAD_SLOTS, 3, 1, 3.0, 4, sharp("chew", 1, 2, 1));
pub static CATERPILLAR_BODY: PartDef = torso("giant caterpillar body", 10, 2, CATERPILLAR_SLOTS, 25);
pub static CATERPILLAR_LEG: PartDef = bare_leg("giant caterpillar leg", 1, 1, 5.0, 0.1);
/// Stubby prolegs: they grip more than they walk.
pub static CATERPILLAR_PROLEG: PartDef = bare_leg("giant caterpillar proleg", 1, 1, 3.0, 0.0);
/// Torso extra: once, below a third of its HP, a cocoon (3 turns helpless,
/// then half the missing HP back). GUESS.
pub static SILK_GLAND: PartDef = extra("silk gland", 2, 1, &[ExtraEffect::Cocoon(33, 3)], 0.5);

/// Giant caterpillar: a soft body on six legs and ten prolegs, a silk gland.
pub fn giant_caterpillar(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &CATERPILLAR_HEAD,
        &CATERPILLAR_BODY,
        &[(&CATERPILLAR_LEG, 6), (&CATERPILLAR_PROLEG, 10)],
        &[],
        &[(&SILK_GLAND, 1)],
    )
}

// ---- Giant millipede: armored, curls up when hurt. Tier 1, size 2. ----

pub static MILLIPEDE_HEAD: PartDef =
    head("giant millipede head", ANIMAL_HEAD_SLOTS, 3, 1, 3.0, 4, sharp("chew", 1, 2, 1));
pub static MILLIPEDE_TRUNK: PartDef = PartDef {
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..torso("giant millipede trunk", 8, 2, MILLIPEDE_SLOTS, 25)
};
pub static MILLIPEDE_LEG: PartDef = bare_leg("giant millipede leg", 1, 1, 5.0, 0.1);

/// Giant millipede: an armored trunk on twenty legs, curling plates.
pub fn giant_millipede(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &MILLIPEDE_HEAD, &MILLIPEDE_TRUNK, &[(&MILLIPEDE_LEG, 20)], &[], &[(&CURLING_PLATES, 1)])
}

// ---- Giant tick: drinks blood to heal. Tier 1, size 1. ----

pub static TICK_HEAD: PartDef = head("giant tick head", ANIMAL_HEAD_SLOTS, 2, 1, 4.0, 4, sharp("bite", 1, 2, 1));
/// A big swollen body that soaks up most hits.
pub static TICK_BODY: PartDef = torso("giant tick body", 7, 1, EIGHT_LEG_SLOTS, 40);
pub static TICK_LEG: PartDef = bare_leg("giant tick leg", 1, 1, 6.0, 0.2);
/// Torso extra: heals 1 HP per sharp hit it deals. GUESS.
pub static ENGORGING_GUT: PartDef = extra("engorging gut", 2, 1, &[ExtraEffect::Lifesteal(1)], 0.5);

/// Giant tick: a swollen body on eight legs, an engorging gut.
pub fn giant_tick(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &TICK_HEAD, &TICK_BODY, &[(&TICK_LEG, 8)], &[], &[(&ENGORGING_GUT, 1)])
}

// ---- Giant tarantula: big fangs, itchy hairs. Tier 3, size 3. ----

pub static TARANTULA_HEAD: PartDef = PartDef {
    size: 2,
    ..head(
        "giant tarantula head",
        ANIMAL_HEAD_SLOTS,
        10,
        1,
        7.0,
        6,
        Some(AttackDef { verb: "bite", damage: (4, 7), size: 2, kind: DamageType::Sharp }),
    )
};
pub static TARANTULA_ABDOMEN: PartDef = torso("giant tarantula abdomen", 18, 3, EIGHT_LEG_SLOTS, 25);
pub static TARANTULA_LEG: PartDef = bare_leg("giant tarantula leg", 3, 1, 15.0, 0.4);
/// Torso extra: melee attackers take 1 damage, and it flicks a cloud of
/// hairs (2 tiles, -2 accuracy for 3 turns, every 6 turns: ranged
/// handoff, see `ranged_e::HAIR_FLICK`). GUESS.
pub static URTICATING_HAIRS: PartDef = PartDef {
    ranged: Some(crate::creatures::ranged_e::HAIR_FLICK),
    ..extra("urticating hairs", 2, 1, &[ExtraEffect::Thorns { damage: 1, sharp: false }], 0.5)
};

/// Giant tarantula: fangs, a hairy abdomen on eight legs, urticating hairs.
/// Ranged-sim balance pass (5-tile starts): bite 4-7. GUESS.
pub fn giant_tarantula(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &TARANTULA_HEAD, &TARANTULA_ABDOMEN, &[(&TARANTULA_LEG, 8)], &[], &[(&URTICATING_HAIRS, 1)])
}

// ---- Giant woodlouse: harmless, armored, curls up. Tier 1, size 1. ----

/// No attack at all: it only wants to get away.
pub static WOODLOUSE_HEAD: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..head("giant woodlouse head", ANIMAL_HEAD_SLOTS, 2, 1, 3.0, 4, None) };
pub static WOODLOUSE_SHELL: PartDef = PartDef {
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..torso("giant woodlouse shell", 6, 1, WOODLOUSE_SLOTS, 30)
};
pub static WOODLOUSE_LEG: PartDef = bare_leg("giant woodlouse leg", 1, 1, 6.0, 0.2);

/// Giant woodlouse: a plated armored shell on fourteen legs, curling plates.
pub fn giant_woodlouse(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &WOODLOUSE_HEAD, &WOODLOUSE_SHELL, &[(&WOODLOUSE_LEG, 14)], &[], &[(&CURLING_PLATES, 1)])
}

// ---- Roster batch 2, group C: status effects and natural ranged attacks. ----

/// A shell or thorax with six legs and two extras (wings and a gland).
const WINGED_SHELL_SLOTS: &[Category] = &[H, L, L, L, L, L, L, X, X];
/// A spider's abdomen: eight legs and its spinnerets.
const SPIDER_ABDOMEN_SLOTS: &[Category] = &[H, L, L, L, L, L, L, L, L, X];

// ---- Giant butterfly: harmless, but its eyespots scare. Tier 1, size 2. ----

pub static BUTTERFLY_HEAD: PartDef = head("giant butterfly head", ANIMAL_HEAD_SLOTS, 3, 1, 3.0, 8, None);
pub static BUTTERFLY_THORAX: PartDef = torso("giant butterfly thorax", 5, 2, SHELL_SLOTS, 15);
/// Thin perching legs.
pub static BUTTERFLY_LEG: PartDef = bare_leg("giant butterfly leg", 1, 1, 6.0, 0.3);

/// Giant butterfly: no attack at all; eyespot wings make melee attackers
/// hesitate (20%).
pub fn giant_butterfly(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &BUTTERFLY_HEAD, &BUTTERFLY_THORAX, &[(&BUTTERFLY_LEG, 6)], &[], &[(&EYESPOT_WINGS, 1)])
}

// ---- Giant bombardier beetle: armored, sprays boiling spit. Tier 2, size 2. ----

pub static BOMBARDIER_HEAD: PartDef = PartDef {
    name: "giant bombardier beetle head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 8,
    accuracy: 5.0,
    vision: 5,
    attack: Some(AttackDef { verb: "nip", damage: (4, 7), size: 1, kind: DamageType::Sharp }),
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static BOMBARDIER_SHELL: PartDef = PartDef {
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..torso("giant bombardier beetle shell", 20, 2, WINGED_SHELL_SLOTS, 35)
};
pub static BOMBARDIER_LEG: PartDef = bare_leg("giant bombardier beetle leg", 3, 1, 10.0, 0.4);

/// Giant bombardier beetle: nips 4-7, beetle wings, and its bombardier
/// gland (a boiling spray: 3 tiles, 2-4 blunt, fire, 35% of hits set the
/// target burning, every 5 turns). Batch 3 balance pass: tougher head,
/// shell and legs, sharper nip. GUESS.
pub fn giant_bombardier_beetle(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &BOMBARDIER_HEAD,
        &BOMBARDIER_SHELL,
        &[(&BOMBARDIER_LEG, 6)],
        &[],
        &[(&BEETLE_WINGS, 1), (&BOMBARDIER_GLAND, 1)],
    )
}

// ---- Giant cicada: a piercing beak and a droning tymbal. Tier 2, size 2. ----

pub static CICADA_HEAD: PartDef = PartDef {
    attack: Some(AttackDef { verb: "pierce", damage: (4, 7), size: 1, kind: DamageType::Sharp }),
    ..head("giant cicada head", ANIMAL_HEAD_SLOTS, 11, 1, 5.0, 6, None)
};
pub static CICADA_THORAX: PartDef = torso("giant cicada thorax", 26, 2, WINGED_SHELL_SLOTS, 20);
pub static CICADA_LEG: PartDef = bare_leg("giant cicada leg", 3, 1, 8.0, 0.3);

/// Giant cicada: pierces 4-7 with its sap-drinking beak; gauzy wings, and a
/// tymbal whose drone slows enemies within 3 tiles (-10 speed). Batch 3
/// balance pass: it had no attack and could never win a fight, so the
/// beak got one, and the body got much tougher. GUESS.
pub fn giant_cicada(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &CICADA_HEAD, &CICADA_THORAX, &[(&CICADA_LEG, 6)], &[], &[(&GAUZY_WINGS, 1), (&TYMBAL, 1)])
}

// ---- Giant firefly: tiny, glowing. Tier 1, size 1. ----

pub static FIREFLY_HEAD: PartDef = PartDef {
    attack: Some(AttackDef { verb: "bite", damage: (1, 1), size: 1, kind: DamageType::Sharp }),
    ..head("giant firefly head", ANIMAL_HEAD_SLOTS, 2, 1, 4.0, 6, None)
};
pub static FIREFLY_THORAX: PartDef = torso("giant firefly thorax", 3, 1, WINGED_SHELL_SLOTS, 10);
pub static FIREFLY_LEG: PartDef = bare_leg("giant firefly leg", 1, 1, 8.0, 0.3);

/// Giant firefly: bites for 1; beetle wings and a glow lantern (-2
/// accuracy to enemies within 2 tiles).
pub fn giant_firefly(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &FIREFLY_HEAD,
        &FIREFLY_THORAX,
        &[(&FIREFLY_LEG, 6)],
        &[],
        &[(&BEETLE_WINGS, 1), (&GLOW_LANTERN, 1)],
    )
}

// ---- Giant moth: harmless, dusty. Tier 1, size 2. ----

pub static MOTH_HEAD: PartDef = head("giant moth head", ANIMAL_HEAD_SLOTS, 3, 1, 3.0, 6, None);
pub static MOTH_THORAX: PartDef = torso("giant moth furry thorax", 6, 2, SHELL_SLOTS, 15);
pub static MOTH_LEG: PartDef = bare_leg("giant moth leg", 1, 1, 6.0, 0.3);

/// Giant moth: no attack; dust wings (+10 speed, melee attackers -1
/// accuracy for 3 turns).
pub fn giant_moth(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &MOTH_HEAD, &MOTH_THORAX, &[(&MOTH_LEG, 6)], &[], &[(&DUST_WINGS, 1)])
}

// ---- Giant mosquito: a piercing proboscis, wounds that bleed. Tier 2, size 1. ----

pub static MOSQUITO_HEAD: PartDef = PartDef {
    name: "giant mosquito proboscis head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 8,
    accuracy: 7.0,
    vision: 7,
    attack: Some(AttackDef { verb: "pierce", damage: (4, 7), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static MOSQUITO_THORAX: PartDef = torso("giant mosquito thorax", 13, 1, SHELL_SLOTS, 20);
pub static MOSQUITO_LEG: PartDef = bare_leg("giant mosquito leg", 1, 1, 10.0, 0.8);

/// Giant mosquito: pierces 4-7; anticoagulant spit makes its bites bleed
/// (1 a turn for 3 turns); gauzy wings. Batch 3 balance pass: tougher head
/// and thorax, harder pierce, more evasive legs. Re-price pass
/// (2026-12-21): pierce 4-6 to 4-7, thorax 11 to 13 HP. GUESS.
pub fn giant_mosquito(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &MOSQUITO_HEAD,
        &MOSQUITO_THORAX,
        &[(&MOSQUITO_LEG, 6)],
        &[],
        &[(&ANTICOAGULANT_SPIT, 0), (&GAUZY_WINGS, 1)],
    )
}

// ---- Giant spider: fangs and webs. Tier 2, size 2. ----

pub static SPIDER_HEAD: PartDef = PartDef {
    name: "giant spider head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 7,
    accuracy: 6.0,
    vision: 8,
    attack: Some(AttackDef { verb: "bite", damage: (4, 6), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static SPIDER_ABDOMEN: PartDef = torso("giant spider abdomen", 20, 2, SPIDER_ABDOMEN_SLOTS, 35);
pub static SPIDER_LEG: PartDef = bare_leg("giant spider leg", 2, 1, 12.0, 0.5);

/// Giant spider: fangs 4-6, eight legs, spinnerets (a web out to 4 tiles:
/// -50 speed for 3 turns, every 5 turns). Ranged-sim balance pass (5-tile
/// starts): weaker bite, smaller abdomen. Re-price pass (2026-12-21): bite
/// 3-6 to 4-6, abdomen 12 to 20 HP. GUESS.
pub fn giant_spider(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &SPIDER_HEAD, &SPIDER_ABDOMEN, &[(&SPIDER_LEG, 8)], &[], &[(&SPINNERETS, 1)])
}

// ---- Roster batch 3, group D1: giant fire ant, wasp, hornet, scorpion. ----
//
// Their bodies are built in `effects_d1` (shared). The re-price pass
// (2026-12-21) swaps one part of each for a sturdier copy of its own here,
// so the shared parts stay as they were.

/// `body` with every part built from `old` rebuilt from `new` (same slots),
/// at full HP.
fn repriced(mut body: Body, old: &'static PartDef, new: &'static PartDef) -> Body {
    for p in body.parts.iter_mut().filter(|p| std::ptr::eq(p.def, old)) {
        p.def = new;
        p.hp = new.max_hp;
    }
    body
}

/// Fire ant legs: 2 to 4 HP each (re-price pass). GUESS.
pub static FIRE_ANT_STOUT_LEG: PartDef = bare_leg("giant fire ant stout leg", 4, 1, 16.0, 1.0);

/// Giant fire ant: mandibles 2-3, six quick stout legs, antennae, a venom
/// stinger (sting 1-3, poison 1 a turn for 3 turns).
pub fn giant_fire_ant(ids: &mut IdGen) -> Body {
    repriced(effects_d1::giant_fire_ant(ids), &effects_d1::FIRE_ANT_LEG, &FIRE_ANT_STOUT_LEG)
}

/// Wasp legs: 1 to 5 HP each (re-price pass). GUESS.
pub static WASP_STOUT_LEG: PartDef = bare_leg("giant wasp stout leg", 5, 1, 12.0, 1.5);

/// Giant wasp: bite 1-2, six stout legs, gauzy wings, a venom stinger.
pub fn giant_wasp(ids: &mut IdGen) -> Body {
    repriced(effects_d1::giant_wasp(ids), &effects_d1::WASP_LEG, &WASP_STOUT_LEG)
}

/// Hornet thorax: 22 to 28 HP (re-price pass). GUESS.
pub static HORNET_BIG_THORAX: PartDef = torso("giant hornet big thorax", 28, 2, &[H, L, L, L, L, L, L, X, X], 35);

/// Giant hornet: mandibles 2-4, six legs, a big thorax, gauzy wings, a
/// venom stinger.
pub fn giant_hornet(ids: &mut IdGen) -> Body {
    repriced(effects_d1::giant_hornet(ids), &effects_d1::HORNET_THORAX, &HORNET_BIG_THORAX)
}

/// Scorpion head: bite 1-2 to 2-4, 5 to 10 HP (re-price pass). GUESS.
pub static SCORPION_BIG_HEAD: PartDef =
    head("giant scorpion big head", ANIMAL_HEAD_SLOTS, 10, 1, 5.0, 5, sharp("bite", 2, 4, 1));

/// Giant scorpion: bite 2-4, eight legs, two arms with pincers 3-5, a
/// scorpion tail (sting 2-4, poison 2 a turn for 3 turns).
pub fn giant_scorpion(ids: &mut IdGen) -> Body {
    repriced(effects_d1::giant_scorpion(ids), &effects_d1::SCORPION_HEAD, &SCORPION_BIG_HEAD)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Checks shared by every roster body: size class, an extra, a head at
    /// the root, every part in a slot of its own category, and no slot had
    /// to grow while building.
    pub(crate) fn check_body(name: &str, b: &Body, size: i32) {
        assert_eq!(b.size_class(), size, "{name}: size class");
        assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{name}: no extra");
        let root = &b.parts[0];
        assert_eq!(root.category(), Category::Head, "{name}: root");
        assert!(b.holder_of(root.id).is_none(), "{name}: head is held");
        for p in &b.parts[1..] {
            let (h, i) = b.holder_of(p.id).unwrap_or_else(|| panic!("{name}: {} is loose", p.name()));
            assert_eq!(b.slot_kind(h, i), Some(p.category()), "{name}: {}", p.name());
        }
        for p in &b.parts {
            assert_eq!(p.slot_kinds, p.def.slots, "{name}: {} grew a slot", p.name());
        }
    }

    pub(crate) fn print_stats(name: &str, b: &Body) {
        println!(
            "{name}: points {} speed {} evasion {} size {}",
            b.total_points(),
            b.speed(),
            b.evasion(),
            b.size_class()
        );
    }

    #[test]
    fn bug_bodies_are_well_formed() {
        let mut ids = IdGen::default();
        for (name, b, size) in [
            ("giant ant", giant_ant(&mut ids), 1),
            ("giant dung beetle", giant_dung_beetle(&mut ids), 2),
            ("giant stag beetle", giant_stag_beetle(&mut ids), 2),
            ("giant cricket", giant_cricket(&mut ids), 1),
            ("giant centipede", giant_centipede(&mut ids), 2),
            ("giant dragonfly", giant_dragonfly(&mut ids), 2),
            ("giant termite", giant_termite(&mut ids), 1),
            ("giant mantis", giant_mantis(&mut ids), 3),
            ("giant bee", giant_bee(&mut ids), 1),
            ("giant rhinoceros beetle", giant_rhinoceros_beetle(&mut ids), 3),
            ("giant earwig", giant_earwig(&mut ids), 1),
            ("giant flea", giant_flea(&mut ids), 1),
            ("giant grasshopper", giant_grasshopper(&mut ids), 2),
        ] {
            check_body(name, &b, size);
            print_stats(name, &b);
        }
        assert_eq!(giant_centipede(&mut ids).parts.iter().filter(|p| p.category() == Category::Limb).count(), 14);
    }

    /// Reference numbers for tier checks (run with --nocapture).
    #[test]
    fn reference_stats() {
        let mut ids = IdGen::default();
        for (name, b) in [
            ("rat", rat(&mut ids)),
            ("cat", cat(&mut ids)),
            ("small dog", small_dog(&mut ids)),
            ("giant beetle", giant_beetle(&mut ids)),
            ("hound", hound(&mut ids)),
            ("ape", ape(&mut ids)),
            ("crab", crab(&mut ids)),
            ("human", human(&mut ids)),
        ] {
            print_stats(name, &b);
        }
    }
}
