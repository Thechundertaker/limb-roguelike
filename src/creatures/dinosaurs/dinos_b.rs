//! Creature batch 2, dinosaurs of power tiers 4 and 5 (handoff
//! creature-batch2-handoff.md, list in notes/creature-batch2-list.md):
//! twelve size 4 dinosaurs at t4, nine size 5 and the size 4 Amargasaurus
//! at t5. Bodies are head-rooted like every animal: index 0 the head, then
//! (the long-necked ones) a structural neck that holds the neck's extras,
//! then the torso, its limbs, their end pieces and the extras. Pterosaurs
//! and sea reptiles move with leap as well as flying and swimming, and
//! the leap sits on the limbs that do it (wings, flippers, a swimming
//! tail). Every walking leg has a foot slot; a wing has no end slot.
//!
//! Effects on an attacking part itself (bleed on a bite, knockback on a
//! club, Grab, Sweep, BoneCrusher) sit in that part's own `extra` list,
//! since they apply to that part's own attack (`effects_a::own_effects`).
//! Size 4-5 bodies overperform (every limb joins a bump), so limb damage
//! stays low and the weight is in HP and the head. Every number is a
//! GUESS, tuned with `SIM_ONLY=... cargo test --release sim_only`.

use crate::body::*;
use crate::creatures::parts::*;
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

// Slot layouts: a head holds its torso (or neck) and its extras; a torso
// keeps the usual empty head slot, four limbs and its extras.
const DINOB_HEAD_0X: &[Category] = &[S];
const DINOB_HEAD_1X: &[Category] = &[S, X];
const DINOB_HEAD_2X: &[Category] = &[S, X, X];
const DINOB_TORSO_0X: &[Category] = &[H, L, L, L, L];
const DINOB_TORSO_1X: &[Category] = &[H, L, L, L, L, X];
const DINOB_TORSO_2X: &[Category] = &[H, L, L, L, L, X, X];
const DINOB_TORSO_3X: &[Category] = &[H, L, L, L, L, X, X, X];
/// Amargasaurus's spined neck: holds the torso and its two spine extras.
const DINOB_NECK_SLOTS: &[Category] = &[S, X, X];
/// A plain long neck: holds the torso.
const DINOB_NECK_0X: &[Category] = &[S];
/// A long neck that holds the torso and one extra.
const DINOB_NECK_1X: &[Category] = &[S, X];

// ---- Long necks and small heads ----
//
// One model for every long neck: a structural part between head and
// torso. Cutting it through drops the body. It pulls hits off the head
// (`DINOB_NECK_REDIRECT`, doubled for hits on the head), and the neck's
// own extras (treetop neck, snake neck, the amargasaurus's spines) hang
// on it. The heads at the end are small: one HP band, 10 to 14 by body
// size, with the bulk in the neck. A neck's redirect stays below its
// torso's, so the torso is still the part that pulls other hits. Every
// number is a GUESS, set with `sim_only` to keep each species in its tier.

/// A plain long neck's redirect: 40% of hits on the head land on it.
const DINOB_NECK_REDIRECT: i32 = 20;
/// The argentinosaurus's thicker neck: 60% of hits on the head.
const ARGENTINOSAURUS_NECK_REDIRECT: i32 = 30;
const AMARGASAURUS_HEAD_HP: i32 = 10;
const ELASMOSAURUS_HEAD_HP: i32 = 12;
const DIPLODOCUS_HEAD_HP: i32 = 12;
const BRACHIOSAURUS_HEAD_HP: i32 = 14;
const ARGENTINOSAURUS_HEAD_HP: i32 = 14;
const QUETZALCOATLUS_NECK_HP: i32 = 16;
const ELASMOSAURUS_NECK_HP: i32 = 24;
const DIPLODOCUS_NECK_HP: i32 = 26;
const BRACHIOSAURUS_NECK_HP: i32 = 26;
const ARGENTINOSAURUS_NECK_HP: i32 = 40;

// ---- Shared dinosaur parts ----

/// A theropod's stiff tail, held out for balance: +1 accuracy.
pub static DINOB_BALANCING_TAIL: PartDef = extra("theropod balancing tail", 6, 2, &[Accuracy(1.0)], 0.0);
/// A horned dinosaur's short thick tail, the counterweight to its heavy
/// head: +1 accuracy.
pub static DINOB_CERATOPSIAN_TAIL: PartDef = extra("ceratopsian counterweight tail", 6, 2, &[Accuracy(1.0)], 0.0);
/// A big two-legged dinosaur's foot: no attack (size 4-5 limb damage
/// stays low).
pub static DINOB_THREE_TOED_FOOT: PartDef = foot("three-toed dinosaur foot", 5, 2, None, 0.10);
/// An armoured dinosaur's broad foot: no attack (the club tail does the
/// hitting).
pub static DINOB_BROAD_FOOT: PartDef = foot("broad dinosaur foot", 5, 2, None, 0.10);
/// A sauropod's or ceratopsian's broad foot: a light stomp.
pub static DINOB_STOMPING_FOOT: PartDef = foot("dinosaur stomping foot", 5, 2, blunt("stomp", 1, 2, 2), 0.10);
/// A sea reptile's flipper: slow on land, but a stroke of the flippers
/// lunges (leaps) 2 tiles every 3 turns. Flippers don't stack. Water.
pub static DINOB_FLIPPER: PartDef = PartDef {
    element: Some(Element::Water),
    extra: &[Leap(2, 3), Swims],
    point_bonus: 0.5,
    ..bare_leg("plesiosaur flipper", 8, 2, 12.0, 0.5)
};

// ===================== Power t4 (size 4) =====================

// ---- Utahraptor: t4 predator. A heavy raptor that pounces. ----

pub static UTAHRAPTOR_HEAD: PartDef = head("utahraptor head", DINOB_HEAD_0X, 13, 2, 6.0, 9, sharp("bite", 3, 5, 2));
pub static UTAHRAPTOR_TORSO: PartDef = torso("utahraptor feathered torso", 28, 4, DINOB_TORSO_1X, 25);
/// The legs pounce: a leap of 3 tiles every 4 turns (it sat on a "raptor
/// haunches" extra until the consistency audit, finding 27: the leap is
/// on the limbs that leap).
pub static UTAHRAPTOR_LEG: PartDef =
    PartDef { extra: &[Leap(3, 4)], point_bonus: 0.5, ..leg("utahraptor pouncing leg", 9, 2, 30.0, 1.0) };
/// Sickle claw foot: a sharp slash. No bleed: only Metal sources inflict
/// Bleed (elemental damage, Chig F5).
pub static UTAHRAPTOR_SICKLE_FOOT: PartDef =
    PartDef { point_bonus: 0.5, ..foot("utahraptor sickle claw foot", 5, 1, sharp("slash", 2, 3, 1), 0.15) };
pub static UTAHRAPTOR_ARM: PartDef = limb("utahraptor feathered arm", Upper, 6, 1, true, 1.0, (0.0, 8.0, 0.3));
/// A claw, not a hand: it holds no gear.
pub static UTAHRAPTOR_HAND: PartDef = hand("utahraptor claw", 3, 1, sharp("claw", 1, 2, 1), 0.10, 0);

pub fn utahraptor(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &UTAHRAPTOR_HEAD,
        None,
        &UTAHRAPTOR_TORSO,
        &biped_legs_first(&UTAHRAPTOR_LEG, Some(&UTAHRAPTOR_SICKLE_FOOT), &UTAHRAPTOR_ARM, Some(&UTAHRAPTOR_HAND)),
        &[(&DINOB_BALANCING_TAIL, Holder::Torso)],
    )
}

// ---- Allosaurus: t4 predator. A hatchet jaw and a big appetite. ----

/// Hatchet jaw: a sharp bite. No bleed: only Metal sources inflict Bleed
/// (elemental damage, Chig F5).
pub static ALLOSAURUS_HEAD: PartDef = PartDef {
    point_bonus: 0.5,
    ..head("allosaurus hatchet-jaw head", DINOB_HEAD_1X, 20, 2, 5.0, 8, sharp("bite", 3, 6, 2))
};
/// Brow horns: bony ridges over the eyes take 1 off every hit on the head.
pub static ALLOSAURUS_HORNS: PartDef = extra("allosaurus brow horns", 3, 1, &[Protection(1)], 0.0);
pub static ALLOSAURUS_TORSO: PartDef = torso("allosaurus torso", 42, 4, DINOB_TORSO_2X, 25);
pub static ALLOSAURUS_LEG: PartDef = leg("allosaurus leg", 10, 2, 25.5, 0.5);
pub static ALLOSAURUS_ARM: PartDef = limb("allosaurus arm", Upper, 6, 1, true, 1.0, (0.0, 6.0, 0.2));
/// A claw, not a hand: it holds no gear.
pub static ALLOSAURUS_CLAW: PartDef = hand("allosaurus three-fingered claw", 3, 1, sharp("claw", 1, 2, 1), 0.10, 0);
/// A heavy tail that swipes with every bump.
pub static ALLOSAURUS_TAIL: PartDef =
    PartDef { attack: blunt("swipe", 1, 1, 2), ..extra("allosaurus tail", 7, 2, &[], 0.5) };
/// Gorge: heals 3 HP per kill or part torn off.
pub static ALLOSAURUS_GORGE: PartDef = extra("gorging gullet", 3, 1, &[Feed(3)], 1.0);

pub fn allosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &ALLOSAURUS_HEAD,
        None,
        &ALLOSAURUS_TORSO,
        &biped_legs_first(&ALLOSAURUS_LEG, Some(&DINOB_THREE_TOED_FOOT), &ALLOSAURUS_ARM, Some(&ALLOSAURUS_CLAW)),
        &[(&ALLOSAURUS_HORNS, Holder::Head), (&ALLOSAURUS_GORGE, Holder::Torso), (&ALLOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Carnotaurus: t4 predator. A fast horned charger with stub arms. ----

pub static CARNOTAURUS_HEAD: PartDef =
    head("carnotaurus bull-horned head", DINOB_HEAD_1X, 18, 2, 5.0, 8, blunt("butt", 3, 5, 2));
pub static CARNOTAURUS_TORSO: PartDef = torso("carnotaurus torso", 44, 4, DINOB_TORSO_1X, 25);
/// Long thighs: speed 130 (with the feet).
pub static CARNOTAURUS_LEG: PartDef = leg("carnotaurus long-thighed leg", 11, 2, 42.7, 0.8);
/// Stub arms: no attack.
pub static CARNOTAURUS_ARM: PartDef = limb("carnotaurus stub arm", Upper, 3, 1, false, 0.2, (0.0, 2.0, 0.0));
/// Bull horns: a charge hits 4 harder and knocks the target back.
pub static CARNOTAURUS_HORNS: PartDef = extra("carnotaurus brow horns", 5, 1, &[Charge(4), ChargeKnockback], 1.0);

pub fn carnotaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &CARNOTAURUS_HEAD,
        None,
        &CARNOTAURUS_TORSO,
        &biped_legs_first(&CARNOTAURUS_LEG, Some(&DINOB_THREE_TOED_FOOT), &CARNOTAURUS_ARM, None),
        &[(&CARNOTAURUS_HORNS, Holder::Head), (&DINOB_BALANCING_TAIL, Holder::Torso)],
    )
}

// ---- Stegosaurus: t4 neutral. Plates, and a tail that sweeps. ----

pub static STEGOSAURUS_HEAD: PartDef =
    head("stegosaurus tiny head", DINOB_HEAD_0X, 13, 1, 4.0, 6, sharp("nip", 1, 1, 1));
pub static STEGOSAURUS_TORSO: PartDef = torso("stegosaurus plated torso", 64, 4, DINOB_TORSO_2X, 15);
pub static STEGOSAURUS_LEG: PartDef = leg("stegosaurus leg", 10, 2, 18.0, 0.3);
pub static STEGOSAURUS_FOOT: PartDef = foot("stegosaurus foot", 4, 2, blunt("stomp", 1, 1, 2), 0.10);
/// Back plates: the torso pulls 15% more hits onto itself and the plates
/// take 2 off every hit on it.
pub static STEGOSAURUS_PLATES: PartDef = extra("stegosaurus back plates", 8, 3, &[Redirect(15), Protection(2)], 1.0);
/// Thagomizer: a spiked tail that hits every adjacent tile (sweep).
pub static THAGOMIZER: PartDef =
    PartDef { attack: sharp("spike", 2, 3, 2), ..extra("thagomizer tail", 8, 2, &[Sweep], 1.5) };

pub fn stegosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &STEGOSAURUS_HEAD,
        None,
        &STEGOSAURUS_TORSO,
        &four_legs(&STEGOSAURUS_LEG, Some(&STEGOSAURUS_FOOT)),
        &[(&STEGOSAURUS_PLATES, Holder::Torso), (&THAGOMIZER, Holder::Torso)],
    )
}

// ---- Euoplocephalus: t4 neutral. Armour all over and a club tail. ----

pub static EUOPLOCEPHALUS_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("euoplocephalus armoured head", DINOB_HEAD_1X, 13, 2, 5.0, 6, blunt("butt", 1, 2, 2))
};
pub static EUOPLOCEPHALUS_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("euoplocephalus plated torso", 42, 4, DINOB_TORSO_1X, 25) };
pub static EUOPLOCEPHALUS_LEG: PartDef = leg("euoplocephalus short leg", 9, 2, 14.55, 0.2);
/// Club tail: knocks the target back 2 tiles, 25% stun.
/// Point bonus 1.0 (was 1.5): the 3-5 club, knockback 2, armour; the formula prices the stun.
pub static EUOPLOCEPHALUS_CLUB: PartDef = PartDef {
    attack: blunt("club", 3, 5, 2),
    armored: true,
    ..extra(
        "euoplocephalus club tail",
        8,
        2,
        &[Knockback(2), StrikeInflict(Inflict::new(Stun, 0, 1).with_chance(25))],
        1.0,
    )
};
/// Bony eyelids: 3 off every hit on the head.
pub static BONY_EYELIDS: PartDef = extra("bony eyelids", 3, 1, &[Protection(3)], 1.0);

pub fn euoplocephalus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &EUOPLOCEPHALUS_HEAD,
        None,
        &EUOPLOCEPHALUS_TORSO,
        &four_legs(&EUOPLOCEPHALUS_LEG, Some(&DINOB_BROAD_FOOT)),
        &[(&BONY_EYELIDS, Holder::Head), (&EUOPLOCEPHALUS_CLUB, Holder::Torso)],
    )
}

// ---- Therizinosaurus: t4 neutral. Pot-bellied, with scythe claws. ----

pub static THERIZINOSAURUS_HEAD: PartDef =
    head("therizinosaurus beaked head", DINOB_HEAD_0X, 15, 1, 5.0, 8, sharp("peck", 1, 2, 1));
pub static THERIZINOSAURUS_TORSO: PartDef = torso("therizinosaurus pot-bellied torso", 46, 4, DINOB_TORSO_2X, 30);
pub static THERIZINOSAURUS_LEG: PartDef = leg("therizinosaurus leg", 10, 2, 23.5, 0.5);
pub static THERIZINOSAURUS_ARM: PartDef = limb("therizinosaurus long arm", Upper, 8, 2, true, 1.0, (0.0, 6.0, 0.3));
/// Scythe claws: a metre long. No bleed: only Metal sources inflict Bleed
/// (elemental damage, Chig F5).
pub static SCYTHE_CLAW: PartDef =
    PartDef { point_bonus: 0.5, ..hand("scythe claw", 5, 2, sharp("scythe", 2, 4, 2), 0.10, 0) };
/// Claw display: attackers hesitate 25%.
pub static CLAW_DISPLAY: PartDef = extra("claw display", 3, 1, &[Hesitate(25)], 0.5);

pub fn therizinosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &THERIZINOSAURUS_HEAD,
        None,
        &THERIZINOSAURUS_TORSO,
        &biped_legs_first(&THERIZINOSAURUS_LEG, Some(&DINOB_THREE_TOED_FOOT), &THERIZINOSAURUS_ARM, Some(&SCYTHE_CLAW)),
        &[(&CLAW_DISPLAY, Holder::Torso), (&DINOB_BALANCING_TAIL, Holder::Torso)],
    )
}

// ---- Baryonyx: t4 predator. A fish-eater that hooks its prey. ----

pub static BARYONYX_HEAD: PartDef =
    head("baryonyx croc-snouted head", DINOB_HEAD_1X, 22, 2, 5.0, 8, sharp("bite", 3, 6, 2));
pub static BARYONYX_TORSO: PartDef = torso("baryonyx torso", 43, 4, DINOB_TORSO_1X, 25);
pub static BARYONYX_LEG: PartDef = leg("baryonyx leg", 10, 2, 23.5, 0.5);
pub static BARYONYX_ARM: PartDef = limb("baryonyx arm", Upper, 7, 1, true, 1.0, (0.0, 6.0, 0.3));
/// Hook claw: its hit grabs and holds the target.
pub static BARYONYX_HOOK_CLAW: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..hand("baryonyx hooked thumb claw", 4, 1, sharp("hook", 1, 3, 1), 0.10, 0)
};
/// Fishing snout: heals 3 HP per kill or part torn off.
pub static FISHING_SNOUT: PartDef =
    PartDef { element: Some(Element::Water), ..extra("fishing snout", 3, 1, &[Feed(3)], 1.0) };

pub fn baryonyx(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &BARYONYX_HEAD,
        None,
        &BARYONYX_TORSO,
        &biped_legs_first(&BARYONYX_LEG, Some(&DINOB_THREE_TOED_FOOT), &BARYONYX_ARM, Some(&BARYONYX_HOOK_CLAW)),
        &[(&FISHING_SNOUT, Holder::Head), (&DINOB_BALANCING_TAIL, Holder::Torso)],
    )
}

// ---- Quetzalcoatlus: t4 predator. A giant pterosaur that walks on its wings. ----

pub static QUETZALCOATLUS_HEAD: PartDef =
    head("quetzalcoatlus stork-beak head", DINOB_HEAD_1X, 22, 2, 6.0, 12, sharp("stab", 4, 7, 2));
/// A long stiff neck between head and torso.
pub static QUETZALCOATLUS_NECK: PartDef =
    torso("quetzalcoatlus long neck", QUETZALCOATLUS_NECK_HP, 2, DINOB_NECK_0X, DINOB_NECK_REDIRECT);
pub static QUETZALCOATLUS_TORSO: PartDef = torso("quetzalcoatlus light torso", 44, 4, DINOB_TORSO_0X, 25);
/// Giant wing limbs: it walks on them, and they leap up to 6 tiles every
/// 5 turns (two wings don't stack). No end slot: nothing grows on a wing.
pub static QUETZALCOATLUS_WING: PartDef = PartDef {
    extra: &[Leap(6, 5), Flies(4)],
    point_bonus: 0.5,
    ..bare_leg("quetzalcoatlus giant wing", 9, 3, 22.0, 1.0)
};
/// 14.5 x 1.1 (the foot) keeps the speed it had with footless legs of 16.
pub static QUETZALCOATLUS_LEG: PartDef = leg("quetzalcoatlus hind leg", 7, 2, 14.5, 0.5);
/// A small hind foot: no attack.
pub static QUETZALCOATLUS_FOOT: PartDef = foot("quetzalcoatlus foot", 3, 1, None, 0.10);
/// Stork beak: +2 accuracy.
pub static STORK_BEAK: PartDef = extra("stork beak", 3, 1, &[Accuracy(2.0)], 0.0);

pub fn quetzalcoatlus(ids: &mut IdGen) -> Body {
    let limbs = [
        (&QUETZALCOATLUS_WING, None, Lower),
        (&QUETZALCOATLUS_WING, None, Lower),
        (&QUETZALCOATLUS_LEG, Some(&QUETZALCOATLUS_FOOT), Lower),
        (&QUETZALCOATLUS_LEG, Some(&QUETZALCOATLUS_FOOT), Lower),
    ];
    assemble_necked(
        ids,
        &QUETZALCOATLUS_HEAD,
        Some(&QUETZALCOATLUS_NECK),
        &QUETZALCOATLUS_TORSO,
        &limbs,
        &[(&STORK_BEAK, Holder::Head)],
    )
}

// ---- Elasmosaurus: t4 predator. A small head on a very long neck. ----

pub static ELASMOSAURUS_HEAD: PartDef =
    head("elasmosaurus small toothy head", DINOB_HEAD_0X, ELASMOSAURUS_HEAD_HP, 1, 6.0, 8, sharp("bite", 5, 7, 1));
/// The very long neck between head and torso; it holds the snake neck.
pub static ELASMOSAURUS_NECK: PartDef =
    torso("elasmosaurus long neck", ELASMOSAURUS_NECK_HP, 2, DINOB_NECK_1X, DINOB_NECK_REDIRECT);
pub static ELASMOSAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("elasmosaurus barrel torso", 56, 4, DINOB_TORSO_1X, 35) };
/// Snake neck (the neck's coiling muscle): +2 evasion.
pub static SNAKE_NECK: PartDef = extra("snake neck", 6, 2, &[Evasion(2.0)], 0.0);
/// A short tail that slaps with every bump.
pub static ELASMOSAURUS_TAIL: PartDef =
    PartDef { attack: blunt("slap", 1, 2, 1), ..extra("elasmosaurus short tail", 4, 1, &[], 0.5) };

pub fn elasmosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &ELASMOSAURUS_HEAD,
        Some(&ELASMOSAURUS_NECK),
        &ELASMOSAURUS_TORSO,
        &four_legs(&DINOB_FLIPPER, None),
        &[(&SNAKE_NECK, Holder::Neck), (&ELASMOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Styracosaurus: t4 neutral. Nose horn and a spiked frill. ----

pub static STYRACOSAURUS_HEAD: PartDef =
    head("styracosaurus head", DINOB_HEAD_2X, 12, 2, 5.0, 7, sharp("gore", 1, 3, 2));
pub static STYRACOSAURUS_TORSO: PartDef = torso("styracosaurus torso", 56, 4, DINOB_TORSO_1X, 25);
pub static STYRACOSAURUS_LEG: PartDef = leg("styracosaurus leg", 10, 2, 20.0, 0.3);
pub static STYRACOSAURUS_FOOT: PartDef = foot("styracosaurus foot", 4, 2, blunt("stomp", 1, 1, 2), 0.10);
/// Spiked frill: 2 off every hit on the head, and attackers hesitate 30%.
pub static SPIKED_FRILL: PartDef = extra("spiked frill", 6, 2, &[Protection(2), Hesitate(30)], 1.0);
/// Nose horn: a charge hits 3 harder and knocks the target back.
pub static NOSE_HORN: PartDef = extra("nose horn", 5, 1, &[Charge(3), ChargeKnockback], 1.0);

pub fn styracosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &STYRACOSAURUS_HEAD,
        None,
        &STYRACOSAURUS_TORSO,
        &four_legs(&STYRACOSAURUS_LEG, Some(&STYRACOSAURUS_FOOT)),
        &[(&SPIKED_FRILL, Holder::Head), (&NOSE_HORN, Holder::Head), (&DINOB_CERATOPSIAN_TAIL, Holder::Torso)],
    )
}

// ---- Maiasaura: t4 neutral. A nesting mother that gets angry. ----

pub static MAIASAURA_HEAD: PartDef =
    head("maiasaura duck-bill head", DINOB_HEAD_0X, 22, 2, 5.0, 8, blunt("butt", 2, 4, 2));
pub static MAIASAURA_TORSO: PartDef = torso("maiasaura torso", 60, 4, DINOB_TORSO_3X, 35);
pub static MAIASAURA_LEG: PartDef = leg("maiasaura leg", 10, 2, 21.8, 0.4);
pub static MAIASAURA_ARM: PartDef = limb("maiasaura arm", Upper, 6, 1, false, 1.0, (0.0, 8.0, 0.2));
/// A thick tail that swipes with every bump.
pub static MAIASAURA_TAIL: PartDef =
    PartDef { attack: blunt("swipe", 3, 5, 2), ..extra("maiasaura thick tail", 8, 2, &[], 1.0) };
/// Nest mother: below 30% HP, 3 hatchlings scatter from it (once).
pub static NEST_MOTHER: PartDef =
    extra("nest mother", 3, 1, &[Brood { pct: 30, torso: false, young: crate::game::Species::Hatchling }], 0.5);
/// Herd anger: +40% damage (about +2) below half HP, the same as the
/// giganotosaurus's fury.
pub static HERD_ANGER: PartDef = extra("herd anger", 3, 1, &[WhenHurt(50, &Damage(0.4))], 1.0);

pub fn maiasaura(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &MAIASAURA_HEAD,
        None,
        &MAIASAURA_TORSO,
        &biped_legs_first(&MAIASAURA_LEG, Some(&DINOB_THREE_TOED_FOOT), &MAIASAURA_ARM, None),
        &[(&NEST_MOTHER, Holder::Torso), (&HERD_ANGER, Holder::Torso), (&MAIASAURA_TAIL, Holder::Torso)],
    )
}

// ---- Ceratosaurus: t4 predator. Blade teeth and a scute row. ----

/// Blade teeth: a sharp bite (no bleed: only Metal sources inflict Bleed,
/// Chig F5). The nose horn it is named for is part of the head.
pub static CERATOSAURUS_HEAD: PartDef = PartDef {
    point_bonus: 0.5,
    ..head("ceratosaurus nose-horned head", DINOB_HEAD_0X, 21, 2, 5.0, 8, sharp("bite", 4, 7, 2))
};
pub static CERATOSAURUS_TORSO: PartDef = torso("ceratosaurus torso", 46, 4, DINOB_TORSO_2X, 25);
pub static CERATOSAURUS_LEG: PartDef = leg("ceratosaurus leg", 10, 2, 25.5, 0.5);
pub static CERATOSAURUS_ARM: PartDef = limb("ceratosaurus short arm", Upper, 4, 1, false, 0.5, (0.0, 4.0, 0.1));
/// Back scutes: the first hit each turn deals 3 less.
pub static BACK_SCUTES: PartDef = extra("back scutes", 5, 2, &[FirstHitArmour(3)], 1.0);

pub fn ceratosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &CERATOSAURUS_HEAD,
        None,
        &CERATOSAURUS_TORSO,
        &biped_legs_first(&CERATOSAURUS_LEG, Some(&DINOB_THREE_TOED_FOOT), &CERATOSAURUS_ARM, None),
        &[(&BACK_SCUTES, Holder::Torso), (&DINOB_BALANCING_TAIL, Holder::Torso)],
    )
}

// ===================== Power t5 (size 5, Amargasaurus size 4) =====================

// ---- Tyrannosaurus: t5 predator. Bone-crushing jaws and a roar. ----

/// Bone-crusher jaws: the bite ignores 1 armour.
pub static TYRANNOSAURUS_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("tyrannosaurus massive head", DINOB_HEAD_1X, 22, 3, 5.0, 9, sharp("bite", 4, 7, 3))
};
pub static TYRANNOSAURUS_TORSO: PartDef = torso("tyrannosaurus torso", 70, 5, DINOB_TORSO_1X, 30);
pub static TYRANNOSAURUS_LEG: PartDef = leg("tyrannosaurus pillar leg", 14, 3, 30.0, 0.4);
pub static TYRANNOSAURUS_FOOT: PartDef = foot("tyrannosaurus foot", 6, 2, blunt("stomp", 1, 1, 2), 0.10);
/// Tiny arms: no attack.
pub static TYRANNOSAURUS_ARM: PartDef = limb("tyrannosaurus tiny arm", Upper, 3, 1, false, 0.2, (0.0, 2.0, 0.0));
pub static TYRANNOSAURUS_TAIL: PartDef =
    PartDef { attack: blunt("swipe", 1, 1, 2), ..extra("tyrannosaurus heavy tail", 10, 3, &[], 0.5) };
/// Roar: every 12 turns it frightens every hostile within 4 tiles for 3
/// turns (30% a turn to flee a step). A roar frightens; it doesn't
/// distract.
pub static TYRANNOSAURUS_ROAR: PartDef =
    extra("tyrannosaurus roar", 3, 1, &[Burst(4, 12, Inflict::new(Frightened, 30, 3))], 0.0);

pub fn tyrannosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &TYRANNOSAURUS_HEAD,
        None,
        &TYRANNOSAURUS_TORSO,
        &biped_legs_first(&TYRANNOSAURUS_LEG, Some(&TYRANNOSAURUS_FOOT), &TYRANNOSAURUS_ARM, None),
        &[(&TYRANNOSAURUS_ROAR, Holder::Head), (&TYRANNOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Triceratops: t5 neutral. Three horns and a great frill. ----

pub static TRICERATOPS_HEAD: PartDef =
    head("triceratops three-horned head", DINOB_HEAD_2X, 12, 3, 5.0, 7, sharp("gore", 2, 4, 3));
pub static TRICERATOPS_TORSO: PartDef = torso("triceratops torso", 74, 5, DINOB_TORSO_1X, 30);
pub static TRICERATOPS_LEG: PartDef = leg("triceratops leg", 13, 3, 22.0, 0.3);
/// Three horns: a charge hits 4 harder and knocks the target back.
pub static THREE_HORNS: PartDef = extra("three horns", 6, 2, &[Charge(4), ChargeKnockback], 1.0);
/// Great frill: 3 off every hit on the head.
pub static GREAT_FRILL: PartDef = extra("great frill", 8, 2, &[Protection(3)], 1.0);

pub fn triceratops(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &TRICERATOPS_HEAD,
        None,
        &TRICERATOPS_TORSO,
        &four_legs(&TRICERATOPS_LEG, Some(&DINOB_STOMPING_FOOT)),
        &[(&THREE_HORNS, Holder::Head), (&GREAT_FRILL, Holder::Head), (&DINOB_CERATOPSIAN_TAIL, Holder::Torso)],
    )
}

// ---- Ankylosaurus: t5 neutral. A walking fortress with a sweeping club. ----

pub static ANKYLOSAURUS_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("ankylosaurus low armoured head", DINOB_HEAD_0X, 22, 2, 5.0, 6, blunt("butt", 1, 2, 2))
};
pub static ANKYLOSAURUS_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("ankylosaurus plate-hide torso", 54, 5, DINOB_TORSO_2X, 35) };
pub static ANKYLOSAURUS_LEG: PartDef = leg("ankylosaurus stubby leg", 11, 2, 14.5, 0.2);
/// Plate hide: with the armored torso, hits on the torso deal 3 less.
pub static PLATE_HIDE: PartDef = extra("plate hide", 8, 3, &[Protection(2)], 0.5);
/// Club tail: hits every adjacent tile (sweep) and knocks back a tile.
pub static ANKYLOSAURUS_CLUB: PartDef = PartDef {
    attack: blunt("club", 2, 4, 3),
    armored: true,
    ..extra("ankylosaurus club tail", 10, 3, &[Sweep, Knockback(1)], 2.0)
};

pub fn ankylosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &ANKYLOSAURUS_HEAD,
        None,
        &ANKYLOSAURUS_TORSO,
        &four_legs(&ANKYLOSAURUS_LEG, Some(&DINOB_BROAD_FOOT)),
        &[(&PLATE_HIDE, Holder::Torso), (&ANKYLOSAURUS_CLUB, Holder::Torso)],
    )
}

// ---- Spinosaurus: t5 predator. A sail-backed river hunter. ----

/// Conical teeth: its bite grabs and holds the target.
pub static SPINOSAURUS_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("spinosaurus long croc jaw", DINOB_HEAD_0X, 30, 3, 5.0, 8, sharp("bite", 6, 8, 3))
};
pub static SPINOSAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("spinosaurus sail-backed torso", 62, 5, DINOB_TORSO_2X, 30) };
pub static SPINOSAURUS_LEG: PartDef = leg("spinosaurus short leg", 12, 2, 21.8, 0.3);
pub static SPINOSAURUS_ARM: PartDef = limb("spinosaurus arm", Upper, 8, 2, true, 1.0, (0.0, 6.0, 0.2));
pub static SPINOSAURUS_CLAW: PartDef = hand("spinosaurus hook claw", 4, 1, sharp("hook", 1, 3, 1), 0.10, 0);
/// Paddle tail: lunges (leaps) 2 tiles every 3 turns.
pub static PADDLE_TAIL: PartDef =
    PartDef { element: Some(Element::Water), ..extra("paddle tail", 8, 2, &[Leap(2, 3), Swims], 0.5) };
/// The great sail on its back warms it: heals 1 HP every 4 turns (the
/// ouranosaurus's smaller sail: every 5).
pub static SPINOSAURUS_SAIL: PartDef = extra("great sail back", 8, 3, &[RegenEvery(1, 4)], 0.5);

pub fn spinosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &SPINOSAURUS_HEAD,
        None,
        &SPINOSAURUS_TORSO,
        &biped_legs_first(&SPINOSAURUS_LEG, Some(&DINOB_THREE_TOED_FOOT), &SPINOSAURUS_ARM, Some(&SPINOSAURUS_CLAW)),
        &[(&SPINOSAURUS_SAIL, Holder::Torso), (&PADDLE_TAIL, Holder::Torso)],
    )
}

// ---- Giganotosaurus: t5 predator. Slicing jaws and fury. ----

/// Slicing jaw: a sharp bite. No bleed: only Metal sources inflict Bleed
/// (elemental damage, Chig F5).
pub static GIGANOTOSAURUS_HEAD: PartDef = PartDef {
    point_bonus: 0.5,
    ..head("giganotosaurus long slicing head", DINOB_HEAD_0X, 20, 3, 5.0, 9, sharp("bite", 3, 6, 3))
};
pub static GIGANOTOSAURUS_TORSO: PartDef = torso("giganotosaurus torso", 72, 5, DINOB_TORSO_2X, 30);
pub static GIGANOTOSAURUS_LEG: PartDef = leg("giganotosaurus leg", 13, 3, 30.0, 0.4);
pub static GIGANOTOSAURUS_FOOT: PartDef = foot("giganotosaurus foot", 5, 2, blunt("stomp", 1, 1, 2), 0.10);
pub static GIGANOTOSAURUS_ARM: PartDef = limb("giganotosaurus small arm", Upper, 4, 1, false, 0.5, (0.0, 3.0, 0.0));
pub static GIGANOTOSAURUS_TAIL: PartDef =
    PartDef { attack: blunt("swipe", 1, 1, 2), ..extra("giganotosaurus tail", 9, 2, &[], 0.5) };
/// Fury: +40% damage (about +2) below half HP, the same as the
/// maiasaura's herd anger.
pub static GIGANOTOSAURUS_FURY: PartDef = extra("giganotosaurus fury", 3, 1, &[WhenHurt(50, &Damage(0.4))], 1.0);

pub fn giganotosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &GIGANOTOSAURUS_HEAD,
        None,
        &GIGANOTOSAURUS_TORSO,
        &biped_legs_first(&GIGANOTOSAURUS_LEG, Some(&GIGANOTOSAURUS_FOOT), &GIGANOTOSAURUS_ARM, None),
        &[(&GIGANOTOSAURUS_FURY, Holder::Torso), (&GIGANOTOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Brachiosaurus: t5 neutral. Towering; its steps throw foes back. ----

pub static BRACHIOSAURUS_HEAD: PartDef =
    head("brachiosaurus small head", DINOB_HEAD_0X, BRACHIOSAURUS_HEAD_HP, 2, 4.0, 8, blunt("butt", 2, 3, 2));
/// The long neck between head and torso; it holds the treetop neck.
pub static BRACHIOSAURUS_NECK: PartDef =
    torso("brachiosaurus long neck", BRACHIOSAURUS_NECK_HP, 3, DINOB_NECK_1X, DINOB_NECK_REDIRECT);
pub static BRACHIOSAURUS_TORSO: PartDef = torso("brachiosaurus torso", 84, 5, DINOB_TORSO_1X, 35);
pub static BRACHIOSAURUS_LEG: PartDef = leg("brachiosaurus pillar leg", 15, 3, 22.0, 0.2);
/// Pillar legs: each stomp knocks the target back 2 tiles.
pub static BRACHIOSAURUS_FOOT: PartDef = PartDef {
    extra: &[Knockback(2)],
    point_bonus: 0.5,
    ..foot("brachiosaurus pillar foot", 6, 2, blunt("stomp", 1, 2, 2), 0.10)
};
/// Treetop neck (the neck's great reach): +6 vision.
pub static TREETOP_NECK: PartDef = extra("treetop neck", 10, 3, &[Vision(6)], 1.0);
/// A thick tail, held out for balance: +1 accuracy.
pub static BRACHIOSAURUS_TAIL: PartDef = extra("brachiosaurus thick tail", 10, 3, &[Accuracy(1.0)], 0.0);

pub fn brachiosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &BRACHIOSAURUS_HEAD,
        Some(&BRACHIOSAURUS_NECK),
        &BRACHIOSAURUS_TORSO,
        &four_legs(&BRACHIOSAURUS_LEG, Some(&BRACHIOSAURUS_FOOT)),
        &[(&TREETOP_NECK, Holder::Neck), (&BRACHIOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Diplodocus: t5 neutral. A whip tail that cracks like thunder. ----

pub static DIPLODOCUS_HEAD: PartDef =
    head("diplodocus small head", DINOB_HEAD_0X, DIPLODOCUS_HEAD_HP, 2, 4.0, 8, blunt("butt", 1, 2, 2));
/// The long neck between head and torso.
pub static DIPLODOCUS_NECK: PartDef =
    torso("diplodocus long neck", DIPLODOCUS_NECK_HP, 3, DINOB_NECK_0X, DINOB_NECK_REDIRECT);
pub static DIPLODOCUS_TORSO: PartDef = torso("diplodocus torso", 80, 5, DINOB_TORSO_1X, 35);
pub static DIPLODOCUS_LEG: PartDef = leg("diplodocus pillar leg", 14, 3, 22.0, 0.2);
/// Whip tail: lashes with every bump; every 8 turns its crack has a 35%
/// chance to stun each hostile within 2 tiles for a turn.
/// Point bonus 0.5 (was 1.5): the 1-3 lash; the formula prices the stun burst.
pub static DIPLODOCUS_WHIP_TAIL: PartDef = PartDef {
    attack: blunt("lash", 2, 3, 2),
    ..extra("diplodocus whip tail", 10, 3, &[Burst(2, 8, Inflict::new(Stun, 0, 1).with_chance(35))], 0.5)
};

pub fn diplodocus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &DIPLODOCUS_HEAD,
        Some(&DIPLODOCUS_NECK),
        &DIPLODOCUS_TORSO,
        &four_legs(&DIPLODOCUS_LEG, Some(&DINOB_STOMPING_FOOT)),
        &[(&DIPLODOCUS_WHIP_TAIL, Holder::Torso)],
    )
}

// ---- Argentinosaurus: t5 neutral. The biggest of all; the ground shakes. ----

pub static ARGENTINOSAURUS_HEAD: PartDef =
    head("argentinosaurus small head", DINOB_HEAD_0X, ARGENTINOSAURUS_HEAD_HP, 2, 4.0, 8, blunt("butt", 1, 2, 2));
/// The long neck between head and torso.
pub static ARGENTINOSAURUS_NECK: PartDef =
    torso("argentinosaurus long neck", ARGENTINOSAURUS_NECK_HP, 3, DINOB_NECK_0X, ARGENTINOSAURUS_NECK_REDIRECT);
pub static ARGENTINOSAURUS_TORSO: PartDef = torso("argentinosaurus torso", 110, 5, DINOB_TORSO_2X, 40);
/// Pillar legs, slow: speed 70.
pub static ARGENTINOSAURUS_LEG: PartDef = leg("argentinosaurus pillar leg", 16, 3, 11.5, 0.1);
/// Its own heavy foot: a 2-3 stomp (the damage its legs used to add to
/// the shared stomping foot; size 4-5 legs add none).
pub static ARGENTINOSAURUS_FOOT: PartDef = foot("argentinosaurus pillar foot", 6, 2, blunt("stomp", 1, 3, 2), 0.10);
/// Earthshake steps: hostile creatures within 2 tiles turn muddy (Earth:
/// Muddy 2, was Slow 20; GUESS).
pub static EARTHSHAKE_STEPS: PartDef = PartDef {
    element: Some(Element::Earth),
    ..extra("earthshake steps", 4, 2, &[Aura(2, Inflict::new(Muddy, 2, 1))], 0.0)
};
/// A long tail, held out for balance: +1 accuracy.
pub static ARGENTINOSAURUS_TAIL: PartDef = extra("argentinosaurus long tail", 10, 3, &[Accuracy(1.0)], 0.0);

pub fn argentinosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &ARGENTINOSAURUS_HEAD,
        Some(&ARGENTINOSAURUS_NECK),
        &ARGENTINOSAURUS_TORSO,
        &four_legs(&ARGENTINOSAURUS_LEG, Some(&ARGENTINOSAURUS_FOOT)),
        &[(&EARTHSHAKE_STEPS, Holder::Torso), (&ARGENTINOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Amargasaurus: t5 neutral (size 4). A spine fence on its neck. ----

pub static AMARGASAURUS_HEAD: PartDef =
    head("amargasaurus small head", DINOB_HEAD_0X, AMARGASAURUS_HEAD_HP, 2, 5.0, 8, blunt("butt", 1, 2, 2));
/// The spined neck sits between head and torso, on the same model as
/// every long neck (audit finding 28): hits on the head go to it at
/// double its redirect, which the spine fence raises from 40% to 60%.
pub static AMARGASAURUS_NECK: PartDef = torso("amargasaurus spined neck", 16, 3, DINOB_NECK_SLOTS, DINOB_NECK_REDIRECT);
pub static AMARGASAURUS_TORSO: PartDef = torso("amargasaurus torso", 56, 4, DINOB_TORSO_1X, 25);
pub static AMARGASAURUS_LEG: PartDef = leg("amargasaurus leg", 11, 2, 20.0, 0.3);
pub static AMARGASAURUS_FOOT: PartDef = foot("amargasaurus foot", 4, 2, blunt("stomp", 1, 1, 2), 0.10);
/// Neck spines: melee attackers take 1 sharp damage.
pub static NECK_SPINES: PartDef = extra("double neck spines", 6, 2, &[Thorns { damage: 1, sharp: true }], 0.5);
/// Spine fence: +10% redirect, so 60% of hits on the head go to the neck.
pub static SPINE_FENCE: PartDef = extra("spine fence", 5, 2, &[Redirect(10)], 0.0);
pub static AMARGASAURUS_WHIP_TAIL: PartDef =
    PartDef { attack: blunt("lash", 1, 2, 2), ..extra("amargasaurus whip tail", 8, 2, &[], 0.5) };

pub fn amargasaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &AMARGASAURUS_HEAD,
        Some(&AMARGASAURUS_NECK),
        &AMARGASAURUS_TORSO,
        &four_legs(&AMARGASAURUS_LEG, Some(&AMARGASAURUS_FOOT)),
        &[(&NECK_SPINES, Holder::Neck), (&SPINE_FENCE, Holder::Neck), (&AMARGASAURUS_WHIP_TAIL, Holder::Torso)],
    )
}

// ---- Mosasaurus: t5 predator. A sea monster's grip. ----

/// Throat teeth: its bite grabs and holds the target.
pub static MOSASAURUS_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("mosasaurus huge double-toothed head", DINOB_HEAD_0X, 32, 3, 5.0, 8, sharp("bite", 6, 9, 3))
};
pub static MOSASAURUS_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("mosasaurus torso", 76, 5, DINOB_TORSO_1X, 30) };
pub static MOSASAURUS_FLIPPER: PartDef =
    PartDef { extra: &[Swims], element: Some(Element::Water), ..bare_leg("mosasaurus flipper", 10, 2, 14.0, 0.4) };
/// Fluked tail: a mosasaur swims with its tail (the flippers steer), so
/// the tail lunges (leaps) 2 tiles every 3 turns, and slaps with every
/// bump.
pub static MOSASAURUS_TAIL: PartDef = PartDef {
    element: Some(Element::Water),
    affinity_only: true,
    attack: blunt("slap", 2, 4, 2),
    ..extra("mosasaurus fluked tail", 10, 3, &[Leap(2, 3), Swims], 1.0)
};

pub fn mosasaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &MOSASAURUS_HEAD,
        None,
        &MOSASAURUS_TORSO,
        &four_legs(&MOSASAURUS_FLIPPER, None),
        &[(&MOSASAURUS_TAIL, Holder::Torso)],
    )
}

#[cfg(test)]
mod tests {
    use crate::body::Category;
    use crate::game::Species;

    /// Each species, its glyph and whether it is drawn bold (size class 5:
    /// a size-5 torso on big enough heads and limbs, `Body::size_class`).
    const DINOB_SPECIES: [(Species, char, bool); 22] = [
        (Species::Utahraptor, 'U', false),
        (Species::Allosaurus, 'A', false),
        (Species::Carnotaurus, 'C', false),
        (Species::Stegosaurus, 'S', false),
        (Species::Euoplocephalus, 'E', false),
        (Species::Therizinosaurus, 'T', false),
        (Species::Baryonyx, 'B', false),
        (Species::Quetzalcoatlus, 'Q', false),
        (Species::Elasmosaurus, 'E', false),
        (Species::Styracosaurus, 'S', false),
        (Species::Maiasaura, 'M', false),
        (Species::Ceratosaurus, 'C', false),
        (Species::Tyrannosaurus, 'T', false),
        (Species::Triceratops, 'T', true),
        (Species::Ankylosaurus, 'A', false),
        (Species::Spinosaurus, 'S', false),
        (Species::Giganotosaurus, 'G', false),
        (Species::Brachiosaurus, 'B', true),
        (Species::Diplodocus, 'D', true),
        (Species::Argentinosaurus, 'A', true),
        (Species::Amargasaurus, 'A', false),
        (Species::Mosasaurus, 'M', false),
    ];

    /// Tier 5 species whose heads and limbs keep them at size class 4.
    const TIER5_NOT_BOLD: [Species; 6] = [
        Species::Tyrannosaurus,
        Species::Ankylosaurus,
        Species::Spinosaurus,
        Species::Giganotosaurus,
        Species::Amargasaurus,
        Species::Mosasaurus,
    ];

    #[test]
    fn dinob_species_build_with_extras_and_glyphs() {
        for (s, glyph, bold) in DINOB_SPECIES {
            let b = s.body(&mut crate::body::IdGen::default());
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}: no extra", s.name());
            assert!(!b.attacks().is_empty(), "{}: no attack", s.name());
            assert_eq!(s.glyph(), glyph, "{}", s.name());
            assert_eq!(s.bold(), bold, "{}", s.name());
            assert_eq!(s.size_class(), if bold { 5 } else { 4 }, "{}", s.name());
            let tier5 = bold || TIER5_NOT_BOLD.contains(&s);
            assert_eq!(s.tier(), if tier5 { 5 } else { 4 }, "{}", s.name());
            assert!(b.intelligence_tier() == 1, "{}: animal mind", s.name());
            for p in &b.parts {
                assert!(crate::body::part_index(p.def).is_some(), "{}: {} not in ALL_PARTS", s.name(), p.name());
            }
        }
    }

    #[test]
    fn dinob_new_rules_sit_on_the_right_parts() {
        use crate::body::ExtraEffect::*;
        assert!(super::THAGOMIZER.extra.contains(&Sweep));
        assert!(super::ANKYLOSAURUS_CLUB.extra.contains(&Sweep));
        assert!(super::TYRANNOSAURUS_HEAD.extra.contains(&BoneCrusher(1)));
        assert!(super::BARYONYX_HOOK_CLAW.extra.contains(&Grab { damage: 0 }));
        assert!(super::SPINOSAURUS_HEAD.extra.contains(&Grab { damage: 0 }));
        assert!(super::MOSASAURUS_HEAD.extra.contains(&Grab { damage: 0 }));
        assert!(super::NEST_MOTHER.extra.contains(&Brood {
            pct: 30,
            torso: false,
            young: crate::game::Species::Hatchling
        }));
        // Amargasaurus: 60% of hits on its head go to the spined neck (a
        // plain long neck's 40%, and the spine fence).
        let b = Species::Amargasaurus.body(&mut crate::body::IdGen::default());
        let head = b.parts.iter().find(|p| std::ptr::eq(p.def, &super::AMARGASAURUS_HEAD)).unwrap().id;
        let neck = b.parts.iter().find(|p| std::ptr::eq(p.def, &super::AMARGASAURUS_NECK)).unwrap().id;
        assert_eq!(b.redirect_for(head), Some((neck, 60)));
    }
}
