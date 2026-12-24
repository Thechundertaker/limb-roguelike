//! Tests for elemental damage taken (elemental damage handoff, sections 3,
//! 4 and the AI bullet of 10): the multiplier on a landed hit, healing at
//! S >= 34, random rounding that rolls only on a fraction, bane shutdown
//! by the element that beats the body's strongest, elemental thorns and
//! the AI picking its better element. The parts are test parts, so the
//! tests don't hang on the data tagging.

use crate::body::{Attack, AttackDef, Category, DamageType, ExtraEffect, PartDef, PartId, BLANK, HUMAN_TORSO};
use crate::element::Element::{self, *};
use crate::game::{Game, Species};
use crate::status::{Inflict, StatusKind};
use crate::test_util::{doused, find, find_seed, graft, human_game, logged, sturdy, toughen};
use ExtraEffect::*;

// ---- Test parts ----

/// An extra of `size` carrying `element` and nothing else (pure affinity).
const fn lump(name: &'static str, element: Element, size: i32) -> PartDef {
    PartDef { name, category: Category::Extra, max_hp: 3, size, element: Some(element), ..BLANK }
}

static FIRE_4: PartDef = lump("test fire lump", Fire, 4);
static FIRE_11: PartDef = lump("test fire mass", Fire, 11);
static FIRE_50: PartDef = lump("test fire heap", Fire, 50);
static WOOD_4: PartDef = lump("test wood lump", Wood, 4);
static METAL_20: PartDef = lump("test metal lump", Metal, 20);
static WATER_50: PartDef = lump("test water heap", Water, 50);
static LIGHTNING_1: PartDef = lump("test spark", Lightning, 1);
/// Troll-like: a Wood regeneration gland with a bane of 5.
static TROLL_GLAND: PartDef = PartDef {
    name: "test troll gland",
    category: Category::Extra,
    max_hp: 3,
    size: 1,
    element: Some(Wood),
    extra: &[RegenEvery(1, 1), ElementBane(5)],
    ..BLANK
};
/// Yeti-like: Water fur with a bane of 3, on a Water bulk.
static FROST_FUR: PartDef = PartDef {
    name: "test frost fur",
    category: Category::Extra,
    max_hp: 4,
    size: 2,
    element: Some(Water),
    extra: &[ElementBane(3)],
    ..BLANK
};
static YETI_BULK: PartDef = lump("test yeti bulk", Water, 4);
/// Fire thorns (an ember skin) dealing 5 (4 for the healing check).
const fn ember(extra: &'static [ExtraEffect]) -> PartDef {
    PartDef {
        name: "test ember skin",
        category: Category::Extra,
        max_hp: 3,
        size: 1,
        element: Some(Fire),
        extra,
        ..BLANK
    }
}
static EMBER: PartDef = ember(&[Thorns { damage: 5, sharp: false }]);
static EMBER_4: PartDef = ember(&[Thorns { damage: 4, sharp: false }]);
/// Two elemental horns with the same attack, for the AI's choice.
const fn horn(name: &'static str, element: Element) -> PartDef {
    PartDef {
        name,
        category: Category::Extra,
        max_hp: 5,
        size: 1,
        element: Some(element),
        attack: Some(AttackDef { verb: "gore", damage: (20, 20), size: 2, kind: DamageType::Elemental }),
        ..BLANK
    }
}
static FIRE_HORN: PartDef = horn("test fire horn", Fire);
static WATER_HORN: PartDef = horn("test water horn", Water);

// ---- Helpers ----

/// A hit of `dmg` (fixed) and `element` made by `att`'s first part.
fn attack(g: &Game, att: usize, element: Option<Element>, dmg: i32) -> Attack {
    Attack {
        source: g.actors[att].body.parts[0].id,
        source_name: "test claw",
        verb: "claw",
        damage: (dmg, dmg),
        size: 2,
        accuracy: 0,
        damage_type: if element.is_some() { DamageType::Elemental } else { DamageType::Blunt },
        element,
        weapon: None,
        helpers: Vec::new(),
        range: None,
    }
}

fn torso(g: &Game, idx: usize) -> PartId {
    find(&g.actors[idx].body, &HUMAN_TORSO)
}

fn hp(g: &Game, idx: usize, part: PartId) -> i32 {
    g.actors[idx].body.part(part).unwrap().hp
}

/// A human player at (3, 4) carrying `lumps` (for its affinity) and a
/// hound next to it that never acts. Returns (game, hound).
fn setup(seed: u64, lumps: &[&'static PartDef]) -> (Game, usize) {
    let mut g = human_game(seed);
    toughen(&mut g);
    for l in lumps {
        graft(&mut g, 0, l, None);
    }
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    (g, e)
}

/// The hound hits the player's torso (100% to hit) for `dmg` of
/// `element`; returns the torso's HP lost.
fn hit(g: &mut Game, e: usize, element: Option<Element>, dmg: i32) -> i32 {
    let t = torso(g, 0);
    let before = hp(g, 0, t);
    let atk = attack(g, e, element, dmg);
    assert!(g.test_strike(e, 0, &atk, Some(t)).is_some(), "{:?}", g.log);
    before - hp(g, 0, t)
}

// ---- Each relation row through a real hit ----

#[test]
fn el_damage_each_relation_row_on_a_landed_hit() {
    // Defender: Fire 4. 25 damage, multiplier 1 - 0.03 S (whole results).
    let rows: [(Option<Element>, i32, &str); 7] = [
        (Some(Fire), 25, "for 25 fire"),           // same element: neutral
        (Some(Water), 28, "for 28 water"),         // water beats fire: weak
        (Some(Metal), 22, "for 22 metal"),         // fire beats metal: resists
        (Some(Wood), 22, "for 22 wood"),           // wood feeds fire: resists
        (Some(Earth), 28, "for 28 earth"),         // fire feeds earth: weak
        (Some(Lightning), 28, "for 28 lightning"), // strong against all
        (None, 25, "for 25 ("),                    // no element: untouched
    ];
    for (element, want, line) in rows {
        let (mut g, e) = setup(1, &[&FIRE_4]);
        assert_eq!(hit(&mut g, e, element, 25), want, "{element:?}: {:?}", g.log);
        assert!(logged(&g, line), "{element:?}: {:?}", g.log);
    }
    // A negative affinity is a direct weakness: one lightning point drains
    // fire to -2, so fire hits it for 1.06.
    let (mut g, e) = setup(2, &[&LIGHTNING_1]);
    assert_eq!(hit(&mut g, e, Some(Fire), 50), 53, "{:?}", g.log);
}

// ---- Healing at S >= 34 ----

#[test]
fn el_damage_a_hit_past_thirty_three_heals_the_struck_part() {
    // Fire 50 against metal: S 50, multiplier -0.5: a 4 heals 2.
    let (mut g, e) = setup(3, &[&FIRE_50]);
    let t = torso(&g, 0);
    let max = g.actors[0].body.part(t).unwrap().max_hp();
    g.actors[0].body.part_mut(t).unwrap().hp = max - 5;
    assert_eq!(hit(&mut g, e, Some(Metal), 4), -2, "{:?}", g.log);
    assert!(logged(&g, "The metal mends your human torso by 2."), "{:?}", g.log);
    // Never above max HP: 1 short heals 1.
    g.actors[0].body.part_mut(t).unwrap().hp = max - 1;
    assert_eq!(hit(&mut g, e, Some(Metal), 4), -1, "{:?}", g.log);
    assert!(logged(&g, "The metal mends your human torso by 1."), "{:?}", g.log);
    assert_eq!(hp(&g, 0, t), max);
    // Whole: nothing to mend, and the log says so (not a hit for 0).
    assert_eq!(hit(&mut g, e, Some(Metal), 4), 0, "{:?}", g.log);
    assert_eq!(hp(&g, 0, t), max);
    assert!(logged(&g, "The metal mends your human torso, but it is already whole."), "{:?}", g.log);
    assert!(!logged(&g, "for 0 metal"), "{:?}", g.log);
    // S 33 (multiplier 0.01) still hurts: 100 hits for 1.
    let (mut g, e) = setup(4, &[&FIRE_11, &FIRE_11, &FIRE_11]);
    assert_eq!(g.actors[0].body.net_affinity().score(Metal), 33.0);
    assert_eq!(hit(&mut g, e, Some(Metal), 100), 1, "{:?}", g.log);
    // S 34 (multiplier -0.02) is the first that heals: 50 mends 1.
    let (mut g, e) = setup(4, &[&FIRE_11, &FIRE_11, &FIRE_11, lump_1()]);
    assert_eq!(g.actors[0].body.net_affinity().score(Metal), 34.0);
    let t = torso(&g, 0);
    let max = g.actors[0].body.part(t).unwrap().max_hp();
    g.actors[0].body.part_mut(t).unwrap().hp = max - 5;
    assert_eq!(hit(&mut g, e, Some(Metal), 50), -1, "{:?}", g.log);
}

/// A Fire 1 part (to make Fire 34 with the others).
fn lump_1() -> &'static PartDef {
    static FIRE_1: PartDef = lump("test fire speck", Fire, 1);
    &FIRE_1
}

// ---- Rounding rolls only on a fraction ----

/// The generator after the hound's hit of `dmg` `element` on a player
/// carrying `lumps` (same seed, same setup each time).
fn rng_after(lumps: &[&'static PartDef], element: Option<Element>, dmg: i32) -> (crate::rng::Rng, i32) {
    let (mut g, e) = setup(5, lumps);
    let d = hit(&mut g, e, element, dmg);
    (g.test_rng_copy(), d)
}

#[test]
fn el_damage_rounding_rolls_only_on_a_fraction() {
    let key = |r: &crate::rng::Rng| format!("{r:?}");
    // The neutral generator after `n` more rolls.
    let after = |base: &crate::rng::Rng, n: usize| {
        let mut r = base.clone();
        for _ in 0..n {
            r.range(1, 100);
        }
        key(&r)
    };
    let (neutral, d) = rng_after(&[], None, 2);
    assert_eq!(d, 2);
    // Every landed elemental hit rolls once for its element's status
    // (`element_status_on_hit`). On a neutral body, or a same-element hit, the
    // status isn't scaled, so that roll is all: no rounding roll.
    assert_eq!(key(&rng_after(&[], Some(Fire), 2).0), after(&neutral, 1));
    assert_eq!(key(&rng_after(&[&FIRE_4], Some(Fire), 2).0), after(&neutral, 1));
    // A whole result (Fire 4 vs water: 25 x 1.12 = 28) rolls nothing for
    // the damage; the status's power, turns and chance (x 1.17, each a
    // fraction) take three rounding rolls before the status roll.
    let (whole, d) = rng_after(&[&FIRE_4], Some(Water), 25);
    assert_eq!(d, 28);
    assert_eq!(key(&whole), after(&rng_after(&[&FIRE_4], None, 25).0, 4));
    // Fire 11 vs a 2 wood hit is 2 x 0.67 = 1.34: exactly one damage
    // roll, then the status's three (x 0.71) and its own.
    let (frac, d) = rng_after(&[&FIRE_11], Some(Wood), 2);
    assert!(d == 1 || d == 2);
    assert_eq!(key(&frac), after(&neutral, 5));
    // And the odds are about 34% 2, else 1.
    let total: i32 = (0..200)
        .map(|s| {
            let (mut g, e) = setup(100 + s, &[&FIRE_11]);
            hit(&mut g, e, Some(Wood), 2)
        })
        .sum();
    assert!((245..=292).contains(&total), "{total} from 200 hits");
}

// ---- Bane shutdown by the beating element ----

#[test]
fn el_damage_a_wood_bane_is_shut_by_metal() {
    let (mut g, e) = setup(6, &[&TROLL_GLAND]);
    let b = &g.actors[0].body;
    assert_eq!(b.bane_trigger(), Some(Metal));
    // While the gland lives, metal affinity is 5 lower: metal hits it for
    // S = -1 (metal beats wood) - 5 = -6, so 1.18.
    assert_eq!(b.base_net_affinity().get(Metal), 0.0);
    assert_eq!(b.net_affinity().get(Metal), -5.0);
    // Fire is no longer its trigger.
    hit(&mut g, e, Some(Fire), 1);
    assert_eq!(doused(&g, 0, &TROLL_GLAND), 0, "{:?}", g.log);
    assert_eq!(hit(&mut g, e, Some(Metal), 50), 59, "{:?}", g.log);
    assert_eq!(doused(&g, 0, &TROLL_GLAND), 5);
    assert!(logged(&g, "Your test troll gland is shut down by the metal and stops working (5 turns)."), "{:?}", g.log);
    assert!(g.actors[0].reactive_statuses().iter().any(|s| s == "test troll gland: shut down by metal (5 turns)"));
    // A hit for 0 still counts.
    let gland = find(&g.actors[0].body, &TROLL_GLAND);
    g.actors[0].body.part_mut(gland).unwrap().fire_doused = 0;
    hit(&mut g, e, Some(Metal), 0);
    assert_eq!(doused(&g, 0, &TROLL_GLAND), 5, "{:?}", g.log);
    // Bleeding (metal's status) landing and lasting keeps it shut.
    g.actors[0].body.part_mut(gland).unwrap().fire_doused = 0;
    assert!(g.test_inflict(0, Inflict::new(StatusKind::Bleed, 1, 9)));
    assert_eq!(doused(&g, 0, &TROLL_GLAND), 5);
    g.end_turn_effects(g.actors[0].id);
    assert_eq!(doused(&g, 0, &TROLL_GLAND), 5, "still bleeding");
}

#[test]
fn el_damage_a_water_bane_is_shut_by_earth() {
    // A seed whose earth hit doesn't also make the player Muddy: earth's
    // status would keep the fur shut and stop the count down below.
    let mut g = find_seed(7..107, |seed| {
        let (mut g, e) = setup(seed, &[&YETI_BULK, &FROST_FUR]);
        assert_eq!(g.actors[0].body.bane_trigger(), Some(Earth));
        assert_eq!(g.actors[0].body.net_affinity().get(Earth), -3.0);
        hit(&mut g, e, Some(Fire), 1);
        assert_eq!(doused(&g, 0, &FROST_FUR), 0, "fire no longer shuts the fur down: {:?}", g.log);
        hit(&mut g, e, Some(Earth), 1);
        (!g.actors[0].status.has(StatusKind::Muddy)).then_some(g)
    });
    assert_eq!(doused(&g, 0, &FROST_FUR), 3, "{:?}", g.log);
    assert!(logged(&g, "shut down by the earth"), "{:?}", g.log);
    // It counts down and works again.
    for n in (0..3).rev() {
        g.end_turn_effects(g.actors[0].id);
        assert_eq!(doused(&g, 0, &FROST_FUR), n);
    }
}

// ---- Elemental thorns ----

#[test]
fn el_damage_elemental_thorns_take_the_multiplier() {
    // The player (Metal 20: fire beats metal, 1.6) punches fire thorns of 5.
    let mut g = human_game(8);
    toughen(&mut g);
    graft(&mut g, 0, &METAL_20, None);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    graft(&mut g, e, &EMBER, None);
    let punch = g.actors[0].body.attacks().iter().position(|a| a.verb == "punch").unwrap();
    let src = g.actors[0].body.attacks()[punch].source;
    let before = hp(&g, 0, src);
    assert!((0..50).any(|_| g.test_bump(0, e, punch, false).is_some()), "never landed");
    assert_eq!(before - hp(&g, 0, src), 8, "{:?}", g.log);
    assert!(logged(&g, "takes 8 fire from the hound's test ember skin"), "{:?}", g.log);

    // Water 50 against fire thorns of 4: S 50, -0.5, they mend 2.
    let mut g = human_game(9);
    toughen(&mut g);
    graft(&mut g, 0, &WATER_50, None);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    graft(&mut g, e, &EMBER_4, None);
    let punch = g.actors[0].body.attacks().iter().position(|a| a.verb == "punch").unwrap();
    let src = g.actors[0].body.attacks()[punch].source;
    let max = g.actors[0].body.part(src).unwrap().max_hp();
    g.actors[0].body.part_mut(src).unwrap().hp = max - 3;
    assert!((0..50).any(|_| g.test_bump(0, e, punch, false).is_some()), "never landed");
    assert_eq!(hp(&g, 0, src), max - 1, "{:?}", g.log);
    assert!(logged(&g, "The fire mends your human hand by 2."), "{:?}", g.log);
}

// ---- The AI picks its better element ----

#[test]
fn el_damage_ai_picks_the_better_element() {
    let mut g = human_game(10);
    toughen(&mut g);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    graft(&mut g, e, &FIRE_HORN, None);
    graft(&mut g, e, &WATER_HORN, None);
    let horn = |g: &Game, def: &'static PartDef| {
        let b = &g.actors[e].body;
        b.attacks().iter().position(|a| b.part(a.source).is_some_and(|p| std::ptr::eq(p.def, def))).unwrap()
    };
    let (fire, water) = (horn(&g, &FIRE_HORN), horn(&g, &WATER_HORN));
    // Against Fire 4, water (1.12) beats fire (1.0).
    let lump = graft(&mut g, 0, &FIRE_4, None);
    let atks = g.actors[e].body.attacks();
    assert!((g.damage_vs(&g.actors[e], &g.actors[0], &atks[water]) - 22.4).abs() < 1e-4);
    assert_eq!(g.damage_vs(&g.actors[e], &g.actors[0], &atks[fire]), 20.0);
    assert_eq!(g.best_attack(&g.actors[e], &g.actors[0]), Some(water));
    // Against Wood 4, fire (wood feeds fire, 1.12) beats water (water
    // feeds wood, 0.88).
    g.actors[0].body.sever(lump);
    graft(&mut g, 0, &WOOD_4, None);
    assert_eq!(g.best_attack(&g.actors[e], &g.actors[0]), Some(fire));
}
