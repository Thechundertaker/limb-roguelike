use super::*;
use crate::game::{Action, Game, Temperament};

const BUDGETS: [f32; 9] = [4.0, 6.0, 8.0, 10.0, 12.5, 15.0, 20.0, 30.0, 45.0];
const ROLES: [Role; 3] = [Role::Low, Role::Medium, Role::Loner];

#[test]
fn a_describing_word_goes_back_to_its_noun() {
    for (word, noun) in [
        ("buckled", "buckle"),
        ("webbed", "web"),
        ("spiked", "spike"),
        ("ridged", "ridge"),
        ("shelled", "shell"),
        ("horned", "horn"),
        ("curled", "curl"),
    ] {
        assert_eq!(without_ed(word), noun);
    }
}

fn def_named(name: &str) -> &'static PartDef {
    body::ALL_PARTS.iter().copied().find(|d| d.name == name).unwrap_or_else(|| panic!("no part named {name}"))
}

/// Every part but the root sits in exactly one slot of a part in the
/// body, in a slot of its own category, and every slot points at a
/// part that exists.
fn assert_sound(b: &Body, what: &str) {
    assert!(b.is_alive(), "{what}: dead");
    assert_eq!(b.parts[0].category(), Category::Head, "{what}: the root is a head");
    let ids: HashSet<PartId> = b.parts.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), b.parts.len(), "{what}: part ids are unique");
    for p in &b.parts {
        assert_eq!(p.slots.len(), p.slot_kinds.len(), "{what}");
        assert_eq!(p.slots.len(), p.slot_origins.len(), "{what}");
        assert_eq!(p.hp, p.max_hp(), "{what}: {} starts whole", p.name());
        for c in p.slots.iter().flatten() {
            assert!(ids.contains(c), "{what}: {} holds a part that is not there", p.name());
        }
        let holders: Vec<(&Part, usize)> = b
            .parts
            .iter()
            .flat_map(|h| h.slots.iter().enumerate().filter(|(_, s)| **s == Some(p.id)).map(move |(i, _)| (h, i)))
            .collect();
        if p.id == b.parts[0].id {
            assert!(holders.is_empty(), "{what}: the root hangs from nothing");
        } else {
            assert_eq!(holders.len(), 1, "{what}: {} is held once", p.name());
            let (h, i) = holders[0];
            assert_eq!(h.slot_kinds[i], p.category(), "{what}: {} is in a slot of its kind", p.name());
        }
    }
    // Everything is reachable from the root.
    assert_eq!(b.branch(b.parts[0].id).len(), b.parts.len(), "{what}: one connected body");
}

/// (kind of part, acceptance, where each slot's part sits in the list).
fn shape(b: &Body) -> Vec<(usize, u32, Vec<Option<usize>>)> {
    b.parts
        .iter()
        .map(|p| {
            let slots = p.slots.iter().map(|s| s.map(|id| b.parts.iter().position(|q| q.id == id).unwrap())).collect();
            (addr(p.def), (p.acceptance * 100.0) as u32, slots)
        })
        .collect()
}

/// 150 seeds of every budget and role, with the budget each was made
/// on. Made once and shared: six tests look at the same types.
fn many_kinds(mut each: impl FnMut(&Kind, f32)) {
    static KINDS: OnceLock<Vec<(Kind, f32)>> = OnceLock::new();
    let kinds = KINDS.get_or_init(|| {
        let mut out = Vec::new();
        for seed in 0..150 {
            let mut rng = Rng::new(seed);
            for budget in BUDGETS {
                for role in ROLES {
                    out.push((make_kind(role, budget, &mut rng), budget));
                }
            }
        }
        out
    });
    for (k, budget) in kinds {
        each(k, *budget);
    }
}

#[test]
fn the_total_never_goes_over_the_budget() {
    many_kinds(|k, budget| {
        assert!(k.points <= budget, "{} is {} on a budget of {budget}", k.name, k.points);
        assert!(budget_spent(&k.proto) <= budget, "{} spent {} of {budget}", k.name, budget_spent(&k.proto));
        assert_eq!(k.points, k.proto.total_points() + surcharge(&k.history));
    });
    // Straight from a template too, with almost nothing to spend.
    for s in Species::ALL {
        let base = species_points(s);
        for extra in [0.0, 0.3, 0.5, 1.0, 2.5, 7.0] {
            let k = generate(s, Role::Low, base + extra, &mut Rng::new(s as u64 + 7));
            assert!(budget_spent(&k.proto) <= base + extra, "{}", k.name);
        }
    }
}

#[test]
fn budgets_are_mostly_used_up() {
    // Nothing cheaper than the smallest part should be left unspent,
    // give or take what acceptance cannot buy.
    let (mut spent, mut total) = (0.0, 0.0);
    many_kinds(|k, budget| {
        spent += budget_spent(&k.proto);
        total += budget;
    });
    assert!(spent / total > 0.97, "only {:.1}% of the budgets was spent", 100.0 * spent / total);
}

#[test]
fn every_generated_body_is_sound() {
    many_kinds(|k, _| assert_sound(&k.proto, k.name));
}

#[test]
fn slow_the_root_head_never_changes() {
    for s in Species::ALL {
        let template = s.body(&mut IdGen::default());
        let root = template.parts[0].def;
        for seed in 0..8 {
            let k = generate(s, Role::Loner, species_points(s) + 4.0 * (seed as f32 + 1.0), &mut Rng::new(seed));
            // An element pick converts the root head to an elemented
            // copy: compare the part it was made from.
            let head = body::unelemented(k.proto.parts[0].def);
            if k.history.donor.is_none() {
                assert!(std::ptr::eq(head, root), "{}: the root head was replaced", k.name);
            } else {
                // A converted creature's head is its own head, bigger.
                assert_eq!(head.name, root.name);
                // Worth the same but for the affinity its new size
                // gives (an elemental head's element is priced by size).
                let el = crate::creatures::points_el::pt_element_bonus;
                assert!((head.point_value() - el(head) - (root.point_value() - el(root))).abs() < 1e-4);
                assert_eq!(head.element, root.element);
                assert!(head.size >= root.size);
            }
            let guardian = mutate_further(&k, k.points * 2.0, &mut Rng::new(seed));
            assert_eq!(guardian.proto.parts[0].def.name, root.name);
            assert_eq!(guardian.proto.parts[0].id, k.proto.parts[0].id);
        }
    }
}

#[test]
fn only_the_loner_reaches_intelligence_tier_3() {
    let mut smart_loners = 0;
    for seed in 0..300 {
        let mut rng = Rng::new(seed);
        for budget in [8.0, 15.0, 25.0, 40.0] {
            for role in [Role::Low, Role::Medium, Role::Backfill] {
                let k = make_kind(role, budget, &mut rng);
                assert!(k.proto.intelligence_tier() < 3, "{} ({role:?}) is tier 3", k.name);
            }
            smart_loners += (make_kind(Role::Loner, budget, &mut rng).proto.intelligence_tier() >= 3) as u32;
        }
    }
    // The reroll is doing real work: mutation does reach tier 3.
    assert!(smart_loners > 0, "no loner ever came out tier 3");
}

#[test]
fn slow_a_conversion_keeps_the_heads_and_takes_the_donor_body() {
    let mut seen = 0;
    many_kinds(|k, _| {
        let Some(donor) = k.history.donor else { return };
        seen += 1;
        assert!(donor.tier() > k.species.tier(), "{}: the donor is a higher tier", k.name);
        let template = k.species.body(&mut IdGen::default());
        let theirs = donor.body(&mut IdGen::default());
        let heads =
            |b: &Body| b.parts.iter().filter(|p| p.category() == Category::Head).map(|p| p.def).collect::<Vec<_>>();
        // Every head is one of the template's own kinds of head (added
        // heads are more of the root head), at the donor head's size.
        let size = theirs.parts[0].def.size;
        for h in heads(&k.proto) {
            assert!(heads(&template).iter().any(|t| t.name == h.name), "{}: a {} is not its own head", k.name, h.name);
            assert_eq!(h.size, size.max(template.parts[0].def.size), "{}: head size", k.name);
        }
        assert!(heads(&k.proto).len() >= heads(&template).len());
        // The torso(s) are the donor's, and nothing of the template's
        // body is left.
        // (An element pick may have elemented some: compare the parts
        // they were made from.)
        let structurals = |b: &Body| {
            b.parts
                .iter()
                .filter(|p| p.category() == Category::Structural)
                .map(|p| addr(body::unelemented(p.def)))
                .collect::<Vec<_>>()
        };
        assert_eq!(structurals(&k.proto), structurals(&theirs), "{}", k.name);
        for p in k.proto.parts.iter().filter(|p| p.category() != Category::Head) {
            let base = body::unelemented(p.def);
            assert!(
                theirs.parts.iter().any(|d| std::ptr::eq(d.def, base)),
                "{}: {} is not a {} part",
                k.name,
                p.name(),
                donor.name()
            );
        }
        // Letter from the template, case from the new size class.
        assert_eq!(k.glyph.to_ascii_lowercase(), k.species.glyph().to_ascii_lowercase());
        assert_eq!(k.glyph.is_ascii_uppercase(), k.proto.size_class() >= 4, "{}", k.name);
        assert_eq!(k.bold, k.proto.size_class() >= 5);
        // The donor's name, with its element word swapped if the
        // element pick changed it ("rock kraken" to "fire kraken").
        let own_donor = k
            .history
            .element
            .and_then(|e| swap_element_word(short_name(donor), e))
            .unwrap_or_else(|| short_name(donor).to_string());
        let own_swapped = k.history.element.is_some_and(|e| swap_element_word(k.species.name(), e).is_some());
        if !own_swapped {
            assert!(k.name.ends_with(&naming::donor_name(&own_donor, k.species.name())), "{}", k.name);
        }
        assert_eq!(k.changes[0], facts().of(donor).conversion);
    });
    assert!(seen > 50, "only {seen} conversions");
}

#[test]
fn a_word_two_names_share_is_said_once() {
    assert_eq!(donor_name("dragon", "rat"), "dragon rat");
    assert_eq!(donor_name("bone giant", "giant orchid mantis"), "bone giant orchid mantis");
    assert_eq!(donor_name("king crab", "crab"), "king crab");
    assert_eq!(donor_name("vampire", "vampire bat"), "vampire-bodied vampire bat");
    assert_eq!(donor_name("crab", "crab"), "crab-bodied crab");
}

/// Every donor with every species, of any element, and every word a part
/// gives.
#[test]
fn no_name_says_a_word_twice_in_a_row() {
    let doubled = |name: &str| {
        let words: Vec<&str> = name.split(' ').collect();
        words.windows(2).any(|w| w[0] == w[1])
    };
    let words: Vec<String> = body::ALL_PARTS.iter().map(|d| describing_word(d)).collect();
    for own in Species::ALL.iter().map(|s| s.name()) {
        let mut owns = vec![own.to_string()];
        owns.extend(Element::FIVE.into_iter().filter_map(|e| swap_element_word(own, e)));
        for own in &owns {
            for donor in Species::ALL.iter().map(|s| short_name(*s)) {
                let name = donor_name(donor, own);
                assert!(!doubled(&name) && name != *own, "{own} on a {donor}: {name}");
            }
            for word in &words {
                let left_out = starts_with_word(own, word);
                assert!(left_out || !doubled(&format!("{word} {own}")), "{word} {own}");
            }
        }
    }
}

#[test]
fn a_dragon_rat_is_a_capital_r() {
    // A rat's head on a dragon's body (the dragon is 21.5, its head
    // 7.95, a rat head 0.5) is 14 points, less the rat (4): 10, plus
    // `CONVERSION_SURCHARGE`, so
    // a rat needs 14.5 points (18 before the 2026-12-20 re-price), and
    // that leaves nothing for more changes.
    let k = (0..5000)
        .map(|seed| generate(Species::Rat, Role::Loner, 14.5, &mut Rng::new(seed)))
        .find(|k| k.history.donor == Some(Species::Dragon))
        .expect("a rat on 14.5 points can become a dragon rat");
    assert_eq!(k.name, "dragon rat");
    assert_eq!((k.glyph, k.bold), ('R', true));
    let head = &k.proto.parts[0];
    assert_eq!(head.name(), "rat head");
    assert_eq!(head.def.size, crate::creatures::DRAGON_HEAD.size);
    assert_eq!(k.proto.intelligence_tier(), 1, "a rat's wits in a dragon's body");
    assert_eq!(k.changes[0], "dragon scaly torso, legs, fire gland, wings and armoured tail");
}

#[test]
fn a_resized_head_is_the_same_head_in_every_way_but_size() {
    let rat = def_named("rat head");
    let big = body::resized(rat, 3);
    assert!(std::ptr::eq(big, body::resized(rat, 3)), "one copy per size");
    assert!(std::ptr::eq(big, body::resized(body::resized(rat, 2), 3)), "copies are made from the original");
    assert!(std::ptr::eq(rat, body::resized(big, rat.size)), "the original size is the original");
    assert_eq!((big.size, big.name, big.max_hp), (3, rat.name, rat.max_hp));
    assert_eq!(big.point_value(), rat.point_value());
    assert_eq!(big.intel(), rat.intel());
    assert_eq!(big.slots, rat.slots);
    let names = |d: &'static PartDef| d.upgrade_options().iter().map(|o| o.name).collect::<Vec<_>>();
    assert_eq!(names(big), names(rat));
    assert_eq!(body::part_index(big), None);
}

#[test]
fn each_head_halves_the_chance_of_another() {
    assert_eq!(head_weight(1), FIRST_HEAD_WEIGHT);
    assert_eq!(head_weight(2), FIRST_HEAD_WEIGHT / 2.0);
    // Chig: 12 heads is about 1 in 2,000.
    assert_eq!(head_weight(12), FIRST_HEAD_WEIGHT / 2048.0);
    let mut rng = Rng::new(11);
    let share = |heads: usize, rng: &mut Rng| {
        (0..40_000).filter(|_| roll_added_category(heads, rng) == Category::Head).count() as f64 / 40_000.0
    };
    // Against three other categories of weight 1 each.
    for heads in 1..=6 {
        let w = head_weight(heads);
        let got = share(heads, &mut rng);
        assert!((got - w / (w + 3.0)).abs() < 0.01, "{heads} heads: {got}");
    }
    // And in whole creatures: each extra head is rarer than the last.
    let mut by_heads = [0u32; 16];
    for seed in 0..3000 {
        let k = generate(Species::Rat, Role::Loner, 15.0, &mut Rng::new(seed));
        if k.history.donor.is_none() {
            let heads = k.proto.parts.iter().filter(|p| p.category() == Category::Head).count();
            by_heads[heads.min(15)] += 1;
        }
    }
    assert!(by_heads[2] > by_heads[3] && by_heads[3] > by_heads[4] && by_heads[4] > by_heads[6], "{by_heads:?}");
    assert_eq!(by_heads[12..].iter().sum::<u32>(), 0, "{by_heads:?}");
}

/// A template with parts added and swapped by hand.
fn hand_made(species: Species, add: &[(&str, usize)], swap: &[(&str, &str)]) -> Kind {
    let mut ids = IdGen::default();
    let mut b = species.body(&mut ids);
    let mut history = History::default();
    for (name, holder) in add {
        let holder = b.parts[*holder].id;
        history.added.push(b.add(Part::grown(ids.next(), def_named(name)), Some(holder)));
    }
    for (was, is) in swap {
        let p =
            b.parts.iter().find(|p| p.name() == *was && !history.swapped.iter().any(|(id, _)| *id == p.id)).unwrap();
        history.swapped.push((p.id, p.def));
        let id = p.id;
        b.replace_def(id, def_named(is));
    }
    finish(species, Role::Low, b, history)
}

#[test]
fn names_come_from_the_biggest_change() {
    let plain = Kind::plain(Species::Rat, Role::Low);
    assert_eq!((plain.name, plain.changes.len()), ("rat", 0));
    assert_eq!((plain.glyph, plain.bold), (Species::Rat.glyph(), Species::Rat.bold()));

    let two = hand_made(Species::Rat, &[("rat head", 1)], &[]);
    assert_eq!(two.name, "two-headed rat");
    assert_eq!(two.changes, vec!["+1 rat head"]);
    let three = hand_made(Species::Rat, &[("rat head", 1), ("rat head", 0), ("feathered wings", 1)], &[]);
    assert_eq!(three.name, "three-headed rat");
    // Costliest first: two rat heads (0.5 each) are worth less than
    // the wings.
    assert_eq!(three.changes, vec!["+1 feathered wings", "+2 rat heads"]);
    assert_eq!(hand_made(Species::Cerberus, &[("cerberus head", 1)], &[]).name, "four-headed cerberus");

    assert_eq!(hand_made(Species::Rat, &[("feathered wings", 1)], &[]).name, "winged rat");
    assert_eq!(hand_made(Species::Horse, &[], &[("horse hoof", "bear clawed paw")]).name, "clawed horse");
    assert_eq!(hand_made(Species::Horse, &[("crab arm", 1), ("crab claw", 11)], &[]).name, "clawed horse");
    let legs = hand_made(Species::Cat, &[], &[("cat leg", "dragon leg"), ("cat leg", "dragon leg")]);
    assert_eq!(legs.name, "dragon-legged cat");
    assert_eq!(legs.changes, vec!["2 dragon legs in place of cat legs"]);
    assert_eq!(hand_made(Species::Rat, &[], &[("rat torso", "horse torso")]).name, "horse-bodied rat");
    // A horse torso on rat legs and a rat head is size 3 (the size
    // class counts every part): still a small letter.
    assert_eq!(hand_made(Species::Rat, &[], &[("rat torso", "horse torso")]).glyph, 'r');
    assert_eq!(hand_made(Species::GiantAnt, &[("long ears", 0)], &[]).name, "long-eared giant ant");
    assert_eq!(hand_made(Species::Rat, &[("scorpion tail", 1)], &[]).name, "scorpion-tailed rat");
    // The costliest change names it, whatever order they came in.
    let both = hand_made(Species::Rat, &[("rat leg", 1), ("unicorn horn", 0)], &[]);
    assert_eq!(both.name, "unicorn-horned rat");
    assert_eq!(both.changes, vec!["+1 unicorn horn", "+1 rat leg"]);
}

#[test]
fn a_change_the_species_is_named_for_adds_no_word() {
    let spits = body::ALL_PARTS.iter().find(|d| describing_word(d) == "spitting").unwrap();
    let cobra = *Species::ALL.iter().find(|s| s.name() == "spitting cobra").unwrap();
    let grown = hand_made(cobra, &[(spits.name, 0)], &[]);
    assert_eq!((grown.name, grown.changes.len()), ("spitting cobra", 1));
    assert_eq!(hand_made(Species::Rat, &[(spits.name, 0)], &[]).name, "spitting rat");
}

#[test]
fn every_part_makes_a_readable_name() {
    for def in body::ALL_PARTS {
        let word = describing_word(def);
        assert!(
            !word.is_empty() && !word.contains(' ') && !word.starts_with('-') && !word.ends_with('-'),
            "{}: {word:?}",
            def.name
        );
    }
    for (name, _) in EXTRA_WORDS {
        def_named(name);
    }
    // No dead entries: each noun word is the last word of an extra
    // that goes by the rule (it has no entry of its own above).
    for (noun, _) in NOUN_WORDS {
        let reached = body::ALL_PARTS.iter().any(|d| {
            d.category == Category::Extra
                && d.name.rsplit(' ').next() == Some(*noun)
                && !EXTRA_WORDS.iter().any(|(n, _)| *n == d.name)
        });
        assert!(reached, "no part reaches the word-table entry {noun:?}");
    }
    assert_eq!(describing_word(def_named("digestive saliva")), "digesting");
    assert_eq!(with_ed("wings"), "winged");
    assert_eq!(with_ed("foreleg"), "forelegged");
    assert_eq!(with_ed("pouches"), "pouched");
    assert_eq!(with_ed("eyes"), "eyed");
    assert_eq!(with_ed("paw"), "pawed");
    assert_eq!(plural("human foot"), "human feet");
    assert_eq!(plural("leather wings"), "leather wings");
}

#[test]
fn acceptance_alone_keeps_the_species_name() {
    // Less than any part costs: only acceptance fits.
    let k = generate(Species::Rat, Role::Backfill, species_points(Species::Rat) + 0.45, &mut Rng::new(3));
    assert_eq!(k.name, "rat");
    assert_eq!(k.points, species_points(Species::Rat));
    assert!(k.proto.parts.iter().any(|p| p.acceptance > 0.0));
    assert!(k
        .proto
        .parts
        .iter()
        .all(|p| p.acceptance <= START_ACCEPTANCE_MAX && (p.category() != Category::Extra || p.acceptance == 0.0)));
    assert_eq!(k.changes.len(), 1);
    assert!(k.changes[0].ends_with("partly accepted"), "{:?}", k.changes);
    // And with no budget to spare nothing changes at all.
    let k = generate(Species::Rat, Role::Backfill, species_points(Species::Rat), &mut Rng::new(3));
    assert!(k.changes.is_empty() && k.proto.parts.iter().all(|p| p.acceptance == 0.0));
}

#[test]
fn copies_of_a_type_share_a_shape_but_no_ids() {
    let mut ids = IdGen::default();
    many_kinds(|k, _| {
        let (a, b) = (k.body(&mut ids), k.body(&mut ids));
        assert_eq!(shape(&a), shape(&k.proto));
        assert_eq!(shape(&b), shape(&k.proto));
        let all: HashSet<PartId> = a.parts.iter().chain(&b.parts).map(|p| p.id).collect();
        assert_eq!(all.len(), 2 * k.proto.parts.len());
        assert_sound(&a, k.name);
    });
}

#[test]
fn the_same_rng_makes_the_same_creature() {
    for seed in 0..60 {
        for budget in BUDGETS {
            let make = || {
                let mut rng = Rng::new(seed);
                let k = make_kind(Role::Loner, budget, &mut rng);
                let guardian = mutate_further(&k, budget * 2.0, &mut rng);
                (k, guardian, rng.next_u64())
            };
            let (a, a_guardian, a_next) = make();
            let (b, b_guardian, b_next) = make();
            assert_eq!((a.name, &a.changes, a.glyph, a.points), (b.name, &b.changes, b.glyph, b.points));
            assert_eq!(shape(&a.proto), shape(&b.proto));
            assert_eq!(shape(&a_guardian.proto), shape(&b_guardian.proto));
            assert_eq!(a_guardian.name, b_guardian.name);
            assert_eq!(a_next, b_next);
        }
    }
}

#[test]
fn slow_the_guardian_form_is_the_same_creature_with_more() {
    many_kinds(|k, budget| {
        let guardian = mutate_further(k, budget * 2.0, &mut Rng::new(budget as u64));
        assert_eq!(guardian.role, Role::Guardian);
        assert_eq!(guardian.species, k.species);
        // Only an untouched type may be converted as a guardian: then it
        // keeps its heads and takes the donor's body.
        let untouched = k.history.donor.is_none() && k.history.added.is_empty() && k.history.swapped.is_empty();
        if guardian.history.donor != k.history.donor {
            assert!(untouched, "{} was converted after other changes", guardian.name);
            assert_sound(&guardian.proto, guardian.name);
            return;
        }
        assert!(guardian.points <= budget * 2.0 && budget_spent(&guardian.proto) <= budget * 2.0, "{}", guardian.name);
        assert!(guardian.points >= k.points);
        assert_sound(&guardian.proto, guardian.name);
        // Every part it had is still there, as good or better, and no
        // less accepted.
        for p in &k.proto.parts {
            let now = guardian.proto.part(p.id).unwrap_or_else(|| panic!("{} lost its {}", guardian.name, p.name()));
            assert_eq!(now.category(), p.category());
            assert!(now.def.point_value() >= p.def.point_value());
            assert!(
                now.acceptance >= p.acceptance,
                "{} {}: {} -> {} ({} -> {}) budget {budget}",
                guardian.name,
                p.name(),
                p.acceptance,
                now.acceptance,
                p.def.point_value(),
                now.def.point_value()
            );
        }
        assert_eq!(guardian.glyph.to_ascii_lowercase(), k.glyph.to_ascii_lowercase());
    });
    // A guardian with nothing more to spend is the type itself.
    let k = make_kind(Role::Medium, 12.0, &mut Rng::new(5));
    let same = mutate_further(&k, k.points, &mut Rng::new(5));
    assert_eq!((same.name, shape(&same.proto)), (k.name, shape(&k.proto)));
}

#[test]
fn templates_come_from_the_cached_points() {
    for s in Species::ALL {
        assert_eq!(species_points(s), s.body(&mut IdGen::default()).total_points());
    }
    let mut rng = Rng::new(1);
    for budget in [3.0, 5.0, 10.0, 20.0, 60.0, 100.0] {
        for _ in 0..50 {
            let p = species_points(pick_template(budget, Home::Anyone, &mut rng));
            if budget >= 3.5 {
                assert!(p <= budget);
            }
            if (5.0..=40.0).contains(&budget) {
                assert!(p >= TEMPLATE_MIN_SHARE * budget);
            }
        }
    }
}

/// Put one copy in the arena next to a player who cannot die and
/// fights back, and play `turns` turns.
fn fight(kind: &Kind, seed: u64, turns: u32) {
    let mut g = Game::arena(seed);
    g.actors.truncate(1);
    let pos = g.player().pos;
    let id = g.spawn_kind(kind, (pos.0 + 1, pos.1), None);
    g.actors[1].mind.fixed = Some(Temperament::Aggressive);
    for turn in 0..turns {
        for p in g.actors[0].body.parts.iter_mut() {
            p.hp = p.max_hp();
        }
        // Hit back most turns, so parts of the mutant get damaged,
        // severed and destroyed.
        let swing = turn % 3 != 2 && g.actor(id).is_some();
        if !(swing && g.player_act(Action::Attack { target: id, attack: 0, aim: None })) {
            g.player_act(Action::Wait);
        }
        if let Some(a) = g.actor(id) {
            assert!(a.body.is_alive(), "{}: a dead body is still an actor", kind.name);
        }
    }
}

#[test]
fn slow_generated_creatures_survive_200_turns_of_fighting() {
    let mut n = 0;
    for seed in 0..12 {
        let mut rng = Rng::new(1000 + seed);
        for budget in [6.0, 10.0, 15.0, 25.0, 40.0] {
            let k = make_kind(ROLES[(seed % 3) as usize], budget, &mut rng);
            fight(&k, seed, 200);
            if seed % 4 == 0 {
                fight(&mutate_further(&k, budget * 2.0, &mut rng), seed, 200);
            }
            n += 1;
        }
    }
    assert_eq!(n, 60);
    // And one of each template, lightly and heavily mutated.
    for (i, s) in Species::ALL.into_iter().enumerate() {
        let k =
            generate(s, Role::Loner, species_points(s) * if i % 2 == 0 { 1.3 } else { 2.5 }, &mut Rng::new(i as u64));
        fight(&k, i as u64, 60);
    }
}

#[test]
fn a_budget_beyond_every_species_still_picks_from_many() {
    let strongest = Species::ALL.iter().map(|s| species_points(*s)).fold(0.0, f32::max);
    let mut rng = Rng::new(1);
    for budget in [strongest * 3.0, strongest * 10.0] {
        for home in [Home::Anyone, Home::Only(crate::creatures::roster::Group::Undead)] {
            let mut picked: Vec<Species> = (0..200).map(|_| pick_template(budget, home, &mut rng)).collect();
            picked.sort_by_key(|s| s.name());
            picked.dedup();
            assert!(picked.len() >= 5, "{budget}: {picked:?}");
        }
    }
}
