//! Group C extras (roster batch 2): auras, on-hit statuses, bursts and
//! natural ranged attacks. Each belongs to one creature (fox tails come
//! three to a kitsune). The rules are in `game::status_fx`; the statuses
//! in `crate::status`. Every number is a GUESS.

use crate::body::{DamageType, ExtraEffect, NaturalRanged, PartDef};
use crate::creatures::parts::*;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use ExtraEffect::*;

/// Natural ranged attacks lose this much hit chance per tile past the
/// first. GUESS.
const SHOT_FALLOFF: f32 = 5.0;

/// A natural shot out to `max` tiles. `damage` (0, 0) carries only its
/// status.
#[allow(clippy::too_many_arguments)] // reads like the roster table
const fn shot(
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
        range: RangeDef { min: 1, max, falloff: SHOT_FALLOFF },
        charges,
        recharge,
        inflict,
    })
}

// ---- Bugs ----

/// Torso extra: giant butterfly. Big false eyes make attackers balk.
pub static EYESPOT_WINGS: PartDef = PartDef {
    size: 2,
    point_bonus: 0.5,
    ..extra("eyespot wings", 2, 1, &[Speed(10.0), Hesitate(20), Conspicuous(2), Flies(2)], 0.0)
};
/// Torso extra: giant bombardier beetle. A caustic spray, every 5 turns:
/// Wood (acid), element-only, and about a third of its hits leave the
/// struck part rotting (Chig 12: its Burning became Rotting, 1 for 3
/// turns, GUESS). It was the plain "spray gland"; the mutation-only
/// "bombardier gland" was the beetle's real trick, so the beetle has it
/// now and the mutation-only copy is gone (consistency audit, findings 3,
/// 42 and 45). GUESS.
pub static BOMBARDIER_GLAND: PartDef = PartDef {
    ranged: shot("spray", (2, 4), 2, DamageType::Elemental, 3, 1, 5, Some(Inflict::new(Rotting, 1, 3).with_chance(35))),
    point_bonus: 0.0,
    element: Some(Element::Wood),
    ..extra("bombardier gland", 2, 1, &[], 0.0)
};
/// Torso extra: giant cicada. A droning song that drags at enemies near it.
pub static TYMBAL: PartDef = extra("tymbal", 2, 1, &[Aura(3, Inflict::new(Slow, 10, 1)), Conspicuous(4)], 0.0);
/// Torso extra: giant firefly. Its glow dazzles anything near it.
pub static GLOW_LANTERN: PartDef = PartDef {
    point_bonus: 0.0,
    ..extra("glow lantern", 1, 1, &[Aura(2, Inflict::new(AccuracyDown, 2, 1)), Conspicuous(4)], 0.0)
};
/// Torso extra: giant moth. Scales come off on whatever strikes it.
pub static DUST_WINGS: PartDef = PartDef {
    size: 2,
    point_bonus: 0.5,
    ..extra("dust wings", 2, 1, &[Speed(10.0), OnStruck(Inflict::new(AccuracyDown, 1, 3)), Fragile(1), Flies(2)], 0.0)
};
/// Head extra: giant mosquito. Its bites no longer bleed: only Metal
/// sources inflict Bleed (elemental damage, Chig F5), so the spit is a
/// plain organ now; the mosquito keeps its sharp pierce.
pub static ANTICOAGULANT_SPIT: PartDef = PartDef { point_bonus: 0.0, ..extra("anticoagulant spit", 1, 1, &[], 0.0) };
/// Torso extra: giant spider. A web that clings, every 5 turns.
pub static SPINNERETS: PartDef = PartDef {
    ranged: shot("shoot", (0, 0), 1, DamageType::Blunt, 4, 1, 5, Some(Inflict::new(Slow, 50, 3))),
    point_bonus: 0.0,
    ..extra("spinnerets", 2, 1, &[], 0.0)
};

// ---- Mundane ----

/// Head extra: lion. Enemies next to it falter.
pub static MANE: PartDef = PartDef {
    point_bonus: 0.0,
    ..extra("mane", 3, 1, &[Aura(1, Inflict::new(AccuracyDown, 1, 1)), Aura(1, Inflict::new(Slow, 5, 1))], 0.0)
};
/// Head extra: lion. A roar that sends nearby foes back, every 10 turns.
/// (Was the mutation-only M11; the lion it came from now carries it.)
pub static ROARING_LARYNX: PartDef =
    extra("roaring larynx", 2, 1, &[Burst(3, 10, Inflict::new(Frightened, 30, 2))], 0.0);
/// Head extra: toad. Whatever bites it gets a mouthful of poison.
pub static PAROTOID_GLANDS: PartDef = extra("parotoid glands", 2, 1, &[OnBitten(Inflict::new(Poison, 1, 3))], 0.0);
/// Torso extra: skunk. A stinking spray, every 8 turns.
pub static SCENT_GLAND: PartDef = PartDef {
    ranged: shot("spray", (0, 0), 2, DamageType::Blunt, 2, 1, 8, Some(Inflict::new(AccuracyDown, 3, 5))),
    point_bonus: 0.0,
    ..extra("scent gland", 2, 1, &[Conspicuous(3)], 0.0)
};

// ---- Fantastic ----

/// Torso extra: pixie. A pinch of dust that sends you to sleep, every 8
/// turns.
pub static FAIRY_DUST: PartDef = PartDef {
    ranged: shot("sprinkle", (0, 0), 1, DamageType::Blunt, 3, 1, 8, Some(Inflict::new(Sleep, 0, 2))),
    point_bonus: 0.0,
    element: Some(Element::Wood),
    ..extra("fairy dust", 1, 1, &[OnUse(Inflict::new(Sleep, 0, 1).with_chance(20))], 0.0)
};
/// Head extra: cockatrice. A weak petrifying stare, every 3 turns. Earth
/// (turning to stone), element-only; it keeps its Stun.
pub static LESSER_GAZE: PartDef = PartDef {
    ranged: shot("glare", (0, 0), 1, DamageType::Elemental, 3, 1, 3, Some(Inflict::new(Stun, 0, 1).with_chance(25))),
    point_bonus: 0.0,
    element: Some(Element::Earth),
    ..extra("lesser gaze", 1, 1, &[], 0.0)
};
/// Head extra: harpy. A shriek that rattles and frightens enemies, every
/// 6 turns (the fear: consistency audit finding 45).
pub static SHRIEK: PartDef = PartDef {
    point_bonus: 0.0,
    ..extra(
        "shriek",
        1,
        1,
        &[Burst(3, 6, Inflict::new(AccuracyDown, 2, 3)), Burst(3, 6, Inflict::new(Frightened, 20, 2)), Conspicuous(4)],
        0.0,
    )
};
/// Head extra: mandrake. Its first wound sets it screaming. Wood (a
/// plant).
pub static ROOT_SCREAM: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("root scream", 2, 1, &[ScreamWhenHit(Inflict::new(Stun, 0, 1))], 0.0)
};
/// Head extra: drake. A gout of flame, every 4 turns; 35% to set the
/// target burning (1 a turn, 3 turns). The gout is element-only fire (it
/// was blunt: consistency audit findings 42 and 45).
pub static FIRE_GLAND: PartDef = PartDef {
    ranged: shot(
        "scorch",
        (3, 6),
        2,
        DamageType::Elemental,
        3,
        1,
        4,
        Some(Inflict::new(Burning, 1, 3).with_chance(35)),
    ),
    point_bonus: 0.0,
    element: Some(Element::Fire),
    ..extra("fire gland", 3, 1, &[OnUse(Inflict::new(Burning, 1, 2).with_chance(25))], 0.0)
};
/// Head extra: kitsune. Ghostly fire, every 4 turns; 25% to set the
/// target burning (1 a turn, 2 turns). Element-only fire (it was blunt:
/// consistency audit findings 42 and 45). Damage 2-4 to 1-4 in the 5-tile sim pass, and to
/// 1-3 once it could set things burning (tier re-sim). GUESS.
pub static FOX_FIRE: PartDef = PartDef {
    ranged: shot("burn", (1, 3), 1, DamageType::Elemental, 3, 1, 4, Some(Inflict::new(Burning, 1, 2).with_chance(25))),
    point_bonus: 0.0,
    element: Some(Element::Fire),
    ..extra("fox fire", 1, 1, &[Conspicuous(2)], 0.0)
};
/// Torso extra: kitsune (three of them). Stack: each one adds its own.
pub static FOX_TAIL: PartDef = PartDef { size: 2, ..extra("fox tail", 2, 1, &[Evasion(1.0), Speed(5.0)], 0.0) };
/// Torso extra: manticore. Three spikes to fling, regrown 10 turns after
/// the last.
pub static SPIKE_TAIL: PartDef = PartDef {
    ranged: shot("fling", (2, 4), 1, DamageType::Sharp, 4, 3, 10, None),
    size: 2,
    point_bonus: 0.0,
    ..extra("spike tail", 4, 1, &[], 0.0)
};
/// Torso extra: yeti. Cold fur freezes whatever strikes it (Water:
/// Freezing 1 for 3 turns, was Slow 10; GUESS).
pub static FROST_FUR: PartDef = PartDef {
    size: 2,
    point_bonus: 0.0,
    element: Some(Element::Water),
    ..extra("frost fur", 4, 1, &[OnStruck(Inflict::new(Freezing, 1, 3)), ElementBane(3)], 0.0)
};
