//! Creature batch 2, mundane animals (handoff/creature-batch2-handoff.md,
//! list in handoff/notes/creature-batch2-list.md): twenty real animals,
//! armadillo to bison. Bodies are head-rooted like the first animals
//! (index 0 the head, index 1 the torso hanging from it), built with
//! `mundane::assemble`. The new rules (Grab, Burrow, BoneCrusher,
//! PoisonProof) only sit on the parts here; the game rules live in
//! src/game/grab.rs and src/game/natural_rules.rs. Every number is a GUESS,
//! tuned in the bump sim to the power tiers.

use crate::body::*;
use crate::creatures::fantastic::CARRION_GUT;
use crate::creatures::mundane::RETRACTING_NECK;
use crate::creatures::parts::*;
use crate::creatures::serpents_d2::HEAT_PITS;
use crate::creatures::FEATHERED_WINGS;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// A hand (gorilla hand, kangaroo paw, octopus suckers): an appendage
/// that belongs on an upper limb and grips. Without `natural` Upper it
/// would count as a foot: priced against the human foot, upgraded and
/// mutated as one (audit finding 18). Kept here, not `parts::hand`: some
/// of these also help the lower slot (`eff.1`).
const fn mb2_hand(
    name: &'static str,
    max_hp: i32,
    size: i32,
    attack: Option<AttackDef>,
    eff: (f32, f32),
    grip: i32,
) -> PartDef {
    PartDef { natural: Upper, grasping: true, grip, ..limb_end(name, max_hp, size, attack, eff) }
}

/// `N` copies of one lower-limb spec.
fn mb2_legs<const N: usize>(leg: &'static PartDef, end: Option<&'static PartDef>) -> [LimbSpec; N] {
    [(leg, end, Lower); N]
}

/// A head holding the torso.
const MB2_HEAD: &[Category] = &[S];
/// A head holding the torso and one extra.
const MB2_HEAD_X: &[Category] = &[S, X];
/// A head holding the torso and two extras.
const MB2_HEAD_XX: &[Category] = &[S, X, X];
/// Four limbs, no extra.
const MB2_FOUR: &[Category] = &[H, L, L, L, L];
/// Four limbs and one extra.
const MB2_FOUR_X: &[Category] = &[H, L, L, L, L, X];
/// Four limbs and two extras.
const MB2_FOUR_XX: &[Category] = &[H, L, L, L, L, X, X];
/// Four limbs and three extras.
const MB2_FOUR_XXX: &[Category] = &[H, L, L, L, L, X, X, X];
/// Two legs and one extra (wings).
const MB2_BIRD_X: &[Category] = &[H, L, L, X];
/// Two legs and two extras.
const MB2_BIRD_XX: &[Category] = &[H, L, L, X, X];
/// Eight arms and one extra (the octopus's ink sac).
const MB2_EIGHT_X: &[Category] = &[H, L, L, L, L, L, L, L, L, X];
/// A serpent body: the head slot and one extra (coils).
const MB2_SERPENT_X: &[Category] = &[H, X];

// ---- Armadillo: tier 1, size 2, prey. Banded shell, digs in. ----

pub static ARMADILLO_HEAD: PartDef = head("armadillo head", MB2_HEAD, 3, 1, 4.0, 6, sharp("bite", 1, 2, 1));
/// Banded shell: armour 1. GUESS.
pub static ARMADILLO_SHELL: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("armadillo banded shell", 9, 2, MB2_FOUR_XX, 30) };
pub static ARMADILLO_LEG: PartDef = leg("armadillo digging leg", 2, 1, 10.0, 0.3);
pub static ARMADILLO_FOOT: PartDef = limb_end("armadillo foot", 1, 1, sharp("scratch", 1, 1, 1), (0.0, 0.05));
/// Torso extra: +2 armour after standing still. GUESS.
pub static ARMOUR_BANDS: PartDef = extra("armour bands", 3, 1, &[WhenStill(&Armour(2))], 0.5);
/// Torso extra: out of sight of foes it digs in (burrow). GUESS.
pub static DIGGING_CLAWS: PartDef =
    PartDef { element: Some(Element::Earth), ..extra("digging claws", 2, 1, &[Burrow], 0.5) };

/// Armadillo: a banded shell on four digging legs.
pub fn armadillo(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ARMADILLO_HEAD,
        &ARMADILLO_SHELL,
        &mb2_legs::<4>(&ARMADILLO_LEG, Some(&ARMADILLO_FOOT)),
        &[(&ARMOUR_BANDS, 1), (&DIGGING_CLAWS, 1)],
    )
}

// ---- Vulture: tier 2, size 2, neutral. Hooked beak, eats the dead. ----

pub static VULTURE_HEAD: PartDef = head("vulture hooked-beak head", MB2_HEAD, 7, 1, 5.0, 12, sharp("tear", 3, 6, 1));
pub static VULTURE_TORSO: PartDef = torso("vulture torso", 22, 2, MB2_BIRD_XX, 20);
pub static VULTURE_LEG: PartDef = leg("vulture leg", 3, 1, 22.0, 1.5);
pub static VULTURE_TALON: PartDef = limb_end("vulture talon", 2, 1, sharp("rake", 1, 3, 1), (0.05, 0.10));

/// Vulture: feathered wings and a carrion gut on the torso.
pub fn vulture(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &VULTURE_HEAD,
        &VULTURE_TORSO,
        &mb2_legs::<2>(&VULTURE_LEG, Some(&VULTURE_TALON)),
        &[(&FEATHERED_WINGS, 1), (&CARRION_GUT, 1)],
    )
}

// ---- Pangolin: tier 2, size 2, prey. Scaled all over, curls up. ----

/// A pangolin has no teeth: it lashes with its long tongue (blunt), it
/// does not bite.
pub static PANGOLIN_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("pangolin head", MB2_HEAD, 5, 1, 4.0, 6, blunt("lash", 2, 3, 1))
};
pub static PANGOLIN_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("pangolin scaled torso", 19, 2, MB2_FOUR_X, 25) };
pub static PANGOLIN_LEG: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..leg("pangolin scaled leg", 3, 1, 16.0, 0.6) };
/// The front claws dig: out of sight of foes the pangolin digs in
/// (burrow), like every other digger. GUESS.
pub static PANGOLIN_CLAW: PartDef = PartDef {
    extra: &[Burrow],
    point_bonus: 0.5,
    ..limb_end("pangolin digging claw", 2, 1, sharp("scratch", 2, 3, 1), (0.0, 0.05))
};
/// The hind feet scratch as hard but don't dig.
pub static PANGOLIN_HIND_FOOT: PartDef = limb_end("pangolin hind foot", 2, 1, sharp("scratch", 2, 3, 1), (0.0, 0.05));
/// Torso extra: below a quarter of its HP it curls up: its torso takes 2
/// less and pulls in far more hits. GUESS.
pub static CURLING_SCALES: PartDef =
    extra("curling scales", 3, 1, &[WhenHurt(25, &TorsoArmour(2)), WhenHurt(25, &Redirect(50))], 1.0);

/// Pangolin: armoured everywhere, digging claws on the front legs,
/// curling scales on the torso.
pub fn pangolin(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PANGOLIN_HEAD,
        &PANGOLIN_TORSO,
        &[
            (&PANGOLIN_LEG, Some(&PANGOLIN_CLAW), Lower),
            (&PANGOLIN_LEG, Some(&PANGOLIN_CLAW), Lower),
            (&PANGOLIN_LEG, Some(&PANGOLIN_HIND_FOOT), Lower),
            (&PANGOLIN_LEG, Some(&PANGOLIN_HIND_FOOT), Lower),
        ],
        &[(&CURLING_SCALES, 1)],
    )
}

// ---- Octopus: tier 2, size 2, neutral. Eight sucker arms, ink. ----

pub static OCTOPUS_HEAD: PartDef = head("octopus beaked head", MB2_HEAD, 9, 1, 5.0, 8, sharp("bite", 2, 4, 1));
pub static OCTOPUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("octopus mantle", 25, 2, MB2_EIGHT_X, 15) };
pub static OCTOPUS_ARM: PartDef =
    PartDef { extra: &[Swims], ..limb("octopus arm", Upper, 2, 1, true, 0.5, (0.0, 14.0, 0.8)) };
/// Every arm ends in suckers: a hand (grip 1) whose hit can hold you.
pub static OCTOPUS_SUCKERS: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..mb2_hand("octopus suckers", 1, 1, blunt("grip", 1, 2, 1), (0.10, 0.05), 1)
};
/// Torso extra: a cloud of ink, 3 tiles, -3 accuracy for 4 turns, every 8
/// turns. Water, element-only (a squirt, like a spray). GUESS.
pub static INK_SAC: PartDef = PartDef {
    element: Some(Element::Water),
    ranged: Some(NaturalRanged {
        verb: "squirt ink",
        damage: (0, 0),
        size: 1,
        kind: DamageType::Elemental,
        range: RangeDef { min: 1, max: 3, falloff: 5.0 },
        charges: 1,
        recharge: 8,
        inflict: Some(Inflict::new(AccuracyDown, 3, 4)),
    }),
    ..extra("ink sac", 2, 1, &[], 0.0)
};

/// Octopus: eight sucker arms (four reach as arms, four crawl as legs)
/// and an ink sac.
pub fn octopus(ids: &mut IdGen) -> Body {
    let arm = |pos| (&OCTOPUS_ARM, Some(&OCTOPUS_SUCKERS), pos);
    assemble(
        ids,
        &OCTOPUS_HEAD,
        &OCTOPUS_TORSO,
        &[arm(Upper), arm(Upper), arm(Upper), arm(Upper), arm(Lower), arm(Lower), arm(Lower), arm(Lower)],
        &[(&INK_SAC, 1)],
    )
}

// ---- Mongoose: tier 2, size 2, predator. Quick, venom-proof. ----

pub static MONGOOSE_HEAD: PartDef = head("mongoose head", MB2_HEAD, 5, 1, 5.0, 8, sharp("bite", 3, 5, 1));
pub static MONGOOSE_TORSO: PartDef = torso("mongoose lithe torso", 16, 2, MB2_FOUR_XXX, 15);
pub static MONGOOSE_LEG: PartDef = limb("mongoose quick leg", Lower, 2, 1, true, 1.0, (0.0, 16.0, 0.8));
pub static MONGOOSE_PAW: PartDef = limb_end("mongoose paw", 1, 1, sharp("scratch", 1, 1, 1), (0.05, 0.10));
/// Torso extra: +3 evasion, +1 accuracy. GUESS.
pub static SNAKE_DANCER_REFLEXES: PartDef = extra("snake-dancer reflexes", 2, 1, &[Evasion(3.0), Accuracy(1.0)], 1.0);
/// Torso extra: a long tail for quick turns: +10 speed. (Not the
/// squirrel's bushy tail, whose evasion doubled up with the reflexes.)
/// GUESS.
pub static MONGOOSE_TAIL: PartDef = extra("mongoose tail", 2, 1, &[Speed(10.0)], 0.0);
/// Torso extra: immune to poison (new rule). GUESS.
pub static VENOM_PROOF_BLOOD: PartDef = extra("venom-proof blood", 2, 1, &[PoisonProof], 0.5);

/// Mongoose: four quick legs, a long tail, reflexes and venom-proof
/// blood.
pub fn mongoose(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &MONGOOSE_HEAD,
        &MONGOOSE_TORSO,
        &mb2_legs::<4>(&MONGOOSE_LEG, Some(&MONGOOSE_PAW)),
        &[(&MONGOOSE_TAIL, 1), (&SNAKE_DANCER_REFLEXES, 1), (&VENOM_PROOF_BLOOD, 1)],
    )
}

// ---- Ostrich: tier 2, size 3, prey. Long legs, a hard kick. ----

pub static OSTRICH_HEAD: PartDef = head("ostrich head", MB2_HEAD, 4, 1, 4.0, 12, sharp("peck", 1, 2, 1));
pub static OSTRICH_TORSO: PartDef = torso("ostrich feathered torso", 24, 3, MB2_BIRD_X, 25);
/// Two long legs: speed 140 between them. GUESS.
pub static OSTRICH_LEG: PartDef = limb("ostrich long leg", Lower, 6, 2, true, 0.5, (0.5, 39.0, 1.0));
/// The kick knocks the target back 2 tiles. GUESS.
pub static OSTRICH_FOOT: PartDef = PartDef {
    extra: &[Knockback(2)],
    point_bonus: 0.5,
    ..limb_end("ostrich kicking foot", 3, 1, blunt("kick", 2, 3, 2), (0.0, 0.15))
};
/// Torso extra: ostrich, cassowary. +1 evasion. GUESS.
pub static STUB_WINGS: PartDef = extra("stub wings", 2, 1, &[Evasion(1.0)], 0.0);

/// Ostrich: two long kicking legs and stub wings.
pub fn ostrich(ids: &mut IdGen) -> Body {
    assemble(ids, &OSTRICH_HEAD, &OSTRICH_TORSO, &mb2_legs::<2>(&OSTRICH_LEG, Some(&OSTRICH_FOOT)), &[(&STUB_WINGS, 1)])
}

// ---- Wolverine: tier 3, size 2, predator. Small, stocky, furious. ----

pub static WOLVERINE_HEAD: PartDef = head("wolverine head", MB2_HEAD, 6, 1, 5.0, 8, sharp("bite", 3, 6, 1));
pub static WOLVERINE_TORSO: PartDef = torso("wolverine stocky torso", 20, 2, MB2_FOUR_X, 20);
pub static WOLVERINE_LEG: PartDef = limb("wolverine leg", Lower, 4, 1, true, 1.0, (0.0, 14.0, 0.6));
pub static WOLVERINE_CLAW: PartDef = limb_end("wolverine claw", 3, 1, sharp("claw", 1, 3, 1), (0.10, 0.10));
/// Torso extra: below half HP, +20% damage. GUESS.
pub static FURY: PartDef = extra("fury", 2, 1, &[WhenHurt(50, &Damage(0.2))], 0.5);

/// Wolverine: four clawed legs, fury.
pub fn wolverine(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WOLVERINE_HEAD,
        &WOLVERINE_TORSO,
        &mb2_legs::<4>(&WOLVERINE_LEG, Some(&WOLVERINE_CLAW)),
        &[(&FURY, 1)],
    )
}

// ---- Hyena: tier 3, size 3, predator. Crushing jaws, eats the dead. ----

/// Bone-crusher bite: ignores 1 armour. GUESS.
pub static HYENA_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("hyena bone-crushing head", MB2_HEAD, 7, 2, 5.0, 10, sharp("bite", 3, 6, 2))
};
pub static HYENA_TORSO: PartDef = torso("hyena torso", 26, 3, MB2_FOUR_X, 20);
pub static HYENA_LEG: PartDef = limb("hyena leg", Lower, 4, 1, true, 1.0, (0.0, 18.0, 0.8));
pub static HYENA_PAW: PartDef = limb_end("hyena paw", 2, 1, sharp("scratch", 1, 2, 1), (0.05, 0.10));

/// Hyena: a bone-crushing bite and a carrion gut.
pub fn hyena(ids: &mut IdGen) -> Body {
    assemble(ids, &HYENA_HEAD, &HYENA_TORSO, &mb2_legs::<4>(&HYENA_LEG, Some(&HYENA_PAW)), &[(&CARRION_GUT, 1)])
}

// ---- Komodo dragon: tier 3, size 3, predator. A septic bite. ----

pub static KOMODO_HEAD: PartDef = head("komodo head", MB2_HEAD_XX, 7, 2, 5.0, 8, sharp("bite", 3, 5, 2));
pub static KOMODO_TORSO: PartDef = torso("komodo long low torso", 32, 3, MB2_FOUR_X, 25);
pub static KOMODO_LEG: PartDef = leg("komodo short leg", 5, 1, 14.0, 0.5);
pub static KOMODO_FOOT: PartDef = limb_end("komodo clawed foot", 3, 1, sharp("claw", 1, 2, 1), (0.0, 0.10));
/// Torso extra: a heavy tail that swipes with every bump. GUESS.
pub static KOMODO_TAIL: PartDef =
    PartDef { attack: blunt("swipe", 1, 3, 2), ..extra("komodo heavy tail", 6, 2, &[], 0.5) };
/// Head extra: its bites poison 1 a turn for 6 turns. Wood (septic rot):
/// its poison is Wood poison. GUESS.
pub static SEPTIC_SALIVA: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("septic saliva", 1, 1, &[BiteInflict(Inflict::new(Poison, 1, 6))], 0.0)
};
/// Head extra: +1 accuracy. GUESS.
pub static FORKED_TONGUE: PartDef = extra("forked tongue", 1, 1, &[Accuracy(1.0)], 0.0);

/// Komodo dragon: septic saliva and a forked tongue on the head, a heavy
/// tail, four short legs.
pub fn komodo_dragon(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &KOMODO_HEAD,
        &KOMODO_TORSO,
        &mb2_legs::<4>(&KOMODO_LEG, Some(&KOMODO_FOOT)),
        &[(&SEPTIC_SALIVA, 0), (&FORKED_TONGUE, 0), (&KOMODO_TAIL, 1)],
    )
}

// ---- Snapping turtle: tier 3, size 3, neutral. A hard snap, a shell. ----

pub static SNAPPING_TURTLE_HEAD: PartDef =
    head("snapping turtle hooked-beak head", MB2_HEAD_X, 6, 1, 6.0, 6, sharp("snap", 5, 8, 2));
/// Shell: armour 2 (armoured, and its own +1 torso armour). GUESS.
pub static SNAPPING_TURTLE_SHELL: PartDef = PartDef {
    armored: true,
    extra: &[TorsoArmour(1)],
    point_bonus: 1.0,
    ..torso("snapping turtle shell", 28, 3, MB2_FOUR, 50)
};
pub static SNAPPING_TURTLE_LEG: PartDef = bare_leg("snapping turtle stubby leg", 4, 1, 6.0, 0.1);

/// Snapping turtle: a shell on stubby legs, a retracting neck.
pub fn snapping_turtle(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SNAPPING_TURTLE_HEAD,
        &SNAPPING_TURTLE_SHELL,
        &mb2_legs::<4>(&SNAPPING_TURTLE_LEG, None),
        &[(&RETRACTING_NECK, 0)],
    )
}

// ---- Kangaroo: tier 3, size 3, neutral. Leaps, kicks, boxes. ----

pub static KANGAROO_HEAD: PartDef = head("kangaroo head", MB2_HEAD, 5, 1, 5.0, 10, sharp("bite", 1, 2, 1));
pub static KANGAROO_TORSO: PartDef = torso("kangaroo torso", 26, 3, MB2_FOUR_XX, 20);
pub static KANGAROO_ARM: PartDef = limb("kangaroo short arm", Upper, 3, 1, true, 1.0, (0.0, 4.0, 0.3));
pub static KANGAROO_PAW: PartDef = mb2_hand("kangaroo paw", 2, 1, blunt("box", 1, 3, 1), (0.10, 0.0), 1);
/// Hind legs: leap up to 4 tiles every 5 turns. GUESS.
pub static KANGAROO_HIND_LEG: PartDef = PartDef {
    extra: &[Leap(4, 5)],
    point_bonus: 0.5,
    ..limb("kangaroo hind leg", Lower, 6, 2, true, 0.5, (1.0, 25.0, 1.0))
};
/// Hind feet: their kick knocks the target back 2 tiles. GUESS.
pub static KANGAROO_FOOT: PartDef = PartDef {
    extra: &[Knockback(2)],
    point_bonus: 0.5,
    ..limb_end("kangaroo hind foot", 3, 1, blunt("kick", 2, 3, 2), (0.0, 0.15))
};
/// Torso extra: carries 1 more item. GUESS.
pub static POUCH: PartDef = extra("pouch", 2, 1, &[Carry(1)], 0.0);

/// Torso extra: the thick tail a kangaroo balances and props itself on
/// (the batch 2 list gave it one; it was never built): +1 evasion. GUESS.
pub static KANGAROO_TAIL: PartDef = extra("kangaroo tail", 4, 2, &[Evasion(1.0)], 0.0);

/// Kangaroo: two boxing arms, two leaping hind legs, a pouch, a thick
/// tail.
pub fn kangaroo(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &KANGAROO_HEAD,
        &KANGAROO_TORSO,
        &[
            (&KANGAROO_ARM, Some(&KANGAROO_PAW), Upper),
            (&KANGAROO_ARM, Some(&KANGAROO_PAW), Upper),
            (&KANGAROO_HIND_LEG, Some(&KANGAROO_FOOT), Lower),
            (&KANGAROO_HIND_LEG, Some(&KANGAROO_FOOT), Lower),
        ],
        &[(&POUCH, 1), (&KANGAROO_TAIL, 1)],
    )
}

// ---- Cassowary: tier 3, size 3, predator. A dagger claw. ----

pub static CASSOWARY_HEAD: PartDef = head("cassowary casqued head", MB2_HEAD_X, 6, 1, 5.0, 10, sharp("peck", 1, 3, 1));
pub static CASSOWARY_TORSO: PartDef = torso("cassowary feathered torso", 28, 3, MB2_BIRD_X, 25);
pub static CASSOWARY_LEG: PartDef = leg("cassowary leg", 6, 2, 30.0, 1.0);
/// Dagger claw. Its strike no longer bleeds: only Metal sources inflict
/// Bleed (elemental damage, Chig F5); the sharp slash stays. GUESS.
pub static DAGGER_CLAW: PartDef =
    PartDef { point_bonus: 1.5, ..limb_end("cassowary dagger claw", 3, 1, sharp("slash", 3, 5, 2), (0.0, 0.15)) };
/// Head extra: the first hit each turn deals 2 less. GUESS.
pub static CASQUE: PartDef = extra("casque", 3, 1, &[FirstHitArmour(2)], 0.5);

/// Cassowary: a casque on the head, dagger claws, stub wings.
pub fn cassowary(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CASSOWARY_HEAD,
        &CASSOWARY_TORSO,
        &mb2_legs::<2>(&CASSOWARY_LEG, Some(&DAGGER_CLAW)),
        &[(&CASQUE, 0), (&STUB_WINGS, 1)],
    )
}

// ---- Reticulated python: tier 3, size 3, predator. Coils that crush. ----

pub static PYTHON_HEAD: PartDef = head("python head", MB2_HEAD_X, 9, 1, 5.0, 8, sharp("bite", 3, 5, 1));
/// A slithering body (see `effects_d2`). GUESS.
pub static PYTHON_BODY: PartDef = PartDef {
    lower_speed: 50.0,
    lower_evasion: 3.0,
    point_bonus: 0.5,
    ..torso("python coiled body", 40, 3, MB2_SERPENT_X, 30)
};
/// Torso extra: squeezes with every bump; a hit holds the target, which
/// takes 2 a turn while held. GUESS.
pub static CONSTRICTING_COILS: PartDef =
    PartDef { attack: blunt("squeeze", 2, 4, 2), ..extra("constricting coils", 6, 2, &[Grab { damage: 2 }], 1.0) };

/// Reticulated python: heat pits on the head, constricting coils.
pub fn reticulated_python(ids: &mut IdGen) -> Body {
    assemble(ids, &PYTHON_HEAD, &PYTHON_BODY, &[], &[(&HEAT_PITS, 0), (&CONSTRICTING_COILS, 1)])
}

// ---- Tiger: tier 4, size 4, predator. Pounces. ----

pub static TIGER_HEAD: PartDef = head("tiger big-jawed head", MB2_HEAD, 10, 2, 5.0, 10, sharp("bite", 3, 5, 2));
pub static TIGER_TORSO: PartDef = torso("tiger torso", 30, 4, MB2_FOUR_XX, 20);
pub static TIGER_LEG: PartDef = limb("tiger leg", Lower, 7, 2, true, 1.5, (0.0, 20.0, 1.0));
pub static TIGER_PAW: PartDef = limb_end("tiger clawed paw", 4, 2, sharp("claw", 1, 3, 2), (0.15, 0.15));
/// Torso extra: leap up to 5 tiles every 6 turns. GUESS.
pub static POUNCE: PartDef = extra("pouncing haunches", 3, 1, &[Leap(5, 6)], 0.5);
/// Torso extra: melee attacks on it are lost 15% of the time. GUESS.
pub static STRIPES: PartDef = extra("stripes", 2, 1, &[Hesitate(15)], 0.5);

/// Tiger: four clawed legs, pounce and stripes.
pub fn tiger(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &TIGER_HEAD,
        &TIGER_TORSO,
        &mb2_legs::<4>(&TIGER_LEG, Some(&TIGER_PAW)),
        &[(&POUNCE, 1), (&STRIPES, 1)],
    )
}

// ---- Rhinoceros: tier 4, size 4, neutral. Thick hide, a charging horn. ----

pub static RHINOCEROS_HEAD: PartDef = head("rhinoceros head", MB2_HEAD_X, 12, 2, 4.0, 6, None);
pub static RHINOCEROS_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("rhinoceros thick-hide torso", 36, 4, MB2_FOUR, 30) };
pub static RHINOCEROS_LEG: PartDef = limb("rhinoceros heavy leg", Lower, 8, 2, true, 0.5, (0.5, 18.0, 0.3));
pub static RHINOCEROS_FOOT: PartDef = limb_end("rhinoceros foot", 4, 2, blunt("stomp", 1, 3, 2), (0.0, 0.10));
/// Head extra: gores with every bump; a charge hits 5 harder and knocks
/// the target back. GUESS.
pub static RHINOCEROS_HORN: PartDef =
    PartDef { attack: sharp("gore", 3, 6, 2), ..extra("rhinoceros horn", 6, 2, &[Charge(5), ChargeKnockback], 2.5) };

/// Rhinoceros: a horn on the head, thick hide, four heavy legs.
pub fn rhinoceros(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &RHINOCEROS_HEAD,
        &RHINOCEROS_TORSO,
        &mb2_legs::<4>(&RHINOCEROS_LEG, Some(&RHINOCEROS_FOOT)),
        &[(&RHINOCEROS_HORN, 0)],
    )
}

// ---- Gorilla: tier 4, size 4, neutral. Knuckle fists, chest-beat. ----

pub static GORILLA_HEAD: PartDef = head("gorilla head", MB2_HEAD_X, 10, 2, 5.0, 8, sharp("bite", 2, 4, 2));
pub static GORILLA_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("gorilla massive torso", 32, 4, MB2_FOUR_X, 25) };
pub static GORILLA_ARM: PartDef = limb("gorilla knuckle arm", Upper, 9, 2, true, 1.5, (0.5, 10.0, 0.5));
pub static GORILLA_HAND: PartDef = mb2_hand("gorilla hand", 5, 2, blunt("pound", 3, 5, 2), (0.15, 0.05), 3);
pub static GORILLA_LEG: PartDef = leg("gorilla leg", 8, 2, 18.0, 0.5);
pub static GORILLA_FOOT: PartDef = limb_end("gorilla foot", 4, 2, None, (0.05, 0.10));
/// Head extra: every 10 turns, foes within 3 tiles falter (-3 accuracy for
/// 2 turns), and melee attacks on it are lost 10% of the time. GUESS.
/// Point bonus 0.5 kept: Hesitate 10; the formula prices the burst.
pub static CHEST_BEAT: PartDef =
    extra("chest-beat", 3, 1, &[Burst(3, 10, Inflict::new(AccuracyDown, 3, 2)), Hesitate(10)], 0.5);
/// Torso extra: below half HP, +40% damage (about +2). GUESS.
pub static SILVERBACK_TEMPER: PartDef = extra("silverback temper", 3, 1, &[WhenHurt(50, &Damage(0.4))], 1.0);

/// Gorilla: two knuckle arms with hands, two legs, chest-beat and temper.
pub fn gorilla(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GORILLA_HEAD,
        &GORILLA_TORSO,
        &[
            (&GORILLA_ARM, Some(&GORILLA_HAND), Upper),
            (&GORILLA_ARM, Some(&GORILLA_HAND), Upper),
            (&GORILLA_LEG, Some(&GORILLA_FOOT), Lower),
            (&GORILLA_LEG, Some(&GORILLA_FOOT), Lower),
        ],
        &[(&CHEST_BEAT, 0), (&SILVERBACK_TEMPER, 1)],
    )
}

// ---- Moose: tier 4, size 4, neutral. Stilt legs, palmate antlers. ----

pub static MOOSE_HEAD: PartDef = head("moose head", MB2_HEAD_X, 12, 2, 5.0, 8, None);
pub static MOOSE_TORSO: PartDef = torso("moose torso", 30, 4, MB2_FOUR, 25);
pub static MOOSE_LEG: PartDef = limb("moose stilt leg", Lower, 8, 2, true, 0.5, (0.5, 24.0, 0.6));
pub static MOOSE_HOOF: PartDef = limb_end("moose hoof", 4, 2, blunt("kick", 1, 2, 2), (0.0, 0.15));
/// Head extra: butts with every bump; a charge hits 4 harder and knocks
/// the target back. GUESS.
pub static PALMATE_ANTLERS: PartDef =
    PartDef { attack: blunt("butt", 2, 4, 2), ..extra("palmate antlers", 6, 2, &[Charge(4), ChargeKnockback], 2.0) };

/// Moose: palmate antlers on the head, four stilt legs.
pub fn moose(ids: &mut IdGen) -> Body {
    assemble(ids, &MOOSE_HEAD, &MOOSE_TORSO, &mb2_legs::<4>(&MOOSE_LEG, Some(&MOOSE_HOOF)), &[(&PALMATE_ANTLERS, 0)])
}

// ---- Walrus: tier 4, size 4, neutral. Blubber and ivory tusks. ----

pub static WALRUS_HEAD: PartDef = head("walrus whiskered head", MB2_HEAD_X, 10, 2, 5.0, 6, sharp("bite", 2, 4, 2));
/// Blubber: armour 1 and 10 more HP than its size alone. GUESS.
pub static WALRUS_TORSO: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    point_bonus: 0.5,
    ..torso("walrus blubber torso", 64, 4, MB2_FOUR_X, 35)
};
pub static WALRUS_FORE_FLIPPER: PartDef =
    PartDef { extra: &[Swims], ..limb("walrus fore-flipper", Lower, 7, 2, false, 0.5, (0.5, 14.0, 0.3)) };
pub static WALRUS_HIND_FLIPPER: PartDef =
    PartDef { extra: &[Swims], ..bare_leg("walrus hind-flipper", 6, 2, 8.0, 0.3) };
/// Head extra: gores with every bump, ignoring 1 armour. GUESS.
pub static IVORY_TUSKS: PartDef =
    PartDef { attack: sharp("gore", 5, 8, 2), ..extra("ivory tusks", 6, 2, &[BoneCrusher(1)], 1.5) };
/// Torso extra: heals 1 HP every 5 turns. GUESS.
pub static BLUBBER: PartDef =
    PartDef { element: Some(Element::Water), ..extra("blubber", 4, 2, &[RegenEvery(1, 5)], 0.5) };

/// Walrus: ivory tusks on the head, blubber, four slow flippers.
pub fn walrus(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WALRUS_HEAD,
        &WALRUS_TORSO,
        &[
            (&WALRUS_FORE_FLIPPER, None, Lower),
            (&WALRUS_FORE_FLIPPER, None, Lower),
            (&WALRUS_HIND_FLIPPER, None, Lower),
            (&WALRUS_HIND_FLIPPER, None, Lower),
        ],
        &[(&IVORY_TUSKS, 0), (&BLUBBER, 1)],
    )
}

// ---- Hippopotamus: tier 5, size 5, neutral. A huge bite, thick hide. ----

pub static HIPPOPOTAMUS_HEAD: PartDef =
    head("hippopotamus huge-jawed head", MB2_HEAD, 18, 3, 5.0, 6, sharp("bite", 4, 6, 3));
pub static HIPPOPOTAMUS_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("hippopotamus barrel torso", 40, 5, MB2_FOUR_X, 30) };
pub static HIPPOPOTAMUS_LEG: PartDef = limb("hippopotamus leg", Lower, 11, 3, true, 0.5, (0.5, 20.0, 0.2));
pub static HIPPOPOTAMUS_FOOT: PartDef = limb_end("hippopotamus foot", 6, 2, blunt("stomp", 1, 3, 3), (0.0, 0.10));
/// Torso extra: heals 1 HP every 3 turns. GUESS.
pub static BLOOD_SWEAT: PartDef = extra("blood sweat", 3, 1, &[RegenEvery(1, 3)], 0.5);

/// Hippopotamus: a huge bite, a thick-hided barrel torso, blood sweat.
pub fn hippopotamus(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &HIPPOPOTAMUS_HEAD,
        &HIPPOPOTAMUS_TORSO,
        &mb2_legs::<4>(&HIPPOPOTAMUS_LEG, Some(&HIPPOPOTAMUS_FOOT)),
        &[(&BLOOD_SWEAT, 1)],
    )
}

// ---- Bison: tier 5, size 5, neutral. Shaggy, humped, charges. ----

pub static BISON_HEAD: PartDef = head("bison huge shaggy head", MB2_HEAD_XX, 14, 3, 5.0, 8, None);
/// Humped torso: armour 2 (armoured, and its own +1 torso armour). GUESS.
pub static BISON_TORSO: PartDef = PartDef {
    armored: true,
    extra: &[TorsoArmour(1)],
    point_bonus: 1.0,
    ..torso("bison humped torso", 30, 5, MB2_FOUR, 30)
};
pub static BISON_LEG: PartDef = leg("bison heavy leg", 11, 3, 24.0, 0.3);
pub static BISON_HOOF: PartDef = limb_end("bison hoof", 6, 2, blunt("kick", 1, 3, 3), (0.0, 0.10));
/// Head extra: gores with every bump; a charge hits 6 harder and knocks
/// the target back. GUESS.
pub static BISON_HORNS: PartDef =
    PartDef { attack: sharp("gore", 2, 4, 3), ..extra("bison horns", 8, 2, &[Charge(6), ChargeKnockback], 2.5) };
/// Head extra: the first hit each turn deals 3 less. GUESS.
pub static SHAGGY_MANE: PartDef = extra("shaggy mane", 4, 2, &[FirstHitArmour(3)], 1.0);

/// Bison: horns and a shaggy mane on the head, a humped torso, four heavy
/// legs.
pub fn bison(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BISON_HEAD,
        &BISON_TORSO,
        &mb2_legs::<4>(&BISON_LEG, Some(&BISON_HOOF)),
        &[(&BISON_HORNS, 0), (&SHAGGY_MANE, 0)],
    )
}

#[cfg(test)]
mod tests {
    use crate::game::Species;

    /// The 20 mundane batch 2 species with their listed glyph and size.
    const MB2_ROSTER: [(Species, char, i32); 20] = [
        (Species::Armadillo, 'a', 2),
        (Species::Vulture, 'v', 2),
        (Species::Pangolin, 'p', 2),
        (Species::Octopus, 'o', 2),
        (Species::Mongoose, 'm', 2),
        (Species::Ostrich, 'o', 3),
        (Species::Wolverine, 'w', 2),
        (Species::Hyena, 'h', 3),
        (Species::KomodoDragon, 'd', 3),
        (Species::SnappingTurtle, 't', 3),
        (Species::Kangaroo, 'k', 3),
        (Species::Cassowary, 'c', 3),
        (Species::ReticulatedPython, 'p', 3),
        (Species::Tiger, 'T', 4),
        (Species::Rhinoceros, 'R', 4),
        (Species::Gorilla, 'G', 4),
        (Species::Moose, 'M', 4),
        (Species::Walrus, 'W', 4),
        (Species::Hippopotamus, 'H', 5),
        (Species::Bison, 'B', 5),
    ];

    #[test]
    fn mb2_species_build_with_extras_glyph_and_size() {
        let mut ids = crate::body::IdGen::default();
        for (s, glyph, size) in MB2_ROSTER {
            let b = s.body(&mut ids);
            assert!(b.parts.iter().any(|p| p.category() == crate::body::Category::Extra), "{}", s.name());
            assert_eq!(s.glyph(), glyph, "{}", s.name());
            assert_eq!(b.size_class(), size, "{}", s.name());
            assert_eq!(s.bold(), size == 5, "{}", s.name());
            // Built bodies fit their parts' own slots: nothing had to grow.
            for p in &b.parts {
                assert_eq!(p.slot_kinds, p.def.slots, "{}: {} grew a slot", s.name(), p.name());
            }
        }
    }

    #[test]
    fn mb2_new_rules_sit_on_the_right_parts() {
        use super::*;
        assert!(DIGGING_CLAWS.extra.contains(&Burrow));
        assert!(OCTOPUS_SUCKERS.extra.contains(&Grab { damage: 0 }));
        assert!(CONSTRICTING_COILS.extra.contains(&Grab { damage: 2 }));
        assert!(HYENA_HEAD.extra.contains(&BoneCrusher(1)) && HYENA_HEAD.attack.is_some());
        assert!(IVORY_TUSKS.extra.contains(&BoneCrusher(1)) && IVORY_TUSKS.attack.is_some());
        assert!(VENOM_PROOF_BLOOD.extra.contains(&PoisonProof));
        let mut ids = IdGen::default();
        let o = octopus(&mut ids);
        assert_eq!(o.parts.iter().filter(|p| std::ptr::eq(p.def, &OCTOPUS_SUCKERS)).count(), 8);
        assert!(o.ranged_attacks().iter().any(|a| a.verb == "squirt ink"));
        assert!(kangaroo(&mut ids).leap().is_some() && tiger(&mut ids).leap().is_some());
    }
}
