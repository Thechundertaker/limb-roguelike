//! Creature batch 3, elementals, constructs and oddities
//! (handoff/notes/batch3/doc-snapshot.txt: the first 13's living armour,
//! the held clockwork beetle, homunculus, ember sprite and bronze bull,
//! and "Elementals, constructs and oddities: 49 more"). Group Oddity, 59
//! new species (the golem is the old stone golem row, reworked in
//! `fantastic_b2`).
//!
//! Bodies are head-rooted like the animals (`mundane::assemble`: index 0
//! the head, index 1 the torso hanging from it). Things with no head or
//! no body at all (blobs, wisps, clouds, hollow constructs) are rooted
//! on a core that counts as their head (like the ooze's nucleus and the
//! will-o'-wisp's glow): it is what kills them. Size 1 species above
//! tier 1 have no torso at all, only the core (a size 1 torso is tier 1
//! only, docs/part-rules.md).
//!
//! The two category rules sit on parts here and play out in
//! src/game/splitting.rs: `Split` (quicksilver ooze, devouring blob) and
//! `WeakSpot` (the talos's heel vein). The shared rules (sticky hide,
//! snatch, telekinesis, element-fed, hollow) are data only here; the
//! rules builder carries them out. Every number is a GUESS, tuned in the
//! bump sim to the power tiers.

use crate::creatures::fantastic_b2::{BLIGHT_BREATH, HUNGRY_STITCHES};

use crate::body::*;
use crate::creatures::parts::*;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use DamageType::{Blunt, Elemental, Sharp};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// An upper limb: name, HP, size, accuracy, and whether it ends in a
/// hand slot.
const fn oddity_arm(name: &'static str, max_hp: i32, size: i32, accuracy: f32, end: bool) -> PartDef {
    PartDef {
        name,
        category: Category::Limb,
        natural: Upper,
        max_hp,
        size,
        slots: if end { END_SLOT } else { &[] },
        upper_accuracy: accuracy,
        lower_speed: 10.0,
        lower_evasion: 0.3,
        ..BLANK
    }
}

/// An extra with an attack of its own (jaws, tendrils, a slam).
const fn striking_extra(
    name: &'static str,
    max_hp: i32,
    size: i32,
    attack: Option<AttackDef>,
    effects: &'static [ExtraEffect],
    point_bonus: f32,
) -> PartDef {
    PartDef { attack, ..extra(name, max_hp, size, effects, point_bonus) }
}

/// An extra that is a shot (plus any effects of its own).
const fn shooting_extra(
    name: &'static str,
    max_hp: i32,
    size: i32,
    shot: NaturalRanged,
    effects: &'static [ExtraEffect],
    point_bonus: f32,
) -> PartDef {
    PartDef { ranged: Some(shot), ..extra(name, max_hp, size, effects, point_bonus) }
}

/// A shot: verb, damage, size, kind, range, charges, recharge, status.
#[allow(clippy::too_many_arguments)]
const fn oddity_shot(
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
        range: RangeDef { min: 1, max, falloff: 5.0 },
        charges,
        recharge,
        inflict,
    }
}

/// The part with an element.
const fn with_element(e: Element, d: PartDef) -> PartDef {
    PartDef { element: Some(e), ..d }
}

/// The part naturally armored, paying the armour bonus.
const fn with_armour(d: PartDef) -> PartDef {
    PartDef { armored: true, point_bonus: d.point_bonus + 0.5, ..d }
}

/// A body rooted on its core alone (no torso): the core (0), limbs on
/// it with their end pieces, then extras on the core.
fn core_body(ids: &mut IdGen, core: &'static PartDef, limbs: &[LimbSpec], extras: &[&'static PartDef]) -> Body {
    let mut spec = vec![(core, None, Lower)];
    spec.extend(limbs.iter().map(|(limb, _, pos)| (*limb, Some(0), *pos)));
    for (i, (_, end, pos)) in limbs.iter().enumerate() {
        if let Some(end) = end {
            spec.push((*end, Some(1 + i), *pos));
        }
    }
    spec.extend(extras.iter().map(|def| (*def, Some(0), Lower)));
    build(ids, &spec)
}

/// A head holding the torso.
const OD3_HEAD: &[Category] = &[S];
// A biteless head at tier 2 and up pays 0.25 (`point_bonus`) to reach the
// tier's lowest head price, 0.5 (docs/part-rules.md).
/// A head holding the torso and one extra.
const OD3_HEAD_X: &[Category] = &[S, X];
/// A head holding the torso and two extras.
const OD3_HEAD_XX: &[Category] = &[S, X, X];
/// A core with two extras and nothing else.
const OD3_CORE_XX: &[Category] = &[X, X];
/// A core with three extras.
const OD3_CORE_XXX: &[Category] = &[X, X, X];
/// A biped torso: a head slot, two arms, two legs and one extra.
const OD3_BIPED_X: &[Category] = &[H, L, L, L, L, X];
/// A biped torso with two extras.
const OD3_BIPED_XX: &[Category] = &[H, L, L, L, L, X, X];
/// A limbless torso with two extras (and two empty limb slots, the
/// minimum a low-tier torso has).
const OD3_BLOB_XX: &[Category] = &[H, L, L, X, X];
/// A limbless torso with three extras.
const OD3_BLOB_XXX: &[Category] = &[H, L, X, X, X];

// ======================================================================
// Tier 1
// ======================================================================

// ---- Animated broom: tier 1, size 2, neutral. Sweeps everything. ----

pub static BROOM_BINDING: PartDef = head("broom binding", OD3_HEAD_X, 4, 1, 4.0, 6, None);
pub static BROOM_HANDLE: PartDef = torso("broom handle", 8, 2, &[H, L, L, X], 20);
pub static BROOM_BRISTLE_LEG: PartDef = PartDef { slots: &[], ..leg("broom bristle limb", 3, 1, 16.0, 0.5) };
/// Torso extra: the bristles sweep every tile around it (low damage).
/// GUESS.
pub static BROOM_BRISTLES: PartDef =
    striking_extra("broom bristles", 2, 1, hit("sweep", 1, 1, 1, Blunt), &[Sweep], 1.0);
/// Head extra: dry straw. +15 speed; the bane follows the chart. GUESS.
pub static DRY_STRAW: PartDef = extra("dry straw", 2, 1, &[Speed(15.0), ElementBane(1)], 0.0);

/// Animated broom: one bristle limb, bristles that sweep, dry straw.
pub fn animated_broom(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BROOM_BINDING,
        &BROOM_HANDLE,
        &[(&BROOM_BRISTLE_LEG, None, Lower)],
        &[(&DRY_STRAW, 0), (&BROOM_BRISTLES, 1)],
    )
}

// ---- Dust devil: tier 1, size 2, neutral, earth. A whirl of grit. ----

pub static DUST_DEVIL_EYE: PartDef = head("dust devil eye", OD3_HEAD_X, 4, 1, 5.0, 8, hit("buffet", 1, 1, 1, Blunt));
pub static DUST_DEVIL_COLUMN: PartDef =
    with_element(Element::Earth, torso("dust devil column", 8, 2, &[H, L, L, X], 15));
/// One buffeting limb of wind and grit. GUESS.
pub static DUST_DEVIL_GUST: PartDef = PartDef {
    attack: hit("buffet", 1, 2, 1, Blunt),
    point_bonus: 0.5,
    ..oddity_arm("dust devil gust", 2, 1, 1.0, false)
};
/// Head extra: grit in the eyes of everything next to it. GUESS.
pub static BLINDING_GRIT: PartDef =
    with_element(Element::Earth, extra("blinding grit", 2, 1, &[Aura(1, Inflict::new(Blinded, 1, 1))], 0.0));
/// Torso extra (shared rule, hollow): a whirl with nothing in it, +2
/// evasion. GUESS.
pub static WHIRLING_HOLLOW: PartDef = extra("whirling hollow", 2, 1, &[Evasion(2.0), Hollow], 0.5);

/// Dust devil: one gust limb, blinding grit, a whirling hollow.
pub fn dust_devil(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &DUST_DEVIL_EYE,
        &DUST_DEVIL_COLUMN,
        &[(&DUST_DEVIL_GUST, None, Upper)],
        &[(&BLINDING_GRIT, 0), (&WHIRLING_HOLLOW, 1)],
    )
}

// ---- Green slime: tier 1, size 1, predator, water. Eats armour. ----

pub static GREEN_SLIME_NUCLEUS: PartDef =
    head("green slime nucleus", OD3_HEAD_X, 4, 1, 4.0, 5, hit("dissolve", 1, 2, 1, Blunt));
pub static GREEN_SLIME_BLOB: PartDef = with_element(Element::Water, torso("green slime blob", 8, 1, OD3_BLOB_XX, 20));
/// Head extra (corroding bite): each bite strips 1 protection. GUESS.
pub static CORRODING_SLIME: PartDef = extra("corroding slime", 1, 1, &[Corrode(1)], 0.5);
/// Torso extra: slick and hard for small things to strike; no poison
/// takes. GUESS.
pub static SLICK_MEMBRANE: PartDef = extra("slick membrane", 2, 1, &[SmallEvasion(2.0), PoisonProof], 0.0);

/// Green slime: a corroding nucleus in a slick blob.
pub fn green_slime(ids: &mut IdGen) -> Body {
    assemble(ids, &GREEN_SLIME_NUCLEUS, &GREEN_SLIME_BLOB, &[], &[(&CORRODING_SLIME, 0), (&SLICK_MEMBRANE, 1)])
}

// ---- Kodama: tier 1, size 1, prey, wood. A tiny tree spirit. ----

pub static KODAMA_FACE: PartDef = head("kodama face", OD3_HEAD_X, 4, 1, 4.0, 8, None);
pub static KODAMA_TRUNK: PartDef = with_element(Element::Wood, torso("kodama trunk", 7, 1, OD3_BIPED_X, 20));
pub static KODAMA_TWIG_ARM: PartDef = oddity_arm("kodama twig arm", 2, 1, 1.0, true);
pub static KODAMA_TWIG_HAND: PartDef = hand("kodama twig hand", 1, 1, hit("poke", 1, 1, 1, Blunt), 0.05, 1);
pub static KODAMA_ROOT_LEG: PartDef = leg("kodama root leg", 2, 1, 14.0, 0.4);
pub static KODAMA_ROOT_FOOT: PartDef = foot("kodama root foot", 1, 1, None, 0.05);
/// Head extra: it heals 1 every 5 turns, and the first hit makes it
/// rattle: enemies next to it may flee (40% a turn, 3 turns). GUESS.
pub static KODAMA_RATTLE: PartDef =
    extra("kodama rattle", 2, 1, &[RegenEvery(1, 5), ScreamWhenHit(Inflict::new(Frightened, 40, 3))], 0.0);

/// Kodama: two twig arms, two root legs, a rattle.
pub fn kodama(ids: &mut IdGen) -> Body {
    let arm = (&KODAMA_TWIG_ARM, Some(&KODAMA_TWIG_HAND), Upper);
    let leg = (&KODAMA_ROOT_LEG, Some(&KODAMA_ROOT_FOOT), Lower);
    assemble(ids, &KODAMA_FACE, &KODAMA_TRUNK, &[arm, arm, leg, leg], &[(&KODAMA_RATTLE, 0)])
}

// ---- Living candle: tier 1, size 1, neutral, fire. ----

/// Its flame scorches and may set the target burning. GUESS.
pub static CANDLE_FLAME: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(30))],
    ..with_element(Element::Fire, head("candle flame", OD3_HEAD, 3, 1, 5.0, 6, hit("scorch", 1, 2, 1, Blunt)))
};
pub static CANDLE_WAX_STUB: PartDef = torso("candle wax stub", 8, 1, OD3_BLOB_XX, 20);
/// Torso extra (shared rule, element-fed): fire feeds it; water douses
/// it (its bane, by the chart). GUESS.
pub static CANDLE_WICK: PartDef =
    with_element(Element::Fire, extra("candle wick", 2, 1, &[ElementFed, ElementBane(1)], 0.5));

/// Living candle: a flame on a wax stub, a wick that fire feeds.
pub fn living_candle(ids: &mut IdGen) -> Body {
    assemble(ids, &CANDLE_FLAME, &CANDLE_WAX_STUB, &[], &[(&CANDLE_WICK, 1)])
}

// ---- Puffball: tier 1, size 1, prey, wood. A cloud of spores. ----

pub static PUFFBALL_CAP: PartDef =
    with_element(Element::Wood, head("puffball cap", OD3_HEAD_X, 4, 1, 3.0, 5, hit("bump", 1, 1, 1, Blunt)));
pub static PUFFBALL_STALK: PartDef = torso("puffball stalk", 6, 1, OD3_BLOB_XX, 20);
/// Head extra: a struck puffball blinds its attacker (50%), and every 6
/// turns it puffs at everything next to it. GUESS: the snapshot's burst
/// "on death" is the existing timed Burst.
pub static PUFFBALL_SPORES: PartDef = extra(
    "puffball spores",
    2,
    1,
    &[OnStruck(Inflict::new(Blinded, 2, 2).with_chance(50)), Burst(1, 6, Inflict::new(Blinded, 2, 2).with_chance(50))],
    0.0,
);

/// Puffball: a cap full of spores on a stalk.
pub fn puffball(ids: &mut IdGen) -> Body {
    assemble(ids, &PUFFBALL_CAP, &PUFFBALL_STALK, &[], &[(&PUFFBALL_SPORES, 0)])
}

// ---- Shrieker: tier 1, size 2, prey, wood. No attack, just noise. ----

pub static SHRIEKER_CAP: PartDef = head("shrieker cap", OD3_HEAD_X, 5, 1, 3.0, 6, None);
pub static SHRIEKER_STALK: PartDef = with_element(Element::Wood, torso("shrieker stalk", 10, 2, OD3_BLOB_XX, 20));
/// Head extra: the first hit sets it shrieking (enemies next to it 40%
/// a turn to flee, 3 turns); it regrows 1 HP and is heard from 3 tiles
/// further. GUESS.
pub static SHRIEKING_GILLS: PartDef =
    extra("shrieking gills", 2, 1, &[ScreamWhenHit(Inflict::new(Frightened, 40, 3)), Regen(1), Conspicuous(3)], 0.0);

/// Shrieker: a tall mushroom with shrieking gills.
pub fn shrieker(ids: &mut IdGen) -> Body {
    assemble(ids, &SHRIEKER_CAP, &SHRIEKER_STALK, &[], &[(&SHRIEKING_GILLS, 0)])
}

// ---- Static mote: tier 1, size 1, neutral, lightning. ----

pub static STATIC_MOTE_SPARK: PartDef =
    with_element(Element::Lightning, head("static mote spark", OD3_CORE_XX, 5, 1, 5.0, 6, hit("zap", 1, 1, 1, Blunt)));
/// Core extra: a struck mote may stun its attacker (25%), and every 6
/// turns it discharges at everything next to it. GUESS (Burst, as for
/// the puffball).
pub static STATIC_CHARGE: PartDef = with_element(
    Element::Lightning,
    extra(
        "static charge",
        2,
        1,
        &[OnStruck(Inflict::new(Stun, 0, 1).with_chance(25)), Burst(1, 6, Inflict::new(Stun, 0, 1).with_chance(25))],
        0.0,
    ),
);
/// Core extra: it drifts out of the way of shots, +3 evasion vs ranged.
pub static DRIFTING_SPARK: PartDef = extra("drifting spark", 1, 1, &[RangedEvasion(3.0)], 0.0);

/// Static mote: a spark, its charge and its drift.
pub fn static_mote(ids: &mut IdGen) -> Body {
    core_body(ids, &STATIC_MOTE_SPARK, &[], &[&STATIC_CHARGE, &DRIFTING_SPARK])
}

// ---- Tin soldier: tier 1, size 1, neutral, metal. A wind-up toy. ----

pub static TIN_SOLDIER_HEAD: PartDef =
    with_element(Element::Metal, head("tin soldier head", OD3_HEAD, 3, 1, 5.0, 6, None));
/// Armour 1: a tin body.
pub static TIN_SOLDIER_BODY: PartDef =
    with_armour(with_element(Element::Metal, torso("tin soldier body", 7, 1, OD3_BIPED_X, 10)));
pub static TIN_ARM: PartDef = oddity_arm("tin arm", 2, 1, 1.0, true);
pub static TIN_HAND: PartDef = hand("tin hand", 1, 1, hit("punch", 1, 1, 1, Blunt), 0.05, 1);
/// The other hand ends in its pin-spear. GUESS.
pub static PIN_SPEAR_HAND: PartDef = hand("pin-spear hand", 1, 1, hit("jab", 1, 2, 1, Sharp), 0.05, 1);
pub static TIN_LEG: PartDef = leg("tin leg", 2, 1, 12.0, 0.3);
pub static TIN_FOOT: PartDef = foot("tin foot", 1, 1, None, 0.05);
/// Torso extra: it stops to rewind itself; read as the existing
/// Hesitate (15% a melee attack on it is lost while it whirs). GUESS.
pub static WIND_UP_KEY: PartDef = extra("wind-up key", 2, 1, &[Hesitate(15)], 0.5);

/// Tin soldier: a tin hand and a pin-spear hand, two legs, a key.
pub fn tin_soldier(ids: &mut IdGen) -> Body {
    let leg = (&TIN_LEG, Some(&TIN_FOOT), Lower);
    assemble(
        ids,
        &TIN_SOLDIER_HEAD,
        &TIN_SOLDIER_BODY,
        &[(&TIN_ARM, Some(&TIN_HAND), Upper), (&TIN_ARM, Some(&PIN_SPEAR_HAND), Upper), leg, leg],
        &[(&WIND_UP_KEY, 1)],
    )
}

// ---- Clockwork beetle (held): tier 1, size 1, neutral, metal. ----

pub static CLOCKWORK_BEETLE_HEAD: PartDef =
    head("clockwork beetle head", OD3_HEAD, 3, 1, 5.0, 6, hit("nip", 1, 2, 1, Sharp));
pub static CLOCKWORK_BEETLE_SHELL: PartDef =
    with_armour(with_element(Element::Metal, torso("clockwork beetle shell", 6, 1, &[H, L, L, L, L, X, X], 10)));
pub static CLOCKWORK_BEETLE_LEG: PartDef = PartDef { slots: &[], ..leg("clockwork beetle leg", 1, 1, 12.0, 0.3) };

/// Clockwork beetle: a brass shell on four legs, a beetle's wings and a
/// wind-up key (it stops to rewind itself).
pub fn clockwork_beetle(ids: &mut IdGen) -> Body {
    let leg = (&CLOCKWORK_BEETLE_LEG, None, Lower);
    assemble(
        ids,
        &CLOCKWORK_BEETLE_HEAD,
        &CLOCKWORK_BEETLE_SHELL,
        &[leg, leg, leg, leg],
        &[(&BEETLE_WINGS, 1), (&WIND_UP_KEY, 1)],
    )
}

// ---- Homunculus (held): tier 1, size 1, neutral. A sleepy bite. ----

pub static HOMUNCULUS_HEAD: PartDef = head("homunculus head", OD3_HEAD_X, 4, 1, 5.0, 8, hit("bite", 1, 2, 1, Sharp));
pub static HOMUNCULUS_TORSO: PartDef = torso("homunculus torso", 7, 1, OD3_BIPED_X, 20);
pub static HOMUNCULUS_ARM: PartDef = oddity_arm("homunculus arm", 2, 1, 1.0, true);
pub static HOMUNCULUS_HAND: PartDef = hand("homunculus hand", 1, 1, hit("scratch", 1, 1, 1, Sharp), 0.05, 1);
pub static HOMUNCULUS_LEG: PartDef = leg("homunculus leg", 2, 1, 14.0, 0.5);
pub static HOMUNCULUS_FOOT: PartDef = foot("homunculus foot", 1, 1, None, 0.05);
/// Head extra: alchemical spit; its bites may put the target to sleep
/// (20%, 2 turns). GUESS.
pub static SOPORIFIC_FANGS: PartDef =
    extra("soporific fangs", 1, 1, &[BiteInflict(Inflict::new(Sleep, 0, 2).with_chance(20))], 0.0);

/// Homunculus: a little person with a sleepy bite.
pub fn homunculus(ids: &mut IdGen) -> Body {
    let arm = (&HOMUNCULUS_ARM, Some(&HOMUNCULUS_HAND), Upper);
    let leg = (&HOMUNCULUS_LEG, Some(&HOMUNCULUS_FOOT), Lower);
    assemble(ids, &HOMUNCULUS_HEAD, &HOMUNCULUS_TORSO, &[arm, arm, leg, leg], &[(&SOPORIFIC_FANGS, 0)])
}

// ======================================================================
// Tier 2
// ======================================================================

// ---- Acid jelly: tier 2, size 2, predator, water. ----

pub static ACID_JELLY_NUCLEUS: PartDef =
    head("acid jelly nucleus", OD3_HEAD_X, 14, 1, 5.0, 6, hit("dissolve", 4, 7, 1, Blunt));
pub static ACID_JELLY_BODY: PartDef = with_element(Element::Water, torso("acid jelly body", 28, 2, OD3_BLOB_XX, 25));
/// Torso extra: it engulfs a size 1 creature whole, 2 a turn. GUESS.
pub static ACID_JELLY_GULLET: PartDef = striking_extra(
    "acid jelly gullet",
    3,
    1,
    hit("engulf", 8, 11, 1, Blunt),
    &[Swallow { damage: 2, max_size: 1 }],
    1.0,
);
/// Torso extra (shared rule, sticky hide): a limb that strikes it gets
/// stuck, 40% a turn to pull free. GUESS.
pub static STICKY_JELLY: PartDef = extra("sticky jelly", 3, 1, &[StickyHide(40), Speed(20.0)], 1.0);

/// Acid jelly: a corroding nucleus, a gullet that engulfs, sticky jelly.
pub fn acid_jelly(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ACID_JELLY_NUCLEUS,
        &ACID_JELLY_BODY,
        &[],
        &[(&CORRODING_SLIME, 0), (&ACID_JELLY_GULLET, 1), (&STICKY_JELLY, 1)],
    )
}

// ---- Lightning ball: tier 2, size 1, neutral, lightning. ----

pub static LIGHTNING_BALL_CORE: PartDef = with_element(
    Element::Lightning,
    head("lightning ball core", OD3_CORE_XX, 10, 1, 5.0, 8, hit("zap", 4, 7, 1, Blunt)),
);
/// Core extra: it leaps up to 3 tiles every 6 turns, and every 6 turns
/// it discharges at everything next to it (30% stun). GUESS: it does not
/// die after the burst.
pub static BALL_DISCHARGE: PartDef = with_element(
    Element::Lightning,
    striking_extra(
        "ball discharge",
        5,
        1,
        hit("jolt", 8, 11, 1, Blunt),
        &[Leap(3, 6), Burst(1, 6, Inflict::new(Stun, 0, 1).with_chance(30))],
        0.5,
    ),
);
/// Core extra (shared rule, element-fed): lightning feeds it; +6
/// evasion, +30 speed. GUESS.
pub static CRACKLING_SKIN: PartDef = extra("crackling skin", 5, 1, &[Evasion(6.0), Speed(30.0), ElementFed], 1.0);

/// Lightning ball: a drifting orb that leaps and discharges.
pub fn lightning_ball(ids: &mut IdGen) -> Body {
    core_body(ids, &LIGHTNING_BALL_CORE, &[], &[&BALL_DISCHARGE, &CRACKLING_SKIN])
}

// ---- Brass automaton: tier 2, size 3, neutral, metal. ----

pub static BRASS_AUTOMATON_HEAD: PartDef =
    with_element(Element::Metal, head("brass automaton head", OD3_HEAD, 8, 2, 5.0, 8, hit("butt", 3, 6, 2, Blunt)));
pub static BRASS_AUTOMATON_TORSO: PartDef =
    with_armour(with_element(Element::Metal, torso("brass automaton torso", 18, 3, OD3_BIPED_X, 25)));
pub static BRASS_ARM: PartDef = oddity_arm("brass arm", 5, 2, 1.5, true);
pub static BRASS_HAND: PartDef = hand("brass hand", 3, 2, hit("punch", 3, 5, 2, Blunt), 0.10, 2);
pub static BRASS_LEG: PartDef = leg("brass leg", 5, 2, 14.0, 0.4);
pub static BRASS_FOOT: PartDef = foot("brass foot", 2, 1, hit("kick", 2, 3, 1, Blunt), 0.10);
/// Torso extra: plating (hits on the torso deal 2 less), no blood or
/// poison in it; fire is its bane (by the chart, metal's). GUESS.
pub static BRASS_PLATING: PartDef = with_element(
    Element::Metal,
    extra("brass plates", 3, 1, &[TorsoArmour(2), PoisonProof, BleedProof, ElementBane(1)], 0.5),
);

/// Brass automaton: two hands that can wield, two legs, plating.
pub fn brass_automaton(ids: &mut IdGen) -> Body {
    let arm = (&BRASS_ARM, Some(&BRASS_HAND), Upper);
    let leg = (&BRASS_LEG, Some(&BRASS_FOOT), Lower);
    assemble(ids, &BRASS_AUTOMATON_HEAD, &BRASS_AUTOMATON_TORSO, &[arm, arm, leg, leg], &[(&BRASS_PLATING, 1)])
}

// ---- Dancing sword: tier 2, size 1, neutral, metal. ----

pub static DANCING_SWORD_BLADE: PartDef = with_armour(with_element(
    Element::Metal,
    head("dancing sword blade", OD3_CORE_XX, 10, 1, 5.0, 8, hit("slash", 4, 7, 1, Sharp)),
));
/// Core extra: a thrusting edge; +4 evasion, +2 accuracy, +30 speed.
/// GUESS.
pub static FLICKERING_EDGE: PartDef = striking_extra(
    "flickering edge",
    4,
    1,
    hit("thrust", 9, 12, 1, Sharp),
    &[Evasion(4.0), Accuracy(2.0), Speed(30.0)],
    1.5,
);
/// Core extra (shared rule, hollow; mimicry): nothing inside it, and
/// lying still it looks like a sword. GUESS.
pub static STILL_HILT: PartDef = extra("still hilt", 4, 1, &[Hollow, Mimicry], 0.5);

/// Dancing sword: a flying (armored) blade, nothing more.
pub fn dancing_sword(ids: &mut IdGen) -> Body {
    core_body(ids, &DANCING_SWORD_BLADE, &[], &[&FLICKERING_EDGE, &STILL_HILT])
}

// ---- Giant flytrap: tier 2, size 3, predator, wood. No legs. ----

pub static FLYTRAP_BUD: PartDef = PartDef { point_bonus: 0.25, ..head("flytrap bud", OD3_HEAD, 15, 1, 5.0, 6, None) };
pub static FLYTRAP_ROSETTE: PartDef =
    with_element(Element::Wood, torso("flytrap rosette", 24, 3, &[H, L, L, X, X, X], 40));
/// A snapping jaw-leaf: its bite holds the target. GUESS.
pub static FLYTRAP_JAW: PartDef =
    striking_extra("flytrap jaw", 5, 1, hit("snap", 10, 13, 1, Sharp), &[Grab { damage: 0 }], 0.5);
/// Torso extra: nectar heals 2 for each kill or part torn off; it snaps
/// fast (+25 speed); metal is its bane (by the chart). GUESS.
pub static DIGESTIVE_NECTAR: PartDef = extra("digestive nectar", 3, 1, &[Feed(2), Speed(25.0), ElementBane(1)], 1.5);

/// Giant flytrap: two snapping jaws on a legless rosette.
pub fn giant_flytrap(ids: &mut IdGen) -> Body {
    assemble(ids, &FLYTRAP_BUD, &FLYTRAP_ROSETTE, &[], &[(&FLYTRAP_JAW, 1), (&FLYTRAP_JAW, 1), (&DIGESTIVE_NECTAR, 1)])
}

// ---- Hand of glory: tier 2, size 1, neutral, fire. ----

/// A severed hand: the palm is its core, its fingers hold a weapon.
pub static GLORY_PALM: PartDef =
    with_element(Element::Fire, head("glory palm", &[L, L, X, X], 15, 1, 5.0, 6, hit("clutch", 3, 5, 1, Blunt)));
pub static GLORY_FINGER: PartDef = PartDef { slots: &[], ..leg("glory finger", 7, 1, 14.0, 0.5) };
/// Core extra: burning fingertips: every 5 turns, enemies next to it may
/// fall asleep (25%, 2 turns). GUESS: the snapshot's sleep aura is a
/// timed Burst (an aura of sleep would never wake).
pub static BURNING_FINGERTIPS: PartDef = with_element(
    Element::Fire,
    extra("burning fingertips", 5, 1, &[Burst(1, 5, Inflict::new(Sleep, 0, 2).with_chance(25)), ElementBane(1)], 0.0),
);
/// Core extra: it holds gear like a hand. GUESS.
pub static GLORY_GRIP: PartDef =
    PartDef { grip: 1, ..striking_extra("glory grip", 5, 1, hit("claw", 7, 10, 1, Sharp), &[Hand], 0.0) };

/// Hand of glory: a palm scuttling on two fingers, burning fingertips.
pub fn hand_of_glory(ids: &mut IdGen) -> Body {
    let leg = (&GLORY_FINGER, None, Lower);
    core_body(ids, &GLORY_PALM, &[leg, leg], &[&BURNING_FINGERTIPS, &GLORY_GRIP])
}

// ---- Poppet: tier 2, size 1, neutral. A pin-stuck doll. ----

pub static POPPET_HEAD: PartDef =
    PartDef { point_bonus: 0.25, ..head("poppet button head", &[L, L, X, X, X], 15, 1, 5.0, 6, None) };
pub static POPPET_PIN_ARM: PartDef = PartDef {
    attack: hit("prick", 6, 9, 1, Sharp),
    point_bonus: 0.5,
    ..oddity_arm("poppet pin arm", 8, 1, 1.0, false)
};
/// Core extra: pins sticking out of it: melee attackers take 1. GUESS.
pub static POPPET_PINS: PartDef = extra("poppet pins", 5, 1, &[Thorns { damage: 1, sharp: false }, Speed(20.0)], 0.5);
/// Core extra: a loose stuffing pouch that takes one hit and drops off.
pub static STUFFING_POUCH: PartDef = extra("stuffing pouch", 5, 1, &[Decoy], 0.5);

/// Poppet: a cloth doll with two pin arms and the zombie's hungry
/// stitches.
pub fn poppet(ids: &mut IdGen) -> Body {
    let arm = (&POPPET_PIN_ARM, None, Upper);
    core_body(ids, &POPPET_HEAD, &[arm, arm], &[&POPPET_PINS, &STUFFING_POUCH, &HUNGRY_STITCHES])
}

// ---- Rime wisp: tier 2, size 1, neutral, water. ----

pub static RIME_WISP_LIGHT: PartDef =
    with_element(Element::Water, head("rime wisp light", OD3_CORE_XXX, 15, 1, 5.0, 8, hit("chill", 3, 6, 1, Blunt)));
/// Core extra: frost spit, 3 tiles, two charges, freezing. GUESS.
pub static RIME_GLAND: PartDef = with_element(
    Element::Water,
    shooting_extra(
        "rime gland",
        5,
        1,
        oddity_shot("spit", (1, 2), 1, Elemental, 3, 2, 6, Some(Inflict::new(Freezing, 1, 3))),
        &[],
        0.0,
    ),
);
/// Core extra: a freezing chill next to it. GUESS.
pub static RIME_CHILL: PartDef = with_element(
    Element::Water,
    striking_extra(
        "rime chill",
        5,
        1,
        hit("frostbite", 7, 10, 1, Blunt),
        &[Aura(1, Inflict::new(Freezing, 1, 1))],
        0.5,
    ),
);
/// Core extra (shared rule, hollow): pale light and nothing else, +4
/// evasion, +30 speed. GUESS.
pub static PALE_HOLLOW: PartDef = extra("pale hollow", 5, 1, &[Evasion(4.0), Speed(30.0), Hollow], 1.0);

/// Rime wisp: a pale light that spits frost.
pub fn rime_wisp(ids: &mut IdGen) -> Body {
    core_body(ids, &RIME_WISP_LIGHT, &[], &[&RIME_GLAND, &RIME_CHILL, &PALE_HOLLOW])
}

// ---- Scarecrow: tier 2, size 3, neutral. A straw man with a sickle. ----

pub static SCARECROW_SACK_HEAD: PartDef = PartDef {
    point_bonus: 0.25,
    ..head("scarecrow sack head", OD3_HEAD_X, 15, 2, 5.0, 8, hit("butt", 3, 6, 2, Blunt))
};
pub static SCARECROW_TORSO: PartDef = torso("scarecrow straw torso", 28, 3, &[H, L, L, L, X, X], 35);
pub static SCARECROW_ARM: PartDef = oddity_arm("scarecrow stick arm", 4, 2, 1.0, true);
pub static SCARECROW_HAND: PartDef = hand("scarecrow straw hand", 2, 1, hit("swipe", 2, 4, 1, Blunt), 0.05, 1);
/// One hand holds its sickle. GUESS.
pub static SICKLE_HAND: PartDef = hand("sickle hand", 2, 1, hit("reap", 3, 5, 1, Sharp), 0.05, 1);
/// It stands on a single post. GUESS.
pub static SCARECROW_POST: PartDef = leg("scarecrow post", 5, 2, 20.0, 0.2);
pub static SCARECROW_POST_FOOT: PartDef = foot("scarecrow post foot", 2, 1, None, 0.05);
/// Head extra: a stare that frightens (enemies within 2 tiles 20% a
/// turn). GUESS.
pub static SCARECROW_STARE: PartDef = extra("scarecrow stare", 2, 1, &[Aura(2, Inflict::new(Frightened, 20, 1))], 0.0);
/// Torso extra (mimicry): standing still it passes for a harmless post,
/// and up close its straw flails; fire is its bane (data: it follows the chart). GUESS.
pub static STILL_STRAW: PartDef =
    striking_extra("still straw", 4, 1, hit("flail", 6, 9, 1, Blunt), &[Mimicry, ElementBane(1)], 0.0);

/// Scarecrow: a sickle hand, a straw hand, one post.
pub fn scarecrow(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SCARECROW_SACK_HEAD,
        &SCARECROW_TORSO,
        &[
            (&SCARECROW_ARM, Some(&SCARECROW_HAND), Upper),
            (&SCARECROW_ARM, Some(&SICKLE_HAND), Upper),
            (&SCARECROW_POST, Some(&SCARECROW_POST_FOOT), Lower),
        ],
        &[(&SCARECROW_STARE, 0), (&STILL_STRAW, 1)],
    )
}

// ---- Strangle vine: tier 2, size 2, predator, wood. ----

pub static STRANGLE_VINE_BUD: PartDef =
    PartDef { point_bonus: 0.25, ..head("strangle vine bud", OD3_HEAD_X, 14, 1, 5.0, 6, None) };
pub static STRANGLE_VINE_ROOTS: PartDef =
    with_element(Element::Wood, torso("strangle vine roots", 20, 2, &[H, L, L, L, X], 25));
/// A creeping tendril: its lash holds. GUESS.
pub static STRANGLE_TENDRIL: PartDef = PartDef {
    attack: hit("lash", 6, 8, 1, Blunt),
    extra: &[Grab { damage: 1 }],
    point_bonus: 0.5,
    ..oddity_arm("strangle tendril", 4, 1, 1.0, false)
};
/// Head extra (tongue pull): a tendril shot to 3 tiles drags the target
/// in, every 4 turns; +1 grip; regrows 1. GUESS.
pub static REACHING_TENDRIL: PartDef = PartDef {
    ranged: Some(oddity_shot("lash", (1, 1), 1, Blunt, 3, 1, 4, None)),
    ..extra("reaching tendril", 2, 1, &[TonguePull(3), Grip(1), Regen(1), Speed(20.0)], 1.0)
};

/// Strangle vine: three tendrils, one that reaches.
pub fn strangle_vine(ids: &mut IdGen) -> Body {
    let t = (&STRANGLE_TENDRIL, None, Upper);
    assemble(ids, &STRANGLE_VINE_BUD, &STRANGLE_VINE_ROOTS, &[t, t, t], &[(&REACHING_TENDRIL, 0)])
}

// ---- Animated shield: tier 2, size 2, neutral, metal. ----

pub static SHIELD_BOSS: PartDef =
    with_element(Element::Metal, head("shield boss", OD3_HEAD_X, 11, 1, 5.0, 6, hit("bash", 4, 6, 1, Blunt)));
/// Armour 2 with the face. GUESS.
pub static SHIELD_FACE: PartDef =
    with_armour(with_element(Element::Metal, torso("shield face", 21, 2, &[H, L, L, X, X], 35)));
/// Head extra: its bash knocks the target back. GUESS.
pub static SHIELD_RIM: PartDef = striking_extra("shield rim", 3, 1, hit("bash", 4, 6, 1, Blunt), &[Knockback(1)], 0.5);
/// Torso extra: +1 armour (with the armored face: 2) and +10% redirect.
pub static SHIELD_STRAPS: PartDef = extra("shield straps", 3, 1, &[Armour(1), Redirect(10)], 1.0);

/// Animated shield: a boss, a rim that bashes, straps.
pub fn animated_shield(ids: &mut IdGen) -> Body {
    assemble(ids, &SHIELD_BOSS, &SHIELD_FACE, &[], &[(&SHIELD_RIM, 0), (&SHIELD_STRAPS, 1)])
}

// ---- Ember sprite (held): tier 2, size 1, neutral, fire. ----

pub static EMBER_SPRITE_FLAME: PartDef =
    with_element(Element::Fire, head("ember sprite flame", OD3_CORE_XX, 15, 1, 5.0, 8, hit("singe", 4, 6, 1, Blunt)));
/// Core extra (shared rule, element-fed): fire heals it. GUESS.
pub static EMBER_HEART: PartDef =
    with_element(Element::Fire, extra("ember sprite heart", 5, 1, &[ElementFed, Evasion(5.0), Speed(30.0)], 1.0));
/// Core extra: everything next to it burns (1 a turn). GUESS.
pub static EMBER_HALO: PartDef = with_element(
    Element::Fire,
    striking_extra("ember halo", 5, 1, hit("flare", 11, 14, 1, Blunt), &[Aura(1, Inflict::new(Burning, 1, 1))], 0.5),
);

/// Ember sprite: a little flame with a burning halo.
pub fn ember_sprite(ids: &mut IdGen) -> Body {
    core_body(ids, &EMBER_SPRITE_FLAME, &[], &[&EMBER_HEART, &EMBER_HALO])
}

// ======================================================================
// Tier 3
// ======================================================================

// ---- Animated cauldron: tier 3, size 2, neutral, fire. ----

pub static CAULDRON_LID: PartDef = head("cauldron lid", OD3_HEAD, 10, 1, 5.0, 6, hit("clang", 3, 5, 1, Blunt));
/// An iron pot (armour 2 with its hollow). GUESS.
pub static CAULDRON_POT: PartDef =
    with_armour(with_element(Element::Fire, torso("cauldron pot", 22, 2, &[H, L, L, L, X, X], 25)));
pub static CAULDRON_LEG: PartDef = leg("cauldron stubby leg", 4, 1, 12.0, 0.2);
pub static CAULDRON_FOOT: PartDef = foot("cauldron foot", 2, 1, hit("kick", 2, 3, 1, Blunt), 0.10);
/// Torso extra: boiling spit, 3 tiles, three charges, burning. GUESS.
pub static BOILING_SPOUT: PartDef = with_element(
    Element::Fire,
    shooting_extra(
        "boiling spout",
        3,
        1,
        oddity_shot("spit", (1, 3), 1, Elemental, 3, 2, 6, Some(Inflict::new(Burning, 1, 3))),
        &[],
        0.0,
    ),
);
/// Torso extra (shared rule, hollow): nothing inside but the brew; +1
/// armour; water is its bane (by the chart). GUESS.
pub static IRON_HOLLOW: PartDef = extra("iron hollow", 3, 1, &[Hollow, Armour(1), ElementBane(1)], 1.0);

/// Animated cauldron: a pot on three stubby legs that spits its brew.
pub fn animated_cauldron(ids: &mut IdGen) -> Body {
    let leg = (&CAULDRON_LEG, Some(&CAULDRON_FOOT), Lower);
    assemble(ids, &CAULDRON_LID, &CAULDRON_POT, &[leg, leg, leg], &[(&BOILING_SPOUT, 1), (&IRON_HOLLOW, 1)])
}

// ---- Brazen head: tier 3, size 2, neutral, metal. Intelligent. ----

/// A talking brass head, intelligence 12 (tier 3 behaviours, loner or
/// guardian only); it hops about on its own. Armored brass. GUESS.
pub static BRAZEN_HEAD: PartDef = PartDef {
    intelligence: DRAGON_INTELLIGENCE,
    ..with_armour(with_element(
        Element::Metal,
        head("brazen head", &[X, X, X, X], 11, 2, 5.0, 10, hit("bite", 4, 7, 1, Sharp)),
    ))
};
/// Core extra: a lightning bolt, 5 tiles, two charges, 40% to stun.
/// GUESS.
pub static BRAZEN_BOLT: PartDef = with_element(
    Element::Lightning,
    shooting_extra(
        "brazen bolt",
        5,
        1,
        oddity_shot("bolt", (2, 4), 1, Elemental, 5, 2, 8, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
        &[],
        0.0,
    ),
);
/// Core extra (shared rule, telekinesis): flings loose things within 4
/// tiles. GUESS.
pub static BRAZEN_WILL: PartDef = extra("brazen will", 5, 1, &[Telekinesis(4)], 1.0);
/// Core extra: far-seeing eyes (+3 vision) and +1 armour. GUESS.
pub static BRAZEN_EYES: PartDef = extra("brazen eyes", 5, 1, &[Vision(3), Armour(1)], 1.0);
/// Core extra: a spring it hops and butts with (+30 speed). GUESS.
pub static BRAZEN_COIL: PartDef = striking_extra("brazen coil", 5, 1, hit("butt", 6, 9, 1, Blunt), &[Speed(30.0)], 0.5);

/// Brazen head: a head and nothing else, a bolt, a will, eyes and a
/// spring.
pub fn brazen_head(ids: &mut IdGen) -> Body {
    core_body(ids, &BRAZEN_HEAD, &[], &[&BRAZEN_BOLT, &BRAZEN_WILL, &BRAZEN_EYES, &BRAZEN_COIL])
}

// ---- Cinder slime: tier 3, size 2, predator, fire. ----

/// Its searing touch may set the target burning. GUESS.
pub static CINDER_SLIME_CORE: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 3).with_chance(40))],
    ..with_element(Element::Fire, head("cinder slime core", OD3_HEAD, 12, 1, 5.0, 6, hit("sear", 4, 7, 1, Blunt)))
};
pub static CINDER_SLIME_BODY: PartDef =
    with_element(Element::Fire, torso("cinder slime body", 30, 2, OD3_BLOB_XXX, 25));
/// Torso extra (shared rule, element-fed): fire heals it; melee
/// attackers may burn (50%). GUESS.
pub static SMOULDERING_SKIN: PartDef = with_element(
    Element::Fire,
    extra("smouldering skin", 3, 1, &[OnStruck(Inflict::new(Burning, 1, 2).with_chance(50)), ElementFed], 0.5),
);
/// Torso extra: every 6 turns it flares at everything next to it (the
/// snapshot's burst on death, as a timed Burst). GUESS.
pub static CINDER_FLARE: PartDef = with_element(
    Element::Fire,
    striking_extra(
        "cinder flare",
        2,
        1,
        hit("lash", 12, 15, 1, Blunt),
        &[Burst(1, 6, Inflict::new(Burning, 1, 2)), Speed(20.0)],
        0.5,
    ),
);

/// Cinder slime: a searing core, smouldering skin, flares.
pub fn cinder_slime(ids: &mut IdGen) -> Body {
    assemble(ids, &CINDER_SLIME_CORE, &CINDER_SLIME_BODY, &[], &[(&SMOULDERING_SKIN, 1), (&CINDER_FLARE, 1)])
}

// ---- Fairy ring: tier 3, size 3, neutral, wood. ----

pub static FAIRY_RING_HEART: PartDef = head("fairy ring heart", OD3_HEAD, 18, 1, 5.0, 6, None);
pub static FAIRY_RING_CIRCLE: PartDef =
    with_element(Element::Wood, torso("fairy ring circle", 28, 3, &[H, X, X, X, X], 40));
/// The caps smother whatever stands in the ring. GUESS.
pub static RING_CAPS: PartDef = striking_extra("ring caps", 4, 1, hit("smother", 9, 12, 1, Blunt), &[], 0.5);
/// Torso extra: every 5 turns, enemies next to it may fall asleep (30%,
/// 2 turns): the snapshot's sleep aura as a timed Burst. GUESS.
pub static DROWSY_SPORES: PartDef =
    extra("drowsy spores", 2, 1, &[Burst(1, 5, Inflict::new(Sleep, 0, 2).with_chance(30))], 0.0);
/// Torso extra: it feeds (2 per kill or part torn off) and regrows 2;
/// it spreads fast (+25 speed); its bane follows the chart. GUESS.
pub static RING_MYCELIUM: PartDef =
    extra("ring mycelium", 4, 1, &[Feed(2), Regen(2), Speed(25.0), ElementBane(1)], 1.5);

/// Fairy ring: caps, drowsy spores and mycelium round a heart.
pub fn fairy_ring(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &FAIRY_RING_HEART,
        &FAIRY_RING_CIRCLE,
        &[],
        &[(&RING_CAPS, 1), (&RING_CAPS, 1), (&DROWSY_SPORES, 1), (&RING_MYCELIUM, 1)],
    )
}

// ---- Flesh golem: tier 3, size 3, neutral. ----

pub static FLESH_GOLEM_HEAD: PartDef =
    head("flesh golem head", OD3_HEAD, 12, 2, 5.0, 8, hit("headbutt", 3, 6, 2, Blunt));
pub static FLESH_GOLEM_TORSO: PartDef = torso("flesh golem torso", 28, 3, OD3_BIPED_XX, 25);
pub static FLESH_GOLEM_ARM: PartDef = oddity_arm("flesh golem arm", 6, 2, 1.0, true);
pub static FLESH_GOLEM_FIST: PartDef = hand("flesh golem fist", 4, 2, hit("pound", 3, 7, 2, Blunt), 0.10, 1);
pub static FLESH_GOLEM_LEG: PartDef = leg("flesh golem leg", 6, 2, 13.0, 0.3);
pub static FLESH_GOLEM_FOOT: PartDef = foot("flesh golem foot", 3, 1, None, 0.10);
/// Torso extra (shared rule, element-fed): a galvanic heart that
/// lightning feeds (Lightning 1, so the rule has an affinity to read);
/// its bane follows the chart. GUESS.
pub static GALVANIC_HEART: PartDef =
    with_element(Element::Lightning, extra("galvanic heart", 3, 1, &[ElementFed, ElementBane(1)], 0.5));

/// Flesh golem: two big fists, hungry stitches, a galvanic heart.
pub fn flesh_golem(ids: &mut IdGen) -> Body {
    let arm = (&FLESH_GOLEM_ARM, Some(&FLESH_GOLEM_FIST), Upper);
    let leg = (&FLESH_GOLEM_LEG, Some(&FLESH_GOLEM_FOOT), Lower);
    assemble(
        ids,
        &FLESH_GOLEM_HEAD,
        &FLESH_GOLEM_TORSO,
        &[arm, arm, leg, leg],
        &[(&HUNGRY_STITCHES, 1), (&GALVANIC_HEART, 1)],
    )
}

// ---- Green man: tier 3, size 3, neutral, wood. ----

pub static GREEN_MAN_FACE: PartDef =
    with_element(Element::Wood, head("green man leaf face", OD3_HEAD_X, 12, 2, 5.0, 8, hit("butt", 3, 5, 2, Blunt)));
pub static GREEN_MAN_TORSO: PartDef = with_element(Element::Wood, torso("green man torso", 26, 3, OD3_BIPED_X, 25));
pub static GREEN_MAN_ARM: PartDef = oddity_arm("green man branch arm", 6, 2, 1.0, true);
pub static GREEN_MAN_HAND: PartDef = hand("green man twig hand", 3, 1, hit("swipe", 3, 7, 1, Blunt), 0.10, 2);
pub static GREEN_MAN_LEG: PartDef = leg("green man root leg", 6, 2, 14.0, 0.4);
pub static GREEN_MAN_FOOT: PartDef = foot("green man root foot", 2, 1, hit("kick", 2, 4, 1, Blunt), 0.10);
/// Head extra (shared rule, element-fed): wood heals it; it heals 2
/// every 3 turns and grips harder. GUESS: the snapshot's Flourishing aura
/// on allies has no rule (auras only reach foes), so it flourishes
/// itself.
pub static LEAF_CROWN: PartDef = extra("leaf crown", 3, 1, &[RegenEvery(2, 3), Grip(1), ElementFed], 1.0);

/// Green man: branch arms, root legs, a leaf crown.
pub fn green_man(ids: &mut IdGen) -> Body {
    let arm = (&GREEN_MAN_ARM, Some(&GREEN_MAN_HAND), Upper);
    let leg = (&GREEN_MAN_LEG, Some(&GREEN_MAN_FOOT), Lower);
    assemble(ids, &GREEN_MAN_FACE, &GREEN_MAN_TORSO, &[arm, arm, leg, leg], &[(&LEAF_CROWN, 0)])
}

// ---- Ittan-momen: tier 3, size 2, predator. A flying strip of cloth. ----

pub static ITTAN_MOMEN_FOLD: PartDef = head("ittan-momen fold", OD3_HEAD, 14, 1, 5.0, 8, hit("flick", 4, 7, 1, Blunt));
pub static ITTAN_MOMEN_STRIP: PartDef = torso("ittan-momen strip", 28, 2, &[H, X, X], 25);
/// Torso extra (shared rule, snatch): it wraps a target (2 a turn,
/// blinded) and may carry a size 3 or smaller one off. GUESS.
pub static SMOTHERING_CLOTH: PartDef = striking_extra(
    "smothering cloth",
    4,
    1,
    hit("wrap", 11, 14, 1, Blunt),
    &[Grab { damage: 2 }, StrikeInflict(Inflict::new(Blinded, 2, 2)), Snatch(3)],
    1.0,
);
/// Torso extra (shared rule, hollow): nothing inside the cloth; +2
/// evasion, +15 speed; its bane follows the chart. GUESS.
pub static FLUTTERING_HOLLOW: PartDef =
    extra("fluttering hollow", 3, 1, &[Evasion(2.0), Speed(15.0), Hollow, ElementBane(1)], 1.0);

/// Ittan-momen: a strip of cloth that wraps and flies.
pub fn ittan_momen(ids: &mut IdGen) -> Body {
    assemble(ids, &ITTAN_MOMEN_FOLD, &ITTAN_MOMEN_STRIP, &[], &[(&SMOTHERING_CLOTH, 1), (&FLUTTERING_HOLLOW, 1)])
}

// ---- Quicksilver ooze: tier 3, size 2, predator, metal. Splits. ----

pub static QUICKSILVER_NUCLEUS: PartDef =
    head("quicksilver nucleus", OD3_HEAD_X, 15, 1, 5.0, 6, hit("dissolve", 4, 7, 1, Blunt));
pub static QUICKSILVER_BODY: PartDef = with_element(Element::Metal, torso("quicksilver body", 29, 2, OD3_BLOB_XX, 25));
/// Torso extra (new rule, split): a sharp hit above half health splits
/// it in two; +2 evasion. GUESS.
pub static QUICKSILVER_SHEEN: PartDef =
    striking_extra("quicksilver sheen", 3, 1, hit("lash", 8, 11, 1, Blunt), &[Split, Evasion(2.0), Speed(20.0)], 1.5);

/// Quicksilver ooze: a corroding nucleus in liquid metal that splits.
pub fn quicksilver_ooze(ids: &mut IdGen) -> Body {
    assemble(ids, &QUICKSILVER_NUCLEUS, &QUICKSILVER_BODY, &[], &[(&CORRODING_SLIME, 0), (&QUICKSILVER_SHEEN, 1)])
}

// ---- Thundercloud: tier 3, size 3, neutral, lightning. ----

pub static THUNDERCLOUD_HEART: PartDef =
    head("thundercloud heart", OD3_HEAD, 15, 1, 5.0, 8, hit("crackle", 4, 7, 1, Blunt));
pub static THUNDERCLOUD_MASS: PartDef =
    with_element(Element::Lightning, torso("thundercloud mass", 32, 3, &[H, X, X, X], 25));
/// Torso extra: a lightning bolt, 4 tiles, three charges, back every 6
/// turns, 30% to stun. GUESS.
pub static THUNDERCLOUD_BOLT: PartDef = with_element(
    Element::Lightning,
    shooting_extra(
        "thundercloud bolt",
        3,
        1,
        oddity_shot("bolt", (1, 3), 1, Elemental, 4, 2, 6, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
        &[],
        0.0,
    ),
);
/// Torso extra (shared rule, hollow): a cloud, +3 evasion vs ranged.
pub static CLOUD_HOLLOW: PartDef = extra("cloud hollow", 3, 1, &[Hollow, RangedEvasion(3.0), Speed(20.0)], 1.0);
/// Torso extra: every 8 turns it thunders at everything within 2 tiles
/// (25% stun): the snapshot's burst on death, as a timed Burst. GUESS.
pub static THUNDERCLAP: PartDef = with_element(
    Element::Lightning,
    striking_extra(
        "thunderclap",
        2,
        1,
        hit("zap", 13, 16, 1, Blunt),
        &[Burst(2, 8, Inflict::new(Stun, 0, 1).with_chance(25))],
        0.5,
    ),
);

/// Thundercloud: a black cloud with a bolt and a thunderclap.
pub fn thundercloud(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &THUNDERCLOUD_HEART,
        &THUNDERCLOUD_MASS,
        &[],
        &[(&THUNDERCLOUD_BOLT, 1), (&CLOUD_HOLLOW, 1), (&THUNDERCLAP, 1)],
    )
}

// ---- Crystal crawler: tier 3, size 2, neutral, earth. ----

pub static CRYSTAL_CRAWLER_HEAD: PartDef =
    head("crystal crawler head", OD3_HEAD, 10, 1, 5.0, 8, hit("bite", 3, 6, 1, Sharp));
pub static QUARTZ_BODY: PartDef =
    with_armour(with_element(Element::Earth, torso("quartz body", 22, 2, &[H, L, L, L, L, L, L, X], 25)));
pub static QUARTZ_LEG: PartDef = PartDef { slots: &[], ..leg("quartz leg", 3, 1, 12.0, 0.3) };
/// Torso extra: its facets glare (melee attackers 40% blinded), +1
/// armour, but it chips (hits on it deal 2 more). GUESS.
pub static GLARING_FACETS: PartDef = with_element(
    Element::Earth,
    striking_extra(
        "glaring facets",
        3,
        1,
        hit("slash", 1, 3, 1, Sharp),
        &[OnStruck(Inflict::new(Blinded, 2, 2).with_chance(40)), Armour(1), Fragile(2)],
        0.5,
    ),
);

/// Crystal crawler: six quartz legs and glaring facets.
pub fn crystal_crawler(ids: &mut IdGen) -> Body {
    let leg = (&QUARTZ_LEG, None, Lower);
    assemble(ids, &CRYSTAL_CRAWLER_HEAD, &QUARTZ_BODY, &[leg, leg, leg, leg, leg, leg], &[(&GLARING_FACETS, 1)])
}

// ---- Spore cloud: tier 3, size 2, neutral, wood. ----

pub static SPORE_CLOUD_HEART: PartDef =
    head("spore cloud heart", OD3_HEAD, 15, 1, 5.0, 6, hit("smother", 4, 7, 1, Blunt));
pub static SPORE_CLOUD_HAZE: PartDef = with_element(Element::Wood, torso("spore cloud haze", 28, 2, &[H, X, X, X], 25));
/// Torso extra (shared rule, hollow): a haze, +3 evasion vs ranged.
pub static HAZE_HOLLOW: PartDef = extra("haze hollow", 3, 1, &[Hollow, RangedEvasion(3.0), Speed(20.0)], 1.0);
/// Torso extra: every 6 turns it puffs poison at everything within 2
/// tiles (the snapshot's burst on death, as a timed Burst). GUESS.
pub static SPORE_PUFF: PartDef =
    striking_extra("spore puff", 2, 1, hit("choke", 11, 14, 1, Blunt), &[Burst(2, 6, Inflict::new(Poison, 1, 3))], 0.5);

/// Spore cloud: a haze with the blight breath (poison next to it) and
/// puffs of spores.
pub fn spore_cloud(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SPORE_CLOUD_HEART,
        &SPORE_CLOUD_HAZE,
        &[],
        &[(&BLIGHT_BREATH, 1), (&HAZE_HOLLOW, 1), (&SPORE_PUFF, 1)],
    )
}

// ---- Tumbleweed horror: tier 3, size 3, predator, wood. ----

pub static TUMBLEWEED_CORE: PartDef = head("tumbleweed core", OD3_HEAD, 12, 1, 5.0, 8, hit("prick", 3, 5, 1, Sharp));
pub static TUMBLEWEED_BALL: PartDef = with_element(Element::Wood, torso("tumbleweed ball", 29, 3, &[H, X, X], 25));
/// Torso extra: thorny brush, attackers take 2 sharp; it snaps easily
/// (hits on it deal 2 more). GUESS.
pub static THORNY_BRUSH: PartDef = extra("thorny brush", 3, 1, &[Thorns { damage: 2, sharp: true }, Fragile(2)], 0.5);
/// Torso extra: it rolls (+30 speed) and rams; a charge hits 3 harder.
/// GUESS.
pub static ROLLING_RAM: PartDef =
    striking_extra("rolling ram", 4, 1, hit("ram", 3, 6, 1, Blunt), &[Charge(3), Speed(30.0)], 1.5);

/// Tumbleweed horror: a rolling ball of thorns.
pub fn tumbleweed_horror(ids: &mut IdGen) -> Body {
    assemble(ids, &TUMBLEWEED_CORE, &TUMBLEWEED_BALL, &[], &[(&THORNY_BRUSH, 1), (&ROLLING_RAM, 1)])
}

// ---- Wax effigy: tier 3, size 3, neutral, fire. ----

pub static WAX_EFFIGY_HEAD: PartDef = head("wax effigy head", OD3_HEAD, 12, 2, 5.0, 8, hit("butt", 3, 5, 2, Blunt));
pub static WAX_EFFIGY_TORSO: PartDef = with_element(Element::Fire, torso("wax effigy torso", 24, 3, OD3_BIPED_X, 25));
pub static WAX_ARM: PartDef = oddity_arm("wax arm", 6, 2, 1.0, true);
/// Hot wax hands: their strikes may set the target burning. GUESS.
pub static WAX_HAND: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(40))],
    ..with_element(Element::Fire, hand("wax hand", 3, 1, hit("punch", 3, 7, 1, Blunt), 0.10, 2))
};
pub static WAX_LEG: PartDef = leg("wax leg", 6, 2, 14.0, 0.4);
pub static WAX_FOOT: PartDef = foot("wax foot", 2, 1, hit("kick", 2, 4, 1, Blunt), 0.10);
/// Torso extra: standing still it passes for a harmless thing (the
/// existing Mimicry) until something comes near; soft wax (hits on it
/// deal 2 more). GUESS: the snapshot's shapeshifter is the rakshasa's
/// tier 3 rule, kept to loners, so the effigy mimics instead.
pub static WAX_MASK: PartDef = extra("wax mask", 2, 1, &[Mimicry, Fragile(2)], 0.5);

/// Wax effigy: a wax copy of a person with hot hands.
pub fn wax_effigy(ids: &mut IdGen) -> Body {
    let arm = (&WAX_ARM, Some(&WAX_HAND), Upper);
    let leg = (&WAX_LEG, Some(&WAX_FOOT), Lower);
    assemble(ids, &WAX_EFFIGY_HEAD, &WAX_EFFIGY_TORSO, &[arm, arm, leg, leg], &[(&WAX_MASK, 1)])
}

// ---- Living armour (first 13): tier 3, size 3, neutral, metal. ----

/// The empty helm is what animates it (the root it dies by). GUESS.
pub static EMPTY_HELM: PartDef = with_armour(head("empty helm", OD3_HEAD, 15, 2, 5.0, 8, None));
pub static BREASTPLATE: PartDef =
    with_armour(with_element(Element::Metal, torso("living armour breastplate", 30, 3, OD3_BIPED_X, 25)));
pub static GAUNTLET_ARM: PartDef = oddity_arm("gauntlet arm", 6, 2, 1.0, true);
pub static GAUNTLET: PartDef = hand("gauntlet", 3, 2, hit("punch", 3, 7, 2, Blunt), 0.10, 2);
/// The hand that holds its sword. GUESS.
pub static SWORD_GAUNTLET: PartDef = hand("sword gauntlet", 3, 2, hit("slash", 3, 7, 2, Sharp), 0.10, 2);
/// Slow. GUESS.
pub static GREAVE_LEG: PartDef = leg("greave leg", 6, 2, 10.0, 0.2);
pub static SABATON: PartDef = foot("sabaton", 3, 1, hit("kick", 2, 4, 1, Blunt), 0.10);
/// Torso extra (shared rule, hollow): no head inside; hits on the torso
/// deal 3 less; no blood or poison. GUESS.
pub static HOLLOW_TORSO: PartDef = extra("hollow torso", 3, 1, &[Hollow, TorsoArmour(3), PoisonProof, BleedProof], 1.5);

/// Living armour: an empty suit with a sword gauntlet.
pub fn living_armour(ids: &mut IdGen) -> Body {
    let leg = (&GREAVE_LEG, Some(&SABATON), Lower);
    assemble(
        ids,
        &EMPTY_HELM,
        &BREASTPLATE,
        &[(&GAUNTLET_ARM, Some(&GAUNTLET), Upper), (&GAUNTLET_ARM, Some(&SWORD_GAUNTLET), Upper), leg, leg],
        &[(&HOLLOW_TORSO, 1)],
    )
}

// ======================================================================
// Tier 4
// ======================================================================

// ---- Blight mother: tier 4, size 4, neutral, wood. ----

pub static BLIGHT_MOTHER_CAP: PartDef =
    head("blight mother cap", OD3_HEAD, 18, 2, 5.0, 8, hit("engulf", 3, 6, 2, Blunt));
pub static BLIGHT_MOTHER_BULB: PartDef =
    with_element(Element::Wood, torso("blight mother bulb", 44, 4, &[H, L, L, L, L, X, X, X], 25));
pub static BLIGHT_STUMP_ARM: PartDef = oddity_arm("blight stump arm", 8, 2, 1.0, true);
/// It creeps on two stubby root legs. GUESS.
pub static BLIGHT_ROOT_LEG: PartDef = leg("blight root leg", 6, 2, 12.0, 0.2);
pub static BLIGHT_ROOT_FOOT: PartDef = foot("blight root foot", 3, 2, None, 0.10);
pub static BLIGHT_STUMP_HAND: PartDef = hand("blight stump hand", 4, 2, hit("slap", 4, 7, 2, Blunt), 0.10, 1);
/// Torso extra (brood): once, below half HP, three puffballs scatter
/// from it. GUESS: the existing Brood, not every 8 turns.
pub static BLIGHT_BROOD_SAC: PartDef =
    extra("blight brood sac", 4, 1, &[Brood { pct: 50, torso: false, young: crate::game::Species::Puffball }], 1.0);
/// Torso extra: every 8 turns it bursts poison at everything within 2
/// tiles. GUESS.
pub static BLIGHT_BURST: PartDef = extra("blight burst", 3, 1, &[Burst(2, 8, Inflict::new(Poison, 2, 3))], 0.0);

/// Blight mother: stumpy arms, a brood sac, the blight breath and bursts.
pub fn blight_mother(ids: &mut IdGen) -> Body {
    let arm = (&BLIGHT_STUMP_ARM, Some(&BLIGHT_STUMP_HAND), Upper);
    let leg = (&BLIGHT_ROOT_LEG, Some(&BLIGHT_ROOT_FOOT), Lower);
    assemble(
        ids,
        &BLIGHT_MOTHER_CAP,
        &BLIGHT_MOTHER_BULB,
        &[arm, arm, leg, leg],
        &[(&BLIGHT_BROOD_SAC, 1), (&BLIGHT_BREATH, 1), (&BLIGHT_BURST, 1)],
    )
}

// ---- Brain in a jar: tier 4, size 1, neutral. Intelligent. ----

/// A floating jar with a brain in it, intelligence 12 (tier 3
/// behaviours, loner or guardian only). GUESS.
pub static BRAIN_IN_A_JAR: PartDef = PartDef {
    intelligence: DRAGON_INTELLIGENCE,
    ..head("brain in a jar", &[X, X, X], 20, 1, 5.0, 10, hit("bump", 3, 6, 1, Blunt))
};
/// Core extra: a psychic bolt, 5 tiles, three charges, 40% to frighten.
/// GUESS.
/// Up close it lashes out with the same power. GUESS.
pub static PSYCHIC_BOLT: PartDef = PartDef {
    attack: hit("lash", 9, 13, 1, Blunt),
    ..shooting_extra(
        "psychic bolt",
        7,
        1,
        oddity_shot("blast", (2, 4), 1, Blunt, 5, 3, 6, Some(Inflict::new(Frightened, 40, 3).with_chance(40))),
        &[],
        0.0,
    )
};

/// Core extra (shared rule, telekinesis): flings loose things within 4
/// tiles. GUESS.
pub static JAR_WILL: PartDef =
    striking_extra("jar will", 7, 1, hit("crush", 9, 13, 1, Blunt), &[Telekinesis(4), Speed(30.0)], 1.0);
/// Core extra: glass that turns shots (+3 evasion vs ranged). GUESS.
pub static JAR_GLASS: PartDef = extra("jar glass", 7, 1, &[RangedEvasion(3.0)], 0.0);

/// Brain in a jar: a jar, a psychic bolt, a will and its glass.
pub fn brain_in_a_jar(ids: &mut IdGen) -> Body {
    core_body(ids, &BRAIN_IN_A_JAR, &[], &[&PSYCHIC_BOLT, &JAR_WILL, &JAR_GLASS])
}

// ---- Clockwork knight: tier 4, size 3, neutral, metal. ----

pub static CLOCKWORK_KNIGHT_HELM: PartDef =
    with_armour(with_element(Element::Metal, head("clockwork knight helm", OD3_HEAD, 16, 2, 5.0, 8, None)));
pub static CLOCKWORK_KNIGHT_TORSO: PartDef =
    with_armour(with_element(Element::Metal, torso("clockwork knight torso", 32, 3, OD3_BIPED_XX, 25)));
pub static KNIGHT_ARM: PartDef = oddity_arm("clockwork knight arm", 8, 2, 1.5, true);
/// The sword hand. GUESS.
pub static KNIGHT_SWORD_HAND: PartDef = hand("knight sword hand", 4, 2, hit("slash", 5, 8, 2, Sharp), 0.10, 2);
/// The shield hand: bashes, and takes hits for the body (+10% redirect).
pub static KNIGHT_SHIELD_HAND: PartDef =
    PartDef { extra: &[Redirect(10)], ..hand("knight shield hand", 5, 2, hit("bash", 2, 4, 2, Blunt), 0.10, 2) };
pub static KNIGHT_LEG: PartDef = leg("clockwork knight leg", 8, 2, 14.0, 0.3);
pub static KNIGHT_FOOT: PartDef = foot("clockwork knight foot", 3, 2, hit("kick", 1, 2, 2, Blunt), 0.10);
/// Torso extra: plate (the first hit each turn 1 less), no
/// poison; fire is its bane (by the chart). GUESS.
pub static KNIGHT_PLATE: PartDef =
    with_element(Element::Metal, extra("knight plate", 4, 1, &[FirstHitArmour(1), PoisonProof, ElementBane(1)], 1.0));
/// Torso extra: a charging bump hits 3 harder. GUESS.
pub static KNIGHT_GALLOP: PartDef = extra("knight gallop", 3, 1, &[Charge(3)], 0.5);

/// Clockwork knight: a sword and a shield, plate, a gallop.
pub fn clockwork_knight(ids: &mut IdGen) -> Body {
    let leg = (&KNIGHT_LEG, Some(&KNIGHT_FOOT), Lower);
    assemble(
        ids,
        &CLOCKWORK_KNIGHT_HELM,
        &CLOCKWORK_KNIGHT_TORSO,
        &[(&KNIGHT_ARM, Some(&KNIGHT_SWORD_HAND), Upper), (&KNIGHT_ARM, Some(&KNIGHT_SHIELD_HAND), Upper), leg, leg],
        &[(&KNIGHT_PLATE, 1), (&KNIGHT_GALLOP, 1)],
    )
}

// ---- Flesh heap: tier 4, size 4, predator. ----

pub static FLESH_HEAP_MAW: PartDef = head("flesh heap maw", OD3_HEAD, 18, 2, 5.0, 6, hit("bite", 3, 7, 2, Sharp));
pub static FLESH_HEAP_MOUND: PartDef = torso("flesh heap mound", 48, 4, &[H, L, L, L, X, X, X], 25);
pub static MEAT_ARM: PartDef = oddity_arm("grasping meat arm", 7, 2, 1.0, true);
pub static MEAT_HAND: PartDef = hand("meat hand", 3, 2, hit("claw", 3, 6, 2, Sharp), 0.10, 1);
/// Torso extra: it swallows a size 2 or smaller creature, 3 a turn.
pub static FLESH_HEAP_GUT: PartDef =
    striking_extra("flesh heap gut", 5, 1, hit("engulf", 3, 5, 1, Blunt), &[Swallow { damage: 3, max_size: 2 }], 1.0);
/// Torso extra: regrowing meat, +2 HP regeneration. GUESS.
pub static REGROWING_MEAT: PartDef = extra("regrowing meat", 4, 1, &[Regen(2), Speed(20.0)], 1.0);

/// Flesh heap: three grasping arms, a gut, hungry stitches, regrowth.
pub fn flesh_heap(ids: &mut IdGen) -> Body {
    let arm = (&MEAT_ARM, Some(&MEAT_HAND), Upper);
    assemble(
        ids,
        &FLESH_HEAP_MAW,
        &FLESH_HEAP_MOUND,
        &[arm, arm, arm],
        &[(&FLESH_HEAP_GUT, 1), (&HUNGRY_STITCHES, 1), (&REGROWING_MEAT, 1)],
    )
}

// ---- Living catapult: tier 4, size 4, neutral. ----

pub static CATAPULT_WINCH: PartDef = head("catapult winch", OD3_HEAD, 16, 2, 5.0, 10, None);
pub static CATAPULT_FRAME: PartDef = with_armour(torso("catapult frame", 40, 4, &[H, L, L, L, L, L, X, X], 25));
pub static CATAPULT_WHEEL: PartDef = PartDef { slots: &[], ..leg("catapult wheel", 6, 2, 12.0, 0.2) };
/// The throwing arm swings at whatever is close. GUESS.
pub static CATAPULT_ARM: PartDef = PartDef {
    attack: hit("swing", 5, 8, 2, Blunt),
    point_bonus: 0.5,
    ..oddity_arm("catapult throwing arm", 10, 3, 1.0, false)
};
/// Torso extra: a boulder throw, 6 tiles, two charges, back every 8
/// turns, knocking the target back. GUESS.
pub static CATAPULT_BUCKET: PartDef =
    shooting_extra("catapult bucket", 4, 1, oddity_shot("hurl", (3, 6), 2, Blunt, 6, 2, 8, None), &[Knockback(1)], 0.5);
/// Torso extra: the beams ram; its bane follows the chart. GUESS.
pub static CATAPULT_BEAMS: PartDef =
    striking_extra("catapult beams", 4, 1, hit("ram", 3, 6, 1, Blunt), &[ElementBane(1)], 0.0);

/// Living catapult: four wheels, one throwing arm, a boulder.
pub fn living_catapult(ids: &mut IdGen) -> Body {
    let w = (&CATAPULT_WHEEL, None, Lower);
    assemble(
        ids,
        &CATAPULT_WINCH,
        &CATAPULT_FRAME,
        &[w, w, w, w, (&CATAPULT_ARM, None, Upper)],
        &[(&CATAPULT_BUCKET, 1), (&CATAPULT_BEAMS, 1)],
    )
}

// ---- Sandman: tier 4, size 3, neutral, earth. ----

pub static SANDMAN_FACE: PartDef = with_element(Element::Earth, head("sandman face", OD3_HEAD, 16, 2, 5.0, 8, None));
pub static SANDMAN_TORSO: PartDef = with_element(Element::Earth, torso("sandman torso", 32, 3, OD3_BIPED_XX, 25));
pub static SAND_ARM: PartDef = oddity_arm("sand arm", 8, 2, 1.5, true);
/// Grainy hands: their strikes may blind. GUESS.
pub static SAND_HAND: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Blinded, 2, 2).with_chance(40))],
    ..hand("sand hand", 4, 2, hit("swipe", 5, 8, 2, Blunt), 0.10, 1)
};
pub static SAND_LEG: PartDef = leg("sand leg", 8, 2, 14.0, 0.4);
pub static SAND_FOOT: PartDef = foot("sand foot", 3, 2, hit("kick", 1, 3, 2, Blunt), 0.10);
/// Torso extra: sleep sand, 4 tiles, three charges, 40% to sleep.
pub static SLEEP_SAND: PartDef = shooting_extra(
    "sleep sand",
    3,
    1,
    oddity_shot("throw", (1, 2), 1, Blunt, 4, 3, 6, Some(Inflict::new(Sleep, 0, 2).with_chance(40))),
    &[],
    0.0,
);
/// Torso extra: shifting sand, sharp hits on the torso deal 2 less; its
/// bane follows the chart (wood beats earth). GUESS.
pub static SHIFTING_SAND: PartDef =
    with_element(Element::Earth, extra("shifting sand", 3, 1, &[SharpProtection(2), ElementBane(1)], 0.5));

/// Sandman: grainy hands, sleep sand, shifting sand.
pub fn sandman(ids: &mut IdGen) -> Body {
    let arm = (&SAND_ARM, Some(&SAND_HAND), Upper);
    let leg = (&SAND_LEG, Some(&SAND_FOOT), Lower);
    assemble(ids, &SANDMAN_FACE, &SANDMAN_TORSO, &[arm, arm, leg, leg], &[(&SLEEP_SAND, 1), (&SHIFTING_SAND, 1)])
}

// ---- Thunder engine: tier 4, size 4, neutral, lightning. ----

pub static ENGINE_DOME: PartDef = PartDef { point_bonus: 0.25, ..head("engine dome", OD3_HEAD, 16, 2, 5.0, 8, None) };
pub static ENGINE_COILS: PartDef = with_element(Element::Lightning, torso("engine coils", 40, 4, OD3_BIPED_XX, 25));
pub static COPPER_ARM: PartDef = oddity_arm("copper arm", 8, 2, 1.0, true);
pub static COPPER_HAND: PartDef = hand("copper hand", 4, 2, hit("punch", 4, 7, 2, Blunt), 0.10, 1);
pub static COPPER_LEG: PartDef = leg("copper leg", 9, 2, 13.0, 0.3);
pub static COPPER_FOOT: PartDef = foot("copper foot", 3, 2, hit("kick", 1, 2, 2, Blunt), 0.10);
/// Torso extra: a lightning bolt, 4 tiles, three charges, 30% to stun.
pub static ENGINE_BOLT: PartDef = with_element(
    Element::Lightning,
    shooting_extra(
        "engine bolt",
        3,
        1,
        oddity_shot("bolt", (2, 4), 1, Elemental, 4, 2, 6, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
        &[],
        0.0,
    ),
);
/// Torso extra (shared rule, element-fed): lightning feeds it; no
/// poison. GUESS.
pub static ENGINE_DYNAMO: PartDef =
    striking_extra("engine dynamo", 4, 1, hit("jolt", 4, 7, 1, Blunt), &[ElementFed, PoisonProof], 0.5);

/// Thunder engine: copper arms and legs, a bolt and a dynamo.
pub fn thunder_engine(ids: &mut IdGen) -> Body {
    let arm = (&COPPER_ARM, Some(&COPPER_HAND), Upper);
    let leg = (&COPPER_LEG, Some(&COPPER_FOOT), Lower);
    assemble(ids, &ENGINE_DOME, &ENGINE_COILS, &[arm, arm, leg, leg], &[(&ENGINE_BOLT, 1), (&ENGINE_DYNAMO, 1)])
}

// ---- Wicker man: tier 4, size 4, neutral, fire. ----

pub static WICKER_HEAD: PartDef =
    PartDef { point_bonus: 0.25, ..head("wicker man head", OD3_HEAD, 16, 2, 5.0, 8, None) };
pub static WICKER_RIBCAGE: PartDef = with_element(Element::Fire, torso("wicker ribcage", 40, 4, OD3_BIPED_XX, 25));
pub static WICKER_ARM: PartDef = oddity_arm("wicker arm", 8, 2, 1.0, true);
pub static WICKER_HAND: PartDef = hand("wicker hand", 3, 2, hit("swipe", 3, 6, 2, Blunt), 0.10, 1);
pub static WICKER_LEG: PartDef = leg("wicker leg", 8, 2, 13.0, 0.3);
pub static WICKER_FOOT: PartDef = foot("wicker foot", 3, 2, hit("kick", 1, 2, 2, Blunt), 0.10);
/// Torso extra: the cage swallows a size 3 or smaller creature, 2 a
/// turn, and its grasp sets the target burning. GUESS.
pub static WICKER_CAGE: PartDef = with_element(
    Element::Fire,
    striking_extra(
        "wicker cage",
        5,
        1,
        hit("cage", 5, 8, 1, Blunt),
        &[Swallow { damage: 2, max_size: 3 }, StrikeInflict(Inflict::new(Burning, 1, 3))],
        1.0,
    ),
);
/// Torso extra: everything next to it burns; water is its bane (by the
/// chart). GUESS.
pub static WICKER_BLAZE: PartDef = with_element(
    Element::Fire,
    extra("wicker blaze", 3, 1, &[Aura(1, Inflict::new(Burning, 1, 1)), ElementBane(1)], 0.0),
);

/// Wicker man: a burning wicker giant with a cage in its ribs.
pub fn wicker_man(ids: &mut IdGen) -> Body {
    let arm = (&WICKER_ARM, Some(&WICKER_HAND), Upper);
    let leg = (&WICKER_LEG, Some(&WICKER_FOOT), Lower);
    assemble(ids, &WICKER_HEAD, &WICKER_RIBCAGE, &[arm, arm, leg, leg], &[(&WICKER_CAGE, 1), (&WICKER_BLAZE, 1)])
}

// ---- Ya-te-veo: tier 4, size 4, predator, wood. No legs. ----

pub static YA_TE_VEO_CROWN: PartDef = head("ya-te-veo crown", OD3_HEAD_X, 18, 2, 5.0, 8, None);
pub static YA_TE_VEO_TRUNK: PartDef =
    with_element(Element::Wood, torso("ya-te-veo trunk", 44, 4, &[H, L, L, L, X], 25));
pub static YA_TE_VEO_BRANCH: PartDef = PartDef {
    attack: hit("lash", 5, 8, 2, Blunt),
    point_bonus: 0.5,
    ..oddity_arm("ya-te-veo branch", 8, 2, 1.0, false)
};
/// Torso extra: its maw sweeps every tile around it and holds what it
/// hits (3 a turn). GUESS.
pub static YA_TE_VEO_MAW: PartDef =
    striking_extra("ya-te-veo maw", 6, 1, hit("crush", 7, 10, 1, Blunt), &[Sweep, Grab { damage: 3 }], 1.0);
/// Head extra (tongue pull): a vine lashes out to 3 tiles every 4 turns
/// and drags the target in. GUESS.
pub static YA_TE_VEO_VINE: PartDef = PartDef {
    ranged: Some(oddity_shot("lash", (1, 1), 1, Blunt, 3, 1, 4, None)),
    ..extra("ya-te-veo vine", 3, 1, &[TonguePull(3)], 0.5)
};

/// Ya-te-veo: three branches, a sweeping maw, a reaching vine.
pub fn ya_te_veo(ids: &mut IdGen) -> Body {
    let b = (&YA_TE_VEO_BRANCH, None, Upper);
    assemble(ids, &YA_TE_VEO_CROWN, &YA_TE_VEO_TRUNK, &[b, b, b], &[(&YA_TE_VEO_VINE, 0), (&YA_TE_VEO_MAW, 1)])
}

// ---- Elemental: tier 4, size 3, neutral, a random element. ----

// Element-less on purpose: the rules builder picks its element when it
// is generated (and names it by it). Body 28 HP (was 32) and fists 3-5
// (were 3-6) once the element pick had behaviour (human win 43.4%).
pub static ELEMENTAL_CORE: PartDef = head("elemental core", OD3_HEAD, 16, 2, 5.0, 8, hit("slam", 2, 4, 2, Blunt));
pub static ELEMENTAL_BODY: PartDef = torso("elemental body", 28, 3, OD3_BIPED_XX, 25);
pub static ELEMENTAL_ARM: PartDef = oddity_arm("elemental arm", 8, 2, 1.5, true);
pub static ELEMENTAL_FIST: PartDef = hand("elemental fist", 4, 2, hit("pound", 3, 5, 2, Blunt), 0.10, 1);
pub static ELEMENTAL_LEG: PartDef = leg("elemental leg", 8, 2, 14.0, 0.4);
pub static ELEMENTAL_FOOT: PartDef = foot("elemental foot", 3, 2, hit("kick", 1, 3, 2, Blunt), 0.10);
/// Torso extra: the aura of its element's status, radius 1. Slow is the
/// element-less placeholder until the rules builder's element pick puts
/// the element's status here. GUESS.
pub static ELEMENTAL_HALO: PartDef = extra("elemental halo", 3, 1, &[Aura(1, Inflict::new(Slow, 10, 1))], 0.0);
/// Torso extra (shared rule, element-fed): its element heals it; no
/// blood, no poison. GUESS.
pub static ELEMENTAL_ESSENCE: PartDef = extra("elemental essence", 4, 1, &[ElementFed, PoisonProof, BleedProof], 1.0);

/// Elemental: a living mass of its element, two fists, aura and essence.
pub fn elemental(ids: &mut IdGen) -> Body {
    let arm = (&ELEMENTAL_ARM, Some(&ELEMENTAL_FIST), Upper);
    let leg = (&ELEMENTAL_LEG, Some(&ELEMENTAL_FOOT), Lower);
    assemble(
        ids,
        &ELEMENTAL_CORE,
        &ELEMENTAL_BODY,
        &[arm, arm, leg, leg],
        &[(&ELEMENTAL_HALO, 1), (&ELEMENTAL_ESSENCE, 1)],
    )
}

// ---- Spiked coffin: tier 4, size 3, predator, metal. ----

pub static COFFIN_LID: PartDef =
    with_armour(with_element(Element::Metal, head("coffin lid", OD3_HEAD, 16, 2, 5.0, 6, hit("slam", 2, 4, 2, Blunt))));
pub static COFFIN_BOX: PartDef =
    with_armour(with_element(Element::Metal, torso("spiked coffin box", 34, 3, &[H, L, L, L, L, X, X], 25)));
pub static COFFIN_LEG: PartDef = PartDef { slots: &[], ..leg("coffin stubby leg", 6, 2, 12.0, 0.2) };
/// Torso extra: spikes inside: it swallows a size 2 or smaller creature
/// (3 a turn) and its stab may set bleeding. GUESS.
pub static COFFIN_SPIKES: PartDef = with_element(
    Element::Metal,
    striking_extra(
        "coffin spikes",
        5,
        1,
        hit("impale", 5, 8, 1, Sharp),
        &[Swallow { damage: 3, max_size: 2 }, StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(40))],
        1.0,
    ),
);
/// Torso extra: iron bands that catch hits (+10% redirect); the box and
/// lid are armored. GUESS.
pub static COFFIN_BANDS: PartDef = extra("coffin iron bands", 4, 1, &[Redirect(10)], 0.0);

/// Spiked coffin: an upright casket on four stubby legs.
pub fn spiked_coffin(ids: &mut IdGen) -> Body {
    let leg = (&COFFIN_LEG, None, Lower);
    assemble(ids, &COFFIN_LID, &COFFIN_BOX, &[leg, leg, leg, leg], &[(&COFFIN_SPIKES, 1), (&COFFIN_BANDS, 1)])
}

// ---- Storm totem: tier 4, size 3, neutral, lightning. One slow root. ----

pub static TOTEM_FACE: PartDef = head("totem face", OD3_HEAD, 16, 2, 5.0, 10, hit("crackle", 3, 5, 2, Blunt));
pub static TOTEM_POLE: PartDef = with_element(Element::Lightning, torso("totem pole", 46, 3, &[H, L, X, X], 25));
pub static TOTEM_ROOT: PartDef = leg("totem root", 13, 2, 9.0, 0.2);
pub static TOTEM_BASE: PartDef = foot("totem base", 3, 2, None, 0.10);
/// Torso extra: a lightning bolt, 5 tiles, three charges, 30% to stun.
pub static TOTEM_BOLT: PartDef = with_element(
    Element::Lightning,
    shooting_extra(
        "totem bolt",
        6,
        1,
        oddity_shot("bolt", (2, 4), 1, Elemental, 5, 2, 6, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
        &[],
        0.0,
    ),
);
/// Torso extra: carvings that turn shots (+3 evasion vs ranged) and
/// shock whatever is next to it. GUESS.
pub static TOTEM_GLYPHS: PartDef =
    striking_extra("totem glyphs", 6, 1, hit("shock", 14, 17, 1, Blunt), &[RangedEvasion(3.0)], 0.5);

/// Storm totem: a pole on one root that throws bolts.
pub fn storm_totem(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &TOTEM_FACE,
        &TOTEM_POLE,
        &[(&TOTEM_ROOT, Some(&TOTEM_BASE), Lower)],
        &[(&TOTEM_BOLT, 1), (&TOTEM_GLYPHS, 1)],
    )
}

// ---- Wailing willow: tier 4, size 4, predator, wood. ----

pub static WILLOW_FACE: PartDef = head("willow face", OD3_HEAD_X, 18, 2, 5.0, 8, None);
pub static WILLOW_TRUNK: PartDef = with_element(Element::Wood, torso("willow trunk", 44, 4, &[H, L, L, L, L, X], 25));
pub static WILLOW_ROOT_LEG: PartDef = leg("willow root leg", 9, 2, 12.0, 0.2);
pub static WILLOW_ROOT_FOOT: PartDef = foot("willow root foot", 3, 2, hit("stomp", 1, 3, 2, Blunt), 0.10);
pub static WILLOW_WHIP: PartDef = PartDef {
    attack: hit("whip", 4, 6, 2, Blunt),
    point_bonus: 0.5,
    ..oddity_arm("willow whip branch", 8, 2, 1.0, false)
};
/// Head extra: the first hit sets it wailing (enemies next to it 40% a
/// turn to flee, 3 turns). GUESS.
pub static WILLOW_WAIL: PartDef = extra("willow wail", 3, 1, &[ScreamWhenHit(Inflict::new(Frightened, 40, 3))], 0.0);
/// Torso extra: whips that sweep every tile around it and hold (2 a
/// turn). GUESS.
pub static WILLOW_LASHES: PartDef =
    striking_extra("willow lashes", 5, 1, hit("lash", 3, 6, 1, Blunt), &[Sweep, Grab { damage: 2 }], 1.0);

/// Wailing willow: two whip branches, two roots, a wail and lashes.
pub fn wailing_willow(ids: &mut IdGen) -> Body {
    let w = (&WILLOW_WHIP, None, Upper);
    let leg = (&WILLOW_ROOT_LEG, Some(&WILLOW_ROOT_FOOT), Lower);
    assemble(ids, &WILLOW_FACE, &WILLOW_TRUNK, &[w, w, leg, leg], &[(&WILLOW_WAIL, 0), (&WILLOW_LASHES, 1)])
}

// ---- Bronze bull (held): tier 4, size 4, neutral, metal. ----

pub static BRONZE_BULL_HEAD: PartDef = with_armour(with_element(
    Element::Metal,
    head("bronze bull head", OD3_HEAD_XX, 16, 2, 5.0, 8, hit("butt", 1, 2, 2, Blunt)),
));
pub static BRONZE_BULL_TORSO: PartDef =
    with_armour(with_element(Element::Metal, torso("bronze bull torso", 40, 4, &[H, L, L, L, L], 25)));
pub static BRONZE_BULL_LEG: PartDef = leg("bronze bull leg", 8, 2, 14.0, 0.3);
pub static BRONZE_BULL_HOOF: PartDef = foot("bronze bull hoof", 3, 2, hit("kick", 1, 2, 2, Blunt), 0.10);
/// Head extra: horns gore; a charge hits 3 harder and knocks the target
/// back. GUESS.
pub static BRONZE_HORNS: PartDef =
    striking_extra("bronze horns", 5, 1, hit("gore", 3, 6, 1, Sharp), &[Charge(3), ChargeKnockback], 1.5);
/// Head extra: fire breath, 3 tiles, every 6 turns, may set burning.
pub static BRONZE_FURNACE: PartDef = with_element(
    Element::Fire,
    shooting_extra(
        "bronze furnace",
        3,
        1,
        oddity_shot("breathe", (2, 4), 1, Elemental, 3, 1, 6, Some(Inflict::new(Burning, 1, 3).with_chance(50))),
        &[],
        0.0,
    ),
);

/// Bronze bull: bronze horns and a furnace on its head, four legs.
pub fn bronze_bull(ids: &mut IdGen) -> Body {
    let leg = (&BRONZE_BULL_LEG, Some(&BRONZE_BULL_HOOF), Lower);
    assemble(
        ids,
        &BRONZE_BULL_HEAD,
        &BRONZE_BULL_TORSO,
        &[leg, leg, leg, leg],
        &[(&BRONZE_HORNS, 0), (&BRONZE_FURNACE, 0)],
    )
}

// ======================================================================
// Tier 5 (size 4-5 bodies: every limb joins a bump, so limb damage is
// kept low)
// ======================================================================

// ---- Devouring blob: tier 5, size 5, predator, water. Splits. ----

pub static DEVOURING_NUCLEUS: PartDef =
    head("devouring nucleus", OD3_HEAD_X, 26, 3, 5.0, 6, hit("dissolve", 4, 8, 3, Blunt));
pub static DEVOURING_MASS: PartDef = with_element(Element::Water, torso("devouring mass", 75, 5, &[H, X, X, X, X], 25));
/// Torso extra: it swallows a size 3 or smaller creature, 3 a turn.
pub static DEVOURING_GULLET: PartDef = striking_extra(
    "devouring gullet",
    6,
    2,
    hit("engulf", 7, 11, 2, Blunt),
    &[Swallow { damage: 3, max_size: 3 }],
    1.0,
);
/// Torso extra: a pseudopod that slaps. GUESS.
pub static DEVOURING_PSEUDOPOD: PartDef =
    striking_extra("devouring pseudopod", 5, 2, hit("slap", 5, 8, 2, Blunt), &[], 0.5);
/// Torso extra (new rule, split): a sharp hit above half health splits
/// it in two; no poison takes; it surges (+20 speed). GUESS.
pub static DEVOURING_MEMBRANE: PartDef = extra("devouring membrane", 6, 2, &[Split, PoisonProof, Speed(20.0)], 1.0);

/// Devouring blob: a vast ooze with a corroding nucleus that splits.
pub fn devouring_blob(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &DEVOURING_NUCLEUS,
        &DEVOURING_MASS,
        &[],
        &[
            (&CORRODING_SLIME, 0),
            (&DEVOURING_GULLET, 1),
            (&DEVOURING_MEMBRANE, 1),
            (&DEVOURING_PSEUDOPOD, 1),
            (&DEVOURING_PSEUDOPOD, 1),
        ],
    )
}

// ---- Jubokko: tier 5, size 5, predator, wood. ----

pub static JUBOKKO_FACE: PartDef = head("jubokko face", OD3_HEAD, 26, 3, 5.0, 8, None);
pub static JUBOKKO_TRUNK: PartDef =
    with_element(Element::Wood, torso("jubokko trunk", 70, 5, &[H, L, L, L, L, L, L, X, X], 25));
/// Sharp branch tips that drink (low damage: six of them join a bump).
pub static JUBOKKO_BRANCH: PartDef = PartDef {
    attack: hit("pierce", 2, 4, 2, Sharp),
    point_bonus: 0.5,
    ..oddity_arm("jubokko branch", 10, 3, 1.0, false)
};
/// Torso extra: it drinks (heals 1 per sharp hit) and regrows 2; metal
/// is its bane (by the chart). GUESS.
pub static BLOOD_ROOTS: PartDef =
    extra("blood roots", 6, 2, &[Lifesteal(1), Regen(2), Speed(15.0), ElementBane(1)], 1.5);
/// Torso extra: a grasp that sweeps every tile and holds (3 a turn).
pub static JUBOKKO_GRASP: PartDef =
    striking_extra("jubokko grasp", 6, 2, hit("grasp", 3, 5, 2, Blunt), &[Sweep, Grab { damage: 3 }], 1.0);

/// Jubokko: six drinking branches, blood roots and a grasp.
pub fn jubokko(ids: &mut IdGen) -> Body {
    let b = (&JUBOKKO_BRANCH, None, Upper);
    assemble(ids, &JUBOKKO_FACE, &JUBOKKO_TRUNK, &[b, b, b, b, b, b], &[(&BLOOD_ROOTS, 1), (&JUBOKKO_GRASP, 1)])
}

// ---- Magma colossus: tier 5, size 4, neutral, fire. ----

pub static MAGMA_HEAD: PartDef =
    with_element(Element::Fire, head("magma colossus head", OD3_HEAD, 24, 3, 5.0, 8, hit("headbutt", 2, 4, 3, Blunt)));
pub static MAGMA_TORSO: PartDef = with_element(Element::Fire, torso("magma colossus torso", 64, 4, OD3_BIPED_XX, 25));
pub static MAGMA_ARM: PartDef = oddity_arm("magma colossus arm", 12, 3, 1.0, true);
/// A slam that knocks the target back (low damage). GUESS.
pub static MAGMA_FIST: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..hand("magma colossus fist", 6, 3, hit("slam", 3, 6, 3, Blunt), 0.10, 1)
};
/// Slow. GUESS.
pub static MAGMA_LEG: PartDef = leg("magma colossus leg", 12, 3, 11.0, 0.1);
pub static MAGMA_FOOT: PartDef = foot("magma colossus foot", 5, 2, hit("stomp", 1, 3, 2, Blunt), 0.10);
/// Torso extra (shared rule, element-fed): fire heals it; water is its
/// bane (by the chart). GUESS.
pub static MOLTEN_CORE: PartDef =
    with_element(Element::Fire, extra("molten core", 6, 2, &[ElementFed, ElementBane(1)], 0.5));
/// Torso extra: everything next to it burns. GUESS.
pub static MAGMA_HEAT: PartDef =
    with_element(Element::Fire, extra("magma heat", 5, 2, &[Aura(1, Inflict::new(Burning, 1, 1))], 0.0));

/// Magma colossus: slow, two slamming fists, a molten core and its heat.
pub fn magma_colossus(ids: &mut IdGen) -> Body {
    let arm = (&MAGMA_ARM, Some(&MAGMA_FIST), Upper);
    let leg = (&MAGMA_LEG, Some(&MAGMA_FOOT), Lower);
    assemble(ids, &MAGMA_HEAD, &MAGMA_TORSO, &[arm, arm, leg, leg], &[(&MOLTEN_CORE, 1), (&MAGMA_HEAT, 1)])
}

// ---- Obsidian colossus: tier 5, size 5, neutral, earth. ----

pub static OBSIDIAN_HEAD: PartDef =
    with_armour(with_element(Element::Earth, head("obsidian colossus head", OD3_HEAD, 24, 3, 5.0, 8, None)));
pub static OBSIDIAN_TORSO: PartDef =
    with_armour(with_element(Element::Earth, torso("obsidian colossus torso", 66, 5, OD3_BIPED_XX, 25)));
pub static OBSIDIAN_ARM: PartDef = oddity_arm("obsidian colossus arm", 12, 3, 1.0, true);
pub static OBSIDIAN_FIST: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..hand("obsidian colossus fist", 6, 3, hit("pound", 2, 5, 3, Blunt), 0.10, 1)
};
pub static OBSIDIAN_LEG: PartDef = leg("obsidian colossus leg", 12, 3, 12.0, 0.1);
pub static OBSIDIAN_FOOT: PartDef = foot("obsidian colossus foot", 5, 2, hit("stomp", 1, 2, 2, Blunt), 0.10);
/// Torso extra: volcanic glass, +1 armour; wood is its bane (by the
/// chart). GUESS.
pub static VOLCANIC_GLASS: PartDef =
    with_element(Element::Earth, extra("volcanic glass", 6, 2, &[Armour(1), ElementBane(1)], 0.5));
/// Torso extra: glass shards that cut whoever strikes it (bleed, 50%).
/// Metal, because Bleed only comes from Metal parts. GUESS.
pub static OBSIDIAN_SHARDS: PartDef = with_element(
    Element::Metal,
    extra("obsidian shards", 4, 1, &[OnStruck(Inflict::new(Bleed, 1, 3).with_chance(50))], 0.0),
);

/// Obsidian colossus: a glass statue with knockback fists and shards.
pub fn obsidian_colossus(ids: &mut IdGen) -> Body {
    let arm = (&OBSIDIAN_ARM, Some(&OBSIDIAN_FIST), Upper);
    let leg = (&OBSIDIAN_LEG, Some(&OBSIDIAN_FOOT), Lower);
    assemble(
        ids,
        &OBSIDIAN_HEAD,
        &OBSIDIAN_TORSO,
        &[arm, arm, leg, leg],
        &[(&VOLCANIC_GLASS, 1), (&OBSIDIAN_SHARDS, 1)],
    )
}

// ---- Sky jelly: tier 5, size 5, predator, lightning. ----

pub static SKY_JELLY_BELL: PartDef = head("sky jelly bell", OD3_HEAD, 26, 3, 5.0, 8, None);
pub static SKY_JELLY_BODY: PartDef =
    with_element(Element::Lightning, torso("sky jelly body", 66, 5, &[H, L, L, L, L, L, L, X, X], 25));
/// Trailing tentacles (low damage: six join a bump).
pub static SKY_JELLY_TENTACLE: PartDef = PartDef {
    attack: hit("lash", 2, 4, 2, Blunt),
    point_bonus: 0.5,
    ..oddity_arm("sky jelly tentacle", 8, 3, 1.0, false)
};
/// Torso extra: a stinging veil that holds (2 a turn) and may stun
/// (40%). GUESS.
pub static STINGING_VEIL: PartDef = with_element(
    Element::Lightning,
    striking_extra(
        "stinging veil",
        6,
        2,
        hit("sting", 3, 5, 2, Blunt),
        &[Grab { damage: 2 }, StrikeInflict(Inflict::new(Stun, 0, 1).with_chance(40))],
        1.0,
    ),
);
/// Torso extra (shared rules, hollow and element-fed): a bag of
/// lightning and air. GUESS.
pub static JELLY_HOLLOW: PartDef = extra("jelly hollow", 6, 2, &[Hollow, ElementFed, Speed(20.0)], 1.5);

/// Sky jelly: six trailing tentacles and a stinging veil.
pub fn sky_jelly(ids: &mut IdGen) -> Body {
    let t = (&SKY_JELLY_TENTACLE, None, Upper);
    assemble(ids, &SKY_JELLY_BELL, &SKY_JELLY_BODY, &[t, t, t, t, t, t], &[(&STINGING_VEIL, 1), (&JELLY_HOLLOW, 1)])
}

// ---- Talos: tier 5, size 5, neutral, metal. A weak spot. ----

pub static TALOS_HEAD: PartDef =
    with_armour(with_element(Element::Metal, head("talos head", OD3_HEAD, 24, 3, 5.0, 8, None)));
pub static TALOS_TORSO: PartDef =
    with_armour(with_element(Element::Metal, torso("talos torso", 66, 5, &[H, L, L, L, L, X, X, X], 25)));
pub static TALOS_ARM: PartDef = oddity_arm("talos arm", 12, 3, 1.0, true);
/// Red-hot fists: their slams may set the target burning (Fire). GUESS.
pub static TALOS_FIST: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 3).with_chance(40))],
    ..with_element(Element::Fire, hand("talos red-hot fist", 6, 3, hit("pound", 4, 7, 3, Blunt), 0.10, 1))
};
pub static TALOS_LEG: PartDef = leg("talos leg", 12, 3, 12.0, 0.1);
pub static TALOS_FOOT: PartDef = foot("talos foot", 5, 2, hit("stomp", 1, 3, 2, Blunt), 0.10);
/// Torso extra: bronze skin, +1 armour (with the armored head and
/// torso). GUESS.
pub static TALOS_BRONZE_SKIN: PartDef = extra("talos bronze skin", 6, 2, &[Armour(1)], 1.0);
/// Torso extra: a charging bump hits 3 harder and knocks the target
/// back. GUESS.
pub static TALOS_STRIDE: PartDef = extra("talos stride", 5, 2, &[Charge(3), ChargeKnockback], 1.0);
/// Torso extra (new rule, weak spot): the heel vein, one small marked
/// part. Aim at it: destroying it kills the talos outright. A downside,
/// at the lowest price. GUESS.
pub static HEEL_VEIN: PartDef = extra("heel vein", 3, 1, &[WeakSpot], -0.5);

/// Talos: a bronze giant with red-hot fists, a charge and a heel vein.
pub fn talos(ids: &mut IdGen) -> Body {
    let arm = (&TALOS_ARM, Some(&TALOS_FIST), Upper);
    let leg = (&TALOS_LEG, Some(&TALOS_FOOT), Lower);
    assemble(
        ids,
        &TALOS_HEAD,
        &TALOS_TORSO,
        &[arm, arm, leg, leg],
        &[(&TALOS_BRONZE_SKIN, 1), (&TALOS_STRIDE, 1), (&HEEL_VEIN, 1)],
    )
}

// ---- Umibozu: tier 5, size 5, predator, water. ----

pub static UMIBOZU_HEAD: PartDef =
    with_element(Element::Water, head("umibozu head", OD3_HEAD_X, 24, 3, 5.0, 8, hit("butt", 3, 6, 3, Blunt)));
pub static UMIBOZU_BULK: PartDef = with_element(Element::Water, torso("umibozu bulk", 56, 5, &[H, L, L, X, X], 25));
pub static UMIBOZU_ARM: PartDef = oddity_arm("umibozu arm", 14, 3, 1.0, true);
/// Vast hands that hold what they grab (3 a turn). GUESS.
pub static UMIBOZU_HAND: PartDef = PartDef {
    extra: &[Grab { damage: 3 }],
    point_bonus: 0.5,
    ..hand("umibozu hand", 7, 3, hit("slap", 4, 6, 3, Blunt), 0.10, 2)
};
/// Head extra: a water spray, 4 tiles, two charges, slowing. GUESS.
pub static UMIBOZU_SPOUT: PartDef = with_element(
    Element::Water,
    shooting_extra(
        "umibozu spout",
        4,
        1,
        oddity_shot("spray", (2, 4), 2, Elemental, 4, 2, 8, Some(Inflict::new(Slow, 20, 3))),
        &[],
        0.0,
    ),
);
/// Torso extra: a surging tide that strikes, and wet ground around it (enemies within 2 tiles -10
/// speed); earth is its bane (by the chart). GUESS: Slow, not the
/// snapshot's Muddy, which only an Earth part may give.
pub static UMIBOZU_TIDE: PartDef = striking_extra(
    "umibozu tide",
    5,
    2,
    hit("surge", 8, 11, 2, Blunt),
    &[Aura(2, Inflict::new(Slow, 10, 1)), Speed(20.0), ElementBane(1)],
    0.5,
);

/// Umibozu: a vast head and two vast grabbing hands, a spray, a tide.
pub fn umibozu(ids: &mut IdGen) -> Body {
    let arm = (&UMIBOZU_ARM, Some(&UMIBOZU_HAND), Upper);
    assemble(ids, &UMIBOZU_HEAD, &UMIBOZU_BULK, &[arm, arm], &[(&UMIBOZU_SPOUT, 0), (&UMIBOZU_TIDE, 1)])
}

// ---- Clockwork colossus: tier 5, size 5, neutral, metal. ----

pub static COLOSSUS_CLOCK_FACE: PartDef =
    with_armour(with_element(Element::Metal, head("colossus clock face", OD3_HEAD, 24, 3, 5.0, 8, None)));
pub static COLOSSUS_TORSO: PartDef =
    with_armour(with_element(Element::Metal, torso("clockwork colossus torso", 66, 5, OD3_BIPED_XX, 25)));
pub static COLOSSUS_ARM: PartDef = oddity_arm("clockwork colossus arm", 12, 3, 1.0, true);
pub static COLOSSUS_FIST: PartDef = hand("colossus gear fist", 6, 3, hit("pound", 1, 3, 3, Blunt), 0.10, 1);
pub static COLOSSUS_LEG: PartDef = leg("clockwork colossus leg", 12, 3, 12.0, 0.1);
pub static COLOSSUS_FOOT: PartDef = foot("clockwork colossus foot", 5, 2, None, 0.10);
/// Torso extra: the mainspring, +2 armour, and it stops to rewind
/// itself (the existing Hesitate, as on the tin soldier). GUESS.
pub static COLOSSUS_GEARS: PartDef = extra("colossus gears", 6, 2, &[Armour(2), Hesitate(15)], 1.5);
/// Torso extra: a great arm sweep that hits every tile around it.
pub static COLOSSUS_SWEEP: PartDef =
    striking_extra("colossus sweep", 5, 2, hit("sweep", 1, 3, 2, Blunt), &[Sweep], 1.0);

/// Clockwork colossus: a towering wind-up giant.
pub fn clockwork_colossus(ids: &mut IdGen) -> Body {
    let arm = (&COLOSSUS_ARM, Some(&COLOSSUS_FIST), Upper);
    let leg = (&COLOSSUS_LEG, Some(&COLOSSUS_FOOT), Lower);
    assemble(
        ids,
        &COLOSSUS_CLOCK_FACE,
        &COLOSSUS_TORSO,
        &[arm, arm, leg, leg],
        &[(&COLOSSUS_GEARS, 1), (&COLOSSUS_SWEEP, 1)],
    )
}

#[cfg(test)]
mod tests {
    use crate::creatures::roster::Group;
    use crate::game::Species;

    /// The 59 new oddities with their size (snapshot), plus the golem.
    pub(crate) const OD3_ROSTER: [(Species, i32); 60] = [
        (Species::AnimatedBroom, 2),
        (Species::DustDevil, 2),
        (Species::GreenSlime, 1),
        (Species::Kodama, 1),
        (Species::LivingCandle, 1),
        (Species::Puffball, 1),
        (Species::Shrieker, 2),
        (Species::StaticMote, 1),
        (Species::TinSoldier, 1),
        (Species::ClockworkBeetle, 1),
        (Species::Homunculus, 1),
        (Species::AcidJelly, 2),
        (Species::LightningBall, 1),
        (Species::BrassAutomaton, 3),
        (Species::DancingSword, 1),
        (Species::GiantFlytrap, 3),
        (Species::HandOfGlory, 1),
        (Species::Poppet, 1),
        (Species::RimeWisp, 1),
        (Species::Scarecrow, 3),
        (Species::StrangleVine, 2),
        (Species::AnimatedShield, 2),
        (Species::EmberSprite, 1),
        (Species::AnimatedCauldron, 2),
        (Species::BrazenHead, 2),
        (Species::CinderSlime, 2),
        (Species::FairyRing, 3),
        (Species::FleshGolem, 3),
        (Species::GreenMan, 3),
        (Species::IttanMomen, 2),
        (Species::QuicksilverOoze, 2),
        (Species::Thundercloud, 3),
        (Species::CrystalCrawler, 2),
        (Species::SporeCloud, 2),
        (Species::TumbleweedHorror, 3),
        (Species::WaxEffigy, 3),
        (Species::LivingArmour, 3),
        (Species::BlightMother, 4),
        (Species::BrainInAJar, 1),
        (Species::ClockworkKnight, 3),
        (Species::FleshHeap, 4),
        (Species::LivingCatapult, 4),
        (Species::Sandman, 3),
        (Species::ThunderEngine, 4),
        (Species::WickerMan, 4),
        (Species::YaTeVeo, 4),
        (Species::Elemental, 3),
        (Species::SpikedCoffin, 3),
        (Species::StormTotem, 3),
        (Species::WailingWillow, 4),
        (Species::BronzeBull, 4),
        (Species::DevouringBlob, 5),
        (Species::Jubokko, 5),
        (Species::MagmaColossus, 4),
        (Species::ObsidianColossus, 5),
        (Species::SkyJelly, 5),
        (Species::Talos, 5),
        (Species::Umibozu, 5),
        (Species::ClockworkColossus, 5),
        (Species::StoneGolem, 4),
    ];

    #[test]
    fn od3_species_build_with_extras_size_and_group() {
        let mut ids = crate::body::IdGen::default();
        for (s, size) in OD3_ROSTER {
            let b = s.body(&mut ids);
            assert!(b.is_alive(), "{}", s.name());
            assert!(b.parts.iter().any(|p| p.category() == crate::body::Category::Extra), "{}", s.name());
            assert_eq!(b.size_class(), size, "{}", s.name());
            assert_eq!(s.bold(), size == 5, "{}", s.name());
            assert_eq!(s.group(), Group::Oddity, "{}", s.name());
            for p in &b.parts {
                assert_eq!(p.slot_kinds, p.def.slots, "{}: {} grew a slot", s.name(), p.name());
            }
        }
    }

    #[test]
    fn od3_intelligent_ones_think_at_tier_3_and_the_rest_do_not() {
        let mut ids = crate::body::IdGen::default();
        for (s, _) in OD3_ROSTER {
            let smart = matches!(s, Species::BrazenHead | Species::BrainInAJar);
            assert_eq!(s.body(&mut ids).intelligence_tier() == 3, smart, "{}", s.name());
            assert_eq!(crate::mutate::natural_tier3(s), smart, "{}: loner or guardian only", s.name());
        }
    }

    #[test]
    fn od3_random_element_species_have_no_element() {
        let mut ids = crate::body::IdGen::default();
        for s in [Species::Elemental, Species::StoneGolem] {
            assert!(s.body(&mut ids).parts.iter().all(|p| p.def.element.is_none()), "{}", s.name());
        }
        assert_eq!(Species::StoneGolem.name(), "golem");
        assert_eq!(Species::Elemental.name(), "elemental");
    }

    #[test]
    fn od3_rules_sit_on_the_right_parts() {
        use super::*;
        assert!(QUICKSILVER_SHEEN.extra.contains(&Split) && DEVOURING_MEMBRANE.extra.contains(&Split));
        assert!(HEEL_VEIN.extra.contains(&WeakSpot));
        assert!(HOLLOW_TORSO.extra.contains(&Hollow));
        assert!(STICKY_JELLY.extra.contains(&StickyHide(40)));
        assert!(SMOTHERING_CLOTH.extra.contains(&Snatch(3)));
        assert!(BRAZEN_WILL.extra.contains(&Telekinesis(4)) && JAR_WILL.extra.contains(&Telekinesis(4)));
        assert!(EMBER_HEART.extra.contains(&ElementFed) && ELEMENTAL_ESSENCE.extra.contains(&ElementFed));
        let mut ids = IdGen::default();
        let t = talos(&mut ids);
        assert_eq!(t.parts.iter().filter(|p| p.def.extra.contains(&WeakSpot)).count(), 1);
    }
}
