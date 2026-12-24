//! Creature batch 2, dinosaurs of power t1 to t3 (28 species; t4 and t5
//! are in `dinos_b`). List: handoff/notes/creature-batch2-list.md.
//!
//! Bodies are head-rooted like the other animals (index 0 the head, 1 the
//! torso), built with `mundane::assemble`. Bipeds: two lower legs with
//! feet, two upper arms with hands or claws, a tail extra on the torso.
//! Pterosaurs: two upper wing limbs (no end slot) and two lower hind legs. Most listed
//! extras sit on the part the list names (sickle claws on the feet, eyes
//! on the head, wing limbs that leap); plain tails are striking extras.
//! Shared parts carry a `DINO_` prefix (`DINO_SMALL_ARM`, `DINO_TINY_CLAW`,
//! `DINO_WING_ARM`). Every number is a GUESS, tuned with `sim_only`.

use crate::body::*;
use crate::creatures::parts::*;
use crate::element::Element;

use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// A head that holds the torso and one extra.
const DA_HEAD_SLOTS: &[Category] = &[S, X];
/// A torso with four limbs and two extras (a tail and one more).
const DA_TWO_EXTRA_SLOTS: &[Category] = &[H, L, L, L, L, X, X];

/// An upper arm with an end slot: HP, size, accuracy it adds.
const fn da_arm(name: &'static str, max_hp: i32, size: i32, accuracy: f32) -> PartDef {
    PartDef {
        name,
        natural: Upper,
        category: Category::Limb,
        max_hp,
        size,
        slots: END_SLOT,
        upper_accuracy: accuracy,
        lower_speed: 6.0,
        lower_evasion: 0.3,
        ..BLANK
    }
}

/// A tail that strikes with every bump.
const fn da_tail(name: &'static str, max_hp: i32, size: i32, attack: Option<AttackDef>) -> PartDef {
    PartDef { name, category: Category::Extra, max_hp, size, attack, point_bonus: 0.5, ..BLANK }
}

/// A membrane or feathered wing limb (upper) with its own effects (a
/// leap). It holds nothing: no end slot.
const fn da_wing(name: &'static str, max_hp: i32, size: i32, effects: &'static [ExtraEffect]) -> PartDef {
    PartDef {
        name,
        natural: Upper,
        category: Category::Limb,
        max_hp,
        size,
        // No end slot: a hand can't grow on a wing.
        slots: &[],
        upper_accuracy: 0.5,
        lower_speed: 8.0,
        lower_evasion: 0.8,
        extra: effects,
        point_bonus: 0.5,
        ..BLANK
    }
}

/// A biped: two legs with feet, two arms with hands, extras on the head
/// (0) or the torso (1).
fn da_biped(
    ids: &mut IdGen,
    head: &'static PartDef,
    torso: &'static PartDef,
    leg: (&'static PartDef, Option<&'static PartDef>),
    arm: (&'static PartDef, Option<&'static PartDef>),
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let limbs: [LimbSpec; 4] =
        [(leg.0, leg.1, Lower), (leg.0, leg.1, Lower), (arm.0, arm.1, Upper), (arm.0, arm.1, Upper)];
    assemble(ids, head, torso, &limbs, extras)
}

/// A quadruped: four legs with the same end piece (or none).
fn da_quad(
    ids: &mut IdGen,
    head: &'static PartDef,
    torso: &'static PartDef,
    leg: (&'static PartDef, Option<&'static PartDef>),
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let limbs: [LimbSpec; 4] = [(leg.0, leg.1, Lower); 4];
    assemble(ids, head, torso, &limbs, extras)
}

// ---- Shared dinosaur parts ----

/// A small theropod arm (size 1). GUESS.
pub static DINO_SMALL_ARM: PartDef = da_arm("small dinosaur arm", 2, 1, 0.5);
/// A tiny claw on a small arm: a 1 damage scratch. GUESS.
pub static DINO_TINY_CLAW: PartDef = hand("tiny dinosaur claw", 1, 1, sharp("scratch", 1, 1, 1), 0.05, 0);
/// A feathered wing-arm: leap up to 4 tiles every 5 turns (microraptor).
/// GUESS.
pub static DINO_WING_ARM: PartDef =
    da_wing("feathered wing-arm", 2, 1, &[ExtraEffect::Leap(4, 5), ExtraEffect::Flies(2)]);

// ======================= Power t1 =======================

// ---- Compsognathus: t1, size 1. Quick and hard to hit. ----

pub static COMPSOGNATHUS_HEAD: PartDef =
    head("compsognathus head", DA_HEAD_SLOTS, 2, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static COMPSOGNATHUS_TORSO: PartDef = torso("compsognathus torso", 4, 1, TAILED_TORSO_SLOTS, 15);
/// Darting legs: fast (speed 140). GUESS.
pub static COMPSOGNATHUS_LEG: PartDef = limb("compsognathus darting leg", Lower, 2, 1, true, 0.5, (0.5, 30.0, 0.8));
pub static COMPSOGNATHUS_FOOT: PartDef = foot("compsognathus foot", 1, 1, None, 0.10);
/// Balancing tail: +2 evasion (it darts and turns on it), and a weak
/// lash. GUESS.
pub static COMPSOGNATHUS_TAIL: PartDef = PartDef {
    extra: &[ExtraEffect::Evasion(2.0)],
    ..da_tail("compsognathus balancing tail", 1, 1, blunt("lash", 1, 1, 1))
};

pub fn compsognathus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &COMPSOGNATHUS_HEAD,
        &COMPSOGNATHUS_TORSO,
        (&COMPSOGNATHUS_LEG, Some(&COMPSOGNATHUS_FOOT)),
        (&DINO_SMALL_ARM, Some(&DINO_TINY_CLAW)),
        &[(&COMPSOGNATHUS_TAIL, 1)],
    )
}

// ---- Microraptor: t1, size 1. Four wings, leaps far. ----

pub static MICRORAPTOR_HEAD: PartDef = head("microraptor head", DA_HEAD_SLOTS, 2, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static MICRORAPTOR_TORSO: PartDef = torso("microraptor feathered torso", 4, 1, TAILED_TORSO_SLOTS, 15);
/// Feathered wing-legs: legs that also glide (the other pair of "four
/// wings").
pub static MICRORAPTOR_WING_LEG: PartDef =
    limb("microraptor feathered wing-leg", Lower, 2, 1, true, 0.5, (0.5, 20.0, 1.0));
pub static MICRORAPTOR_FOOT: PartDef = foot("microraptor clawed foot", 1, 1, sharp("claw", 1, 1, 1), 0.10);
/// Fan tail: +0.5 evasion. GUESS.
pub static MICRORAPTOR_TAIL: PartDef = extra("microraptor fan tail", 1, 1, &[ExtraEffect::Evasion(0.5)], 0.0);

pub fn microraptor(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &MICRORAPTOR_HEAD,
        &MICRORAPTOR_TORSO,
        (&MICRORAPTOR_WING_LEG, Some(&MICRORAPTOR_FOOT)),
        (&DINO_WING_ARM, None),
        &[(&MICRORAPTOR_TAIL, 1)],
    )
}

// ---- Hypsilophodon: t1, size 2. A sprinter. ----

pub static HYPSILOPHODON_HEAD: PartDef =
    head("hypsilophodon beaked head", DA_HEAD_SLOTS, 3, 1, 4.0, 8, sharp("peck", 1, 1, 1));
pub static HYPSILOPHODON_TORSO: PartDef = torso("hypsilophodon torso", 7, 2, TAILED_TORSO_SLOTS, 20);
/// Runner legs: speed 160 with the pair and the tail. GUESS.
pub static HYPSILOPHODON_LEG: PartDef = limb("hypsilophodon runner leg", Lower, 3, 1, true, 0.5, (0.5, 40.0, 1.0));
pub static HYPSILOPHODON_FOOT: PartDef = foot("hypsilophodon foot", 2, 1, None, 0.10);
pub static HYPSILOPHODON_HAND: PartDef = hand("hypsilophodon small hand", 1, 1, None, 0.05, 1);
/// Stiff tail: +8 speed (it steers the sprint), and a weak swipe. GUESS.
pub static HYPSILOPHODON_TAIL: PartDef =
    PartDef { extra: &[ExtraEffect::Speed(8.0)], ..da_tail("hypsilophodon stiff tail", 2, 1, blunt("swipe", 1, 1, 1)) };

pub fn hypsilophodon(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &HYPSILOPHODON_HEAD,
        &HYPSILOPHODON_TORSO,
        (&HYPSILOPHODON_LEG, Some(&HYPSILOPHODON_FOOT)),
        (&DINO_SMALL_ARM, Some(&HYPSILOPHODON_HAND)),
        &[(&HYPSILOPHODON_TAIL, 1)],
    )
}

// ---- Mei long: t1, size 1. Curls up asleep. ----

pub static MEI_LONG_HEAD: PartDef = head("mei long head", DA_HEAD_SLOTS, 2, 1, 4.0, 7, sharp("bite", 1, 2, 1));
/// Sleeping curl: +2 armour while it stood still. GUESS.
pub static MEI_LONG_TORSO: PartDef = PartDef {
    extra: &[ExtraEffect::WhenStill(&ExtraEffect::Armour(2))],
    point_bonus: 0.5,
    ..torso("mei long feathered torso", 5, 1, TAILED_TORSO_SLOTS, 15)
};
pub static MEI_LONG_LEG: PartDef = limb("mei long leg", Lower, 2, 1, true, 0.5, (0.5, 22.0, 0.8));
pub static MEI_LONG_FOOT: PartDef = foot("mei long foot", 1, 1, None, 0.10);
pub static MEI_LONG_TAIL: PartDef = da_tail("mei long tail", 1, 1, blunt("lash", 1, 1, 1));

pub fn mei_long(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &MEI_LONG_HEAD,
        &MEI_LONG_TORSO,
        (&MEI_LONG_LEG, Some(&MEI_LONG_FOOT)),
        (&DINO_SMALL_ARM, Some(&DINO_TINY_CLAW)),
        &[(&MEI_LONG_TAIL, 1)],
    )
}

// ---- Anurognathus: t1, size 1. A frog-mouthed pterosaur. ----

/// Wide gape: +1 accuracy. GUESS.
pub static ANUROGNATHUS_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::Accuracy(1.0)],
    point_bonus: 0.5,
    ..head("anurognathus frog-wide head", DA_HEAD_SLOTS, 2, 1, 5.0, 8, sharp("snap", 1, 2, 1))
};
pub static ANUROGNATHUS_TORSO: PartDef = torso("anurognathus torso", 4, 1, TAILED_TORSO_SLOTS, 15);
/// Membrane wings: leap up to 3 tiles every 4 turns. GUESS.
pub static ANUROGNATHUS_WING: PartDef =
    da_wing("anurognathus membrane wing", 2, 1, &[ExtraEffect::Leap(3, 4), ExtraEffect::Flies(2)]);
pub static ANUROGNATHUS_LEG: PartDef = limb("anurognathus hind leg", Lower, 1, 1, true, 0.5, (0.5, 15.0, 0.6));
pub static ANUROGNATHUS_FOOT: PartDef = foot("anurognathus foot", 1, 1, None, 0.10);
/// Stub tail: +0.5 evasion. GUESS.
pub static ANUROGNATHUS_TAIL: PartDef = extra("anurognathus stub tail", 1, 1, &[ExtraEffect::Evasion(0.5)], 0.0);

pub fn anurognathus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &ANUROGNATHUS_HEAD,
        &ANUROGNATHUS_TORSO,
        (&ANUROGNATHUS_LEG, Some(&ANUROGNATHUS_FOOT)),
        (&ANUROGNATHUS_WING, None),
        &[(&ANUROGNATHUS_TAIL, 1)],
    )
}

// ---- Sinosauropteryx: t1, size 1. Drops its banded tail. ----

pub static SINOSAUROPTERYX_HEAD: PartDef =
    head("sinosauropteryx head", DA_HEAD_SLOTS, 2, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static SINOSAUROPTERYX_TORSO: PartDef = torso("sinosauropteryx fuzzy torso", 5, 1, TAILED_TORSO_SLOTS, 15);
pub static SINOSAUROPTERYX_LEG: PartDef = limb("sinosauropteryx leg", Lower, 2, 1, true, 0.5, (0.5, 22.0, 0.8));
pub static SINOSAUROPTERYX_FOOT: PartDef = foot("sinosauropteryx foot", 1, 1, None, 0.10);
/// Banded tail: once, takes a hit on the torso and drops off (decoy).
/// GUESS.
pub static SINOSAUROPTERYX_TAIL: PartDef = extra("banded tail", 2, 1, &[ExtraEffect::Decoy], 0.5);

pub fn sinosauropteryx(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &SINOSAUROPTERYX_HEAD,
        &SINOSAUROPTERYX_TORSO,
        (&SINOSAUROPTERYX_LEG, Some(&SINOSAUROPTERYX_FOOT)),
        (&DINO_SMALL_ARM, Some(&DINO_TINY_CLAW)),
        &[(&SINOSAUROPTERYX_TAIL, 1)],
    )
}

// ======================= Power t2 =======================

// ---- Oviraptor: t2, size 2. Cracks shells, broods. ----

/// Shell-cracker beak: its crush ignores 1 armour (bone-crusher). GUESS.
pub static OVIRAPTOR_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("oviraptor crested head", DA_HEAD_SLOTS, 6, 1, 5.0, 8, blunt("crush", 2, 4, 1))
};
pub static OVIRAPTOR_TORSO: PartDef = torso("oviraptor feathered torso", 14, 2, TAILED_TORSO_SLOTS, 25);
pub static OVIRAPTOR_LEG: PartDef = limb("oviraptor leg", Lower, 4, 1, true, 0.5, (0.5, 22.0, 1.0));
pub static OVIRAPTOR_FOOT: PartDef = foot("oviraptor foot", 2, 1, blunt("kick", 1, 2, 1), 0.10);
/// Brooding arms: attackers hesitate 25% of the time (the first arm found
/// counts; two arms don't stack). GUESS.
pub static OVIRAPTOR_ARM: PartDef =
    PartDef { extra: &[ExtraEffect::Hesitate(25)], point_bonus: 0.5, ..da_arm("oviraptor brooding arm", 3, 1, 1.0) };
pub static OVIRAPTOR_CLAW: PartDef = hand("oviraptor long claw", 2, 1, sharp("rake", 1, 2, 1), 0.05, 0);
pub static OVIRAPTOR_TAIL: PartDef = da_tail("oviraptor tail", 3, 1, blunt("swipe", 1, 1, 1));

pub fn oviraptor(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &OVIRAPTOR_HEAD,
        &OVIRAPTOR_TORSO,
        (&OVIRAPTOR_LEG, Some(&OVIRAPTOR_FOOT)),
        (&OVIRAPTOR_ARM, Some(&OVIRAPTOR_CLAW)),
        &[(&OVIRAPTOR_TAIL, 1)],
    )
}

// ---- Velociraptor: t2, size 2. Sickle claws and a pounce. ----

pub static VELOCIRAPTOR_HEAD: PartDef =
    head("velociraptor narrow head", DA_HEAD_SLOTS, 6, 1, 5.0, 9, sharp("bite", 3, 4, 1));
pub static VELOCIRAPTOR_TORSO: PartDef = torso("velociraptor feathered torso", 21, 2, TAILED_TORSO_SLOTS, 25);
/// Pounce: leap up to 3 tiles every 5 turns. GUESS.
pub static VELOCIRAPTOR_LEG: PartDef = PartDef {
    extra: &[ExtraEffect::Leap(3, 5)],
    point_bonus: 0.5,
    ..limb("velociraptor pouncing leg", Lower, 4, 1, true, 0.5, (0.5, 26.0, 1.0))
};
/// Sickle claw foot: a sharp slash. No bleed: only Metal sources inflict
/// Bleed (elemental damage, Chig F5). GUESS.
pub static VELOCIRAPTOR_SICKLE: PartDef =
    PartDef { point_bonus: 0.5, ..foot("velociraptor sickle claw foot", 2, 1, sharp("slash", 1, 3, 1), 0.10) };
pub static VELOCIRAPTOR_ARM: PartDef = da_arm("velociraptor feathered arm", 2, 1, 1.0);
pub static VELOCIRAPTOR_CLAW: PartDef = hand("velociraptor claw", 1, 1, sharp("scratch", 1, 2, 1), 0.05, 0);
/// Stiff tail: +0.5 accuracy (balance). GUESS.
pub static VELOCIRAPTOR_TAIL: PartDef = extra("velociraptor stiff tail", 2, 1, &[ExtraEffect::Accuracy(0.5)], 0.0);

pub fn velociraptor(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &VELOCIRAPTOR_HEAD,
        &VELOCIRAPTOR_TORSO,
        (&VELOCIRAPTOR_LEG, Some(&VELOCIRAPTOR_SICKLE)),
        (&VELOCIRAPTOR_ARM, Some(&VELOCIRAPTOR_CLAW)),
        &[(&VELOCIRAPTOR_TAIL, 1)],
    )
}

// ---- Psittacosaurus: t2, size 2. Quilled tail, a creche of young. ----

pub static PSITTACOSAURUS_HEAD: PartDef =
    head("psittacosaurus parrot-beak head", DA_HEAD_SLOTS, 8, 1, 5.0, 8, sharp("beak", 3, 4, 1));
/// Creche: once below 30% of its HP, 3 hatchlings scatter (brood). GUESS.
pub static PSITTACOSAURUS_TORSO: PartDef = PartDef {
    extra: &[ExtraEffect::Brood { pct: 30, torso: false, young: crate::game::Species::Hatchling }],
    point_bonus: 0.5,
    ..torso("psittacosaurus torso", 20, 2, TAILED_TORSO_SLOTS, 25)
};
pub static PSITTACOSAURUS_LEG: PartDef = limb("psittacosaurus leg", Lower, 4, 1, true, 0.5, (0.5, 20.0, 0.8));
pub static PSITTACOSAURUS_FOOT: PartDef = foot("psittacosaurus foot", 2, 1, blunt("kick", 1, 3, 1), 0.10);
pub static PSITTACOSAURUS_HAND: PartDef = hand("psittacosaurus hand", 1, 1, sharp("scratch", 1, 1, 1), 0.05, 1);
/// Tail quills: melee attackers take 1 sharp damage (thorns). GUESS.
pub static PSITTACOSAURUS_TAIL: PartDef =
    extra("quill-bristled tail", 3, 1, &[ExtraEffect::Thorns { damage: 1, sharp: true }], 0.5);

pub fn psittacosaurus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &PSITTACOSAURUS_HEAD,
        &PSITTACOSAURUS_TORSO,
        (&PSITTACOSAURUS_LEG, Some(&PSITTACOSAURUS_FOOT)),
        (&DINO_SMALL_ARM, Some(&PSITTACOSAURUS_HAND)),
        &[(&PSITTACOSAURUS_TAIL, 1)],
    )
}

// ---- Stygimoloch: t2, size 2. A spiked head-butter. ----

/// Spiked dome: a charge (2+ straight steps) adds 2 damage and knocks
/// the target back 1 tile. GUESS.
pub static STYGIMOLOCH_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::Charge(2), ExtraEffect::ChargeKnockback],
    armored: true,
    // Armour, a charge and a knockback: worth more than its stats. GUESS.
    point_bonus: 1.5,
    ..head("stygimoloch spiked dome head", DA_HEAD_SLOTS, 8, 1, 5.0, 7, blunt("butt", 2, 4, 1))
};
pub static STYGIMOLOCH_TORSO: PartDef = torso("stygimoloch torso", 19, 2, TAILED_TORSO_SLOTS, 25);
pub static STYGIMOLOCH_LEG: PartDef = limb("stygimoloch leg", Lower, 4, 1, true, 0.5, (0.5, 22.0, 0.8));
pub static STYGIMOLOCH_FOOT: PartDef = foot("stygimoloch foot", 2, 1, blunt("kick", 1, 3, 1), 0.10);
pub static STYGIMOLOCH_TAIL: PartDef = da_tail("stygimoloch tail", 3, 1, blunt("swipe", 1, 1, 1));

pub fn stygimoloch(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &STYGIMOLOCH_HEAD,
        &STYGIMOLOCH_TORSO,
        (&STYGIMOLOCH_LEG, Some(&STYGIMOLOCH_FOOT)),
        (&DINO_SMALL_ARM, Some(&DINO_TINY_CLAW)),
        &[(&STYGIMOLOCH_TAIL, 1)],
    )
}

// ---- Leaellynasaura: t2, size 2. Big polar eyes, a long tail. ----

/// Polar eyes: +4 vision. GUESS.
pub static LEAELLYNASAURA_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::Vision(4)],
    point_bonus: 0.5,
    ..head("leaellynasaura big-eyed head", DA_HEAD_SLOTS, 5, 1, 5.0, 8, sharp("peck", 1, 3, 1))
};
pub static LEAELLYNASAURA_TORSO: PartDef = torso("leaellynasaura torso", 17, 2, TAILED_TORSO_SLOTS, 25);
pub static LEAELLYNASAURA_LEG: PartDef = limb("leaellynasaura runner leg", Lower, 4, 1, true, 0.5, (0.5, 30.0, 1.2));
pub static LEAELLYNASAURA_FOOT: PartDef = foot("leaellynasaura foot", 2, 1, blunt("kick", 2, 3, 1), 0.10);
pub static LEAELLYNASAURA_HAND: PartDef = hand("leaellynasaura small hand", 1, 1, sharp("scratch", 1, 1, 1), 0.05, 1);
/// Long tail: once, takes a hit on the torso and drops off (decoy).
/// GUESS.
pub static LEAELLYNASAURA_TAIL: PartDef = extra("very long tail", 3, 2, &[ExtraEffect::Decoy], 0.5);

pub fn leaellynasaura(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &LEAELLYNASAURA_HEAD,
        &LEAELLYNASAURA_TORSO,
        (&LEAELLYNASAURA_LEG, Some(&LEAELLYNASAURA_FOOT)),
        (&DINO_SMALL_ARM, Some(&LEAELLYNASAURA_HAND)),
        &[(&LEAELLYNASAURA_TAIL, 1)],
    )
}

// ---- Troodon: t2, size 2. Dusk eyes, small sickle claws. ----

/// Dusk eyes: +3 vision, +1 accuracy. GUESS.
pub static TROODON_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::Vision(3), ExtraEffect::Accuracy(1.0)],
    point_bonus: 0.5,
    ..head("troodon big-eyed head", DA_HEAD_SLOTS, 5, 1, 5.0, 8, sharp("bite", 2, 4, 1))
};
pub static TROODON_TORSO: PartDef = torso("troodon feathered torso", 23, 2, TAILED_TORSO_SLOTS, 25);
pub static TROODON_LEG: PartDef = limb("troodon leg", Lower, 4, 1, true, 0.5, (0.5, 24.0, 1.0));
pub static TROODON_FOOT: PartDef = foot("troodon small sickle claw foot", 2, 1, sharp("slash", 1, 3, 1), 0.10);
pub static TROODON_HAND: PartDef = hand("troodon grasping hand", 2, 1, sharp("scratch", 1, 1, 1), 0.05, 1);
pub static TROODON_TAIL: PartDef = da_tail("troodon tail", 2, 1, blunt("swipe", 1, 1, 1));

pub fn troodon(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &TROODON_HEAD,
        &TROODON_TORSO,
        (&TROODON_LEG, Some(&TROODON_FOOT)),
        (&DINO_SMALL_ARM, Some(&TROODON_HAND)),
        &[(&TROODON_TAIL, 1)],
    )
}

// ---- Dimorphodon: t2, size 2. A fanged pterosaur. ----

/// Fang beak: a sharp bite. No bleed: only Metal sources inflict Bleed
/// (elemental damage, Chig F5). GUESS.
pub static DIMORPHODON_HEAD: PartDef = PartDef {
    point_bonus: 0.5,
    ..head("dimorphodon puffin-beak head", DA_HEAD_SLOTS, 7, 1, 5.0, 8, sharp("bite", 3, 5, 1))
};
pub static DIMORPHODON_TORSO: PartDef = torso("dimorphodon torso", 18, 2, TAILED_TORSO_SLOTS, 25);
/// Membrane wings: leap up to 3 tiles every 4 turns. GUESS.
pub static DIMORPHODON_WING: PartDef =
    da_wing("dimorphodon membrane wing", 4, 1, &[ExtraEffect::Leap(3, 4), ExtraEffect::Flies(2)]);
pub static DIMORPHODON_LEG: PartDef = limb("dimorphodon hind leg", Lower, 4, 1, true, 0.5, (0.5, 22.0, 1.0));
pub static DIMORPHODON_FOOT: PartDef = foot("dimorphodon clawed foot", 2, 1, sharp("claw", 2, 3, 1), 0.10);
pub static DIMORPHODON_TAIL: PartDef = da_tail("dimorphodon long tail", 3, 1, blunt("lash", 1, 2, 1));

pub fn dimorphodon(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &DIMORPHODON_HEAD,
        &DIMORPHODON_TORSO,
        (&DIMORPHODON_LEG, Some(&DIMORPHODON_FOOT)),
        (&DIMORPHODON_WING, None),
        &[(&DIMORPHODON_TAIL, 1)],
    )
}

// ---- Protoceratops: t2, size 2. Stocky, a bony frill. ----

pub static PROTOCERATOPS_HEAD: PartDef =
    head("protoceratops beaked head", DA_HEAD_SLOTS, 7, 1, 5.0, 7, sharp("beak", 3, 4, 1));
/// Bony frill: hits on the head deal 2 less (head armour 2). GUESS.
pub static PROTOCERATOPS_FRILL: PartDef = extra("bony frill", 4, 1, &[ExtraEffect::Protection(2)], 0.5);
pub static PROTOCERATOPS_TORSO: PartDef = torso("protoceratops stocky torso", 20, 2, TAILED_TORSO_SLOTS, 30);
pub static PROTOCERATOPS_LEG: PartDef = limb("protoceratops leg", Lower, 4, 1, true, 0.5, (0.5, 14.0, 0.5));
pub static PROTOCERATOPS_FOOT: PartDef = foot("protoceratops foot", 2, 1, blunt("stomp", 1, 2, 1), 0.10);
pub static PROTOCERATOPS_TAIL: PartDef = da_tail("protoceratops tail", 3, 1, blunt("swipe", 1, 1, 1));

pub fn protoceratops(ids: &mut IdGen) -> Body {
    da_quad(
        ids,
        &PROTOCERATOPS_HEAD,
        &PROTOCERATOPS_TORSO,
        (&PROTOCERATOPS_LEG, Some(&PROTOCERATOPS_FOOT)),
        &[(&PROTOCERATOPS_FRILL, 0), (&PROTOCERATOPS_TAIL, 1)],
    )
}

// ---- Minmi: t2, size 2. A small plated ankylosaur. ----

pub static MINMI_HEAD: PartDef = head("minmi low head", DA_HEAD_SLOTS, 6, 1, 4.0, 6, sharp("bite", 1, 3, 1));
/// Belly plates: +3 armour while it stood still. GUESS.
pub static MINMI_TORSO: PartDef = PartDef {
    extra: &[ExtraEffect::WhenStill(&ExtraEffect::Armour(3))],
    armored: true,
    point_bonus: 1.5,
    ..torso("minmi plated torso", 14, 2, TAILED_TORSO_SLOTS, 35)
};
pub static MINMI_LEG: PartDef =
    PartDef { lower_damage: 0.0, ..limb("minmi short leg", Lower, 4, 1, true, 0.5, (0.5, 10.0, 0.3)) };
pub static MINMI_FOOT: PartDef = foot("minmi foot", 2, 1, blunt("stomp", 1, 1, 1), 0.10);
pub static MINMI_TAIL: PartDef =
    PartDef { armored: true, point_bonus: 1.0, ..da_tail("minmi plated tail", 4, 1, blunt("swipe", 2, 3, 1)) };

pub fn minmi(ids: &mut IdGen) -> Body {
    da_quad(ids, &MINMI_HEAD, &MINMI_TORSO, (&MINMI_LEG, Some(&MINMI_FOOT)), &[(&MINMI_TAIL, 1)])
}

// ---- Coelophysis: t2, size 2. A slim, quick snapper. ----

/// Snap jaw: +2 accuracy. GUESS.
pub static COELOPHYSIS_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::Accuracy(2.0)],
    point_bonus: 0.5,
    ..head("coelophysis long snapping head", DA_HEAD_SLOTS, 5, 1, 5.0, 8, sharp("snap", 3, 4, 1))
};
pub static COELOPHYSIS_TORSO: PartDef = torso("coelophysis slim torso", 15, 2, TAILED_TORSO_SLOTS, 25);
/// Speed 140 with the pair. GUESS.
pub static COELOPHYSIS_LEG: PartDef = limb("coelophysis leg", Lower, 3, 1, true, 0.5, (0.5, 35.0, 1.0));
pub static COELOPHYSIS_FOOT: PartDef = foot("coelophysis foot", 2, 1, None, 0.10);
pub static COELOPHYSIS_HAND: PartDef =
    hand("coelophysis three-fingered hand", 1, 1, sharp("scratch", 1, 2, 1), 0.05, 1);
pub static COELOPHYSIS_TAIL: PartDef = da_tail("coelophysis tail", 2, 1, blunt("lash", 1, 1, 1));

pub fn coelophysis(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &COELOPHYSIS_HEAD,
        &COELOPHYSIS_TORSO,
        (&COELOPHYSIS_LEG, Some(&COELOPHYSIS_FOOT)),
        (&DINO_SMALL_ARM, Some(&COELOPHYSIS_HAND)),
        &[(&COELOPHYSIS_TAIL, 1)],
    )
}

// ======================= Power t3 =======================

/// A size 3 dinosaur's arm (size 2). GUESS.
const fn da_big_arm(name: &'static str, max_hp: i32) -> PartDef {
    da_arm(name, max_hp, 2, 1.0)
}

// ---- Dilophosaurus: t3, size 3. Crests and a blinding spit. ----

/// Throat spit: 3 tiles, -3 accuracy for 4 turns, every 6 turns. GUESS.
pub const DILOPHOSAURUS_SPIT: NaturalRanged = NaturalRanged {
    verb: "spit",
    damage: (0, 0),
    size: 1,
    kind: DamageType::Blunt,
    range: RangeDef { min: 1, max: 3, falloff: 5.0 },
    charges: 1,
    recharge: 6,
    inflict: Some(Inflict::new(AccuracyDown, 3, 4)),
};
pub static DILOPHOSAURUS_HEAD: PartDef = PartDef {
    ranged: Some(DILOPHOSAURUS_SPIT),
    point_bonus: 0.5,
    ..head("dilophosaurus head", DA_HEAD_SLOTS, 8, 2, 5.0, 8, sharp("bite", 3, 5, 2))
};
/// Twin crests: attackers hesitate 20% of the time. GUESS.
pub static DILOPHOSAURUS_CRESTS: PartDef = extra("twin crests", 3, 1, &[ExtraEffect::Hesitate(20)], 0.5);
pub static DILOPHOSAURUS_TORSO: PartDef = torso("dilophosaurus torso", 18, 3, TAILED_TORSO_SLOTS, 25);
pub static DILOPHOSAURUS_LEG: PartDef = limb("dilophosaurus leg", Lower, 6, 2, true, 0.5, (0.5, 26.0, 0.8));
pub static DILOPHOSAURUS_FOOT: PartDef = foot("dilophosaurus foot", 3, 1, blunt("kick", 1, 2, 1), 0.10);
pub static DILOPHOSAURUS_ARM: PartDef = da_big_arm("dilophosaurus arm", 4);
pub static DILOPHOSAURUS_CLAW: PartDef = hand("dilophosaurus claw", 2, 1, sharp("rake", 1, 2, 1), 0.05, 0);
pub static DILOPHOSAURUS_TAIL: PartDef = da_tail("dilophosaurus tail", 4, 2, blunt("swipe", 1, 2, 2));

pub fn dilophosaurus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &DILOPHOSAURUS_HEAD,
        &DILOPHOSAURUS_TORSO,
        (&DILOPHOSAURUS_LEG, Some(&DILOPHOSAURUS_FOOT)),
        (&DILOPHOSAURUS_ARM, Some(&DILOPHOSAURUS_CLAW)),
        &[(&DILOPHOSAURUS_CRESTS, 0), (&DILOPHOSAURUS_TAIL, 1)],
    )
}

// ---- Pachycephalosaurus: t3, size 3. A thick dome skull. ----

/// Dome skull: a charge adds 3 damage and knocks back; every butt knocks
/// the target back 2 tiles. GUESS.
pub static PACHYCEPHALOSAURUS_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::Charge(3), ExtraEffect::ChargeKnockback, ExtraEffect::Knockback(2)],
    armored: true,
    point_bonus: 2.0,
    ..head("pachycephalosaurus dome skull", DA_HEAD_SLOTS, 9, 2, 5.0, 7, blunt("butt", 3, 4, 2))
};
/// The skull's thickness: hits on the head deal 2 less (with `armored`,
/// armour 3). GUESS.
pub static PACHYCEPHALOSAURUS_DOME: PartDef = extra("thick dome", 4, 1, &[ExtraEffect::Protection(2)], 0.5);
pub static PACHYCEPHALOSAURUS_TORSO: PartDef = torso("pachycephalosaurus torso", 16, 3, TAILED_TORSO_SLOTS, 25);
pub static PACHYCEPHALOSAURUS_LEG: PartDef = limb("pachycephalosaurus leg", Lower, 6, 2, true, 0.5, (0.5, 24.0, 0.6));
pub static PACHYCEPHALOSAURUS_FOOT: PartDef = foot("pachycephalosaurus foot", 3, 1, blunt("kick", 1, 2, 1), 0.10);
pub static PACHYCEPHALOSAURUS_ARM: PartDef = da_big_arm("pachycephalosaurus small arm", 3);
pub static PACHYCEPHALOSAURUS_TAIL: PartDef = da_tail("pachycephalosaurus tail", 4, 2, blunt("swipe", 1, 2, 2));

pub fn pachycephalosaurus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &PACHYCEPHALOSAURUS_HEAD,
        &PACHYCEPHALOSAURUS_TORSO,
        (&PACHYCEPHALOSAURUS_LEG, Some(&PACHYCEPHALOSAURUS_FOOT)),
        (&PACHYCEPHALOSAURUS_ARM, Some(&DINO_TINY_CLAW)),
        &[(&PACHYCEPHALOSAURUS_DOME, 0), (&PACHYCEPHALOSAURUS_TAIL, 1)],
    )
}

// ---- Deinonychus: t3, size 3. Big sickle claws, grasping hands. ----

pub static DEINONYCHUS_HEAD: PartDef =
    head("deinonychus toothy head", DA_HEAD_SLOTS, 8, 2, 5.0, 9, sharp("bite", 3, 4, 2));
pub static DEINONYCHUS_TORSO: PartDef = torso("deinonychus feathered torso", 18, 3, TAILED_TORSO_SLOTS, 25);
pub static DEINONYCHUS_LEG: PartDef = limb("deinonychus leg", Lower, 6, 2, true, 0.5, (0.5, 26.0, 1.0));
/// Sickle claw foot: a sharp slash. No bleed: only Metal sources inflict
/// Bleed (elemental damage, Chig F5). GUESS.
pub static DEINONYCHUS_SICKLE: PartDef =
    PartDef { point_bonus: 0.5, ..foot("deinonychus big sickle claw foot", 3, 1, sharp("slash", 2, 3, 1), 0.10) };
pub static DEINONYCHUS_ARM: PartDef = da_big_arm("deinonychus arm", 4);
/// Grasping hands: a hit holds the target in place (grab). GUESS.
pub static DEINONYCHUS_HAND: PartDef = PartDef {
    extra: &[ExtraEffect::Grab { damage: 0 }],
    point_bonus: 0.5,
    ..hand("deinonychus grasping hand", 2, 1, sharp("clutch", 1, 2, 1), 0.05, 1)
};
/// Stiff tail: +0.5 accuracy (balance). GUESS.
pub static DEINONYCHUS_TAIL: PartDef = extra("deinonychus stiff tail", 3, 1, &[ExtraEffect::Accuracy(0.5)], 0.0);

pub fn deinonychus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &DEINONYCHUS_HEAD,
        &DEINONYCHUS_TORSO,
        (&DEINONYCHUS_LEG, Some(&DEINONYCHUS_SICKLE)),
        (&DEINONYCHUS_ARM, Some(&DEINONYCHUS_HAND)),
        &[(&DEINONYCHUS_TAIL, 1)],
    )
}

// ---- Gallimimus: t3, size 3. An ostrich dinosaur. ----

pub static GALLIMIMUS_HEAD: PartDef =
    head("gallimimus toothless beak head", DA_HEAD_SLOTS, 5, 1, 5.0, 9, sharp("peck", 1, 1, 1));
pub static GALLIMIMUS_TORSO: PartDef = torso("gallimimus torso", 12, 3, TAILED_TORSO_SLOTS, 25);
/// Ostrich legs: speed 170 and +0.5 evasion each (+1 for the pair; was
/// +1 each, and 5 HP, before the tier re-sim). GUESS.
pub static GALLIMIMUS_LEG: PartDef = PartDef {
    extra: &[ExtraEffect::Evasion(0.5)],
    point_bonus: 0.5,
    lower_damage: 0.0,
    ..limb("gallimimus ostrich leg", Lower, 4, 2, true, 0.5, (0.5, 54.0, 0.5))
};
pub static GALLIMIMUS_FOOT: PartDef = foot("gallimimus foot", 3, 1, blunt("kick", 1, 1, 1), 0.10);
pub static GALLIMIMUS_ARM: PartDef = da_big_arm("gallimimus long arm", 4);
pub static GALLIMIMUS_HAND: PartDef = hand("gallimimus hand", 2, 1, sharp("rake", 1, 1, 1), 0.05, 1);
pub static GALLIMIMUS_TAIL: PartDef = da_tail("gallimimus tail", 4, 2, blunt("swipe", 1, 1, 2));

pub fn gallimimus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &GALLIMIMUS_HEAD,
        &GALLIMIMUS_TORSO,
        (&GALLIMIMUS_LEG, Some(&GALLIMIMUS_FOOT)),
        (&GALLIMIMUS_ARM, Some(&GALLIMIMUS_HAND)),
        &[(&GALLIMIMUS_TAIL, 1)],
    )
}

// ---- Iguanodon: t3, size 3. Bulky, thumb spikes. ----

pub static IGUANODON_HEAD: PartDef =
    head("iguanodon beaked head", DA_HEAD_SLOTS, 10, 2, 5.0, 7, sharp("beak", 2, 4, 2));
pub static IGUANODON_TORSO: PartDef = torso("iguanodon bulky torso", 28, 3, TAILED_TORSO_SLOTS, 30);
pub static IGUANODON_LEG: PartDef = limb("iguanodon hind leg", Lower, 7, 2, true, 0.5, (0.5, 22.0, 0.6));
pub static IGUANODON_FOOT: PartDef = foot("iguanodon foot", 3, 1, blunt("stomp", 1, 3, 1), 0.10);
pub static IGUANODON_ARM: PartDef = da_big_arm("iguanodon arm", 5);
/// Thumb spike: a hand that grips gear (grip 1, like the other dinosaur
/// hands) and stabs for 2-3 sharp. GUESS.
pub static IGUANODON_THUMB: PartDef = hand("iguanodon thumb-spike hand", 3, 1, sharp("stab", 2, 3, 1), 0.05, 1);
pub static IGUANODON_TAIL: PartDef = da_tail("iguanodon tail", 5, 2, blunt("swipe", 1, 2, 2));

pub fn iguanodon(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &IGUANODON_HEAD,
        &IGUANODON_TORSO,
        (&IGUANODON_LEG, Some(&IGUANODON_FOOT)),
        (&IGUANODON_ARM, Some(&IGUANODON_THUMB)),
        &[(&IGUANODON_TAIL, 1)],
    )
}

// ---- Pteranodon: t3, size 3. Great wings, a spear beak. ----

pub static PTERANODON_HEAD: PartDef =
    head("pteranodon long-crested head", DA_HEAD_SLOTS, 11, 2, 5.0, 10, sharp("spear", 4, 7, 2));
/// Spear beak: +2 accuracy, an extra on the head (every species has one).
/// GUESS.
pub static PTERANODON_BEAK: PartDef = extra("pteranodon spear beak", 4, 1, &[ExtraEffect::Accuracy(2.0)], 0.0);
/// Light torso: four limbs, no tail.
pub static PTERANODON_TORSO: PartDef =
    PartDef { slots: TORSO_SLOTS, ..torso("pteranodon light torso", 26, 3, TAILED_TORSO_SLOTS, 25) };
/// Great wings: leap up to 5 tiles every 6 turns. GUESS.
pub static PTERANODON_WING: PartDef =
    da_wing("pteranodon huge wing", 8, 2, &[ExtraEffect::Leap(5, 6), ExtraEffect::Flies(3)]);
pub static PTERANODON_LEG: PartDef = limb("pteranodon hind leg", Lower, 5, 1, true, 0.5, (0.5, 18.0, 0.8));
pub static PTERANODON_FOOT: PartDef = foot("pteranodon clawed foot", 3, 1, sharp("claw", 2, 4, 1), 0.10);

pub fn pteranodon(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &PTERANODON_HEAD,
        &PTERANODON_TORSO,
        (&PTERANODON_LEG, Some(&PTERANODON_FOOT)),
        (&PTERANODON_WING, None),
        &[(&PTERANODON_BEAK, 0)],
    )
}

// ---- Parasaurolophus: t3, size 3. A honking duck-bill. ----

pub static PARASAUROLOPHUS_HEAD: PartDef =
    head("parasaurolophus duck-bill head", DA_HEAD_SLOTS, 8, 2, 5.0, 8, blunt("bill", 2, 4, 2));
/// Tube crest: every 10 turns a honk has a 30% chance to stun each
/// hostile within 2 tiles for 1 turn. GUESS.
pub static PARASAUROLOPHUS_CREST: PartDef =
    extra("tube crest", 3, 1, &[ExtraEffect::Burst(2, 10, Inflict::new(Stun, 0, 1).with_chance(30))], 0.0);
pub static PARASAUROLOPHUS_TORSO: PartDef = torso("parasaurolophus torso", 20, 3, TAILED_TORSO_SLOTS, 30);
pub static PARASAUROLOPHUS_LEG: PartDef = limb("parasaurolophus leg", Lower, 7, 2, true, 0.5, (0.5, 24.0, 0.8));
pub static PARASAUROLOPHUS_FOOT: PartDef = foot("parasaurolophus foot", 3, 1, blunt("kick", 1, 3, 1), 0.10);
pub static PARASAUROLOPHUS_ARM: PartDef = da_big_arm("parasaurolophus arm", 4);
pub static PARASAUROLOPHUS_HAND: PartDef = hand("parasaurolophus hand", 2, 1, blunt("shove", 1, 1, 1), 0.05, 1);
pub static PARASAUROLOPHUS_TAIL: PartDef = da_tail("parasaurolophus tail", 5, 2, blunt("swipe", 1, 2, 2));

pub fn parasaurolophus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &PARASAUROLOPHUS_HEAD,
        &PARASAUROLOPHUS_TORSO,
        (&PARASAUROLOPHUS_LEG, Some(&PARASAUROLOPHUS_FOOT)),
        (&PARASAUROLOPHUS_ARM, Some(&PARASAUROLOPHUS_HAND)),
        &[(&PARASAUROLOPHUS_CREST, 0), (&PARASAUROLOPHUS_TAIL, 1)],
    )
}

// ---- Ouranosaurus: t3, size 3. A sail back that warms it. ----

pub static OURANOSAURUS_HEAD: PartDef =
    head("ouranosaurus flat-snout head", DA_HEAD_SLOTS, 9, 2, 5.0, 7, sharp("bite", 2, 4, 2));
pub static OURANOSAURUS_TORSO: PartDef =
    PartDef { slots: DA_TWO_EXTRA_SLOTS, ..torso("ouranosaurus torso", 28, 3, TAILED_TORSO_SLOTS, 30) };
/// Sail back: heals 1 HP every 5 turns. GUESS.
pub static OURANOSAURUS_SAIL: PartDef = extra("tall sail back", 5, 2, &[ExtraEffect::RegenEvery(1, 5)], 0.5);
pub static OURANOSAURUS_LEG: PartDef = limb("ouranosaurus leg", Lower, 7, 2, true, 0.5, (0.5, 22.0, 0.6));
pub static OURANOSAURUS_FOOT: PartDef = foot("ouranosaurus foot", 3, 1, blunt("stomp", 1, 2, 1), 0.10);
pub static OURANOSAURUS_ARM: PartDef = da_big_arm("ouranosaurus arm", 5);
/// Thumb spike: the same hand as the iguanodon's. GUESS.
pub static OURANOSAURUS_THUMB: PartDef = hand("ouranosaurus thumb-spike hand", 3, 1, sharp("stab", 2, 3, 1), 0.05, 1);
pub static OURANOSAURUS_TAIL: PartDef = da_tail("ouranosaurus tail", 5, 2, blunt("swipe", 1, 2, 2));

pub fn ouranosaurus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &OURANOSAURUS_HEAD,
        &OURANOSAURUS_TORSO,
        (&OURANOSAURUS_LEG, Some(&OURANOSAURUS_FOOT)),
        (&OURANOSAURUS_ARM, Some(&OURANOSAURUS_THUMB)),
        &[(&OURANOSAURUS_SAIL, 1), (&OURANOSAURUS_TAIL, 1)],
    )
}

// ---- Kentrosaurus: t3, size 3. Shoulder spikes and a spike tail. ----

pub static KENTROSAURUS_HEAD: PartDef =
    head("kentrosaurus small head", DA_HEAD_SLOTS, 7, 1, 4.0, 6, sharp("bite", 1, 2, 1));
pub static KENTROSAURUS_TORSO: PartDef =
    PartDef { slots: DA_TWO_EXTRA_SLOTS, ..torso("kentrosaurus plated torso", 14, 3, TAILED_TORSO_SLOTS, 30) };
/// Shoulder spikes: melee attackers take 2 sharp damage (thorns). GUESS.
pub static KENTROSAURUS_SPIKES: PartDef =
    extra("shoulder spikes", 5, 1, &[ExtraEffect::Thorns { damage: 2, sharp: true }], 1.0);
/// Spike tail: 2-3 sharp with every bump, knocks the target back 1 tile.
/// GUESS.
pub static KENTROSAURUS_TAIL: PartDef = PartDef {
    extra: &[ExtraEffect::Knockback(1)],
    point_bonus: 1.0,
    ..da_tail("kentrosaurus spiked tail", 6, 2, sharp("spike", 2, 3, 2))
};
/// 14.5 x 1.1 (the foot) keeps the speed it had with footless legs of 16.
pub static KENTROSAURUS_LEG: PartDef = limb("kentrosaurus leg", Lower, 5, 2, true, 0.5, (0.5, 14.5, 0.4));
/// A plain foot: no attack. GUESS.
pub static KENTROSAURUS_FOOT: PartDef = foot("kentrosaurus foot", 2, 1, None, 0.10);

pub fn kentrosaurus(ids: &mut IdGen) -> Body {
    da_quad(
        ids,
        &KENTROSAURUS_HEAD,
        &KENTROSAURUS_TORSO,
        (&KENTROSAURUS_LEG, Some(&KENTROSAURUS_FOOT)),
        &[(&KENTROSAURUS_SPIKES, 1), (&KENTROSAURUS_TAIL, 1)],
    )
}

// ---- Nothosaurus: t3, size 3. A needle-toothed sea reptile. ----

/// Needle teeth: a sharp bite. No bleed: only Metal sources inflict Bleed
/// (elemental damage, Chig F5). GUESS.
pub static NOTHOSAURUS_HEAD: PartDef = PartDef {
    point_bonus: 0.5,
    ..head("nothosaurus needle-tooth head", DA_HEAD_SLOTS, 9, 2, 5.0, 8, sharp("bite", 4, 7, 2))
};
/// Long neck: a second structural part between head and torso, on the
/// model of every long neck (`dinos_b`, audit finding 28): it holds the
/// torso, and 40% of hits on the head land on it (redirect 20, doubled
/// for the head).
pub static NOTHOSAURUS_NECK: PartDef =
    PartDef { slots: &[S], ..torso("nothosaurus long neck", 7, 2, TAILED_TORSO_SLOTS, 20) };
pub static NOTHOSAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("nothosaurus torso", 24, 3, TAILED_TORSO_SLOTS, 25) };
/// Paddle legs: lunge 2 tiles (leap) every 3 turns. GUESS.
pub static NOTHOSAURUS_PADDLE: PartDef = PartDef {
    element: Some(Element::Water),
    extra: &[ExtraEffect::Leap(2, 3), ExtraEffect::Swims],
    point_bonus: 0.5,
    ..limb("nothosaurus webbed paddle leg", Lower, 5, 2, true, 0.5, (0.5, 14.0, 0.6))
};
pub static NOTHOSAURUS_WEBBED_FOOT: PartDef =
    PartDef { extra: &[ExtraEffect::Swims], ..foot("nothosaurus webbed foot", 2, 1, sharp("rake", 1, 2, 1), 0.10) };
pub static NOTHOSAURUS_TAIL: PartDef = da_tail("nothosaurus tail", 4, 2, blunt("swipe", 1, 2, 2));

pub fn nothosaurus(ids: &mut IdGen) -> Body {
    let p = &NOTHOSAURUS_PADDLE;
    build(
        ids,
        &[
            (&NOTHOSAURUS_HEAD, None, Lower),
            (&NOTHOSAURUS_NECK, Some(0), Lower),
            (&NOTHOSAURUS_TORSO, Some(1), Lower),
            (p, Some(2), Lower),
            (p, Some(2), Lower),
            (p, Some(2), Lower),
            (p, Some(2), Lower),
            (&NOTHOSAURUS_WEBBED_FOOT, Some(3), Lower),
            (&NOTHOSAURUS_WEBBED_FOOT, Some(4), Lower),
            (&NOTHOSAURUS_WEBBED_FOOT, Some(5), Lower),
            (&NOTHOSAURUS_WEBBED_FOOT, Some(6), Lower),
            (&NOTHOSAURUS_TAIL, Some(2), Lower),
        ],
    )
}

// ---- Herrerasaurus: t3, size 3. A sliding jaw that feeds as it bites. ----

/// Sliding jaw: each sharp hit that deals damage heals 1 HP (lifesteal).
/// GUESS.
pub static HERRERASAURUS_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::Lifesteal(1)],
    point_bonus: 0.5,
    ..head("herrerasaurus sliding-jaw head", DA_HEAD_SLOTS, 8, 2, 5.0, 8, sharp("bite", 3, 5, 2))
};
pub static HERRERASAURUS_TORSO: PartDef = torso("herrerasaurus torso", 16, 3, TAILED_TORSO_SLOTS, 25);
pub static HERRERASAURUS_LEG: PartDef = limb("herrerasaurus leg", Lower, 6, 2, true, 0.5, (0.5, 26.0, 0.8));
pub static HERRERASAURUS_FOOT: PartDef = foot("herrerasaurus foot", 3, 1, blunt("kick", 1, 2, 1), 0.10);
pub static HERRERASAURUS_ARM: PartDef = da_big_arm("herrerasaurus arm", 4);
pub static HERRERASAURUS_CLAW: PartDef = hand("herrerasaurus hooked claw", 2, 1, sharp("hook", 1, 2, 1), 0.05, 0);
pub static HERRERASAURUS_TAIL: PartDef = da_tail("herrerasaurus tail", 4, 2, blunt("swipe", 1, 1, 2));

pub fn herrerasaurus(ids: &mut IdGen) -> Body {
    da_biped(
        ids,
        &HERRERASAURUS_HEAD,
        &HERRERASAURUS_TORSO,
        (&HERRERASAURUS_LEG, Some(&HERRERASAURUS_FOOT)),
        (&HERRERASAURUS_ARM, Some(&HERRERASAURUS_CLAW)),
        &[(&HERRERASAURUS_TAIL, 1)],
    )
}

// ---- Sauropelta: t3, size 3. Neck spines and osteoderms. ----

pub static SAUROPELTA_HEAD: PartDef = head("sauropelta low head", DA_HEAD_SLOTS, 7, 1, 4.0, 6, sharp("bite", 1, 3, 1));
/// A neck: a second structural part between head and torso; it holds
/// the spines.
pub static SAUROPELTA_NECK: PartDef = PartDef {
    slots: &[S, X],
    armored: true,
    point_bonus: 0.5,
    ..torso("sauropelta neck", 8, 2, TAILED_TORSO_SLOTS, 0)
};
/// Neck spines: +20% torso redirect (with the torso's own 30%, about
/// half the hits on the neck land on the studded torso). GUESS.
pub static SAUROPELTA_SPINES: PartDef = extra("long neck spines", 4, 1, &[ExtraEffect::Redirect(20)], 0.5);
/// Osteoderms: the first hit each turn deals 4 less. GUESS.
pub static SAUROPELTA_TORSO: PartDef = PartDef {
    extra: &[ExtraEffect::FirstHitArmour(4)],
    armored: true,
    point_bonus: 2.0,
    ..torso("sauropelta studded torso", 16, 3, TAILED_TORSO_SLOTS, 30)
};
pub static SAUROPELTA_LEG: PartDef = limb("sauropelta leg", Lower, 6, 2, true, 0.5, (0.5, 16.0, 0.4));
pub static SAUROPELTA_FOOT: PartDef = foot("sauropelta foot", 3, 1, blunt("stomp", 1, 1, 1), 0.10);
pub static SAUROPELTA_TAIL: PartDef = da_tail("sauropelta long tail", 5, 2, blunt("swipe", 2, 3, 2));

pub fn sauropelta(ids: &mut IdGen) -> Body {
    let l = &SAUROPELTA_LEG;
    let f = &SAUROPELTA_FOOT;
    build(
        ids,
        &[
            (&SAUROPELTA_HEAD, None, Lower),
            (&SAUROPELTA_NECK, Some(0), Lower),
            (&SAUROPELTA_TORSO, Some(1), Lower),
            (l, Some(2), Lower),
            (l, Some(2), Lower),
            (l, Some(2), Lower),
            (l, Some(2), Lower),
            (f, Some(3), Lower),
            (f, Some(4), Lower),
            (f, Some(5), Lower),
            (f, Some(6), Lower),
            (&SAUROPELTA_SPINES, Some(1), Lower),
            (&SAUROPELTA_TAIL, Some(2), Lower),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Species;

    const DINOS_A: [(Species, char, i32); 28] = [
        (Species::Compsognathus, 'c', 1),
        (Species::Microraptor, 'm', 1),
        (Species::Hypsilophodon, 'h', 2),
        (Species::MeiLong, 'l', 1),
        (Species::Anurognathus, 'a', 1),
        (Species::Sinosauropteryx, 's', 1),
        (Species::Oviraptor, 'o', 2),
        (Species::Velociraptor, 'v', 2),
        (Species::Psittacosaurus, 'p', 2),
        (Species::Stygimoloch, 's', 2),
        (Species::Leaellynasaura, 'l', 2),
        (Species::Troodon, 't', 2),
        (Species::Dimorphodon, 'd', 2),
        (Species::Protoceratops, 'p', 2),
        (Species::Minmi, 'm', 2),
        (Species::Coelophysis, 'c', 2),
        (Species::Dilophosaurus, 'd', 3),
        (Species::Pachycephalosaurus, 'p', 3),
        (Species::Deinonychus, 'd', 3),
        (Species::Gallimimus, 'g', 3),
        (Species::Iguanodon, 'i', 3),
        (Species::Pteranodon, 'p', 3),
        (Species::Parasaurolophus, 'p', 3),
        (Species::Ouranosaurus, 'o', 3),
        (Species::Kentrosaurus, 'k', 3),
        (Species::Nothosaurus, 'n', 3),
        (Species::Herrerasaurus, 'h', 3),
        (Species::Sauropelta, 's', 3),
    ];

    #[test]
    fn dinos_a_build_with_extras_glyphs_and_sizes() {
        let mut ids = IdGen::default();
        for (s, glyph, size) in DINOS_A {
            let b = s.body(&mut ids);
            // An extra part (a striking tail counts) or an effect on a part.
            let has_extra = b.parts.iter().any(|p| p.category() == Category::Extra || !p.def.extra.is_empty());
            assert!(has_extra, "{}: no extra", s.name());
            assert_eq!(s.glyph(), glyph, "{}", s.name());
            assert_eq!(b.size_class(), size, "{}", s.name());
            assert!(!s.bold(), "{}", s.name());
            // Animal minds only.
            assert!(b.parts.iter().filter(|p| p.category() == Category::Head).all(|p| p.def.intelligence == 0.0));
            for p in &b.parts {
                assert!(part_index(p.def).is_some(), "{}: {} not in ALL_PARTS", s.name(), p.name());
            }
        }
    }

    #[test]
    fn dinos_a_listed_extras_are_where_the_list_puts_them() {
        let mut ids = IdGen::default();
        assert_eq!(microraptor(&mut ids).leap(), Some((4, 5)));
        assert_eq!(pteranodon(&mut ids).leap(), Some((5, 6)));
        assert_eq!(nothosaurus(&mut ids).leap(), Some((2, 3)));
        assert_eq!(stygimoloch(&mut ids).charge_bonus(), 2);
        assert!(pachycephalosaurus(&mut ids).charge_knocks_back());
        for (b, min) in [
            (compsognathus(&mut ids), 135),
            (hypsilophodon(&mut ids), 155),
            (coelophysis(&mut ids), 135),
            (gallimimus(&mut ids), 165),
        ] {
            assert!(b.speed() >= min, "{} < {min}", b.speed());
        }
        assert_eq!(dilophosaurus(&mut ids).ranged_attacks().len(), 1);
        assert!(deinonychus(&mut ids).parts.iter().any(|p| p.def.extra.contains(&ExtraEffect::Grab { damage: 0 })));
        assert!(oviraptor(&mut ids).parts.iter().any(|p| p.def.extra.contains(&ExtraEffect::BoneCrusher(1))));
        assert!(psittacosaurus(&mut ids).parts.iter().any(|p| p.def.extra.contains(&ExtraEffect::Brood {
            pct: 30,
            torso: false,
            young: crate::game::Species::Hatchling
        })));
    }
}
