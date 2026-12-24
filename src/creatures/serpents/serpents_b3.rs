//! Creature batch 3, dragons and serpents (group Serpent): the 61 species
//! of "Dragons and serpents: 61 more" in
//! handoff/notes/batch3/doc-snapshot.txt, asp to yinglong. No rules of
//! its own: every effect is an existing extra, and the shared batch 3
//! rules (Sticky hide, Snatch, Rise again, Element-fed) sit on parts here
//! as data only (the rules builder gives them their behaviour).
//!
//! Bodies are head-rooted: index 0 is the head, then the body.
//! - Serpents are a head on a chain of segments (part rules, section 5:
//!   no new slithering torso). The front segment hangs from the head and
//!   holds the empty head slot of the head-rooted convention; every
//!   further coil hangs from the one before it, so a cut segment takes
//!   everything behind it. A legless body crawls: belly scales (an
//!   extra) give it its speed, and lose it when they are cut off.
//!   Tier 1 and 2 segments carry four slots (the torso slot band). Coils
//!   are kept at the cheapest price their tier's band allows (the front
//!   segment carries the HP), and some serpents also lash with a tail tip
//!   (one bite a bump was not enough for their tier).
//! - Head prices cap bites (head points band), so tier 2 and 4 heads sit
//!   at the top of their band; statuses that would push a head past it
//!   sit on fang extras instead.
//! - Dragons and drakes are a head on a torso with legs, feet and wings
//!   (`segmented_body` takes extra heads, limbs and extras on any part).
//!
//! Elemental statuses come only from parts of their element (Chig F5,
//! `el_data_tests`): a water serpent's muddying bite is an Earth part
//! (river mud), a bleeding bite a Metal one. Every number is a GUESS,
//! tuned with `SIM_ONLY=... cargo test --release sim_only -- --ignored
//! --nocapture` into the tier bands.

use crate::body::*;
use crate::creatures::fantastic::SMALL_LEATHER_WINGS;
use crate::creatures::parts::*;
use crate::creatures::{DRAGON_WINGS, FEATHERED_WINGS, LEATHER_WINGS};
use crate::element::Element;
use crate::game::Species;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use DamageType::{Blunt, Elemental, Sharp};
use Element::{Earth, Fire, Lightning, Metal, Water, Wood};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// A natural shot: verb, damage, size, kind, range, charges, recharge and
/// status.
#[allow(clippy::too_many_arguments)]
const fn serpent_shot(
    verb: &'static str,
    damage: (i32, i32),
    size: i32,
    kind: DamageType,
    max: i32,
    charges: u32,
    recharge: u32,
    inflict: Option<Inflict>,
) -> Option<NaturalRanged> {
    Some(NaturalRanged {
        verb,
        damage,
        size,
        kind,
        range: RangeDef { min: 1, max, falloff: 5.0 },
        charges,
        recharge,
        inflict,
    })
}

/// A shooting extra: the shot on an extra of this element.
const fn elemental_shooter(
    name: &'static str,
    max_hp: i32,
    size: i32,
    element: Option<Element>,
    ranged: Option<NaturalRanged>,
    effects: &'static [ExtraEffect],
) -> PartDef {
    PartDef { element, ranged, ..extra(name, max_hp, size, effects, 0.0) }
}

/// Spec of a limb: the limb, its end piece, its slot and the index of
/// the part it hangs from.
type Sp3Limb = (&'static PartDef, Option<&'static PartDef>, LimbPos, usize);

/// A head-rooted body: the head (index 0), then the segments, each on the
/// one before it (1, 2, ...), then extra heads, limbs (with their end
/// pieces after them) and extras, each on the part at the index given
/// (indices count the head, segments and extra heads, in order).
fn segmented_body(
    ids: &mut IdGen,
    head: &'static PartDef,
    segs: &[&'static PartDef],
    heads: &[(&'static PartDef, usize)],
    limbs: &[Sp3Limb],
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let mut spec = vec![(head, None, Lower)];
    for (i, s) in segs.iter().enumerate() {
        spec.push((*s, Some(i), Lower));
    }
    spec.extend(heads.iter().map(|(h, at)| (*h, Some(*at), Lower)));
    // Extras may hang on heads too: map the given index straight through.
    let first_limb = spec.len();
    spec.extend(limbs.iter().map(|(l, _, pos, at)| (*l, Some(*at), *pos)));
    for (i, (_, end, pos, _)) in limbs.iter().enumerate() {
        if let Some(end) = end {
            spec.push((*end, Some(first_limb + i), *pos));
        }
    }
    spec.extend(extras.iter().map(|(def, at)| (*def, Some(*at), Lower)));
    build(ids, &spec)
}

/// A serpent: a head on `n` segments (the front, then `n - 1` coils), with
/// extras on the parts at the indices given (0 the head, 1 the front, 2
/// the first coil, ...).
fn snake_of_segments(
    ids: &mut IdGen,
    head: &'static PartDef,
    front: &'static PartDef,
    coil: &'static PartDef,
    n: usize,
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let mut segs = vec![front];
    segs.extend(std::iter::repeat_n(coil, n.saturating_sub(1)));
    segmented_body(ids, head, &segs, &[], &[], extras)
}

/// The same limb `N` times on the part at `at`.
fn same_legs<const N: usize>(
    leg: &'static PartDef,
    end: Option<&'static PartDef>,
    pos: LimbPos,
    at: usize,
) -> [Sp3Limb; N] {
    [(leg, end, pos, at); N]
}

// Slots.
/// A head holding the body.
const SP3_HEAD: &[Category] = &[S];
/// A head holding the body and one extra.
const SP3_HEAD_X: &[Category] = &[S, X];
/// A small serpent's front segment (tier 1-2: four slots).
const SP3_FRONT4: &[Category] = &[H, S, X, X];
/// A small serpent's coil (tier 1-2: four slots).
const SP3_COIL4: &[Category] = &[S, X, X, X];
/// A big serpent's front segment.
const SP3_FRONT: &[Category] = &[H, S, X];
/// A big serpent's coil.
const SP3_COIL: &[Category] = &[S, X];
/// A front segment with two short legs.
const SP3_FRONT_LL: &[Category] = &[H, S, L, L, X];
/// A front segment with four short legs.
const SP3_FRONT_LLLL: &[Category] = &[H, S, L, L, L, L, X];
/// A four-legged body and one extra.
const SP3_FOUR_X: &[Category] = &[H, L, L, L, L, X];
/// A four-legged body and two extras (wings and one more).
const SP3_FOUR_XX: &[Category] = &[H, L, L, L, L, X, X];
/// A four-legged body and three extras.
const SP3_FOUR_XXX: &[Category] = &[H, L, L, L, L, X, X, X];

// ---- Shared parts ----

/// Segment extra: a small serpent's belly scales. A legless body crawls;
/// these add +20 speed. Priced as a plain extra (+15 speed = 1 point).
/// GUESS.
pub static SP3_BELLY_SCALES: PartDef = extra("belly scales", 2, 1, &[Speed(20.0)], 1.0);
/// Segment extra: a big serpent's belly scales, +40 speed and +2
/// evasion (a weaving body). GUESS.
pub static SP3_GREAT_BELLY_SCALES: PartDef = extra("great belly scales", 5, 2, &[Speed(40.0), Evasion(2.0)], 2.0);

/// Tail extra: a big serpent's tail tip lashes with every bump, 2-4. Not
/// in the list: legless serpents with one bite fell far short of their
/// tier in the sim, so the ones that needed it lash with their tails too.
/// GUESS.
pub static SP3_LASHING_TAIL: PartDef =
    PartDef { attack: blunt("lash", 2, 4, 2), ..extra("lashing tail", 5, 2, &[], 1.0) };
/// Tail extra: a huge serpent's heavy tail tip, lashing 3-5. GUESS.
pub static SP3_HEAVY_LASHING_TAIL: PartDef =
    PartDef { attack: blunt("lash", 3, 5, 2), ..extra("heavy lashing tail", 7, 2, &[], 1.0) };
/// Tail extra: a colossal serpent's tail tip, lashing 3-5. GUESS.
pub static SP3_GREAT_LASHING_TAIL: PartDef =
    PartDef { attack: blunt("lash", 3, 5, 3), ..extra("great lashing tail", 8, 3, &[], 0.5) };

// ======================= Tier 1 =======================

// ---- Asp: t1, size 1. Poison bite; pulls its head back. ----

pub static ASP_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 2))],
    point_bonus: 0.5,
    ..head("asp head", SP3_HEAD_X, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1))
};
pub static ASP_BODY: PartDef = torso("asp body", 3, 1, SP3_FRONT4, 15);
pub static ASP_COIL: PartDef = torso("asp coil", 2, 1, SP3_COIL4, 10);
/// Head extra: it pulls its head back out of reach. GUESS.
pub static ASP_NECK: PartDef = extra("asp drawn neck", 1, 1, &[RetractingNeck], 0.0);

pub fn asp(ids: &mut IdGen) -> Body {
    snake_of_segments(ids, &ASP_HEAD, &ASP_BODY, &ASP_COIL, 3, &[(&ASP_NECK, 0), (&SP3_BELLY_SCALES, 1)])
}

// ---- Cerastes: t1, size 1, Earth. A horned sand snake in ambush. ----
// The snapshot row is cut off; the body comes from the older
// dragons-serpents.md: horn jab, WhenStill(Evasion) buried in ambush.

pub static CERASTES_HEAD: PartDef = head("cerastes head", SP3_HEAD_X, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static CERASTES_BODY: PartDef =
    PartDef { element: Some(Earth), ..torso("cerastes sandy body", 3, 1, SP3_FRONT4, 15) };
pub static CERASTES_COIL: PartDef = torso("cerastes coil", 2, 1, SP3_COIL4, 10);
/// Head extra: brow horns that jab with every bump. GUESS.
pub static CERASTES_HORNS: PartDef =
    PartDef { attack: sharp("gore", 1, 1, 1), ..extra("cerastes brow horns", 1, 1, &[], 0.0) };
/// Segment extra: lying buried, +3 evasion after standing still. GUESS.
pub static CERASTES_AMBUSH: PartDef = extra("sand-buried scales", 2, 1, &[WhenStill(&Evasion(3.0))], 0.5);

pub fn cerastes(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &CERASTES_HEAD,
        &CERASTES_BODY,
        &CERASTES_COIL,
        3,
        &[(&CERASTES_HORNS, 0), (&SP3_BELLY_SCALES, 1), (&CERASTES_AMBUSH, 2)],
    )
}

// ---- Dipsas: t1, size 1, Fire. A thirst viper; quick. ----

pub static DIPSAS_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Weakened, 1, 3).with_chance(50))],
    ..head("dipsas head", SP3_HEAD, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1))
};
pub static DIPSAS_BODY: PartDef = PartDef { element: Some(Fire), ..torso("dipsas parched body", 3, 1, SP3_FRONT4, 15) };
pub static DIPSAS_COIL: PartDef = torso("dipsas coil", 2, 1, SP3_COIL4, 10);
/// Segment extra: a darting viper, +25 speed. GUESS.
pub static DIPSAS_DART: PartDef = extra("darting scales", 2, 1, &[Speed(25.0)], 1.5);

pub fn dipsas(ids: &mut IdGen) -> Body {
    snake_of_segments(ids, &DIPSAS_HEAD, &DIPSAS_BODY, &DIPSAS_COIL, 3, &[(&DIPSAS_DART, 1)])
}

// ---- Dragonet: t1, size 1, Lightning. A cat-sized winged dragon. ----

pub static DRAGONET_HEAD: PartDef = head("dragonet head", SP3_HEAD_X, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static DRAGONET_TORSO: PartDef =
    PartDef { element: Some(Lightning), ..torso("dragonet torso", 4, 1, SP3_FOUR_XX, 15) };
pub static DRAGONET_LEG: PartDef = leg("dragonet leg", 1, 1, 14.0, 0.5);
pub static DRAGONET_FOOT: PartDef = foot("dragonet clawed foot", 1, 1, sharp("claw", 1, 1, 1), 0.05);
/// Head extra: a spark, 2 tiles, once every 6 turns; it may stun 1 turn.
/// GUESS.
pub static DRAGONET_SPARK: PartDef = elemental_shooter(
    "spark gland",
    1,
    1,
    Some(Lightning),
    serpent_shot("spark", (1, 1), 1, Elemental, 2, 1, 6, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
    &[],
);
/// Torso extra: a nimble little flier, +2 evasion. GUESS.
pub static DRAGONET_AGILITY: PartDef = extra("dragonet agility", 1, 1, &[Evasion(2.0)], 0.0);

pub fn dragonet(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &DRAGONET_HEAD,
        &[&DRAGONET_TORSO],
        &[],
        &same_legs::<4>(&DRAGONET_LEG, Some(&DRAGONET_FOOT), Lower, 1),
        &[(&DRAGONET_SPARK, 0), (&SMALL_LEATHER_WINGS, 1), (&DRAGONET_AGILITY, 1)],
    )
}

// ---- Ember drakeling: t1, size 2, Fire. A wingless little drake. ----

pub static DRAKELING_HEAD: PartDef = head("drakeling head", SP3_HEAD_X, 4, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static DRAKELING_TORSO: PartDef =
    PartDef { element: Some(Fire), ..torso("drakeling ember torso", 6, 2, SP3_FOUR_X, 15) };
pub static DRAKELING_LEG: PartDef = leg("drakeling leg", 2, 1, 14.0, 0.4);
pub static DRAKELING_FOOT: PartDef = foot("drakeling clawed foot", 1, 1, sharp("claw", 1, 1, 1), 0.05);
/// Head extra: ember spit, 2 tiles, 2 charges, every 6 turns; 30% to set
/// the target burning. GUESS.
pub static EMBER_SPIT: PartDef = elemental_shooter(
    "ember gland",
    1,
    1,
    Some(Fire),
    serpent_shot("spit", (1, 2), 1, Elemental, 2, 2, 6, Some(Inflict::new(Burning, 1, 2).with_chance(30))),
    &[],
);
/// Torso extra: fire feeds it. GUESS.
pub static EMBER_HEART: PartDef = PartDef { element: Some(Fire), ..extra("ember heart", 2, 1, &[ElementFed], 0.5) };

pub fn ember_drakeling(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &DRAKELING_HEAD,
        &[&DRAKELING_TORSO],
        &[],
        &same_legs::<4>(&DRAKELING_LEG, Some(&DRAKELING_FOOT), Lower, 1),
        &[(&EMBER_SPIT, 0), (&EMBER_HEART, 1)],
    )
}

// ---- Haemorrhois: t1, size 1. A thin red snake whose bite bleeds. ----
// Bleed only from Metal: its fangs are a Metal part.

pub static HAEMORRHOIS_HEAD: PartDef = head("haemorrhois head", SP3_HEAD_X, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static HAEMORRHOIS_BODY: PartDef = torso("haemorrhois body", 3, 1, SP3_FRONT4, 15);
pub static HAEMORRHOIS_COIL: PartDef = torso("haemorrhois coil", 2, 1, SP3_COIL4, 10);
/// Head extra: its bites bleed 1 for 3 turns (40%), and it never bleeds
/// itself. GUESS.
pub static HAEMORRHOIS_FANGS: PartDef = PartDef {
    element: Some(Metal),
    ..extra("haemorrhois fangs", 1, 1, &[BiteInflict(Inflict::new(Bleed, 1, 3).with_chance(40)), BleedProof], 0.0)
};

pub fn haemorrhois(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &HAEMORRHOIS_HEAD,
        &HAEMORRHOIS_BODY,
        &HAEMORRHOIS_COIL,
        3,
        &[(&HAEMORRHOIS_FANGS, 0), (&SP3_BELLY_SCALES, 1)],
    )
}

// ---- Hoop snake: t1, size 2. Rolls along with its tail in its mouth. ----

pub static HOOP_SNAKE_HEAD: PartDef = head("hoop snake head", SP3_HEAD, 4, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static HOOP_SNAKE_BODY: PartDef = torso("hoop snake body", 4, 2, SP3_FRONT4, 15);
pub static HOOP_SNAKE_COIL: PartDef = torso("hoop snake coil", 3, 1, SP3_COIL4, 10);
/// Segment extra: rolling, +20 speed, and a charge hits 1 harder. GUESS.
pub static HOOP_ROLL: PartDef = extra("hoop roll", 2, 1, &[Speed(20.0), Charge(1)], 1.5);
/// Tail extra: a venomous tail sting, poison 1 for 2 turns. GUESS.
pub static HOOP_STING: PartDef = PartDef {
    attack: sharp("sting", 1, 1, 1),
    ..extra("hoop snake tail sting", 1, 1, &[StrikeInflict(Inflict::new(Poison, 1, 2))], 0.0)
};

pub fn hoop_snake(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &HOOP_SNAKE_HEAD,
        &HOOP_SNAKE_BODY,
        &HOOP_SNAKE_COIL,
        4,
        &[(&HOOP_ROLL, 1), (&HOOP_STING, 4)],
    )
}

// ---- Hypnale: t1, size 1, Water. A drowsy snake whose bite sends you to sleep. ----

pub static HYPNALE_HEAD: PartDef = head("hypnale head", SP3_HEAD_X, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static HYPNALE_BODY: PartDef = PartDef { element: Some(Water), ..torso("hypnale body", 3, 1, SP3_FRONT4, 15) };
pub static HYPNALE_COIL: PartDef = torso("hypnale coil", 2, 1, SP3_COIL4, 10);
/// Head extra: its bites may put the target to sleep for 2 turns (20%).
/// GUESS.
pub static HYPNALE_FANGS: PartDef =
    extra("sleep-venom fangs", 1, 1, &[BiteInflict(Inflict::new(Sleep, 0, 2).with_chance(20))], 0.0);
/// Segment extra: small things miss it, +2 evasion against size 1. GUESS.
pub static HYPNALE_SCALES: PartDef = extra("hypnale slick scales", 2, 1, &[SmallEvasion(2.0), Speed(10.0)], 0.5);

pub fn hypnale(ids: &mut IdGen) -> Body {
    snake_of_segments(ids, &HYPNALE_HEAD, &HYPNALE_BODY, &HYPNALE_COIL, 3, &[(&HYPNALE_FANGS, 0), (&HYPNALE_SCALES, 1)])
}

// ---- Jaculus: t1, size 1, Wood. The javelin snake: leaps from cover. ----

pub static JACULUS_HEAD: PartDef = head("jaculus head", SP3_HEAD, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static JACULUS_BODY: PartDef = PartDef { element: Some(Wood), ..torso("jaculus body", 3, 1, SP3_FRONT4, 15) };
pub static JACULUS_COIL: PartDef = torso("jaculus coil", 2, 1, SP3_COIL4, 10);
/// Segment extra: a javelin leap of 4 tiles every 6 turns, a charge hits
/// 1 harder. GUESS.
pub static JACULUS_SPRING: PartDef = extra("javelin muscles", 2, 1, &[Leap(4, 6), Charge(1)], 1.0);

pub fn jaculus(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &JACULUS_HEAD,
        &JACULUS_BODY,
        &JACULUS_COIL,
        3,
        &[(&JACULUS_SPRING, 1), (&SP3_BELLY_SCALES, 2)],
    )
}

// ---- Joint snake: t1, size 1, Earth. Glassy; its pieces crawl back. ----

pub static JOINT_SNAKE_HEAD: PartDef = head("joint snake head", SP3_HEAD_X, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static JOINT_SNAKE_BODY: PartDef =
    PartDef { element: Some(Earth), ..torso("joint snake glassy body", 3, 1, SP3_FRONT4, 15) };
pub static JOINT_SNAKE_COIL: PartDef = torso("joint snake joint", 2, 1, SP3_COIL4, 10);
/// Tail extra: the tail tip takes a hit and drops off. GUESS.
pub static JOINT_SNAKE_TIP: PartDef = extra("joint snake tail tip", 2, 1, &[Decoy], 0.5);
/// Head extra: lost pieces crawl back and rejoin after 5 turns. GUESS.
pub static JOINT_SNAKE_KNIT: PartDef =
    extra("rejoining sinews", 1, 1, &[BoneKnit { turns: 5, heads_only: false }], 1.0);

pub fn joint_snake(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &JOINT_SNAKE_HEAD,
        &JOINT_SNAKE_BODY,
        &JOINT_SNAKE_COIL,
        4,
        &[(&JOINT_SNAKE_KNIT, 0), (&SP3_BELLY_SCALES, 1), (&JOINT_SNAKE_TIP, 4)],
    )
}

// ---- Prester: t1, size 1, Fire. Its bite swells and sears. ----

pub static PRESTER_HEAD: PartDef = PartDef {
    element: Some(Fire),
    extra: &[BiteInflict(Inflict::new(Burning, 1, 2).with_chance(35))],
    ..head("prester gaping head", SP3_HEAD, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1))
};
pub static PRESTER_BODY: PartDef = torso("prester body", 3, 1, SP3_FRONT4, 15);
pub static PRESTER_COIL: PartDef = torso("prester coil", 2, 1, SP3_COIL4, 10);
/// Segment extra: +2 evasion. GUESS.
pub static PRESTER_SCALES: PartDef = extra("prester flickering scales", 2, 1, &[Evasion(2.0)], 0.0);

pub fn prester(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &PRESTER_HEAD,
        &PRESTER_BODY,
        &PRESTER_COIL,
        3,
        &[(&SP3_BELLY_SCALES, 1), (&PRESTER_SCALES, 2)],
    )
}

// ---- Scitalis: t1, size 1, Lightning. Slow, but its scales glitter. ----

pub static SCITALIS_HEAD: PartDef = head("scitalis head", SP3_HEAD, 3, 1, 4.0, 8, sharp("bite", 1, 1, 1));
pub static SCITALIS_BODY: PartDef =
    PartDef { element: Some(Lightning), ..torso("scitalis body", 4, 1, SP3_FRONT4, 15) };
pub static SCITALIS_COIL: PartDef = torso("scitalis coil", 3, 1, SP3_COIL4, 10);
/// Segment extra: foes stop to stare, 30% of their attacks lost. GUESS.
pub static GLITTERING_SCALES: PartDef = extra("glittering scales", 2, 1, &[Hesitate(30)], 0.5);

pub fn scitalis(ids: &mut IdGen) -> Body {
    snake_of_segments(ids, &SCITALIS_HEAD, &SCITALIS_BODY, &SCITALIS_COIL, 3, &[(&GLITTERING_SCALES, 1)])
}

// ---- Seps: t1, size 1, Water. A tiny pale snake whose bite rots. ----
// Rotting only from Wood: its fangs are a Wood part.

pub static SEPS_HEAD: PartDef = head("seps head", SP3_HEAD_X, 3, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static SEPS_BODY: PartDef = PartDef { element: Some(Water), ..torso("seps pale body", 3, 1, SP3_FRONT4, 15) };
pub static SEPS_COIL: PartDef = torso("seps coil", 2, 1, SP3_COIL4, 10);
/// Head extra: its bites rot, 1 for 3 turns (40%). GUESS.
pub static SEPS_FANGS: PartDef = PartDef {
    element: Some(Wood),
    ..extra("rotting fangs", 1, 1, &[BiteInflict(Inflict::new(Rotting, 1, 3).with_chance(40))], 0.0)
};

pub fn seps(ids: &mut IdGen) -> Body {
    snake_of_segments(ids, &SEPS_HEAD, &SEPS_BODY, &SEPS_COIL, 3, &[(&SEPS_FANGS, 0), (&SP3_BELLY_SCALES, 1)])
}

// ---- Wyrmling: t1, size 2, Metal. A wingless young wyrm. ----

pub static WYRMLING_HEAD: PartDef = head("wyrmling head", SP3_HEAD, 4, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static WYRMLING_TORSO: PartDef = torso("wyrmling torso", 6, 2, SP3_FOUR_X, 15);
pub static WYRMLING_LEG: PartDef = leg("wyrmling leg", 2, 1, 12.0, 0.3);
pub static WYRMLING_FOOT: PartDef = foot("wyrmling clawed foot", 1, 1, sharp("claw", 1, 1, 1), 0.05);
/// Torso extra: metal-sheen scales, armour 1 on the torso. GUESS.
pub static WYRMLING_SCALES: PartDef =
    PartDef { element: Some(Metal), ..extra("metal-sheen scales", 2, 1, &[TorsoArmour(1)], 0.5) };

pub fn wyrmling(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &WYRMLING_HEAD,
        &[&WYRMLING_TORSO],
        &[],
        &same_legs::<4>(&WYRMLING_LEG, Some(&WYRMLING_FOOT), Lower, 1),
        &[(&WYRMLING_SCALES, 1)],
    )
}

// ======================= Tier 2 =======================

// ---- Amphiptere: t2, size 2, Lightning. A winged legless serpent. ----

pub static AMPHIPTERE_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Stun, 0, 1).with_chance(20))],
    element: Some(Lightning),
    ..head("amphiptere head", SP3_HEAD, 8, 1, 6.0, 8, sharp("bite", 2, 4, 1))
};
pub static AMPHIPTERE_BODY: PartDef = torso("amphiptere body", 24, 2, SP3_FRONT4, 30);
pub static AMPHIPTERE_COIL: PartDef = torso("amphiptere coil", 8, 2, SP3_COIL4, 15);
/// Segment extra: feathered serpent wings that buffet (knock back 1) and
/// leap 3 tiles every 5 turns. GUESS.
pub static AMPHIPTERE_WINGS: PartDef = PartDef {
    attack: blunt("buffet", 1, 2, 1),
    ..extra("amphiptere wings", 3, 2, &[Knockback(1), Leap(3, 5), Flies(3)], 0.5)
};

pub fn amphiptere(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &AMPHIPTERE_HEAD,
        &AMPHIPTERE_BODY,
        &AMPHIPTERE_COIL,
        4,
        &[(&AMPHIPTERE_WINGS, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Bolla: t2, size 3, Fire. A sleeping young fire serpent. ----

pub static BOLLA_HEAD: PartDef = head("bolla head", SP3_HEAD_X, 12, 2, 6.0, 8, sharp("bite", 5, 6, 2));
pub static BOLLA_BODY: PartDef = PartDef { element: Some(Fire), ..torso("bolla body", 30, 3, SP3_FRONT4, 30) };
pub static BOLLA_COIL: PartDef = torso("bolla coil", 8, 2, SP3_COIL4, 15);
/// Segment extra: asleep, it heals 2 a turn after standing still; it
/// charges the first foe it sees (+2 on a charge). GUESS.
pub static BOLLA_SLUMBER: PartDef = extra("slumbering coils", 4, 2, &[WhenStill(&Regen(2)), Charge(2)], 1.0);

/// Head extra: ember fangs whose bites set the target burning, 1 for 3
/// turns (50%). GUESS.
pub static BOLLA_FANGS: PartDef = PartDef {
    element: Some(Fire),
    ..extra("ember fangs", 2, 1, &[BiteInflict(Inflict::new(Burning, 1, 3).with_chance(50))], 0.0)
};

pub fn bolla(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &BOLLA_HEAD,
        &BOLLA_BODY,
        &BOLLA_COIL,
        5,
        &[(&BOLLA_FANGS, 0), (&BOLLA_SLUMBER, 1), (&SP3_GREAT_BELLY_SCALES, 2), (&SP3_LASHING_TAIL, 5)],
    )
}

// ---- Drac: t2, size 2, Water. A river drake that drags prey under. ----
// Muddy only from Earth: its jaws are a mud-caked Earth part.

/// Its bite holds and drags, 2 a turn. GUESS.
pub static DRAC_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 2 }],
    point_bonus: 1.0,
    ..head("drac head", SP3_HEAD_X, 10, 1, 6.0, 8, sharp("bite", 4, 6, 1))
};
pub static DRAC_TORSO: PartDef = PartDef { element: Some(Water), ..torso("drac torso", 22, 2, SP3_FOUR_X, 20) };
pub static DRAC_LEG: PartDef = leg("drac leg", 3, 1, 14.0, 0.5);
pub static DRAC_FOOT: PartDef =
    PartDef { extra: &[Swims], ..foot("drac webbed foot", 2, 1, sharp("claw", 1, 1, 1), 0.05) };
/// Head extra: silt-caked teeth whose bites muddy (2 for 2 turns, 40%).
/// GUESS.
pub static DRAC_JAWS: PartDef = PartDef {
    element: Some(Earth),
    ..extra("drac silt-caked teeth", 2, 1, &[BiteInflict(Inflict::new(Muddy, 2, 2).with_chance(40))], 0.0)
};

pub fn drac(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &DRAC_HEAD,
        &[&DRAC_TORSO],
        &[],
        &same_legs::<4>(&DRAC_LEG, Some(&DRAC_FOOT), Lower, 1),
        &[(&DRAC_JAWS, 0)],
    )
}

// ---- Draconcopedes: t2, size 3. A serpent with a woman's face. ----

pub static DRACONCOPEDES_HEAD: PartDef =
    head("draconcopedes maiden head", SP3_HEAD_X, 12, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static DRACONCOPEDES_BODY: PartDef = torso("draconcopedes body", 24, 3, SP3_FRONT4, 30);
pub static DRACONCOPEDES_COIL: PartDef = torso("draconcopedes coil", 8, 2, SP3_COIL4, 15);
/// Head extra: a pleading face, 25% of attacks on it lost. GUESS.
pub static PLEADING_FACE: PartDef = extra("pleading face", 2, 1, &[Hesitate(25)], 0.5);
/// Segment extra: constricting coils squeeze with every bump and hold, 2
/// a turn. GUESS.
pub static DRACONCOPEDES_COILS: PartDef = PartDef {
    attack: blunt("squeeze", 1, 2, 2),
    ..extra("draconcopedes constricting coils", 4, 2, &[Grab { damage: 2 }], 1.0)
};

pub fn draconcopedes(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &DRACONCOPEDES_HEAD,
        &DRACONCOPEDES_BODY,
        &DRACONCOPEDES_COIL,
        5,
        &[(&PLEADING_FACE, 0), (&DRACONCOPEDES_COILS, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Gwiber: t2, size 2, Wood. A Welsh winged viper. ----

pub static GWIBER_HEAD: PartDef = head("gwiber head", SP3_HEAD_X, 12, 1, 6.0, 8, sharp("bite", 5, 6, 1));
pub static GWIBER_BODY: PartDef = PartDef { element: Some(Wood), ..torso("gwiber body", 24, 2, SP3_FRONT4, 30) };
pub static GWIBER_COIL: PartDef = torso("gwiber coil", 8, 2, SP3_COIL4, 15);
/// Segment extra: viper wings, leap 3 tiles every 5 turns. GUESS.
pub static GWIBER_WINGS: PartDef = extra("gwiber wings", 3, 2, &[Leap(3, 5), Speed(10.0), Flies(3)], 1.0);

/// Head extra: venom fangs, poison 2 for 3 turns. GUESS.
pub static GWIBER_FANGS: PartDef = extra("gwiber venom fangs", 2, 1, &[BiteInflict(Inflict::new(Poison, 2, 3))], 0.0);

pub fn gwiber(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &GWIBER_HEAD,
        &GWIBER_BODY,
        &GWIBER_COIL,
        4,
        &[(&GWIBER_FANGS, 0), (&GWIBER_WINGS, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Mamlambo: t2, size 3, Water. A long river serpent that feeds. ----

pub static MAMLAMBO_HEAD: PartDef = head("mamlambo head", SP3_HEAD_X, 12, 2, 6.0, 8, sharp("bite", 5, 6, 2));
pub static MAMLAMBO_BODY: PartDef = PartDef { element: Some(Water), ..torso("mamlambo body", 24, 3, SP3_FRONT4, 30) };
pub static MAMLAMBO_COIL: PartDef = torso("mamlambo coil", 8, 2, SP3_COIL4, 15);
/// Head extra: draining jaws: hold (1 a turn), each hit heals it 1.
/// GUESS.
pub static MAMLAMBO_JAWS: PartDef = PartDef {
    attack: sharp("bite", 1, 2, 1),
    ..extra("draining jaws", 3, 1, &[Grab { damage: 1 }, HealOnHit(1)], 1.0)
};

pub fn mamlambo(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &MAMLAMBO_HEAD,
        &MAMLAMBO_BODY,
        &MAMLAMBO_COIL,
        5,
        &[(&MAMLAMBO_JAWS, 0), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_LASHING_TAIL, 5)],
    )
}

// ---- Mboi tui: t2, size 2, Water. A parrot-headed snake that screams. ----
// Bleed only from Metal: its hooked beak is a Metal part.

pub static MBOI_TUI_HEAD: PartDef = head("mboi tui parrot head", SP3_HEAD_X, 12, 1, 6.0, 8, sharp("peck", 5, 6, 1));
pub static MBOI_TUI_BODY: PartDef = PartDef { element: Some(Water), ..torso("mboi tui body", 24, 2, SP3_FRONT4, 30) };
pub static MBOI_TUI_COIL: PartDef = torso("mboi tui coil", 8, 2, SP3_COIL4, 15);
/// Head extra: a hooked beak whose bites bleed 1 for 3 turns (40%). GUESS.
pub static MBOI_TUI_BEAK: PartDef = PartDef {
    element: Some(Metal),
    ..extra("hooked beak", 2, 1, &[BiteInflict(Inflict::new(Bleed, 1, 3).with_chance(40))], 0.0)
};
/// Segment extra: hit for the first time, it screams: foes next to it
/// are frightened (40%). GUESS.
pub static MBOI_TUI_SCREAM: PartDef =
    extra("screaming throat", 2, 1, &[ScreamWhenHit(Inflict::new(Frightened, 40, 2))], 0.0);

pub fn mboi_tui(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &MBOI_TUI_HEAD,
        &MBOI_TUI_BODY,
        &MBOI_TUI_COIL,
        4,
        &[(&MBOI_TUI_BEAK, 0), (&MBOI_TUI_SCREAM, 1), (&SP3_GREAT_BELLY_SCALES, 2), (&SP3_LASHING_TAIL, 4)],
    )
}

// ---- Mizuchi: t2, size 3, Water. A four-footed water serpent that spits. ----
// The snapshot's "bite inflicts Flowing" would help its target (Flowing
// is Water's good status); Freezing, Water's harmful one, stands in.

pub static MIZUCHI_HEAD: PartDef = PartDef {
    element: Some(Water),
    extra: &[BiteInflict(Inflict::new(Freezing, 1, 2).with_chance(35))],
    ..head("mizuchi head", SP3_HEAD_X, 12, 2, 6.0, 8, sharp("bite", 4, 6, 2))
};
pub static MIZUCHI_BODY: PartDef = torso("mizuchi body", 24, 3, SP3_FRONT_LL, 30);
pub static MIZUCHI_COIL: PartDef = torso("mizuchi coil", 8, 2, SP3_COIL4, 15);
pub static MIZUCHI_LEG: PartDef = leg("mizuchi short leg", 3, 1, 12.0, 0.3);
pub static MIZUCHI_FOOT: PartDef = foot("mizuchi clawed foot", 2, 1, None, 0.05);
/// Head extra: venom spit, 3 tiles, 2 charges, every 6 turns; poison 1
/// for 3 turns. GUESS.
pub static MIZUCHI_SPIT: PartDef = elemental_shooter(
    "mizuchi venom spout",
    2,
    1,
    None,
    serpent_shot("spit", (0, 0), 1, Blunt, 3, 2, 6, Some(Inflict::new(Poison, 1, 3))),
    &[],
);

pub fn mizuchi(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &MIZUCHI_HEAD,
        &[&MIZUCHI_BODY, &MIZUCHI_COIL, &MIZUCHI_COIL, &MIZUCHI_COIL, &MIZUCHI_COIL],
        &[],
        &same_legs::<2>(&MIZUCHI_LEG, Some(&MIZUCHI_FOOT), Lower, 1),
        &[(&MIZUCHI_SPIT, 0), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Ouroboros: t2, size 2. A serpent coiled in a ring. ----

pub static OUROBOROS_HEAD: PartDef = head("ouroboros head", SP3_HEAD, 12, 1, 6.0, 8, sharp("bite", 4, 6, 1));
pub static OUROBOROS_BODY: PartDef = torso("ouroboros ring body", 24, 2, SP3_FRONT4, 30);
pub static OUROBOROS_COIL: PartDef = torso("ouroboros coil", 8, 2, SP3_COIL4, 15);
/// Segment extra: the endless ring heals 2 a turn; hurt, it uncoils and
/// speeds up (+20). GUESS.
pub static ENDLESS_RING: PartDef = extra("endless ring", 4, 2, &[Regen(2), WhenHurt(100, &Speed(20.0))], 1.5);

pub fn ouroboros(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &OUROBOROS_HEAD,
        &OUROBOROS_BODY,
        &OUROBOROS_COIL,
        4,
        &[(&ENDLESS_RING, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Sand drake: t2, size 2, Earth. A low drake that burrows and spits sand. ----

pub static SAND_DRAKE_HEAD: PartDef = head("sand drake head", SP3_HEAD_X, 13, 1, 6.0, 8, sharp("bite", 4, 6, 1));
pub static SAND_DRAKE_TORSO: PartDef =
    PartDef { element: Some(Earth), ..torso("sand drake low torso", 22, 2, SP3_FOUR_X, 20) };
pub static SAND_DRAKE_LEG: PartDef = leg("sand drake leg", 3, 1, 14.0, 0.5);
pub static SAND_DRAKE_FOOT: PartDef = foot("sand drake clawed foot", 2, 1, sharp("claw", 1, 1, 1), 0.05);
/// Head extra: sand spit, 2 tiles, 2 charges, every 6 turns; blinds 2
/// for 2 turns. GUESS.
pub static SAND_SPIT: PartDef = elemental_shooter(
    "sand spout",
    2,
    1,
    Some(Earth),
    serpent_shot("spit", (0, 0), 1, Blunt, 2, 2, 6, Some(Inflict::new(Blinded, 2, 2))),
    &[],
);
/// Torso extra: it digs into the sand. GUESS.
pub static SAND_DRAKE_CLAWS: PartDef =
    PartDef { element: Some(Earth), ..extra("sand-digging claws", 2, 1, &[Burrow], 0.5) };

pub fn sand_drake(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &SAND_DRAKE_HEAD,
        &[&SAND_DRAKE_TORSO],
        &[],
        &same_legs::<4>(&SAND_DRAKE_LEG, Some(&SAND_DRAKE_FOOT), Lower, 1),
        &[(&SAND_SPIT, 0), (&SAND_DRAKE_CLAWS, 1)],
    )
}

// ---- Tatzelwurm: t2, size 2, Earth. A cat-headed worm with two front legs. ----

pub static TATZELWURM_HEAD: PartDef = head("tatzelwurm cat head", SP3_HEAD_X, 8, 1, 6.0, 8, sharp("bite", 5, 7, 1));
pub static TATZELWURM_BODY: PartDef =
    PartDef { element: Some(Earth), ..torso("tatzelwurm body", 24, 2, SP3_FRONT_LL, 30) };
pub static TATZELWURM_COIL: PartDef = torso("tatzelwurm tail", 8, 2, SP3_COIL4, 15);
pub static TATZELWURM_LEG: PartDef = leg("tatzelwurm foreleg", 3, 1, 16.0, 0.5);
pub static TATZELWURM_PAW: PartDef = foot("tatzelwurm clawed paw", 2, 1, sharp("claw", 2, 3, 1), 0.10);
/// Head extra: poison breath, 2 tiles, once every 6 turns; poison 1 for
/// 3 turns. A pounce: a charge hits 2 harder. GUESS.
pub static TATZELWURM_BREATH: PartDef = elemental_shooter(
    "tatzelwurm poison breath",
    2,
    1,
    None,
    serpent_shot("breathe", (0, 0), 1, Blunt, 2, 1, 6, Some(Inflict::new(Poison, 1, 3))),
    &[Charge(2)],
);

pub fn tatzelwurm(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &TATZELWURM_HEAD,
        &[&TATZELWURM_BODY, &TATZELWURM_COIL],
        &[],
        &same_legs::<2>(&TATZELWURM_LEG, Some(&TATZELWURM_PAW), Lower, 1),
        &[(&TATZELWURM_BREATH, 0), (&SP3_LASHING_TAIL, 2)],
    )
}

// ---- Tengshe: t2, size 2, Lightning. A wingless cloud-riding snake. ----

pub static TENGSHE_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Slow, 30, 2))],
    ..head("tengshe head", SP3_HEAD, 8, 1, 6.0, 8, sharp("bite", 3, 5, 1))
};
pub static TENGSHE_BODY: PartDef = PartDef { element: Some(Lightning), ..torso("tengshe body", 24, 2, SP3_FRONT4, 30) };
pub static TENGSHE_COIL: PartDef = torso("tengshe coil", 8, 2, SP3_COIL4, 15);
/// Segment extra: riding the clouds, +2 evasion, +3 against shots.
/// GUESS.
pub static CLOUD_RIDING: PartDef = extra("cloud-riding scales", 3, 2, &[Evasion(2.0), RangedEvasion(3.0)], 1.0);

pub fn tengshe(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &TENGSHE_HEAD,
        &TENGSHE_BODY,
        &TENGSHE_COIL,
        4,
        &[(&CLOUD_RIDING, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Tsuchinoko: t2, size 2, Earth. A fat stubby snake that leaps. ----

pub static TSUCHINOKO_HEAD: PartDef = head("tsuchinoko head", SP3_HEAD_X, 9, 1, 6.0, 8, sharp("bite", 5, 7, 1));
pub static TSUCHINOKO_BODY: PartDef =
    PartDef { element: Some(Earth), ..torso("tsuchinoko fat body", 34, 2, SP3_FRONT4, 30) };
pub static TSUCHINOKO_COIL: PartDef = torso("tsuchinoko stubby tail", 14, 2, SP3_COIL4, 15);
/// Segment extra: it springs 3 tiles every 5 turns and small things miss
/// it (+2). GUESS.
pub static TSUCHINOKO_SPRING: PartDef =
    extra("stubby haunch", 3, 1, &[Leap(3, 5), SmallEvasion(2.0), Speed(20.0)], 2.0);

/// Head extra: venom fangs, poison 2 for 3 turns. GUESS.
pub static TSUCHINOKO_FANGS: PartDef =
    extra("tsuchinoko venom fangs", 2, 1, &[BiteInflict(Inflict::new(Poison, 2, 3))], 0.0);

pub fn tsuchinoko(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &TSUCHINOKO_HEAD,
        &TSUCHINOKO_BODY,
        &TSUCHINOKO_COIL,
        2,
        &[(&TSUCHINOKO_FANGS, 0), (&TSUCHINOKO_SPRING, 1), (&SP3_LASHING_TAIL, 2)],
    )
}

// ---- Uraeus: t2, size 2, Fire. A rearing cobra that spits fire. ----

pub static URAEUS_HEAD: PartDef = head("uraeus head", SP3_HEAD_X, 12, 1, 6.0, 8, sharp("bite", 5, 6, 1));
pub static URAEUS_BODY: PartDef = PartDef { element: Some(Fire), ..torso("uraeus body", 24, 2, SP3_FRONT4, 30) };
pub static URAEUS_COIL: PartDef = torso("uraeus coil", 8, 2, SP3_COIL4, 15);
/// Head extra: a hood of fire: spit 3 tiles, 2 charges, every 6 turns,
/// 1-3, 35% to set burning. Fire feeds it (the 0.5 bonus pays for
/// element-fed, once per body). GUESS.
pub static URAEUS_HOOD: PartDef = PartDef {
    point_bonus: 0.5,
    ..elemental_shooter(
        "uraeus fire hood",
        3,
        1,
        Some(Fire),
        serpent_shot("spit", (1, 3), 1, Elemental, 3, 2, 6, Some(Inflict::new(Burning, 1, 2).with_chance(35))),
        &[ElementFed],
    )
};

pub fn uraeus(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &URAEUS_HEAD,
        &URAEUS_BODY,
        &URAEUS_COIL,
        4,
        &[(&URAEUS_HOOD, 0), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_LASHING_TAIL, 4)],
    )
}

// ======================= Tier 3 =======================

// ---- Amaru: t3, size 3, Lightning. A two-headed Andean dragon. ----

pub static AMARU_HEAD: PartDef = head("amaru head", SP3_HEAD_X, 12, 2, 6.0, 8, sharp("bite", 3, 5, 2));
pub static AMARU_BODY: PartDef =
    PartDef { element: Some(Lightning), ..torso("amaru serpent body", 30, 3, &[H, S, X, X], 30) };
pub static AMARU_COIL: PartDef = PartDef { extra: &[Swims], ..torso("amaru fish tail", 8, 2, SP3_COIL, 15) };
/// Head extra: lightning spit, 3 tiles, once every 6 turns, 2-4; 30% to
/// stun 1 turn. GUESS.
pub static AMARU_SPIT: PartDef = elemental_shooter(
    "amaru storm gland",
    3,
    1,
    Some(Lightning),
    serpent_shot("spit", (2, 4), 1, Elemental, 3, 1, 6, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
    &[],
);

pub fn amaru(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &AMARU_HEAD,
        &[&AMARU_BODY, &AMARU_COIL],
        &[(&AMARU_HEAD, 1)],
        &[],
        &[(&AMARU_SPIT, 0), (&FEATHERED_WINGS, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Boitata: t3, size 3, Fire. A fire serpent with huge glowing eyes. ----

pub static BOITATA_HEAD: PartDef = head("boitata glowing-eyed head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 7, 2));
pub static BOITATA_BODY: PartDef = PartDef { element: Some(Fire), ..torso("boitata body", 34, 3, SP3_FRONT, 30) };
pub static BOITATA_COIL: PartDef = torso("boitata coil", 8, 2, SP3_COIL, 15);
/// Head extra: fire breath, 3 tiles, 2 charges, every 6 turns, 2-4; 35%
/// to set burning. Huge eyes: +3 vision, but it glows (seen 3 tiles
/// further). GUESS.
pub static BOITATA_EYES: PartDef = elemental_shooter(
    "boitata fire eyes",
    3,
    1,
    Some(Fire),
    serpent_shot("breathe", (2, 4), 1, Elemental, 3, 2, 6, Some(Inflict::new(Burning, 1, 3).with_chance(35))),
    &[Vision(3), Conspicuous(3)],
);

pub fn boitata(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &BOITATA_HEAD,
        &BOITATA_BODY,
        &BOITATA_COIL,
        5,
        &[(&BOITATA_EYES, 0), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_LASHING_TAIL, 5)],
    )
}

// ---- Cuelebre: t3, size 3, Earth. A winged treasure serpent. ----

pub static CUELEBRE_HEAD: PartDef = head("cuelebre head", SP3_HEAD_X, 12, 2, 6.0, 8, sharp("bite", 3, 6, 2));
pub static CUELEBRE_BODY: PartDef =
    PartDef { element: Some(Earth), ..torso("cuelebre body", 34, 3, &[H, S, X, X], 30) };
pub static CUELEBRE_COIL: PartDef = torso("cuelebre coil", 8, 2, SP3_COIL, 15);
/// Segment extra: scales of hoarded gold, armour 2 on every segment (the
/// throat, the head, stays bare). GUESS.
pub static CUELEBRE_SCALES: PartDef = extra("hoard-gilded scales", 4, 2, &[TorsoArmour(2)], 1.5);
/// Head extra: a crop for treasure. GUESS.
pub static CUELEBRE_CROP: PartDef = extra("treasure crop", 2, 1, &[ThievingCrop], 0.0);

pub fn cuelebre(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &CUELEBRE_HEAD,
        &CUELEBRE_BODY,
        &CUELEBRE_COIL,
        5,
        &[(&CUELEBRE_CROP, 0), (&LEATHER_WINGS, 1), (&CUELEBRE_SCALES, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Feathered serpent: t3, size 3, Wood. A plumed winged serpent. ----

pub static FEATHERED_SERPENT_HEAD: PartDef =
    head("feathered serpent plumed head", SP3_HEAD, 12, 2, 6.0, 8, sharp("bite", 3, 5, 2));
pub static FEATHERED_SERPENT_BODY: PartDef =
    PartDef { element: Some(Wood), ..torso("feathered serpent body", 34, 3, SP3_FRONT, 30) };
pub static FEATHERED_SERPENT_COIL: PartDef = torso("feathered serpent coil", 8, 2, SP3_COIL, 15);
/// Segment extra: plumed wings: a gust that knocks back 1, +3 evasion
/// against shots, a leap of 3 tiles every 5 turns. GUESS.
pub static PLUMED_WINGS: PartDef = PartDef {
    attack: blunt("buffet", 1, 3, 2),
    ..extra("plumed wings", 4, 2, &[Knockback(1), RangedEvasion(3.0), Leap(3, 5), Flies(3)], 1.0)
};

pub fn feathered_serpent(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &FEATHERED_SERPENT_HEAD,
        &FEATHERED_SERPENT_BODY,
        &FEATHERED_SERPENT_COIL,
        5,
        &[(&PLUMED_WINGS, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Imugi: t3, size 3. A hornless proto-dragon serpent. ----
// "Moult (sheds skin to clear statuses)": the game's Moult regrows a lost
// part every so many turns; the imugi uses it as it is.

pub static IMUGI_HEAD: PartDef = head("imugi hornless head", SP3_HEAD, 15, 2, 6.0, 8, sharp("bite", 4, 7, 2));
pub static IMUGI_BODY: PartDef = torso("imugi body", 34, 3, SP3_FRONT, 30);
pub static IMUGI_COIL: PartDef = torso("imugi coil", 8, 2, SP3_COIL, 15);
/// Segment extra: heals 2 a turn, and sheds its skin: a lost part grows
/// back every 20 turns. GUESS.
pub static IMUGI_SKIN: PartDef = extra("shedding skin", 4, 2, &[Regen(2), Moult(20)], 2.0);

pub fn imugi(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &IMUGI_HEAD,
        &IMUGI_BODY,
        &IMUGI_COIL,
        6,
        &[(&IMUGI_SKIN, 1), (&SP3_GREAT_BELLY_SCALES, 2), (&SP3_LASHING_TAIL, 6)],
    )
}

// ---- Jiaolong: t3, size 3, Water. A flood dragon with four short legs. ----

pub static JIAOLONG_HEAD: PartDef = head("jiaolong head", SP3_HEAD_X, 7, 2, 5.0, 8, sharp("bite", 2, 3, 2));
pub static JIAOLONG_BODY: PartDef =
    PartDef { element: Some(Water), ..torso("jiaolong body", 18, 3, SP3_FRONT_LLLL, 20) };
pub static JIAOLONG_COIL: PartDef = torso("jiaolong coil", 8, 2, SP3_COIL, 15);
pub static JIAOLONG_LEG: PartDef = leg("jiaolong short leg", 4, 1, 12.0, 0.3);
pub static JIAOLONG_FOOT: PartDef = foot("jiaolong clawed foot", 2, 1, sharp("claw", 1, 1, 1), 0.10);
/// Head extra: a muddy flood spray, 3 tiles, 2 charges, every 6 turns;
/// muddy 1 for 3 turns (river silt: an Earth part). GUESS.
pub static FLOOD_SPRAY: PartDef = elemental_shooter(
    "silt spout",
    3,
    1,
    Some(Earth),
    serpent_shot("spray", (0, 0), 1, Blunt, 3, 2, 6, Some(Inflict::new(Muddy, 1, 3))),
    &[],
);
/// Segment extra: coils that hold, 2 a turn. GUESS.
pub static JIAOLONG_COILS: PartDef =
    PartDef { attack: blunt("squeeze", 1, 2, 2), ..extra("flood coils", 4, 2, &[Grab { damage: 2 }], 1.0) };

pub fn jiaolong(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &JIAOLONG_HEAD,
        &[&JIAOLONG_BODY, &JIAOLONG_COIL, &JIAOLONG_COIL, &JIAOLONG_COIL, &JIAOLONG_COIL],
        &[],
        &same_legs::<4>(&JIAOLONG_LEG, Some(&JIAOLONG_FOOT), Lower, 1),
        &[(&FLOOD_SPRAY, 0), (&JIAOLONG_COILS, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Knucker: t3, size 3, Water. A wingless pool wyrm. ----

pub static KNUCKER_HEAD: PartDef = head("knucker head", SP3_HEAD_X, 15, 2, 6.0, 8, sharp("bite", 4, 7, 2));
pub static KNUCKER_BODY: PartDef = PartDef { element: Some(Water), ..torso("knucker body", 34, 3, SP3_FRONT, 30) };
pub static KNUCKER_COIL: PartDef = torso("knucker coil", 8, 2, SP3_COIL, 15);
/// Head extra: a tongue that pulls from 3 tiles, every 3 turns. GUESS.
pub static KNUCKER_TONGUE: PartDef = PartDef {
    ranged: serpent_shot("lash", (1, 1), 1, Blunt, 3, 1, 3, None),
    ..extra("knucker long tongue", 2, 1, &[TonguePull(3)], 0.5)
};
/// Segment extra: pool mud on its teeth: its bites muddy (2 for 2 turns,
/// 40%). An Earth part. GUESS.
pub static KNUCKER_MUD: PartDef = PartDef {
    element: Some(Earth),
    ..extra("knucker pool mud", 2, 1, &[BiteInflict(Inflict::new(Muddy, 2, 2).with_chance(40))], 0.0)
};

pub fn knucker(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &KNUCKER_HEAD,
        &KNUCKER_BODY,
        &KNUCKER_COIL,
        5,
        &[(&KNUCKER_TONGUE, 0), (&SP3_GREAT_BELLY_SCALES, 1), (&KNUCKER_MUD, 2)],
    )
}

// ---- Lamia: t3, size 3. A human torso on a serpent's tail. Intelligent. ----

pub static LAMIA_HEAD: PartDef = PartDef {
    intelligence: DRAGON_INTELLIGENCE,
    ..head("lamia head", SP3_HEAD_X, 14, 2, 6.0, 8, sharp("bite", 4, 7, 2))
};
pub static LAMIA_TORSO: PartDef = torso("lamia torso", 26, 3, &[H, L, L, S], 30);
pub static LAMIA_COIL: PartDef = torso("lamia serpent tail", 8, 2, SP3_COIL, 15);
pub static LAMIA_ARM: PartDef = limb("lamia arm", Upper, 5, 2, true, 1.0, (0.0, 12.0, 0.5));
pub static LAMIA_HAND: PartDef = hand("lamia hand", 3, 1, blunt("punch", 1, 2, 1), 0.10, 2);
/// Head extra: a draining kiss: its sharp hits heal it 1. GUESS.
pub static LAMIA_KISS: PartDef = extra("draining kiss", 2, 1, &[Lifesteal(1)], 0.5);

pub fn lamia(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &LAMIA_HEAD,
        &[&LAMIA_TORSO, &LAMIA_COIL, &LAMIA_COIL, &LAMIA_COIL, &LAMIA_COIL],
        &[],
        &same_legs::<2>(&LAMIA_ARM, Some(&LAMIA_HAND), Upper, 1),
        &[(&LAMIA_KISS, 0), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Lindworm: t3, size 3, Earth. A wingless wyrm with two front legs. ----

pub static LINDWORM_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 2, 3))],
    point_bonus: 1.5,
    ..head("lindworm head", SP3_HEAD, 8, 2, 5.0, 8, sharp("bite", 2, 3, 2))
};
pub static LINDWORM_BODY: PartDef = PartDef { element: Some(Earth), ..torso("lindworm body", 24, 3, SP3_FRONT_LL, 30) };
pub static LINDWORM_COIL: PartDef = torso("lindworm coil", 8, 2, SP3_COIL, 15);
pub static LINDWORM_LEG: PartDef = leg("lindworm foreleg", 4, 1, 14.0, 0.4);
pub static LINDWORM_FOOT: PartDef = foot("lindworm clawed foot", 2, 1, sharp("claw", 1, 2, 1), 0.10);
/// Segment extra: coils that hold, 2 a turn. GUESS.
pub static LINDWORM_COILS: PartDef =
    PartDef { attack: blunt("squeeze", 1, 2, 2), ..extra("lindworm coils", 4, 2, &[Grab { damage: 2 }], 1.0) };

pub fn lindworm(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &LINDWORM_HEAD,
        &[&LINDWORM_BODY, &LINDWORM_COIL, &LINDWORM_COIL, &LINDWORM_COIL, &LINDWORM_COIL],
        &[],
        &same_legs::<2>(&LINDWORM_LEG, Some(&LINDWORM_FOOT), Lower, 1),
        &[(&LINDWORM_COILS, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Mushussu: t3, size 3, Metal. Lion forelegs, eagle hind legs, scorpion tail. ----

pub static MUSHUSSU_HEAD: PartDef = head("mushussu horned head", SP3_HEAD_X, 14, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static MUSHUSSU_TORSO: PartDef =
    PartDef { element: Some(Metal), ..torso("mushussu scaly torso", 26, 3, SP3_FOUR_X, 20) };
pub static MUSHUSSU_FORELEG: PartDef = leg("mushussu lion foreleg", 4, 2, 16.0, 0.5);
pub static MUSHUSSU_PAW: PartDef = foot("mushussu lion paw", 2, 1, sharp("claw", 1, 2, 1), 0.10);
pub static MUSHUSSU_HINDLEG: PartDef = leg("mushussu eagle hind leg", 4, 2, 16.0, 0.5);
pub static MUSHUSSU_TALON: PartDef = foot("mushussu eagle talon", 2, 1, sharp("rake", 1, 2, 1), 0.10);
/// Head extra: horns that charge, +2. GUESS.
pub static MUSHUSSU_HORNS: PartDef = extra("mushussu horns", 3, 1, &[Charge(2)], 0.5);
/// Torso extra: a scorpion tail that stings with every bump, poison 1 for
/// 3 turns. GUESS.
pub static MUSHUSSU_STING: PartDef = PartDef {
    attack: sharp("sting", 1, 3, 2),
    ..extra("mushussu scorpion tail", 3, 2, &[StrikeInflict(Inflict::new(Poison, 1, 3))], 0.5)
};

pub fn mushussu(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &MUSHUSSU_HEAD,
        &[&MUSHUSSU_TORSO],
        &[],
        &[
            (&MUSHUSSU_FORELEG, Some(&MUSHUSSU_PAW), Lower, 1),
            (&MUSHUSSU_FORELEG, Some(&MUSHUSSU_PAW), Lower, 1),
            (&MUSHUSSU_HINDLEG, Some(&MUSHUSSU_TALON), Lower, 1),
            (&MUSHUSSU_HINDLEG, Some(&MUSHUSSU_TALON), Lower, 1),
        ],
        &[(&MUSHUSSU_HORNS, 0), (&MUSHUSSU_STING, 1)],
    )
}

// ---- Peluda: t3, size 3, Fire. A shaggy dragon covered in quills. ----

pub static PELUDA_HEAD: PartDef = head("peluda shaggy head", SP3_HEAD, 12, 2, 5.0, 8, sharp("bite", 3, 5, 2));
pub static PELUDA_TORSO: PartDef =
    PartDef { element: Some(Fire), ..torso("peluda shaggy torso", 26, 3, SP3_FOUR_X, 20) };
pub static PELUDA_LEG: PartDef = leg("peluda leg", 4, 2, 14.0, 0.4);
pub static PELUDA_FOOT: PartDef = foot("peluda clawed foot", 2, 1, sharp("claw", 1, 1, 1), 0.10);
/// Torso extra: poisoned quills: a volley 3 tiles, 3 charges, every 8
/// turns, 1-2, poison 1 for 2 turns; a melee attacker takes 1. GUESS.
pub static PELUDA_QUILLS: PartDef = elemental_shooter(
    "peluda poison quills",
    4,
    2,
    None,
    serpent_shot("fling", (1, 2), 1, Sharp, 3, 3, 8, Some(Inflict::new(Poison, 1, 2))),
    &[Thorns { damage: 1, sharp: true }],
);

pub fn peluda(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &PELUDA_HEAD,
        &[&PELUDA_TORSO],
        &[],
        &same_legs::<4>(&PELUDA_LEG, Some(&PELUDA_FOOT), Lower, 1),
        &[(&PELUDA_QUILLS, 1)],
    )
}

// ---- Snallygaster: t3, size 3, Metal. A one-eyed bird-dragon. ----

pub static SNALLYGASTER_HEAD: PartDef =
    head("snallygaster one-eyed head", SP3_HEAD, 14, 2, 6.0, 8, sharp("peck", 4, 7, 2));
pub static SNALLYGASTER_TORSO: PartDef =
    PartDef { element: Some(Metal), ..torso("snallygaster torso", 26, 3, &[H, L, L, X, X], 20) };
pub static SNALLYGASTER_LEG: PartDef = leg("snallygaster leg", 4, 2, 16.0, 0.5);
pub static SNALLYGASTER_TALON: PartDef = foot("snallygaster talon", 2, 1, sharp("rake", 2, 4, 1), 0.10);
/// Torso extra: tentacles that grab and carry a size 2 or smaller target
/// off; its sharp hits heal it 1. GUESS.
pub static SNALLYGASTER_TENTACLES: PartDef = PartDef {
    attack: blunt("lash", 1, 3, 2),
    ..extra("snallygaster tentacles", 4, 2, &[Grab { damage: 0 }, Snatch(2), Lifesteal(1)], 1.5)
};

pub fn snallygaster(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &SNALLYGASTER_HEAD,
        &[&SNALLYGASTER_TORSO],
        &[],
        &same_legs::<2>(&SNALLYGASTER_LEG, Some(&SNALLYGASTER_TALON), Lower, 1),
        &[(&FEATHERED_WINGS, 1), (&SNALLYGASTER_TENTACLES, 1)],
    )
}

// ---- Storm drake: t3, size 3, Lightning. A winged drake that breathes lightning. ----

pub static STORM_DRAKE_HEAD: PartDef = head("storm drake head", SP3_HEAD_X, 14, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static STORM_DRAKE_TORSO: PartDef =
    PartDef { element: Some(Lightning), ..torso("storm drake torso", 26, 3, SP3_FOUR_XX, 20) };
pub static STORM_DRAKE_LEG: PartDef = leg("storm drake leg", 4, 2, 14.0, 0.5);
pub static STORM_DRAKE_FOOT: PartDef = foot("storm drake clawed foot", 2, 1, sharp("claw", 1, 1, 1), 0.10);
/// Head extra: lightning breath, 4 tiles, 2 charges, every 6 turns, 1-3;
/// 30% to stun 1 turn. GUESS.
pub static STORM_BREATH: PartDef = elemental_shooter(
    "storm drake lightning gland",
    3,
    1,
    Some(Lightning),
    serpent_shot("breathe", (1, 3), 1, Elemental, 4, 2, 6, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
    &[],
);
/// Torso extra: lightning feeds it. GUESS.
pub static STORM_HEART: PartDef =
    PartDef { element: Some(Lightning), ..extra("storm heart", 3, 1, &[ElementFed], 0.5) };

pub fn storm_drake(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &STORM_DRAKE_HEAD,
        &[&STORM_DRAKE_TORSO],
        &[],
        &same_legs::<4>(&STORM_DRAKE_LEG, Some(&STORM_DRAKE_FOOT), Lower, 1),
        &[(&STORM_BREATH, 0), (&LEATHER_WINGS, 1), (&STORM_HEART, 1)],
    )
}

// ---- Xiuhcoatl: t3, size 3, Fire. A turquoise fire serpent. ----

pub static XIUHCOATL_HEAD: PartDef = head("xiuhcoatl head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 7, 2));
pub static XIUHCOATL_BODY: PartDef =
    PartDef { element: Some(Fire), ..torso("xiuhcoatl turquoise body", 34, 3, SP3_FRONT, 30) };
pub static XIUHCOATL_COIL: PartDef = torso("xiuhcoatl coil", 8, 2, SP3_COIL, 15);
/// Head extra: a fire bolt, 4 tiles, 2 charges, every 6 turns, 2-4, 35%
/// to set burning; a charge hits 1 harder and sets the target burning.
/// GUESS.
pub static XIUHCOATL_BOLT: PartDef = elemental_shooter(
    "fire serpent gland",
    3,
    1,
    Some(Fire),
    serpent_shot("hurl", (2, 4), 1, Elemental, 4, 2, 6, Some(Inflict::new(Burning, 1, 3).with_chance(35))),
    &[Charge(1), ChargeInflict(Inflict::new(Burning, 1, 3))],
);

pub fn xiuhcoatl(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &XIUHCOATL_HEAD,
        &XIUHCOATL_BODY,
        &XIUHCOATL_COIL,
        5,
        &[(&XIUHCOATL_BOLT, 0), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_LASHING_TAIL, 5)],
    )
}

// ======================= Tier 4 =======================

// ---- Ajatar: t4, size 4, Wood. Serpent-dragon mother of plagues. ----

pub static AJATAR_HEAD: PartDef = head("ajatar head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static AJATAR_BODY: PartDef = PartDef { element: Some(Wood), ..torso("ajatar body", 48, 4, &[H, S, X, X], 30) };
pub static AJATAR_COIL: PartDef = torso("ajatar coil", 14, 3, SP3_COIL, 15);
/// Head extra: a plague breath around it: foes next to it rot 1 a turn.
/// GUESS.
pub static PLAGUE_BREATH: PartDef =
    PartDef { element: Some(Wood), ..extra("plague breath", 3, 1, &[Aura(1, Inflict::new(Rotting, 1, 1))], 0.0) };

/// Segment extra: plague venom: its bites poison 2 for 3 turns. GUESS.
pub static AJATAR_VENOM: PartDef = extra("plague venom glands", 3, 1, &[BiteInflict(Inflict::new(Poison, 2, 3))], 0.0);

pub fn ajatar(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &AJATAR_HEAD,
        &AJATAR_BODY,
        &AJATAR_COIL,
        7,
        &[(&PLAGUE_BREATH, 0), (&AJATAR_VENOM, 1), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_HEAVY_LASHING_TAIL, 7)],
    )
}

// ---- Gaasyendietha: t4, size 4, Metal. An iron meteor dragon. ----

pub static GAASYENDIETHA_HEAD: PartDef = head("gaasyendietha head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static GAASYENDIETHA_TORSO: PartDef =
    PartDef { element: Some(Metal), ..torso("gaasyendietha iron torso", 40, 4, SP3_FOUR_XX, 25) };
pub static GAASYENDIETHA_LEG: PartDef = leg("gaasyendietha leg", 6, 2, 16.0, 0.4);
pub static GAASYENDIETHA_FOOT: PartDef = foot("gaasyendietha clawed foot", 3, 2, sharp("claw", 1, 2, 2), 0.10);
/// Head extra: a meteor's heat (Fire): a charge hits 2 harder, knocks the
/// target back and sets it burning. GUESS.
pub static METEOR_BROW: PartDef = PartDef {
    element: Some(Fire),
    ..extra("meteor brow", 4, 1, &[Charge(2), ChargeKnockback, ChargeInflict(Inflict::new(Burning, 1, 3))], 1.0)
};
/// Torso extra: meteor wings, a leap of 4 tiles every 5 turns. GUESS.
pub static METEOR_WINGS: PartDef = extra("meteor wings", 5, 2, &[Leap(4, 5), Speed(10.0), Flies(4)], 1.0);

pub fn gaasyendietha(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &GAASYENDIETHA_HEAD,
        &[&GAASYENDIETHA_TORSO],
        &[],
        &same_legs::<4>(&GAASYENDIETHA_LEG, Some(&GAASYENDIETHA_FOOT), Lower, 1),
        &[(&METEOR_BROW, 0), (&METEOR_WINGS, 1)],
    )
}

// ---- Inkanyamba: t4, size 4, Lightning. A horse-headed storm eel-serpent. ----

pub static INKANYAMBA_HEAD: PartDef = head("inkanyamba horse head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static INKANYAMBA_BODY: PartDef =
    PartDef { element: Some(Lightning), ..torso("inkanyamba eel body", 48, 4, &[H, S, X, X], 30) };
pub static INKANYAMBA_COIL: PartDef = torso("inkanyamba coil", 14, 3, SP3_COIL, 15);
/// Head extra: a lightning bolt, 5 tiles, 3 charges, every 10 turns,
/// 2-3; 30% to stun 1 turn. GUESS.
pub static INKANYAMBA_BOLT: PartDef = elemental_shooter(
    "inkanyamba storm crest",
    4,
    1,
    Some(Lightning),
    serpent_shot("bolt", (2, 3), 1, Elemental, 5, 3, 10, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
    &[],
);
/// Segment extra: lightning feeds it. GUESS.
pub static INKANYAMBA_HEART: PartDef =
    PartDef { element: Some(Lightning), ..extra("inkanyamba storm heart", 4, 1, &[ElementFed], 0.5) };

pub fn inkanyamba(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &INKANYAMBA_HEAD,
        &INKANYAMBA_BODY,
        &INKANYAMBA_COIL,
        7,
        &[(&INKANYAMBA_BOLT, 0), (&INKANYAMBA_HEART, 1), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_HEAVY_LASHING_TAIL, 7)],
    )
}

// ---- Kulshedra: t4, size 4, Fire. A hairy fire serpent that broods bollas. ----

pub static KULSHEDRA_HEAD: PartDef = head("kulshedra hairy head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static KULSHEDRA_BODY: PartDef =
    PartDef { element: Some(Fire), ..torso("kulshedra hairy body", 40, 4, &[H, S, X, X], 30) };
pub static KULSHEDRA_COIL: PartDef = torso("kulshedra coil", 14, 3, SP3_COIL, 15);
/// Head extra: fire breath, 3 tiles, 2 charges, every 6 turns, 2-5; 35%
/// to set burning. GUESS.
pub static KULSHEDRA_BREATH: PartDef = elemental_shooter(
    "kulshedra fire gland",
    4,
    1,
    Some(Fire),
    serpent_shot("breathe", (2, 5), 2, Elemental, 3, 2, 6, Some(Inflict::new(Burning, 1, 3).with_chance(35))),
    &[],
);
/// Segment extra: hurt below 30%, it broods three bollas. GUESS.
pub static BOLLA_BROOD: PartDef =
    extra("bolla brood", 4, 2, &[Brood { pct: 30, torso: false, young: Species::Bolla }], 0.5);

pub fn kulshedra(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &KULSHEDRA_HEAD,
        &KULSHEDRA_BODY,
        &KULSHEDRA_COIL,
        7,
        &[(&KULSHEDRA_BREATH, 0), (&BOLLA_BROOD, 1), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_HEAVY_LASHING_TAIL, 7)],
    )
}

// ---- Lambton worm: t4, size 4. A huge wingless wyrm whose pieces rejoin. ----

pub static LAMBTON_HEAD: PartDef = head("lambton worm head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static LAMBTON_BODY: PartDef = torso("lambton worm body", 36, 4, &[H, S, X, X], 30);
pub static LAMBTON_COIL: PartDef = torso("lambton worm coil", 14, 3, SP3_COIL, 15);
/// Head extra: cut pieces crawl back and rejoin after 6 turns. GUESS.
pub static LAMBTON_KNIT: PartDef =
    extra("lambton rejoining flesh", 4, 1, &[BoneKnit { turns: 6, heads_only: false }], 1.0);
/// Segment extra: coils that hold, 2 a turn. GUESS.
pub static LAMBTON_COILS: PartDef = PartDef {
    attack: blunt("squeeze", 1, 3, 2),
    ..extra("lambton constricting coils", 5, 2, &[Grab { damage: 2 }], 1.0)
};

pub fn lambton_worm(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &LAMBTON_HEAD,
        &LAMBTON_BODY,
        &LAMBTON_COIL,
        8,
        &[(&LAMBTON_KNIT, 0), (&LAMBTON_COILS, 1), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_LASHING_TAIL, 8)],
    )
}

// ---- Makara: t4, size 4, Water. A crocodile-jawed sea dragon, beached. ----

pub static MAKARA_HEAD: PartDef = head("makara crocodile head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static MAKARA_TORSO: PartDef =
    PartDef { element: Some(Water), ..torso("makara scaly torso", 56, 4, SP3_FOUR_XX, 25) };
pub static MAKARA_LEG: PartDef = leg("makara squat leg", 6, 2, 12.0, 0.3);
pub static MAKARA_FOOT: PartDef =
    PartDef { extra: &[Swims], ..foot("makara webbed foot", 3, 2, sharp("claw", 1, 2, 2), 0.10) };
/// Head extra: an elephant trunk that holds, 1 a turn. GUESS.
pub static MAKARA_TRUNK: PartDef =
    PartDef { attack: blunt("lash", 1, 2, 2), ..extra("makara trunk", 4, 1, &[Grab { damage: 1 }], 0.5) };
/// Torso extra: a gullet that swallows a size 1-2 target, 3 a turn.
/// GUESS.
pub static MAKARA_GULLET: PartDef = extra("makara gullet", 5, 2, &[Swallow { damage: 3, max_size: 2 }], 1.0);
/// Torso extra: a fish tail. Slow on land: -10 speed. GUESS.
pub static MAKARA_TAIL: PartDef =
    PartDef { attack: blunt("lash", 1, 2, 2), ..extra("makara fish tail", 4, 2, &[Speed(-10.0), Swims], 0.5) };

pub fn makara(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &MAKARA_HEAD,
        &[&MAKARA_TORSO],
        &[],
        &same_legs::<4>(&MAKARA_LEG, Some(&MAKARA_FOOT), Lower, 1),
        &[(&MAKARA_TRUNK, 0), (&MAKARA_GULLET, 1), (&MAKARA_TAIL, 1)],
    )
}

// ---- Ninki nanka: t4, size 4. A crowned swamp dragon whose sight sickens. ----

pub static NINKI_NANKA_HEAD: PartDef =
    head("ninki nanka crowned head", SP3_HEAD_X, 13, 2, 6.0, 8, sharp("bite", 3, 6, 2));
pub static NINKI_NANKA_TORSO: PartDef = torso("ninki nanka torso", 34, 4, SP3_FOUR_X, 25);
pub static NINKI_NANKA_LEG: PartDef = leg("ninki nanka leg", 6, 2, 16.0, 0.4);
pub static NINKI_NANKA_FOOT: PartDef = foot("ninki nanka clawed foot", 3, 2, sharp("claw", 1, 2, 2), 0.10);
/// Head extra: a sickening crown: foes within 2 tiles are weakened.
/// GUESS.
pub static SICKENING_CROWN: PartDef = extra("sickening crown", 3, 1, &[Aura(2, Inflict::new(Weakened, 1, 1))], 0.0);
/// Torso extra: swamp scales, armour 1 on the torso. GUESS.
pub static SWAMP_SCALES: PartDef = extra("swamp-crusted scales", 4, 2, &[TorsoArmour(1)], 0.5);

pub fn ninki_nanka(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &NINKI_NANKA_HEAD,
        &[&NINKI_NANKA_TORSO],
        &[],
        &same_legs::<4>(&NINKI_NANKA_LEG, Some(&NINKI_NANKA_FOOT), Lower, 1),
        &[(&SICKENING_CROWN, 0), (&SWAMP_SCALES, 1)],
    )
}

// ---- Sisiutl: t4, size 4, Water. A sea serpent with a head at each end. ----

pub static SISIUTL_HEAD: PartDef = head("sisiutl head", SP3_HEAD, 13, 2, 6.0, 8, sharp("bite", 3, 6, 2));
pub static SISIUTL_BODY: PartDef = PartDef { element: Some(Water), ..torso("sisiutl body", 34, 4, &[H, S, X, X], 30) };
pub static SISIUTL_COIL: PartDef = torso("sisiutl coil", 14, 3, SP3_COIL, 15);
/// The last coil holds the second head.
pub static SISIUTL_TAIL: PartDef = torso("sisiutl far end", 14, 3, &[H, X], 15);
/// Segment extra: the face in the middle: foes next to it may be stunned
/// (10% a turn). GUESS.
pub static SISIUTL_FACE: PartDef =
    extra("sisiutl middle face", 4, 1, &[Aura(1, Inflict::new(Stun, 0, 1).with_chance(10))], 0.0);
/// Segment extra: a sticky hide: a limb that strikes it sticks (40% a
/// turn to pull free). GUESS.
pub static SISIUTL_HIDE: PartDef = extra("sisiutl sticky hide", 4, 2, &[StickyHide(40)], 1.0);

pub fn sisiutl(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &SISIUTL_HEAD,
        &[&SISIUTL_BODY, &SISIUTL_COIL, &SISIUTL_COIL, &SISIUTL_COIL, &SISIUTL_COIL, &SISIUTL_COIL, &SISIUTL_TAIL],
        &[(&SISIUTL_HEAD, 7)],
        &[],
        &[(&SISIUTL_FACE, 4), (&SISIUTL_HIDE, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

// ---- Uktena: t4, size 4, Lightning. A horned serpent with a blazing crystal. ----

pub static UKTENA_HEAD: PartDef = head("uktena horned head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static UKTENA_BODY: PartDef =
    PartDef { element: Some(Lightning), ..torso("uktena body", 48, 4, &[H, S, X, X], 30) };
pub static UKTENA_COIL: PartDef = torso("uktena coil", 14, 3, SP3_COIL, 15);
/// Head extra: a blazing brow crystal: foes within 2 tiles are blinded.
/// GUESS.
pub static BLAZING_CRYSTAL: PartDef =
    extra("blazing brow crystal", 3, 1, &[Aura(2, Inflict::new(Blinded, 1, 1)), Conspicuous(3)], 0.0);
/// Segment extra: poison breath, 3 tiles, once every 8 turns; poison 2
/// for 3 turns. GUESS.
pub static UKTENA_BREATH: PartDef = elemental_shooter(
    "uktena poison breath",
    4,
    1,
    None,
    serpent_shot("breathe", (0, 0), 1, Blunt, 3, 1, 8, Some(Inflict::new(Poison, 2, 3))),
    &[],
);

pub fn uktena(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &UKTENA_HEAD,
        &UKTENA_BODY,
        &UKTENA_COIL,
        7,
        &[(&BLAZING_CRYSTAL, 0), (&UKTENA_BREATH, 1), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_HEAVY_LASHING_TAIL, 7)],
    )
}

// ---- Zmey: t4, size 4, Fire. A three-headed winged dragon. ----

pub static ZMEY_HEAD: PartDef = head("zmey head", SP3_HEAD_X, 9, 2, 6.0, 8, sharp("bite", 2, 3, 2));
pub static ZMEY_TORSO: PartDef =
    PartDef { element: Some(Fire), ..torso("zmey torso", 30, 4, &[H, H, H, L, L, L, L, X], 25) };
pub static ZMEY_LEG: PartDef = leg("zmey leg", 6, 2, 16.0, 0.4);
pub static ZMEY_FOOT: PartDef = foot("zmey clawed foot", 3, 2, sharp("claw", 1, 1, 2), 0.10);
/// Head extra (one on each head): fire breath, 3 tiles, once every 8
/// turns, 1-3; 30% to set burning. GUESS.
pub static ZMEY_BREATH: PartDef = elemental_shooter(
    "zmey fire gland",
    3,
    1,
    Some(Fire),
    serpent_shot("breathe", (1, 3), 1, Elemental, 3, 1, 8, Some(Inflict::new(Burning, 1, 2).with_chance(30))),
    &[],
);

/// Torso extra: leather wings fit for a size 4 body (the leather wings'
/// flight, 6 HP). GUESS.
pub static ZMEY_WINGS: PartDef = extra("zmey leather wings", 6, 2, &[Speed(10.0), Evasion(2.0), Flies(4)], 0.5);

pub fn zmey(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &ZMEY_HEAD,
        &[&ZMEY_TORSO],
        &[(&ZMEY_HEAD, 1), (&ZMEY_HEAD, 1)],
        &same_legs::<4>(&ZMEY_LEG, Some(&ZMEY_FOOT), Lower, 1),
        &[(&ZMEY_BREATH, 0), (&ZMEY_BREATH, 2), (&ZMEY_BREATH, 3), (&ZMEY_WINGS, 1)],
    )
}

// ---- Azhdaha: t4, size 5, Earth. A giant wingless dragon that inhales. ----
// Size class 4 here: the part rules cap a tier 4 torso at size 4.

pub static AZHDAHA_HEAD: PartDef = head("azhdaha head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static AZHDAHA_TORSO: PartDef = PartDef { element: Some(Earth), ..torso("azhdaha torso", 40, 4, SP3_FOUR_X, 25) };
pub static AZHDAHA_LEG: PartDef = leg("azhdaha leg", 7, 2, 14.0, 0.3);
pub static AZHDAHA_FOOT: PartDef = foot("azhdaha clawed foot", 3, 2, sharp("claw", 1, 2, 2), 0.10);
/// Head extra: it inhales its victims: a pull from 3 tiles, every 4
/// turns. GUESS.
pub static AZHDAHA_INHALE: PartDef = PartDef {
    ranged: serpent_shot("inhale", (1, 1), 1, Blunt, 3, 1, 4, None),
    ..extra("inhaling maw", 4, 1, &[TonguePull(3)], 0.5)
};
/// Torso extra: thick scales, armour 2 on the torso. GUESS.
pub static AZHDAHA_SCALES: PartDef = extra("azhdaha thick scales", 5, 2, &[TorsoArmour(2)], 1.5);

pub fn azhdaha(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &AZHDAHA_HEAD,
        &[&AZHDAHA_TORSO],
        &[],
        &same_legs::<4>(&AZHDAHA_LEG, Some(&AZHDAHA_FOOT), Lower, 1),
        &[(&AZHDAHA_INHALE, 0), (&AZHDAHA_SCALES, 1)],
    )
}

// ---- Sea serpent: t4, size 5, Water. Huge, stranded on land. ----
// Size class 4 here: the part rules cap a tier 4 torso at size 4.

pub static SEA_SERPENT_HEAD: PartDef = head("sea serpent head", SP3_HEAD_X, 16, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static SEA_SERPENT_BODY: PartDef =
    PartDef { element: Some(Water), ..torso("sea serpent body", 54, 4, &[H, S, X, X], 30) };
pub static SEA_SERPENT_COIL: PartDef = torso("sea serpent coil", 14, 3, SP3_COIL, 15);
/// Segment extra: a tail fluke that sweeps every adjacent tile. GUESS.
pub static SEA_SERPENT_FLUKE: PartDef =
    PartDef { attack: blunt("lash", 4, 6, 2), ..extra("sea serpent tail fluke", 5, 2, &[Sweep, Swims], 1.0) };

pub fn sea_serpent(ids: &mut IdGen) -> Body {
    // Small belly scales only: slow on land.
    snake_of_segments(
        ids,
        &SEA_SERPENT_HEAD,
        &SEA_SERPENT_BODY,
        &SEA_SERPENT_COIL,
        9,
        &[(&SP3_BELLY_SCALES, 1), (&SP3_HEAVY_LASHING_TAIL, 8), (&SEA_SERPENT_FLUKE, 9)],
    )
}

// ======================= Tier 5 =======================

// ---- Apep: t5, size 5. The colossal chaos serpent. ----

pub static APEP_HEAD: PartDef = PartDef {
    extra: &[Aura(2, Inflict::new(Frightened, 25, 1))],
    point_bonus: 0.5,
    ..head("apep head", SP3_HEAD_X, 22, 3, 6.0, 8, sharp("bite", 6, 9, 3))
};
pub static APEP_BODY: PartDef = torso("apep chaos body", 36, 5, &[H, S, X, X], 30);
pub static APEP_COIL: PartDef = torso("apep coil", 20, 4, SP3_COIL, 25);
/// Head extra: chaos does not die: it rises once 5 turns after dying, at
/// half health, unless the killing blow carried an element it is weak to
/// (a fire bane gives it the weakness). GUESS.
pub static CHAOS_HEART: PartDef = extra("chaos heart", 4, 1, &[RiseAgain(1), ElementBane(3)], 1.0);
/// Segment extra: a gullet that swallows a size 1-2 target, 3 a turn.
/// GUESS.
pub static APEP_GULLET: PartDef = extra("apep gullet", 8, 2, &[Swallow { damage: 3, max_size: 2 }], 1.0);

pub fn apep(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &APEP_HEAD,
        &APEP_BODY,
        &APEP_COIL,
        10,
        &[(&CHAOS_HEART, 0), (&APEP_GULLET, 1), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_GREAT_LASHING_TAIL, 10)],
    )
}

// ---- Bakunawa: t5, size 5, Water. A moon-eating winged sea serpent. ----

pub static BAKUNAWA_HEAD: PartDef = head("bakunawa head", SP3_HEAD_X, 16, 3, 6.0, 8, sharp("bite", 5, 9, 3));
pub static BAKUNAWA_BODY: PartDef =
    PartDef { extra: &[Swims], element: Some(Water), ..torso("bakunawa gilled body", 36, 5, &[H, S, X, X, X], 30) };
pub static BAKUNAWA_COIL: PartDef = torso("bakunawa coil", 20, 4, SP3_COIL, 25);
/// Head extra: a moon-dark aura: foes within 2 tiles are blinded. GUESS.
pub static MOON_EATER: PartDef = extra("moon-eating maw", 4, 1, &[Aura(2, Inflict::new(Blinded, 1, 1))], 0.0);
/// Segment extra: a muddy water spout, 4 tiles, 2 charges, every 6
/// turns: muddy 2 for 3 turns (sea-bed silt: an Earth part); its own
/// hits knock back 1. GUESS.
pub static BAKUNAWA_SPOUT: PartDef = elemental_shooter(
    "bakunawa silt spout",
    6,
    2,
    Some(Earth),
    serpent_shot("spout", (0, 0), 1, Blunt, 4, 2, 6, Some(Inflict::new(Muddy, 2, 3))),
    &[Knockback(1)],
);

pub fn bakunawa(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &BAKUNAWA_HEAD,
        &BAKUNAWA_BODY,
        &BAKUNAWA_COIL,
        9,
        &[
            (&MOON_EATER, 0),
            (&BAKUNAWA_SPOUT, 1),
            (&DRAGON_WINGS, 1),
            (&SP3_GREAT_BELLY_SCALES, 1),
            (&SP3_GREAT_LASHING_TAIL, 9),
        ],
    )
}

// ---- Bashe: t5, size 5, Wood. A green giant snake that eats elephants. ----

pub static BASHE_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("bashe head", SP3_HEAD_X, 22, 3, 6.0, 8, sharp("bite", 6, 9, 3))
};
pub static BASHE_BODY: PartDef = PartDef { element: Some(Wood), ..torso("bashe green body", 40, 5, &[H, S, X, X], 30) };
pub static BASHE_COIL: PartDef = torso("bashe coil", 20, 4, SP3_COIL, 25);
/// Segment extra: a gullet that swallows a size 1-4 target, 4 a turn.
/// It sits in the second-last coil: cutting free costs the bashe only its
/// tail end (on the front segment a swallowed human cut the whole body
/// off in the sim). GUESS.
pub static BASHE_GULLET: PartDef = extra("bashe gullet", 10, 3, &[Swallow { damage: 4, max_size: 4 }], 1.5);

pub fn bashe(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &BASHE_HEAD,
        &BASHE_BODY,
        &BASHE_COIL,
        10,
        &[(&BASHE_GULLET, 9), (&SP3_GREAT_BELLY_SCALES, 1), (&SP3_GREAT_LASHING_TAIL, 10)],
    )
}

// ---- Grootslang: t5, size 5, Earth. An elephant-headed serpent. ----

pub static GROOTSLANG_HEAD: PartDef =
    head("grootslang elephant head", SP3_HEAD_X, 22, 3, 6.0, 8, sharp("bite", 5, 9, 3));
pub static GROOTSLANG_BODY: PartDef =
    PartDef { element: Some(Earth), ..torso("grootslang body", 40, 5, &[H, S, X, X, X], 30) };
pub static GROOTSLANG_COIL: PartDef = torso("grootslang coil", 20, 4, SP3_COIL, 25);
/// Head extra: tusks that gore with every bump; a charge hits 3 harder
/// and knocks the target back. GUESS.
pub static GROOTSLANG_TUSKS: PartDef =
    PartDef { attack: sharp("gore", 2, 5, 2), ..extra("grootslang tusks", 6, 2, &[Charge(3), ChargeKnockback], 1.5) };
/// Segment extra: a trunk that holds, 2 a turn. GUESS.
pub static GROOTSLANG_TRUNK: PartDef =
    PartDef { attack: blunt("lash", 1, 3, 2), ..extra("grootslang trunk", 6, 2, &[Grab { damage: 2 }], 1.0) };
/// Segment extra: a crop for gems. GUESS.
pub static GEM_CROP: PartDef = extra("gem-hoarding crop", 4, 1, &[ThievingCrop], 0.0);

pub fn grootslang(ids: &mut IdGen) -> Body {
    snake_of_segments(
        ids,
        &GROOTSLANG_HEAD,
        &GROOTSLANG_BODY,
        &GROOTSLANG_COIL,
        8,
        &[
            (&GROOTSLANG_TUSKS, 0),
            (&GROOTSLANG_TRUNK, 1),
            (&GEM_CROP, 1),
            (&SP3_GREAT_BELLY_SCALES, 1),
            (&SP3_GREAT_LASHING_TAIL, 8),
        ],
    )
}

// ---- Orochi: t5, size 5, Fire. Eight heads, eight tails. ----

pub static OROCHI_HEAD: PartDef = head("orochi head", SP3_HEAD_X, 12, 3, 5.0, 8, sharp("bite", 1, 3, 3));
pub static OROCHI_TORSO: PartDef =
    PartDef { element: Some(Fire), ..torso("orochi eight-forked torso", 70, 5, &[H, H, H, H, H, H, H, X, X], 30) };
/// Torso extra: eight tails sweep every adjacent tile. GUESS.
pub static OROCHI_TAILS: PartDef =
    PartDef { attack: blunt("lash", 2, 4, 2), ..extra("eight tails", 8, 3, &[Sweep], 1.0) };
/// Head extra (on one head): fire breath, 3 tiles, 2 charges, every 6
/// turns, 2-5; 35% to set burning. GUESS.
pub static OROCHI_BREATH: PartDef = elemental_shooter(
    "orochi fire gland",
    4,
    1,
    Some(Fire),
    serpent_shot("breathe", (2, 5), 2, Elemental, 3, 2, 6, Some(Inflict::new(Burning, 1, 3).with_chance(35))),
    &[],
);

pub fn orochi(ids: &mut IdGen) -> Body {
    let heads = [(&OROCHI_HEAD, 1); 7];
    segmented_body(
        ids,
        &OROCHI_HEAD,
        &[&OROCHI_TORSO],
        &heads,
        &[],
        &[(&OROCHI_BREATH, 0), (&OROCHI_TAILS, 1), (&SP3_GREAT_BELLY_SCALES, 1)],
    )
}

// ---- Tarasque: t5, size 5, Metal. A six-legged lion-headed dragon under a spiked shell. ----

pub static TARASQUE_HEAD: PartDef = head("tarasque lion head", SP3_HEAD, 22, 3, 5.0, 8, sharp("bite", 4, 6, 3));
pub static TARASQUE_TORSO: PartDef =
    PartDef { element: Some(Metal), ..torso("tarasque shelled torso", 36, 5, &[H, L, L, L, L, L, L, X], 20) };
pub static TARASQUE_LEG: PartDef = leg("tarasque bear leg", 8, 3, 14.0, 0.3);
pub static TARASQUE_FOOT: PartDef = foot("tarasque clawed foot", 4, 2, None, 0.10);
/// Torso extra: a spiked shell: armour 3 on the torso and sharp hits on
/// it lose 1 more; below half health its spikes rise and a melee attacker
/// takes 2. Always-on thorns stripped a bare-handed human's limbs in a
/// few turns (5% wins in the sim), so they wait for half health. GUESS.
pub static TARASQUE_SHELL: PartDef = extra(
    "tarasque spiked shell",
    10,
    3,
    &[TorsoArmour(3), SharpProtection(1), WhenHurt(50, &Thorns { damage: 2, sharp: true })],
    2.0,
);

pub fn tarasque(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &TARASQUE_HEAD,
        &[&TARASQUE_TORSO],
        &[],
        &same_legs::<6>(&TARASQUE_LEG, Some(&TARASQUE_FOOT), Lower, 1),
        &[(&TARASQUE_SHELL, 1)],
    )
}

// ---- Yinglong: t5, size 5, Lightning. A winged rain dragon. ----

pub static YINGLONG_HEAD: PartDef = head("yinglong head", SP3_HEAD_X, 18, 3, 6.0, 8, sharp("bite", 5, 8, 3));
pub static YINGLONG_TORSO: PartDef =
    PartDef { element: Some(Lightning), ..torso("yinglong torso", 50, 5, SP3_FOUR_XXX, 30) };
pub static YINGLONG_LEG: PartDef = leg("yinglong leg", 8, 3, 18.0, 0.4);
pub static YINGLONG_FOOT: PartDef = foot("yinglong clawed foot", 4, 2, sharp("claw", 1, 3, 2), 0.10);
/// Head extra: lightning breath, 5 tiles, 3 charges, every 8 turns, 1-3;
/// 30% to stun 1 turn. GUESS.
pub static YINGLONG_BREATH: PartDef = elemental_shooter(
    "yinglong thunder gland",
    5,
    1,
    Some(Lightning),
    serpent_shot("breathe", (1, 3), 1, Elemental, 5, 3, 8, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
    &[],
);
/// Torso extra: rain wings, a leap of 5 tiles every 6 turns. GUESS.
pub static RAIN_WINGS: PartDef = extra("rain-dragon wings", 8, 3, &[Leap(5, 6), Speed(10.0), Flies(5)], 1.0);
/// Torso extra: lightning feeds it. GUESS.
pub static YINGLONG_HEART: PartDef =
    PartDef { element: Some(Lightning), ..extra("yinglong storm heart", 5, 1, &[ElementFed], 0.5) };

pub fn yinglong(ids: &mut IdGen) -> Body {
    segmented_body(
        ids,
        &YINGLONG_HEAD,
        &[&YINGLONG_TORSO],
        &[],
        &same_legs::<4>(&YINGLONG_LEG, Some(&YINGLONG_FOOT), Lower, 1),
        &[(&YINGLONG_BREATH, 0), (&RAIN_WINGS, 1), (&YINGLONG_HEART, 1)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::roster::Group;

    /// The 61 species with their glyph and size class. Azhdaha and the sea
    /// serpent are size class 4, not the list's 5: a tier 4 torso is at
    /// most size 4 (docs/part-rules.md), so their glyph is not bold.
    const SP3_ROSTER: [(Species, char, i32); 61] = [
        (Species::Asp, 'a', 1),
        (Species::Cerastes, 'c', 1),
        (Species::Dipsas, 'd', 1),
        (Species::Dragonet, 'd', 1),
        (Species::EmberDrakeling, 'd', 2),
        (Species::Haemorrhois, 'h', 1),
        (Species::HoopSnake, 's', 2),
        (Species::Hypnale, 'h', 1),
        (Species::Jaculus, 'j', 1),
        (Species::JointSnake, 's', 1),
        (Species::Prester, 'p', 1),
        (Species::Scitalis, 's', 1),
        (Species::Seps, 's', 1),
        (Species::Wyrmling, 'w', 2),
        (Species::Amphiptere, 'a', 2),
        (Species::Bolla, 'b', 3),
        (Species::Drac, 'd', 2),
        (Species::Draconcopedes, 'd', 3),
        (Species::Gwiber, 'g', 2),
        (Species::Mamlambo, 'm', 3),
        (Species::MboiTui, 't', 2),
        (Species::Mizuchi, 'm', 3),
        (Species::Ouroboros, 'o', 2),
        (Species::SandDrake, 'd', 2),
        (Species::Tatzelwurm, 't', 2),
        (Species::Tengshe, 't', 2),
        (Species::Tsuchinoko, 't', 2),
        (Species::Uraeus, 'u', 2),
        (Species::Amaru, 'a', 3),
        (Species::Boitata, 'b', 3),
        (Species::Cuelebre, 'c', 3),
        (Species::FeatheredSerpent, 's', 3),
        (Species::Imugi, 'i', 3),
        (Species::Jiaolong, 'j', 3),
        (Species::Knucker, 'k', 3),
        (Species::Lamia, 'l', 3),
        (Species::Lindworm, 'l', 3),
        (Species::Mushussu, 'm', 3),
        (Species::Peluda, 'p', 3),
        (Species::Snallygaster, 's', 3),
        (Species::StormDrake, 'd', 3),
        (Species::Xiuhcoatl, 'x', 3),
        (Species::Ajatar, 'A', 4),
        (Species::Gaasyendietha, 'G', 4),
        (Species::Inkanyamba, 'I', 4),
        (Species::Kulshedra, 'K', 4),
        (Species::LambtonWorm, 'W', 4),
        (Species::Makara, 'M', 4),
        (Species::NinkiNanka, 'N', 4),
        (Species::Sisiutl, 'S', 4),
        (Species::Uktena, 'U', 4),
        (Species::Zmey, 'Z', 4),
        (Species::Azhdaha, 'A', 4),
        (Species::SeaSerpent, 'S', 4),
        (Species::Apep, 'A', 5),
        (Species::Bakunawa, 'B', 5),
        (Species::Bashe, 'B', 5),
        (Species::Grootslang, 'G', 5),
        (Species::Orochi, 'O', 5),
        (Species::Tarasque, 'T', 5),
        (Species::Yinglong, 'Y', 5),
    ];

    #[test]
    fn sp3_species_build_with_extras_glyph_and_size() {
        let mut ids = IdGen::default();
        for (s, glyph, size) in SP3_ROSTER {
            let b = s.body(&mut ids);
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}", s.name());
            assert_eq!(s.glyph(), glyph, "{}", s.name());
            assert_eq!(b.size_class(), size, "{}", s.name());
            assert_eq!(s.bold(), size == 5, "{}", s.name());
            assert_eq!(s.group(), Group::Serpent, "{}", s.name());
            for p in &b.parts {
                assert_eq!(p.slot_kinds, p.def.slots, "{}: {} grew a slot", s.name(), p.name());
            }
        }
    }

    #[test]
    fn sp3_serpents_fill_their_group() {
        assert_eq!(Species::ALL.iter().filter(|s| s.group() == Group::Serpent).count(), 75);
    }

    #[test]
    fn sp3_segments_count_as_the_list_says() {
        let segs = |s: Species| {
            s.body(&mut IdGen::default()).parts.iter().filter(|p| p.category() == Category::Structural).count()
        };
        for (s, n) in [
            (Species::Asp, 3),
            (Species::JointSnake, 4),
            (Species::Tsuchinoko, 2),
            (Species::Bolla, 5),
            (Species::Imugi, 6),
            (Species::Ajatar, 7),
            (Species::LambtonWorm, 8),
            (Species::SeaSerpent, 9),
            (Species::Apep, 10),
            (Species::Bashe, 10),
        ] {
            assert_eq!(segs(s), n, "{}", s.name());
        }
        let heads =
            |s: Species| s.body(&mut IdGen::default()).parts.iter().filter(|p| p.category() == Category::Head).count();
        assert_eq!(
            (heads(Species::Amaru), heads(Species::Sisiutl), heads(Species::Zmey), heads(Species::Orochi)),
            (2, 2, 3, 8)
        );
    }

    #[test]
    fn sp3_shared_rules_sit_on_the_right_parts() {
        assert!(SISIUTL_HIDE.extra.contains(&StickyHide(40)));
        assert!(SNALLYGASTER_TENTACLES.extra.contains(&Snatch(2)));
        assert!(CHAOS_HEART.extra.contains(&RiseAgain(1)));
        for d in [&EMBER_HEART, &URAEUS_HOOD, &STORM_HEART, &INKANYAMBA_HEART, &YINGLONG_HEART] {
            assert!(d.extra.contains(&ElementFed), "{}", d.name);
        }
        assert!(BOLLA_BROOD.extra.contains(&Brood { pct: 30, torso: false, young: Species::Bolla }));
        assert!(BASHE_GULLET.extra.contains(&Swallow { damage: 4, max_size: 4 }));
        let mut ids = IdGen::default();
        assert_eq!(lamia(&mut ids).intelligence_tier(), 3);
        assert_eq!(lamia(&mut ids).hands().len(), 2);
        assert!(knucker(&mut ids).ranged_attacks().iter().any(|a| a.verb == "lash"));
        assert!(jaculus(&mut ids).leap().is_some() && yinglong(&mut ids).leap().is_some());
    }

    #[test]
    fn sp3_belly_scales_give_a_legless_serpent_its_speed() {
        let mut ids = IdGen::default();
        let mut b = asp(&mut ids);
        let fast = b.speed();
        let scales = b.parts.iter().find(|p| std::ptr::eq(p.def, &SP3_BELLY_SCALES)).unwrap().id;
        b.sever(scales);
        assert_eq!(fast - b.speed(), 20);
    }
}
