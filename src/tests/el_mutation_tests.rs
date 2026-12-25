//! Elemental damage build, mutation agent: element pick (handoff section
//! 8) and element point prices (section 9).

use crate::body::{self, AttackDef, Body, Category, DamageType, IdGen, PartDef, BLANK};
use crate::creatures::points_el::{pt_element_bonus, PT_AFFINITY, PT_LIGHTNING_AFFINITY, PT_LIGHTNING_ATTACK};
use crate::element::Element;
use crate::game::Species;
use crate::mutate::{
    self, finish_handmade_kind, generate, mutate_further, pick_element_once, roll_first_element, surcharge, History,
    Kind, Role,
};
use crate::rng::Rng;

/// A neutral test-only extra (not in the catalogue, so the data agent's
/// tagging never moves these numbers).
static PLAIN: PartDef = PartDef { name: "el test lump", category: Category::Extra, size: 1, ..BLANK };
/// The same at size 3.
static PLAIN3: PartDef = PartDef { name: "el test lump", category: Category::Extra, size: 3, ..BLANK };
/// A test-only biting head, size 2.
static BITER: PartDef = PartDef {
    name: "el test biter",
    category: Category::Head,
    size: 2,
    attack: Some(AttackDef { verb: "bite", damage: (1, 3), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};

fn rat() -> Body {
    Species::Rat.body(&mut IdGen::default())
}

/// Generated rats with an element pick in them.
fn elemental_rats(n: usize) -> Vec<Kind> {
    (0..4000u64)
        .map(|seed| generate(Species::Rat, Role::Low, mutate::species_points(Species::Rat) + 6.0, &mut Rng::new(seed)))
        .filter(|k| k.history.element.is_some())
        .take(n)
        .collect()
}

/// Float equality with a little slack (element bonuses aren't rounded).
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn element_points_follow_size() {
    // +0.15 a size point, not rounded per part (`body_points` rounds a
    // body's element total once).
    let el = |d: &'static PartDef, e| pt_element_bonus(body::elemented(d, e));
    assert_eq!(PT_AFFINITY, 0.15);
    assert_eq!(pt_element_bonus(&PLAIN), 0.0, "a neutral part pays nothing");
    assert!(close(el(&PLAIN, Element::Fire), 0.15), "size 1");
    assert!(close(el(&PLAIN3, Element::Water), 0.45), "size 3");
    assert!(close(el(body::resized(&PLAIN, 2), Element::Wood), 0.3));
    assert!(close(el(body::resized(&PLAIN, 4), Element::Earth), 0.6));
    // Every cycle element costs the same; an attack's element is free.
    for e in Element::FIVE {
        assert!(close(el(&BITER, e), 0.3), "{e:?}");
        assert!(close(body::elemented(&BITER, e).point_value(), BITER.point_value() + 0.3), "{e:?}");
    }
    assert!(close(body::elemented(&PLAIN3, Element::Metal).point_value(), PLAIN3.point_value() + 0.45));
}

#[test]
fn lightning_costs_more() {
    assert_eq!((PT_LIGHTNING_AFFINITY, PT_LIGHTNING_ATTACK), (0.25, 0.5));
    let l = |d: &'static PartDef| pt_element_bonus(body::elemented(d, Element::Lightning));
    // Affinity only: 0.25 a size point.
    assert!(close(l(&PLAIN), 0.25));
    assert!(close(l(&PLAIN3), 0.75));
    // With an attack: +0.5 more for the part.
    assert!(close(l(&BITER), 2.0 * 0.25 + 0.5));
    assert!(close(body::elemented(&BITER, Element::Lightning).point_value(), BITER.point_value() + 1.0));
}

#[test]
fn element_points_stay_in_quarter_steps() {
    // A part's value before its element is in 0.25 steps (0.5 steps, or
    // `body::POINT_FLOOR`); a body's total, with its element bonuses
    // rounded once (up to 0.5), is too.
    let quarter = |v: f32| ((v * 4.0).round() - v * 4.0).abs() < 1e-4;
    for size in 1..=5 {
        for e in Element::ALL {
            for d in [&PLAIN, &BITER] {
                let def = body::elemented(body::resized(d, size), e);
                let v = def.point_value() - pt_element_bonus(def);
                assert!(quarter(v), "size {size} {e:?}: {v}");
                let total = crate::creatures::points::body_points([def, def, &PLAIN3].into_iter());
                assert!(quarter(total), "size {size} {e:?}: body {total}");
            }
        }
    }
}

#[test]
fn elemented_copies_are_shared_and_never_chain() {
    let fire = body::elemented(&PLAIN, Element::Fire);
    assert!(std::ptr::eq(fire, body::elemented(&PLAIN, Element::Fire)), "one copy per element");
    let water = body::elemented(fire, Element::Water);
    assert!(std::ptr::eq(water, body::elemented(&PLAIN, Element::Water)), "copies are made from the original");
    assert!(std::ptr::eq(body::unelemented(water), &PLAIN));
    assert!(std::ptr::eq(body::unelemented(&PLAIN), &PLAIN));
    assert_eq!(
        (fire.name, fire.size, fire.category, fire.element),
        (PLAIN.name, PLAIN.size, PLAIN.category, Some(Element::Fire))
    );
    // A resized copy keeps its size.
    let big = body::elemented(body::resized(&PLAIN, 3), Element::Earth);
    assert_eq!((big.size, big.element), (3, Some(Element::Earth)));
}

#[test]
fn the_first_pick_converts_the_root_head() {
    let mut seen = 0;
    for seed in 0..200 {
        let b = rat();
        let root = (b.parts[0].id, b.parts[0].def);
        let (b, h, done) = pick_element_once(Species::Rat, b, History::default(), 5.0, &mut Rng::new(seed));
        assert!(done);
        let e = h.element.expect("the first pick chooses an element");
        assert_eq!(h.elemented.len(), 1, "only the root head");
        assert!(h.elemented[0].0 == root.0 && std::ptr::eq(h.elemented[0].1, root.1));
        assert_eq!(b.parts[0].def.element, Some(e));
        assert!(std::ptr::eq(body::unelemented(b.parts[0].def), root.1));
        assert!(b.parts[1..].iter().all(|p| p.def.element.is_none()), "nothing else changed");
        seen += 1;
    }
    assert_eq!(seen, 200);
    // In generated creatures too: the root head is the first part converted.
    // A head whose extra lends its bite an element of its own (septic
    // saliva's rot) can't be converted (`part_convertible`), so the pick
    // starts elsewhere: those rats are left out.
    for k in elemental_rats(40) {
        let root = k.proto.parts[0].id;
        let lent = k.proto.children(root).into_iter().filter_map(|c| k.proto.part(c)).any(|c| {
            c.def.category == crate::body::Category::Extra
                && c.def.element.is_some()
                && c.def.element != k.history.element
        });
        if lent {
            continue;
        }
        let e = k.history.element.unwrap();
        // A head that holds an extra lending it a bite status (septic
        // saliva) can't be converted (`part_convertible`), so the pick starts
        // elsewhere. Creature batch 3's new parts shifted the rolls so one
        // rat grew septic saliva. An attackless extra's strike status lends
        // the bite one too (a cerberus rat's hellhound maw, `lends_element_to_bite`);
        // creature batch 3's dragons and serpents shifted the rolls onto one.
        let head = k.proto.parts[0].id;
        let lent = k.proto.children(head).into_iter().filter_map(|c| k.proto.part(c)).any(|c| {
            c.def.extra.iter().any(|x| match x {
                crate::body::ExtraEffect::BiteInflict(i) => c.def.element.is_some() || i.element().is_some(),
                crate::body::ExtraEffect::StrikeInflict(i) => {
                    c.def.attack.is_none() && (c.def.element.is_some() || i.element().is_some())
                }
                _ => false,
            })
        });
        if lent {
            continue;
        }
        // Nor one holding an extra of the picked element itself (a
        // hellhound maw on a fire rat). Creature batch 3 humanoids shifted
        // the rolls so one rat grew one.
        let own = k
            .proto
            .children(head)
            .into_iter()
            .filter_map(|c| k.proto.part(c))
            .any(|c| c.def.category == crate::body::Category::Extra && c.def.element.is_some());
        if own {
            continue;
        }
        // batch 4 mundane: nor one that grew a part born with an element
        // (the orca flipper joined the growth pool and shifted the rolls):
        // the pick may start next to that part.
        let born = k
            .proto
            .parts
            .iter()
            .any(|p| p.def.element.is_some() && !k.history.elemented.iter().any(|(id, _)| *id == p.id));
        if born {
            continue;
        }
        assert_eq!(k.history.elemented[0].0, k.proto.parts[0].id, "{}", k.name);
        assert_eq!(k.proto.parts[0].def.element, Some(e), "{}", k.name);
        for (id, _) in &k.history.elemented {
            assert_eq!(k.proto.part(*id).unwrap().def.element, Some(e), "{}", k.name);
        }
    }
}

#[test]
fn a_pick_it_cannot_afford_does_nothing() {
    // (A rat's size-1 head's 0.15 rounds to nothing on the body's total,
    // so that pick would be free: give it a size-3 head, 0.45 -> 0.5.)
    let mut b = rat();
    let root = b.parts[0].id;
    b.replace_def(root, body::resized(b.parts[0].def, 3));
    let (b, h, done) = pick_element_once(Species::Rat, b, History::default(), 0.0, &mut Rng::new(1));
    assert!(!done);
    assert!(h.element.is_none() && h.elemented.is_empty());
    assert!(b.parts.iter().all(|p| p.def.element.is_none()));
}

#[test]
fn later_picks_prefer_parts_without_an_element() {
    let mut b = rat();
    let mut history = History::default();
    // Root head already fire, one other part water: the creature's
    // element is fire.
    let root = b.parts[0].id;
    b.replace_def(root, body::elemented(b.parts[0].def, Element::Fire));
    history.element = Some(Element::Fire);
    history.elemented.push((root, body::unelemented(b.parts[0].def)));
    let water = b.parts[1].id;
    b.replace_def(water, body::elemented(b.parts[1].def, Element::Water));
    let neutral = b.parts.iter().filter(|p| p.def.element.is_none()).count();
    assert!(neutral >= 2, "a rat has neutral parts");
    let mut rng = Rng::new(7);
    for i in 0..neutral {
        let (nb, nh, done) = pick_element_once(Species::Rat, b, history, 50.0, &mut rng);
        (b, history) = (nb, nh);
        assert!(done);
        assert_eq!(b.part(water).unwrap().def.element, Some(Element::Water), "pick {i}: the water part waits");
        assert_eq!(history.element, Some(Element::Fire));
    }
    assert!(b.parts.iter().all(|p| p.def.element.is_some()));
    // Only then is the water part converted.
    let (b, history, done) = pick_element_once(Species::Rat, b, history, 50.0, &mut rng);
    assert!(done);
    assert_eq!(b.part(water).unwrap().def.element, Some(Element::Fire));
    assert!(b.parts.iter().all(|p| p.def.element == Some(Element::Fire)));
    // And with every part fire, nothing is left to pick.
    let (_, _, done) = pick_element_once(Species::Rat, b, history, 50.0, &mut rng);
    assert!(!done);
}

#[test]
fn the_name_reads_fire_rat() {
    let mut b = rat();
    let mut history = History::default();
    let root = b.parts[0].id;
    history.elemented.push((root, b.parts[0].def));
    history.element = Some(Element::Fire);
    b.replace_def(root, body::elemented(b.parts[0].def, Element::Fire));
    let k = finish_handmade_kind(Species::Rat, b, history);
    assert_eq!(k.name, "fire rat");
    assert_eq!(k.changes, vec!["fire rat head".to_string()]);
    // A size-1 head's 0.15 rounds up to 0.5 on the body's total.
    assert_eq!(k.points, mutate::species_points(Species::Rat) + 0.5);
    // Generated ones with no other change read the same way.
    let mut plain = 0;
    let small = (0..4000u64)
        .map(|seed| generate(Species::Rat, Role::Low, mutate::species_points(Species::Rat) + 1.0, &mut Rng::new(seed)))
        .filter(|k| k.history.element.is_some())
        .take(50);
    for k in elemental_rats(200).into_iter().chain(small) {
        let e = k.history.element.unwrap();
        assert!(k.name.contains(&format!("{} ", e.name())), "{}", k.name);
        if k.history.added.is_empty() && k.history.swapped.is_empty() && k.history.donor.is_none() {
            assert_eq!(k.name, format!("{} rat", e.name()));
            plain += 1;
        }
    }
    assert!(plain > 0, "some rat is only elemental");
}

#[test]
fn the_guardian_keeps_its_element() {
    let mut seen = 0;
    for (i, k) in elemental_rats(60).into_iter().enumerate() {
        let e = k.history.element.unwrap();
        let guardian = mutate_further(&k, k.points * 2.0, &mut Rng::new(i as u64));
        assert_eq!(guardian.history.element, Some(e), "{}", guardian.name);
        assert!(guardian.name.contains(&format!("{} ", e.name())), "{}", guardian.name);
        // An elemented part keeps the element, unless a swap put a part in
        // its place that can't take it (review finding 5): that part comes
        // as it is and is no longer an element pick's.
        for (id, _) in &k.history.elemented {
            let kept = guardian.history.elemented.iter().any(|(p, _)| p == id);
            if kept {
                assert_eq!(
                    guardian.proto.part(*id).unwrap().def.element,
                    Some(e),
                    "{}: an elemented part lost it",
                    guardian.name
                );
            } else {
                // (A swapped part that mutation had added stays listed as
                // added only.)
                let swapped =
                    guardian.history.swapped.iter().any(|(p, _)| p == id) || guardian.history.added.contains(id);
                assert!(swapped, "{}: dropped without a swap", guardian.name);
            }
        }
        // (A converted body also carries the conversion surcharge.)
        assert_eq!(guardian.points, guardian.proto.total_points() + surcharge(&guardian.history));
        assert!(
            mutate::budget_spent(&guardian.proto) + surcharge(&guardian.history) <= k.points * 2.0 + 1e-3,
            "{}",
            guardian.name
        );
        seen += 1;
    }
    assert_eq!(seen, 60);
}

#[test]
fn points_hold_through_element_picks() {
    let mut elemental = 0;
    for seed in 0..120u64 {
        let mut rng = Rng::new(seed);
        for budget in [6.0, 12.0, 25.0, 45.0] {
            let k = mutate::make_kind(Role::Medium, budget, &mut rng);
            // (A converted body also carries the conversion surcharge.)
            assert_eq!(k.points, k.proto.total_points() + surcharge(&k.history), "{}", k.name);
            assert_eq!((k.points * 4.0).fract(), 0.0, "{}: {}", k.name, k.points);
            assert!(mutate::budget_spent(&k.proto) + surcharge(&k.history) <= budget + 1e-3, "{}", k.name);
            elemental += k.history.element.is_some() as u32;
            let guardian = mutate_further(&k, budget * 2.0, &mut rng);
            assert_eq!(
                guardian.points,
                guardian.proto.total_points() + surcharge(&guardian.history),
                "{}",
                guardian.name
            );
            assert_eq!((guardian.points * 4.0).fract(), 0.0, "{}", guardian.name);
            assert!(
                mutate::budget_spent(&guardian.proto) + surcharge(&guardian.history) <= budget * 2.0 + 1e-3,
                "{}",
                guardian.name
            );
        }
    }
    assert!(elemental > 50, "only {elemental} elemental kinds");
}

#[test]
fn lightning_is_one_pick_in_twenty() {
    let mut rng = Rng::new(3);
    let mut counts = [0u32; 6];
    let n = 40_000;
    for _ in 0..n {
        counts[roll_first_element(&mut rng).index()] += 1;
    }
    let share = |c: u32| c as f64 / n as f64;
    assert!((share(counts[Element::Lightning.index()]) - 0.05).abs() < 0.006, "{counts:?}");
    for e in Element::FIVE {
        assert!((share(counts[e.index()]) - 0.19).abs() < 0.01, "{e:?} {counts:?}");
    }
}
