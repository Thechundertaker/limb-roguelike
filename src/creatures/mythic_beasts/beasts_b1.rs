//! Mythic beasts from the first fantastic batch (roster draft 2026-12-15):
//! griffin, hippogriff, jackalope, unicorn, chupacabra, cockatrice, kitsune,
//! manticore, cerberus, chimera, kappa and phoenix. Builders and parts
//! shared with other groups stay in `creatures::fantastic`. Every stat is a
//! GUESS.

use crate::body::*;
use crate::creatures::fantastic::*;
use crate::creatures::parts::*;
use crate::creatures::{
    FEATHERED_WINGS, FOX_FIRE, FOX_TAIL, GREAT_FEATHERED_WINGS, GREAT_LEATHER_WINGS, HORSE_TAIL, KEEN_EYES,
    LESSER_GAZE, LONG_EARS, SPIKE_TAIL,
};
use Category::{Extra as X, Head as H, Limb as L};
use LimbPos::{Lower, Upper};

/// Head, torso, two front legs and two back legs (indices 2, 3 and 4, 5),
/// one end piece on each, then the head's eyes, the torso's wings and a
/// tail if it has one.
fn eagle_fronted(
    ids: &mut IdGen,
    head: &'static PartDef,
    torso: &'static PartDef,
    front: (&'static PartDef, &'static PartDef),
    back: (&'static PartDef, &'static PartDef),
    tail: Option<&'static PartDef>,
) -> Body {
    let mut parts = vec![
        (head, None, Lower),
        (torso, Some(0), Lower),
        (front.0, Some(1), Lower),
        (front.0, Some(1), Lower),
        (back.0, Some(1), Lower),
        (back.0, Some(1), Lower),
        (front.1, Some(2), Lower),
        (front.1, Some(3), Lower),
        (back.1, Some(4), Lower),
        (back.1, Some(5), Lower),
        (&KEEN_EYES, Some(0), Lower),
        (&GREAT_FEATHERED_WINGS, Some(1), Lower),
    ];
    parts.extend(tail.map(|t| (t, Some(1), Lower)));
    build(ids, &parts)
}

// ---- Griffin: eagle head and talons on a lion. Tier 4, size 4. ----

pub static GRIFFIN_HEAD: PartDef = PartDef {
    name: "griffin head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 10,
    size: 2,
    accuracy: 6.0,
    vision: 12,
    attack: Some(AttackDef { verb: "tear", damage: (2, 4), size: 2, kind: DamageType::Sharp }),
    ..BLANK
};
pub static GRIFFIN_TORSO: PartDef = PartDef {
    name: "griffin torso",
    category: Category::Structural,
    max_hp: 24,
    size: 4,
    slots: TAILED_TORSO_SLOTS,
    redirect: 25,
    ..BLANK
};
pub static GRIFFIN_LEG: PartDef = PartDef {
    name: "griffin leg",
    category: Category::Limb,
    max_hp: 9,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 1.5,
    lower_damage: 0.0,
    lower_speed: 18.0,
    lower_evasion: 1.0,
    ..BLANK
};
/// The front feet: an eagle's grasping, raking talons.
pub static GRIFFIN_TALON: PartDef = PartDef {
    name: "griffin talon",
    max_hp: 5,
    size: 2,
    attack: Some(AttackDef { verb: "rake", damage: (1, 3), size: 2, kind: DamageType::Sharp }),
    upper_eff: 0.15,
    lower_eff: 0.15,
    evasion_mod: 0.25,
    ..BLANK
};
/// The back feet: a lion's clawed paws.
pub static GRIFFIN_PAW: PartDef = PartDef {
    name: "griffin paw",
    max_hp: 5,
    size: 2,
    attack: Some(AttackDef { verb: "claw", damage: (1, 3), size: 2, kind: DamageType::Sharp }),
    upper_eff: 0.10,
    lower_eff: 0.20,
    ..BLANK
};

/// Griffin: eagle head with keen eyes, lion torso with feathered wings,
/// taloned front legs and clawed back paws.
pub fn griffin(ids: &mut IdGen) -> Body {
    eagle_fronted(
        ids,
        &GRIFFIN_HEAD,
        &GRIFFIN_TORSO,
        (&GRIFFIN_LEG, &GRIFFIN_TALON),
        (&GRIFFIN_LEG, &GRIFFIN_PAW),
        None,
    )
}

// ---- Hippogriff: eagle front, horse back. Tier 3, size 4. ----

pub static HIPPOGRIFF_HEAD: PartDef = PartDef {
    name: "hippogriff head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 8,
    size: 2,
    accuracy: 5.0,
    vision: 12,
    attack: Some(AttackDef { verb: "peck", damage: (2, 3), size: 2, kind: DamageType::Sharp }),
    ..BLANK
};
pub static HIPPOGRIFF_TORSO: PartDef = PartDef {
    name: "hippogriff torso",
    category: Category::Structural,
    max_hp: 18,
    size: 4,
    // Wings and a horse's tail.
    slots: &[H, L, L, L, L, X, X],
    redirect: 20,
    ..BLANK
};
pub static HIPPOGRIFF_FORELEG: PartDef = PartDef {
    name: "hippogriff foreleg",
    category: Category::Limb,
    max_hp: 6,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_damage: 0.0,
    lower_speed: 18.0,
    lower_evasion: 1.0,
    ..BLANK
};
/// Horse hind legs: fast, and they kick hard.
pub static HIPPOGRIFF_HIND_LEG: PartDef = PartDef {
    name: "hippogriff hind leg",
    category: Category::Limb,
    max_hp: 8,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_damage: 0.0,
    lower_speed: 22.0,
    lower_evasion: 1.0,
    ..BLANK
};
pub static HIPPOGRIFF_TALON: PartDef = PartDef {
    name: "hippogriff talon",
    max_hp: 4,
    attack: Some(AttackDef { verb: "rake", damage: (1, 2), size: 2, kind: DamageType::Sharp }),
    upper_eff: 0.10,
    lower_eff: 0.10,
    ..BLANK
};
pub static HIPPOGRIFF_HOOF: PartDef = PartDef {
    name: "hippogriff hoof",
    max_hp: 5,
    attack: Some(AttackDef { verb: "kick", damage: (1, 3), size: 2, kind: DamageType::Blunt }),
    lower_eff: 0.20,
    ..BLANK
};

/// Hippogriff: eagle head with keen eyes, horse torso with feathered
/// wings and a horse's tail, taloned front legs and hooved back legs.
pub fn hippogriff(ids: &mut IdGen) -> Body {
    eagle_fronted(
        ids,
        &HIPPOGRIFF_HEAD,
        &HIPPOGRIFF_TORSO,
        (&HIPPOGRIFF_FORELEG, &HIPPOGRIFF_TALON),
        (&HIPPOGRIFF_HIND_LEG, &HIPPOGRIFF_HOOF),
        Some(&HORSE_TAIL),
    )
}

// ---- Jackalope: tier 1, size 1. A rabbit with antlers. ----

/// A rabbit's head with room for its ears and its antlers.
const JACKALOPE_HEAD_SLOTS: &[Category] = &[Category::Structural, X, X];

pub static JACKALOPE_HEAD: PartDef = PartDef {
    name: "jackalope head",
    category: Category::Head,
    slots: JACKALOPE_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 4.0,
    vision: 10,
    attack: sharp("bite", 1, 1, 1),
    ..BLANK
};
pub static JACKALOPE_TORSO: PartDef = PartDef {
    name: "jackalope torso",
    category: Category::Structural,
    max_hp: 4,
    slots: TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static JACKALOPE_LEG: PartDef = PartDef {
    name: "jackalope leg",
    category: Category::Limb,
    max_hp: 1,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_speed: 15.0,
    lower_evasion: 1.0,
    ..BLANK
};
/// A big foot kicks as hard as a rabbit's (it was 1-2, weaker than the
/// plain rabbit foot: consistency audit finding 40).
pub static JACKALOPE_FOOT: PartDef =
    PartDef { name: "jackalope big foot", max_hp: 1, attack: blunt("kick", 1, 3, 1), lower_eff: 0.15, ..BLANK };
/// Head extra: jackalope. A deer's antlers at rabbit size: butts with
/// every bump (consistency audit finding 31; a butt is blunt, finding 41).
pub static SMALL_ANTLERS: PartDef = PartDef {
    name: "small antlers",
    category: Category::Extra,
    max_hp: 2,
    size: 1,
    attack: blunt("butt", 1, 2, 1),
    // An attack that joins every bump on a 1-point extra. GUESS.
    point_bonus: 0.5,
    ..BLANK
};

/// Jackalope: small antlers and a rabbit's long ears on a rabbit's head,
/// four legs with big feet.
pub fn jackalope(ids: &mut IdGen) -> Body {
    let leg = (&JACKALOPE_LEG, Some(&JACKALOPE_FOOT), Lower);
    assemble(ids, &JACKALOPE_HEAD, &JACKALOPE_TORSO, &[leg, leg, leg, leg], &[(&SMALL_ANTLERS, 0), (&LONG_EARS, 0)])
}

// ---- Unicorn: tier 4, size 4. Gores with a horn that heals it. ----

pub static UNICORN_HEAD: PartDef = PartDef {
    name: "unicorn head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 9,
    size: 2,
    accuracy: 5.0,
    vision: 10,
    attack: sharp("bite", 1, 3, 2),
    ..BLANK
};
pub static UNICORN_TORSO: PartDef = PartDef {
    name: "unicorn torso",
    category: Category::Structural,
    max_hp: 16, // GUESS: was 20, then 19; 16 with a horse's legs (audit finding 40)
    size: 4,
    slots: TAILED_TORSO_SLOTS,
    redirect: 25,
    ..BLANK
};
/// As quick and nimble as a horse's leg (they were slower: consistency
/// audit finding 40).
pub static UNICORN_LEG: PartDef = PartDef {
    name: "unicorn leg",
    category: Category::Limb,
    max_hp: 8,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_speed: 24.0,
    lower_evasion: 0.75,
    ..BLANK
};
pub static UNICORN_HOOF: PartDef =
    PartDef { name: "unicorn hoof", max_hp: 5, attack: blunt("kick", 1, 3, 2), lower_eff: 0.20, ..BLANK };
/// Head extra: gores with every bump, and each hit heals the unicorn.
pub static UNICORN_HORN: PartDef = PartDef {
    name: "unicorn horn",
    category: Category::Extra,
    max_hp: 6,
    size: 1,
    attack: sharp("gore", 2, 4, 1), // GUESS: was 3-6, then 2-5; 2-4 with a horse's legs (tier re-sim)
    extra: &[ExtraEffect::HealOnHit(2), ExtraEffect::Conspicuous(3)],
    // A strong attack in every bump that also heals. GUESS.
    point_bonus: 2.0,
    ..BLANK
};

/// Unicorn: a unicorn horn on a horse-like head, four hooved legs, a
/// horse's tail.
pub fn unicorn(ids: &mut IdGen) -> Body {
    let leg = (&UNICORN_LEG, Some(&UNICORN_HOOF), Lower);
    assemble(ids, &UNICORN_HEAD, &UNICORN_TORSO, &[leg, leg, leg, leg], &[(&UNICORN_HORN, 0), (&HORSE_TAIL, 1)])
}

// ---- Chupacabra: a spiny goat-drinker. Tier 2, size 2. ----

pub static CHUPACABRA_HEAD: PartDef =
    head("chupacabra head", ANIMAL_HEAD_SLOTS, 8, 1, 5.0, 9, hit("bite", 2, 5, 1, DamageType::Sharp));
pub static CHUPACABRA_TORSO: PartDef = torso("chupacabra torso", 16, 2, TAILED_TORSO_SLOTS, 15);
pub static CHUPACABRA_ARM: PartDef = limb("chupacabra arm", Upper, 5, 1, true, 1.5, (0.0, 12.0, 0.8));
pub static CHUPACABRA_CLAW: PartDef = hand("chupacabra claw", 4, 1, hit("claw", 1, 4, 1, DamageType::Sharp), 0.10, 0);
pub static CHUPACABRA_LEG: PartDef = limb("chupacabra leg", Lower, 5, 1, false, 1.0, (0.0, 22.0, 1.0));
/// Torso extra: melee attackers take 1 sharp damage (spines prick like
/// quills: consistency audit finding 41); +5% torso redirect when hurt.
/// GUESS.
pub static DORSAL_SPINES: PartDef = extra(
    "dorsal spines",
    3,
    1,
    &[ExtraEffect::Thorns { damage: 1, sharp: true }, ExtraEffect::WhenHurt(100, &ExtraEffect::Redirect(5))],
    0.5,
);

/// Chupacabra: clawed arms, two legs, dorsal spines. Batch 3 balance pass:
/// a little more HP everywhere and a harder bite. 5-tile sim pass: bite
/// 3-6 to 2-5, claws 2-4 to 1-4. GUESS.
pub fn chupacabra(ids: &mut IdGen) -> Body {
    humanoid(
        ids,
        &CHUPACABRA_HEAD,
        &CHUPACABRA_TORSO,
        (&CHUPACABRA_ARM, &CHUPACABRA_CLAW),
        (&CHUPACABRA_LEG, None),
        &[(&DORSAL_SPINES, 1)],
    )
}
/// A bird's torso: two legs and its wings.
const BIRD_TORSO_SLOTS: &[Category] = &[H, L, L, X];
/// A kitsune's torso: four legs and three tails.
const KITSUNE_TORSO_SLOTS: &[Category] = &[H, L, L, L, L, X, X, X];
/// A manticore's torso: four legs, wings and the spike tail.
const MANTICORE_TORSO_SLOTS: &[Category] = &[H, L, L, L, L, X, X];

// ---- Cockatrice: tier 3, size 2. A rooster with a stunning stare. ----

pub static COCKATRICE_HEAD: PartDef =
    head("cockatrice head", EXTRA_HEAD_SLOTS, 8, 1, 7.0, 10, hit("peck", 3, 5, 1, DamageType::Sharp));
pub static COCKATRICE_TORSO: PartDef = torso("cockatrice torso", 14, 2, BIRD_TORSO_SLOTS, 20);
pub static COCKATRICE_LEG: PartDef = limb("cockatrice leg", Lower, 6, 1, true, 1.0, (1.0, 18.0, 1.2));
pub static COCKATRICE_TALON: PartDef = PartDef {
    name: "cockatrice talon",
    max_hp: 4,
    attack: hit("rake", 3, 5, 1, DamageType::Sharp),
    upper_eff: 0.10,
    lower_eff: 0.15,
    ..BLANK
};

/// Cockatrice: feathered wings and a lesser gaze (3 tiles: 25% stunned 1
/// turn, every 3 turns). Batch 3 balance pass: a little more HP on head,
/// legs and talons, peck 3-5 to 3-6. Consistency audit finding 35: peck
/// back to 3-5 (a tier 3 rooster out-pecked the tier 5 phoenix). GUESS.
pub fn cockatrice(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &COCKATRICE_HEAD,
        &COCKATRICE_TORSO,
        &[(&COCKATRICE_LEG, Some(&COCKATRICE_TALON), Lower), (&COCKATRICE_LEG, Some(&COCKATRICE_TALON), Lower)],
        &[(&LESSER_GAZE, 0), (&FEATHERED_WINGS, 1)],
    )
}

// ---- Kitsune: tier 3, size 2. A three-tailed fox spirit. ----

pub static KITSUNE_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("kitsune fox head", EXTRA_HEAD_SLOTS, 5, 1, 5.0, 12, hit("bite", 2, 4, 1, DamageType::Sharp))
};
pub static KITSUNE_TORSO: PartDef = torso("kitsune torso", 16, 2, KITSUNE_TORSO_SLOTS, 15);
pub static KITSUNE_LEG: PartDef = limb("kitsune leg", Lower, 3, 1, true, 1.0, (0.0, 18.0, 0.5));
pub static KITSUNE_PAW: PartDef = PartDef {
    name: "kitsune paw",
    max_hp: 2,
    attack: hit("scratch", 1, 2, 1, DamageType::Sharp),
    lower_eff: 0.10,
    evasion_mod: 0.0,
    ..BLANK
};

/// Kitsune: three fox tails (+1 evasion, +5 speed each) and fox fire (3
/// tiles, 1-4, every 4 turns). 5-tile sim pass: fox fire 2-4 to 1-4, bite
/// 2-4 to 1-3, head accuracy 6 to 5, leg evasion 1 to 0.5, paw evasion
/// 0.25 to 0. GUESS.
pub fn kitsune(ids: &mut IdGen) -> Body {
    let legs = [(&KITSUNE_LEG, Some(&KITSUNE_PAW), Lower); 4];
    assemble(
        ids,
        &KITSUNE_HEAD,
        &KITSUNE_TORSO,
        &legs,
        &[(&FOX_FIRE, 0), (&FOX_TAIL, 1), (&FOX_TAIL, 1), (&FOX_TAIL, 1)],
    )
}

// ---- Manticore: tier 5, size 4. A man-faced lion with a spiked tail. ----

// GUESS: bite 4-7 at +6 and claws 2-4 were too much for a basic human
// once fights start apart (sim_ranged); now bite 3-5 at +3, claws 1-3.
pub static MANTICORE_HEAD: PartDef =
    head("manticore head", ANIMAL_HEAD_SLOTS, 12, 2, 3.0, 10, hit("bite", 3, 5, 2, DamageType::Sharp));
pub static MANTICORE_TORSO: PartDef = torso("manticore lion torso", 32, 4, MANTICORE_TORSO_SLOTS, 25);
pub static MANTICORE_LEG: PartDef = limb("manticore leg", Lower, 9, 2, true, 1.5, (0.0, 20.0, 1.0));
pub static MANTICORE_PAW: PartDef = PartDef {
    name: "manticore paw",
    max_hp: 5,
    size: 2,
    attack: hit("claw", 1, 3, 2, DamageType::Sharp),
    upper_eff: 0.10,
    lower_eff: 0.15,
    ..BLANK
};

/// Manticore: great leather wings and a spike tail (4 tiles, 2-4, three spikes
/// that regrow 10 turns after the last).
pub fn manticore(ids: &mut IdGen) -> Body {
    let legs = [(&MANTICORE_LEG, Some(&MANTICORE_PAW), Lower); 4];
    assemble(ids, &MANTICORE_HEAD, &MANTICORE_TORSO, &legs, &[(&GREAT_LEATHER_WINGS, 1), (&SPIKE_TAIL, 1)])
}

/// Cerberus (roster batch 3, group D2): built in `serpents_d2`.
pub fn cerberus(ids: &mut IdGen) -> Body {
    crate::creatures::beasts_d2::cerberus_d2(ids)
}

/// Chimera (roster batch 3, group D2): built in `serpents_d2`.
pub fn chimera(ids: &mut IdGen) -> Body {
    crate::creatures::beasts_d2::chimera_d2(ids)
}

/// Kappa (roster batch 3, group D3): see `creatures::effects_d3`.
pub fn kappa(ids: &mut IdGen) -> Body {
    crate::creatures::kappa_d3(ids)
}

/// Phoenix (roster batch 3, group D3): see `creatures::effects_d3`.
pub fn phoenix(ids: &mut IdGen) -> Body {
    crate::creatures::phoenix_d3(ids)
}
