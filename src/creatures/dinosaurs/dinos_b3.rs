//! Creature batch 3, dinosaurs and prehistoric animals (20 species; list
//! in handoff/notes/batch3/animals.md, group Dinosaur). No new rules:
//! every effect is an existing extra (grab, swallow, bone-crusher, sweep,
//! leap, charge, still regeneration, bite statuses, a burst, armour,
//! vision).
//!
//! Bodies are head-rooted like `dinos_a` and `dinos_b`: index 0 the head,
//! then an optional structural neck (or a snake's front coils), the torso,
//! its limbs, their end pieces and the extras. Every walking leg has a
//! foot; fins, flippers and wings have no end slot. "Slow on land" is
//! slow fins or flippers (speed 13-14 a fin, no leap). Effects on an
//! attacking part sit in that part's own `extra` list (a grabbing head,
//! a sweeping tail).
//!
//! Bleed comes only from Metal parts (Chig F5, `el_data_tests`), so the
//! bleeding bites the list asks for are small Metal tooth extras on the
//! head (`BiteInflict(Bleed)`), on bodies whose main element is the
//! listed one.
//!
//! The titanoboa is a serpent without a slithering torso (part rules,
//! section 5: no new torso with `lower_speed`): two legless coil segments
//! and a muscle extra that gives it its speed.
//!
//! The part rules' torso size bands (t2 at most 3, t4 at most 4) keep the
//! corythosaurus at size class 3 and the sarcosuchus and shantungosaurus
//! at size class 4 (the list has 4, 5 and 5).
//!
//! Size 4-5 bodies overperform (every limb joins a bump), so limb damage
//! stays low. Every number is a GUESS, tuned with `SIM_ONLY=...
//! cargo test --release sim_only -- --ignored --nocapture`.

use crate::body::*;
use crate::creatures::dinos_a::{DINO_SMALL_ARM, DINO_TINY_CLAW};
use crate::creatures::parts::*;
use crate::creatures::serpents_d2::HEAT_PITS;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// A tail (or tail fin) that strikes with every bump.
const fn di3_tail(name: &'static str, max_hp: i32, size: i32, attack: Option<AttackDef>) -> PartDef {
    PartDef { attack, ..extra(name, max_hp, size, &[], 0.5) }
}

/// Teeth that make every sharp bite bleed: a Metal extra (only Metal
/// inflicts Bleed). Name, HP and the bite's effect list.
const fn di3_bleeding_teeth(name: &'static str, max_hp: i32, bite: &'static [ExtraEffect]) -> PartDef {
    PartDef { element: Some(Element::Metal), ..extra(name, max_hp, 1, bite, 0.0) }
}

// Slot layouts: a head holds its torso (or neck) and its extras; a torso
// keeps the usual empty head slot, four limbs and its extras.
const DI3_HEAD_1X: &[Category] = &[S, X];
const DI3_TORSO_1X: &[Category] = &[H, L, L, L, L, X];
const DI3_TORSO_2X: &[Category] = &[H, L, L, L, L, X, X];
/// A long neck that holds the torso and one extra.
const DI3_NECK_1X: &[Category] = &[S, X];
/// The titanoboa's front coils: the empty head slot, the rear coils and
/// the constricting coils.
const DI3_FRONT_COILS: &[Category] = &[H, S, X];
/// The titanoboa's rear coils: the muscles that move it.
const DI3_REAR_COILS: &[Category] = &[X];

// Bleeds of the Metal tooth extras. GUESS.
/// Masiakasaurus and dimetrodon: bleed 1 for 3 turns, 50%.
const DI3_BLEED_LIGHT: Inflict = Inflict::new(Bleed, 1, 3).with_chance(50);
/// Concavenator: bleed 1 for 4 turns, 50%.
const DI3_BLEED_MID: Inflict = Inflict::new(Bleed, 1, 4).with_chance(50);
/// Carcharodontosaurus, "heavy Bleed": bleed 2 for 4 turns, 60%.
const DI3_BLEED_HEAVY: Inflict = Inflict::new(Bleed, 2, 4).with_chance(60);
const DI3_BITE_LIGHT: &[ExtraEffect] = &[BiteInflict(DI3_BLEED_LIGHT)];
const DI3_BITE_MID: &[ExtraEffect] = &[BiteInflict(DI3_BLEED_MID)];
const DI3_BITE_HEAVY: &[ExtraEffect] = &[BiteInflict(DI3_BLEED_HEAVY)];

// ======================= Power t1 =======================

// ---- Archaeopteryx: t1, size 1. Feathered wings with claws. ----

pub static ARCHAEOPTERYX_HEAD: PartDef =
    head("archaeopteryx toothed head", DI3_HEAD_1X, 2, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static ARCHAEOPTERYX_TORSO: PartDef = torso("archaeopteryx feathered torso", 4, 1, DI3_TORSO_1X, 15);
pub static ARCHAEOPTERYX_LEG: PartDef = limb("archaeopteryx leg", Lower, 2, 1, true, 0.5, (0.5, 20.0, 0.8));
pub static ARCHAEOPTERYX_FOOT: PartDef = foot("archaeopteryx foot", 1, 1, None, 0.10);
/// Clawed wings: each scratches with its finger claws and adds +1
/// evasion (feathers). No end slot: the claws are part of the wing.
/// GUESS.
pub static ARCHAEOPTERYX_WING: PartDef = PartDef {
    attack: sharp("claw", 1, 1, 1),
    extra: &[Evasion(1.0), Flies(2)],
    point_bonus: 0.5,
    ..limb("archaeopteryx clawed wing", Upper, 2, 1, false, 0.5, (0.0, 8.0, 0.8))
};
/// Long feathered tail: +0.5 evasion. GUESS.
pub static ARCHAEOPTERYX_TAIL: PartDef = extra("archaeopteryx feathered tail", 1, 1, &[Evasion(0.5)], 0.0);

pub fn archaeopteryx(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &ARCHAEOPTERYX_HEAD,
        None,
        &ARCHAEOPTERYX_TORSO,
        &biped_legs_first(&ARCHAEOPTERYX_LEG, Some(&ARCHAEOPTERYX_FOOT), &ARCHAEOPTERYX_WING, None),
        &[(&ARCHAEOPTERYX_TAIL, Holder::Torso)],
    )
}

// ---- Eoraptor: t1, size 2. One of the first dinosaurs: quick. ----

pub static EORAPTOR_HEAD: PartDef = head("eoraptor head", DI3_HEAD_1X, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static EORAPTOR_TORSO: PartDef = torso("eoraptor torso", 7, 2, DI3_TORSO_1X, 20);
pub static EORAPTOR_LEG: PartDef = limb("eoraptor runner leg", Lower, 3, 1, true, 0.5, (0.5, 22.0, 1.0));
pub static EORAPTOR_FOOT: PartDef = foot("eoraptor foot", 2, 1, None, 0.10);
/// Whip tail: +10 speed and +1 evasion (it darts on it). GUESS.
pub static EORAPTOR_TAIL: PartDef = extra("eoraptor whip tail", 2, 1, &[Speed(10.0), Evasion(1.0)], 1.0);

pub fn eoraptor(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &EORAPTOR_HEAD,
        None,
        &EORAPTOR_TORSO,
        &biped_legs_first(&EORAPTOR_LEG, Some(&EORAPTOR_FOOT), &DINO_SMALL_ARM, Some(&DINO_TINY_CLAW)),
        &[(&EORAPTOR_TAIL, Holder::Torso)],
    )
}

// ---- Microceratus: t1, size 1. A tiny horned plant-eater. Earth. ----

pub static MICROCERATUS_HEAD: PartDef =
    head("microceratus beaked head", DI3_HEAD_1X, 2, 1, 4.0, 7, sharp("beak", 1, 1, 1));
/// Bony frill: hits on the head deal 1 less (head armour 1). GUESS.
pub static MICROCERATUS_FRILL: PartDef = extra("microceratus bony frill", 2, 1, &[Protection(1)], 0.0);
pub static MICROCERATUS_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("microceratus torso", 5, 1, DI3_TORSO_1X, 15) };
pub static MICROCERATUS_LEG: PartDef = limb("microceratus leg", Lower, 2, 1, true, 0.5, (0.5, 18.0, 0.6));
pub static MICROCERATUS_FOOT: PartDef = foot("microceratus foot", 1, 1, None, 0.10);

pub fn microceratus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &MICROCERATUS_HEAD,
        None,
        &MICROCERATUS_TORSO,
        &four_legs(&MICROCERATUS_LEG, Some(&MICROCERATUS_FOOT)),
        &[(&MICROCERATUS_FRILL, Holder::Head)],
    )
}

// ======================= Power t2 =======================

// ---- Sinornithosaurus: t2, size 2. A feathered raptor, venom grooves. ----

pub static SINORNITHOSAURUS_HEAD: PartDef =
    head("sinornithosaurus head", DI3_HEAD_1X, 6, 1, 5.0, 8, sharp("bite", 3, 5, 1));
/// Grooved fangs: its sharp bites may poison (50%: poison 1 for 3 turns).
/// GUESS.
pub static GROOVED_FANGS: PartDef =
    extra("grooved fangs", 2, 1, &[BiteInflict(Inflict::new(Poison, 1, 3).with_chance(50))], 0.0);
pub static SINORNITHOSAURUS_TORSO: PartDef = torso("sinornithosaurus feathered torso", 19, 2, DI3_TORSO_1X, 25);
pub static SINORNITHOSAURUS_LEG: PartDef = limb("sinornithosaurus leg", Lower, 4, 1, true, 0.5, (0.5, 24.0, 1.0));
pub static SINORNITHOSAURUS_FOOT: PartDef =
    foot("sinornithosaurus sickle claw foot", 2, 1, sharp("slash", 1, 2, 1), 0.10);
/// Stiff tail: +0.5 accuracy (balance). GUESS.
pub static SINORNITHOSAURUS_TAIL: PartDef = extra("sinornithosaurus stiff tail", 2, 1, &[Accuracy(0.5)], 0.0);

pub fn sinornithosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &SINORNITHOSAURUS_HEAD,
        None,
        &SINORNITHOSAURUS_TORSO,
        &biped_legs_first(&SINORNITHOSAURUS_LEG, Some(&SINORNITHOSAURUS_FOOT), &DINO_SMALL_ARM, Some(&DINO_TINY_CLAW)),
        &[(&GROOVED_FANGS, Holder::Head), (&SINORNITHOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Masiakasaurus: t2, size 2. Forward-pointing teeth. Water. ----

pub static MASIAKASAURUS_HEAD: PartDef =
    head("masiakasaurus snaggle-toothed head", DI3_HEAD_1X, 6, 1, 5.0, 8, sharp("bite", 3, 4, 1));
/// Forward-pointing teeth: its sharp bites may bleed (50%: bleed 1 for 3
/// turns). Metal: only Metal inflicts Bleed. GUESS.
pub static FORWARD_TEETH: PartDef = di3_bleeding_teeth("forward-pointing teeth", 2, DI3_BITE_LIGHT);
pub static MASIAKASAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("masiakasaurus torso", 17, 2, DI3_TORSO_1X, 25) };
pub static MASIAKASAURUS_LEG: PartDef = limb("masiakasaurus leg", Lower, 4, 1, true, 0.5, (0.5, 24.0, 0.9));
pub static MASIAKASAURUS_FOOT: PartDef = foot("masiakasaurus foot", 2, 1, blunt("kick", 1, 2, 1), 0.10);
pub static MASIAKASAURUS_TAIL: PartDef = di3_tail("masiakasaurus tail", 3, 1, blunt("swipe", 1, 1, 1));

pub fn masiakasaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &MASIAKASAURUS_HEAD,
        None,
        &MASIAKASAURUS_TORSO,
        &biped_legs_first(&MASIAKASAURUS_LEG, Some(&MASIAKASAURUS_FOOT), &DINO_SMALL_ARM, Some(&DINO_TINY_CLAW)),
        &[(&FORWARD_TEETH, Holder::Head), (&MASIAKASAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Dimetrodon: t2, size 3. A sail that warms it as it basks. Fire. ----

pub static DIMETRODON_HEAD: PartDef = head("dimetrodon fanged head", DI3_HEAD_1X, 8, 2, 5.0, 7, sharp("bite", 3, 5, 2));
/// Serrated teeth: its sharp bites may bleed (50%: bleed 1 for 3 turns).
/// Metal. GUESS.
pub static DIMETRODON_TEETH: PartDef = di3_bleeding_teeth("dimetrodon serrated teeth", 2, DI3_BITE_LIGHT);
pub static DIMETRODON_TORSO: PartDef = torso("dimetrodon sprawling torso", 22, 3, DI3_TORSO_2X, 30);
/// Sail back: basking, it heals 1 HP every 2 turns after standing still.
/// Fire. GUESS.
pub static DIMETRODON_SAIL: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra("dimetrodon basking sail", 4, 2, &[WhenStill(&RegenEvery(1, 2))], 0.5)
};
pub static DIMETRODON_LEG: PartDef = limb("dimetrodon sprawling leg", Lower, 5, 2, true, 0.5, (0.5, 16.0, 0.5));
pub static DIMETRODON_FOOT: PartDef = foot("dimetrodon clawed foot", 2, 1, sharp("claw", 1, 1, 1), 0.10);
pub static DIMETRODON_TAIL: PartDef = di3_tail("dimetrodon tail", 4, 2, blunt("swipe", 1, 2, 2));

pub fn dimetrodon(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &DIMETRODON_HEAD,
        None,
        &DIMETRODON_TORSO,
        &four_legs(&DIMETRODON_LEG, Some(&DIMETRODON_FOOT)),
        &[(&DIMETRODON_TEETH, Holder::Head), (&DIMETRODON_SAIL, Holder::Torso), (&DIMETRODON_TAIL, Holder::Torso)],
    )
}

// ---- Ichthyosaurus: t2, size 3. A dolphin-shaped sea reptile. Water. ----

pub static ICHTHYOSAURUS_HEAD: PartDef =
    head("ichthyosaurus beaked head", DI3_HEAD_1X, 10, 2, 6.0, 8, sharp("bite", 4, 7, 2));
/// Huge eyes: +4 vision, +1 accuracy (its quick snap). GUESS.
pub static ICHTHYOSAURUS_EYES: PartDef = extra("ichthyosaurus huge eyes", 2, 1, &[Vision(4), Accuracy(1.0)], 1.0);
pub static ICHTHYOSAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("ichthyosaurus dolphin torso", 34, 3, DI3_TORSO_1X, 30) };
/// Flippers: slow on land (speed 88 with four). No end slot. GUESS.
pub static ICHTHYOSAURUS_FLIPPER: PartDef =
    PartDef { extra: &[Swims], ..bare_leg("ichthyosaurus flipper", 5, 2, 13.0, 0.3) };
pub static ICHTHYOSAURUS_TAIL: PartDef = PartDef {
    extra: &[Swims],
    point_bonus: 1.0,
    ..di3_tail("ichthyosaurus fluked tail", 4, 2, blunt("slap", 2, 4, 2))
};

pub fn ichthyosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &ICHTHYOSAURUS_HEAD,
        None,
        &ICHTHYOSAURUS_TORSO,
        &four_legs(&ICHTHYOSAURUS_FLIPPER, None),
        &[(&ICHTHYOSAURUS_EYES, Holder::Head), (&ICHTHYOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Corythosaurus: t2, size 3. A crested duckbill that honks. Wood. ----

pub static CORYTHOSAURUS_HEAD: PartDef =
    head("corythosaurus duck-bill head", DI3_HEAD_1X, 8, 2, 5.0, 8, blunt("bill", 3, 5, 2));
/// Hollow crest: every 10 turns a honk frightens every hostile within 2
/// tiles for 2 turns (30% a turn to flee a step). GUESS.
pub static HOLLOW_CREST: PartDef =
    extra("hollow helmet crest", 3, 1, &[Burst(2, 10, Inflict::new(Frightened, 30, 2))], 0.0);
pub static CORYTHOSAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("corythosaurus torso", 30, 3, DI3_TORSO_1X, 30) };
pub static CORYTHOSAURUS_LEG: PartDef = limb("corythosaurus leg", Lower, 6, 2, true, 0.5, (0.5, 22.0, 0.6));
pub static CORYTHOSAURUS_FOOT: PartDef = foot("corythosaurus foot", 3, 1, blunt("kick", 1, 2, 1), 0.10);
pub static CORYTHOSAURUS_ARM: PartDef = limb("corythosaurus arm", Upper, 4, 2, true, 1.0, (0.0, 6.0, 0.3));
pub static CORYTHOSAURUS_HAND: PartDef = hand("corythosaurus hand", 2, 1, blunt("shove", 1, 2, 1), 0.05, 1);
/// Heavy tail: hits every adjacent tile (sweep). GUESS.
pub static CORYTHOSAURUS_TAIL: PartDef =
    PartDef { attack: blunt("swipe", 2, 3, 2), ..extra("corythosaurus sweeping tail", 5, 2, &[Sweep], 1.0) };

pub fn corythosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &CORYTHOSAURUS_HEAD,
        None,
        &CORYTHOSAURUS_TORSO,
        &biped_legs_first(&CORYTHOSAURUS_LEG, Some(&CORYTHOSAURUS_FOOT), &CORYTHOSAURUS_ARM, Some(&CORYTHOSAURUS_HAND)),
        &[(&HOLLOW_CREST, Holder::Head), (&CORYTHOSAURUS_TAIL, Holder::Torso)],
    )
}

// ======================= Power t3 =======================

// ---- Yutyrannus: t3, size 4. A feathered tyrant from the cold. Water. ----

/// Grabbing bite: a hit holds the target. GUESS.
pub static YUTYRANNUS_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("yutyrannus crested head", DI3_HEAD_1X, 12, 2, 5.0, 8, sharp("bite", 4, 6, 2))
};
/// Thick feathers: Water (a cold climate), so freezing barely holds it.
pub static YUTYRANNUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("yutyrannus feathered torso", 34, 4, DI3_TORSO_1X, 25) };
pub static YUTYRANNUS_LEG: PartDef = leg("yutyrannus leg", 9, 2, 24.0, 0.5);
pub static YUTYRANNUS_FOOT: PartDef = foot("yutyrannus foot", 4, 2, None, 0.10);
pub static YUTYRANNUS_ARM: PartDef = limb("yutyrannus feathered arm", Upper, 5, 1, true, 1.0, (0.0, 6.0, 0.2));
pub static YUTYRANNUS_CLAW: PartDef = hand("yutyrannus three-fingered claw", 2, 1, sharp("claw", 1, 3, 1), 0.10, 0);
/// Feathered tail, held out for balance: +1 accuracy. GUESS.
pub static YUTYRANNUS_TAIL: PartDef = extra("yutyrannus feathered tail", 5, 2, &[Accuracy(1.0)], 0.0);

pub fn yutyrannus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &YUTYRANNUS_HEAD,
        None,
        &YUTYRANNUS_TORSO,
        &biped_legs_first(&YUTYRANNUS_LEG, Some(&YUTYRANNUS_FOOT), &YUTYRANNUS_ARM, Some(&YUTYRANNUS_CLAW)),
        &[(&YUTYRANNUS_TAIL, Holder::Torso)],
    )
}

// ---- Majungasaurus: t3, size 4. A short snout that holds on. ----

/// Grabbing bite that holds on: a hit holds the target, which takes 1 a
/// turn while held. GUESS.
pub static MAJUNGASAURUS_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 1 }],
    point_bonus: 0.5,
    ..head("majungasaurus short-snouted head", DI3_HEAD_1X, 15, 2, 5.0, 8, sharp("bite", 4, 6, 2))
};
/// Knobbed skull: hits on the head deal 1 less. GUESS.
pub static MAJUNGASAURUS_KNOB: PartDef = extra("majungasaurus skull knob", 3, 1, &[Protection(1)], 0.0);
pub static MAJUNGASAURUS_TORSO: PartDef = torso("majungasaurus torso", 34, 4, DI3_TORSO_1X, 25);
pub static MAJUNGASAURUS_LEG: PartDef = leg("majungasaurus leg", 9, 2, 22.0, 0.4);
pub static MAJUNGASAURUS_FOOT: PartDef = foot("majungasaurus foot", 4, 2, blunt("stomp", 1, 1, 2), 0.10);
/// Stub arms: no attack.
pub static MAJUNGASAURUS_ARM: PartDef = limb("majungasaurus stub arm", Upper, 3, 1, false, 0.5, (0.0, 2.0, 0.0));
pub static MAJUNGASAURUS_TAIL: PartDef = di3_tail("majungasaurus tail", 6, 2, blunt("swipe", 1, 2, 2));

pub fn majungasaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &MAJUNGASAURUS_HEAD,
        None,
        &MAJUNGASAURUS_TORSO,
        &biped_legs_first(&MAJUNGASAURUS_LEG, Some(&MAJUNGASAURUS_FOOT), &MAJUNGASAURUS_ARM, None),
        &[(&MAJUNGASAURUS_KNOB, Holder::Head), (&MAJUNGASAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Pachyrhinosaurus: t3, size 4. A bony nose boss that charges. Earth. ----

/// Armoured head: with the nose boss, head armour 2. GUESS.
pub static PACHYRHINOSAURUS_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("pachyrhinosaurus bossed head", DI3_HEAD_1X, 12, 2, 5.0, 7, blunt("butt", 3, 5, 2))
};
/// Nose boss: a charge hits 3 harder and knocks the target back, and the
/// boss takes 1 off every hit on the head. GUESS.
pub static NASAL_BOSS: PartDef = extra("nasal boss", 5, 1, &[Charge(3), ChargeKnockback, Protection(1)], 1.0);
pub static PACHYRHINOSAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("pachyrhinosaurus torso", 32, 4, DI3_TORSO_1X, 30) };
pub static PACHYRHINOSAURUS_LEG: PartDef = leg("pachyrhinosaurus leg", 9, 2, 20.0, 0.3);
pub static PACHYRHINOSAURUS_FOOT: PartDef = foot("pachyrhinosaurus foot", 3, 2, blunt("stomp", 1, 2, 2), 0.10);
/// Short thick tail, the counterweight to its head: +1 accuracy. GUESS.
pub static PACHYRHINOSAURUS_TAIL: PartDef = extra("pachyrhinosaurus thick tail", 5, 2, &[Accuracy(1.0)], 0.0);

pub fn pachyrhinosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &PACHYRHINOSAURUS_HEAD,
        None,
        &PACHYRHINOSAURUS_TORSO,
        &four_legs(&PACHYRHINOSAURUS_LEG, Some(&PACHYRHINOSAURUS_FOOT)),
        &[(&NASAL_BOSS, Holder::Head), (&PACHYRHINOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Tanystropheus: t3, size 3. A neck longer than its body. Water. ----
//
// There is no melee reach rule, so the 2-tile bite is a natural ranged
// bite of range 2 with no recharge (like the frog's tongue), on an extra
// on its long neck.

pub static TANYSTROPHEUS_HEAD: PartDef =
    head("tanystropheus small head", DI3_HEAD_1X, 8, 1, 5.0, 8, sharp("bite", 3, 5, 1));
/// The very long neck between head and torso: 40% of hits on the head
/// land on it (redirect 20, doubled for the head). It holds the darting
/// neck. GUESS.
pub static TANYSTROPHEUS_NECK: PartDef = torso("tanystropheus very long neck", 14, 2, DI3_NECK_1X, 20);
/// Darting neck: bites from 2 tiles away (1-3 sharp), every turn. GUESS.
pub static DARTING_NECK: PartDef = PartDef {
    ranged: Some(NaturalRanged {
        verb: "dart",
        damage: (1, 3),
        size: 1,
        kind: DamageType::Sharp,
        range: RangeDef { min: 1, max: 2, falloff: 5.0 },
        charges: 1,
        recharge: 0,
        inflict: None,
    }),
    ..extra("tanystropheus darting neck", 4, 2, &[], 0.0)
};
pub static TANYSTROPHEUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("tanystropheus torso", 22, 3, DI3_TORSO_1X, 25) };
pub static TANYSTROPHEUS_LEG: PartDef = limb("tanystropheus sprawling leg", Lower, 5, 2, true, 0.5, (0.5, 16.0, 0.5));
pub static TANYSTROPHEUS_FOOT: PartDef =
    PartDef { extra: &[Swims], ..foot("tanystropheus webbed foot", 2, 1, sharp("rake", 1, 1, 1), 0.10) };
pub static TANYSTROPHEUS_TAIL: PartDef = di3_tail("tanystropheus tail", 4, 2, blunt("swipe", 1, 2, 2));

pub fn tanystropheus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &TANYSTROPHEUS_HEAD,
        Some(&TANYSTROPHEUS_NECK),
        &TANYSTROPHEUS_TORSO,
        &four_legs(&TANYSTROPHEUS_LEG, Some(&TANYSTROPHEUS_FOOT)),
        &[(&DARTING_NECK, Holder::Neck), (&TANYSTROPHEUS_TAIL, Holder::Torso)],
    )
}

// ---- Concavenator: t3, size 4. A humped hunter that pounces. ----

pub static CONCAVENATOR_HEAD: PartDef = head("concavenator head", DI3_HEAD_1X, 12, 2, 5.0, 8, sharp("bite", 4, 6, 2));
/// Serrated teeth: its sharp bites may bleed (50%: bleed 1 for 4 turns).
/// Metal. GUESS.
pub static CONCAVENATOR_TEETH: PartDef = di3_bleeding_teeth("concavenator serrated teeth", 2, DI3_BITE_MID);
pub static CONCAVENATOR_TORSO: PartDef = torso("concavenator humped torso", 30, 4, DI3_TORSO_1X, 25);
/// Pounce: leap up to 3 tiles every 5 turns. GUESS.
pub static CONCAVENATOR_LEG: PartDef =
    PartDef { extra: &[Leap(3, 5)], point_bonus: 0.5, ..leg("concavenator pouncing leg", 9, 2, 24.0, 0.6) };
pub static CONCAVENATOR_FOOT: PartDef = foot("concavenator foot", 4, 2, None, 0.10);
pub static CONCAVENATOR_ARM: PartDef = limb("concavenator arm", Upper, 5, 1, true, 1.0, (0.0, 6.0, 0.2));
pub static CONCAVENATOR_CLAW: PartDef = hand("concavenator claw", 2, 1, sharp("claw", 1, 3, 1), 0.10, 0);
/// Balancing tail: +1 accuracy. GUESS.
pub static CONCAVENATOR_TAIL: PartDef = extra("concavenator balancing tail", 5, 2, &[Accuracy(1.0)], 0.0);

pub fn concavenator(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &CONCAVENATOR_HEAD,
        None,
        &CONCAVENATOR_TORSO,
        &biped_legs_first(&CONCAVENATOR_LEG, Some(&CONCAVENATOR_FOOT), &CONCAVENATOR_ARM, Some(&CONCAVENATOR_CLAW)),
        &[(&CONCAVENATOR_TEETH, Holder::Head), (&CONCAVENATOR_TAIL, Holder::Torso)],
    )
}

// ======================= Power t4 =======================

// ---- Sarcosuchus: t4, size 4. A giant crocodile. Water. ----

/// Grabbing bite. GUESS.
pub static SARCOSUCHUS_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("sarcosuchus bulbous-snouted head", DI3_HEAD_1X, 22, 2, 5.0, 7, sharp("bite", 3, 5, 2))
};
/// Scute-covered body: armour 2 on the torso (armored, and its own +1
/// torso armour). GUESS.
pub static SARCOSUCHUS_TORSO: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    extra: &[TorsoArmour(1)],
    point_bonus: 1.0,
    ..torso("sarcosuchus scute-covered torso", 38, 4, DI3_TORSO_1X, 30)
};
pub static SARCOSUCHUS_LEG: PartDef = leg("sarcosuchus sprawling leg", 10, 2, 15.0, 0.2);
pub static SARCOSUCHUS_FOOT: PartDef = foot("sarcosuchus clawed foot", 4, 2, None, 0.10);
/// Heavy tail: hits every adjacent tile (sweep). GUESS.
pub static SARCOSUCHUS_TAIL: PartDef =
    PartDef { attack: blunt("swipe", 1, 2, 2), ..extra("sarcosuchus sweeping tail", 9, 2, &[Sweep], 1.0) };
/// Hooded eyes, low in the water: +1 accuracy. GUESS.
pub static SARCOSUCHUS_EYES: PartDef = extra("sarcosuchus hooded eyes", 3, 1, &[Accuracy(1.0)], 0.0);

pub fn sarcosuchus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &SARCOSUCHUS_HEAD,
        None,
        &SARCOSUCHUS_TORSO,
        &four_legs(&SARCOSUCHUS_LEG, Some(&SARCOSUCHUS_FOOT)),
        &[(&SARCOSUCHUS_EYES, Holder::Head), (&SARCOSUCHUS_TAIL, Holder::Torso)],
    )
}

// ---- Hatzegopteryx: t4, size 4. A giant pterosaur with a heavy beak. ----

/// Heavy beak: the stab ignores 1 armour (bone-crusher). GUESS.
pub static HATZEGOPTERYX_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("hatzegopteryx heavy-beaked head", DI3_HEAD_1X, 16, 2, 5.0, 10, sharp("stab", 4, 6, 2))
};
/// Dagger beak: +2 accuracy (the stab of a heron, from 3 m up). GUESS.
pub static HATZEGOPTERYX_BEAK: PartDef = extra("hatzegopteryx dagger beak", 4, 1, &[Accuracy(2.0)], 0.0);
pub static HATZEGOPTERYX_TORSO: PartDef = torso("hatzegopteryx torso", 46, 4, TORSO_SLOTS, 25);
/// Giant wing limbs: it walks on them, and they leap up to 4 tiles every
/// 5 turns (two wings don't stack). No end slot. GUESS.
pub static HATZEGOPTERYX_WING: PartDef = PartDef {
    extra: &[Leap(4, 5), Flies(4)],
    point_bonus: 0.5,
    ..bare_leg("hatzegopteryx giant wing", 9, 3, 22.0, 1.0)
};
pub static HATZEGOPTERYX_LEG: PartDef = leg("hatzegopteryx hind leg", 7, 2, 14.5, 0.5);
pub static HATZEGOPTERYX_FOOT: PartDef = foot("hatzegopteryx foot", 3, 1, sharp("claw", 1, 1, 1), 0.10);

pub fn hatzegopteryx(ids: &mut IdGen) -> Body {
    let limbs = [
        (&HATZEGOPTERYX_WING, None, Lower),
        (&HATZEGOPTERYX_WING, None, Lower),
        (&HATZEGOPTERYX_LEG, Some(&HATZEGOPTERYX_FOOT), Lower),
        (&HATZEGOPTERYX_LEG, Some(&HATZEGOPTERYX_FOOT), Lower),
    ];
    assemble_necked(
        ids,
        &HATZEGOPTERYX_HEAD,
        None,
        &HATZEGOPTERYX_TORSO,
        &limbs,
        &[(&HATZEGOPTERYX_BEAK, Holder::Head)],
    )
}

// ---- Dunkleosteus: t4, size 4. An armoured fish with bone-plate jaws. Metal. ----

/// Bone-plate jaws: the bite ignores 1 armour; the armored head and its
/// plates give head armour 4. GUESS.
pub static DUNKLEOSTEUS_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    armored: true,
    point_bonus: 1.0,
    ..head("dunkleosteus bone-plate head", DI3_HEAD_1X, 16, 2, 5.0, 7, sharp("shear", 4, 6, 2))
};
/// Head plates: hits on the head deal 3 less. GUESS.
pub static DUNKLEOSTEUS_PLATES: PartDef = extra("dunkleosteus head plates", 6, 2, &[Protection(3)], 1.0);
pub static DUNKLEOSTEUS_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("dunkleosteus torso", 56, 4, DI3_TORSO_2X, 25) };
/// Fins: slow on land (speed 82 with four). No end slot. GUESS.
pub static DUNKLEOSTEUS_FIN: PartDef = PartDef { extra: &[Swims], ..bare_leg("dunkleosteus fin", 8, 2, 14.0, 0.3) };
/// Lateral line: it feels prey move in the water: +1 accuracy. GUESS.
pub static DUNKLEOSTEUS_LATERAL_LINE: PartDef = extra("dunkleosteus lateral line", 3, 1, &[Accuracy(1.0)], 0.0);
pub static DUNKLEOSTEUS_TAIL: PartDef =
    PartDef { extra: &[Swims], point_bonus: 1.0, ..di3_tail("dunkleosteus tail fin", 8, 2, blunt("slap", 2, 4, 2)) };

pub fn dunkleosteus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &DUNKLEOSTEUS_HEAD,
        None,
        &DUNKLEOSTEUS_TORSO,
        &four_legs(&DUNKLEOSTEUS_FIN, None),
        &[
            (&DUNKLEOSTEUS_PLATES, Holder::Head),
            (&DUNKLEOSTEUS_LATERAL_LINE, Holder::Torso),
            (&DUNKLEOSTEUS_TAIL, Holder::Torso),
        ],
    )
}

// ---- Shantungosaurus: t4, size 4. The largest duckbill. Wood. ----

pub static SHANTUNGOSAURUS_HEAD: PartDef =
    head("shantungosaurus duck-bill head", DI3_HEAD_1X, 18, 2, 5.0, 8, blunt("bill", 2, 3, 2));
/// Flat bill crest: +1 vision. GUESS.
pub static SHANTUNGOSAURUS_CREST: PartDef = extra("shantungosaurus flat crest", 3, 1, &[Vision(1)], 0.0);
pub static SHANTUNGOSAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("shantungosaurus torso", 34, 4, DI3_TORSO_1X, 35) };
pub static SHANTUNGOSAURUS_LEG: PartDef = leg("shantungosaurus pillar leg", 10, 3, 20.0, 0.2);
/// Stomping foot: each stomp knocks the target back a tile. GUESS.
pub static SHANTUNGOSAURUS_FOOT: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..foot("shantungosaurus stomping foot", 5, 2, blunt("stomp", 1, 1, 2), 0.10)
};
/// Huge tail: hits every adjacent tile (sweep). GUESS.
pub static SHANTUNGOSAURUS_TAIL: PartDef =
    PartDef { attack: blunt("swipe", 1, 1, 2), ..extra("shantungosaurus huge tail", 10, 2, &[Sweep], 1.5) };

pub fn shantungosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &SHANTUNGOSAURUS_HEAD,
        None,
        &SHANTUNGOSAURUS_TORSO,
        &four_legs(&SHANTUNGOSAURUS_LEG, Some(&SHANTUNGOSAURUS_FOOT)),
        &[(&SHANTUNGOSAURUS_CREST, Holder::Head), (&SHANTUNGOSAURUS_TAIL, Holder::Torso)],
    )
}

// ======================= Power t5 (size 5) =======================

// ---- Carcharodontosaurus: t5, size 5. Shark teeth, heavy bleeding. ----

pub static CARCHARODONTOSAURUS_HEAD: PartDef =
    head("carcharodontosaurus shark-toothed head", DI3_HEAD_1X, 24, 3, 5.0, 9, sharp("bite", 3, 6, 3));
/// Shark teeth: its sharp bites may bleed hard (60%: bleed 2 for 4
/// turns). Metal. GUESS.
pub static SHARK_TEETH: PartDef = di3_bleeding_teeth("carcharodontosaurus shark teeth", 3, DI3_BITE_HEAVY);
pub static CARCHARODONTOSAURUS_TORSO: PartDef = torso("carcharodontosaurus torso", 70, 5, DI3_TORSO_1X, 30);
pub static CARCHARODONTOSAURUS_LEG: PartDef = leg("carcharodontosaurus leg", 13, 3, 30.0, 0.4);
pub static CARCHARODONTOSAURUS_FOOT: PartDef = foot("carcharodontosaurus foot", 5, 2, blunt("stomp", 1, 1, 2), 0.10);
/// Short arms (size 2): no attack.
pub static CARCHARODONTOSAURUS_ARM: PartDef =
    limb("carcharodontosaurus short arm", Upper, 5, 2, false, 0.5, (0.0, 3.0, 0.0));
pub static CARCHARODONTOSAURUS_TAIL: PartDef = di3_tail("carcharodontosaurus tail", 9, 2, blunt("swipe", 1, 1, 2));

pub fn carcharodontosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &CARCHARODONTOSAURUS_HEAD,
        None,
        &CARCHARODONTOSAURUS_TORSO,
        &biped_legs_first(&CARCHARODONTOSAURUS_LEG, Some(&CARCHARODONTOSAURUS_FOOT), &CARCHARODONTOSAURUS_ARM, None),
        &[(&SHARK_TEETH, Holder::Head), (&CARCHARODONTOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Kronosaurus: t5, size 5. A giant sea reptile that swallows. Water. ----

/// Crushing jaws: the bite ignores 1 armour. GUESS.
pub static KRONOSAURUS_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("kronosaurus huge head", DI3_HEAD_1X, 28, 3, 5.0, 8, sharp("bite", 5, 9, 3))
};
/// Jaw muscles: +1 accuracy (a sure, crushing bite). GUESS.
pub static KRONOSAURUS_JAW_MUSCLES: PartDef = extra("kronosaurus jaw muscles", 4, 1, &[Accuracy(1.0)], 0.0);
pub static KRONOSAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("kronosaurus torso", 76, 5, DI3_TORSO_2X, 30) };
/// Gullet: a bite on a size 1-2 target swallows it into the torso: 3
/// damage a turn until the torso is cut. GUESS.
pub static KRONOSAURUS_GULLET: PartDef = extra("kronosaurus gullet", 5, 2, &[Swallow { damage: 3, max_size: 2 }], 1.0);
/// Flippers: slow on land (speed 73 with four at size 5). No end slot.
/// GUESS.
pub static KRONOSAURUS_FLIPPER: PartDef =
    PartDef { extra: &[Swims], ..bare_leg("kronosaurus flipper", 12, 3, 14.0, 0.2) };
pub static KRONOSAURUS_TAIL: PartDef =
    PartDef { point_bonus: 1.0, ..di3_tail("kronosaurus tail", 9, 2, blunt("slap", 2, 4, 2)) };

pub fn kronosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &KRONOSAURUS_HEAD,
        None,
        &KRONOSAURUS_TORSO,
        &four_legs(&KRONOSAURUS_FLIPPER, None),
        &[
            (&KRONOSAURUS_JAW_MUSCLES, Holder::Head),
            (&KRONOSAURUS_GULLET, Holder::Torso),
            (&KRONOSAURUS_TAIL, Holder::Torso),
        ],
    )
}

// ---- Titanoboa: t5, size 5. A giant constrictor. Water. ----

pub static TITANOBOA_HEAD: PartDef = head("titanoboa head", DI3_HEAD_1X, 28, 3, 5.0, 8, sharp("bite", 6, 9, 3));
/// Front coils: the segment behind the head; it holds the rear coils and
/// the constricting coils. Water (it lives in rivers). GUESS.
pub static TITANOBOA_FRONT: PartDef =
    PartDef { element: Some(Element::Water), ..torso("titanoboa front coils", 70, 5, DI3_FRONT_COILS, 30) };
/// Rear coils: the back half, with the muscles that move it. GUESS.
pub static TITANOBOA_REAR: PartDef = torso("titanoboa rear coils", 56, 5, DI3_REAR_COILS, 20);
/// Constricting coils: squeezes with every bump; a hit holds the target,
/// which takes 4 a turn while held. GUESS.
pub static TITANOBOA_COILS: PartDef = PartDef {
    attack: blunt("squeeze", 3, 6, 3),
    ..extra("titanoboa constricting coils", 8, 3, &[Grab { damage: 4 }], 1.5)
};
/// Undulating muscles: a legless body crawls; these add +30 speed (speed
/// 70). GUESS.
pub static TITANOBOA_MUSCLES: PartDef = extra("titanoboa undulating muscles", 8, 3, &[Speed(30.0)], 2.0);

pub fn titanoboa(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&TITANOBOA_HEAD, None, Lower),
            (&TITANOBOA_FRONT, Some(0), Lower),
            (&TITANOBOA_REAR, Some(1), Lower),
            (&HEAT_PITS, Some(0), Lower),
            (&TITANOBOA_COILS, Some(1), Lower),
            (&TITANOBOA_MUSCLES, Some(2), Lower),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Species;

    /// Each species, its glyph, size class and bold.
    const DI3_SPECIES: [(Species, char, i32, bool); 20] = [
        (Species::Archaeopteryx, 'a', 1, false),
        (Species::Eoraptor, 'e', 2, false),
        (Species::Microceratus, 'm', 1, false),
        (Species::Sinornithosaurus, 's', 2, false),
        (Species::Masiakasaurus, 'm', 2, false),
        (Species::Dimetrodon, 'd', 3, false),
        (Species::Ichthyosaurus, 'i', 3, false),
        (Species::Corythosaurus, 'c', 3, false),
        (Species::Yutyrannus, 'Y', 4, false),
        (Species::Majungasaurus, 'M', 4, false),
        (Species::Pachyrhinosaurus, 'P', 4, false),
        (Species::Tanystropheus, 't', 3, false),
        (Species::Concavenator, 'C', 4, false),
        (Species::Sarcosuchus, 'S', 4, false),
        (Species::Hatzegopteryx, 'H', 4, false),
        (Species::Dunkleosteus, 'D', 4, false),
        (Species::Shantungosaurus, 'S', 4, false),
        (Species::Carcharodontosaurus, 'C', 5, true),
        (Species::Kronosaurus, 'K', 5, true),
        (Species::Titanoboa, 'T', 5, true),
    ];

    #[test]
    fn di3_species_build_with_extras_glyphs_and_sizes() {
        for (s, glyph, size, bold) in DI3_SPECIES {
            let b = s.body(&mut IdGen::default());
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}: no extra", s.name());
            assert!(!b.attacks().is_empty(), "{}: no attack", s.name());
            assert_eq!(s.glyph(), glyph, "{}", s.name());
            assert_eq!(b.size_class(), size, "{}", s.name());
            assert_eq!(s.bold(), bold, "{}", s.name());
            assert_eq!(s.group(), crate::creatures::roster::Group::Dinosaur, "{}", s.name());
            assert_eq!(b.intelligence_tier(), 1, "{}: animal mind", s.name());
            for p in &b.parts {
                assert!(part_index(p.def).is_some(), "{}: {} not in ALL_PARTS", s.name(), p.name());
            }
        }
    }

    #[test]
    fn di3_listed_extras_are_where_the_list_puts_them() {
        let mut ids = IdGen::default();
        let has = |b: &Body, e: ExtraEffect| b.parts.iter().any(|p| p.def.extra.contains(&e));
        // Grabbing bites, bone-crushers, sweeps, swallow, constriction.
        assert!(has(&yutyrannus(&mut ids), Grab { damage: 0 }));
        assert!(has(&majungasaurus(&mut ids), Grab { damage: 1 }));
        assert!(has(&sarcosuchus(&mut ids), Grab { damage: 0 }) && has(&sarcosuchus(&mut ids), Sweep));
        assert!(has(&titanoboa(&mut ids), Grab { damage: 4 }));
        for b in [hatzegopteryx(&mut ids), dunkleosteus(&mut ids), kronosaurus(&mut ids)] {
            assert!(has(&b, BoneCrusher(1)));
        }
        assert!(has(&kronosaurus(&mut ids), Swallow { damage: 3, max_size: 2 }));
        assert!(has(&corythosaurus(&mut ids), Sweep) && has(&shantungosaurus(&mut ids), Sweep));
        assert!(has(&shantungosaurus(&mut ids), Knockback(1)));
        // Leaps and charges.
        assert_eq!(concavenator(&mut ids).leap(), Some((3, 5)));
        assert_eq!(hatzegopteryx(&mut ids).leap(), Some((4, 5)));
        assert_eq!(pachyrhinosaurus(&mut ids).charge_bonus(), 3);
        assert!(pachyrhinosaurus(&mut ids).charge_knocks_back());
        // Basking regeneration, the honk, the bite statuses.
        assert!(has(&dimetrodon(&mut ids), WhenStill(&RegenEvery(1, 2))));
        assert!(has(&corythosaurus(&mut ids), Burst(2, 10, Inflict::new(Frightened, 30, 2))));
        assert!(has(&sinornithosaurus(&mut ids), BiteInflict(Inflict::new(Poison, 1, 3).with_chance(50))));
        for (b, bleed) in [
            (masiakasaurus(&mut ids), DI3_BLEED_LIGHT),
            (dimetrodon(&mut ids), DI3_BLEED_LIGHT),
            (concavenator(&mut ids), DI3_BLEED_MID),
            (carcharodontosaurus(&mut ids), DI3_BLEED_HEAVY),
        ] {
            let teeth = b.parts.iter().find(|p| p.def.extra.contains(&BiteInflict(bleed))).expect("bleeding teeth");
            assert_eq!(teeth.def.element, Some(Element::Metal), "only Metal bleeds");
        }
        // Tanystropheus bites from 2 tiles.
        let t = tanystropheus(&mut ids);
        let shots = t.ranged_attacks();
        assert_eq!(shots.len(), 1);
        assert!(t.parts.iter().any(|p| p
            .def
            .ranged
            .as_ref()
            .is_some_and(|r| r.range.max == 2 && r.kind == DamageType::Sharp)));
        // Slow on land: fins and flippers, no leap.
        for b in [ichthyosaurus(&mut ids), dunkleosteus(&mut ids), kronosaurus(&mut ids)] {
            assert!(b.speed() <= 90, "{}", b.speed());
            assert_eq!(b.leap(), None);
        }
        // The titanoboa moves on its muscles, not a slithering torso.
        let boa = titanoboa(&mut ids);
        assert!(boa.parts.iter().all(|p| p.def.lower_speed == 0.0));
        assert!(boa.speed() >= 65, "{}", boa.speed());
        // Head armour: microceratus 1, pachyrhinosaurus 2, dunkleosteus 4.
        assert!(has(&microceratus(&mut ids), Protection(1)));
        assert!(PACHYRHINOSAURUS_HEAD.armored && NASAL_BOSS.extra.contains(&Protection(1)));
        assert!(DUNKLEOSTEUS_HEAD.armored && DUNKLEOSTEUS_PLATES.extra.contains(&Protection(3)));
        // Big eyes.
        assert!(has(&ichthyosaurus(&mut ids), Vision(4)));
    }
}
