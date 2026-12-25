//! Creature batch 3, undead (handoff/notes/batch3/doc-snapshot.txt: the
//! revenant and poltergeist of the first 13, the eight held undead and
//! "Undead: 54 more"): 64 species, so the Undead group ends at 70. Bodies
//! are head-rooted like the animals: index 0 is the root head, index 1
//! the torso hanging from it (a floating skull is a head alone).
//!
//! The category's own rules, Incorporeal, Raise dead and Limb thief, sit
//! on the extras here; their game side is src/game/undead_rules.rs. The
//! shared batch 3 rules (Rise again, Telekinesis, Element-fed, Hollow) are
//! data only here. "Bloodless" is the skeleton's `BLOODLESS_BONES` (or the
//! ghosts' `ECTOPLASM`, the same two immunities). Element-less risers carry
//! a `GRAVE_BANE`: Metal affinity plus an Element-bane, so the affinity
//! chart makes them weak to fire and Rise again's cancel follows it.
//!
//! Every number is a GUESS, tuned in the bump sim (`sim_only`) to the
//! power tiers.

use crate::body::RAT_LEG;
use crate::body::*;
use crate::creatures::fantastic_b2::HUNGRY_STITCHES;
use crate::creatures::mundane::{BEAR_LEG, BEAR_PAW, BOAR_HOOF, BOAR_LEG, ELEPHANT_FOOT, ELEPHANT_LEG};
use crate::creatures::parts::*;
use crate::creatures::serpents_d2::SNAKE_BODY;
use crate::creatures::undead_b1::{GHOUL_ARM, GHOUL_CLAW, GHOUL_LEG};
use crate::creatures::undead_b2::{
    BLOODLESS_BONES, KNITTING_MARROW, SKELETON_ARM, SKELETON_FOOT, SKELETON_HAND, SKELETON_LEG, ZOMBIE_LEG,
};
use crate::creatures::{CROW_LEG, CROW_TALON};
use crate::element::Element;
use crate::game::Species;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// Natural shots lose this much hit chance per tile past the first.
const UD3_FALLOFF: f32 = 5.0;

/// A natural shot out to `max` tiles: `charges` shots, one back every
/// `recharge` turns.
#[allow(clippy::too_many_arguments)]
const fn undead_shot(
    verb: &'static str,
    damage: (i32, i32),
    size: i32,
    kind: DamageType,
    max: i32,
    charges: u32,
    recharge: u32,
    inflict: Option<Inflict>,
) -> NaturalRanged {
    NaturalRanged {
        verb,
        damage,
        size,
        kind,
        range: RangeDef { min: 1, max, falloff: UD3_FALLOFF },
        charges,
        recharge,
        inflict,
    }
}

/// An extra that is a shot (plus any effects of its own).
const fn undead_shooter(
    name: &'static str,
    max_hp: i32,
    ranged: NaturalRanged,
    effects: &'static [ExtraEffect],
    point_bonus: f32,
) -> PartDef {
    PartDef {
        name,
        category: Category::Extra,
        max_hp,
        size: 1,
        ranged: Some(ranged),
        extra: effects,
        point_bonus,
        ..BLANK
    }
}

/// A lone head with its extras (a floating skull).
fn lone_head(ids: &mut IdGen, root: &'static PartDef, extras: &[&'static PartDef]) -> Body {
    let mut spec = vec![(root, None, Lower)];
    spec.extend(extras.iter().map(|d| (*d, Some(0), Lower)));
    build(ids, &spec)
}

/// Two arms with hands, no legs (it floats).
fn pair_of_arms(arm: &'static PartDef, hand: &'static PartDef) -> [LimbSpec; 2] {
    [(arm, Some(hand), Upper), (arm, Some(hand), Upper)]
}

// Slot lists.
const UD3_H: &[Category] = &[S];
const UD3_HX: &[Category] = &[S, X];
const UD3_HXX: &[Category] = &[S, X, X];
const UD3_LONE_XX: &[Category] = &[X, X];
const UD3_LONE_XXX: &[Category] = &[X, X, X];
const UD3_FOUR_X2: &[Category] = &[H, L, L, L, L, X, X];
const UD3_FOUR_X3: &[Category] = &[H, L, L, L, L, X, X, X];
const UD3_FOUR_X4: &[Category] = &[H, L, L, L, L, X, X, X, X];
const UD3_TWO_X2: &[Category] = &[H, L, L, X, X];
const UD3_TWO_X3: &[Category] = &[H, L, L, X, X, X];
const UD3_TWO_X4: &[Category] = &[H, L, L, X, X, X, X];
/// A limb thief's torso: two open limb slots and one open extra slot for
/// what it steals.
const THIEF_SLOTS: &[Category] = &[H, L, L, L, L, L, L, X, X, X, X];

// ---- Shared undead extras ----

/// Ghosts' bloodlessness: the skeleton's two immunities on a body of mist.
pub static ECTOPLASM: PartDef = extra("ectoplasm", 2, 1, &[PoisonProof, BleedProof], 0.5);
/// Bloodless and brittle: the two immunities, and hits on it deal 1 more.
pub static DRY_HUSK: PartDef = extra("dry husk", 2, 1, &[PoisonProof, BleedProof, Fragile(1)], 0.5);
/// New rule (Incorporeal): plain hits pass through half the time. GUESS
/// bonus: it nearly doubles its HP against plain blows.
pub static GHOSTLY_FORM: PartDef = extra("ghostly form", 2, 1, &[Incorporeal], 1.5);
/// Element-less risers (and the vampire, the strigoi): Metal affinity 2
/// plus an Element-bane 3, so the chart's fire is what keeps them down
/// (Metal 2 outweighs a Wood rot part). Size 2 so a rotting bite's Wood 1
/// does not cancel it. GUESS.
pub static GRAVE_BANE: PartDef = PartDef {
    element: Some(Element::Metal),
    affinity_only: true,
    ..extra("grave-dust bane", 2, 2, &[ElementBane(3)], 0.0)
};
/// Rise again once (shared rule, data only).
pub static UNQUIET_HEART: PartDef = extra("unquiet heart", 2, 1, &[RiseAgain(1)], 1.5);
/// Wood rot in the jaws: sharp bites may rot the part they hit.
pub static ROTTING_JAWS: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("rotting jaws", 1, 1, &[BiteInflict(Inflict::new(Rotting, 1, 3).with_chance(40))], 0.0)
};
/// Shared poison-proof blood of the vampires that still bleed.
pub static COLD_BLOOD: PartDef = extra("cold blood", 2, 1, &[PoisonProof], 0.5);
/// New rule (Raise dead): every 10 turns a corpse nearby stands up.
pub static GRAVE_CALL: PartDef = extra("grave call", 3, 1, &[RaiseDead], 1.5);
/// Telekinesis (shared rule, data only) for ghosts other than the
/// poltergeist.
pub static RESTLESS_WILL: PartDef = extra("restless will", 2, 1, &[Telekinesis(4)], 1.0);
/// Legless ghosts drift. GUESS: +30 speed.
pub static SPECTRAL_DRIFT: PartDef = extra("spectral drift", 2, 1, &[Speed(30.0), Evasion(1.0)], 0.5);

// ---- Shared limbs ----

/// Gaunt limbs of the tier 1 humanoid dead (gaki, shade, tiyanak).
pub static GAUNT_ARM: PartDef = limb("gaunt arm", Upper, 2, 1, true, 1.0, (0.0, 8.0, 0.3));
pub static GAUNT_HAND: PartDef = hand("gaunt clawed hand", 2, 1, sharp("claw", 1, 2, 1), 0.05, 1);
pub static GAUNT_LEG: PartDef = leg("gaunt leg", 2, 1, 16.0, 0.6);
pub static GAUNT_FOOT: PartDef = foot("gaunt foot", 1, 1, blunt("kick", 1, 1, 1), 0.05);
/// Limbs of the tier 2 and 3 humanoid dead.
pub static GRAVE_ARM: PartDef = limb("grave-cold arm", Upper, 5, 2, true, 1.5, (0.0, 10.0, 0.5));
pub static GRAVE_LEG: PartDef = limb("grave-cold leg", Lower, 5, 2, true, 1.0, (0.5, 20.0, 1.0));
pub static GRAVE_FOOT: PartDef = foot("grave-cold foot", 3, 1, blunt("kick", 1, 2, 1), 0.10);
/// Arms of the ghosts from tier 3 up.
pub static SPECTRAL_ARM: PartDef = limb("spectral arm", Upper, 5, 2, true, 1.5, (0.0, 10.0, 0.5));
/// Limbs of the tier 4 and 5 humanoid dead.
pub static DREAD_ARM: PartDef = limb("dread arm", Upper, 5, 2, true, 2.0, (0.0, 12.0, 0.5));
pub static DREAD_LEG: PartDef = limb("dread leg", Lower, 5, 2, true, 1.0, (0.5, 24.0, 1.0));
pub static DREAD_FOOT: PartDef = foot("dread foot", 2, 1, blunt("kick", 1, 2, 1), 0.15);

// ======================= First 13 and held undead =======================

// ---- Revenant: tier 3, size 3. Gets up once, holds a weapon. ----

pub static REVENANT_HEAD: PartDef = head("revenant head", UD3_H, 10, 2, 5.0, 9, sharp("bite", 2, 4, 1));
pub static REVENANT_TORSO: PartDef = torso("revenant torso", 28, 3, UD3_FOUR_X3, 20);
/// Rise again once, 5 turns after death, unless an element it is weak to
/// (fire, by its grave-dust bane) struck the killing blow.
pub static REVENANT_HEART: PartDef = extra("revenant heart", 2, 1, &[RiseAgain(1)], 1.5);

pub fn revenant(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &REVENANT_HEAD,
        &REVENANT_TORSO,
        &biped(&GHOUL_ARM, Some(&GHOUL_CLAW), &GHOUL_LEG, None),
        &[(&REVENANT_HEART, 1), (&GRAVE_BANE, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Poltergeist: tier 2, size 1. Throws what lies about. ----

/// No body: a knot of cold air that raps.
pub static POLTERGEIST_PRESENCE: PartDef =
    head("poltergeist presence", UD3_LONE_XXX, 14, 1, 5.0, 10, blunt("rap", 3, 5, 1));
/// Telekinesis (shared rule): flings a loose item or part within 4 tiles,
/// and hurls what lies about in a fight (fling 3-5; 0.5 of the bonus pays
/// for it). GUESS.
pub static POLTERGEIST_CORE: PartDef =
    PartDef { attack: blunt("fling", 3, 5, 1), ..extra("poltergeist core", 2, 1, &[Telekinesis(4)], 1.5) };
/// Hard to pin down. GUESS: +5 evasion, +50 speed (was +20; a lone head
/// with +20 lost 0.2% of fights, re-sim after the shared rules).
pub static POLTERGEIST_FLITTING: PartDef = extra("poltergeist wisp", 2, 1, &[Evasion(5.0), Speed(50.0)], 2.0);

/// A ghost: incorporeal (the shared `GHOSTLY_FORM`, in place of its
/// ectoplasm).
pub fn poltergeist(ids: &mut IdGen) -> Body {
    lone_head(ids, &POLTERGEIST_PRESENCE, &[&POLTERGEIST_CORE, &POLTERGEIST_FLITTING, &GHOSTLY_FORM])
}

// ---- Crawling hand: tier 1, size 1. A hand on its own. ----

/// The stump of the wrist (no eyes to speak of).
pub static CRAWLING_HAND_WRIST: PartDef = head("crawling hand wrist", UD3_HX, 2, 1, 4.0, 5, None);
/// Torso: the palm, walking on two fingers, the thumb reaching out.
pub static CRAWLING_HAND_PALM: PartDef = torso("crawling hand palm", 4, 1, &[H, L, L, L], 15);
pub static CRAWLING_FINGER: PartDef = bare_leg("crawling hand finger", 1, 1, 12.0, 0.6);
pub static CRAWLING_THUMB: PartDef = limb("crawling hand thumb", Upper, 1, 1, true, 1.0, (0.0, 8.0, 0.2));
/// The grabbing hand it leaves behind: a real hand, graftable.
pub static CRAWLING_CLUTCH: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..hand("crawling clutching hand", 2, 1, sharp("claw", 1, 2, 1), 0.05, 1)
};

pub fn crawling_hand(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CRAWLING_HAND_WRIST,
        &CRAWLING_HAND_PALM,
        &[
            (&CRAWLING_FINGER, None, Lower),
            (&CRAWLING_FINGER, None, Lower),
            (&CRAWLING_THUMB, Some(&CRAWLING_CLUTCH), Upper),
        ],
        &[(&BLOODLESS_BONES, 0)],
    )
}

// ---- Skeletal hound: tier 2, size 2. A dog of knitting bones. ----

pub static SKELETAL_HOUND_SKULL: PartDef = head("skeletal hound skull", UD3_H, 8, 1, 5.0, 10, sharp("bite", 2, 3, 1));
pub static SKELETAL_HOUND_RIBS: PartDef = torso("skeletal hound ribcage", 14, 2, UD3_FOUR_X2, 20);
pub static SKELETAL_HOUND_LEG: PartDef = leg("skeletal hound leg", 3, 1, 24.0, 1.2);
pub static SKELETAL_HOUND_PAW: PartDef = foot("skeletal hound paw", 2, 1, sharp("scratch", 1, 2, 1), 0.10);

pub fn skeletal_hound(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SKELETAL_HOUND_SKULL,
        &SKELETAL_HOUND_RIBS,
        &four_legs(&SKELETAL_HOUND_LEG, Some(&SKELETAL_HOUND_PAW)),
        &[(&KNITTING_MARROW, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Banshee: tier 3, size 2, Metal. Wails when hit. ----

pub static BANSHEE_HEAD: PartDef = head("banshee keening head", UD3_H, 12, 1, 5.0, 10, sharp("bite", 2, 3, 1));
/// Metal: the keen of a bell. GUESS.
pub static BANSHEE_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("banshee shrouded torso", 28, 2, UD3_TWO_X4, 20) };
pub static BANSHEE_HAND: PartDef = hand("banshee clawed hand", 3, 1, sharp("claw", 3, 5, 1), 0.10, 1);
/// Wails when first hit: adjacent enemies may flee. GUESS.
pub static BANSHEE_WAIL: PartDef = extra("banshee wail", 2, 1, &[ScreamWhenHit(Inflict::new(Frightened, 40, 3))], 0.0);

pub fn banshee(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BANSHEE_HEAD,
        &BANSHEE_TORSO,
        &pair_of_arms(&SPECTRAL_ARM, &BANSHEE_HAND),
        &[(&BANSHEE_WAIL, 1), (&GHOSTLY_FORM, 1), (&SPECTRAL_DRIFT, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Mummy: tier 3, size 3, Earth. A rotting touch. ----

pub static MUMMY_HEAD: PartDef = head("mummy wrapped head", UD3_HX, 10, 2, 5.0, 8, sharp("bite", 2, 3, 1));
/// Earth: dried in desert sand. GUESS.
pub static MUMMY_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("mummy wrapped torso", 32, 3, UD3_FOUR_X3, 25) };
pub static MUMMY_HAND: PartDef = hand("mummy wrapped hand", 4, 2, blunt("pound", 3, 5, 2), 0.10, 2);
/// Head extra: the curse of rot (Wood: Rotting is Wood's status) on its
/// bite, and
/// an Element-bane: by the chart it is the element that beats Earth
/// (Wood) that shuts it down. GUESS.
pub static MUMMY_CURSE: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("mummy curse", 2, 1, &[StrikeInflict(Inflict::new(Rotting, 1, 3).with_chance(40)), ElementBane(3)], 0.0)
};

pub fn mummy(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &MUMMY_HEAD,
        &MUMMY_TORSO,
        &biped(&GRAVE_ARM, Some(&MUMMY_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&MUMMY_CURSE, 0), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Wraith: tier 4, size 3, Water. A draining touch. ----

pub static WRAITH_HEAD: PartDef = head("wraith hooded head", UD3_H, 12, 2, 5.0, 10, sharp("bite", 2, 4, 1));
/// Water: the cold of the grave. GUESS.
pub static WRAITH_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("wraith shadowy torso", 46, 3, UD3_TWO_X4, 25) };
/// Its touch drains: each sharp hit heals it, and half leave the target
/// weakened. GUESS.
pub static WRAITH_HAND: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Weakened, 1, 3).with_chance(50))],
    point_bonus: 0.5,
    ..hand("wraith draining hand", 5, 2, sharp("claw", 4, 6, 2), 0.10, 1)
};
pub static WRAITH_HUNGER: PartDef = extra("wraith maw", 3, 1, &[Lifesteal(2)], 0.5);

pub fn wraith(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WRAITH_HEAD,
        &WRAITH_TORSO,
        &pair_of_arms(&DREAD_ARM, &WRAITH_HAND),
        &[(&WRAITH_HUNGER, 1), (&GHOSTLY_FORM, 1), (&SPECTRAL_DRIFT, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Vampire: tier 4, size 3. Drinks blood, heals, fears fire. ----

pub static VAMPIRE_HEAD: PartDef = head("vampire head", UD3_HX, 12, 2, 5.0, 11, sharp("bite", 3, 5, 1));
pub static VAMPIRE_TORSO: PartDef = torso("vampire torso", 26, 3, UD3_FOUR_X3, 20);
pub static VAMPIRE_HAND: PartDef = hand("vampire clawed hand", 4, 1, sharp("claw", 2, 3, 1), 0.10, 2);
/// Head extra: each sharp hit heals 1. GUESS.
pub static VAMPIRE_FANGS: PartDef = extra("vampire fangs", 2, 1, &[Lifesteal(1)], 0.5);
/// Heals 1 every 3 turns. GUESS.
pub static VAMPIRE_UNDEATH: PartDef = extra("vampire undeath", 3, 1, &[RegenEvery(1, 3)], 0.5);

pub fn vampire(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &VAMPIRE_HEAD,
        &VAMPIRE_TORSO,
        &biped(&DREAD_ARM, Some(&VAMPIRE_HAND), &DREAD_LEG, Some(&DREAD_FOOT)),
        &[(&VAMPIRE_FANGS, 0), (&VAMPIRE_UNDEATH, 1), (&GRAVE_BANE, 1), (&COLD_BLOOD, 1)],
    )
}

// ---- Draugr: tier 4, size 4, Water. An armoured corpse whose blows freeze. ----

pub static DRAUGR_HEAD: PartDef = head("draugr helmed head", UD3_H, 14, 2, 5.0, 9, sharp("bite", 2, 4, 2));
/// Water: drowned and frozen. Armoured. GUESS.
pub static DRAUGR_TORSO: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    point_bonus: 0.5,
    ..torso("draugr armoured torso", 40, 4, UD3_FOUR_X2, 25)
};
pub static DRAUGR_ARM: PartDef = limb("draugr arm", Upper, 9, 2, true, 1.5, (0.0, 12.0, 0.5));
/// Water: its blows may freeze. GUESS.
pub static DRAUGR_HAND: PartDef = PartDef {
    element: Some(Element::Water),
    extra: &[StrikeInflict(Inflict::new(Freezing, 1, 3).with_chance(40))],
    point_bonus: 0.5,
    ..hand("draugr frost hand", 5, 2, blunt("pound", 2, 4, 2), 0.10, 2)
};
pub static DRAUGR_LEG: PartDef = limb("draugr leg", Lower, 9, 2, true, 1.0, (0.0, 18.0, 0.5));

pub fn draugr(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &DRAUGR_HEAD,
        &DRAUGR_TORSO,
        &biped(&DRAUGR_ARM, Some(&DRAUGR_HAND), &DRAUGR_LEG, Some(&DREAD_FOOT)),
        &[(&BLOODLESS_BONES, 1), (&KNITTING_MARROW, 1)],
    )
}

// ---- Dracolich: tier 5, size 5, Water. A bone dragon with frost breath. ----

pub static DRACOLICH_SKULL: PartDef = head("dracolich skull", UD3_HX, 26, 3, 5.0, 10, sharp("bite", 4, 7, 3));
pub static DRACOLICH_RIBS: PartDef = torso("dracolich ribcage", 50, 5, UD3_FOUR_X3, 30);
pub static DRACOLICH_LEG: PartDef = limb("dracolich leg", Lower, 10, 3, true, 1.0, (0.0, 20.0, 0.5));
pub static DRACOLICH_CLAW: PartDef = foot("dracolich claw", 5, 2, sharp("claw", 1, 2, 2), 0.10);
/// Bare-boned wings: a leather wing's flight. GUESS.
pub static DRACOLICH_WINGS: PartDef = extra("dracolich bone wings", 6, 3, &[Speed(10.0), Evasion(2.0), Flies(5)], 0.5);
/// Head extra: frost breath, element-only Water, 4 tiles, may freeze.
/// GUESS.
pub static DRACOLICH_BREATH: PartDef = PartDef {
    element: Some(Element::Water),
    ..undead_shooter(
        "dracolich frost breath",
        4,
        undead_shot(
            "breathe",
            (2, 5),
            3,
            DamageType::Elemental,
            4,
            1,
            6,
            Some(Inflict::new(Freezing, 2, 3).with_chance(40)),
        ),
        &[],
        0.0,
    )
};

pub fn dracolich(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &DRACOLICH_SKULL,
        &DRACOLICH_RIBS,
        &four_legs(&DRACOLICH_LEG, Some(&DRACOLICH_CLAW)),
        &[(&DRACOLICH_BREATH, 0), (&DRACOLICH_WINGS, 1), (&KNITTING_MARROW, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ============================ Tier 1 ============================

// ---- Bone crow: tier 1, size 1. ----

pub static BONE_CROW_SKULL: PartDef = head("bone crow skull", UD3_HX, 2, 1, 5.0, 10, sharp("peck", 1, 2, 1));
pub static BONE_CROW_RIBS: PartDef = torso("bone crow ribcage", 3, 1, UD3_TWO_X2, 10);
/// Head extra: its pecks go for the eyes. GUESS.
pub static BONE_CROW_BEAK: PartDef =
    extra("bone crow beak", 1, 1, &[BiteInflict(Inflict::new(AccuracyDown, 2, 3).with_chance(40))], 0.0);
/// Bare bones that still fly (a small wing's flight).
pub static BONE_CROW_WINGS: PartDef =
    extra("bone crow wings", 2, 1, &[Speed(15.0), Evasion(1.0), RangedEvasion(-1.0), Flies(2)], 0.5);

pub fn bone_crow(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BONE_CROW_SKULL,
        &BONE_CROW_RIBS,
        &[(&CROW_LEG, Some(&CROW_TALON), Lower), (&CROW_LEG, Some(&CROW_TALON), Lower)],
        &[(&BONE_CROW_BEAK, 0), (&BONE_CROW_WINGS, 1), (&DRY_HUSK, 1)],
    )
}

// ---- Chattering skull: tier 1, size 1. A head alone. ----

pub static CHATTERING_SKULL: PartDef = head("chattering skull", UD3_LONE_XX, 5, 1, 4.0, 8, sharp("bite", 1, 2, 1));
/// Its chatter frightens whatever first hits it. GUESS.
pub static CHATTERING_JAW: PartDef =
    extra("chattering jaw", 1, 1, &[ScreamWhenHit(Inflict::new(Frightened, 30, 2))], 0.0);

pub fn chattering_skull(ids: &mut IdGen) -> Body {
    lone_head(ids, &CHATTERING_SKULL, &[&CHATTERING_JAW, &BLOODLESS_BONES])
}

// ---- Corpse candle: tier 1, size 1, Fire. A floating death-light. ----

/// Fire: a cold flame. Its touch is a plain touch with the flame's
/// element.
pub static CORPSE_CANDLE_FLAME: PartDef = PartDef {
    element: Some(Element::Fire),
    ..head("corpse candle flame", UD3_LONE_XX, 4, 1, 4.0, 8, blunt("touch", 1, 2, 1))
};
/// Head extra: the wick. Its touch may set burning; it has no head to
/// hit (Hollow), glows from afar and gutters easily. GUESS.
pub static CORPSE_CANDLE_WICK: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra(
        "corpse candle wick",
        1,
        1,
        &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(30)), Hollow, Conspicuous(3)],
        0.5,
    )
};

pub fn corpse_candle(ids: &mut IdGen) -> Body {
    lone_head(ids, &CORPSE_CANDLE_FLAME, &[&CORPSE_CANDLE_WICK, &DRY_HUSK])
}

// ---- Crawling ribcage: tier 1, size 2. A torso on its ribs. ----

pub static CRAWLING_RIBCAGE_SPINE: PartDef = head("crawling ribcage spine", UD3_H, 3, 1, 4.0, 6, None);
/// The graftable torso it leaves.
pub static CRAWLING_RIBCAGE: PartDef = torso("crawling ribcage", 9, 2, UD3_FOUR_X3, 25);
pub static CRAWLING_RIB: PartDef = bare_leg("crawling rib", 2, 1, 12.0, 0.4);
/// Its ribs clamp shut on what it hits. GUESS.
pub static RIB_CLAMP: PartDef =
    PartDef { attack: blunt("clamp", 1, 2, 1), ..extra("rib clamp", 2, 1, &[Grab { damage: 1 }], 0.5) };

pub fn crawling_ribcage(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CRAWLING_RIBCAGE_SPINE,
        &CRAWLING_RIBCAGE,
        &four_legs(&CRAWLING_RIB, None),
        &[(&RIB_CLAMP, 1), (&KNITTING_MARROW, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Gaki: tier 1, size 2. A starved hungry ghost. ----

pub static GAKI_HEAD: PartDef = head("gaki head", UD3_HX, 3, 1, 4.0, 7, sharp("bite", 1, 2, 1));
pub static GAKI_TORSO: PartDef = torso("gaki bloated torso", 6, 2, UD3_FOUR_X2, 20);
/// Head extra: it eats: heals per kill or part torn off, and 1 per sharp
/// hit. GUESS.
pub static GAKI_GULLET: PartDef = extra("gaki gullet", 2, 1, &[Feed(2), Lifesteal(1)], 0.5);

pub fn gaki(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GAKI_HEAD,
        &GAKI_TORSO,
        &biped(&GAUNT_ARM, Some(&GAUNT_HAND), &GAUNT_LEG, Some(&GAUNT_FOOT)),
        &[(&GAKI_GULLET, 0), (&DRY_HUSK, 1)],
    )
}

// ---- Severed head: tier 1, size 1. A head that hops. ----

pub static SEVERED_HEAD: PartDef = head("severed head", UD3_LONE_XXX, 5, 1, 4.0, 8, sharp("bite", 1, 2, 1));
/// It hops at you: a leap of 2 every 4 turns. GUESS.
pub static HOPPING_JAW: PartDef = extra("hopping jaw", 1, 1, &[Leap(2, 4)], 0.5);

pub fn severed_head(ids: &mut IdGen) -> Body {
    lone_head(ids, &SEVERED_HEAD, &[&HOPPING_JAW, &ROTTING_JAWS, &BLOODLESS_BONES])
}

// ---- Shade: tier 1, size 2. A faint ghost. ----

pub static SHADE_FACE: PartDef = head("shade face", UD3_HX, 2, 1, 4.0, 8, sharp("bite", 1, 1, 1));
pub static SHADE_OUTLINE: PartDef = torso("shade outline", 4, 2, UD3_FOUR_X2, 15);
/// Head extra: a chill touch that slows. GUESS.
pub static SHADE_CHILL: PartDef =
    extra("shade chill", 1, 1, &[StrikeInflict(Inflict::new(Slow, 30, 2).with_chance(40))], 0.0);

pub fn shade(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SHADE_FACE,
        &SHADE_OUTLINE,
        &biped(&GAUNT_ARM, Some(&GAUNT_HAND), &GAUNT_LEG, Some(&GAUNT_FOOT)),
        &[(&SHADE_CHILL, 0), (&GHOSTLY_FORM, 1), (&DRY_HUSK, 1)],
    )
}

// ---- Skeletal snake: tier 1, size 2. ----

/// Venom still in the bone: sharp bites poison 1 for 2 turns, 50%.
pub static SNAKE_SKULL: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 2).with_chance(50))],
    point_bonus: 0.5,
    ..head("snake skull", &[S, X, X], 3, 1, 4.0, 7, sharp("bite", 1, 2, 1))
};

pub fn skeletal_snake(ids: &mut IdGen) -> Body {
    assemble(ids, &SNAKE_SKULL, &SNAKE_BODY, &[], &[(&KNITTING_MARROW, 0), (&BLOODLESS_BONES, 0)])
}

// ---- Tiyanak: tier 1, size 1. A child's cry, then teeth. ----

pub static TIYANAK_HEAD: PartDef = head("tiyanak head", UD3_HX, 3, 1, 4.0, 8, sharp("bite", 1, 2, 1));
pub static TIYANAK_TORSO: PartDef = torso("tiyanak torso", 4, 1, UD3_FOUR_X2, 15);
/// Head extra: Metal teeth that bleed, and the pounce of 2 tiles. GUESS.
pub static TIYANAK_FANGS: PartDef = PartDef {
    element: Some(Element::Metal),
    ..extra("tiyanak fangs", 1, 1, &[BiteInflict(Inflict::new(Bleed, 1, 2).with_chance(40)), Leap(2, 4)], 0.5)
};
/// It cries like a lost child: passes for something harmless until you
/// come near (Mimicry). GUESS.
pub static LOST_CHILD_CRY: PartDef = extra("lost child cry", 1, 1, &[Mimicry], 1.0);

pub fn tiyanak(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &TIYANAK_HEAD,
        &TIYANAK_TORSO,
        &biped(&GAUNT_ARM, Some(&GAUNT_HAND), &GAUNT_LEG, Some(&GAUNT_FOOT)),
        &[(&TIYANAK_FANGS, 0), (&LOST_CHILD_CRY, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Wandering leg: tier 1, size 1. A leg on its own. ----

pub static WANDERING_LEG_HIP: PartDef = head("wandering leg hip", UD3_H, 2, 1, 4.0, 5, None);
pub static WANDERING_LEG_THIGH: PartDef = torso("wandering leg thigh", 5, 1, &[H, L, X, X], 15);
pub static WANDERING_SHIN: PartDef = leg("wandering leg shin", 3, 1, 20.0, 0.8);
/// Its kick knocks the target back a tile. GUESS.
pub static WANDERING_FOOT: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..foot("wandering leg foot", 2, 1, blunt("kick", 1, 2, 1), 0.10)
};
/// Restless sinews: +15 speed. GUESS.
pub static SPRY_SINEWS: PartDef = extra("spry sinews", 1, 1, &[Speed(15.0)], 0.0);

pub fn wandering_leg(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WANDERING_LEG_HIP,
        &WANDERING_LEG_THIGH,
        &[(&WANDERING_SHIN, Some(&WANDERING_FOOT), Lower)],
        &[(&SPRY_SINEWS, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Zombie dog: tier 1, size 2. Slow and rotting. ----

pub static ZOMBIE_DOG_HEAD: PartDef = head("zombie dog head", UD3_HX, 4, 1, 4.0, 8, sharp("bite", 1, 2, 1));
pub static ZOMBIE_DOG_TORSO: PartDef = torso("zombie dog torso", 7, 2, UD3_FOUR_X2, 20);
pub static ZOMBIE_DOG_LEG: PartDef = leg("zombie dog leg", 2, 1, 9.0, 0.3);
pub static ZOMBIE_DOG_PAW: PartDef = foot("zombie dog paw", 1, 1, sharp("scratch", 1, 1, 1), 0.05);

pub fn zombie_dog(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ZOMBIE_DOG_HEAD,
        &ZOMBIE_DOG_TORSO,
        &four_legs(&ZOMBIE_DOG_LEG, Some(&ZOMBIE_DOG_PAW)),
        &[(&ROTTING_JAWS, 0), (&HUNGRY_STITCHES, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Zombie rat: tier 1, size 1. Rots, and gets up again. ----

pub static ZOMBIE_RAT_HEAD: PartDef = head("zombie rat head", UD3_HX, 2, 1, 4.0, 8, sharp("bite", 1, 2, 1));
pub static ZOMBIE_RAT_TORSO: PartDef = torso("zombie rat torso", 3, 1, UD3_FOUR_X3, 10);

pub fn zombie_rat(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ZOMBIE_RAT_HEAD,
        &ZOMBIE_RAT_TORSO,
        &four_legs(&RAT_LEG, None),
        &[(&ROTTING_JAWS, 0), (&UNQUIET_HEART, 1), (&GRAVE_BANE, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ============================ Tier 2 ============================

// ---- Chonchon: tier 2, size 1. A flying head. ----

/// A head that flies: +40 speed. GUESS. Its bonus is held to 0.5 by the
/// tier 2 head band (0.5-7.5): by `StatRates` the speed is worth 2.5, but
/// a lone head gets less from speed than a whole body (it still lost
/// 0.2% of fights without it).
pub static CHONCHON_HEAD: PartDef = PartDef {
    extra: &[Speed(40.0)],
    point_bonus: 0.5,
    ..head("chonchon head", UD3_LONE_XXX, 15, 1, 5.0, 10, sharp("bite", 4, 6, 1))
};
/// Its ears are wings: +6 evasion, +3 against shots, +20 speed, and they
/// buffet (2-4). GUESS.
pub static CHONCHON_EARS: PartDef = PartDef {
    attack: blunt("buffet", 2, 4, 1),
    ..extra("chonchon ear wings", 2, 1, &[Evasion(6.0), RangedEvasion(3.0), Speed(20.0), Flies(2)], 2.0)
};
/// Metal fangs: bites may bleed. GUESS.
pub static CHONCHON_FANGS: PartDef = PartDef {
    element: Some(Element::Metal),
    ..extra("chonchon fangs", 1, 1, &[BiteInflict(Inflict::new(Bleed, 1, 3).with_chance(40))], 0.0)
};

pub fn chonchon(ids: &mut IdGen) -> Body {
    lone_head(ids, &CHONCHON_HEAD, &[&CHONCHON_EARS, &CHONCHON_FANGS, &BLOODLESS_BONES])
}

// ---- Duppy: tier 2, size 3. A ghost with a sleeping breath. ----

pub static DUPPY_HEAD: PartDef = head("duppy head", UD3_HX, 7, 2, 5.0, 10, sharp("bite", 1, 3, 1));
pub static DUPPY_TORSO: PartDef = torso("duppy torso", 14, 3, UD3_FOUR_X2, 20);
pub static DUPPY_HAND: PartDef = hand("duppy hand", 3, 1, blunt("strike", 1, 2, 1), 0.10, 1);
/// A fast ghost's legs. GUESS.
pub static DUPPY_LEG: PartDef = limb("duppy leg", Lower, 3, 2, true, 1.0, (0.0, 28.0, 1.2));
/// Head extra: a breath of sleep, 2 tiles, once every 8 turns. GUESS.
pub static DUPPY_BREATH: PartDef = undead_shooter(
    "duppy breath",
    2,
    undead_shot("breathe", (0, 0), 1, DamageType::Blunt, 2, 1, 8, Some(Inflict::new(Sleep, 0, 2).with_chance(50))),
    &[],
    0.0,
);

pub fn duppy(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &DUPPY_HEAD,
        &DUPPY_TORSO,
        &biped(&GRAVE_ARM, Some(&DUPPY_HAND), &DUPPY_LEG, Some(&GRAVE_FOOT)),
        &[(&DUPPY_BREATH, 0), (&GHOSTLY_FORM, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Flaming skull: tier 2, size 1, Fire. ----

/// It darts about on its flames: +60 speed. GUESS. Its bonus is held to
/// 1 by the tier 2 head band (as the chonchon head).
pub static FLAMING_SKULL: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[Speed(60.0)],
    point_bonus: 1.0,
    ..head("flaming skull", UD3_LONE_XXX, 15, 1, 5.0, 9, sharp("bite", 3, 6, 1))
};
/// A bolt of fire: element-only, 4 tiles, 2 charges, may set burning.
pub static SKULL_FIRE_BOLT: PartDef = PartDef {
    element: Some(Element::Fire),
    ..undead_shooter(
        "skull fire bolt",
        2,
        undead_shot(
            "hurl fire at",
            (1, 3),
            1,
            DamageType::Elemental,
            4,
            2,
            5,
            Some(Inflict::new(Burning, 1, 2).with_chance(30)),
        ),
        &[],
        0.0,
    )
};
/// Fire heals it (Element-fed); water douses it (its bane, by the chart).
/// The flicker makes it hard to hit (+5 evasion) and scorches (2-4).
/// GUESS. Bonus 1.5 (the band's top for a tier 2 extra).
pub static SKULL_FLAMES: PartDef = PartDef {
    element: Some(Element::Fire),
    attack: blunt("scorch", 2, 4, 1),
    ..extra("skull flames", 2, 1, &[ElementFed, ElementBane(3), Evasion(5.0)], 1.5)
};

pub fn flaming_skull(ids: &mut IdGen) -> Body {
    lone_head(ids, &FLAMING_SKULL, &[&SKULL_FIRE_BOLT, &SKULL_FLAMES, &BLOODLESS_BONES])
}

// ---- Ghast: tier 2, size 3. A stinking corpse-eater. ----

pub static GHAST_HEAD: PartDef = head("ghast head", UD3_H, 8, 2, 5.0, 9, sharp("bite", 2, 3, 1));
pub static GHAST_TORSO: PartDef = torso("ghast torso", 22, 3, UD3_FOUR_X3, 20);
/// Its claws leave the target weakened half the time. GUESS.
pub static GHAST_CLAW: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Weakened, 1, 2).with_chance(30))],
    point_bonus: 0.5,
    ..hand("ghast claw", 3, 1, sharp("claw", 2, 5, 1), 0.10, 1)
};
/// Its stench poisons whatever stands next to it. GUESS.
pub static GHAST_STENCH: PartDef =
    extra("ghast stench", 2, 1, &[Aura(1, Inflict::new(Poison, 1, 1).with_chance(30))], 0.0);
/// It feeds on the fallen: 2 HP per kill or part torn off. GUESS.
pub static GHAST_GUT: PartDef = extra("ghast gut", 2, 1, &[Feed(2)], 0.5);

pub fn ghast(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GHAST_HEAD,
        &GHAST_TORSO,
        &biped(&GRAVE_ARM, Some(&GHAST_CLAW), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&GHAST_STENCH, 1), (&GHAST_GUT, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Jiangshi: tier 2, size 3, Earth. A stiff hopping corpse. ----

pub static JIANGSHI_HEAD: PartDef = head("jiangshi head", UD3_H, 8, 2, 5.0, 8, sharp("bite", 2, 3, 1));
/// Earth, not the list's Metal: by the chart only an Earth body is weak to
/// wood, the peach wood that stops a jiangshi (snapshot: Element-bane
/// (Wood)). GUESS.
pub static JIANGSHI_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("jiangshi robed torso", 22, 3, UD3_FOUR_X3, 20) };
/// Arms locked forward.
pub static JIANGSHI_ARM: PartDef = limb("jiangshi stiff arm", Upper, 5, 2, true, 1.0, (0.0, 8.0, 0.2));
pub static JIANGSHI_HAND: PartDef = hand("jiangshi clawed hand", 3, 1, sharp("claw", 2, 5, 1), 0.10, 1);
/// Torso extra: it hops 2 tiles every 3 turns, and each sharp hit heals
/// it 1 (it drinks breath). GUESS.
pub static JIANGSHI_HOP: PartDef = extra("jiangshi hop", 2, 1, &[Leap(2, 3), Lifesteal(1)], 1.0);
/// Peach wood stops it: an Element-bane (the chart's Wood, against Earth).
pub static PEACH_WOOD_BANE: PartDef = extra("peach-wood bane", 1, 1, &[ElementBane(3)], 0.0);

pub fn jiangshi(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &JIANGSHI_HEAD,
        &JIANGSHI_TORSO,
        &biped(&JIANGSHI_ARM, Some(&JIANGSHI_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&JIANGSHI_HOP, 1), (&PEACH_WOOD_BANE, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Nachzehrer: tier 2, size 3. Chews its shroud, rises again. ----

pub static NACHZEHRER_HEAD: PartDef = head("nachzehrer head", UD3_HX, 8, 2, 5.0, 8, sharp("bite", 2, 3, 1));
pub static NACHZEHRER_HAND: PartDef = hand("nachzehrer clawed hand", 3, 1, sharp("claw", 2, 5, 1), 0.10, 1);
pub static NACHZEHRER_TORSO: PartDef = torso("nachzehrer shrouded torso", 20, 3, UD3_FOUR_X3, 20);
/// Head extra: Wood rot in its bite; heals 1 a turn while it stands
/// chewing. GUESS.
pub static SHROUD_CHEWING_JAWS: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra(
        "shroud-chewing jaws",
        2,
        1,
        &[BiteInflict(Inflict::new(Rotting, 1, 3).with_chance(40)), WhenStill(&Regen(1))],
        0.5,
    )
};

pub fn nachzehrer(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &NACHZEHRER_HEAD,
        &NACHZEHRER_TORSO,
        &biped(&GRAVE_ARM, Some(&NACHZEHRER_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&SHROUD_CHEWING_JAWS, 0), (&UNQUIET_HEART, 1), (&GRAVE_BANE, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Pishacha: tier 2, size 3. A gaunt flesh-eater. ----

/// Each hit of its own bite heals it 1. GUESS.
pub static PISHACHA_HEAD: PartDef = PartDef {
    extra: &[HealOnHit(1)],
    point_bonus: 0.5,
    ..head("pishacha head", UD3_H, 8, 2, 5.0, 9, sharp("bite", 2, 3, 1))
};
pub static PISHACHA_TORSO: PartDef = torso("pishacha gaunt torso", 20, 3, UD3_FOUR_X2, 20);
pub static PISHACHA_HAND: PartDef = hand("pishacha clawed hand", 3, 1, sharp("claw", 2, 5, 1), 0.10, 1);
/// It feeds on flesh, and shots slip past it. GUESS.
pub static PISHACHA_HUNGER: PartDef = extra("pishacha gut", 2, 1, &[Feed(2), RangedEvasion(3.0)], 1.0);

pub fn pishacha(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PISHACHA_HEAD,
        &PISHACHA_TORSO,
        &biped(&GRAVE_ARM, Some(&PISHACHA_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&PISHACHA_HUNGER, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Plague corpse: tier 2, size 3. Bloated, slow, bursting. ----

pub static PLAGUE_CORPSE_HEAD: PartDef = head("plague corpse head", UD3_H, 8, 2, 4.0, 7, sharp("bite", 2, 3, 1));
pub static PLAGUE_CORPSE_HAND: PartDef = hand("plague corpse swollen hand", 3, 1, blunt("pound", 2, 4, 1), 0.10, 1);
pub static PLAGUE_CORPSE_TORSO: PartDef = torso("plague corpse bloated torso", 30, 3, UD3_FOUR_X3, 30);
/// Every 6 turns its bloat vents: enemies within 2 tiles may be poisoned
/// (a burst on a timer, the nearest existing rule to "on death"). GUESS.
pub static PLAGUE_BLOAT: PartDef =
    extra("plague bloat", 3, 1, &[Burst(2, 6, Inflict::new(Poison, 1, 3).with_chance(50))], 0.0);
/// Its swollen hide: hits on the torso deal 1 less. GUESS.
pub static BLOATED_HIDE: PartDef = extra("bloated hide", 3, 1, &[TorsoArmour(1)], 0.5);

pub fn plague_corpse(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PLAGUE_CORPSE_HEAD,
        &PLAGUE_CORPSE_TORSO,
        &biped(&GRAVE_ARM, Some(&PLAGUE_CORPSE_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&PLAGUE_BLOAT, 1), (&BLOATED_HIDE, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Skeleton archer: tier 2, size 3, Metal. ----

pub static SKELETON_ARCHER_SKULL: PartDef = head("skeleton archer skull", UD3_H, 8, 2, 5.0, 10, sharp("bite", 1, 3, 1));
pub static SKELETON_ARCHER_RIBS: PartDef = torso("skeleton archer ribcage", 14, 3, UD3_FOUR_X3, 20);
/// Bone arrows tipped with old iron: 5 tiles, 2 shots, one back every 4
/// turns. GUESS.
pub static BONE_ARROWS: PartDef = PartDef {
    element: Some(Element::Metal),
    ..undead_shooter("bone arrows", 2, undead_shot("shoot", (1, 3), 1, DamageType::Sharp, 5, 2, 4, None), &[], 0.0)
};

pub fn skeleton_archer(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SKELETON_ARCHER_SKULL,
        &SKELETON_ARCHER_RIBS,
        &biped(&SKELETON_ARM, Some(&SKELETON_HAND), &SKELETON_LEG, Some(&SKELETON_FOOT)),
        &[(&BONE_ARROWS, 1), (&KNITTING_MARROW, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Ubume: tier 2, size 3. A mother ghost with a spectral baby. ----

pub static UBUME_HEAD: PartDef = head("ubume head", UD3_HX, 8, 2, 5.0, 10, sharp("bite", 1, 3, 1));
pub static UBUME_TORSO: PartDef = torso("ubume torso", 26, 3, UD3_FOUR_X2, 20);
pub static UBUME_HAND: PartDef = hand("ubume hand", 3, 1, blunt("strike", 2, 5, 1), 0.10, 2);
/// Head extra: her grief weakens what her touch finds. GUESS.
pub static UBUME_GRIEF: PartDef =
    extra("ubume grief", 2, 1, &[StrikeInflict(Inflict::new(Weakened, 1, 2).with_chance(40))], 0.0);
/// The spectral baby she carries throws itself in the way: +20% redirect.
/// GUESS.
pub static SPECTRAL_BABY: PartDef = extra("spectral baby", 5, 1, &[Redirect(20)], 0.5);

pub fn ubume(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &UBUME_HEAD,
        &UBUME_TORSO,
        &biped(&GRAVE_ARM, Some(&UBUME_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&UBUME_GRIEF, 0), (&SPECTRAL_BABY, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Wight: tier 2, size 3, Metal. A rusted blade for a hand. ----

pub static WIGHT_HEAD: PartDef = head("wight head", UD3_HX, 8, 2, 5.0, 9, sharp("bite", 1, 2, 1));
pub static WIGHT_TORSO: PartDef = torso("wight torso", 16, 3, UD3_FOUR_X2, 20);
/// Metal: the rusted blade grown into its hand. GUESS.
pub static WIGHT_BLADE: PartDef =
    PartDef { element: Some(Element::Metal), ..hand("wight rusted blade", 3, 2, sharp("slash", 2, 4, 2), 0.10, 0) };
pub static WIGHT_HAND: PartDef = hand("wight hand", 3, 1, blunt("strike", 1, 2, 1), 0.05, 1);
/// Head extra: a grave-cold touch that weakens. GUESS.
pub static WIGHT_CHILL: PartDef =
    extra("wight chill", 2, 1, &[StrikeInflict(Inflict::new(Weakened, 1, 2).with_chance(40))], 0.0);
/// Old barrow mail: every hit deals 1 less. GUESS.
pub static BARROW_MAIL: PartDef = extra("barrow mail", 3, 1, &[Armour(1)], 1.0);

pub fn wight(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WIGHT_HEAD,
        &WIGHT_TORSO,
        &[
            (&GRAVE_ARM, Some(&WIGHT_BLADE), Upper),
            (&GRAVE_ARM, Some(&WIGHT_HAND), Upper),
            (&GRAVE_LEG, Some(&GRAVE_FOOT), Lower),
            (&GRAVE_LEG, Some(&GRAVE_FOOT), Lower),
        ],
        &[(&WIGHT_CHILL, 0), (&BARROW_MAIL, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Zombie boar: tier 2, size 3. Charges with rotting tusks. ----

pub static ZOMBIE_BOAR_HEAD: PartDef = head("zombie boar head", UD3_HX, 10, 2, 5.0, 8, sharp("bite", 2, 3, 1));
pub static ZOMBIE_BOAR_TORSO: PartDef = torso("zombie boar torso", 24, 3, UD3_FOUR_X2, 25);
/// Head extra: Wood rot on the tusks; a charge knocks the target back.
/// GUESS.
pub static ROTTING_TUSKS: PartDef = PartDef {
    element: Some(Element::Wood),
    attack: sharp("gore", 3, 5, 1),
    ..extra("rotting tusks", 3, 1, &[StrikeInflict(Inflict::new(Rotting, 1, 3).with_chance(40)), ChargeKnockback], 0.5)
};

pub fn zombie_boar(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ZOMBIE_BOAR_HEAD,
        &ZOMBIE_BOAR_TORSO,
        &four_legs(&BOAR_LEG, Some(&BOAR_HOOF)),
        &[(&ROTTING_TUSKS, 0), (&HUNGRY_STITCHES, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ============================ Tier 3 ============================

// ---- Bog body: tier 3, size 3, Earth. Leathery, peat-fed. ----

pub static BOG_BODY_HEAD: PartDef = head("bog body head", UD3_H, 10, 2, 5.0, 8, sharp("bite", 2, 3, 1));
/// Earth: tanned in the peat. GUESS.
pub static BOG_BODY_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("bog body leathery torso", 24, 3, UD3_FOUR_X3, 25) };
/// Earth: its blows leave mud. GUESS.
pub static BOG_BODY_HAND: PartDef = PartDef {
    element: Some(Element::Earth),
    extra: &[StrikeInflict(Inflict::new(Muddy, 1, 3).with_chance(40))],
    point_bonus: 0.5,
    ..hand("bog body hand", 4, 1, blunt("pound", 2, 4, 1), 0.10, 2)
};
/// Leathery skin: hits on the torso deal 1 less. GUESS.
pub static TANNED_HIDE: PartDef = extra("peat-tanned hide", 4, 1, &[TorsoArmour(1)], 0.5);
/// Earth heals it (Element-fed); wood, the chart's bane for Earth, shuts
/// it down.
pub static PEAT_SOAKED_FLESH: PartDef =
    PartDef { element: Some(Element::Earth), ..extra("peat-soaked flesh", 2, 1, &[ElementFed, ElementBane(3)], 1.0) };

pub fn bog_body(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BOG_BODY_HEAD,
        &BOG_BODY_TORSO,
        &biped(&GRAVE_ARM, Some(&BOG_BODY_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&TANNED_HIDE, 1), (&PEAT_SOAKED_FLESH, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Charnel heap: tier 3, size 4. Fused bodies, many arms. ----

/// Its maw sweeps every adjacent tile.
pub static CHARNEL_HEAP_MAW: PartDef = PartDef {
    extra: &[Sweep],
    point_bonus: 1.0,
    ..head("charnel heap maw", UD3_H, 12, 2, 5.0, 8, sharp("bite", 2, 4, 2))
};
/// No legs: six arms drag it.
pub static CHARNEL_HEAP_MOUND: PartDef = torso("charnel heap mound", 35, 4, &[H, L, L, L, L, L, L, X, X, X], 25);
pub static CHARNEL_ARM: PartDef = limb("charnel arm", Upper, 4, 2, true, 0.5, (0.0, 10.0, 0.3));
pub static CHARNEL_HAND: PartDef = hand("charnel hand", 3, 1, blunt("claw at", 1, 3, 1), 0.05, 1);
/// Brood: hurt, it sheds crawling hands. GUESS: below 50%.
pub static SHEDDING_HANDS: PartDef =
    extra("shedding hands", 3, 1, &[Brood { pct: 50, torso: false, young: Species::CrawlingHand }], 1.0);

/// The heap lurches along on its arms faster than it looks. GUESS.
pub static LURCHING_BULK: PartDef = extra("lurching bulk", 4, 1, &[Speed(30.0)], 2.0);

pub fn charnel_heap(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CHARNEL_HEAP_MAW,
        &CHARNEL_HEAP_MOUND,
        &[(&CHARNEL_ARM, Some(&CHARNEL_HAND), Upper); 6],
        &[(&SHEDDING_HANDS, 1), (&LURCHING_BULK, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Death knight: tier 3, size 3, Metal, intelligent (loner). ----

/// Intelligence 12: tier 3 behaviours, so it only comes as the loner.
pub static DEATH_KNIGHT_HELM: PartDef =
    PartDef { intelligence: 12.0, ..head("death knight helmed skull", UD3_H, 10, 2, 5.0, 10, sharp("bite", 1, 2, 1)) };
/// Metal, armoured. GUESS.
pub static DEATH_KNIGHT_TORSO: PartDef = PartDef {
    element: Some(Element::Metal),
    armored: true,
    point_bonus: 0.5,
    ..torso("death knight armoured torso", 22, 3, UD3_FOUR_X3, 25)
};
/// Metal: the sword grown into its hand; its cuts leave the target
/// exposed. GUESS.
pub static DEATH_KNIGHT_SWORD: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Exposed, 1, 2).with_chance(30))],
    point_bonus: 0.5,
    ..hand("death knight sword hand", 4, 2, sharp("slash", 3, 5, 2), 0.10, 0)
};
pub static DEATH_KNIGHT_GAUNT: PartDef = hand("death knight mailed hand", 4, 1, blunt("strike", 1, 2, 1), 0.05, 2);
/// Black plate: hits on the torso deal 1 less. GUESS.
pub static DEATH_KNIGHT_PLATE: PartDef = extra("death knight plate", 4, 1, &[TorsoArmour(1)], 0.5);

pub fn death_knight(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &DEATH_KNIGHT_HELM,
        &DEATH_KNIGHT_TORSO,
        &[
            (&GRAVE_ARM, Some(&DEATH_KNIGHT_SWORD), Upper),
            (&GRAVE_ARM, Some(&DEATH_KNIGHT_GAUNT), Upper),
            (&GRAVE_LEG, Some(&GRAVE_FOOT), Lower),
            (&GRAVE_LEG, Some(&GRAVE_FOOT), Lower),
        ],
        &[(&DEATH_KNIGHT_PLATE, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Fetch: tier 3, size 3. A ghostly double, an omen. ----

pub static FETCH_FACE: PartDef = head("fetch face", UD3_H, 7, 2, 5.0, 10, sharp("bite", 2, 3, 1));
pub static FETCH_TORSO: PartDef = torso("fetch torso", 14, 3, UD3_FOUR_X3, 20);
pub static FETCH_HAND: PartDef = hand("fetch hand", 3, 1, blunt("strike", 1, 2, 1), 0.10, 2);
/// It wears your own face: a melee attacker may falter (the snapshot's
/// Shapeshifter is the rakshasa's loner rule, so not here). GUESS.
pub static OMEN_OF_DEATH: PartDef = extra("omen of death", 2, 1, &[Hesitate(20)], 0.5);

pub fn fetch(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &FETCH_FACE,
        &FETCH_TORSO,
        &biped(&GRAVE_ARM, Some(&FETCH_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&GHOSTLY_FORM, 1), (&OMEN_OF_DEATH, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Ghost: tier 3, size 3. A sheet ghost. ----

pub static GHOST_FACE: PartDef = head("ghost face", UD3_H, 9, 2, 5.0, 10, sharp("bite", 1, 2, 1));
pub static GHOST_SHEET: PartDef = torso("ghost sheet", 22, 3, UD3_TWO_X4, 20);
pub static GHOST_HAND: PartDef = hand("ghost hand", 3, 1, blunt("strike", 3, 5, 1), 0.10, 1);
/// Dread hangs about it, and it drifts quickly. GUESS.
pub static HAUNTING_CHILL: PartDef =
    extra("haunting chill", 2, 1, &[Aura(2, Inflict::new(Frightened, 15, 1)), Speed(30.0)], 0.5);

pub fn ghost(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GHOST_FACE,
        &GHOST_SHEET,
        &pair_of_arms(&SPECTRAL_ARM, &GHOST_HAND),
        &[(&GHOSTLY_FORM, 1), (&RESTLESS_WILL, 1), (&HAUNTING_CHILL, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Headless mule: tier 3, size 3, Fire. Fire from the neck. ----

/// The neck stump, root of its body (it has no head: Hollow).
pub static HEADLESS_MULE_NECK: PartDef = head("headless mule neck", UD3_HX, 10, 2, 5.0, 8, None);
pub static HEADLESS_MULE_TORSO: PartDef = torso("headless mule torso", 26, 3, UD3_FOUR_X2, 25);
pub static HEADLESS_MULE_LEG: PartDef = leg("headless mule leg", 5, 2, 22.0, 0.8);
pub static HEADLESS_MULE_HOOF: PartDef = foot("headless mule hoof", 3, 1, blunt("kick", 2, 4, 1), 0.10);
/// Neck extra: fire breath, element-only, 3 tiles, 2 charges. GUESS.
pub static NECK_FIRE: PartDef = PartDef {
    element: Some(Element::Fire),
    ..undead_shooter(
        "neck fire",
        3,
        undead_shot(
            "breathe fire at",
            (2, 4),
            1,
            DamageType::Elemental,
            3,
            2,
            5,
            Some(Inflict::new(Burning, 1, 2).with_chance(35)),
        ),
        &[],
        0.0,
    )
};
/// Cursed: no head to hit, and a charge knocks the target back.
pub static CURSED_GALLOP: PartDef = extra("cursed gallop", 2, 1, &[Hollow, ChargeKnockback], 1.0);

pub fn headless_mule(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &HEADLESS_MULE_NECK,
        &HEADLESS_MULE_TORSO,
        &four_legs(&HEADLESS_MULE_LEG, Some(&HEADLESS_MULE_HOOF)),
        &[(&NECK_FIRE, 0), (&CURSED_GALLOP, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Onryo: tier 3, size 3. A vengeful ghost with long hair. ----

pub static ONRYO_HEAD: PartDef = head("onryo head", UD3_HXX, 9, 2, 5.0, 10, sharp("bite", 2, 3, 1));
pub static ONRYO_TORSO: PartDef = torso("onryo torso", 20, 3, UD3_TWO_X3, 20);
pub static ONRYO_HAND: PartDef = hand("onryo hand", 3, 1, sharp("claw", 3, 4, 1), 0.10, 1);
/// Head extra: long hair that lashes and holds, 2 damage a turn. GUESS.
pub static ONRYO_HAIR: PartDef =
    PartDef { attack: blunt("lash", 1, 2, 1), ..extra("onryo hair", 3, 1, &[Grab { damage: 2 }], 0.5) };
/// Head extra: its hate frightens what it strikes. GUESS.
pub static VENGEFUL_GLARE: PartDef =
    extra("vengeful glare", 2, 1, &[StrikeInflict(Inflict::new(Frightened, 30, 2).with_chance(30))], 0.0);

pub fn onryo(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ONRYO_HEAD,
        &ONRYO_TORSO,
        &pair_of_arms(&SPECTRAL_ARM, &ONRYO_HAND),
        &[(&ONRYO_HAIR, 0), (&VENGEFUL_GLARE, 0), (&GHOSTLY_FORM, 1), (&SPECTRAL_DRIFT, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Penanggalan: tier 3, size 2. A flying head trailing entrails. ----

pub static PENANGGALAN_HEAD: PartDef = head("penanggalan head", UD3_HX, 18, 2, 5.0, 10, sharp("bite", 3, 6, 1));
/// Its "torso": the entrails it trails.
pub static PENANGGALAN_ENTRAILS: PartDef = torso("penanggalan entrails", 35, 2, &[H, X, X, X], 20);
/// Metal (the entrails cut like wire): they lash, hold and bleed. GUESS.
pub static ENTRAIL_LASH: PartDef = PartDef {
    element: Some(Element::Metal),
    attack: blunt("lash", 2, 4, 1),
    ..extra("entrail lash", 3, 1, &[Grab { damage: 2 }, StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(40))], 0.5)
};
/// Head extra: it drinks blood (each sharp hit heals 2) and flies. GUESS.
pub static PENANGGALAN_FANGS: PartDef = extra("penanggalan fangs", 2, 1, &[Lifesteal(2), Speed(30.0)], 1.0);
/// Dangling viscera: melee attackers take 1; poison-proof. GUESS.
pub static DANGLING_VISCERA: PartDef =
    extra("trailing gut", 3, 1, &[Thorns { damage: 1, sharp: false }, PoisonProof], 0.5);

pub fn penanggalan(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PENANGGALAN_HEAD,
        &PENANGGALAN_ENTRAILS,
        &[],
        &[(&PENANGGALAN_FANGS, 0), (&ENTRAIL_LASH, 1), (&DANGLING_VISCERA, 1), (&COLD_BLOOD, 1)],
    )
}

// ---- Spectre: tier 3, size 3, Lightning. A crackling ghost. ----

pub static SPECTRE_HEAD: PartDef = head("spectre head", UD3_H, 9, 2, 5.0, 10, sharp("bite", 1, 2, 1));
pub static SPECTRE_TORSO: PartDef = torso("spectre torso", 22, 3, UD3_TWO_X4, 20);
/// Lightning: a crackling touch that may stun (1 in 3). GUESS.
pub static SPECTRE_HAND: PartDef = PartDef {
    element: Some(Element::Lightning),
    extra: &[StrikeInflict(Inflict::new(Stun, 0, 1).with_chance(33))],
    point_bonus: 0.5,
    ..hand("spectre crackling hand", 3, 1, blunt("shock", 3, 5, 1), 0.10, 1)
};
/// Lightning heals it (Element-fed).
pub static STORM_FED_SHROUD: PartDef =
    PartDef { element: Some(Element::Lightning), ..extra("storm-fed shroud", 2, 1, &[ElementFed], 0.5) };

pub fn spectre(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SPECTRE_HEAD,
        &SPECTRE_TORSO,
        &pair_of_arms(&SPECTRAL_ARM, &SPECTRE_HAND),
        &[(&GHOSTLY_FORM, 1), (&STORM_FED_SHROUD, 1), (&SPECTRAL_DRIFT, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Strigoi: tier 3, size 3. A Romanian vampire. ----

pub static STRIGOI_HEAD: PartDef = head("strigoi head", UD3_HX, 10, 2, 5.0, 10, sharp("bite", 2, 4, 1));
pub static STRIGOI_TORSO: PartDef = torso("strigoi torso", 22, 3, UD3_FOUR_X3, 20);
pub static STRIGOI_HAND: PartDef = hand("strigoi clawed hand", 3, 1, sharp("claw", 2, 4, 1), 0.10, 1);
/// Head extra: each sharp hit heals 1; it leaps 3 tiles every 4 turns.
/// GUESS.
pub static STRIGOI_FANGS: PartDef = extra("strigoi fangs", 2, 1, &[Lifesteal(1), Leap(3, 4)], 1.0);

pub fn strigoi(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &STRIGOI_HEAD,
        &STRIGOI_TORSO,
        &biped(&GRAVE_ARM, Some(&STRIGOI_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&STRIGOI_FANGS, 0), (&GRAVE_BANE, 1), (&COLD_BLOOD, 1)],
    )
}

// ---- Vetala: tier 3, size 3. A spirit riding a hanging corpse. ----

pub static VETALA_HEAD: PartDef = head("vetala head", UD3_H, 10, 2, 5.0, 10, sharp("bite", 2, 3, 1));
pub static VETALA_HAND: PartDef = hand("vetala clawed hand", 3, 1, sharp("claw", 2, 4, 1), 0.10, 1);
pub static VETALA_TORSO: PartDef = torso("vetala hanged torso", 24, 3, &[H, L, L, L, L, X, X, X, X, X], 20);
/// The spirit is the body's will: no head to aim at (Hollow).
pub static VETALA_SPIRIT: PartDef = extra("vetala spirit", 2, 1, &[Hollow], 1.0);

pub fn vetala(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &VETALA_HEAD,
        &VETALA_TORSO,
        &biped(&GRAVE_ARM, Some(&VETALA_HAND), &GRAVE_LEG, Some(&GRAVE_FOOT)),
        &[(&VETALA_SPIRIT, 1), (&UNQUIET_HEART, 1), (&RESTLESS_WILL, 1), (&GRAVE_BANE, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Zombie bear: tier 3, size 4. ----

/// Its bite holds on, 2 damage a turn. GUESS.
pub static ZOMBIE_BEAR_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 2 }],
    point_bonus: 1.0,
    ..head("zombie bear head", UD3_HX, 10, 2, 4.0, 7, sharp("bite", 2, 3, 2))
};
pub static ZOMBIE_BEAR_TORSO: PartDef = torso("zombie bear torso", 30, 4, UD3_FOUR_X2, 25);

pub fn zombie_bear(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ZOMBIE_BEAR_HEAD,
        &ZOMBIE_BEAR_TORSO,
        &four_legs(&BEAR_LEG, Some(&BEAR_PAW)),
        &[(&ROTTING_JAWS, 0), (&HUNGRY_STITCHES, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ============================ Tier 4 ============================

// ---- Barrow king: tier 4, size 3, Metal, intelligent (loner). ----

pub static BARROW_KING_SKULL: PartDef =
    PartDef { intelligence: 12.0, ..head("barrow king crowned skull", UD3_H, 14, 2, 5.0, 10, sharp("bite", 2, 3, 1)) };
/// Metal: grave-goods armour. GUESS.
pub static BARROW_KING_TORSO: PartDef = PartDef {
    element: Some(Element::Metal),
    armored: true,
    point_bonus: 0.5,
    ..torso("barrow king armoured torso", 24, 3, UD3_FOUR_X3, 25)
};
/// Metal sword-hand; its cuts may weaken. GUESS.
pub static BARROW_KING_SWORD: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Weakened, 1, 3).with_chance(40))],
    point_bonus: 0.5,
    ..hand("barrow king sword hand", 5, 2, sharp("slash", 3, 5, 2), 0.10, 0)
};
pub static BARROW_KING_HAND: PartDef = hand("barrow king ringed hand", 4, 1, blunt("strike", 2, 3, 1), 0.10, 2);
/// Gilded mail: hits on the torso deal 1 less. GUESS.
pub static GILDED_MAIL: PartDef = extra("gilded barrow mail", 4, 1, &[TorsoArmour(1)], 0.5);

pub fn barrow_king(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BARROW_KING_SKULL,
        &BARROW_KING_TORSO,
        &[
            (&DREAD_ARM, Some(&BARROW_KING_SWORD), Upper),
            (&DREAD_ARM, Some(&BARROW_KING_HAND), Upper),
            (&DREAD_LEG, Some(&DREAD_FOOT), Lower),
            (&DREAD_LEG, Some(&DREAD_FOOT), Lower),
        ],
        &[(&GRAVE_CALL, 1), (&GILDED_MAIL, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Bone giant: tier 4, size 4. Throws its own bones. ----

pub static BONE_GIANT_SKULL: PartDef = head("bone giant skull", UD3_H, 16, 2, 5.0, 9, sharp("bite", 2, 4, 2));
pub static BONE_GIANT_RIBS: PartDef = torso("bone giant ribcage", 44, 4, UD3_FOUR_X3, 25);
pub static BONE_GIANT_ARM: PartDef = limb("bone giant arm", Upper, 9, 3, true, 1.5, (0.0, 12.0, 0.5));
pub static BONE_GIANT_HAND: PartDef = hand("bone giant hand", 6, 2, blunt("pound", 2, 4, 2), 0.10, 3);
pub static BONE_GIANT_LEG: PartDef = limb("bone giant leg", Lower, 10, 3, true, 1.0, (0.0, 22.0, 0.5));
pub static BONE_GIANT_FOOT: PartDef = foot("bone giant foot", 5, 2, blunt("stomp", 1, 2, 2), 0.10);
/// It throws its own bones: 4 tiles, 3 throws, one back every 4 turns.
/// GUESS.
pub static BONE_GIANT_HURL: PartDef = undead_shooter(
    "bone giant hurled bones",
    4,
    undead_shot("hurl a bone at", (2, 4), 2, DamageType::Blunt, 4, 3, 4, None),
    &[],
    0.0,
);

pub fn bone_giant(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BONE_GIANT_SKULL,
        &BONE_GIANT_RIBS,
        &biped(&BONE_GIANT_ARM, Some(&BONE_GIANT_HAND), &BONE_GIANT_LEG, Some(&BONE_GIANT_FOOT)),
        &[(&BONE_GIANT_HURL, 1), (&KNITTING_MARROW, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Edimmu: tier 4, size 3, Lightning. A restless ghost. ----

pub static EDIMMU_HEAD: PartDef = head("edimmu head", UD3_H, 12, 2, 5.0, 10, sharp("bite", 2, 4, 1));
pub static EDIMMU_TORSO: PartDef = torso("edimmu torso", 20, 3, UD3_TWO_X4, 25);
/// Lightning: a draining touch (each sharp hit heals 1). GUESS.
pub static EDIMMU_HAND: PartDef = PartDef {
    element: Some(Element::Lightning),
    extra: &[Lifesteal(1)],
    point_bonus: 0.5,
    ..hand("edimmu draining hand", 4, 2, sharp("claw", 2, 4, 2), 0.10, 1)
};
/// Its restlessness weakens whatever stands near. GUESS.
pub static EDIMMU_DREAD: PartDef =
    extra("edimmu dread", 3, 1, &[Aura(2, Inflict::new(Weakened, 1, 1).with_chance(30))], 0.0);

pub fn edimmu(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &EDIMMU_HEAD,
        &EDIMMU_TORSO,
        &pair_of_arms(&DREAD_ARM, &EDIMMU_HAND),
        &[(&GHOSTLY_FORM, 1), (&EDIMMU_DREAD, 1), (&SPECTRAL_DRIFT, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Jikininki: tier 4, size 3. A corpse-eater that steals limbs. ----

pub static JIKININKI_HEAD: PartDef = head("jikininki head", UD3_H, 12, 2, 5.0, 9, sharp("bite", 2, 4, 1));
pub static JIKININKI_TORSO: PartDef = torso("jikininki torso", 27, 3, THIEF_SLOTS, 20);
/// Wood: its claws rot what they cut. GUESS.
pub static JIKININKI_CLAW: PartDef = PartDef {
    element: Some(Element::Wood),
    extra: &[StrikeInflict(Inflict::new(Rotting, 1, 3).with_chance(40))],
    point_bonus: 0.5,
    ..hand("jikininki claw", 4, 1, sharp("claw", 2, 4, 1), 0.10, 1)
};
/// It feeds well on the fallen: 5 HP per kill or part torn off. GUESS.
pub static JIKININKI_HUNGER: PartDef = extra("jikininki gut", 3, 1, &[Feed(5)], 0.5);
/// New rule (Limb thief): a part it cuts off is stitched onto it.
pub static THIEFS_STITCHES: PartDef = extra("thieving stitches", 3, 1, &[LimbThief], 1.0);

pub fn jikininki(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &JIKININKI_HEAD,
        &JIKININKI_TORSO,
        &biped(&DREAD_ARM, Some(&JIKININKI_CLAW), &DREAD_LEG, Some(&DREAD_FOOT)),
        &[(&JIKININKI_HUNGER, 1), (&THIEFS_STITCHES, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Mummy lord: tier 4, size 3, Earth. ----

pub static MUMMY_LORD_HEAD: PartDef = head("mummy lord head", UD3_HX, 14, 2, 5.0, 9, sharp("bite", 2, 3, 1));
/// Earth. GUESS.
pub static MUMMY_LORD_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("mummy lord wrapped torso", 38, 3, UD3_FOUR_X4, 25) };
pub static MUMMY_LORD_HAND: PartDef = hand("mummy lord hand", 5, 2, blunt("pound", 3, 5, 2), 0.10, 2);
/// Head extra, Wood: the royal curse rots what its bite touches. GUESS.
pub static ROYAL_CURSE: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("royal curse", 2, 1, &[StrikeInflict(Inflict::new(Rotting, 1, 3).with_chance(50))], 0.0)
};
/// Tomb dust slows whatever stands within 2 tiles. GUESS.
pub static TOMB_DUST: PartDef = extra("tomb dust", 3, 1, &[Aura(2, Inflict::new(Slow, 20, 1))], 0.0);
/// Royal wrappings: every hit deals 1 less; an Element-bane (by the
/// chart Wood, the element that beats Earth). GUESS.
pub static ROYAL_WRAPPINGS: PartDef = extra("royal shroud", 4, 1, &[Armour(1), ElementBane(3)], 0.5);

pub fn mummy_lord(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &MUMMY_LORD_HEAD,
        &MUMMY_LORD_TORSO,
        &biped(&DREAD_ARM, Some(&MUMMY_LORD_HAND), &ZOMBIE_LEG, Some(&DREAD_FOOT)),
        &[(&ROYAL_CURSE, 0), (&TOMB_DUST, 1), (&ROYAL_WRAPPINGS, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Pontianak: tier 4, size 3. Long-nailed vampire ghost. ----

pub static PONTIANAK_HEAD: PartDef = head("pontianak head", UD3_HX, 12, 2, 5.0, 10, sharp("bite", 2, 4, 1));
pub static PONTIANAK_TORSO: PartDef = torso("pontianak torso", 22, 3, UD3_FOUR_X3, 20);
/// Metal nails: they hold on (2 a turn) and bleed. GUESS.
pub static PONTIANAK_NAILS: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[Grab { damage: 2 }, StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(40))],
    point_bonus: 0.5,
    ..hand("pontianak long nails", 4, 1, sharp("claw", 2, 4, 1), 0.10, 1)
};
/// Head extra: each sharp hit heals 1; a leap of 3 every 4 turns (the
/// strigoi's fangs, the same effects at the same price).
pub static PONTIANAK_FANGS: PartDef = extra("pontianak fangs", 2, 1, &[Lifesteal(1), Leap(3, 4)], 1.0);
/// A baby's crying lures: it passes for something harmless (Mimicry).
pub static BABY_CRYING: PartDef = extra("baby cry", 2, 1, &[Mimicry], 1.0);

pub fn pontianak(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PONTIANAK_HEAD,
        &PONTIANAK_TORSO,
        &biped(&DREAD_ARM, Some(&PONTIANAK_NAILS), &DREAD_LEG, Some(&DREAD_FOOT)),
        &[(&PONTIANAK_FANGS, 0), (&BABY_CRYING, 1), (&COLD_BLOOD, 1)],
    )
}

// ---- Vrykolakas: tier 4, size 3. A bloated Greek vampire. ----

pub static VRYKOLAKAS_HEAD: PartDef = head("vrykolakas head", UD3_HX, 12, 2, 5.0, 9, sharp("bite", 3, 5, 1));
pub static VRYKOLAKAS_TORSO: PartDef = torso("vrykolakas bloated torso", 26, 3, UD3_FOUR_X4, 25);
pub static VRYKOLAKAS_HAND: PartDef = hand("vrykolakas hand", 4, 2, blunt("pound", 2, 4, 2), 0.10, 2);
/// Swollen blood: melee attackers may be poisoned; poison-proof itself.
/// GUESS.
pub static SWOLLEN_BLOOD: PartDef =
    extra("swollen blood", 3, 1, &[OnStruck(Inflict::new(Poison, 1, 3).with_chance(40)), PoisonProof], 0.0);

pub fn vrykolakas(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &VRYKOLAKAS_HEAD,
        &VRYKOLAKAS_TORSO,
        &biped(&DREAD_ARM, Some(&VRYKOLAKAS_HAND), &DREAD_LEG, Some(&DREAD_FOOT)),
        &[(&VAMPIRE_FANGS, 0), (&UNQUIET_HEART, 1), (&SWOLLEN_BLOOD, 1), (&GRAVE_BANE, 1)],
    )
}

// ---- Wild huntsman: tier 4, size 3, Lightning, intelligent (loner). ----

pub static HUNTSMAN_HEAD: PartDef = PartDef {
    intelligence: 12.0,
    ..head("wild huntsman antlered head", UD3_H, 14, 2, 5.0, 12, sharp("bite", 2, 3, 1))
};
pub static HUNTSMAN_TORSO: PartDef = torso("wild huntsman torso", 20, 3, UD3_FOUR_X3, 20);
/// Lightning: the spear grown into its hand. GUESS.
pub static HUNTSMAN_SPEAR: PartDef = PartDef {
    element: Some(Element::Lightning),
    ..hand("wild huntsman spear hand", 5, 2, sharp("stab", 3, 5, 2), 0.10, 0)
};
pub static HUNTSMAN_HAND: PartDef = hand("wild huntsman hand", 4, 1, blunt("strike", 2, 3, 1), 0.10, 2);
/// The hunting horn: a charge hits 3 harder. GUESS.
pub static HUNTING_HORN: PartDef = extra("wild hunt horn", 3, 1, &[Charge(3)], 0.5);
/// Brood: hurt, its skeletal hounds run to its side. GUESS: below 50%.
pub static HUNT_PACK: PartDef =
    extra("spectral hunt pack", 3, 1, &[Brood { pct: 50, torso: false, young: Species::SkeletalHound }], 1.0);

pub fn wild_huntsman(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &HUNTSMAN_HEAD,
        &HUNTSMAN_TORSO,
        &[
            (&DREAD_ARM, Some(&HUNTSMAN_SPEAR), Upper),
            (&DREAD_ARM, Some(&HUNTSMAN_HAND), Upper),
            (&DREAD_LEG, Some(&DREAD_FOOT), Lower),
            (&DREAD_LEG, Some(&DREAD_FOOT), Lower),
        ],
        &[(&HUNTING_HORN, 1), (&HUNT_PACK, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Zombie mammoth: tier 4, size 4 (the list's 5: a tier 4 torso is at
// most size 4, like the sarcosuchus). ----

pub static ZOMBIE_MAMMOTH_HEAD: PartDef =
    head("zombie mammoth head", &[S, X, X], 14, 2, 4.0, 7, sharp("bite", 1, 3, 2));
pub static ZOMBIE_MAMMOTH_TORSO: PartDef = torso("zombie mammoth torso", 32, 4, UD3_FOUR_X3, 30);
/// Head extra: a rotting trunk that grabs. GUESS.
pub static ZOMBIE_MAMMOTH_TRUNK: PartDef =
    PartDef { attack: blunt("lash", 1, 2, 2), ..extra("zombie mammoth trunk", 5, 2, &[Grab { damage: 1 }], 0.5) };
/// Head extra: tusks; a charge knocks the target back. GUESS.
pub static ZOMBIE_MAMMOTH_TUSKS: PartDef =
    PartDef { attack: sharp("gore", 2, 4, 2), ..extra("zombie mammoth tusks", 5, 2, &[ChargeKnockback], 0.5) };

pub fn zombie_mammoth(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ZOMBIE_MAMMOTH_HEAD,
        &ZOMBIE_MAMMOTH_TORSO,
        &four_legs(&ELEPHANT_LEG, Some(&ELEPHANT_FOOT)),
        &[
            (&ZOMBIE_MAMMOTH_TRUNK, 0),
            (&ZOMBIE_MAMMOTH_TUSKS, 0),
            (&UNQUIET_HEART, 1),
            (&GRAVE_BANE, 1),
            (&BLOODLESS_BONES, 1),
        ],
    )
}

// ============================ Tier 5 ============================

// ---- Ahkiyyini: tier 5, size 3, Earth. A drumming skeleton. ----

pub static AHKIYYINI_SKULL: PartDef = head("ahkiyyini skull", UD3_H, 16, 2, 5.0, 10, sharp("bite", 3, 5, 2));
/// Earth: the shaking ground. GUESS.
pub static AHKIYYINI_RIBS: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("ahkiyyini ribcage", 36, 3, UD3_FOUR_X3, 25) };
pub static AHKIYYINI_HAND: PartDef = hand("ahkiyyini bony hand", 5, 2, sharp("claw", 3, 5, 2), 0.10, 2);
/// Earth: it drums on its shoulder blade and the ground shakes: enemies
/// within 2 tiles have 25% a turn to be stunned. GUESS.
pub static SHOULDER_BLADE_DRUM: PartDef = PartDef {
    element: Some(Element::Earth),
    ..extra("shoulder-blade drum", 3, 1, &[Aura(2, Inflict::new(Stun, 0, 1).with_chance(25))], 0.0)
};

pub fn ahkiyyini(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &AHKIYYINI_SKULL,
        &AHKIYYINI_RIBS,
        &biped(&DREAD_ARM, Some(&AHKIYYINI_HAND), &DREAD_LEG, Some(&DREAD_FOOT)),
        &[(&SHOULDER_BLADE_DRUM, 1), (&KNITTING_MARROW, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Ankou: tier 5, size 3, Metal. Death's cart driver. ----

pub static ANKOU_HEAD: PartDef = head("ankou hooded skull", UD3_H, 16, 2, 5.0, 10, sharp("bite", 3, 5, 2));
/// Metal: the creaking cart's iron. GUESS.
pub static ANKOU_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("ankou gaunt torso", 20, 3, UD3_FOUR_X4, 25) };
pub static ANKOU_HAND: PartDef = hand("ankou bony hand", 5, 2, blunt("strike", 2, 4, 2), 0.10, 2);
/// The creaking cart: a charge knocks the target back and hits 3
/// harder. GUESS.
pub static CREAKING_CART: PartDef = extra("creaking cart", 5, 2, &[ChargeKnockback, Charge(3)], 0.5);
/// Its shadow slows whatever stands next to it. GUESS.
pub static ANKOU_SHADOW: PartDef = extra("ankou shadow", 3, 1, &[Aura(1, Inflict::new(Slow, 20, 1))], 0.0);
/// Death's due: a melee attacker may falter (the snapshot's Seal is a
/// boss rule, so not on a species). GUESS.
pub static DEATHS_DUE: PartDef = extra("death knell", 3, 1, &[Hesitate(20)], 0.5);

pub fn ankou(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ANKOU_HEAD,
        &ANKOU_TORSO,
        &biped(&DREAD_ARM, Some(&ANKOU_HAND), &DREAD_LEG, Some(&DREAD_FOOT)),
        &[(&CREAKING_CART, 1), (&ANKOU_SHADOW, 1), (&DEATHS_DUE, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Baykok: tier 5, size 3. A flying skeleton hunter. ----

pub static BAYKOK_SKULL: PartDef = head("baykok skull", UD3_H, 16, 2, 6.0, 12, sharp("bite", 3, 5, 2));
pub static BAYKOK_RIBS: PartDef = torso("baykok ribcage", 30, 3, UD3_FOUR_X3, 25);
pub static BAYKOK_HAND: PartDef = hand("baykok bony hand", 5, 2, sharp("claw", 2, 4, 2), 0.10, 2);
/// Invisible arrows: 6 tiles, 2 shots, may weaken. GUESS.
pub static INVISIBLE_ARROWS: PartDef = undead_shooter(
    "invisible arrows",
    3,
    undead_shot("shoot", (1, 3), 1, DamageType::Sharp, 6, 2, 5, Some(Inflict::new(Weakened, 1, 2).with_chance(30))),
    &[],
    0.0,
);
/// It flies: +3 evasion, +3 against shots, +10 speed. GUESS.
pub static BAYKOK_FLIGHT: PartDef = extra("baykok flight", 3, 1, &[Evasion(2.0), RangedEvasion(3.0), Speed(10.0)], 1.5);

pub fn baykok(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BAYKOK_SKULL,
        &BAYKOK_RIBS,
        &biped(&DREAD_ARM, Some(&BAYKOK_HAND), &DREAD_LEG, Some(&DREAD_FOOT)),
        &[(&INVISIBLE_ARROWS, 1), (&BAYKOK_FLIGHT, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Gashadokuro: tier 5, size 5. A towering skeleton of skulls. ----

/// Its jaws hold on, 3 damage a turn. GUESS.
pub static GASHADOKURO_SKULL: PartDef = PartDef {
    extra: &[Grab { damage: 3 }],
    point_bonus: 0.5,
    ..head("gashadokuro great skull", UD3_HX, 24, 3, 5.0, 10, sharp("bite", 3, 6, 3))
};
pub static GASHADOKURO_RIBS: PartDef = torso("gashadokuro ribcage", 50, 5, UD3_FOUR_X2, 30);
pub static GASHADOKURO_ARM: PartDef = limb("gashadokuro arm", Upper, 12, 3, true, 1.5, (0.0, 12.0, 0.5));
pub static GASHADOKURO_HAND: PartDef = hand("gashadokuro hand", 7, 2, blunt("crush", 1, 3, 2), 0.10, 3);
pub static GASHADOKURO_LEG: PartDef = limb("gashadokuro leg", Lower, 14, 3, true, 1.0, (0.0, 22.0, 0.3));
pub static GASHADOKURO_FOOT: PartDef = foot("gashadokuro foot", 6, 2, blunt("stomp", 1, 2, 2), 0.10);
/// Head extra: the skulls scream when it is first hit. GUESS.
pub static SKULL_CHORUS: PartDef = extra("skull chorus", 4, 1, &[ScreamWhenHit(Inflict::new(Frightened, 40, 3))], 0.0);

pub fn gashadokuro(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GASHADOKURO_SKULL,
        &GASHADOKURO_RIBS,
        &biped(&GASHADOKURO_ARM, Some(&GASHADOKURO_HAND), &GASHADOKURO_LEG, Some(&GASHADOKURO_FOOT)),
        &[(&SKULL_CHORUS, 0), (&KNITTING_MARROW, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Grim reaper: tier 5, size 3, Metal. ----

pub static REAPER_SKULL: PartDef = head("grim reaper hooded skull", UD3_H, 16, 2, 5.0, 10, sharp("bite", 2, 4, 2));
pub static REAPER_TORSO: PartDef = torso("grim reaper robed torso", 20, 3, &[H, L, L, L, L, L, X, X, X], 25);
/// Metal: the scythe grown into its hand, sweeping every adjacent tile.
/// GUESS.
pub static REAPER_SCYTHE: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[Sweep],
    point_bonus: 1.0,
    ..hand("grim reaper scythe hand", 6, 2, sharp("reap", 3, 5, 2), 0.10, 0)
};
pub static REAPER_HAND: PartDef = hand("grim reaper bony hand", 5, 1, blunt("strike", 2, 3, 1), 0.10, 2);
/// New rule (Limb thief), on the reaper: what its scythe cuts, it keeps.
pub static REAPERS_HARVEST: PartDef = extra("reaper harvest", 3, 1, &[LimbThief], 1.0);

pub fn grim_reaper(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &REAPER_SKULL,
        &REAPER_TORSO,
        &[
            (&DREAD_ARM, Some(&REAPER_SCYTHE), Upper),
            (&DREAD_ARM, Some(&REAPER_HAND), Upper),
            (&DREAD_LEG, Some(&DREAD_FOOT), Lower),
            (&DREAD_LEG, Some(&DREAD_FOOT), Lower),
        ],
        &[(&REAPERS_HARVEST, 1), (&GHOSTLY_FORM, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Koschei: tier 5, size 3, Metal, intelligent (guardian). ----

pub static KOSCHEI_SKULL: PartDef =
    PartDef { intelligence: 12.0, ..head("koschei crowned skull", UD3_H, 18, 2, 5.0, 10, sharp("bite", 3, 5, 2)) };
/// Metal, armoured: by the chart fire is its weakness already, so it
/// needs no bane. GUESS.
pub static KOSCHEI_TORSO: PartDef = PartDef {
    element: Some(Element::Metal),
    armored: true,
    point_bonus: 0.5,
    ..torso("koschei armoured torso", 30, 3, UD3_FOUR_X3, 25)
};
pub static KOSCHEI_HAND: PartDef = hand("koschei mailed hand", 5, 2, sharp("claw", 3, 5, 2), 0.10, 2);
/// Its death is hidden elsewhere: it rises twice. GUESS.
pub static HIDDEN_DEATH: PartDef = extra("koschei hidden death", 3, 1, &[RiseAgain(2)], 2.0);

pub fn koschei(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &KOSCHEI_SKULL,
        &KOSCHEI_TORSO,
        &biped(&DREAD_ARM, Some(&KOSCHEI_HAND), &DREAD_LEG, Some(&DREAD_FOOT)),
        &[(&HIDDEN_DEATH, 1), (&GRAVE_CALL, 1), (&GILDED_MAIL, 1)],
    )
}

// ---- Legion: tier 5, size 4. Many souls. ----

/// Its many mouths sweep every adjacent tile.
pub static LEGION_MOUTHS: PartDef = PartDef {
    extra: &[Sweep],
    point_bonus: 1.0,
    ..head("legion mouths", UD3_H, 14, 2, 5.0, 10, sharp("bite", 3, 5, 2))
};
pub static LEGION_SWIRL: PartDef = torso("legion swirl", 36, 4, &[H, L, L, L, L, X, X, X, X], 25);
pub static LEGION_HAND: PartDef = hand("legion grasping hand", 4, 1, blunt("claw at", 1, 2, 1), 0.10, 1);
/// Brood: hurt, it sheds shades. GUESS: below 50%.
pub static SHEDDING_SOULS: PartDef =
    extra("shedding souls", 4, 1, &[Brood { pct: 50, torso: false, young: Species::Shade }], 1.0);

pub fn legion(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &LEGION_MOUTHS,
        &LEGION_SWIRL,
        &[(&SPECTRAL_ARM, Some(&LEGION_HAND), Upper); 4],
        &[(&GHOSTLY_FORM, 1), (&SHEDDING_SOULS, 1), (&SPECTRAL_DRIFT, 1), (&ECTOPLASM, 1)],
    )
}

// ---- Tzitzimitl: tier 5, size 3, Lightning. A skeletal star demon. ----

pub static TZITZIMITL_SKULL: PartDef = head("tzitzimitl skull", UD3_H, 16, 2, 5.0, 10, sharp("bite", 3, 5, 2));
pub static TZITZIMITL_RIBS: PartDef = torso("tzitzimitl ribcage", 30, 3, UD3_FOUR_X4, 25);
/// Its claws leave the target exposed. GUESS.
pub static TZITZIMITL_CLAW: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Exposed, 1, 3).with_chance(40))],
    point_bonus: 0.5,
    ..hand("tzitzimitl claw", 5, 2, sharp("claw", 3, 5, 2), 0.10, 1)
};
/// An eclipse about it: enemies within 2 tiles are blinded. GUESS.
pub static ECLIPSE_AURA: PartDef = extra("eclipse shadow", 3, 1, &[Aura(2, Inflict::new(Blinded, 2, 1))], 0.0);
/// It falls like a star: a leap of 4 every 5 turns. GUESS.
pub static STAR_FALL: PartDef = extra("star fall", 3, 1, &[Leap(4, 5)], 0.5);
/// Lightning heals it (Element-fed).
pub static STAR_FED_BONES: PartDef =
    PartDef { element: Some(Element::Lightning), ..extra("star-fed bones", 3, 1, &[ElementFed], 0.5) };

pub fn tzitzimitl(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &TZITZIMITL_SKULL,
        &TZITZIMITL_RIBS,
        &biped(&DREAD_ARM, Some(&TZITZIMITL_CLAW), &DREAD_LEG, Some(&DREAD_FOOT)),
        &[(&ECLIPSE_AURA, 1), (&STAR_FALL, 1), (&STAR_FED_BONES, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Wanyudo: tier 5, size 4, Fire. A burning wheel with a head. ----

pub static WANYUDO_HEAD: PartDef = head("wanyudo damned head", UD3_H, 22, 3, 5.0, 10, sharp("bite", 4, 7, 3));
/// Fire: the burning wheel. No legs: it rolls. GUESS.
pub static WANYUDO_WHEEL: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("wanyudo burning wheel", 64, 4, &[H, X, X, X, X], 30) };
/// Fire: it rolls fast, and a charge hits harder and may set burning.
/// GUESS.
pub static ROLLING_RIM: PartDef = PartDef {
    element: Some(Element::Fire),
    size: 2,
    ..extra("wanyudo rolling rim", 5, 2, &[Speed(50.0), Charge(3), ChargeInflict(Inflict::new(Burning, 2, 3))], 0.5)
};
/// Fire heals it (Element-fed); its hub has no head to aim for (Hollow).
pub static HELLFIRE_HUB: PartDef =
    PartDef { element: Some(Element::Fire), ..extra("wanyudo hellfire hub", 4, 1, &[ElementFed, Hollow], 1.5) };
/// Spokes of the wheel: melee attackers are burnt for 1. GUESS.
pub static BURNING_SPOKES: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra("wanyudo burning spokes", 4, 1, &[Thorns { damage: 1, sharp: false }], 0.5)
};

pub fn wanyudo(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WANYUDO_HEAD,
        &WANYUDO_WHEEL,
        &[],
        &[(&ROLLING_RIM, 1), (&HELLFIRE_HUB, 1), (&BURNING_SPOKES, 1), (&BLOODLESS_BONES, 1)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::bugs::tests::{check_body, print_stats};

    #[test]
    fn undead_b3_bodies_are_well_formed() {
        let mut ids = IdGen::default();
        for s in Species::ALL.iter().copied().filter(|s| s.group() == crate::creatures::roster::Group::Undead) {
            let b = s.body(&mut ids);
            print_stats(s.name(), &b);
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}: no extra", s.name());
        }
        for (name, b, size) in [
            ("revenant", revenant(&mut ids), 3),
            ("poltergeist", poltergeist(&mut ids), 1),
            ("crawling hand", crawling_hand(&mut ids), 1),
            ("skeletal hound", skeletal_hound(&mut ids), 2),
            ("banshee", banshee(&mut ids), 2),
            ("mummy", mummy(&mut ids), 3),
            ("wraith", wraith(&mut ids), 3),
            ("vampire", vampire(&mut ids), 3),
            ("draugr", draugr(&mut ids), 4),
            ("dracolich", dracolich(&mut ids), 5),
            ("bone crow", bone_crow(&mut ids), 1),
            ("chattering skull", chattering_skull(&mut ids), 1),
            ("corpse candle", corpse_candle(&mut ids), 1),
            ("crawling ribcage", crawling_ribcage(&mut ids), 2),
            ("gaki", gaki(&mut ids), 2),
            ("severed head", severed_head(&mut ids), 1),
            ("shade", shade(&mut ids), 2),
            ("skeletal snake", skeletal_snake(&mut ids), 2),
            ("tiyanak", tiyanak(&mut ids), 1),
            ("wandering leg", wandering_leg(&mut ids), 1),
            ("zombie dog", zombie_dog(&mut ids), 2),
            ("zombie rat", zombie_rat(&mut ids), 1),
            ("chonchon", chonchon(&mut ids), 1),
            ("duppy", duppy(&mut ids), 3),
            ("flaming skull", flaming_skull(&mut ids), 1),
            ("ghast", ghast(&mut ids), 3),
            ("jiangshi", jiangshi(&mut ids), 3),
            ("nachzehrer", nachzehrer(&mut ids), 3),
            ("pishacha", pishacha(&mut ids), 3),
            ("plague corpse", plague_corpse(&mut ids), 3),
            ("skeleton archer", skeleton_archer(&mut ids), 3),
            ("ubume", ubume(&mut ids), 3),
            ("wight", wight(&mut ids), 3),
            ("zombie boar", zombie_boar(&mut ids), 3),
            ("bog body", bog_body(&mut ids), 3),
            ("charnel heap", charnel_heap(&mut ids), 4),
            ("death knight", death_knight(&mut ids), 3),
            ("fetch", fetch(&mut ids), 3),
            ("ghost", ghost(&mut ids), 3),
            ("headless mule", headless_mule(&mut ids), 3),
            ("onryo", onryo(&mut ids), 3),
            ("penanggalan", penanggalan(&mut ids), 2),
            ("spectre", spectre(&mut ids), 3),
            ("strigoi", strigoi(&mut ids), 3),
            ("vetala", vetala(&mut ids), 3),
            ("zombie bear", zombie_bear(&mut ids), 4),
            ("barrow king", barrow_king(&mut ids), 3),
            ("bone giant", bone_giant(&mut ids), 4),
            ("edimmu", edimmu(&mut ids), 3),
            ("jikininki", jikininki(&mut ids), 3),
            ("mummy lord", mummy_lord(&mut ids), 3),
            ("pontianak", pontianak(&mut ids), 3),
            ("vrykolakas", vrykolakas(&mut ids), 3),
            ("wild huntsman", wild_huntsman(&mut ids), 3),
            ("zombie mammoth", zombie_mammoth(&mut ids), 4),
            ("ahkiyyini", ahkiyyini(&mut ids), 3),
            ("ankou", ankou(&mut ids), 3),
            ("baykok", baykok(&mut ids), 3),
            ("gashadokuro", gashadokuro(&mut ids), 5),
            ("grim reaper", grim_reaper(&mut ids), 3),
            ("koschei", koschei(&mut ids), 3),
            ("legion", legion(&mut ids), 4),
            ("tzitzimitl", tzitzimitl(&mut ids), 3),
            ("wanyudo", wanyudo(&mut ids), 4),
        ] {
            check_body(name, &b, size);
        }
        // The four intelligent ones think at tier 3 (loner or guardian only).
        for b in [death_knight(&mut ids), barrow_king(&mut ids), wild_huntsman(&mut ids), koschei(&mut ids)] {
            assert_eq!(b.intelligence_tier(), 3);
        }
    }

    /// Element-less risers are weak to fire by the chart (their grave-dust
    /// bane), the jiangshi to wood, so Rise again's cancel follows it.
    #[test]
    fn grave_banes_follow_the_affinity_chart() {
        let mut ids = IdGen::default();
        for b in [
            revenant(&mut ids),
            zombie_rat(&mut ids),
            nachzehrer(&mut ids),
            vetala(&mut ids),
            vrykolakas(&mut ids),
            zombie_mammoth(&mut ids),
            koschei(&mut ids),
        ] {
            assert!(b.net_affinity().damage_multiplier(Element::Fire) > 1.0);
        }
        let j = jiangshi(&mut ids);
        assert!(j.net_affinity().damage_multiplier(Element::Wood) > 1.0);
        assert!(j.net_affinity().damage_multiplier(Element::Wood) > j.net_affinity().damage_multiplier(Element::Fire));
    }
}
