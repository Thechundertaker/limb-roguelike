//! Consistency audit, phase 2 (findings 48-51): guards on point values.
//!
//! - Extras that do the same thing cost the same.
//! - Every armored part carries the armour bonus.
//! - An effect a body uses once (a leap, burrowing, making attackers
//!   hesitate) is paid for once per body, however many parts carry it.
//! - No two different parts share a name.

use crate::body::{Category, ExtraEffect, IdGen, PartDef};
use crate::creatures::points::{body_points, pt_once_per_body, ONCE_PER_BODY_BONUS};
use crate::creatures::points_el::pt_element_bonus;
use crate::creatures::{dinos_a, dinos_b, effects_d1};
use crate::game::Species;
use crate::test_util::every_part;
use std::collections::BTreeMap;

/// What an armored part pays for its armour in `point_bonus`.
const ARMOUR_BONUS: f32 = 0.5;

/// Everything an extra does, without its name, HP and size: its effects,
/// its own attack and shot (without their verbs) and its armour.
fn what_it_does(d: &PartDef) -> String {
    let attack = d.attack.as_ref().map(|a| (a.damage, a.size, a.kind));
    let shot = d.ranged.as_ref().map(|r| (r.damage, r.size, r.kind, r.range, r.charges, r.recharge, r.inflict));
    format!("{:?} attack {:?} shot {:?} armored {}", d.extra, attack, shot, d.armored)
}

/// Pairs of extras that do the same thing and may still differ in price,
/// each with its reason. Keep it short.
const SAME_EFFECT_PRICE_EXCEPTIONS: &[(&str, &str, &str)] = &[];

#[test]
fn extras_that_do_the_same_thing_cost_the_same() {
    let mut by_effect: BTreeMap<String, Vec<&'static PartDef>> = BTreeMap::new();
    for d in every_part().into_iter().filter(|d| d.category == Category::Extra) {
        by_effect.entry(what_it_does(d)).or_default().push(d);
    }
    let excepted = |a: &str, b: &str| {
        SAME_EFFECT_PRICE_EXCEPTIONS.iter().any(|(x, y, _)| (*x == a && *y == b) || (*x == b && *y == a))
    };
    let mut bad = Vec::new();
    for (what, defs) in &by_effect {
        let first = defs[0];
        for d in &defs[1..] {
            if d.point_bonus != first.point_bonus && !excepted(first.name, d.name) {
                bad.push(format!("{} ({}) vs {} ({}): {what}", first.name, first.point_bonus, d.name, d.point_bonus));
            }
        }
    }
    assert!(bad.is_empty(), "same effects, different point bonus:\n{}", bad.join("\n"));
    // The allow-list holds only real parts.
    let names: Vec<&str> = every_part().iter().map(|d| d.name).collect();
    for (a, b, why) in SAME_EFFECT_PRICE_EXCEPTIONS {
        assert!(names.contains(a) && names.contains(b) && !why.is_empty(), "stale exception: {a} / {b}");
    }
}

/// The same for parts that are not extras (a head with a venomous bite,
/// a burrowing claw): their stats are priced by the stat formula, so the
/// hand bonus pays for the effects and the armour alone.
const SAME_EFFECT_PRICE_EXCEPTIONS_OTHER: &[(&str, &str, &str)] = &[];

#[test]
fn other_parts_with_the_same_effects_carry_the_same_bonus() {
    let mut by_effect: BTreeMap<String, Vec<&'static PartDef>> = BTreeMap::new();
    for d in every_part().into_iter().filter(|d| d.category != Category::Extra && !d.extra.is_empty()) {
        by_effect.entry(format!("{:?} armored {}", d.extra, d.armored)).or_default().push(d);
    }
    let excepted = |a: &str, b: &str| {
        SAME_EFFECT_PRICE_EXCEPTIONS_OTHER.iter().any(|(x, y, _)| (*x == a && *y == b) || (*x == b && *y == a))
    };
    let mut bad = Vec::new();
    for (what, defs) in &by_effect {
        let first = defs[0];
        for d in &defs[1..] {
            if d.point_bonus != first.point_bonus && !excepted(first.name, d.name) {
                bad.push(format!("{} ({}) vs {} ({}): {what}", first.name, first.point_bonus, d.name, d.point_bonus));
            }
        }
    }
    assert!(bad.is_empty(), "same effects, different point bonus:\n{}", bad.join("\n"));
}

#[test]
fn every_armored_part_carries_the_armour_bonus() {
    let bare: Vec<&str> =
        every_part().into_iter().filter(|d| d.armored && d.point_bonus < ARMOUR_BONUS).map(|d| d.name).collect();
    assert!(bare.is_empty(), "armored parts without the +{ARMOUR_BONUS} armour bonus: {bare:?}");
}

#[test]
fn no_two_parts_share_a_name() {
    let mut by_name: BTreeMap<&str, usize> = BTreeMap::new();
    for d in every_part() {
        *by_name.entry(d.name).or_default() += 1;
    }
    let twice: Vec<&str> = by_name.into_iter().filter(|(_, n)| *n > 1).map(|(name, _)| name).collect();
    assert!(twice.is_empty(), "different parts with one name: {twice:?}");
}

// ---- Finding 50: an effect that does not stack is paid for once ----

#[test]
fn a_part_with_a_once_per_body_effect_pays_for_it() {
    // `body_points` gives `ONCE_PER_BODY_BONUS` back for every carrier
    // past the first, so every carrier must have paid it.
    for d in every_part() {
        if d.point_value() > 0.0 && d.extra.iter().any(|e| pt_once_per_body(e).is_some()) {
            assert!(d.point_bonus >= ONCE_PER_BODY_BONUS, "{} carries a leap, burrow or hesitate for free", d.name);
        }
    }
}

/// The parts' points added up as `body_points` does before it gives
/// anything back: element bonuses summed, then rounded up once to 0.5 steps.
fn plain_sum<'a>(defs: impl Iterator<Item = &'a PartDef>) -> f32 {
    let (mut sum, mut el) = (0.0, 0.0);
    for d in defs {
        sum += d.point_value() - pt_element_bonus(d);
        el += pt_element_bonus(d);
    }
    sum + if el > 0.0 { ((el * 2.0) - 1e-3).ceil().max(1.0) / 2.0 } else { 0.0 }
}

#[test]
fn a_body_pays_once_for_an_effect_that_does_not_stack() {
    // Four paddle legs, one leap: three of the four bonuses come back.
    let b = Species::Nothosaurus.body(&mut IdGen::default());
    let legs = b.parts.iter().filter(|p| p.def.extra.iter().any(|e| matches!(e, ExtraEffect::Leap(..)))).count();
    assert_eq!(legs, 4);
    let sum = plain_sum(b.parts.iter().map(|p| p.def));
    assert!((b.total_points() - (sum - 3.0 * ONCE_PER_BODY_BONUS)).abs() < 1e-4);
    // Burrowing claws likewise.
    let b = Species::Mole.body(&mut IdGen::default());
    let claws = b.parts.iter().filter(|p| p.def.extra.contains(&ExtraEffect::Burrow)).count();
    assert!(claws >= 2);
    let sum = plain_sum(b.parts.iter().map(|p| p.def));
    assert!((b.total_points() - (sum - (claws - 1) as f32 * ONCE_PER_BODY_BONUS)).abs() < 1e-4);
    // Different kinds are counted apart, and stats that add up (evasion
    // on both legs, say) are never given back.
    let leap = &dinos_a::NOTHOSAURUS_PADDLE;
    let burrow = &effects_d1::MOLE_DIGGING_CLAW;
    let each = plain_sum([leap, burrow].into_iter());
    assert!((body_points([leap, burrow].into_iter()) - each).abs() < 1e-4);
    let twice = plain_sum([leap, burrow, leap, burrow].into_iter());
    assert!((body_points([leap, burrow, leap, burrow].into_iter()) - (twice - 2.0 * ONCE_PER_BODY_BONUS)).abs() < 1e-4);
    for s in Species::ALL {
        let b = s.body(&mut IdGen::default());
        let sum = plain_sum(b.parts.iter().map(|p| p.def));
        let carries = b.parts.iter().any(|p| p.def.extra.iter().any(|e| pt_once_per_body(e).is_some()));
        assert!(b.total_points() <= sum + 1e-4 && (carries || (b.total_points() - sum).abs() < 1e-4), "{}", s.name());
        assert!(b.total_points() > 0.0, "{}", s.name());
    }
}

// ---- Finding 51: one designed effect, one price ----

#[test]
fn herd_anger_and_giganotosaurus_fury_match() {
    assert_eq!(dinos_b::HERD_ANGER.extra, dinos_b::GIGANOTOSAURUS_FURY.extra);
    assert_eq!(dinos_b::HERD_ANGER.point_bonus, dinos_b::GIGANOTOSAURUS_FURY.point_bonus);
    assert_eq!(dinos_b::HERD_ANGER.point_value(), dinos_b::GIGANOTOSAURUS_FURY.point_value());
}
