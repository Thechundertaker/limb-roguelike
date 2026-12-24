//! Celestials, tier 5: angel of death, azure dragon, demiurge, hatsadiling,
//! living orrery, locust king, minokawa, seraph, solar barque, throne and
//! zodiac. Big bodies bump with every limb, so limb damage stays low.
//! Every number is a GUESS, tuned in the bump sim to its tier's band.

use super::celestials_shared::*;
use crate::body::*;
use crate::creatures::effects_d1::SCORPION_TAIL;
use crate::creatures::mundane::ELEPHANT_TRUNK;
use crate::creatures::parts::*;
use crate::creatures::serpents_b3::SP3_GREAT_BELLY_SCALES;
use crate::element::Element;
use crate::game::Species;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

/// A head holding the body only, and with one or two extras.
const HEAD: &[Category] = &[S];
const HEAD_X: &[Category] = &[S, X];
const HEAD_XX: &[Category] = &[S, X, X];
/// Four limbs and two or three extras (the head slot is the neck).
const FOUR_LIMBS_XX: &[Category] = &[H, L, L, L, L, X, X];
const FOUR_LIMBS_XXX: &[Category] = &[H, L, L, L, L, X, X, X];
/// A bird's body: two legs and two extras.
const BIRD_XX: &[Category] = &[H, L, L, X, X];

/// A natural shot: verb, damage, damage type, reach, charges, turns to
/// recharge and the status it leaves.
const fn shot(
    verb: &'static str,
    damage: (i32, i32),
    kind: DamageType,
    max: i32,
    charges: u32,
    recharge: u32,
    inflict: Option<Inflict>,
) -> Option<NaturalRanged> {
    let range = RangeDef { min: 1, max, falloff: 5.0 };
    Some(NaturalRanged { verb, damage, size: 1, kind, range, charges, recharge, inflict })
}

// ---- Angel of death: tier 5, size 4, predator, metal. ----

pub static ANGEL_OF_DEATH_HEAD: PartDef =
    smart_head("angel of death head", HEAD, 20, 2, 5.0, 10, DRAGON_INTELLIGENCE, blunt("headbutt", 2, 4, 2));
pub static ANGEL_OF_DEATH_TORSO: PartDef = torso("angel of death torso", 43, 4, FOUR_LIMBS_XXX, 25);
/// A blade for a hand: ignores 1 armour and may leave a bleeding wound.
/// Metal, as every bleed is. GUESS.
pub static DEATH_BLADE_HAND: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[BoneCrusher(1), StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(40))],
    ..hand("death's blade", 6, 2, sharp("reap", 4, 7, 3), 0.10, 0)
};
/// Torso extra: one pair of its four wings, covered in eyes; one pair is
/// enough to fly. GUESS.
pub static EYED_WINGS: PartDef = extra("eye-covered wings", 5, 2, &[Speed(10.0), Vision(1), Flies(4)], 0.5);
/// Torso extra: the dread of it: enemies within 2 tiles may flee. GUESS.
pub static DEATH_DREAD: PartDef = extra("dread of death", 4, 1, &[Aura(2, Inflict::new(Frightened, 25, 1))], 0.5);

/// Angel of death: one blade hand, two pairs of eyed wings, its dread.
pub fn angel_of_death(ids: &mut IdGen) -> Body {
    let leg = (&ARCHANGEL_LEG, Some(&ARCHANGEL_FOOT), Lower);
    assemble(
        ids,
        &ANGEL_OF_DEATH_HEAD,
        &ANGEL_OF_DEATH_TORSO,
        &[(&ARCHANGEL_ARM, Some(&DEATH_BLADE_HAND), Upper), (&ARCHANGEL_ARM, Some(&ARCHANGEL_HAND), Upper), leg, leg],
        &[(&EYED_WINGS, 1), (&EYED_WINGS, 1), (&DEATH_DREAD, 1)],
    )
}

// ---- Azure dragon: tier 5, size 5, neutral, wood. ----

pub static AZURE_DRAGON_HEAD: PartDef = head("azure dragon head", HEAD_X, 20, 3, 5.0, 10, sharp("bite", 4, 7, 3));
/// Wood: spring and the east. GUESS.
pub static AZURE_DRAGON_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("azure dragon long torso", 51, 5, FOUR_LIMBS_XX, 25) };
pub static AZURE_DRAGON_LEG: PartDef = leg("azure dragon leg", 9, 3, 18.0, 0.4);
pub static AZURE_DRAGON_CLAW: PartDef = foot("azure dragon clawed foot", 5, 2, sharp("claw", 1, 3, 2), 0.10);
/// Head extra: storm breath, 3 tiles, rots the part it strikes. GUESS.
pub static STORM_BREATH: PartDef = PartDef {
    element: Some(Element::Wood),
    ranged: shot("breathe", (2, 4), DamageType::Elemental, 3, 2, 6, Some(Inflict::new(Rotting, 1, 3))),
    ..extra("storm breath", 5, 1, &[], 0.0)
};
/// Torso extra: it rides the clouds without wings. GUESS.
pub static CLOUD_MANE: PartDef = extra("cloud-riding mane", 7, 2, &[Speed(15.0), Evasion(1.0), Flies(5)], 0.5);
/// Torso extra: the sap of spring, +2 regeneration. GUESS.
pub static SPRING_HEART: PartDef = extra("spring heart", 5, 1, &[Regen(2)], 1.0);

/// Azure dragon: four clawed legs, storm breath, a cloud mane.
pub fn azure_dragon(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &AZURE_DRAGON_HEAD,
        &AZURE_DRAGON_TORSO,
        &four_legs(&AZURE_DRAGON_LEG, Some(&AZURE_DRAGON_CLAW)),
        &[(&STORM_BREATH, 0), (&CLOUD_MANE, 1), (&SPRING_HEART, 1)],
    )
}

// ---- Demiurge: tier 5, size 5, predator, fire, lightning. ----

/// Blind but for what is next to it: vision 2. Fire, though its bite is a
/// plain one. GUESS.
pub static DEMIURGE_HEAD: PartDef = PartDef {
    element: Some(Element::Fire),
    affinity_only: true,
    ..smart_head("demiurge lion head", HEAD_X, 28, 3, 6.0, 2, SMART_INTELLIGENCE, sharp("bite", 6, 9, 3))
};
pub static DEMIURGE_BODY: PartDef = torso("demiurge serpent body", 56, 5, &[H, S, X, X], 30);
pub static DEMIURGE_COIL: PartDef = torso("demiurge coil", 20, 4, &[S, X], 25);
/// Head extra: a bolt, 4 tiles; lightning numbs. GUESS.
pub static DEMIURGE_BOLT: PartDef = PartDef {
    element: Some(Element::Lightning),
    ranged: shot("bolt", (2, 5), DamageType::Elemental, 4, 2, 6, Some(Inflict::new(Numbed, 0, 3).with_chance(35))),
    ..extra("demiurge bolt", 5, 1, &[], 0.0)
};
/// Segment extra: coils that wrap round a foe and hold it, 2 a turn. GUESS.
pub static DEMIURGE_CLUTCH: PartDef =
    PartDef { attack: blunt("coil", 2, 4, 3), ..extra("demiurge clutch", 8, 3, &[Grab { damage: 2 }], 1.0) };

/// Demiurge: a lion's head on a serpent of eight coils that grab.
pub fn demiurge(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&DEMIURGE_HEAD, None, Lower), (&DEMIURGE_BODY, Some(0), Lower)];
    spec.extend((1..8).map(|on| (&DEMIURGE_COIL, Some(on), Lower)));
    spec.extend([
        (&DEMIURGE_BOLT, Some(0), Lower),
        (&SP3_GREAT_BELLY_SCALES, Some(1), Lower),
        (&DEMIURGE_CLUTCH, Some(8), Lower),
    ]);
    build(ids, &spec)
}

// ---- Hatsadiling: tier 5, size 5, neutral. ----

pub static HATSADILING_HEAD: PartDef = head("hatsadiling elephant head", HEAD_XX, 28, 3, 5.0, 8, None);
pub static HATSADILING_TORSO: PartDef = torso("hatsadiling feathered torso", 80, 5, &[H, L, L, X], 25);
pub static HATSADILING_LEG: PartDef = leg("hatsadiling leg", 10, 3, 16.0, 0.5);
pub static HATSADILING_TALON: PartDef = foot("hatsadiling talon", 6, 2, sharp("rake", 2, 4, 2), 0.15);
/// Head extra: tusks that gore, 3 harder after a run-up. GUESS.
pub static HATSADILING_TUSKS: PartDef =
    PartDef { attack: sharp("gore", 5, 9, 3), ..extra("hatsadiling tusks", 7, 2, &[Charge(3)], 1.0) };
/// Torso extra: wings that lift even a size 5 body. GUESS.
pub static HATSADILING_WINGS: PartDef =
    extra("hatsadiling wings", 8, 3, &[Speed(15.0), Evasion(1.0), RangedEvasion(-1.0), Flies(5)], 0.5);

/// Hatsadiling: an elephant's trunk and tusks on a giant bird.
pub fn hatsadiling(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &HATSADILING_HEAD,
        &HATSADILING_TORSO,
        &[(&HATSADILING_LEG, Some(&HATSADILING_TALON), Lower); 2],
        &[(&ELEPHANT_TRUNK, 0), (&HATSADILING_TUSKS, 0), (&HATSADILING_WINGS, 1)],
    )
}

// ---- Living orrery: tier 5, size 5, neutral, metal. ----

pub static ORRERY_SUN: PartDef = head("orrery sun-face", HEAD_X, 24, 3, 5.0, 8, None);
/// Metal: brass rings and gears. GUESS.
pub static ORRERY_FRAME: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("orrery brass frame", 54, 5, &[H, L, L, L, L, X], 25) };
pub static ORRERY_ARM: PartDef = limb("orrery arm", Upper, 9, 3, true, 1.0, (0.0, 11.0, 0.2));
/// A small planet on the end of an arm. GUESS.
pub static ORRERY_PLANET: PartDef = hand("orrery planet", 5, 2, blunt("swing", 2, 4, 2), 0.10, 0);
/// The biggest planet swings through every tile round it. GUESS.
pub static ORRERY_GIANT_PLANET: PartDef = PartDef {
    extra: &[Sweep],
    point_bonus: 1.0,
    ..hand("orrery giant planet", 9, 3, blunt("swing", 3, 6, 3), 0.10, 0)
};
/// Head extra: it calls stars down. GUESS.
pub static ORRERY_STAR_CHART: PartDef = extra("orrery star chart", 4, 1, &[Starfall], STARFALL_BONUS);
/// Torso extra: clockwork that drives a body with no legs, and no mind to
/// frighten. GUESS.
pub static ORRERY_CLOCKWORK: PartDef = extra("orrery clockwork", 6, 2, &[Hollow, Speed(40.0)], 2.0);

/// Living orrery: a sun with four planets on arms, one of them huge.
pub fn living_orrery(ids: &mut IdGen) -> Body {
    let small = (&ORRERY_ARM, Some(&ORRERY_PLANET), Upper);
    assemble(
        ids,
        &ORRERY_SUN,
        &ORRERY_FRAME,
        &[(&ORRERY_ARM, Some(&ORRERY_GIANT_PLANET), Upper), small, small, small],
        &[(&ORRERY_STAR_CHART, 0), (&ORRERY_CLOCKWORK, 1)],
    )
}

// ---- Locust king: tier 5, size 4, predator, fire. ----

pub static LOCUST_KING_HEAD: PartDef =
    smart_head("locust king head", HEAD_X, 13, 2, 5.0, 10, DRAGON_INTELLIGENCE, sharp("bite", 3, 6, 2));
/// Fire: he rose from the smoke of the pit. GUESS.
pub static LOCUST_KING_THORAX: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("locust king thorax", 29, 4, FOUR_LIMBS_XX, 25) };
pub static LOCUST_KING_ARM: PartDef = limb("locust king arm", Upper, 8, 2, true, 1.5, (0.0, 11.0, 0.2));
pub static LOCUST_KING_CLAW: PartDef = hand("locust king claw", 5, 2, sharp("claw", 1, 3, 2), 0.10, 2);
pub static LOCUST_KING_LEG: PartDef = leg("locust king leg", 9, 2, 22.0, 0.6);
pub static LOCUST_KING_FOOT: PartDef = foot("locust king spurred foot", 4, 2, sharp("scratch", 1, 2, 2), 0.10);
/// Head extra: a crown like gold over hard chitin, +1 armour. GUESS.
pub static LOCUST_CROWN: PartDef = extra("locust crown", 5, 1, &[Armour(1)], 1.0);
/// Torso extra: below half health three young locusts scatter from him.
/// GUESS.
pub static LOCUST_SWARM: PartDef =
    extra("locust swarm", 5, 1, &[Brood { pct: 50, torso: false, young: Species::YoungLocust }], 0.5);

/// Locust king: a crown, a scorpion's tail and a swarm.
pub fn locust_king(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &LOCUST_KING_HEAD,
        &LOCUST_KING_THORAX,
        &biped(&LOCUST_KING_ARM, Some(&LOCUST_KING_CLAW), &LOCUST_KING_LEG, Some(&LOCUST_KING_FOOT)),
        &[(&LOCUST_CROWN, 0), (&LOCUST_SWARM, 1), (&SCORPION_TAIL, 1)],
    )
}

// ---- Minokawa: tier 5, size 5, predator, metal. ----

pub static MINOKAWA_HEAD: PartDef = head("minokawa steel-beaked head", HEAD_X, 25, 3, 5.0, 12, sharp("peck", 6, 9, 3));
/// Metal: feathers like swords. GUESS.
pub static MINOKAWA_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("minokawa torso", 78, 5, BIRD_XX, 25) };
pub static MINOKAWA_LEG: PartDef = leg("minokawa leg", 10, 3, 16.0, 0.5);
pub static MINOKAWA_TALON: PartDef = foot("minokawa talon", 6, 2, sharp("rake", 2, 4, 2), 0.15);
/// Head extra: it swallowed the moon; now a size 1-3 creature, 3 a turn.
/// GUESS.
pub static MINOKAWA_GULLET: PartDef = extra("minokawa gullet", 8, 2, &[Swallow { damage: 3, max_size: 3 }], 1.5);
/// Torso extra: looses sword feathers, 4 tiles, that leave a bleeding
/// wound. GUESS.
pub static SWORD_FEATHERS: PartDef = PartDef {
    element: Some(Element::Metal),
    ranged: shot("shoot", (2, 4), DamageType::Sharp, 4, 2, 6, Some(Inflict::new(Bleed, 1, 3))),
    ..extra("sword feathers", 5, 1, &[], 0.0)
};
/// Torso extra: wings that lift even a size 5 body. GUESS.
pub static MINOKAWA_WINGS: PartDef =
    extra("minokawa bladed wings", 8, 3, &[Speed(15.0), Evasion(1.0), RangedEvasion(-1.0), Flies(5)], 0.5);

/// Minokawa: a gullet in the beak, sword feathers, bladed wings.
pub fn minokawa(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &MINOKAWA_HEAD,
        &MINOKAWA_TORSO,
        &[(&MINOKAWA_LEG, Some(&MINOKAWA_TALON), Lower); 2],
        &[(&MINOKAWA_GULLET, 0), (&SWORD_FEATHERS, 1), (&MINOKAWA_WINGS, 1)],
    )
}

// ---- Seraph: tier 5, size 3, neutral, fire. ----

pub static SERAPH_HEAD: PartDef =
    smart_head("seraph head", &[S, X, X, X], 12, 2, 5.0, 10, DRAGON_INTELLIGENCE, blunt("headbutt", 2, 4, 2));
/// Fire: it burns and is not consumed. GUESS.
pub static SERAPH_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("seraph burning torso", 23, 3, FOUR_LIMBS_XXX, 25) };
/// A touch that may set burning. GUESS.
pub static SERAPH_HAND: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 3).with_chance(40))],
    ..hand("seraph burning hand", 4, 2, blunt("touch", 2, 4, 2), 0.10, 2)
};
/// Torso extra: the pair of wings it flies with. GUESS.
pub static SERAPH_WINGS: PartDef = extra("seraph wings", 5, 2, &[Speed(15.0), Evasion(1.0), Flies(3)], 0.5);
/// Head extra: the pair that covers its face, 1 less from hits on the
/// head. GUESS.
pub static FACE_WINGS: PartDef = extra("face-shielding wings", 5, 1, &[Protection(1)], 0.0);
/// Torso extra: the pair that covers its feet and wards off blows. GUESS.
pub static FEET_WINGS: PartDef = extra("feet-shielding wings", 5, 1, &[Evasion(2.0)], 0.0);
/// Torso extra: a coal from the altar: fire heals it, and striking it may
/// set the attacker burning. GUESS.
pub static SERAPH_COAL: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra("altar coal", 4, 1, &[ElementFed, OnStruck(Inflict::new(Burning, 1, 2).with_chance(40))], 0.5)
};

/// Seraph: three pairs of wings, a halo and a voice, burning hands.
pub fn seraph(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SERAPH_HEAD,
        &SERAPH_TORSO,
        &biped(&ANGEL_ARM, Some(&SERAPH_HAND), &ANGEL_LEG, Some(&ANGEL_FOOT)),
        &[(&HALO, 0), (&SINGING_THROAT, 0), (&FACE_WINGS, 0), (&SERAPH_WINGS, 1), (&FEET_WINGS, 1), (&SERAPH_COAL, 1)],
    )
}

// ---- Solar barque: tier 5, size 5, neutral, fire. ----

/// The carved prow: it rams. GUESS.
pub static BARQUE_PROW: PartDef = head("barque prow", HEAD_X, 21, 3, 5.0, 8, blunt("ram", 4, 7, 3));
/// A heavy hull: hits on it deal 2 less. GUESS.
pub static BARQUE_HULL: PartDef = PartDef {
    extra: &[TorsoArmour(2)],
    point_bonus: 2.0,
    ..torso("barque hull", 39, 5, &[H, L, L, L, L, L, L, X], 25)
};
/// Six oars for legs. GUESS.
pub static BARQUE_OAR: PartDef = leg("barque oar", 6, 3, 11.0, 0.1);
pub static BARQUE_OAR_BLADE: PartDef = foot("barque oar blade", 4, 2, blunt("sweep", 1, 2, 2), 0.10);
/// Torso extra: the sun it carries, enemies within 2 tiles burn. GUESS.
pub static SUN_DISC: PartDef = PartDef {
    element: Some(Element::Fire),
    size: 2,
    ..extra("sun disc", 7, 2, &[Aura(2, Inflict::new(Burning, 1, 1))], 0.5)
};
/// Head extra: the ferryman's lamp mends its friends. GUESS.
pub static BARQUE_LAMP: PartDef = extra("barque mending lamp", 4, 1, &[Mending], MENDING_BONUS);

/// Solar barque: a prow and hull on six oars, carrying the sun.
pub fn solar_barque(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BARQUE_PROW,
        &BARQUE_HULL,
        &[(&BARQUE_OAR, Some(&BARQUE_OAR_BLADE), Lower); 6],
        &[(&BARQUE_LAMP, 0), (&SUN_DISC, 1)],
    )
}

// ---- Throne: tier 5, size 5, neutral, fire. ----

pub static THRONE_CREST: PartDef = head("throne crest", HEAD, 13, 3, 5.0, 10, blunt("ram", 3, 5, 3));
/// A seat of fire: hits on it deal 2 less. GUESS.
pub static THRONE_SEAT: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[TorsoArmour(2)],
    point_bonus: 2.0,
    ..torso("throne seat", 32, 5, FOUR_LIMBS_XXX, 25)
};
/// A wheel is a leg with its rim for a foot, so it can be grafted. GUESS.
pub static THRONE_WHEEL: PartDef = leg("throne wheel", 9, 3, 24.0, 0.2);
/// A burning rim that may set burning. GUESS.
pub static THRONE_RIM: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(25))],
    ..foot("throne burning rim", 5, 2, blunt("crush", 1, 3, 2), 0.10)
};
/// Torso extra: nobody sits there: no head to need, no mind to frighten.
/// GUESS.
pub static EMPTY_SEAT: PartDef = extra("empty seat", 5, 1, &[Hollow], 1.0);
/// Torso extra: its weight, 5 more damage on a charge. GUESS.
pub static THRONE_WEIGHT: PartDef = extra("throne weight", 6, 2, &[Charge(5)], 1.0);
/// Torso extra: eyes that see each wrong repaid. GUESS.
pub static JUDGING_EYES: PartDef = extra("judging eyes", 5, 1, &[EyeForAnEye], EYE_FOR_AN_EYE_BONUS);

/// Throne: a seat of fire on four burning wheels.
pub fn throne(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &THRONE_CREST,
        &THRONE_SEAT,
        &four_legs(&THRONE_WHEEL, Some(&THRONE_RIM)),
        &[(&EMPTY_SEAT, 1), (&THRONE_WEIGHT, 1), (&JUDGING_EYES, 1)],
    )
}

// ---- Zodiac: tier 5, size 5, predator. ----

/// Leo. GUESS.
pub static ZODIAC_LION_HEAD: PartDef = head("zodiac lion head", HEAD, 14, 3, 5.0, 10, sharp("bite", 3, 5, 3));
/// Taurus, wearing the horns of Aries. GUESS.
pub static ZODIAC_BULL_HEAD: PartDef = head("zodiac bull head", &[X], 14, 3, 5.0, 8, blunt("headbutt", 2, 4, 3));
/// Two heads, two arms, two legs, three extras.
pub static ZODIAC_TORSO: PartDef = torso("zodiac starry torso", 41, 5, &[H, H, L, L, L, L, X, X, X], 25);
pub static ZODIAC_ARM: PartDef = limb("zodiac crab arm", Upper, 9, 3, true, 1.0, (0.0, 11.0, 0.2));
/// Cancer: a claw that holds what it pinches, 1 a turn. GUESS.
pub static ZODIAC_CLAW: PartDef = PartDef {
    extra: &[Grab { damage: 1 }],
    point_bonus: 0.5,
    ..hand("zodiac crab claw", 6, 2, sharp("pinch", 2, 3, 2), 0.10, 1)
};
pub static ZODIAC_LEG: PartDef = leg("zodiac leg", 10, 3, 20.0, 0.4);
pub static ZODIAC_HOOF: PartDef = foot("zodiac hoof", 5, 2, blunt("kick", 1, 3, 2), 0.15);
/// Head extra: the ram's horns, 3 harder after a run-up. GUESS.
pub static ZODIAC_HORNS: PartDef =
    PartDef { attack: blunt("butt", 1, 3, 2), ..extra("zodiac ram horns", 6, 2, &[Charge(3)], 1.0) };
/// Torso extra: Sagittarius draws his bow, 5 tiles. GUESS.
pub static ZODIAC_BOW: PartDef = PartDef {
    ranged: shot("shoot", (2, 5), DamageType::Sharp, 5, 1, 4, None),
    ..extra("zodiac archer arms", 6, 2, &[], 0.0)
};
/// Torso extra: Pisces: the tail swims and steadies it. GUESS.
pub static ZODIAC_FISH_TAIL: PartDef = extra("zodiac fish tail", 6, 2, &[Swims, Evasion(1.0)], 0.0);

/// Zodiac: lion and bull heads, crab claws, archer's arms, a scorpion's
/// tail and a fish's.
pub fn zodiac(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &ZODIAC_LION_HEAD,
        &ZODIAC_TORSO,
        &[&ZODIAC_BULL_HEAD],
        &biped(&ZODIAC_ARM, Some(&ZODIAC_CLAW), &ZODIAC_LEG, Some(&ZODIAC_HOOF)),
        &[(&ZODIAC_HORNS, 2), (&ZODIAC_BOW, 1), (&SCORPION_TAIL, 1), (&ZODIAC_FISH_TAIL, 1)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_have_the_size_mind_and_flight_of_their_design() {
        // Size class, intelligence tier, and whether it flies at that size.
        for (s, size, mind, flies) in [
            (Species::AngelOfDeath, 4, 3, true),
            (Species::AzureDragon, 5, 1, true),
            (Species::Demiurge, 5, 2, false),
            (Species::Hatsadiling, 5, 1, true),
            (Species::LivingOrrery, 5, 1, false),
            (Species::LocustKing, 4, 3, false),
            (Species::Minokawa, 5, 1, true),
            (Species::Seraph, 3, 3, true),
            (Species::SolarBarque, 5, 1, false),
            (Species::Throne, 5, 1, false),
            (Species::Zodiac, 5, 1, false),
        ] {
            let b = s.body(&mut IdGen::default());
            assert_eq!((b.size_class(), b.intelligence_tier()), (size, mind), "{}", s.name());
            let lift = b.active_extras().filter_map(|e| if let Flies(n) = e { Some(n) } else { None }).max();
            assert_eq!(lift.is_some_and(|n| n >= size), flies, "{}", s.name());
        }
    }
}
