//! Celestials, tier 4: apkallu, archangel, black tortoise, cherub, dominion,
//! eclipse head, fallen angel, garuda, girtablilu, norn, ophan, sleipnir,
//! vermilion bird, watcher, white tiger and winged victory.
//! Every number is a GUESS, tuned in the bump sim to its tier's band.
//!
//! Bodies are head-rooted: index 0 the head, index 1 the torso hanging from
//! it. Those with arms use the shared limbs of `celestials_shared`.

use super::celestials_shared::{
    ANGEL_ARM, ANGEL_FOOT, ANGEL_HAND, ANGEL_LEG, ARCHANGEL_ARM, ARCHANGEL_FOOT, ARCHANGEL_HAND, ARCHANGEL_LEG,
    EYE_FOR_AN_EYE_BONUS, HALO, STARFALL_BONUS,
};
use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::{GREAT_FEATHERED_WINGS, HORSE_TAIL};
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

/// A head holding the torso.
const BARE_HEAD: &[Category] = &[S];
/// A head holding the torso and one extra.
const HEAD_ONE: &[Category] = &[S, X];
/// A head holding the torso and two extras.
const HEAD_TWO: &[Category] = &[S, X, X];
/// Four limbs and one, two or three extras.
const FOUR_ONE: &[Category] = &[H, L, L, L, L, X];
const FOUR_TWO: &[Category] = &[H, L, L, L, L, X, X];
const FOUR_THREE: &[Category] = &[H, L, L, L, L, X, X, X];

/// Where an extra grows: the head or the torso.
const HEAD: usize = 0;
const TORSO: usize = 1;

/// A natural shot: verb, damage, kind, reach, charges, turns to recharge
/// and what it inflicts.
const fn shot(
    verb: &'static str,
    damage: (i32, i32),
    kind: DamageType,
    max: i32,
    charges: u32,
    recharge: u32,
    inflict: Option<Inflict>,
) -> Option<NaturalRanged> {
    let range = RangeDef { min: 1, max, falloff: 4.0 };
    Some(NaturalRanged { verb, damage, size: 2, kind, range, charges, recharge, inflict })
}

/// The same part, of element `e`.
const fn of(e: Element, part: PartDef) -> PartDef {
    PartDef { element: Some(e), ..part }
}

// ---- Apkallu: tier 4, size 3, neutral, water. A sage in a fish's skin. ----

pub static APKALLU_HEAD: PartDef =
    smart_head("apkallu bearded head", HEAD_ONE, 10, 2, 5.0, 10, DRAGON_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static APKALLU_TORSO: PartDef = of(Element::Water, torso("apkallu torso", 17, 3, FOUR_TWO, 25));
/// Hands that bless, and strike the wicked. GUESS.
pub static APKALLU_HAND: PartDef = hand("apkallu blessing hand", 4, 2, blunt("strike", 2, 3, 2), 0.10, 2);
/// Torso extra: the fish's skin it wears: +1 armour while it lasts, and it
/// swims. GUESS.
pub static APKALLU_CLOAK: PartDef = of(Element::Water, extra("apkallu fish cloak", 5, 2, &[Armour(1), Swims], 1.5));
/// Torso extra: sprinkled water, 3 tiles, that may freeze. GUESS.
pub static APKALLU_WATER: PartDef = PartDef {
    ranged: shot(
        "sprinkle",
        (1, 3),
        DamageType::Elemental,
        3,
        2,
        5,
        Some(Inflict::new(Freezing, 1, 3).with_chance(40)),
    ),
    ..of(Element::Water, extra("apkallu water bucket", 3, 1, &[], 0.0))
};
/// Head extra: the star lore of the seven sages calls stars down. GUESS.
pub static APKALLU_STAR_CROWN: PartDef = extra("apkallu star crown", 4, 1, &[Starfall], STARFALL_BONUS);

/// Apkallu: man-sized limbs, a fish cloak, sprinkled water, falling stars.
pub fn apkallu(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &APKALLU_HEAD,
        &APKALLU_TORSO,
        &biped(&ANGEL_ARM, Some(&APKALLU_HAND), &ANGEL_LEG, Some(&ANGEL_FOOT)),
        &[(&APKALLU_STAR_CROWN, HEAD), (&APKALLU_CLOAK, TORSO), (&APKALLU_WATER, TORSO)],
    )
}

// ---- Archangel: tier 4, size 4, neutral, fire. Captain of the host. ----

pub static ARCHANGEL_HEAD: PartDef =
    smart_head("archangel head", HEAD_ONE, 10, 2, 5.0, 12, DRAGON_INTELLIGENCE, blunt("headbutt", 1, 2, 2));
pub static ARCHANGEL_TORSO: PartDef = torso("archangel torso", 19, 4, FOUR_TWO, 25);
/// Hands of holy fire: a blow may set its target burning. GUESS.
pub static ARCHANGEL_BURNING_HAND: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(30))],
    ..of(Element::Fire, hand("archangel burning hand", 5, 2, blunt("strike", 1, 3, 2), 0.10, 3))
};
/// Torso extra: a captain's breastplate, +1 armour. GUESS.
pub static ARCHANGEL_PLATE: PartDef = extra("archangel breastplate", 5, 2, &[Armour(1)], 1.0);

/// Archangel: great limbs (it spawns holding a spear), a halo, great wings.
pub fn archangel(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ARCHANGEL_HEAD,
        &ARCHANGEL_TORSO,
        &biped(&ARCHANGEL_ARM, Some(&ARCHANGEL_BURNING_HAND), &ARCHANGEL_LEG, Some(&ARCHANGEL_FOOT)),
        &[(&HALO, HEAD), (&GREAT_FEATHERED_WINGS, TORSO), (&ARCHANGEL_PLATE, TORSO)],
    )
}

// ---- Black tortoise: tier 4, size 4, neutral, water and earth. ----

pub static BLACK_TORTOISE_HEAD: PartDef =
    of(Element::Water, head("black tortoise head", BARE_HEAD, 10, 2, 5.0, 8, sharp("snap", 2, 5, 2)));
/// The snake wound round the shell: a second head whose bite poisons. GUESS.
pub static BLACK_TORTOISE_SNAKE: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 3))],
    point_bonus: 0.5,
    ..head("black tortoise snake head", BARE_HEAD, 6, 1, 5.0, 9, sharp("bite", 1, 3, 1))
};
/// The shell of the north: hits on it deal 3 less in all, 1 of it as an
/// armored part. GUESS.
pub static BLACK_TORTOISE_SHELL: PartDef = PartDef {
    armored: true,
    extra: &[TorsoArmour(2)],
    point_bonus: 1.5,
    ..of(Element::Earth, torso("black tortoise shell", 16, 4, &[H, H, L, L, L, L, X], 25))
};
pub static BLACK_TORTOISE_LEG: PartDef = leg("black tortoise leg", 8, 2, 11.0, 0.2);
pub static BLACK_TORTOISE_FOOT: PartDef = foot("black tortoise foot", 5, 2, blunt("stomp", 1, 2, 2), 0.10);
/// Torso extra: the cold of the north: it swims, and whoever strikes it may
/// freeze. GUESS.
pub static BLACK_TORTOISE_FROST: PartDef = of(
    Element::Water,
    extra("black tortoise frost", 4, 1, &[Swims, OnStruck(Inflict::new(Freezing, 1, 3).with_chance(20))], 0.0),
);

/// Black tortoise: a beaked head and a snake's, four stout legs, a shell.
pub fn black_tortoise(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &BLACK_TORTOISE_HEAD,
        &BLACK_TORTOISE_SHELL,
        &[&BLACK_TORTOISE_SNAKE],
        &four_legs(&BLACK_TORTOISE_LEG, Some(&BLACK_TORTOISE_FOOT)),
        &[(&BLACK_TORTOISE_FROST, TORSO)],
    )
}

// ---- Cherub: tier 4, size 4, neutral, fire. Four faces, four wings. ----

/// The human face does the thinking. Every head joins a bump, so none
/// bites hard. GUESS.
pub static CHERUB_HUMAN_HEAD: PartDef =
    smart_head("cherub human head", BARE_HEAD, 10, 2, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 1, 2));
pub static CHERUB_LION_HEAD: PartDef = head("cherub lion head", BARE_HEAD, 9, 2, 5.0, 8, sharp("bite", 1, 3, 2));
pub static CHERUB_BULL_HEAD: PartDef = head("cherub bull head", BARE_HEAD, 10, 2, 5.0, 7, sharp("gore", 1, 2, 2));
pub static CHERUB_EAGLE_HEAD: PartDef = head("cherub eagle head", BARE_HEAD, 7, 1, 5.0, 12, sharp("peck", 1, 2, 1));
/// Coals of fire burn within. GUESS.
pub static CHERUB_TORSO: PartDef = of(Element::Fire, torso("cherub torso", 33, 4, &[H, H, H, H, L, L, L, L, X, X], 25));
pub static CHERUB_LEG: PartDef = leg("cherub leg", 7, 2, 18.0, 0.4);
pub static CHERUB_HOOF: PartDef = foot("cherub bull hoof", 4, 2, blunt("kick", 1, 2, 2), 0.10);
/// Torso extra: the second pair of wings, folded over the body: +10%
/// redirect, +2 evasion against shots. GUESS.
pub static CHERUB_FOLDED_WINGS: PartDef = extra("cherub folded wings", 6, 2, &[Redirect(10), RangedEvasion(2.0)], 0.0);

/// Cherub: four heads, bull's hooves, two pairs of wings.
pub fn cherub(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &CHERUB_HUMAN_HEAD,
        &CHERUB_TORSO,
        &[&CHERUB_LION_HEAD, &CHERUB_BULL_HEAD, &CHERUB_EAGLE_HEAD],
        &four_legs(&CHERUB_LEG, Some(&CHERUB_HOOF)),
        &[(&GREAT_FEATHERED_WINGS, TORSO), (&CHERUB_FOLDED_WINGS, TORSO)],
    )
}

// ---- Dominion: tier 4, size 4, neutral, metal. It gives the orders. ----

/// A tier 3 mind: it rallies the room by itself (`tier3_ai`). GUESS.
pub static DOMINION_HEAD: PartDef =
    smart_head("dominion crowned head", HEAD_ONE, 16, 2, 5.0, 12, DRAGON_INTELLIGENCE, blunt("headbutt", 1, 2, 2));
pub static DOMINION_TORSO: PartDef = torso("dominion robed torso", 42, 4, FOUR_THREE, 25);
/// Torso extra: a bolt from the orb of office, 5 tiles, two charges. GUESS.
pub static DOMINION_ORB: PartDef = PartDef {
    ranged: shot("bolt", (2, 4), DamageType::Elemental, 5, 2, 6, None),
    ..of(Element::Metal, extra("dominion orb", 5, 1, &[], 0.0))
};
/// Torso extra: the scales of judgement: a blow that takes a part off it is
/// paid for. GUESS.
pub static DOMINION_SCALES: PartDef = extra("dominion scales", 4, 1, &[EyeForAnEye], EYE_FOR_AN_EYE_BONUS);

/// Dominion: great limbs, a halo, an orb, scales, great wings.
pub fn dominion(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &DOMINION_HEAD,
        &DOMINION_TORSO,
        &biped(&ARCHANGEL_ARM, Some(&ARCHANGEL_HAND), &ARCHANGEL_LEG, Some(&ARCHANGEL_FOOT)),
        &[(&HALO, HEAD), (&DOMINION_ORB, TORSO), (&DOMINION_SCALES, TORSO), (&GREAT_FEATHERED_WINGS, TORSO)],
    )
}

// ---- Eclipse head: tier 4, size 4, predator. It eats the sun and moon. ----

pub static ECLIPSE_HEAD: PartDef = head("eclipse giant head", HEAD_ONE, 22, 2, 5.0, 10, sharp("bite", 4, 5, 2));
/// The severed neck behind the head: what it swallows sits here, and can cut
/// its way out. GUESS.
pub static ECLIPSE_NECK: PartDef = torso("eclipse severed neck", 54, 4, &[H, X, X, X], 30);
/// Neck extra: it swallows a size 1-3 creature whole, 2 a turn. The jaws
/// gape round whatever is close and join every bump, as it has no limbs to
/// strike with. GUESS.
pub static ECLIPSE_GULLET: PartDef = PartDef {
    attack: blunt("engulf", 7, 9, 2),
    ..extra("eclipse gullet", 6, 2, &[Swallow { damage: 2, max_size: 3 }], 1.0)
};
/// Head extra: it drinks the light: hostiles within 2 tiles see 2 tiles
/// less. GUESS.
pub static ECLIPSE_GLOOM: PartDef = extra("eclipse gloom", 4, 1, &[Aura(2, Inflict::new(Blinded, 2, 1))], 0.0);
/// Neck extra: the hunger that drives it over the sky: it flies, and with no
/// legs this is all its speed. GUESS.
pub static ECLIPSE_DRIFT: PartDef = extra("eclipse drift", 4, 1, &[Speed(75.0), Flies(4)], 1.0);

/// Neck extra: the matted hair whips round it as it turns, a second blow for a
/// body with no limbs, and pads it like hide: +2 armour. GUESS.
pub static ECLIPSE_HAIR: PartDef =
    PartDef { attack: blunt("lash", 5, 7, 2), ..extra("eclipse trailing hair", 6, 2, &[Armour(2)], 1.0) };

/// Eclipse head: a giant head on a stump of neck, no limbs.
pub fn eclipse_head(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ECLIPSE_HEAD,
        &ECLIPSE_NECK,
        &[],
        &[(&ECLIPSE_GLOOM, HEAD), (&ECLIPSE_GULLET, TORSO), (&ECLIPSE_DRIFT, TORSO), (&ECLIPSE_HAIR, TORSO)],
    )
}

// ---- Fallen angel: tier 4, size 3, predator, fire. ----

pub static FALLEN_ANGEL_HEAD: PartDef =
    smart_head("fallen angel head", HEAD_ONE, 9, 2, 5.0, 10, DRAGON_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static FALLEN_ANGEL_TORSO: PartDef = torso("fallen angel scorched torso", 13, 3, FOUR_ONE, 25);
/// Clawed since the fall. GUESS.
pub static FALLEN_ANGEL_HAND: PartDef = hand("fallen angel clawed hand", 4, 2, sharp("claw", 1, 3, 2), 0.10, 2);
/// Head extra: the broken halo still glows: melee attackers take 2. It can't
/// fall again, so losing it does nothing more. GUESS.
pub static BROKEN_HALO: PartDef =
    of(Element::Fire, extra("broken halo", 3, 1, &[Thorns { damage: 2, sharp: false }], 1.0));
/// Torso extra: burnt wings that no longer fly: a leap of 4. GUESS.
pub static BURNT_WINGS: PartDef = of(Element::Fire, extra("burnt wings", 5, 2, &[Leap(4, 5)], 0.5));

/// Fallen angel: man-sized limbs (it spawns holding a short sword), a
/// broken halo, burnt wings.
pub fn fallen_angel(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &FALLEN_ANGEL_HEAD,
        &FALLEN_ANGEL_TORSO,
        &biped(&ANGEL_ARM, Some(&FALLEN_ANGEL_HAND), &ANGEL_LEG, Some(&ANGEL_FOOT)),
        &[(&BROKEN_HALO, HEAD), (&BURNT_WINGS, TORSO)],
    )
}

// ---- Garuda: tier 4, size 4, predator, fire. The hunter of serpents. ----

pub static GARUDA_HEAD: PartDef =
    smart_head("garuda eagle head", BARE_HEAD, 11, 2, 5.0, 12, SMART_INTELLIGENCE, sharp("peck", 2, 4, 2));
pub static GARUDA_TORSO: PartDef = of(Element::Fire, torso("garuda golden torso", 20, 4, FOUR_TWO, 25));
pub static GARUDA_LEG: PartDef = leg("garuda leg", 8, 2, 20.0, 0.6);
/// Talons that carry off a size 1-3 creature and drop it. GUESS.
pub static GARUDA_TALON: PartDef =
    PartDef { extra: &[Snatch(3)], ..limb_end("garuda talon", 5, 2, sharp("rake", 1, 3, 2), (0.10, 0.15)) };
/// Torso extra: blood no snake can poison. GUESS.
pub static GARUDA_BLOOD: PartDef = extra("garuda serpent-proof blood", 4, 1, &[PoisonProof], 0.5);

/// Garuda: great arms, snatching talons, great wings, poison-proof blood.
pub fn garuda(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GARUDA_HEAD,
        &GARUDA_TORSO,
        &biped(&ARCHANGEL_ARM, Some(&ARCHANGEL_HAND), &GARUDA_LEG, Some(&GARUDA_TALON)),
        &[(&GREAT_FEATHERED_WINGS, TORSO), (&GARUDA_BLOOD, TORSO)],
    )
}

// ---- Girtablilu: tier 4, size 4, neutral, earth. The scorpion-man. ----

pub static GIRTABLILU_HEAD: PartDef =
    smart_head("girtablilu horned head", BARE_HEAD, 14, 2, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 2));
/// A man's chest on a scorpion's body: arms, pincers and four legs. GUESS.
pub static GIRTABLILU_BODY: PartDef =
    of(Element::Earth, torso("girtablilu scorpion body", 50, 4, &[H, L, L, L, L, L, L, L, L, X], 25));
pub static GIRTABLILU_LEG: PartDef = bare_leg("girtablilu leg", 5, 2, 13.0, 0.3);
pub static GIRTABLILU_PINCER_ARM: PartDef = limb("girtablilu pincer arm", Upper, 6, 2, true, 1.0, (0.0, 5.0, 0.2));
/// A pincer whose hit holds the target. GUESS.
pub static GIRTABLILU_PINCER: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..hand("girtablilu pincer", 5, 2, sharp("pinch", 1, 3, 2), 0.10, 0)
};
/// Torso extra: a tail whose sting poisons, joining every bump. GUESS.
pub static GIRTABLILU_TAIL: PartDef = PartDef {
    attack: sharp("sting", 1, 3, 2),
    ..extra("girtablilu scorpion tail", 5, 2, &[StrikeInflict(Inflict::new(Poison, 1, 3).with_chance(60))], 0.5)
};

/// Girtablilu: two arms (it spawns holding a spear), two pincers, four
/// scorpion legs, a stinging tail.
pub fn girtablilu(ids: &mut IdGen) -> Body {
    let arm = (&ANGEL_ARM, Some(&ANGEL_HAND), Upper);
    let pincer = (&GIRTABLILU_PINCER_ARM, Some(&GIRTABLILU_PINCER), Upper);
    let leg = (&GIRTABLILU_LEG, None, Lower);
    assemble(
        ids,
        &GIRTABLILU_HEAD,
        &GIRTABLILU_BODY,
        &[arm, arm, pincer, pincer, leg, leg, leg, leg],
        &[(&GIRTABLILU_TAIL, TORSO)],
    )
}

// ---- Norn: tier 4, size 3, neutral, metal. A weaver of fates. ----

pub static NORN_HEAD: PartDef =
    smart_head("norn hooded head", BARE_HEAD, 18, 2, 5.0, 10, DRAGON_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static NORN_TORSO: PartDef = torso("norn cloaked torso", 50, 3, FOUR_TWO, 25);
/// The shears that end a thread: a hard cut that bleeds. GUESS.
pub static NORN_SHEARS: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(60))],
    ..of(Element::Metal, hand("norn shears", 5, 2, sharp("shear", 5, 8, 2), 0.10, 1))
};
/// Torso extra: the thread of fate, 4 tiles: it binds its target, 40 speed
/// slower for 3 turns, and does no harm. GUESS.
pub static NORN_THREAD: PartDef = PartDef {
    ranged: shot("fling", (0, 0), DamageType::Blunt, 4, 1, 5, Some(Inflict::new(Slow, 40, 3))),
    ..extra("norn thread of fate", 4, 1, &[], 0.0)
};
/// Torso extra: a tapestry in which every cut is answered; its weave guards
/// the torso, +2 armour. GUESS.
pub static NORN_TAPESTRY: PartDef =
    extra("norn tapestry", 4, 1, &[EyeForAnEye, TorsoArmour(2)], EYE_FOR_AN_EYE_BONUS + 1.0);

/// Norn: one hand on the shears, one on the thread.
pub fn norn(ids: &mut IdGen) -> Body {
    let leg = (&ANGEL_LEG, Some(&ANGEL_FOOT), Lower);
    assemble(
        ids,
        &NORN_HEAD,
        &NORN_TORSO,
        &[(&ANGEL_ARM, Some(&NORN_SHEARS), Upper), (&ANGEL_ARM, Some(&ANGEL_HAND), Upper), leg, leg],
        &[(&NORN_THREAD, TORSO), (&NORN_TAPESTRY, TORSO)],
    )
}

// ---- Ophan: tier 4, size 4, neutral, lightning. A wheel in a wheel. ----

/// The great eye at the hub: it looks, and rams. GUESS.
pub static OPHAN_EYE: PartDef = head("ophan hub eye", HEAD_ONE, 11, 2, 5.0, 12, blunt("ram", 2, 4, 2));
pub static OPHAN_FRAME: PartDef = of(Element::Lightning, torso("ophan crossed frame", 26, 4, &[H, L, L, L, L, X], 25));
/// A wheel, spokes to the hub: a leg like any other, only faster. GUESS.
pub static OPHAN_WHEEL: PartDef = leg("ophan wheel", 7, 2, 30.0, 0.5);
/// The crackling rim, set with eyes, grinds what it rolls over. GUESS.
pub static OPHAN_RIM: PartDef = of(Element::Lightning, foot("ophan rim", 4, 1, blunt("shock", 1, 2, 1), 0.10));
/// Head extra: eyes all round and no face to strike: never blinded or
/// frightened (hollow). GUESS.
pub static OPHAN_MANY_EYES: PartDef = extra("ophan many eyes", 4, 1, &[Hollow, Vision(2)], 1.0);
/// Torso extra: the wheels' run-up, +5 on a charge. GUESS.
pub static OPHAN_MOMENTUM: PartDef = extra("ophan momentum", 5, 1, &[Charge(5)], 1.0);

/// Ophan: four crackling wheels round a hub.
pub fn ophan(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &OPHAN_EYE,
        &OPHAN_FRAME,
        &four_legs(&OPHAN_WHEEL, Some(&OPHAN_RIM)),
        &[(&OPHAN_MANY_EYES, HEAD), (&OPHAN_MOMENTUM, TORSO)],
    )
}

// ---- Sleipnir: tier 4, size 4, neutral, lightning. The eight-legged. ----

pub static SLEIPNIR_HEAD: PartDef = head("sleipnir head", BARE_HEAD, 11, 2, 5.0, 10, sharp("bite", 2, 3, 2));
pub static SLEIPNIR_TORSO: PartDef =
    of(Element::Lightning, torso("sleipnir grey torso", 28, 4, &[H, L, L, L, L, L, L, L, L, X, X], 25));
pub static SLEIPNIR_LEG: PartDef = leg("sleipnir leg", 6, 2, 12.0, 0.2);
pub static SLEIPNIR_HOOF: PartDef = foot("sleipnir hoof", 3, 2, blunt("kick", 1, 2, 2), 0.10);
/// Torso extra: a gallop over sea and sky: +25 speed, a charge that knocks
/// back, and it crosses water and chasms. GUESS.
pub static SLEIPNIR_GALLOP: PartDef =
    extra("sleipnir sky gallop", 5, 1, &[Speed(25.0), Charge(2), ChargeKnockback, Flies(4)], 2.0);

/// Sleipnir: eight legs, a sky gallop, a horse's tail.
pub fn sleipnir(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SLEIPNIR_HEAD,
        &SLEIPNIR_TORSO,
        &[(&SLEIPNIR_LEG, Some(&SLEIPNIR_HOOF), Lower); 8],
        &[(&SLEIPNIR_GALLOP, TORSO), (&HORSE_TAIL, TORSO)],
    )
}

// ---- Vermilion bird: tier 4, size 4, predator, fire. The south's guardian. ----

pub static VERMILION_BIRD_HEAD: PartDef = head("vermilion bird head", HEAD_ONE, 20, 2, 5.0, 12, sharp("peck", 3, 6, 2));
pub static VERMILION_BIRD_TORSO: PartDef =
    of(Element::Fire, torso("vermilion bird torso", 55, 4, &[H, L, L, X, X], 25));
pub static VERMILION_BIRD_LEG: PartDef = leg("vermilion bird leg", 7, 2, 22.0, 0.8);
pub static VERMILION_BIRD_TALON: PartDef = limb_end("vermilion bird talon", 4, 2, sharp("rake", 2, 3, 2), (0.10, 0.15));
/// Head extra: fire breath, 3 tiles, that may set its target burning. GUESS.
pub static VERMILION_BREATH: PartDef = PartDef {
    ranged: shot("breathe", (2, 5), DamageType::Elemental, 3, 1, 5, Some(Inflict::new(Burning, 1, 3).with_chance(35))),
    ..of(Element::Fire, extra("vermilion fire breath", 4, 1, &[], 0.0))
};
/// Torso extra: plumage that drinks fire (element-fed). GUESS.
pub static VERMILION_PLUMAGE: PartDef = of(Element::Fire, extra("vermilion plumage", 4, 1, &[ElementFed], 0.5));

/// Vermilion bird: raking talons, fire breath, fire-fed plumage, great wings.
pub fn vermilion_bird(ids: &mut IdGen) -> Body {
    let leg = (&VERMILION_BIRD_LEG, Some(&VERMILION_BIRD_TALON), Lower);
    assemble(
        ids,
        &VERMILION_BIRD_HEAD,
        &VERMILION_BIRD_TORSO,
        &[leg, leg],
        &[(&VERMILION_BREATH, HEAD), (&VERMILION_PLUMAGE, TORSO), (&GREAT_FEATHERED_WINGS, TORSO)],
    )
}

// ---- Watcher: tier 4, size 4, predator, metal. It came down and stayed. ----

pub static WATCHER_HEAD: PartDef =
    smart_head("watcher head", HEAD_TWO, 12, 2, 5.0, 12, DRAGON_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static WATCHER_TORSO: PartDef = torso("watcher torso", 25, 4, FOUR_ONE, 25);
/// An arm still in its chains, which whip at every tile round it. GUESS.
pub static WATCHER_CHAINED_ARM: PartDef = PartDef {
    attack: blunt("whip", 2, 3, 2),
    extra: &[Sweep],
    point_bonus: 1.0,
    ..of(Element::Metal, limb("watcher chained arm", Upper, 9, 2, true, 1.5, (0.0, 8.0, 0.2)))
};
/// Head extra: eyes that never close, +3 vision. GUESS.
pub static WATCHER_EYES: PartDef = extra("watcher sleepless eyes", 4, 1, &[Vision(3)], 0.5);
/// Head extra: the secrets of the stars, which it can still call down. GUESS.
pub static WATCHER_STAR_LORE: PartDef = extra("watcher star brand", 4, 1, &[Starfall], STARFALL_BONUS);

/// Watcher: chained arms, sleepless eyes, falling stars, great wings.
pub fn watcher(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WATCHER_HEAD,
        &WATCHER_TORSO,
        &biped(&WATCHER_CHAINED_ARM, Some(&ARCHANGEL_HAND), &ARCHANGEL_LEG, Some(&ARCHANGEL_FOOT)),
        &[(&WATCHER_EYES, HEAD), (&WATCHER_STAR_LORE, HEAD), (&GREAT_FEATHERED_WINGS, TORSO)],
    )
}

// ---- White tiger: tier 4, size 4, predator, metal. The west's guardian. ----

pub static WHITE_TIGER_HEAD: PartDef = head("white tiger head", HEAD_ONE, 14, 2, 5.0, 10, sharp("bite", 3, 5, 2));
pub static WHITE_TIGER_TORSO: PartDef = torso("white tiger torso", 40, 4, FOUR_ONE, 25);
pub static WHITE_TIGER_LEG: PartDef = leg("white tiger leg", 7, 2, 22.0, 0.8);
/// Metal claws that may bleed. GUESS.
pub static WHITE_TIGER_CLAW: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(20))],
    ..of(Element::Metal, limb_end("white tiger claw", 4, 2, sharp("claw", 1, 2, 2), (0.10, 0.15)))
};
/// Head extra: a roar every 8 turns that frightens within 2 tiles. GUESS.
pub static WHITE_TIGER_ROAR: PartDef =
    extra("white tiger roar", 4, 1, &[Burst(2, 8, Inflict::new(Frightened, 40, 2))], 0.0);
/// Torso extra: coiled haunches, a leap of 4. GUESS.
pub static WHITE_TIGER_HAUNCHES: PartDef = extra("white tiger haunches", 5, 1, &[Leap(4, 4)], 0.5);

/// White tiger: bleeding claws, a roar, a long leap.
pub fn white_tiger(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WHITE_TIGER_HEAD,
        &WHITE_TIGER_TORSO,
        &four_legs(&WHITE_TIGER_LEG, Some(&WHITE_TIGER_CLAW)),
        &[(&WHITE_TIGER_ROAR, HEAD), (&WHITE_TIGER_HAUNCHES, TORSO)],
    )
}

// ---- Winged victory: tier 4, size 4, neutral, earth. A marble statue. ----

/// The broken neck, root of its body: it has no head to strike (hollow, see
/// `VICTORY_MARBLE`). GUESS.
pub static VICTORY_NECK: PartDef = head("victory broken neck", BARE_HEAD, 18, 2, 5.0, 10, None);
/// Draped marble: hits on it deal 3 less in all, 1 of it as an armored
/// part. No arms. GUESS.
pub static VICTORY_TORSO: PartDef = PartDef {
    armored: true,
    extra: &[TorsoArmour(2)],
    point_bonus: 1.5,
    ..of(Element::Earth, torso("victory marble torso", 26, 4, &[H, L, L, X, X], 25))
};
pub static VICTORY_LEG: PartDef = leg("victory marble leg", 9, 2, 18.0, 0.2);
/// A heavy stride. GUESS.
pub static VICTORY_FOOT: PartDef = foot("victory marble foot", 6, 2, blunt("stomp", 1, 4, 2), 0.10);
/// Torso extra: huge stone wings that buffet with every bump and knock the
/// target back. They lift even marble. GUESS.
pub static VICTORY_WINGS: PartDef =
    PartDef { attack: blunt("buffet", 4, 7, 2), ..extra("victory marble wings", 8, 2, &[Knockback(1), Flies(4)], 1.0) };
/// Torso extra: stone all through: no head, no blood, no poison. GUESS.
pub static VICTORY_MARBLE: PartDef = extra("victory marble heart", 5, 1, &[Hollow, PoisonProof, BleedProof], 0.5);

/// Winged victory: a headless, armless statue on two legs.
pub fn winged_victory(ids: &mut IdGen) -> Body {
    let leg = (&VICTORY_LEG, Some(&VICTORY_FOOT), Lower);
    assemble(ids, &VICTORY_NECK, &VICTORY_TORSO, &[leg, leg], &[(&VICTORY_WINGS, TORSO), (&VICTORY_MARBLE, TORSO)])
}
