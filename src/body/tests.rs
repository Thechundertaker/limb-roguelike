use super::*;
use crate::test_util::find;
use LimbPos::{Lower, Upper};

#[test]
fn human_stats_from_parts() {
    let mut ids = IdGen::default();
    let b = human(&mut ids);
    assert_eq!(b.parts.len(), 10);
    assert_eq!(b.total_points(), 10.0);
    assert_eq!(b.size_class(), 3);
    assert_eq!(b.speed(), 110); // 50 + two legs at 25 x 1.2 (foot)
    assert_eq!(b.evasion(), 6); // 1 + 2 * 2.4 = 5.8
    assert!(b.can_carry());
    let attacks = b.attacks();
    let punch = attacks.iter().find(|a| a.verb == "punch").unwrap();
    assert_eq!(punch.accuracy, 7); // head 5 + arm 2 * 1.1
    assert_eq!(punch.damage, (1, 3));
    let kick = attacks.iter().find(|a| a.verb == "kick").unwrap();
    assert_eq!(kick.accuracy, 5);
    assert_eq!(kick.damage, (3, 6)); // +1 * 1.2 rounded
}

#[test]
fn arms_and_legs_keep_their_identity_in_any_slot() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let speed = b.speed();
    let arm = find(&b, &HUMAN_ARM);
    b.part_mut(arm).unwrap().pos = Lower;
    assert_eq!(b.part(arm).unwrap().name(), "human arm");
    // An arm working as a leg adds speed, but less than a real leg; as
    // the third lower limb it counts at 0.6: 15 x 0.6 = 9.
    assert_eq!(b.speed(), speed + 9);
    let leg = find(&b, &HUMAN_LEG);
    b.part_mut(leg).unwrap().pos = Upper;
    assert_eq!(b.part(leg).unwrap().name(), "human leg");
}

#[test]
fn first_floor_animals_are_weaker_than_a_human() {
    let mut ids = IdGen::default();
    let me = human(&mut ids);
    let hp = |b: &Body| b.parts.iter().map(|p| p.max_hp()).sum::<i32>();
    for b in [rat(&mut ids), cat(&mut ids), small_dog(&mut ids), giant_beetle(&mut ids)] {
        assert!(b.is_alive());
        assert!(hp(&b) < hp(&me) / 2, "{} parts too tough", b.parts[0].name());
        assert!(!b.attacks().is_empty());
    }
}

#[test]
fn severing_drops_everything_beyond() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let arm = b.parts.iter().find(|p| p.category() == Category::Limb && p.pos == Upper).unwrap().id;
    let loose = b.sever(arm);
    assert_eq!(loose.len(), 2, "arm and its hand");
    assert_eq!(b.parts.len(), 8);
    assert!(b.is_alive());
    // The torso slot is now empty and can take something new.
    let torso = find(&b, &HUMAN_TORSO);
    assert!(b.part(torso).unwrap().slots.contains(&None));
}

#[test]
fn losing_torso_leaves_a_living_head() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let loose = b.sever(find(&b, &HUMAN_TORSO));
    assert_eq!(loose.len(), 9);
    assert_eq!(b.parts.len(), 1);
    assert!(b.is_alive());
    // No torso: the head (size 2) sets the size class, so the crawl is
    // 50 x 1.1.
    assert_eq!(b.speed(), 55);
}

#[test]
fn losing_last_head_kills() {
    let mut ids = IdGen::default();
    let mut b = hound(&mut ids);
    let loose = b.sever(find(&b, &HOUND_HEAD));
    assert!(!b.is_alive());
    assert!(b.parts.is_empty());
    assert_eq!(loose.len(), 12, "head, tongue, nose, torso, 4 legs, 4 paws");
}

#[test]
fn grafting_a_claw_changes_attacks() {
    let mut ids = IdGen::default();
    let mut me = human(&mut ids);
    let mut crab = crab(&mut ids);
    let claw = crab.sever(find(&crab, &CRAB_CLAW)).remove(0);
    let hand = find(&me, &HUMAN_HAND);
    let loose = me.swap(hand, claw).unwrap();
    assert_eq!(loose.len(), 1);
    let pinch = me.attacks().into_iter().find(|a| a.verb == "pinch").unwrap();
    assert_eq!(pinch.damage, (4, 7));
    // head 5 + arm 2 * 1.1
    assert_eq!(pinch.accuracy, 7);
    // Flip that arm to lower: claw now gets the damage bonus instead.
    let arm = me.holder_of(pinch.source).unwrap().0;
    me.part_mut(arm).unwrap().pos = Lower;
    let pinch = me.attacks().into_iter().find(|a| a.verb == "pinch").unwrap();
    assert_eq!(pinch.damage, (5, 8));
    assert_eq!(pinch.accuracy, 5);
}

#[test]
fn swap_keeps_children_and_refuses_headless() {
    let mut ids = IdGen::default();
    let mut me = human(&mut ids);
    let new_torso = Part::new(ids.next(), &APE_TORSO, Lower);
    let old = find(&me, &HUMAN_TORSO);
    let loose = me.swap(old, new_torso).unwrap();
    assert_eq!(loose.len(), 1);
    assert_eq!(me.parts.len(), 10);
    let head = find(&me, &HUMAN_HEAD);
    let leg = Part::new(ids.next(), &HOUND_LEG, Lower);
    assert!(me.swap(head, leg).is_err());
    assert_eq!(me.parts.len(), 10);
}

#[test]
fn random_starts_have_no_unused_template_slots() {
    for seed in 0..500 {
        let mut ids = IdGen::default();
        let mut rng = Rng::new(seed);
        let b = random_start(&mut ids, &mut rng);
        let root = b.parts.iter().find(|p| b.holder_of(p.id).is_none()).unwrap();
        assert_eq!(root.category(), Category::Head, "seed {seed}: starts from a head");
        for p in &b.parts {
            for i in 0..p.slots.len() {
                let origin = p.slot_origins[i];
                let kind = p.slot_kinds[i];
                match p.slots[i] {
                    // The only empty slots are a limb's natural
                    // appendage slot.
                    None => assert!(
                        p.category() == Category::Limb && origin == SlotOrigin::Own && kind == Category::Appendage,
                        "seed {seed}: unused {} slot ({origin:?}) on {}",
                        kind.name(),
                        p.name()
                    ),
                    Some(_) => assert!(
                        matches!(origin, SlotOrigin::Own | SlotOrigin::Layout),
                        "seed {seed}: {origin:?} slot on {}",
                        p.name()
                    ),
                }
            }
            if matches!(p.category(), Category::Appendage | Category::Extra) {
                assert!(p.slots.is_empty(), "seed {seed}: {} grew a slot", p.name());
            }
        }
    }
}

#[test]
fn random_starts_can_put_a_hand_on_a_head() {
    let found = (0..2000).any(|seed| {
        let mut ids = IdGen::default();
        let b = random_start(&mut ids, &mut Rng::new(seed));
        b.parts.iter().any(|p| {
            p.category() == Category::Appendage && b.parent(p.id).is_some_and(|h| h.category() == Category::Head)
        })
    });
    assert!(found, "no start ever grew an appendage slot on a head");
}

#[test]
fn acceptance_raises_every_stat_but_size() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let head = find(&b, &HUMAN_HEAD);
    let torso = find(&b, &HUMAN_TORSO);
    let hand = find(&b, &HUMAN_HAND);
    let before = (b.head_accuracy(), b.vision(), b.part(torso).unwrap().max_hp());
    for id in [head, torso, hand] {
        b.part_mut(id).unwrap().acceptance = 1.0;
    }
    // Head: accuracy 5 x 1.2 = 6, vision 10 x 1.2 = 12.
    assert_eq!(before, (5.0, 10, 14));
    assert!((b.head_accuracy() - 6.0).abs() < 1e-4);
    assert_eq!(b.vision(), 12);
    // Torso: 14 HP x 1.2 = 16.8 -> 17; size unchanged.
    assert_eq!(b.part(torso).unwrap().max_hp(), 17);
    let size = b.part_stats(torso).into_iter().find(|s| s.label == "Size").unwrap();
    assert!(!size.changed());
    // Hand: limb effectiveness bonuses x 1.3.
    let stats = b.part_stats(hand);
    let up = stats.iter().find(|s| s.label == "Upper limb eff.").unwrap();
    assert!(up.changed(), "{up:?}");
}

#[test]
fn acceptance_shrinks_penalties() {
    let mut ids = IdGen::default();
    let mut p = Part::new(ids.next(), &HUMAN_ARM, Upper);
    assert_eq!(p.accepted_signed(-1.2), -1.2);
    assert_eq!(p.accepted_signed(2.0), 2.0);
    p.acceptance = 1.0;
    assert!((p.accepted_signed(-1.2) + 1.0).abs() < 1e-5);
    assert!((p.accepted_signed(2.0) - 2.4).abs() < 1e-5);
}

#[test]
fn rising_acceptance_raises_current_hp_and_losing_it_caps_hp() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    b.part_mut(torso).unwrap().hp = 10;
    b.add_acceptance(torso, 1.0);
    assert_eq!(b.part(torso).unwrap().hp, 13);
    b.part_mut(torso).unwrap().hp = 17;
    let loose = b.take(torso).unwrap().loose();
    assert_eq!((loose.hp, loose.max_hp()), (14, 14));
}

#[test]
fn part_stats_show_effective_values_with_the_base() {
    let mut ids = IdGen::default();
    let b = human(&mut ids);
    let foot = find(&b, &HUMAN_FOOT);
    let leg = b.holder_of(foot).unwrap().0;
    // A leg with a foot: lower damage 1 x 1.2 = 1.2, shown with base.
    let dmg = b.part_stats(leg).into_iter().find(|s| s.label == "Lower damage").unwrap();
    assert_eq!(dmg.text(), "Lower damage +1.2 (+1)");
    // A kick: 2-5 plus the leg's +1.
    let kick = b.part_stats(foot).into_iter().find(|s| s.label == "Damage").unwrap();
    assert_eq!(kick.text(), "Damage 3-6 (2-5)");
    // Loose, nothing changes.
    assert!(b.part(foot).unwrap().stats().iter().all(|s| !s.changed()));
}

#[test]
fn random_starts_are_valid_and_varied() {
    let mut ids = IdGen::default();
    let mut shapes = std::collections::HashSet::new();
    for seed in 0..200 {
        let mut rng = Rng::new(seed);
        let b = random_start(&mut ids, &mut rng);
        assert!(b.is_alive());
        assert_eq!(b.total_points(), START_BUDGET);
        assert_eq!(b.rows().iter().filter(|r| matches!(r, BodyRow::Part { .. })).count(), b.parts.len());
        assert!(!b.attacks().is_empty());
        shapes.insert(b.parts.iter().map(|p| p.name()).collect::<Vec<_>>().join(","));
    }
    assert!(shapes.len() > 50);
}

const ALL_DEFS: &[&PartDef] = ALL_PARTS;

#[test]
fn point_values_of_every_part() {
    let expected: [(&str, f32); 42] = [
        ("human head", 1.0),
        ("human torso", 1.0),
        ("human arm", 1.0),
        ("human leg", 1.0),
        ("human hand", 1.0),
        ("human foot", 1.0),
        ("hound head", 1.5),
        ("hound torso", 1.0),
        ("hound leg", 0.25),
        ("hound paw", 0.5),
        ("crab head", 0.75),
        ("crab carapace", 4.8),
        ("crab leg", 0.25),
        ("crab arm", 1.5),
        ("crab claw", 4.0),
        ("ape head", 1.0),
        ("ape torso", 1.5),
        ("ape arm", 1.0),
        ("ape leg", 0.5),
        ("ape hand", 2.0),
        ("ape foot", 0.25),
        ("rat head", 0.5),
        ("rat torso", 1.5),
        ("rat leg", 0.25),
        ("cat head", 0.25),
        ("cat torso", 1.5),
        ("cat leg", 0.25),
        ("cat paw", 0.25),
        ("small dog head", 1.5),
        ("small dog torso", 2.0),
        ("small dog leg", 0.25),
        ("small dog paw", 0.25),
        ("giant beetle head", 1.5),
        ("giant beetle shell", 3.5),
        ("giant beetle leg", 0.25),
        ("cat whiskers", 1.0),
        ("giant beetle wings", 1.0),
        ("rat tail", 1.0),
        ("small dog ears", 1.0),
        ("hound nose", 1.0),
        ("crab barnacles", 1.15),
        ("ape brow ridge", 1.0),
    ];
    // The first seven animals, looked up by name; the roster's other
    // parts are covered by the range check below.
    let actual: Vec<(&str, f32)> = expected
        .iter()
        .filter_map(|(n, _)| ALL_DEFS.iter().find(|d| d.name == *n))
        .map(|d| (d.name, d.point_value()))
        .collect();
    for (name, pts) in &actual {
        println!("{name}: {pts}");
    }
    // Element bonuses are no longer rounded per part (a body rounds its
    // element total once), so compare with a little slack.
    assert_eq!(actual.len(), expected.len());
    for ((n, a), (m, e)) in actual.iter().zip(&expected) {
        assert!(n == m && (a - e).abs() < 1e-4, "{n}: {a} vs {m}: {e}");
    }
    for d in [&HUMAN_HEAD, &HUMAN_TORSO, &HUMAN_ARM, &HUMAN_LEG, &HUMAN_HAND, &HUMAN_FOOT] {
        assert_eq!(d.point_value(), 1.0, "{}", d.name);
        assert_eq!(Part::new(0, d, Lower).effectiveness(), 30.0);
    }
    for d in ALL_DEFS {
        let v = d.point_value() - creatures::points_el::pt_element_bonus(d);
        // Every part is worth something: the rule extras v0.2.1 priced
        // at 0 work on the player again (player creature rules, Q13).
        // Before its element, a part is in 0.25 steps (0.5 steps, or
        // `POINT_FLOOR` 0.25, plus any `point_bonus`), at least the floor.
        assert!(v >= POINT_FLOOR - 1e-4 && ((v * 4.0).round() - v * 4.0).abs() < 1e-4, "{}: {v}", d.name);
    }
}

#[test]
fn creature_point_totals() {
    let mut ids = IdGen::default();
    let totals: Vec<(&str, f32)> = vec![
        ("human", human(&mut ids).total_points()),
        ("rat", rat(&mut ids).total_points()),
        ("cat", cat(&mut ids).total_points()),
        ("small dog", small_dog(&mut ids).total_points()),
        ("giant beetle", giant_beetle(&mut ids).total_points()),
        ("hound", hound(&mut ids).total_points()),
        ("crab", crab(&mut ids).total_points()),
        ("ape", ape(&mut ids).total_points()),
    ];
    for (n, t) in &totals {
        println!("{n}: {t}");
    }
    assert_eq!(
        totals,
        vec![
            ("human", 10.0),
            ("rat", 4.0),
            ("cat", 4.75),
            ("small dog", 6.5),
            ("giant beetle", 7.5),
            ("hound", 7.5),
            ("crab", 19.75),
            ("ape", 11.0),
        ]
    );
}

fn row_ids(rows: &[BodyRow]) -> Vec<PartId> {
    rows.iter().filter_map(|r| if let BodyRow::Part { id, .. } = r { Some(*id) } else { None }).collect()
}

#[test]
fn body_list_starts_at_the_head() {
    let mut ids = IdGen::default();
    // A human's root is the torso, but the list still starts at the head,
    // with the torso under it and the torso's other parts under that.
    let b = human(&mut ids);
    let rows = b.rows();
    let head = find(&b, &HUMAN_HEAD);
    let torso = find(&b, &HUMAN_TORSO);
    assert_eq!(rows[0], BodyRow::Part { id: head, depth: 0 });
    assert!(rows.contains(&BodyRow::Part { id: torso, depth: 1 }), "{rows:?}");
    assert!(rows[1..].iter().all(|r| r.depth() >= 1), "{rows:?}");
    let arm = find(&b, &HUMAN_ARM);
    assert!(rows.contains(&BodyRow::Part { id: arm, depth: 2 }), "{rows:?}");
    for b in [
        hound(&mut ids),
        crab(&mut ids),
        rat(&mut ids),
        cat(&mut ids),
        small_dog(&mut ids),
        giant_beetle(&mut ids),
        ape(&mut ids),
    ] {
        let rows = b.rows();
        let first = b.part(row_ids(&rows)[0]).unwrap();
        assert_eq!(first.category(), Category::Head, "{}", first.name());
        let mut ids = row_ids(&rows);
        assert_eq!(ids.len(), b.parts.len());
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), b.parts.len(), "a part shown twice");
    }
}

#[test]
fn body_list_empty_slots_sit_under_their_holder() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let hand = find(&b, &HUMAN_HAND);
    let (arm, slot) = b.holder_of(hand).unwrap();
    b.sever(hand);
    let rows = b.rows();
    let at = rows.iter().position(|r| *r == BodyRow::Part { id: arm, depth: 2 }).unwrap();
    assert_eq!(rows[at + 1], BodyRow::EmptySlot { holder: arm, slot, depth: 3 });
}

#[test]
fn body_list_parts_cut_off_from_heads_go_last() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let stray = Part::new(ids.next(), &HUMAN_ARM, Upper);
    let stray = b.add(stray, None);
    let rows = b.rows();
    // The stray arm (and its empty slot) comes after every other part.
    assert_eq!(row_ids(&rows).last(), Some(&stray));
    assert!(rows.contains(&BodyRow::Part { id: stray, depth: 0 }));
    assert_eq!(b.part(row_ids(&rows)[0]).unwrap().name(), "human head");
}

#[test]
fn folding_hides_the_whole_branch() {
    let mut ids = IdGen::default();
    let b = human(&mut ids);
    let all = b.tree_rows(&HashSet::new());
    assert_eq!(all.iter().map(|r| r.row.clone()).collect::<Vec<_>>(), b.rows());
    assert!(all.iter().all(|r| !r.collapsed));

    // Folding the torso leaves just the head and the torso.
    let torso = find(&b, &HUMAN_TORSO);
    let folded = b.tree_rows(&HashSet::from([torso]));
    assert_eq!(row_ids(&folded.iter().map(|r| r.row.clone()).collect::<Vec<_>>()), vec![find(&b, &HUMAN_HEAD), torso]);
    assert!(folded[1].collapsed && folded[1].has_children);

    // Folding one arm hides only its hand.
    let arm = find(&b, &HUMAN_ARM);
    let folded = b.tree_rows(&HashSet::from([arm]));
    assert_eq!(folded.len(), all.len() - 1);
    let hand = b.children(arm)[0];
    assert!(folded.iter().all(|r| r.row != BodyRow::Part { id: hand, depth: 3 }));

    // Folding the head hides everything else.
    let head = find(&b, &HUMAN_HEAD);
    assert_eq!(b.tree_rows(&HashSet::from([head])).len(), 1);
}

#[test]
fn fold_arrows_only_on_parts_with_something_attached() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let hand = find(&b, &HUMAN_HAND);
    let (arm, _) = b.holder_of(hand).unwrap();
    b.sever(hand);
    let rows = b.tree_rows(&HashSet::new());
    let arrow = |id: PartId| {
        rows.iter().find(|r| matches!(r.row, BodyRow::Part { id: i, .. } if i == id)).unwrap().has_children
    };
    // The head has the torso under it, the torso its limbs, an arm its
    // hand, and an arm with only an empty slot still folds.
    assert!(arrow(find(&b, &HUMAN_HEAD)));
    assert!(arrow(find(&b, &HUMAN_TORSO)));
    assert!(arrow(arm));
    assert!(arrow(find(&b, &HUMAN_ARM)));
    // Hands and feet (nothing attached) and empty slots get no arrow.
    for r in &rows {
        if let BodyRow::Part { id, .. } = r.row {
            let p = b.part(id).unwrap();
            if p.category() == Category::Appendage {
                assert!(!r.has_children, "{}", p.name());
            }
        } else {
            assert!(!r.has_children);
        }
    }
    // Hands, feet and empty slots never fold; folding a leaf does nothing.
    let other_hand = find(&b, &HUMAN_HAND);
    let tree = b.tree_rows(&HashSet::from([other_hand]));
    assert_eq!(tree.len(), rows.len());
    assert!(tree.iter().all(|r| !r.collapsed));
}

#[test]
fn damage_types_follow_the_verb() {
    let mut ids = IdGen::default();
    for b in [human(&mut ids), ape(&mut ids), crab(&mut ids), cat(&mut ids), hound(&mut ids), giant_beetle(&mut ids)] {
        for a in b.attacks() {
            let want = match a.verb {
                "headbutt" | "punch" | "kick" | "pound" => DamageType::Blunt,
                _ => DamageType::Sharp,
            };
            assert_eq!(a.damage_type, want, "{}", a.verb);
        }
    }
    assert_eq!(CRAB_CLAW.attack.as_ref().unwrap().damage_type(), DamageType::Sharp);
}

/// head > torso > torso > torso > arm.
fn torso_chain(ids: &mut IdGen) -> (Body, Vec<PartId>) {
    let mut b = Body::default();
    let head = b.add(Part::new(ids.next(), &HUMAN_HEAD, Lower), None);
    let t1 = b.add(Part::new(ids.next(), &HUMAN_TORSO, Lower), Some(head));
    let t2 = b.add(Part::new(ids.next(), &HUMAN_TORSO, Lower), Some(t1));
    let t3 = b.add(Part::new(ids.next(), &HUMAN_TORSO, Lower), Some(t2));
    let arm = b.add(Part::new(ids.next(), &HUMAN_ARM, Upper), Some(t3));
    (b, vec![head, t1, t2, t3, arm])
}

#[test]
fn distance_to_head_examples() {
    let mut ids = IdGen::default();
    let b = human(&mut ids);
    let d = |def| b.distance_to_head(find(&b, def));
    assert_eq!(d(&HUMAN_HEAD), 1);
    assert_eq!(d(&HUMAN_TORSO), 1);
    assert_eq!(d(&HUMAN_ARM), 2);
    assert_eq!(d(&HUMAN_LEG), 2);
    assert_eq!(d(&HUMAN_HAND), 3);
    assert_eq!(d(&HUMAN_FOOT), 3);

    let (chain, p) = torso_chain(&mut ids);
    let dists: Vec<u32> = p.iter().map(|id| chain.distance_to_head(*id)).collect();
    assert_eq!(dists, vec![1, 1, 1, 2, 3]);

    // A second, living head next to the arm is closer; a dead one is not used.
    let mut two = chain.clone();
    let head2 = two.add(Part::new(ids.next(), &APE_HEAD, Lower), Some(p[4]));
    assert_eq!(two.distance_to_head(p[4]), 1);
    assert_eq!(two.distance_to_head(head2), 1);
    two.part_mut(head2).unwrap().hp = 0;
    assert_eq!(two.distance_to_head(p[4]), 3);
}

#[test]
fn slot_costs() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    let arm = find(&b, &HUMAN_ARM);
    let hand = find(&b, &HUMAN_HAND);
    // Per type x distance to head (torso 1, arm 2): head 300,
    // structural 200, limb 150, appendage 100; extra slots can't be
    // bought.
    let costs = |b: &Body, id| Category::ALL.map(|k| b.slot_cost(id, k));
    assert_eq!(costs(&b, torso), [Some(300), Some(200), Some(150), Some(100), None]);
    assert_eq!(costs(&b, arm), [Some(600), Some(400), Some(300), Some(200), None]);
    assert_eq!(b.slot_cost(hand, Category::Limb), None);
    assert!(b.grow_slot(hand, Category::Limb).is_err());
    b.grow_slot(torso, Category::Limb).unwrap();
    assert_eq!(b.part(torso).unwrap().slots.len(), 6);
    // Every bought slot, any type, makes the next one 1.45x dearer.
    assert_eq!(b.slot_cost(torso, Category::Limb), Some(218)); // 150 x 1.45 = 217.5
    assert_eq!(b.slot_cost(torso, Category::Head), Some(435));
    b.grow_slot(torso, Category::Appendage).unwrap();
    assert_eq!(b.slot_cost(torso, Category::Limb), Some(315)); // 150 x 1.45^2 = 315.4
    assert_eq!(b.slot_cost(torso, Category::Structural), Some(421)); // 200 x 2.1025 = 420.5
    b.grow_slot(arm, Category::Limb).unwrap();
    assert_eq!(b.slot_cost(arm, Category::Limb), Some(435));
}

#[test]
fn mulch_and_heal_cost_rounding() {
    let mut p = Part::new(1, &HUMAN_TORSO, Lower); // eff 30, 14 HP
    assert_eq!(p.mulch_value(), 30);
    assert_eq!(p.heal_cost(), 0);
    p.hp = 7;
    assert_eq!((p.mulch_value(), p.heal_cost()), (15, 15));
    p.hp = 5; // 30 x 5/14 = 10.71 -> 11; missing 19.29 -> 19
    assert_eq!((p.mulch_value(), p.heal_cost()), (11, 19));
    p.hp = 0;
    assert_eq!((p.mulch_value(), p.heal_cost()), (0, 30));
    p.hp = -7; // a disabled limb: HP under 0 is missing too
    assert_eq!((p.mulch_value(), p.heal_cost()), (0, 45));
    let mut claw = Part::new(2, &CRAB_CLAW, Upper); // 4 pts: eff 120, 7 HP
    assert_eq!(claw.effectiveness(), 120.0);
    claw.hp = 3; // 120 x 3/7 = 51.43 -> 51; missing 68.57 -> 69
    assert_eq!((claw.mulch_value(), claw.heal_cost()), (51, 69));
    let mut b = Body::default();
    b.add(claw, None);
    b.heal(2);
    assert_eq!(b.part(2).unwrap().hp, 7);
}

#[test]
fn acceptance_fills_and_grants_slots() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    let arm = find(&b, &HUMAN_ARM);
    let hand = b.children(arm)[0];
    assert_eq!(b.events_to_accept(torso), 20.0);
    assert_eq!(b.events_to_accept(arm), 40.0);
    assert_eq!(b.events_to_accept(hand), 60.0);
    let fill = |b: &mut Body, id: PartId, n: usize| (0..n).filter(|_| b.record_event(id).contains(&id)).count();
    // The human head's intelligence (4) adds 8% to every gain, so each
    // part fills a little sooner than its bare event count.
    // Torso and arm already grew their acceptance slot at 50%.
    for (id, needed, slots) in [(torso, 19, 6), (arm, 37, 2), (hand, 56, 0)] {
        assert_eq!(fill(&mut b, id, needed - 1), 0);
        assert!(b.part(id).unwrap().acceptance < 1.0);
        assert_eq!(b.part(id).unwrap().slots.len(), slots);
        assert_eq!(b.record_event(id), vec![id], "full at event {needed}");
        assert_eq!(b.part(id).unwrap().acceptance, 1.0);
        // No more grants after 100%.
        assert!(b.record_event(id).is_empty());
        assert_eq!(b.part(id).unwrap().slots.len(), slots);
    }
    // Torso and arm got a free extra slot that does not raise slot cost.
    assert_eq!(b.part(torso).unwrap().slot_kinds.last(), Some(&Category::Extra));
    assert_eq!(b.part(arm).unwrap().slot_kinds.last(), Some(&Category::Extra));
    assert_eq!(b.slot_cost(torso, Category::Limb), Some(150));
    assert_eq!(b.acceptance_bonus(torso), 0.2);
    assert_eq!(b.acceptance_bonus(arm), 0.2);
    // The hand gets no slot but a bigger bonus.
    assert_eq!(b.part(hand).unwrap().slots.len(), 0);
    assert!((b.acceptance_bonus(hand) - 0.3).abs() < 1e-6);
    // Halfway: smooth bonus.
    let leg = find(&b, &HUMAN_LEG);
    fill(&mut b, leg, 20);
    let bonus = b.acceptance_bonus(leg);
    assert!(bonus > 0.1 && bonus < 0.112, "half way plus the head's 8%: {bonus}");
}

#[test]
fn acceptance_bonus_applies_to_stats() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let set = |b: &mut Body, id: PartId| b.part_mut(id).unwrap().acceptance = 1.0;
    // A fully accepted hand: punch 1-3 x 1.3 -> 1-4.
    let hand = find(&b, &HUMAN_HAND);
    set(&mut b, hand);
    let punch = b.attacks().into_iter().find(|a| a.source == hand).unwrap();
    assert_eq!(punch.damage, (1, 4));
    // A fully accepted foot: kick 2-5 x 1.3 -> 3-7, plus leg +1.
    let foot = find(&b, &HUMAN_FOOT);
    set(&mut b, foot);
    let kick = b.attacks().into_iter().find(|a| a.source == foot).unwrap();
    assert_eq!(kick.damage, (4, 8));
    // A fully accepted arm: accuracy 5 + 2 x 1.1 x 1.2 = 7.64 -> 8.
    let other_hand = b.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_HAND) && p.id != hand).unwrap().id;
    let arm = b.holder_of(other_hand).unwrap().0;
    set(&mut b, arm);
    let punch = b.attacks().into_iter().find(|a| a.source == other_hand).unwrap();
    assert_eq!(punch.accuracy, 8);
    // Accepted legs: 50 + 25 x 1.26 (accepted foot: 0.2 x 1.3) x 1.2
    // + 25 x 1.2 (foot) x 1.2 = 123.8 -> 124.
    let legs: Vec<PartId> = b.parts.iter().filter(|p| std::ptr::eq(p.def, &HUMAN_LEG)).map(|p| p.id).collect();
    for l in legs {
        set(&mut b, l);
    }
    assert_eq!(b.speed(), 124);
    // Accepted torso: redirect 20 x 1.2 = 24.
    let torso = find(&b, &HUMAN_TORSO);
    set(&mut b, torso);
    assert_eq!(b.redirect_part(), Some((torso, 24)));
}

#[test]
fn dropped_parts_keep_only_natural_limb_slots() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    let torso = find(&b, &HUMAN_TORSO);
    b.grow_slot(arm, Category::Limb).unwrap();
    while !b.record_event(arm).contains(&arm) {}
    b.grow_slot(torso, Category::Limb).unwrap();
    assert_eq!(b.part(arm).unwrap().slots.len(), 3);
    // A limb keeps only its natural appendage slot and loses its
    // acceptance.
    let loose = b.sever(arm).remove(0);
    assert_eq!(loose.acceptance, 0.0);
    assert_eq!(loose.bought_slots, 0);
    assert_eq!(loose.slot_kinds, vec![Category::Appendage]);
    assert_eq!(loose.slot_origins, vec![SlotOrigin::Own]);
    // A torso and a head keep no slots, natural ones included.
    let fallen = b.sever(torso);
    assert!(!fallen.is_empty());
    for p in fallen.iter().filter(|p| matches!(p.category(), Category::Structural | Category::Head)) {
        assert!(p.slots.is_empty() && p.slot_kinds.is_empty() && p.slot_origins.is_empty(), "{}", p.name());
    }
    // Limbs that fell with it lose their hands' places but keep the slot.
    let leg = fallen.iter().find(|p| std::ptr::eq(p.def, &HUMAN_LEG)).unwrap();
    assert_eq!(leg.slots, vec![None]);
    // Rat legs have no natural slot, so a dropped one has none.
    let mut rat = rat(&mut ids);
    let rleg = find(&rat, &RAT_LEG);
    rat.grow_slot(rleg, Category::Limb).unwrap();
    assert!(rat.sever(rleg)[0].slots.is_empty());
}

#[test]
fn appendage_acceptance_flows_up_until_the_parent_is_full() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    let hand = b.children(arm)[0];
    // +8% from the human head's intelligence.
    let step = 1.08 / b.events_to_accept(hand);
    assert!(b.record_event(hand).is_empty());
    assert!((b.part(hand).unwrap().acceptance - step / 2.0).abs() < 1e-6);
    assert!((b.part(arm).unwrap().acceptance - step / 2.0).abs() < 1e-6);
    // Hand events can fill the arm, which grows its acceptance slot on
    // the way (crossing 50%).
    b.part_mut(arm).unwrap().acceptance = 0.45;
    let mut arm_full = false;
    for _ in 0..200 {
        if b.record_event(hand).contains(&arm) {
            arm_full = true;
            break;
        }
    }
    assert!(arm_full);
    assert_eq!(b.part(arm).unwrap().acceptance, 1.0);
    assert_eq!(b.part(arm).unwrap().slots.len(), 2);
    // From then on the hand gets the full amount. (The head mirrored
    // some acceptance on the way, which raises its intelligence bonus;
    // reset it so `step` still holds.)
    let head = find(&b, &HUMAN_HEAD);
    b.part_mut(head).unwrap().acceptance = 0.0;
    let before = b.part(hand).unwrap().acceptance;
    b.record_event(hand);
    let after = b.part(hand).unwrap().acceptance;
    assert!((after - before - step).abs() < 1e-5, "{before} -> {after}, step {step}");
    // Parts other than appendages keep everything.
    let torso = find(&b, &HUMAN_TORSO);
    let leg = find(&b, &HUMAN_LEG);
    b.record_event(leg);
    assert_eq!(b.part(torso).unwrap().acceptance, 0.0);
}

/// A human body that remembers its slot layout, with a bought limb
/// slot on the torso.
fn remembering_human(ids: &mut IdGen) -> (Body, PartId, usize) {
    let mut b = human(ids);
    b.remember_slots();
    let torso = find(&b, &HUMAN_TORSO);
    b.grow_slot(torso, Category::Limb).unwrap();
    let slot = b.part(torso).unwrap().slots.len() - 1;
    assert!(b.slot_bought(torso, slot));
    (b, torso, slot)
}

#[test]
fn bought_slots_come_back_on_a_new_part_in_the_same_place() {
    let mut ids = IdGen::default();
    let (mut b, torso, _) = remembering_human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    let (holder, slot) = b.holder_of(arm).unwrap();
    b.grow_slot(arm, Category::Limb).unwrap();
    let kind = Category::Limb;
    b.sever(arm);
    // A different arm attached in that place gets the remembered slot.
    let ape = Part::new(ids.next(), &APE_ARM, Upper);
    let ape_id = ape.id;
    b.attach(holder, slot, ape).unwrap();
    let p = b.part(ape_id).unwrap();
    assert_eq!(p.slot_kinds, vec![Category::Appendage, kind]);
    assert_eq!(p.slot_origins, vec![SlotOrigin::Own, SlotOrigin::Layout]);
    assert_eq!(p.bought_slots, 1);
    // The next slot costs as if it had been bought on this arm.
    assert_eq!(b.slot_cost(ape_id, Category::Limb), Some((150.0 * 1.45f32 * 2.0).round() as u32));
    // A part put somewhere else does not get it.
    let leg = Part::new(ids.next(), &HUMAN_LEG, Lower);
    let leg_id = leg.id;
    let free = b.part(torso).unwrap().free_slot(Category::Limb).unwrap();
    b.attach(torso, free, leg).unwrap();
    assert_eq!(b.part(leg_id).unwrap().bought_slots, 0);
}

#[test]
fn acceptance_is_lost_with_the_part_even_when_reattached() {
    let mut ids = IdGen::default();
    let (mut b, _, _) = remembering_human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    let (holder, slot) = b.holder_of(arm).unwrap();
    b.grow_slot(arm, Category::Limb).unwrap();
    let kind = Category::Limb;
    while !b.record_event(arm).contains(&arm) {}
    assert_eq!(b.part(arm).unwrap().slots.len(), 3);
    let loose = b.sever(arm).remove(0);
    b.attach(holder, slot, loose).unwrap();
    let p = b.part(arm).unwrap();
    assert_eq!(p.acceptance, 0.0);
    // Natural and remembered bought slot, but not the accepted one.
    assert_eq!(p.slot_kinds, vec![Category::Appendage, kind]);
}

#[test]
fn the_whole_layout_survives_losing_the_torso() {
    let mut ids = IdGen::default();
    let (mut b, torso, bought) = remembering_human(&mut ids);
    let head = find(&b, &HUMAN_HEAD);
    // A leg in the torso's bought slot, with a bought slot of its own.
    let leg = Part::new(ids.next(), &HUMAN_LEG, Lower);
    let leg_id = leg.id;
    b.attach(torso, bought, leg).unwrap();
    b.grow_slot(leg_id, Category::Limb).unwrap();
    let leg_kind = Category::Limb;
    let fallen = b.sever(torso);
    assert_eq!(b.parts.len(), 1);
    // The head grows a torso slot (bought; GUESS any kind of slot works).
    b.part_mut(head).unwrap().push_slot(Category::Structural, SlotOrigin::Layout, None);
    let loose_torso = fallen.iter().find(|p| p.id == torso).unwrap().clone();
    assert!(loose_torso.slots.is_empty());
    b.attach(head, 0, loose_torso).unwrap();
    // The torso gets back the slots it started with and the bought one...
    let t = b.part(torso).unwrap();
    use Category::{Head as Hd, Limb as Lb};
    assert_eq!(t.slot_kinds, vec![Hd, Lb, Lb, Lb, Lb, Lb]);
    assert_eq!(t.slot_origins, [SlotOrigin::Layout; 6]);
    assert!(b.slot_bought(torso, 5) && !b.slot_bought(torso, 4));
    assert_eq!(t.bought_slots, 1);
    // ...and the leg put back in the bought slot gets its own too.
    let loose_leg = fallen.iter().find(|p| p.id == leg_id).unwrap().clone();
    b.attach(torso, 5, loose_leg).unwrap();
    assert_eq!(b.part(leg_id).unwrap().slot_kinds, vec![Category::Appendage, leg_kind]);
    // A torso dropped again loses the remembered slots.
    assert!(b.sever(torso)[0].slots.is_empty());
}

#[test]
fn starting_slots_come_back_on_a_part_without_them() {
    let mut ids = IdGen::default();
    let (mut b, torso, _) = remembering_human(&mut ids);
    let head = find(&b, &HUMAN_HEAD);
    // A rat torso swapped into the human torso's place gets
    // back the human torso's starting layout (head + 4 limb slots) on
    // top of its own tail slot, and the bought slot as bought.
    let rat = Part::new(ids.next(), &RAT_TORSO, Lower).loose();
    let rat_id = rat.id;
    b.swap(torso, rat).unwrap();
    let p = b.part(rat_id).unwrap();
    use Category::{Extra as X, Head as Hd, Limb as Lb};
    assert_eq!(p.slot_kinds, vec![X, Hd, Lb, Lb, Lb, Lb, Lb]);
    assert_eq!(p.slot_origins[0], SlotOrigin::Own);
    assert_eq!(p.slot_origins[1..], [SlotOrigin::Layout; 6]);
    assert_eq!(p.bought_slots, 1);
    assert_eq!(b.holder_of(head), Some((rat_id, 1)));
    // A limb's natural appendage slot is the limb's own (Chig
    // 2026-12-15): it leaves with the arm and is not remembered, so a
    // rat leg in the arm's place has no hand slot.
    let arm = find(&b, &HUMAN_ARM);
    let (holder, slot) = b.holder_of(arm).unwrap();
    b.sever(arm);
    let leg = Part::new(ids.next(), &RAT_LEG, Upper);
    let leg_id = leg.id;
    b.attach(holder, slot, leg).unwrap();
    assert!(b.part(leg_id).unwrap().slots.is_empty());
    assert_eq!(b.slot_cost(leg_id, Category::Limb), Some(300));
    // An ape arm there brings its own appendage slot, and only that.
    let ape = Part::new(ids.next(), &APE_ARM, Upper);
    let ape_id = ape.id;
    b.swap(leg_id, ape).unwrap();
    assert_eq!(b.part(ape_id).unwrap().slot_origins, vec![SlotOrigin::Own]);
}

#[test]
fn swapping_keeps_the_remembered_slots_and_children_in_place() {
    let mut ids = IdGen::default();
    let (mut b, torso, bought) = remembering_human(&mut ids);
    let leg = Part::new(ids.next(), &HUMAN_LEG, Lower);
    let leg_id = leg.id;
    b.attach(torso, bought, leg).unwrap();
    let new = Part::new(ids.next(), &APE_TORSO, Lower);
    let new_id = new.id;
    b.swap(torso, new).unwrap();
    let p = b.part(new_id).unwrap();
    assert_eq!(p.bought_slots, 1);
    assert_eq!(b.holder_of(leg_id), Some((new_id, p.slots.len() - 1)));
}

#[test]
fn enemies_do_not_remember_slots() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    let (holder, slot) = b.holder_of(arm).unwrap();
    b.grow_slot(arm, Category::Limb).unwrap();
    b.sever(arm);
    let new = Part::new(ids.next(), &HUMAN_ARM, Upper);
    let id = new.id;
    b.attach(holder, slot, new).unwrap();
    assert_eq!(b.part(id).unwrap().slots.len(), 1);
}

// ---- Slot types ----

/// Every slot's occupant matches the slot's kind.
fn assert_slots_match(b: &Body, ctx: &str) {
    for p in &b.parts {
        assert_eq!(p.slots.len(), p.slot_kinds.len(), "{ctx}: {}", p.name());
        for (i, c) in p.slots.iter().enumerate() {
            if let Some(c) = c {
                assert_eq!(Some(b.part(*c).unwrap().category()), b.slot_kind(p.id, i), "{ctx}: {}", p.name());
            }
        }
    }
}

#[test]
fn starting_slots_match_the_body() {
    use Category::*;
    assert_eq!(HUMAN_TORSO.slots, &[Head, Limb, Limb, Limb, Limb]);
    assert_eq!(HUMAN_HEAD.slots, &[] as &[Category]);
    assert_eq!(RAT_HEAD.slots, &[Structural], "animal heads hold the torso");
    assert_eq!(HOUND_HEAD.slots, &[Structural, Extra, Extra], "and the hound's its tongue and nose");
    assert_eq!(CRAB_CARAPACE.slots.iter().filter(|k| **k == Limb).count(), 10);
    assert_eq!(BEETLE_SHELL.slots.iter().filter(|k| **k == Limb).count(), 6);
    let mut ids = IdGen::default();
    for (name, b) in [
        ("human", human(&mut ids)),
        ("rat", rat(&mut ids)),
        ("cat", cat(&mut ids)),
        ("dog", small_dog(&mut ids)),
        ("beetle", giant_beetle(&mut ids)),
        ("hound", hound(&mut ids)),
        ("crab", crab(&mut ids)),
        ("ape", ape(&mut ids)),
    ] {
        assert_slots_match(&b, name);
        // Built bodies fit their parts' own slots: nothing had to grow.
        for p in &b.parts {
            assert_eq!(p.slot_kinds, p.def.slots, "{name}: {} grew a slot", p.name());
        }
    }
    // The human torso's head slot holds the head; an animal torso's
    // head slot stays empty because the torso hangs from the head.
    let h = human(&mut ids);
    assert_eq!(h.slot_kind(find(&h, &HUMAN_TORSO), 0), Some(Head));
    let d = hound(&mut ids);
    let torso = find(&d, &HOUND_TORSO);
    assert_eq!(d.part(torso).unwrap().slots[0], None);
    assert_eq!(d.holder_of(torso).map(|(h, i)| d.slot_kind(h, i)), Some(Some(Structural)));
    assert_eq!(d.slot_kind(torso, 99), None);
    assert_eq!(d.slot_kind(9999, 0), None);
}

#[test]
fn limbs_with_a_natural_end_piece_have_one_appendage_slot() {
    for d in [&HUMAN_ARM, &HUMAN_LEG, &APE_ARM, &APE_LEG, &HOUND_LEG, &CAT_LEG, &DOG_LEG, &CRAB_ARM] {
        assert_eq!(d.slots, &[Category::Appendage], "{}", d.name);
    }
    for d in [&RAT_LEG, &BEETLE_LEG, &CRAB_LEG] {
        assert!(d.slots.is_empty(), "{}", d.name);
    }
    // The built-in slot is not bought: an arm's first bought slot costs
    // the base price.
    let mut ids = IdGen::default();
    let b = human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    assert_eq!(b.part(arm).unwrap().bought_slots, 0);
    assert_eq!(b.slot_cost(arm, Category::Limb), Some(300));
}

#[test]
fn add_grows_a_slot_of_the_needed_kind() {
    let mut ids = IdGen::default();
    let mut b = Body::default();
    let head = b.add(Part::new(ids.next(), &HUMAN_HEAD, Lower), None);
    let leg = b.add(Part::new(ids.next(), &HUMAN_LEG, Lower), Some(head));
    assert_eq!(b.part(head).unwrap().slot_kinds, vec![Category::Limb]);
    // The leg's built-in slot is used before a new one grows.
    b.add(Part::new(ids.next(), &HUMAN_FOOT, Lower), Some(leg));
    b.add(Part::new(ids.next(), &HUMAN_HEAD, Lower), Some(leg));
    assert_eq!(b.part(leg).unwrap().slot_kinds, vec![Category::Appendage, Category::Head]);
    assert_slots_match(&b, "grown");
}

#[test]
fn grown_slots_have_the_chosen_kind_and_granted_ones_are_extra() {
    for kind in BUYABLE_SLOTS {
        let mut ids = IdGen::default();
        let mut b = human(&mut ids);
        let torso = find(&b, &HUMAN_TORSO);
        b.grow_slot(torso, kind).unwrap();
        let p = b.part(torso).unwrap();
        assert_eq!(p.slot_kinds.len(), 6);
        assert_eq!(p.slot_kinds[5], kind);
        assert_eq!(p.slot_origins[5], SlotOrigin::Layout);
        assert_eq!(p.bought_slots, 1);
        // Acceptance grants an extra slot, whatever was bought.
        let arm = find(&b, &HUMAN_ARM);
        while !b.record_event(arm).contains(&arm) {}
        let p = b.part(arm).unwrap();
        assert_eq!(p.slot_kinds, vec![Category::Appendage, Category::Extra]);
        assert_eq!(p.slot_origins[1], SlotOrigin::Accepted);
        assert_eq!(p.bought_slots, 0);
    }
    // Extra slots can't be bought.
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    assert!(b.grow_slot(torso, Category::Extra).is_err());
    assert_eq!(b.part(torso).unwrap().slots.len(), 5);
}

// ---- Speed ----

/// A size-5 torso, for the size rule.
static BIG_TORSO: PartDef =
    PartDef { name: "big torso", category: Category::Structural, max_hp: 14, size: 5, slots: TORSO_SLOTS, ..BLANK };

/// A torso of the given kind holding a head and `legs` human legs.
fn on_legs(torso: &'static PartDef, legs: usize) -> Body {
    let mut ids = IdGen::default();
    let mut b = Body::default();
    let t = b.add(Part::new(ids.next(), torso, Lower), None);
    b.add(Part::new(ids.next(), &HUMAN_HEAD, Lower), Some(t));
    for _ in 0..legs {
        b.add(Part::new(ids.next(), &HUMAN_LEG, Lower), Some(t));
    }
    b
}

#[test]
fn speed_examples() {
    let mut ids = IdGen::default();
    // Feet make their legs 20% better: 50 + 2 x 25 x 1.2 = 110.
    assert_eq!(human(&mut ids).speed(), 110);
    assert_eq!(on_legs(&HUMAN_TORSO, 2).speed(), 100, "bare legs");
    // 50 + 25 + 25 + 15 + 9.
    assert_eq!(on_legs(&HUMAN_TORSO, 4).speed(), 124);
    // A size 5 torso on four size-2 human legs is size class 4
    // (0.7 x 5 + 0.3 x 3 = 4.4): 124 x 0.9 = 111.6.
    assert_eq!(on_legs(&BIG_TORSO, 4).speed(), 112);
    assert_eq!(on_legs(&HUMAN_TORSO, 0).speed(), 50);
    // Its size-2 head alone also makes it size class 4: 50 x 0.9.
    assert_eq!(on_legs(&BIG_TORSO, 0).speed(), 45);
    // Size 1 is x1.2: a rat is (50 + 15 + 15 + 9 + 5.4) x 1.2 = 113.28.
    assert_eq!(rat(&mut ids).speed(), 113);
    // Best limbs count first: two legs and an arm as a leg are
    // 50 + 25 + 25 + 0.6 x 15, whatever order they were added in.
    let mut b = on_legs(&HUMAN_TORSO, 0);
    let t = find(&b, &HUMAN_TORSO);
    b.add(Part::new(ids.next(), &HUMAN_ARM, Lower), Some(t));
    b.add(Part::new(ids.next(), &HUMAN_LEG, Lower), Some(t));
    b.add(Part::new(ids.next(), &HUMAN_LEG, Lower), Some(t));
    assert_eq!(b.speed(), 109);
}

#[test]
fn random_starts_need_not_have_legs() {
    let mut ids = IdGen::default();
    let mut legless = 0;
    for seed in 0..200 {
        let b = random_start(&mut ids, &mut Rng::new(seed));
        assert_slots_match(&b, &format!("seed {seed}"));
        if b.parts.iter().all(|p| !(p.category() == Category::Limb && p.pos == Lower)) {
            legless += 1;
        }
    }
    assert!(legless > 0, "starts are fully random, so some have no lower limb");
}

// ---- Extras ----

#[test]
fn cats_and_beetles_have_their_extras() {
    let mut ids = IdGen::default();
    let c = cat(&mut ids);
    let head = find(&c, &CAT_HEAD);
    let whiskers = find(&c, &CAT_WHISKERS);
    assert_eq!(CAT_HEAD.slots, &[Category::Structural, Category::Extra]);
    assert_eq!(c.holder_of(whiskers), Some((head, 1)));
    assert_eq!(c.slot_kind(head, 1), Some(Category::Extra));
    let b = giant_beetle(&mut ids);
    let shell = find(&b, &BEETLE_SHELL);
    let wings = find(&b, &BEETLE_WINGS);
    assert_eq!(b.slot_kind(shell, BEETLE_SHELL.slots.len() - 1), Some(Category::Extra));
    assert_eq!(b.holder_of(wings).map(|(h, _)| h), Some(shell));
    // Extras never attack, and each one's effect is on its def.
    assert!(CAT_WHISKERS.attack.is_none() && BEETLE_WINGS.attack.is_none());
    assert!(c.attacks().iter().all(|a| a.source != whiskers));
    assert_eq!(CAT_WHISKERS.extra, &[ExtraEffect::Evasion(2.0)]);
    assert_eq!(BEETLE_WINGS.extra, &[ExtraEffect::Speed(10.0)]);
    // Worth a fixed GUESS point value each.
    assert_eq!(CAT_WHISKERS.point_value(), EXTRA_POINT_VALUE);
    assert_eq!(BEETLE_WINGS.point_value(), EXTRA_POINT_VALUE);
    assert_eq!(CAT_WHISKERS.human_baseline().map(|d| d.name), None);
}

#[test]
fn extras_apply_their_effects() {
    let mut ids = IdGen::default();
    let mut c = cat(&mut ids);
    let evasion = c.evasion();
    c.sever(find(&c, &CAT_WHISKERS));
    assert_eq!(evasion, 8, "cat evasion");
    assert_eq!(c.evasion(), evasion - 2, "whiskers are +2 evasion");
    let mut b = giant_beetle(&mut ids);
    let speed = b.speed();
    b.sever(find(&b, &BEETLE_WINGS));
    assert_eq!(speed, 94, "giant beetle speed");
    assert_eq!(b.speed(), speed - 10, "wings are +10 speed");
}

/// The extra of `def` grafted onto a fresh human torso in a new extra
/// slot, so tests can check an effect works away from its animal.
fn human_with_extra(ids: &mut IdGen, def: &'static PartDef) -> Body {
    let mut h = human(ids);
    let torso = find(&h, &HUMAN_TORSO);
    h.part_mut(torso).unwrap().push_slot(Category::Extra, SlotOrigin::Layout, None);
    let slot = h.part(torso).unwrap().slots.len() - 1;
    h.attach(torso, slot, Part::new(ids.next(), def, Lower)).unwrap();
    h
}

#[test]
fn every_animal_but_humans_has_a_natural_extra() {
    let mut ids = IdGen::default();
    let creatures: [(&str, Body, &'static PartDef, &'static PartDef); 7] = [
        ("rat", rat(&mut ids), &RAT_TORSO, &RAT_TAIL),
        ("cat", cat(&mut ids), &CAT_HEAD, &CAT_WHISKERS),
        ("small dog", small_dog(&mut ids), &DOG_HEAD, &DOG_EARS),
        ("giant beetle", giant_beetle(&mut ids), &BEETLE_SHELL, &BEETLE_WINGS),
        ("hound", hound(&mut ids), &HOUND_HEAD, &HOUND_NOSE),
        ("crab", crab(&mut ids), &CRAB_CARAPACE, &CRAB_BARNACLES),
        ("ape", ape(&mut ids), &APE_HEAD, &APE_BROW_RIDGE),
    ];
    for (name, b, holder_def, extra_def) in &creatures {
        let holder = find(b, holder_def);
        let extra = find(b, extra_def);
        // In the holder's natural extra slot, appended last so older
        // slot indices are unchanged.
        let last = holder_def.slots.len() - 1;
        assert_eq!(holder_def.slots[last], Category::Extra, "{name}");
        assert_eq!(b.holder_of(extra), Some((holder, last)), "{name}");
        assert_eq!(b.part(holder).unwrap().slot_origins[last], SlotOrigin::Own, "{name}");
        assert!(extra_def.attack.is_none(), "{name}");
        assert!(b.attacks().iter().all(|a| a.source != extra), "{name}");
        // Extras cost the flat extra price plus their element's
        // affinity price (crab barnacles are Water).
        let element = creatures::points_el::pt_element_bonus(extra_def);
        assert_eq!(extra_def.point_value(), EXTRA_POINT_VALUE + element, "{name}");
        assert!(!extra_def.extra.is_empty(), "{name}");
    }
    // Humans have none.
    let h = human(&mut ids);
    assert!(h.parts.iter().all(|p| p.category() != Category::Extra));
    assert_eq!(RAT_TAIL.extra, &[ExtraEffect::Accuracy(1.0)]);
    assert_eq!(DOG_EARS.extra, &[ExtraEffect::Vision(2)]);
    assert_eq!(HOUND_NOSE.extra, &[ExtraEffect::Accuracy(1.0), ExtraEffect::Vision(2)]);
    assert_eq!(HOUND_TONGUE.extra, &[ExtraEffect::Regen(1)]);
    assert_eq!(CRAB_BARNACLES.extra, &[ExtraEffect::Protection(1)]);
    assert_eq!(APE_BROW_RIDGE.extra, &[ExtraEffect::Protection(1)]);
}

#[test]
fn extra_effects_describe_themselves() {
    assert_eq!(ExtraEffect::Evasion(2.0).describe(), "+2 evasion");
    assert_eq!(ExtraEffect::Speed(10.0).describe(), "+10 speed");
    assert_eq!(ExtraEffect::Accuracy(1.0).describe(), "+1 accuracy");
    assert_eq!(ExtraEffect::Vision(2).describe(), "+2 vision");
    assert_eq!(ExtraEffect::Regen(1).describe(), "+1 HP regeneration");
    assert_eq!(ExtraEffect::Protection(1).describe(), "+1 protection on the part it grows on");
    assert_eq!(ExtraEffect::Carry(2).describe(), "+2 carry capacity");
}

#[test]
fn rat_tail_adds_accuracy_to_every_attack() {
    let mut ids = IdGen::default();
    let mut r = rat(&mut ids);
    let with: Vec<i32> = r.attacks().iter().map(|a| a.accuracy).collect();
    assert_eq!(r.extra_accuracy(), 1.0);
    r.sever(find(&r, &RAT_TAIL));
    let without: Vec<i32> = r.attacks().iter().map(|a| a.accuracy).collect();
    assert_eq!(with, without.iter().map(|a| a + 1).collect::<Vec<_>>());
    // Grafted onto a human: punches, kicks, headbutts and throws all +1.
    let plain = human(&mut ids);
    let tailed = human_with_extra(&mut ids, &RAT_TAIL);
    let acc = |b: &Body| b.attacks().iter().map(|a| a.accuracy).collect::<Vec<_>>();
    assert_eq!(acc(&tailed), acc(&plain).iter().map(|a| a + 1).collect::<Vec<_>>());
    let hand = |b: &Body| find(b, &HUMAN_HAND);
    assert_eq!(tailed.accuracy_from(hand(&tailed)), plain.accuracy_from(hand(&plain)) + 1.0);
    // The head's own accuracy (shown on its own) is unchanged.
    assert_eq!(tailed.head_accuracy(), plain.head_accuracy());
}

#[test]
fn small_dog_ears_add_vision() {
    let mut ids = IdGen::default();
    let mut d = small_dog(&mut ids);
    assert_eq!(d.vision(), 12);
    d.sever(find(&d, &DOG_EARS));
    assert_eq!(d.vision(), 10);
    let h = human_with_extra(&mut ids, &DOG_EARS);
    assert_eq!(h.vision(), human(&mut ids).vision() + 2);
    // Ears without a head see nothing.
    let mut b = Body::default();
    let t = b.add(Part::new(ids.next(), &HUMAN_TORSO, Lower), None);
    b.part_mut(t).unwrap().push_slot(Category::Extra, SlotOrigin::Layout, None);
    let slot = b.part(t).unwrap().slots.len() - 1;
    b.attach(t, slot, Part::new(ids.next(), &DOG_EARS, Lower)).unwrap();
    assert_eq!(b.vision(), 0);
}

#[test]
fn hound_tongue_adds_regeneration() {
    let mut ids = IdGen::default();
    let mut d = hound(&mut ids);
    assert_eq!(d.regen_bonus(), 1);
    let torso = find(&d, &HOUND_TORSO);
    let head = find(&d, &HOUND_HEAD);
    d.part_mut(torso).unwrap().hp -= 3;
    d.part_mut(head).unwrap().hp -= 1;
    // Each point goes to whichever part is most hurt at the time.
    d.regenerate(d.regen_bonus() + 1);
    assert_eq!(d.part(torso).unwrap().hp, d.part(torso).unwrap().max_hp() - 1);
    assert_eq!(d.part(head).unwrap().hp, d.part(head).unwrap().max_hp() - 1);
    d.regenerate(5);
    assert!(d.parts.iter().all(|p| p.hp == p.max_hp()), "never past full");
    // The nose is a nose: it does not heal.
    d.sever(find(&d, &HOUND_NOSE));
    assert_eq!(d.regen_bonus(), 1);
    d.sever(find(&d, &HOUND_TONGUE));
    assert_eq!(d.regen_bonus(), 0);
    assert_eq!(human(&mut ids).regen_bonus(), 0);
    assert_eq!(human_with_extra(&mut ids, &HOUND_TONGUE).regen_bonus(), 1);
}

#[test]
fn crab_barnacles_protect_their_holder() {
    let mut ids = IdGen::default();
    let mut c = crab(&mut ids);
    let carapace = find(&c, &CRAB_CARAPACE);
    let leg = find(&c, &CRAB_LEG);
    // Armored carapace 1 + barnacles 1; an unarmored leg gets nothing.
    assert_eq!(c.protection(carapace), 2);
    assert_eq!(c.protection(leg), 0);
    c.sever(find(&c, &CRAB_BARNACLES));
    assert_eq!(c.protection(carapace), 1);
    // Grafted onto a human, they protect only the part holding them.
    let h = human_with_extra(&mut ids, &CRAB_BARNACLES);
    let holder = h.holder_of(find(&h, &CRAB_BARNACLES)).unwrap().0;
    for p in &h.parts {
        let expected = if p.id == holder { 1 } else { 0 };
        assert_eq!(h.protection(p.id), expected, "{}", p.name());
    }
}

#[test]
fn carry_extras_add_carry_capacity() {
    // The dung beetle's strongback: +2 carry.
    const CARRY: &PartDef = &creatures::STRONGBACK;
    let mut ids = IdGen::default();
    let mut a = creatures::bugs::giant_dung_beetle(&mut ids);
    let with = a.carry_capacity();
    a.sever(find(&a, CARRY));
    assert_eq!(a.carry_capacity(), with - 2);
    let h = human_with_extra(&mut ids, CARRY);
    assert_eq!(h.carry_capacity(), human(&mut ids).carry_capacity() + 2);
    // A carry extra alone lets a handless body carry.
    let mut b = Body::default();
    let t = b.add(Part::new(ids.next(), &HUMAN_TORSO, Lower), None);
    b.part_mut(t).unwrap().push_slot(Category::Extra, SlotOrigin::Layout, None);
    let slot = b.part(t).unwrap().slots.len() - 1;
    b.attach(t, slot, Part::new(ids.next(), CARRY, Lower)).unwrap();
    assert_eq!(b.carry_capacity(), 2);
}

#[test]
fn ape_brow_ridge_protects_its_head() {
    let mut ids = IdGen::default();
    let mut a = ape(&mut ids);
    let head = find(&a, &APE_HEAD);
    let torso = find(&a, &APE_TORSO);
    assert_eq!(a.protection(head), 1);
    assert_eq!(a.protection(torso), 0);
    a.sever(find(&a, &APE_BROW_RIDGE));
    assert_eq!(a.protection(head), 0);
}

#[test]
fn any_extra_fits_any_extra_slot() {
    let mut ids = IdGen::default();
    let mut c = cat(&mut ids);
    let mut b = giant_beetle(&mut ids);
    let head = find(&c, &CAT_HEAD);
    let shell = find(&b, &BEETLE_SHELL);
    let (_, whisker_slot) = c.holder_of(find(&c, &CAT_WHISKERS)).unwrap();
    let (_, wing_slot) = b.holder_of(find(&b, &BEETLE_WINGS)).unwrap();
    let whiskers = c.sever(find(&c, &CAT_WHISKERS)).remove(0);
    let wings = b.sever(find(&b, &BEETLE_WINGS)).remove(0);
    // Wings on a cat head, whiskers on a beetle shell.
    let (wid, kid) = (wings.id, whiskers.id);
    c.attach(head, whisker_slot, wings).unwrap();
    b.attach(shell, wing_slot, whiskers.clone()).unwrap();
    assert_eq!(c.holder_of(wid), Some((head, whisker_slot)));
    assert_eq!(b.holder_of(kid), Some((shell, wing_slot)));
    // Extras only go in extra slots, and extra slots only take extras.
    let mut h = human(&mut ids);
    let hand = find(&h, &HUMAN_HAND);
    let (arm, slot) = h.holder_of(hand).unwrap();
    h.sever(hand);
    let loose_whiskers = b.sever(kid).remove(0);
    assert_eq!(h.attach(arm, slot, loose_whiskers), Err("that slot only takes an appendage"));
    let paw = Part::new(ids.next(), &CAT_PAW, Lower);
    assert_eq!(b.attach(shell, wing_slot, paw), Err("that slot only takes an extra"));
}

#[test]
fn heads_and_torsos_keep_only_their_natural_extra_slots_when_dropped() {
    let mut ids = IdGen::default();
    // A beetle shell keeps its wings slot and nothing else.
    let mut b = giant_beetle(&mut ids);
    let shell = find(&b, &BEETLE_SHELL);
    b.grow_slot(shell, Category::Limb).unwrap();
    b.part_mut(shell).unwrap().push_slot(Category::Extra, SlotOrigin::Accepted, None);
    let loose = b.sever(shell);
    let s = loose.iter().find(|p| p.id == shell).unwrap();
    assert_eq!(s.slot_kinds, vec![Category::Extra]);
    assert_eq!(s.slot_origins, vec![SlotOrigin::Own]);
    assert_eq!(s.slot_kinds, BEETLE_SHELL.travelling_slots());
    // Wings that fell with it are loose too, with no slots.
    assert!(loose.iter().any(|p| std::ptr::eq(p.def, &BEETLE_WINGS) && p.slots.is_empty()));
    // A cat head keeps its whiskers slot but not its torso slot.
    let mut c = cat(&mut ids);
    let head = find(&c, &CAT_HEAD);
    let loose = c.sever(head);
    assert_eq!(loose[0].id, head);
    assert_eq!(loose[0].slot_kinds, vec![Category::Extra]);
    assert!(loose[0].slots.iter().all(|s| s.is_none()));
    // Bought, accepted and built extra slots never travel: a human torso
    // with an accepted extra slot drops with none.
    let mut h = human(&mut ids);
    let torso = find(&h, &HUMAN_TORSO);
    h.part_mut(torso).unwrap().push_slot(Category::Extra, SlotOrigin::Accepted, None);
    h.part_mut(torso).unwrap().push_slot(Category::Extra, SlotOrigin::Layout, None);
    assert!(h.sever(torso)[0].slots.is_empty());
    // A dropped cat head put back on a body brings its whiskers slot.
    let mut d = Body::default();
    let t = d.add(Part::new(ids.next(), &HUMAN_TORSO, Lower), None);
    let mut cat_head = loose[0].clone();
    cat_head.slots = vec![None];
    d.attach(t, 0, cat_head).unwrap();
    let w = Part::new(ids.next(), &CAT_WHISKERS, Lower);
    let wid = w.id;
    d.attach(head, 0, w).unwrap();
    assert_eq!(d.holder_of(wid), Some((head, 0)));
}

#[test]
fn extras_gain_no_acceptance_and_grow_no_slots() {
    let mut ids = IdGen::default();
    let mut c = cat(&mut ids);
    let head = find(&c, &CAT_HEAD);
    let whiskers = find(&c, &CAT_WHISKERS);
    for _ in 0..500 {
        assert!(c.record_event(whiskers).is_empty());
    }
    assert_eq!(c.part(whiskers).unwrap().acceptance, 0.0);
    // Nothing flows up to the head either.
    assert_eq!(c.part(head).unwrap().acceptance, 0.0);
    assert_eq!(c.acceptance_bonus(whiskers), 0.0);
    // No slots can be bought on an extra.
    assert_eq!(c.slot_cost(whiskers, Category::Limb), None);
    assert_eq!(c.grow_slot(whiskers, Category::Limb), Err("extras cannot grow slots"));
    assert!(c.part(whiskers).unwrap().slots.is_empty());
}

// ---- Torso redirect on heads ----

#[test]
fn hits_on_a_head_go_to_its_own_torso_at_double_the_chance() {
    let mut ids = IdGen::default();
    // A beetle head holds its shell: 30% becomes 60% on head hits.
    let b = giant_beetle(&mut ids);
    let head = find(&b, &BEETLE_HEAD);
    let shell = find(&b, &BEETLE_SHELL);
    assert_eq!(b.redirect_for(head), Some((shell, 60)));
    assert_eq!(b.redirect_for(find(&b, &BEETLE_LEG)), Some((shell, 30)));
    // A human head hangs from its torso: 20% becomes 40%.
    let h = human(&mut ids);
    let torso = find(&h, &HUMAN_TORSO);
    assert_eq!(h.redirect_for(find(&h, &HUMAN_HEAD)), Some((torso, 40)));
    assert_eq!(h.redirect_for(find(&h, &HUMAN_ARM)), Some((torso, 20)));
    // The head's own torso, even if another one redirects more.
    let mut two = human(&mut ids);
    let t = find(&two, &HUMAN_TORSO);
    let leg = find(&two, &HUMAN_LEG);
    let crab_shell = two.add(Part::new(ids.next(), &CRAB_CARAPACE, Lower), Some(leg));
    let head = find(&two, &HUMAN_HEAD);
    assert_eq!(two.redirect_part(), Some((crab_shell, 35)));
    assert_eq!(two.redirect_for(head), Some((t, 40)));
    // A head with no torso next to it falls back to the usual rule.
    let (mut chain, p) = torso_chain(&mut ids);
    let far_head = chain.add(Part::new(ids.next(), &APE_HEAD, Lower), Some(p[4]));
    assert_eq!(chain.redirect_for(far_head), chain.redirect_part());
    assert_eq!(chain.redirect_for(far_head).map(|(_, r)| r), Some(20));
}

/// A torso that redirects most hits, for the cap.
static WALL_TORSO: PartDef = PartDef {
    name: "wall torso",
    category: Category::Structural,
    max_hp: 14,
    size: 3,
    slots: TORSO_SLOTS,
    redirect: 60,
    ..BLANK
};

#[test]
fn head_redirect_is_capped_at_95() {
    let mut ids = IdGen::default();
    let mut b = Body::default();
    let t = b.add(Part::new(ids.next(), &WALL_TORSO, Lower), None);
    let head = b.add(Part::new(ids.next(), &HUMAN_HEAD, Lower), Some(t));
    assert_eq!(b.redirect_for(head), Some((t, 95)));
    assert_eq!(b.redirect_part(), Some((t, 60)));
    // Acceptance raises the torso's own chance before doubling: a fully
    // accepted shell is 36%, so 72% on head hits.
    let mut g = giant_beetle(&mut ids);
    let shell = find(&g, &BEETLE_SHELL);
    g.part_mut(shell).unwrap().acceptance = 1.0;
    assert_eq!(g.redirect_for(find(&g, &BEETLE_HEAD)), Some((shell, 72)));
}
