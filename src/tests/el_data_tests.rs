//! Elemental damage data (handoff/elemental-damage-build-handoff.md,
//! sections 2, 5 and 7; notes/elements/part-elements.md): which parts
//! carry which element, element-only attacks, and that every elemental
//! status comes from a part of its own element.

use crate::body::{self, DamageType, ExtraEffect, IdGen, PartDef};
use crate::creatures::{self, humanoids_b2, mutation_extras as mx, oddities_b2, undead_b2};
use crate::element::Element;
use crate::game::Species;
use crate::status::{Inflict, StatusKind};
use crate::tests::snapshot::snapshot;

/// Every inflict a part carries: its shot's and every extra effect's
/// (nested `WhenHurt` / `WhenStill` effects too).
fn inflicts(d: &PartDef) -> Vec<Inflict> {
    fn walk(e: &ExtraEffect, out: &mut Vec<Inflict>) {
        match e {
            ExtraEffect::Aura(_, i)
            | ExtraEffect::OnBitten(i)
            | ExtraEffect::OnStruck(i)
            | ExtraEffect::BiteInflict(i)
            | ExtraEffect::Burst(_, _, i)
            | ExtraEffect::ScreamWhenHit(i)
            | ExtraEffect::StrikeInflict(i)
            | ExtraEffect::ChargeInflict(i)
            | ExtraEffect::OnUse(i) => out.push(*i),
            ExtraEffect::WhenHurt(_, e) | ExtraEffect::WhenStill(e) => walk(e, out),
            _ => {}
        }
    }
    let mut out: Vec<Inflict> = d.ranged.iter().filter_map(|r| r.inflict).collect();
    for e in d.extra {
        walk(e, &mut out);
    }
    out
}

fn species(name: &str) -> Species {
    *Species::ALL.iter().find(|s| s.name() == name).unwrap_or_else(|| panic!("no species {name}"))
}

/// How many parts in `body::ALL_PARTS` carry `e`.
fn tagged(e: Element) -> usize {
    body::ALL_PARTS.iter().filter(|d| d.element == Some(e)).count()
}

/// Census: how many parts carry each element, and the total (snapshot
/// `[elements.tagged_parts]`). Started from the part-elements table (four
/// of its rows are no part of their own; the wendigo's frost heart was
/// added; Chig moved the bombardier gland from Fire to Wood) and grows
/// with every creature batch.
#[test]
fn tagged_parts_per_element() {
    let counts: Vec<(Element, usize)> = Element::ALL.iter().map(|e| (*e, tagged(*e))).collect();
    let mut text: String = counts.iter().map(|(e, n)| format!("{} {n}\n", e.name())).collect();
    text += &format!("total {}\n", counts.iter().map(|c| c.1).sum::<usize>());
    snapshot("elements.tagged_parts", &text);
}

/// Chig F5: one status per element, and only that element's parts may
/// inflict it (Burning only from Fire, Bleed only from Metal, Muddy only
/// from Earth, Freezing only from Water, Rotting only from Wood).
#[test]
fn every_elemental_status_comes_from_a_part_of_its_element() {
    let mut bad = Vec::new();
    for d in body::ALL_PARTS {
        for i in inflicts(d) {
            if let Some(e) = i.kind.element() {
                if d.element != Some(e) {
                    bad.push(format!("{} inflicts {:?} but is {:?}", d.name, i.kind, d.element));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The remapped statuses (handoff section 5, data mapping; section 7).
#[test]
fn old_inflicts_become_their_element_status() {
    let has = |d: &PartDef, kind: StatusKind| inflicts(d).iter().any(|i| i.kind == kind);
    // Frost fur Slow -> Freezing 1 for 3 turns.
    assert_eq!(creatures::FROST_FUR.element, Some(Element::Water));
    assert!(creatures::FROST_FUR.extra.contains(&ExtraEffect::OnStruck(Inflict::new(StatusKind::Freezing, 1, 3))));
    // Gravecold heart aura Weakened -> Freezing.
    assert!(mx::GRAVECOLD_HEART.extra.contains(&ExtraEffect::Aura(1, Inflict::new(StatusKind::Freezing, 1, 1))));
    assert!(!has(&mx::GRAVECOLD_HEART, StatusKind::Weakened));
    // Earthshake Slow 20 -> Muddy 2.
    let quake = &creatures::dinos_b::EARTHSHAKE_STEPS;
    assert_eq!(quake.element, Some(Element::Earth));
    assert!(quake.extra.contains(&ExtraEffect::Aura(2, Inflict::new(StatusKind::Muddy, 2, 1))));
    assert!(!has(quake, StatusKind::Slow));
    // Acid drool Exposed -> Rotting; vinegar spray AccuracyDown -> Rotting.
    assert!(mx::ACID_DROOL.extra.contains(&ExtraEffect::BiteInflict(Inflict::new(StatusKind::Rotting, 1, 3))));
    let vinegar = &creatures::arthropods_b2::VINEGAR_SPRAY;
    assert_eq!(vinegar.ranged.as_ref().unwrap().inflict, Some(Inflict::new(StatusKind::Rotting, 1, 3)));
    // Bombardier gland: Wood, its Burning becomes Rotting (Chig 12).
    let gland = &creatures::BOMBARDIER_GLAND;
    assert_eq!(gland.element, Some(Element::Wood));
    assert_eq!(gland.ranged.as_ref().unwrap().inflict, Some(Inflict::new(StatusKind::Rotting, 1, 3).with_chance(35)));
    // Lightning keeps its Stun; the petrifying gazes keep theirs.
    for d in [
        &mx::ELECTRIC_ORGAN,
        &creatures::beasts_ranged::STORM_CREST,
        &creatures::LESSER_GAZE,
        &creatures::serpents_d2::PETRIFYING_GAZE,
    ] {
        assert!(has(d, StatusKind::Stun), "{}", d.name);
    }
}

/// Chig F5: the 15 non-metal Bleed sources lost their Bleed and kept
/// their attack; the dullahan's fist (Metal) bleeds 1 for 3 turns, 30%.
#[test]
fn only_metal_parts_bleed() {
    let bleeders: Vec<&str> = body::ALL_PARTS
        .iter()
        .filter(|d| inflicts(d).iter().any(|i| i.kind == StatusKind::Bleed))
        .map(|d| d.name)
        .collect();
    snapshot("elements.bleeding_parts", &bleeders.join("\n"));
    for name in &bleeders {
        let d = body::ALL_PARTS.iter().find(|d| d.name == *name).unwrap();
        assert_eq!(d.element, Some(Element::Metal), "{name}");
    }
    let fist = &creatures::undead_t3::DULLAHAN_HAND;
    assert_eq!(fist.element, Some(Element::Metal));
    assert!(fist.extra.contains(&ExtraEffect::StrikeInflict(Inflict::new(StatusKind::Bleed, 1, 3).with_chance(30))));
    // The sharp attacks stay.
    for name in
        ["velociraptor sickle claw foot", "cassowary dagger claw", "scythe claw", "giganotosaurus long slicing head"]
    {
        let d = body::ALL_PARTS.iter().find(|d| d.name == name).unwrap();
        assert_eq!(d.attack.as_ref().map(|a| a.kind), Some(DamageType::Sharp), "{name}");
    }
}

/// Breaths, sprays, spit, glares and storm blasts are element-only (no
/// sever, no spill); bites, claws and slams that carry an element stay
/// physical.
#[test]
fn element_only_attacks() {
    let elemental: Vec<&str> = body::ALL_PARTS
        .iter()
        .filter(|d| {
            d.ranged.as_ref().is_some_and(|r| r.kind == DamageType::Elemental)
                || d.attack.as_ref().is_some_and(|a| a.kind == DamageType::Elemental)
        })
        .map(|d| d.name)
        .collect();
    snapshot("elements.element_only_attacks", &elemental.join("\n"));
    // Every element-only attack has an element to deal.
    for d in body::ALL_PARTS.iter().filter(|d| elemental.contains(&d.name)) {
        assert!(d.element.is_some(), "{}", d.name);
    }
    // Physical + element stays physical.
    assert_eq!(oddities_b2::GOLEM_FIST.attack.as_ref().unwrap().kind, DamageType::Blunt);
    assert_eq!(humanoids_b2::BOULDER_HURL.ranged.as_ref().unwrap().kind, DamageType::Blunt);
    assert_eq!(creatures::arthropods_ranged::PISTOL_CLAW.ranged.as_ref().unwrap().kind, DamageType::Blunt);
}

/// Chig F14: the wendigo has a frost heart (Water 1) and its bites may
/// freeze (power 1, 3 turns, 50%).
#[test]
fn the_wendigo_has_a_frost_heart() {
    let b = species("wendigo").body(&mut IdGen::default());
    let heart = b.parts.iter().find(|p| std::ptr::eq(p.def, &undead_b2::FROST_HEART)).expect("a frost heart");
    assert_eq!(heart.def.element, Some(Element::Water));
    assert_eq!(heart.def.size, 1);
    assert!(undead_b2::FROST_HEART
        .extra
        .contains(&ExtraEffect::BiteInflict(Inflict::new(StatusKind::Freezing, 1, 3).with_chance(50))));
    assert!(body::ALL_PARTS.iter().any(|d| std::ptr::eq(*d, &undead_b2::FROST_HEART)));
    // Water 1 heart + Water 4 torso.
    assert_eq!(b.raw_affinity().get(Element::Water), 5.0);
}

/// Chig F13: the ooze's membrane is Wood (acid), its jelly body Water.
#[test]
fn ooze_is_water_and_wood() {
    let a = species("ooze").body(&mut IdGen::default()).raw_affinity();
    assert_eq!((a.get(Element::Water), a.get(Element::Wood)), (2.0, 1.0));
}

/// Whole-body raw affinity of every species with an element (table (b)
/// of part-elements.md, as built), in `Species::ALL` order (snapshot
/// `[elements.species_affinity]`). Pins the tagging so a shared part
/// can't leak an element into another species unseen.
#[test]
fn species_affinity_totals() {
    let mut got = Vec::new();
    for s in Species::ALL.iter() {
        let a = s.body(&mut IdGen::default()).raw_affinity();
        for e in Element::ALL {
            if a.get(e) != 0.0 {
                got.push(format!("{} {} {}", s.name(), e.name(), a.get(e)));
            }
        }
    }
    snapshot("elements.species_affinity", &got.join("\n"));
}
