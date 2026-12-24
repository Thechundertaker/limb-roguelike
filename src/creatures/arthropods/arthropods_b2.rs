//! Creature batch 2: giant bugs and other arthropods
//! (handoff/creature-batch2-handoff.md, notes/creature-batch2-list.md).
//!
//! Twenty head-rooted bodies (head, then a torso hanging from it), from a
//! quick tier 1 silverfish up to a tier 5 sea scorpion. Claws and clubs sit
//! on upper limbs as appendages; legs are bare. Extras that use the batch 2
//! rules (grab, burrow, bone-crusher, sweep, brood, moult) carry the
//! `ExtraEffect` the rules agents implement: on the attacking part itself
//! for grab, bone-crusher and sweep, on an extra part for the rest.
//! "Armour 2" is an armored torso that also carries `TorsoArmour(1)`.
//! Every number is a GUESS, tuned in the bump sim.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::{ANTENNAE, COMPOUND_EYES, GAUZY_WINGS};
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::Upper;

// ---- Slot lists (suffixed _AR: shared names clash between groups) ----

/// A head that holds its torso and one extra.
const HEAD_X1_AR: &[Category] = &[S, X];
/// Six limbs, no extra.
const SIX_X0_AR: &[Category] = &[H, L, L, L, L, L, L];
/// Six limbs, one extra.
const SIX_X1_AR: &[Category] = &[H, L, L, L, L, L, L, X];
/// Six limbs, two extras.
const SIX_X2_AR: &[Category] = &[H, L, L, L, L, L, L, X, X];
/// Eight limbs, no extra.
const EIGHT_X0_AR: &[Category] = &[H, L, L, L, L, L, L, L, L];
/// Eight limbs, one extra.
const EIGHT_X1_AR: &[Category] = &[H, L, L, L, L, L, L, L, L, X];
/// Ten limbs, one extra.
const TEN_X1_AR: &[Category] = &[H, L, L, L, L, L, L, L, L, L, L, X];
/// Ten limbs, two extras.
const TEN_X2_AR: &[Category] = &[H, L, L, L, L, L, L, L, L, L, L, X, X];
/// Fourteen limbs, two extras.
const FOURTEEN_X2_AR: &[Category] = &[H, L, L, L, L, L, L, L, L, L, L, L, L, L, L, X, X];

// ---- Giant silverfish: tier 1, size 1, prey. Quick and slippery. ----

pub static SILVERFISH_HEAD: PartDef =
    head("giant silverfish head", ANIMAL_HEAD_SLOTS, 2, 1, 4.0, 5, hit("nibble", 1, 2, 1, DamageType::Sharp));
pub static SILVERFISH_TORSO: PartDef = torso("giant silverfish flat torso", 4, 1, SIX_X1_AR, 15);
/// Speed about 130 on six of them. GUESS.
pub static SILVERFISH_LEG: PartDef = bare_leg("giant silverfish leg", 1, 1, 17.0, 0.3);
/// Torso extra: the first hit on it each turn loses 1, and +1 evasion.
/// GUESS.
pub static SLICK_SCALES: PartDef = extra("slick scales", 1, 1, &[FirstHitArmour(1), Evasion(1.0)], 0.5);

/// Giant silverfish: a flat torso on six quick legs, slick scales.
pub fn giant_silverfish(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &SILVERFISH_HEAD, &SILVERFISH_TORSO, &[(&SILVERFISH_LEG, 6)], &[], &[(&SLICK_SCALES, 1)])
}

// ---- Giant stick insect: tier 1, size 2, prey. Hard to tell from a twig. ----

pub static STICK_INSECT_HEAD: PartDef =
    head("giant stick insect head", ANIMAL_HEAD_SLOTS, 2, 1, 3.0, 5, hit("chew", 1, 2, 1, DamageType::Sharp));
pub static STICK_INSECT_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("giant stick insect twig torso", 6, 2, SIX_X1_AR, 20) };
pub static STICK_INSECT_LEG: PartDef = bare_leg("giant stick insect leg", 1, 1, 7.0, 0.2);
/// Torso extra: attackers hesitate 30% of the time. GUESS.
pub static TWIG_BODY: PartDef =
    PartDef { element: Some(Element::Wood), size: 2, ..extra("twig body", 2, 1, &[Hesitate(30)], 0.5) };

/// Giant stick insect: a tiny head, a long twig torso, six long thin legs.
pub fn giant_stick_insect(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &STICK_INSECT_HEAD, &STICK_INSECT_TORSO, &[(&STICK_INSECT_LEG, 6)], &[], &[(&TWIG_BODY, 1)])
}

// ---- Giant locust: tier 1, size 2, prey. Hops away on its jumping legs. ----

pub static LOCUST_HEAD: PartDef =
    head("giant locust head", ANIMAL_HEAD_SLOTS, 3, 1, 4.0, 7, hit("chew", 1, 2, 1, DamageType::Sharp));
pub static LOCUST_TORSO: PartDef = torso("giant locust torso", 5, 2, SIX_X1_AR, 15);
pub static LOCUST_LEG: PartDef = bare_leg("giant locust leg", 1, 1, 8.0, 0.3);
/// The big back legs: fast, springy, and they kick a little. They are
/// what it leaps with: up to 4 tiles every 5 turns (a "spring legs" extra
/// held the leap until the consistency audit, finding 27). GUESS.
pub static LOCUST_JUMPING_LEG: PartDef = PartDef {
    lower_damage: 1.0,
    extra: &[Leap(4, 5)],
    point_bonus: 0.5,
    ..bare_leg("giant locust jumping leg", 2, 1, 22.0, 0.8)
};

/// Giant locust: four short legs, two jumping legs that leap, gauzy wings
/// (speed about 130).
pub fn giant_locust(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &LOCUST_HEAD,
        &LOCUST_TORSO,
        &[(&LOCUST_LEG, 4), (&LOCUST_JUMPING_LEG, 2)],
        &[],
        &[(&GAUZY_WINGS, 1)],
    )
}

// ---- Giant assassin bug: tier 2, size 2, predator. ----

/// A piercing beak. Its bites no longer bleed: only Metal sources
/// inflict Bleed (elemental damage, Chig F5). GUESS.
pub static ASSASSIN_BUG_HEAD: PartDef = PartDef {
    point_bonus: 1.0,
    ..head("giant assassin bug head", ANIMAL_HEAD_SLOTS, 8, 1, 6.0, 6, hit("pierce", 4, 7, 1, DamageType::Sharp))
};
pub static ASSASSIN_BUG_TORSO: PartDef = torso("giant assassin bug torso", 30, 2, SIX_X1_AR, 25);
pub static ASSASSIN_BUG_LEG: PartDef = bare_leg("giant assassin bug leg", 2, 1, 10.0, 0.4);
/// Torso extra: its landed bites slow the target (-30 speed) for 2 turns.
/// GUESS.
pub static STICKY_FORELEGS: PartDef = extra("sticky forelegs", 2, 1, &[BiteInflict(Inflict::new(Slow, 30, 2))], 0.0);

/// Giant assassin bug: a piercing beak, six legs, sticky forelegs.
/// Re-price pass (2026-12-21): torso 22 to 30 HP. GUESS.
pub fn giant_assassin_bug(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &ASSASSIN_BUG_HEAD,
        &ASSASSIN_BUG_TORSO,
        &[(&ASSASSIN_BUG_LEG, 6)],
        &[],
        &[(&STICKY_FORELEGS, 1)],
    )
}

// ---- Giant mole cricket: tier 2, size 2, neutral. Digs in. ----

pub static MOLE_CRICKET_HEAD: PartDef =
    head("giant mole cricket head", ANIMAL_HEAD_SLOTS, 7, 1, 5.0, 4, hit("bite", 4, 6, 1, DamageType::Sharp));
/// The armoured front of the torso.
pub static MOLE_CRICKET_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("giant mole cricket armoured torso", 24, 2, SIX_X1_AR, 30) };
pub static MOLE_CRICKET_LEG: PartDef = bare_leg("giant mole cricket leg", 2, 1, 9.0, 0.3);
/// A shovel foreleg: it digs, and shoves with a blunt blow of its own.
pub static MOLE_CRICKET_SHOVEL: PartDef = PartDef {
    element: Some(Element::Earth),
    slots: &[],
    attack: hit("shovel", 3, 6, 2, DamageType::Blunt),
    // An attack on a limb. GUESS.
    point_bonus: 0.5,
    ..limb("giant mole cricket shovel foreleg", Upper, 4, 1, true, 1.0, (0.0, 5.0, 0.2))
};
/// Torso extra: burrow (out of sight it digs in; +2 accuracy on its first
/// strike out of the ground).
pub static DIGGING_SPURS: PartDef =
    PartDef { element: Some(Element::Earth), ..extra("digging spurs", 2, 1, &[Burrow], 0.5) };

/// Giant mole cricket: an armoured front torso, two shovel forelegs, four
/// legs, digging spurs.
pub fn giant_mole_cricket(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &MOLE_CRICKET_HEAD,
        &MOLE_CRICKET_TORSO,
        &[(&MOLE_CRICKET_LEG, 4)],
        &[(&MOLE_CRICKET_SHOVEL, None), (&MOLE_CRICKET_SHOVEL, None)],
        &[(&DIGGING_SPURS, 1)],
    )
}

// ---- Giant velvet ant: tier 2, size 2, neutral. A wingless wasp. ----

pub static VELVET_ANT_HEAD: PartDef =
    head("giant velvet ant head", ANIMAL_HEAD_SLOTS, 7, 1, 5.0, 5, hit("bite", 3, 5, 1, DamageType::Sharp));
/// Very hard: armour 1.
pub static VELVET_ANT_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("giant velvet ant hard torso", 22, 2, SIX_X1_AR, 30) };
pub static VELVET_ANT_LEG: PartDef = bare_leg("giant velvet ant leg", 2, 1, 11.0, 0.4);
/// Torso extra: a sting that joins every bump; a hit has 25% to stun for
/// 1 turn. GUESS.
/// Point bonus 0.5 (was 1.0): the 4-6 sting; the formula prices the stun.
pub static AGONY_STING: PartDef = PartDef {
    attack: hit("sting", 4, 6, 1, DamageType::Sharp),
    ..extra("agony sting", 2, 1, &[StrikeInflict(Inflict::new(Stun, 0, 1).with_chance(25))], 0.5)
};

/// Giant velvet ant: a very hard torso on six legs, an agony sting.
pub fn giant_velvet_ant(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &VELVET_ANT_HEAD, &VELVET_ANT_TORSO, &[(&VELVET_ANT_LEG, 6)], &[], &[(&AGONY_STING, 1)])
}

// ---- Giant horseshoe crab: tier 2, size 3, neutral. A walking dome. ----

pub static HORSESHOE_CRAB_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("giant horseshoe crab head", ANIMAL_HEAD_SLOTS, 8, 1, 5.0, 5, hit("nip", 5, 7, 1, DamageType::Sharp))
};
/// A domed shell, armour 2 (armored, and 1 more off hits on any torso).
pub static HORSESHOE_CRAB_SHELL: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    extra: &[TorsoArmour(1)],
    point_bonus: 1.0,
    ..torso("giant horseshoe crab domed shell", 28, 3, TEN_X1_AR, 40)
};
pub static HORSESHOE_CRAB_LEG: PartDef = bare_leg("giant horseshoe crab leg", 1, 1, 5.0, 0.1);
/// Torso extra: the shell takes 30% more of the hits meant elsewhere.
pub static TELSON_TAIL: PartDef = PartDef { size: 2, ..extra("telson tail", 3, 1, &[Redirect(30)], 1.0) };

/// Giant horseshoe crab: a head under a domed shell, ten weak legs, a
/// telson tail.
pub fn giant_horseshoe_crab(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &HORSESHOE_CRAB_HEAD,
        &HORSESHOE_CRAB_SHELL,
        &[(&HORSESHOE_CRAB_LEG, 10)],
        &[],
        &[(&TELSON_TAIL, 1)],
    )
}

// ---- Giant antlion: tier 2, size 2, predator. Waits in a pit. ----

/// Sickle jaws: a bite holds the target (grab). Snap 6-9 to 5-8, the top
/// of the tier 2 heads (the stag beetle's pinch): it out-bit the dragon
/// (consistency audit, finding 35). At 4-7 the sim had it too easy; at
/// 5-8 the torso went 26 to 30 to stay in tier 2 (tier re-sim). GUESS.
pub static ANTLION_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("giant antlion sickle-jawed head", ANIMAL_HEAD_SLOTS, 10, 2, 7.0, 5, hit("snap", 5, 8, 2, DamageType::Sharp))
};
pub static ANTLION_TORSO: PartDef = torso("giant antlion torso", 30, 2, SIX_X1_AR, 25);
/// Stubby legs: speed about 80.
pub static ANTLION_LEG: PartDef = bare_leg("giant antlion stubby leg", 2, 1, 7.0, 0.2);
/// Torso extra: burrow.
pub static PIT_LURKER: PartDef = PartDef { element: Some(Element::Earth), ..extra("pit lurker", 2, 1, &[Burrow], 0.5) };

/// Giant antlion: grabbing sickle jaws, six stubby legs, a pit to lurk in.
pub fn giant_antlion(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &ANTLION_HEAD, &ANTLION_TORSO, &[(&ANTLION_LEG, 6)], &[], &[(&PIT_LURKER, 1)])
}

// ---- Giant vinegaroon: tier 2, size 2, neutral. Sprays acid. ----

pub static VINEGAROON_HEAD: PartDef =
    head("giant vinegaroon head", ANIMAL_HEAD_SLOTS, 13, 1, 5.0, 4, hit("bite", 4, 5, 1, DamageType::Sharp));
/// Torso 26 to 19 and pincers 4-7 to 4-4: a tier 2 arachnid out-hit and
/// outlasted the tier 3 giant scorpion (consistency audit, finding 35;
/// the scorpion pinches 3-5 on a carapace of 20). The audit's 18 and 2-4
/// left it too easy for tier 2 in the tier re-sim (97%), so the pincers
/// came back up to 4-4 and the pedipalps went 4 to 6 HP. GUESS.
pub static VINEGAROON_TORSO: PartDef = torso("giant vinegaroon torso", 19, 2, TEN_X1_AR, 30);
pub static VINEGAROON_LEG: PartDef = bare_leg("giant vinegaroon leg", 3, 1, 9.0, 0.3);
/// The first pair of legs: long thin feelers it does not walk on (an
/// arachnid has eight legs; consistency audit, finding 24).
pub static VINEGAROON_FEELER_LEG: PartDef = bare_leg("giant vinegaroon feeler leg", 1, 1, 3.0, 0.0);
pub static VINEGAROON_PEDIPALP: PartDef = limb("giant vinegaroon pedipalp", Upper, 8, 1, true, 1.0, (0.0, 4.0, 0.2));
pub static VINEGAROON_PINCER: PartDef =
    hand("giant vinegaroon pincer", 3, 1, hit("pinch", 4, 4, 1, DamageType::Sharp), 0.10, 0);
/// Torso extra (the whip tail): an acid vinegar spray, 2 tiles, Wood
/// (element-only): the struck part rots 1 for 3 turns, every 6 turns.
/// GUESS.
pub static VINEGAR_SPRAY: PartDef = PartDef {
    element: Some(Element::Wood),
    ranged: Some(NaturalRanged {
        verb: "spray",
        damage: (0, 0),
        size: 1,
        kind: DamageType::Elemental,
        range: RangeDef { min: 1, max: 2, falloff: 5.0 },
        charges: 1,
        recharge: 6,
        // Wood (acid): Rotting 1 for 3 turns, was AccuracyDown 2. GUESS.
        inflict: Some(Inflict::new(Rotting, 1, 3)),
    }),
    size: 2,
    ..extra("vinegar spray whip tail", 2, 1, &[], 0.0)
};

/// Giant vinegaroon: two pincer pedipalps, six walking legs and two
/// feeler legs, a whip tail that sprays vinegar. Re-price pass
/// (2026-12-21): head 8 to 13 HP and bite 3-4 to 4-5, legs 2 to 3 HP,
/// pedipalps 6 to 8 HP (torso and pincers stay under the scorpion's).
/// GUESS.
pub fn giant_vinegaroon(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &VINEGAROON_HEAD,
        &VINEGAROON_TORSO,
        &[(&VINEGAROON_LEG, 6), (&VINEGAROON_FEELER_LEG, 2)],
        &[(&VINEGAROON_PEDIPALP, Some(&VINEGAROON_PINCER)), (&VINEGAROON_PEDIPALP, Some(&VINEGAROON_PINCER))],
        &[(&VINEGAR_SPRAY, 1)],
    )
}

// ---- Giant wolf spider: tier 3, size 3, predator. Carries its young. ----

/// Poison fangs: bites poison 1 a turn for 3 turns. GUESS.
pub static WOLF_SPIDER_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 3))],
    point_bonus: 0.5,
    ..head("giant wolf spider head", ANIMAL_HEAD_SLOTS, 10, 2, 7.0, 8, hit("bite", 3, 6, 2, DamageType::Sharp))
};
pub static WOLF_SPIDER_ABDOMEN: PartDef = torso("giant wolf spider abdomen", 27, 3, EIGHT_X1_AR, 30);
pub static WOLF_SPIDER_LEG: PartDef = bare_leg("giant wolf spider leg", 3, 1, 15.0, 0.5);
/// Torso extra: the first time the abdomen drops under half its HP, three
/// spiderlings scatter from it.
pub static SPIDERLING_BROOD: PartDef = PartDef {
    size: 2,
    ..extra("spiderling brood", 3, 1, &[Brood { pct: 50, torso: true, young: crate::game::Species::Spiderling }], 0.5)
};

/// Giant wolf spider: poison fangs, eight legs, a brood on its back.
pub fn giant_wolf_spider(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &WOLF_SPIDER_HEAD,
        &WOLF_SPIDER_ABDOMEN,
        &[(&WOLF_SPIDER_LEG, 8)],
        &[],
        &[(&SPIDERLING_BROOD, 1)],
    )
}

// ---- Giant tiger beetle: tier 3, size 3, predator. Runs prey down. ----

pub static TIGER_BEETLE_HEAD: PartDef =
    head("giant tiger beetle head", ANIMAL_HEAD_SLOTS, 7, 2, 7.0, 8, hit("slice", 4, 5, 2, DamageType::Sharp));
/// An armoured shell with wings under it, like every other beetle's
/// (consistency audit, finding 25). It was a bare 18 HP "torso"; the shell
/// is thinner to pay for the armour. GUESS.
pub static TIGER_BEETLE_SHELL: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("giant tiger beetle shell", 14, 3, SIX_X2_AR, 30) };
/// Long legs: speed about 150 with the wings.
pub static TIGER_BEETLE_LEG: PartDef = bare_leg("giant tiger beetle long leg", 3, 1, 26.0, 0.6);
/// Torso extra: +3 damage on a bump after 2+ straight steps (a charge).
/// Was "sprinter legs": named for what it does, apart from the camel
/// spider's darting legs and the hypsilophodon's runner leg (consistency
/// audit, finding 44).
pub static CHARGING_LEGS: PartDef = extra("charging legs", 2, 1, &[Charge(3)], 0.5);

/// Giant tiger beetle: sickle mandibles, an armoured shell, six long legs,
/// charging legs, beetle wings.
pub fn giant_tiger_beetle(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &TIGER_BEETLE_HEAD,
        &TIGER_BEETLE_SHELL,
        &[(&TIGER_BEETLE_LEG, 6)],
        &[],
        &[(&CHARGING_LEGS, 1), (&BEETLE_WINGS, 1)],
    )
}

// ---- Giant mantis shrimp: tier 3, size 3, predator. Smashes. ----

pub static MANTIS_SHRIMP_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("giant mantis shrimp head", HEAD_X1_AR, 8, 1, 6.0, 8, hit("nip", 2, 3, 1, DamageType::Sharp))
};
pub static MANTIS_SHRIMP_TORSO: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    point_bonus: 0.5,
    ..torso("giant mantis shrimp armoured torso", 20, 3, EIGHT_X0_AR, 35)
};
pub static MANTIS_SHRIMP_LEG: PartDef = bare_leg("giant mantis shrimp leg", 2, 1, 9.0, 0.3);
pub static MANTIS_SHRIMP_FORELIMB: PartDef =
    limb("giant mantis shrimp club forelimb", Upper, 6, 2, true, 1.5, (0.0, 5.0, 0.2));
/// Smashing club: hard, knocks back 1, 25% to stun for 1 turn. GUESS.
pub static SMASHING_CLUB: PartDef = PartDef {
    armored: true,
    extra: &[Knockback(1), StrikeInflict(Inflict::new(Stun, 0, 1).with_chance(25))],
    point_bonus: 1.5,
    ..hand("smashing club", 6, 2, hit("smash", 3, 5, 2, DamageType::Blunt), 0.10, 0)
};

/// Giant mantis shrimp: compound eyes, an armoured torso, two smashing
/// clubs, six legs.
pub fn giant_mantis_shrimp(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &MANTIS_SHRIMP_HEAD,
        &MANTIS_SHRIMP_TORSO,
        &[(&MANTIS_SHRIMP_LEG, 6)],
        &[(&MANTIS_SHRIMP_FORELIMB, Some(&SMASHING_CLUB)), (&MANTIS_SHRIMP_FORELIMB, Some(&SMASHING_CLUB))],
        &[(&COMPOUND_EYES, 0)],
    )
}

// ---- Giant trapdoor spider: tier 3, size 3, predator. Ambushes. ----

pub static TRAPDOOR_SPIDER_HEAD: PartDef =
    head("giant trapdoor spider head", HEAD_X1_AR, 12, 2, 7.0, 6, hit("bite", 5, 7, 2, DamageType::Sharp));
pub static TRAPDOOR_SPIDER_ABDOMEN: PartDef = torso("giant trapdoor spider abdomen", 26, 3, EIGHT_X1_AR, 30);
pub static TRAPDOOR_SPIDER_LEG: PartDef = bare_leg("giant trapdoor spider leg", 3, 1, 12.0, 0.4);
/// Torso extra: burrow.
pub static TRAPDOOR: PartDef =
    PartDef { element: Some(Element::Earth), size: 2, ..extra("trapdoor", 3, 1, &[Burrow], 0.5) };
/// Head extra: its bites have 35% to stun for 1 turn. GUESS.
pub static AMBUSH_FANGS: PartDef =
    extra("ambush fangs", 2, 1, &[BiteInflict(Inflict::new(Stun, 0, 1).with_chance(35))], 0.0);

/// Giant trapdoor spider: ambush fangs, eight legs, a trapdoor to hide in.
pub fn giant_trapdoor_spider(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &TRAPDOOR_SPIDER_HEAD,
        &TRAPDOOR_SPIDER_ABDOMEN,
        &[(&TRAPDOOR_SPIDER_LEG, 8)],
        &[],
        &[(&AMBUSH_FANGS, 0), (&TRAPDOOR, 1)],
    )
}

// ---- Giant water bug: tier 3, size 3, predator. Seizes and dissolves. ----

pub static WATER_BUG_HEAD: PartDef =
    head("giant water bug head", HEAD_X1_AR, 9, 2, 6.0, 6, hit("pierce", 4, 6, 1, DamageType::Sharp));
pub static WATER_BUG_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("giant water bug torso", 22, 3, SIX_X0_AR, 30) };
pub static WATER_BUG_PADDLE_LEG: PartDef = PartDef {
    extra: &[Swims],
    element: Some(Element::Water),
    ..bare_leg("giant water bug paddle leg", 3, 1, 13.0, 0.4)
};
pub static WATER_BUG_FORELEG: PartDef =
    limb("giant water bug raptorial foreleg", Upper, 6, 2, true, 1.5, (0.0, 4.0, 0.2));
/// Raptor grip: a hit holds the target (grab).
pub static RAPTOR_GRIP: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..hand("raptor grip", 5, 2, hit("seize", 3, 5, 2, DamageType::Sharp), 0.10, 0)
};
/// Head extra: its bites poison 1 a turn for 3 turns. Was "digestive
/// spit", which read as a ranged spit; it works through the bite
/// (consistency audit, finding 44). GUESS.
/// Wood (digestive acid): its poison is Wood poison.
pub static DIGESTIVE_SALIVA: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("digestive saliva", 1, 1, &[BiteInflict(Inflict::new(Poison, 1, 3))], 0.0)
};

/// Giant water bug: a beak with digestive saliva, two raptorial forelegs that
/// grab, four paddle legs.
pub fn giant_water_bug(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &WATER_BUG_HEAD,
        &WATER_BUG_TORSO,
        &[(&WATER_BUG_PADDLE_LEG, 4)],
        &[(&WATER_BUG_FORELEG, Some(&RAPTOR_GRIP)), (&WATER_BUG_FORELEG, Some(&RAPTOR_GRIP))],
        &[(&DIGESTIVE_SALIVA, 0)],
    )
}

// ---- Giant isopod: tier 3, size 3, neutral. A slow armoured scavenger. ----

pub static ISOPOD_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("giant isopod head", ANIMAL_HEAD_SLOTS, 8, 2, 5.0, 4, hit("bite", 3, 5, 2, DamageType::Sharp))
};
/// Plated: armour 2 (armored, and 1 more off hits on any torso).
pub static ISOPOD_TORSO: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    extra: &[TorsoArmour(1)],
    point_bonus: 1.0,
    ..torso("giant isopod plated torso", 24, 3, FOURTEEN_X2_AR, 45)
};
/// Short legs: speed about 70.
pub static ISOPOD_LEG: PartDef = bare_leg("giant isopod short leg", 2, 1, 6.0, 0.1);
/// Torso extra: +3 armour while it stood still. GUESS.
pub static ROLL_UP: PartDef = PartDef { size: 2, ..extra("roll-up plates", 3, 1, &[WhenStill(&Armour(3))], 1.0) };
/// Torso extra: heals 2 HP when it kills or tears a part off. GUESS.
pub static SCAVENGER_GUT: PartDef = extra("scavenger gut", 2, 1, &[Feed(2)], 0.5);

/// Giant isopod: a plated torso on fourteen short legs; rolls up and
/// scavenges.
pub fn giant_isopod(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &ISOPOD_HEAD,
        &ISOPOD_TORSO,
        &[(&ISOPOD_LEG, 14)],
        &[],
        &[(&ROLL_UP, 1), (&SCAVENGER_GUT, 1)],
    )
}

// ---- Giant coconut crab: tier 4, size 4, neutral. A thieving crusher. ----

pub static COCONUT_CRAB_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("giant coconut crab head", ANIMAL_HEAD_SLOTS, 10, 2, 5.0, 6, hit("nip", 2, 4, 1, DamageType::Sharp))
};
pub static COCONUT_CRAB_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("giant coconut crab armoured torso", 34, 4, TEN_X1_AR, 35) };
pub static COCONUT_CRAB_LEG: PartDef = bare_leg("giant coconut crab leg", 4, 2, 9.0, 0.2);
pub static COCONUT_CRAB_ARM: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..limb("giant coconut crab arm", Upper, 9, 2, true, 1.0, (0.0, 5.0, 0.1))
};
/// Crushing grip: a hit holds the target (grab).
pub static CRUSHING_CLAW: PartDef = PartDef {
    armored: true,
    extra: &[Grab { damage: 0 }],
    point_bonus: 1.0,
    ..hand("crushing claw", 10, 3, hit("crush", 4, 7, 3, DamageType::Blunt), 0.10, 0)
};
/// Torso extra: robber's instinct, it snatches gear off the floor like
/// the crow.
pub static ROBBERS_INSTINCT: PartDef = extra("robber's instinct", 2, 1, &[ThievingCrop], 0.0);

/// Giant coconut crab: an armoured torso, two huge crushing claws, eight
/// legs, a robber's instinct.
pub fn giant_coconut_crab(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &COCONUT_CRAB_HEAD,
        &COCONUT_CRAB_TORSO,
        &[(&COCONUT_CRAB_LEG, 8)],
        &[(&COCONUT_CRAB_ARM, Some(&CRUSHING_CLAW)), (&COCONUT_CRAB_ARM, Some(&CRUSHING_CLAW))],
        &[(&ROBBERS_INSTINCT, 1)],
    )
}

// ---- Giant hercules beetle: tier 4, size 4, neutral. Tosses with its horn. ----

/// The long horn: its gore holds the target (pincer horn: grab). A gore is
/// sharp, like every other gore (consistency audit, finding 41).
pub static HERCULES_BEETLE_HEAD: PartDef = PartDef {
    armored: true,
    extra: &[Grab { damage: 0 }],
    point_bonus: 1.0,
    ..head("giant hercules beetle horned head", HEAD_X1_AR, 12, 2, 5.0, 5, hit("gore", 3, 6, 3, DamageType::Sharp))
};
/// Armour 2 (armored, and 1 more off hits on any torso), 40 HP.
pub static HERCULES_BEETLE_SHELL: PartDef = PartDef {
    armored: true,
    extra: &[TorsoArmour(1)],
    point_bonus: 1.0,
    ..torso("giant hercules beetle shell", 40, 4, SIX_X1_AR, 40)
};
/// Strong legs that kick (1-2 blunt). Speed about 90 with wings.
pub static HERCULES_BEETLE_LEG: PartDef = PartDef {
    attack: hit("kick", 1, 2, 2, DamageType::Blunt),
    ..bare_leg("giant hercules beetle leg", 4, 2, 12.0, 0.2)
};
/// Head extra: horn toss, +3 damage on a charge (2+ straight steps), and
/// the charge throws the target back.
pub static HORN_TOSS: PartDef = extra("horn toss", 2, 1, &[Charge(3), ChargeKnockback], 1.0);

/// Giant hercules beetle: a grabbing horn, a tough shell, kicking legs,
/// beetle wings.
pub fn giant_hercules_beetle(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &HERCULES_BEETLE_HEAD,
        &HERCULES_BEETLE_SHELL,
        &[(&HERCULES_BEETLE_LEG, 6)],
        &[],
        &[(&HORN_TOSS, 0), (&BEETLE_WINGS, 1)],
    )
}

// ---- Giant lobster: tier 4, size 4, predator. Two claws, regrows limbs. ----

pub static LOBSTER_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("giant lobster head", HEAD_X1_AR, 10, 2, 5.0, 6, hit("nip", 2, 3, 1, DamageType::Sharp))
};
/// Armour 2 (armored, and 1 more off hits on any torso).
pub static LOBSTER_TORSO: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    extra: &[TorsoArmour(1)],
    point_bonus: 1.0,
    ..torso("giant lobster torso", 28, 4, TEN_X2_AR, 35)
};
pub static LOBSTER_LEG: PartDef = bare_leg("giant lobster walking leg", 3, 1, 9.0, 0.2);
pub static LOBSTER_ARM: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..limb("giant lobster arm", Upper, 8, 2, true, 1.0, (0.0, 5.0, 0.1)) };
/// Crusher claw: its blow ignores 1 armour (bone-crusher).
pub static CRUSHER_CLAW: PartDef = PartDef {
    armored: true,
    extra: &[BoneCrusher(1)],
    point_bonus: 1.0,
    ..hand("crusher claw", 9, 3, hit("crush", 4, 6, 3, DamageType::Blunt), 0.10, 0)
};
pub static CUTTER_CLAW: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..hand("cutter claw", 7, 2, hit("snip", 2, 4, 2, DamageType::Sharp), 0.10, 0)
};
/// Torso extra: every 30 turns a lost limb regrows (moult).
pub static MOULTING_SHELL: PartDef = extra("moulting shell", 3, 1, &[Moult(30)], 1.0);
/// Torso extra: a flick of the fan tail throws it clear (+1 evasion).
pub static FAN_TAIL: PartDef =
    PartDef { element: Some(Element::Water), size: 2, ..extra("fan tail", 3, 1, &[Evasion(1.0), Swims], 0.0) };

/// Giant lobster: antennae, a crusher and a cutter claw, eight walking
/// legs, a fan tail and a moulting shell.
pub fn giant_lobster(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &LOBSTER_HEAD,
        &LOBSTER_TORSO,
        &[(&LOBSTER_LEG, 8)],
        &[(&LOBSTER_ARM, Some(&CRUSHER_CLAW)), (&LOBSTER_ARM, Some(&CUTTER_CLAW))],
        &[(&ANTENNAE, 0), (&MOULTING_SHELL, 1), (&FAN_TAIL, 1)],
    )
}

// ---- Giant camel spider: tier 4, size 4, predator. Fast and shredding. ----

/// Twin chelicerae.
pub static CAMEL_SPIDER_HEAD: PartDef =
    head("giant camel spider head", HEAD_X1_AR, 10, 2, 7.0, 7, hit("shred", 3, 5, 2, DamageType::Sharp));
pub static CAMEL_SPIDER_TORSO: PartDef = torso("giant camel spider torso", 22, 4, TEN_X1_AR, 30);
/// Speed about 150.
pub static CAMEL_SPIDER_LEG: PartDef = bare_leg("giant camel spider leg", 4, 2, 34.0, 0.2);
/// Long feeling pedipalps: they steady its strikes.
pub static CAMEL_SPIDER_PEDIPALP: PartDef =
    PartDef { slots: &[], ..limb("giant camel spider pedipalp", Upper, 5, 2, true, 1.5, (0.0, 8.0, 0.4)) };
/// Head extra: shredding jaws. They no longer bleed: only Metal sources
/// inflict Bleed (elemental damage, Chig F5), so this is a plain organ
/// now. GUESS.
pub static SHREDDING_JAWS: PartDef = extra("shredding jaws", 2, 1, &[], 0.0);
/// Torso extra: +2 evasion. Was "sprinting legs": named apart from the
/// tiger beetle's charging legs and the hypsilophodon's runner leg
/// (consistency audit, finding 44).
pub static DARTING_LEGS: PartDef = extra("darting legs", 2, 1, &[Evasion(2.0)], 0.0);

/// Giant camel spider: twin chelicerae, two pedipalps, eight fast legs,
/// darting legs.
pub fn giant_camel_spider(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &CAMEL_SPIDER_HEAD,
        &CAMEL_SPIDER_TORSO,
        &[(&CAMEL_SPIDER_LEG, 8)],
        &[(&CAMEL_SPIDER_PEDIPALP, None), (&CAMEL_SPIDER_PEDIPALP, None)],
        &[(&SHREDDING_JAWS, 0), (&DARTING_LEGS, 1)],
    )
}

// ---- Giant eurypterid: tier 5, size 5, predator. A sea scorpion. ----

/// A sea scorpion kills with its claws, not its small mouth: bite 2-4 to
/// 1-2 when the claws went up (consistency audit, finding 40).
pub static EURYPTERID_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("giant eurypterid head", HEAD_X1_AR, 12, 3, 4.0, 8, hit("bite", 1, 2, 2, DamageType::Sharp))
};
/// Armour 2 (armored, and 1 more off hits on any torso). 30 HP to 25 to
/// pay for the harder claws and keep it in tier 5 (consistency audit,
/// finding 40). GUESS.
pub static EURYPTERID_TORSO: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    extra: &[TorsoArmour(1)],
    point_bonus: 1.0,
    ..torso("giant eurypterid torso", 25, 5, TEN_X1_AR, 25)
};
pub static EURYPTERID_LEG: PartDef = bare_leg("giant eurypterid walking leg", 5, 2, 14.0, 0.1);
pub static EURYPTERID_PADDLE: PartDef = PartDef {
    extra: &[Swims],
    element: Some(Element::Water),
    ..bare_leg("giant eurypterid paddle leg", 5, 2, 16.0, 0.3)
};
pub static EURYPTERID_ARM: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..limb("giant eurypterid raptorial arm", Upper, 12, 3, true, 1.5, (0.0, 5.0, 0.1))
};
/// Spined arms: a hit holds the target (grab). Impale 2-3 to 3-5: the
/// tier 5 claw was below the tier 3 water bug's grabbing claw
/// (consistency audit, finding 40). GUESS.
pub static SPINED_CLAW: PartDef = PartDef {
    armored: true,
    extra: &[Grab { damage: 0 }],
    point_bonus: 1.0,
    ..hand("spined claw", 10, 3, hit("impale", 3, 5, 3, DamageType::Sharp), 0.10, 0)
};
/// Torso extra: a spiked telson that rakes every adjacent tile (sweep),
/// joining every bump. "Rake", not "lash": its spikes cut, and a lash is
/// a blunt blow everywhere else (consistency audit, finding 41).
pub static TELSON_LASH: PartDef =
    PartDef { size: 3, attack: hit("rake", 2, 4, 3, DamageType::Sharp), ..extra("spiked telson", 8, 1, &[Sweep], 1.5) };
/// Head extra: sea-scorpion eyes, big compound eyes: +2 accuracy and +3
/// vision. One part: it had "compound eyes" and "sea-scorpion eyes" as two
/// extras for the same organ (consistency audit, finding 44).
pub static SEA_SCORPION_EYES: PartDef =
    PartDef { element: Some(Element::Water), ..extra("sea-scorpion eyes", 2, 1, &[Accuracy(2.0), Vision(3)], 1.0) };

/// Giant eurypterid: sea-scorpion eyes, an armoured torso, two spined
/// grabbing arms, six walking and two paddle legs, a raking spiked
/// telson.
pub fn giant_eurypterid(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &EURYPTERID_HEAD,
        &EURYPTERID_TORSO,
        &[(&EURYPTERID_LEG, 6), (&EURYPTERID_PADDLE, 2)],
        &[(&EURYPTERID_ARM, Some(&SPINED_CLAW)), (&EURYPTERID_ARM, Some(&SPINED_CLAW))],
        &[(&SEA_SCORPION_EYES, 0), (&TELSON_LASH, 1)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::bugs::tests::{check_body, print_stats};
    use crate::game::Species;

    /// Each species with its glyph and size class from the list.
    const ARTHROPODS_B2: [(Species, char, i32); 20] = [
        (Species::GiantSilverfish, 's', 1),
        (Species::GiantStickInsect, 'i', 2),
        (Species::GiantLocust, 'l', 2),
        (Species::GiantAssassinBug, 'b', 2),
        (Species::GiantMoleCricket, 'c', 2),
        (Species::GiantVelvetAnt, 'a', 2),
        (Species::GiantHorseshoeCrab, 'c', 3),
        (Species::GiantAntlion, 'a', 2),
        (Species::GiantVinegaroon, 'v', 2),
        (Species::GiantWolfSpider, 's', 3),
        (Species::GiantTigerBeetle, 'b', 3),
        (Species::GiantMantisShrimp, 's', 3),
        (Species::GiantTrapdoorSpider, 's', 3),
        (Species::GiantWaterBug, 'b', 3),
        (Species::GiantIsopod, 'i', 3),
        (Species::GiantCoconutCrab, 'C', 4),
        (Species::GiantHerculesBeetle, 'B', 4),
        (Species::GiantLobster, 'L', 4),
        (Species::GiantCamelSpider, 'S', 4),
        (Species::GiantEurypterid, 'E', 5),
    ];

    #[test]
    fn arthropods_b2_build_with_their_glyph_size_and_an_extra() {
        let mut ids = IdGen::default();
        for (s, glyph, size) in ARTHROPODS_B2 {
            let b = s.body(&mut ids);
            check_body(s.name(), &b, size);
            assert_eq!(s.glyph(), glyph, "{}: glyph", s.name());
            assert_eq!(s.bold(), size >= 5, "{}: bold", s.name());
            assert!(b.intelligence_tier() < 3, "{}: intelligence tier", s.name());
            print_stats(s.name(), &b);
        }
    }

    #[test]
    fn arthropods_b2_parts_are_in_the_catalogue() {
        let mut ids = IdGen::default();
        for (s, _, _) in ARTHROPODS_B2 {
            for p in &s.body(&mut ids).parts {
                assert!(
                    ALL_PARTS.iter().any(|d| std::ptr::eq(*d, p.def)),
                    "{}: {} not in ALL_PARTS",
                    s.name(),
                    p.name()
                );
            }
        }
    }

    #[test]
    fn arthropods_b2_rule_extras_sit_on_the_right_part() {
        let has = |d: &PartDef, e: ExtraEffect| d.extra.contains(&e);
        assert!(has(&ANTLION_HEAD, Grab { damage: 0 }) && ANTLION_HEAD.attack.is_some());
        assert!(has(&CRUSHING_CLAW, Grab { damage: 0 }) && CRUSHING_CLAW.attack.is_some());
        assert!(has(&RAPTOR_GRIP, Grab { damage: 0 }));
        assert!(has(&SPINED_CLAW, Grab { damage: 0 }));
        assert!(has(&HERCULES_BEETLE_HEAD, Grab { damage: 0 }));
        assert!(has(&CRUSHER_CLAW, BoneCrusher(1)));
        assert!(has(&TELSON_LASH, Sweep) && TELSON_LASH.attack.is_some());
        assert!(has(&SPIDERLING_BROOD, Brood { pct: 50, torso: true, young: crate::game::Species::Spiderling }));
        assert!(has(&MOULTING_SHELL, Moult(30)));
        for d in [&DIGGING_SPURS, &PIT_LURKER, &TRAPDOOR] {
            assert!(has(d, Burrow));
        }
        let mut ids = IdGen::default();
        assert_eq!(giant_locust(&mut ids).leap(), Some((4, 5)));
        assert_eq!(giant_tiger_beetle(&mut ids).charge_bonus(), 3);
        assert_eq!(giant_vinegaroon(&mut ids).ranged_attacks().len(), 1);
    }
}
