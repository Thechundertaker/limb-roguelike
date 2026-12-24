//! Edge-case tests for bodies and the game rules, written against the public
//! API only.

use std::collections::{HashMap, HashSet};

use crate::body::{
    self, crab, human, random_start, Body, Category, IdGen, LimbPos, Part, PartId, SlotOrigin, APE_TORSO,
    CRAB_CARAPACE, CRAB_CLAW, HOUND_LEG, HUMAN_ARM, HUMAN_HAND, HUMAN_HEAD, HUMAN_LEG, HUMAN_TORSO,
};
use crate::game::{Action, Game, RunState, Source, Species};
use crate::rng::Rng;
use crate::test_util::{find, heads, human_game};

// ---- Helpers ----

fn roots(body: &Body) -> Vec<PartId> {
    body.parts.iter().filter(|p| body.holder_of(p.id).is_none()).map(|p| p.id).collect()
}

/// Everything about a body that an operation could change.
fn snapshot(body: &Body) -> Vec<(PartId, Vec<Option<PartId>>, LimbPos, i32)> {
    body.parts.iter().map(|p| (p.id, p.slots.clone(), p.pos, p.hp)).collect()
}

/// Check the structural invariants of a body and the loose parts that go
/// with it. Panics with `ctx` on the first violation.
fn check_invariants(body: &Body, loose: &[Part], ctx: &str) {
    // Ids are unique across the body and the loose parts.
    let mut seen = HashSet::new();
    for p in body.parts.iter().chain(loose) {
        assert!(seen.insert(p.id), "{ctx}: duplicate part id {}", p.id);
    }
    let in_body: HashSet<PartId> = body.parts.iter().map(|p| p.id).collect();

    // No dangling slot ids, nothing holds itself, at most one holder each.
    let mut holders: HashMap<PartId, PartId> = HashMap::new();
    for p in &body.parts {
        assert_eq!(p.slots.len(), p.slot_kinds.len(), "{ctx}: {} slot kinds out of step", p.id);
        assert_eq!(p.slots.len(), p.slot_origins.len(), "{ctx}: {} slot origins out of step", p.id);
        // A part always has exactly its own slots (the ones that travel
        // with it: a torso's or head's natural extra slots, every natural
        // slot of anything else), in template order.
        let own: Vec<_> =
            (0..p.slots.len()).filter(|&i| p.slot_origins[i] == SlotOrigin::Own).map(|i| p.slot_kinds[i]).collect();
        assert_eq!(own, p.def.travelling_slots(), "{ctx}: {} changed its own slots", p.id);
        // At most one acceptance slot, an extra one, and only with the flag.
        let accepted: Vec<_> = (0..p.slots.len())
            .filter(|&i| p.slot_origins[i] == SlotOrigin::Accepted)
            .map(|i| p.slot_kinds[i])
            .collect();
        assert!(
            accepted.is_empty() || (accepted == [Category::Extra] && p.accepted_slot),
            "{ctx}: {} acceptance slots {accepted:?}",
            p.id
        );
        for (i, c) in p.slots.iter().enumerate() {
            let Some(c) = c else { continue };
            assert!(in_body.contains(c), "{ctx}: part {} holds missing part {c}", p.id);
            // A slot's occupant always matches the slot's kind.
            let kind = body.slot_kind(p.id, i);
            assert_eq!(body.part(*c).map(|c| c.category()), kind, "{ctx}: part {c} in a {kind:?} slot");
            assert_ne!(*c, p.id, "{ctx}: part {} holds itself", p.id);
            if let Some(prev) = holders.insert(*c, p.id) {
                panic!("{ctx}: part {c} held by both {prev} and {}", p.id);
            }
        }
    }

    // Loose parts carry nothing, and keep their slot types.
    for p in loose {
        assert!(p.slots.iter().all(|s| s.is_none()), "{ctx}: loose part {} still holds parts", p.id);
        assert_eq!(p.slots.len(), p.slot_kinds.len(), "{ctx}: loose part {} slot kinds out of step", p.id);
        // Loose parts carry only their own slots (torsos and heads only
        // their natural extra slots).
        assert!(p.slot_origins.iter().all(|o| *o == SlotOrigin::Own), "{ctx}: loose part {} kept grown slots", p.id);
        assert_eq!(p.slot_kinds, p.def.travelling_slots(), "{ctx}: loose {} kept the wrong slots", p.name());
    }

    if !body.is_alive() {
        assert!(body.parts.is_empty(), "{ctx}: dead body still has {} parts", body.parts.len());
        return;
    }

    // Exactly one root, and every part is reachable from it.
    let r = roots(body);
    assert_eq!(r.len(), 1, "{ctx}: expected one root, found {r:?}");
    let mut reached = HashSet::from([r[0]]);
    let mut stack = vec![r[0]];
    while let Some(cur) = stack.pop() {
        for c in body.children(cur) {
            if reached.insert(c) {
                stack.push(c);
            }
        }
    }
    assert_eq!(reached.len(), body.parts.len(), "{ctx}: body is not connected");
    // The tree walk used by the UI sees every part exactly once.
    let rows = body.rows().iter().filter(|r| matches!(r, body::BodyRow::Part { .. })).count();
    assert_eq!(rows, body.parts.len(), "{ctx}: rows() disagrees with parts");
}

/// A body that is just a human torso, returned with the torso id.
fn torso_with(ids: &mut IdGen) -> (Body, PartId) {
    let mut b = Body::default();
    let t = b.add(Part::new(ids.next(), &HUMAN_TORSO, LimbPos::Lower), None);
    (b, t)
}

// ---- Severing ----

#[test]
fn severing_the_root_torso_keeps_the_head_alone() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    let head = find(&b, &HUMAN_HEAD);
    let loose = b.sever(torso);
    assert_eq!(loose[0].id, torso, "severed part comes first");
    assert_eq!(loose.len(), 9);
    assert_eq!(b.parts.len(), 1);
    assert_eq!(b.parts[0].id, head);
    assert!(b.is_alive());
    check_invariants(&b, &loose, "after torso sever");
    assert_eq!(b.size_class(), HUMAN_HEAD.size, "no torso: biggest part sets size");
    assert_eq!(b.speed(), 55, "a crawl at size 2: 50 x 1.1");
    assert!(!b.can_carry());
}

#[test]
fn severing_a_torso_on_random_starts_keeps_head_group() {
    let mut ids = IdGen::default();
    let mut tested = 0;
    for seed in 0..200 {
        let mut rng = Rng::new(seed);
        let mut b = random_start(&mut ids, &mut rng);
        let Some(torso) = b.parts.iter().find(|p| p.category() == Category::Structural).map(|p| p.id) else {
            continue;
        };
        let total = b.parts.len();
        let loose = b.sever(torso);
        assert!(b.is_alive(), "seed {seed}");
        assert_eq!(b.parts.len() + loose.len(), total, "seed {seed}: parts lost or duplicated");
        assert!(b.part(torso).is_none());
        check_invariants(&b, &loose, &format!("seed {seed}"));
        tested += 1;
    }
    assert!(tested > 100);
}

#[test]
fn severing_a_missing_part_does_nothing() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let before = snapshot(&b);
    assert!(b.sever(9999).is_empty());
    assert_eq!(snapshot(&b), before);
}

#[test]
fn two_heads_severing_one_keeps_the_other() {
    let mut ids = IdGen::default();
    let (mut b, t) = torso_with(&mut ids);
    let h1 = b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(t));
    let h2 = b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(t));
    let arm = b.add(Part::new(ids.next(), &HUMAN_ARM, LimbPos::Upper), Some(t));
    b.add(Part::new(ids.next(), &HUMAN_HAND, LimbPos::Lower), Some(arm));
    let loose = b.sever(h1);
    assert_eq!(loose.len(), 1);
    assert_eq!(loose[0].id, h1);
    assert!(b.is_alive());
    assert_eq!(heads(&b), vec![h2]);
    assert_eq!(b.parts.len(), 4);
    check_invariants(&b, &loose, "two heads");
    // Then losing the second one kills.
    let loose = b.sever(h2);
    assert!(!b.is_alive());
    assert_eq!(loose.len(), 4);
    check_invariants(&b, &loose, "no heads");
}

#[test]
fn severing_a_joining_torso_keeps_the_bigger_head_group() {
    let mut ids = IdGen::default();
    let (mut b, t) = torso_with(&mut ids);
    // Small group: limb holding a head.
    let neck = b.add(Part::new(ids.next(), &HUMAN_ARM, LimbPos::Upper), Some(t));
    let small_head = b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(neck));
    // Big group: a second torso with a head and two limbs.
    let t2 = b.add(Part::new(ids.next(), &HUMAN_TORSO, LimbPos::Lower), Some(t));
    let big_head = b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(t2));
    let l1 = b.add(Part::new(ids.next(), &HUMAN_LEG, LimbPos::Lower), Some(t2));
    let l2 = b.add(Part::new(ids.next(), &HUMAN_LEG, LimbPos::Lower), Some(t2));
    check_invariants(&b, &[], "built");

    let loose = b.sever(t);
    let kept: HashSet<PartId> = b.parts.iter().map(|p| p.id).collect();
    assert_eq!(kept, HashSet::from([t2, big_head, l1, l2]));
    let dropped: HashSet<PartId> = loose.iter().map(|p| p.id).collect();
    assert_eq!(dropped, HashSet::from([t, neck, small_head]));
    assert_eq!(roots(&b), vec![t2], "the second torso becomes the root");
    check_invariants(&b, &loose, "after split");
}

#[test]
fn more_heads_beat_a_bigger_group() {
    let mut ids = IdGen::default();
    let (mut b, t) = torso_with(&mut ids);
    // Two heads on a bare torso (3 parts).
    let t2 = b.add(Part::new(ids.next(), &HUMAN_TORSO, LimbPos::Lower), Some(t));
    let h1 = b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(t2));
    let h2 = b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(t2));
    // One head with lots of limbs (5 parts).
    let t3 = b.add(Part::new(ids.next(), &HUMAN_TORSO, LimbPos::Lower), Some(t));
    b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(t3));
    for _ in 0..3 {
        b.add(Part::new(ids.next(), &HUMAN_LEG, LimbPos::Lower), Some(t3));
    }
    let loose = b.sever(t);
    let kept: HashSet<PartId> = b.parts.iter().map(|p| p.id).collect();
    assert_eq!(kept, HashSet::from([t2, h1, h2]));
    assert_eq!(loose.len(), 6);
    check_invariants(&b, &loose, "more heads win");
}

// ---- Attaching ----

#[test]
fn attach_rejects_bad_targets() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    let foot = || Part::new(9000, &body::HUMAN_FOOT, LimbPos::Lower);
    assert_eq!(b.attach(9999, 0, foot()), Err("no such part"));
    assert_eq!(b.attach(torso, 99, foot()), Err("no such slot"));
    assert_eq!(b.attach(torso, 0, foot()), Err("that slot is taken"));
    let head = find(&b, &HUMAN_HEAD);
    assert_eq!(b.attach(head, 0, foot()), Err("no such slot"), "heads have no slots");
    // Free a limb slot on the torso: it refuses a foot and takes a leg.
    let leg = find(&b, &HUMAN_LEG);
    let (_, slot) = b.holder_of(leg).unwrap();
    b.sever(leg);
    assert_eq!(b.slot_kind(torso, slot), Some(Category::Limb));
    assert_eq!(b.attach(torso, slot, foot()), Err("that slot only takes a limb"));
    assert_eq!(b.attach(torso, slot, Part::new(9001, &HUMAN_HEAD, LimbPos::Lower)), Err("that slot only takes a limb"));
    assert!(b.attach(torso, slot, Part::new(9002, &HUMAN_LEG, LimbPos::Lower)).is_ok());
    assert_eq!(b.parts.len(), 9);
    check_invariants(&b, &[], "after refused attaches");
}

// ---- Swapping ----

#[test]
fn swap_root_for_part_with_enough_slots() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    assert_eq!(roots(&b), vec![torso]);
    let children = b.children(torso);
    let carapace = Part::new(ids.next(), &CRAB_CARAPACE, LimbPos::Lower);
    let cid = carapace.id;
    let loose = b.swap(torso, carapace).unwrap();
    assert_eq!(loose.len(), 1);
    assert_eq!(loose[0].id, torso);
    assert_eq!(roots(&b), vec![cid], "new part is the root");
    assert_eq!(b.children(cid), children, "children kept in order");
    assert_eq!(b.part(cid).unwrap().slots.len(), CRAB_CARAPACE.slots.len());
    assert_eq!(b.parts.len(), 10);
    assert_eq!(b.size_class(), CRAB_CARAPACE.size);
    check_invariants(&b, &loose, "root swap");
}

#[test]
fn swap_root_for_part_with_too_few_slots_keeps_first_children() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    let head = find(&b, &HUMAN_HEAD);
    // A fifth limb grows a fifth limb slot; an ape torso has only four.
    let extra = b.add(Part::new(ids.next(), &HUMAN_LEG, LimbPos::Lower), Some(torso));
    let ape = Part::new(ids.next(), &APE_TORSO, LimbPos::Lower);
    let aid = ape.id;
    let loose = b.swap(torso, ape).unwrap();
    assert_eq!(roots(&b), vec![aid]);
    assert_eq!(b.children(aid)[0], head, "the head goes in the head slot");
    assert_eq!(b.children(aid).len(), 5);
    // The bare extra leg is the smallest branch, so it is the one left over.
    assert_eq!(loose.iter().map(|p| p.id).collect::<Vec<_>>(), vec![torso, extra]);
    check_invariants(&b, &loose, "root swap with too few slots");
}

#[test]
fn swap_moves_children_only_into_slots_of_their_kind() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    // A limb as the new root has only an appendage slot: the head can't
    // move onto it, so the new part would be cut off from the head.
    let before = snapshot(&b);
    assert!(b.swap(torso, Part::new(ids.next(), &HUMAN_ARM, LimbPos::Upper)).is_err());
    assert_eq!(snapshot(&b), before);
    // Swapping an arm for a crab leg (no slots) drops the hand.
    let arm = find(&b, &HUMAN_ARM);
    let hand = b.children(arm)[0];
    let leg = Part::new(ids.next(), &body::CRAB_LEG, LimbPos::Upper);
    let loose = b.swap(arm, leg).unwrap();
    assert_eq!(loose.iter().map(|p| p.id).collect::<Vec<_>>(), vec![arm, hand]);
    check_invariants(&b, &loose, "arm to crab leg");
}

#[test]
fn replacement_must_match_the_slot_it_goes_into() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let hand = find(&b, &HUMAN_HAND);
    let before = snapshot(&b);
    // A leg can't take the place of a hand: the arm's slot takes appendages.
    let leg_for_hand = Part::new(ids.next(), &HUMAN_LEG, LimbPos::Lower);
    assert_eq!(b.swap(hand, leg_for_hand).err(), Some("that slot only takes an appendage"));
    let leg = find(&b, &HUMAN_LEG);
    assert_eq!(
        b.swap(leg, Part::new(ids.next(), &HUMAN_TORSO, LimbPos::Lower)).err(),
        Some("that slot only takes a limb")
    );
    assert_eq!(snapshot(&b), before);
    // A different limb in a limb slot is fine.
    assert!(b.swap(leg, Part::new(ids.next(), &HOUND_LEG, LimbPos::Lower)).is_ok());
}

#[test]
fn swap_in_middle_keeps_holder_slot() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let hand = find(&b, &HUMAN_HAND);
    let (arm, slot) = b.holder_of(hand).unwrap();
    let mut crab = crab(&mut ids);
    let claw = crab.sever(find(&crab, &CRAB_CLAW)).remove(0);
    let cid = claw.id;
    b.swap(hand, claw).unwrap();
    assert_eq!(b.holder_of(cid), Some((arm, slot)));
}

#[test]
fn refused_swap_leaves_body_untouched() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let before = snapshot(&b);
    let head = find(&b, &HUMAN_HEAD);
    assert!(b.swap(head, Part::new(ids.next(), &HOUND_LEG, LimbPos::Lower)).is_err());
    assert_eq!(snapshot(&b), before);
    assert!(b.swap(9999, Part::new(ids.next(), &HOUND_LEG, LimbPos::Lower)).is_err());
    assert_eq!(snapshot(&b), before);
}

#[test]
fn swap_that_disconnects_new_part_is_refused() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    let before = snapshot(&b);
    // A hand has no slots, so as the new root it holds nothing and the head
    // group stays behind without it.
    let hand = Part::new(ids.next(), &HUMAN_HAND, LimbPos::Lower);
    let result = b.swap(torso, hand);
    assert!(result.is_err(), "swap returned Ok but the new part was dropped: {:?}", result.map(|l| l.len()));
    assert_eq!(snapshot(&b), before);
}

// ---- Randomized operations ----

/// Every empty slot on the body as (holder, slot).
fn empty_slots(body: &Body) -> Vec<(PartId, usize)> {
    body.parts
        .iter()
        .flat_map(|p| p.slots.iter().enumerate().filter(|(_, s)| s.is_none()).map(move |(i, _)| (p.id, i)))
        .collect()
}

fn pick<T: Copy>(rng: &mut Rng, items: &[T]) -> Option<T> {
    if items.is_empty() {
        None
    } else {
        Some(items[rng.index(items.len())])
    }
}

/// A fresh body for the random-operations test: a random start, or with
/// `mixed` sometimes a cat or a giant beetle, whose head and shell have
/// natural extra slots (whiskers, wings).
fn fresh_body(mixed: bool, ids: &mut IdGen, rng: &mut Rng) -> Body {
    if !mixed {
        return random_start(ids, rng);
    }
    match rng.range(0, 2) {
        0 => body::cat(ids),
        1 => body::giant_beetle(ids),
        _ => random_start(ids, rng),
    }
}

#[test]
fn random_operations_keep_invariants() {
    for (seed, mixed) in [(1u64, false), (7, false), (42, false), (1234, false), (5, true), (99, true), (2024, true)] {
        let mut rng = Rng::new(seed);
        let mut ids = IdGen::default();
        let mut body = fresh_body(mixed, &mut ids, &mut rng);
        let mut loose: Vec<Part> = Vec::new();
        let mut total = body.parts.len();
        let (mut severs, mut attaches, mut swaps, mut skipped_swaps, mut flips, mut deaths) = (0, 0, 0, 0, 0, 0);
        check_invariants(&body, &loose, "start");

        for step in 0..1000 {
            let ctx = format!("seed {seed} step {step}");
            if !body.is_alive() {
                deaths += 1;
                body = fresh_body(mixed, &mut ids, &mut rng);
                total += body.parts.len();
            }
            let part_ids: Vec<PartId> = body.parts.iter().map(|p| p.id).collect();
            match rng.range(0, 3) {
                0 => {
                    // Sever a random part (rarely, so bodies get to grow).
                    if !rng.percent(50) {
                        continue;
                    }
                    let id = pick(&mut rng, &part_ids).unwrap();
                    let out = body.sever(id);
                    assert_eq!(out.first().map(|p| p.id), Some(id), "{ctx}: severed part first");
                    assert!(body.part(id).is_none(), "{ctx}");
                    loose.extend(out);
                    severs += 1;
                }
                1 => {
                    // Attach a loose part into a random empty slot of its
                    // kind; the wrong kind is always refused.
                    let Some((holder, slot)) = pick(&mut rng, &empty_slots(&body)) else { continue };
                    let kind = body.slot_kind(holder, slot).expect("empty slot has a kind");
                    let wrong: Vec<usize> = (0..loose.len()).filter(|&i| loose[i].category() != kind).collect();
                    if let Some(i) = pick(&mut rng, &wrong) {
                        let before = snapshot(&body);
                        assert_eq!(body.attach(holder, slot, loose[i].clone()), Err(kind.only_takes()), "{ctx}");
                        assert_eq!(snapshot(&body), before, "{ctx}: refused attach changed the body");
                    }
                    let right: Vec<usize> = (0..loose.len()).filter(|&i| loose[i].category() == kind).collect();
                    let Some(i) = pick(&mut rng, &right) else { continue };
                    let part = loose.swap_remove(i);
                    let pid = part.id;
                    body.attach(holder, slot, part).unwrap_or_else(|e| panic!("{ctx}: attach failed: {e}"));
                    assert_eq!(body.holder_of(pid), Some((holder, slot)), "{ctx}");
                    attaches += 1;
                }
                2 => {
                    // Swap a body part for a loose one, skipping swaps that
                    // would drop the new part (known bug, tested above).
                    if loose.is_empty() {
                        continue;
                    }
                    let old = pick(&mut rng, &part_ids).unwrap();
                    let i = rng.index(loose.len());
                    let new = loose[i].clone();
                    let nid = new.id;
                    let mut trial = body.clone();
                    match trial.swap(old, new) {
                        Ok(out) => {
                            if trial.part(nid).is_none() {
                                skipped_swaps += 1;
                                continue;
                            }
                            assert_eq!(out.first().map(|p| p.id), Some(old), "{ctx}: old part first");
                            assert!(out.iter().all(|p| p.id != nid), "{ctx}");
                            loose.swap_remove(i);
                            loose.extend(out);
                            body = trial;
                            swaps += 1;
                        }
                        Err(_) => {
                            assert_eq!(snapshot(&trial), snapshot(&body), "{ctx}: refused swap changed the body");
                        }
                    }
                }
                _ => {
                    // Flip a random limb.
                    let limbs: Vec<PartId> =
                        body.parts.iter().filter(|p| p.category() == Category::Limb).map(|p| p.id).collect();
                    let Some(l) = pick(&mut rng, &limbs) else { continue };
                    let p = body.part_mut(l).unwrap();
                    p.pos = p.pos.flipped();
                    flips += 1;
                }
            }
            check_invariants(&body, &loose, &ctx);
            assert_eq!(body.parts.len() + loose.len(), total, "{ctx}: parts lost or duplicated");
            // Derived stats never panic and stay sane.
            if body.is_alive() {
                let size = 1.0 - body::SIZE_SPEED_STEP * (body.size_class() - 3) as f32;
                assert!(body.speed() >= (body::CRAWL_SPEED * size).round() as i32, "{ctx}");
                assert!(body.vision() > 0, "{ctx}");
                assert!(body.size_class() >= 1, "{ctx}");
                let _ = body.attacks();
                let _ = body.evasion();
            }
        }
        assert!(
            severs > 20 && attaches > 20 && swaps > 20 && flips > 20,
            "seed {seed}: too few ops: {severs} {attaches} {swaps} {flips}"
        );
        let _ = (skipped_swaps, deaths);
    }
}

// ---- Game level ----

fn loose_claw(g: &mut Game) -> Part {
    let mut c = crab(g.ids());
    c.sever(find(&c, &CRAB_CLAW)).remove(0)
}

#[test]
fn graft_into_occupied_slot_replaces_for_five_turns() {
    let mut g = human_game(5);
    let claw = loose_claw(&mut g);
    let cid = claw.id;
    g.inventory.push(claw);
    let hand = find(&g.player().body, &HUMAN_HAND);
    let (arm, slot) = g.player().body.holder_of(hand).unwrap();
    assert!(g.player_act(Action::Graft { holder: arm, slot, source: Source::Inventory(0) }));
    assert_eq!(g.player_turns, 5);
    assert_eq!(g.player().body.holder_of(cid), Some((arm, slot)));
    assert!(g.player().body.part(hand).is_none());
    // The other hand still grasps, so the old one is carried.
    assert!(g.inventory.iter().any(|p| p.id == hand));
    check_invariants(&g.player().body, &g.inventory, "after graft-swap");
}

#[test]
fn refused_replace_returns_part_to_inventory_position() {
    let mut g = human_game(5);
    let head = find(&g.player().body, &HUMAN_HEAD);
    let (torso, slot) = g.player().body.holder_of(head).unwrap();
    let a = Part::new(g.ids().next(), &HUMAN_HAND, LimbPos::Lower);
    let leg = Part::new(g.ids().next(), &HOUND_LEG, LimbPos::Lower);
    let c = Part::new(g.ids().next(), &HUMAN_HAND, LimbPos::Lower);
    let order = [a.id, leg.id, c.id];
    g.inventory.extend([a, leg, c]);
    let before = snapshot(&g.player().body);
    let energy = g.player().energy;

    assert!(!g.player_act(Action::Replace { part: head, source: Source::Inventory(1) }));
    assert_eq!(g.inventory.iter().map(|p| p.id).collect::<Vec<_>>(), order);
    assert_eq!(snapshot(&g.player().body), before);
    assert_eq!(g.player_turns, 0);
    assert_eq!(g.player().energy, energy);
    assert!(g.log.last().unwrap().starts_with("You can't"));

    // The same refusal reached through Graft on the head's slot.
    assert!(!g.player_act(Action::Graft { holder: torso, slot, source: Source::Inventory(1) }));
    assert_eq!(g.inventory.iter().map(|p| p.id).collect::<Vec<_>>(), order);
    assert_eq!(snapshot(&g.player().body), before);
    assert_eq!(g.player_turns, 0);
}

#[test]
fn refused_replace_returns_part_to_floor() {
    let mut g = human_game(5);
    let head = find(&g.player().body, &HUMAN_HEAD);
    let (torso, slot) = g.player().body.holder_of(head).unwrap();
    let leg = Part::new(g.ids().next(), &HOUND_LEG, LimbPos::Lower);
    let lid = leg.id;
    let pos = g.player().pos;
    g.floor.push((pos, leg));
    let before = snapshot(&g.player().body);
    assert!(!g.player_act(Action::Graft { holder: torso, slot, source: Source::Floor(0) }));
    assert_eq!(g.items_at(pos).iter().map(|p| p.id).collect::<Vec<_>>(), vec![lid]);
    assert_eq!(g.floor.len(), 1);
    assert_eq!(snapshot(&g.player().body), before);
    assert_eq!(g.player_turns, 0);
}

#[test]
fn replace_of_the_root_via_action() {
    let mut g = human_game(5);
    let torso = find(&g.player().body, &HUMAN_TORSO);
    let ape = Part::new(g.ids().next(), &APE_TORSO, LimbPos::Lower);
    let aid = ape.id;
    g.inventory.push(ape);
    assert!(g.player_act(Action::Replace { part: torso, source: Source::Inventory(0) }));
    assert_eq!(g.player_turns, 5);
    assert_eq!(roots(&g.player().body), vec![aid]);
    assert!(g.inventory.iter().any(|p| p.id == torso));
    check_invariants(&g.player().body, &g.inventory, "after root replace");
}

#[test]
fn pickup_stops_at_inventory_size() {
    let mut g = human_game(3);
    let pos = g.player().pos;
    // A human with two hands carries 8 (items pass 1).
    const INVENTORY_SIZE: usize = 8;
    assert_eq!(g.capacity(), INVENTORY_SIZE);
    for _ in 0..INVENTORY_SIZE - 1 {
        let p = Part::new(g.ids().next(), &HUMAN_HAND, LimbPos::Lower);
        g.inventory.push(p);
    }
    for _ in 0..3 {
        let p = Part::new(g.ids().next(), &HOUND_LEG, LimbPos::Lower);
        g.floor.push((pos, p));
    }
    assert!(g.player_act(Action::PickUp));
    assert_eq!(g.inventory.len(), INVENTORY_SIZE);
    assert_eq!(g.items_at(pos).len(), 2);
    assert_eq!(g.player_turns, 1);
    // Full: refused and free.
    assert!(!g.player_act(Action::PickUp));
    assert_eq!(g.inventory.len(), INVENTORY_SIZE);
    assert_eq!(g.items_at(pos).len(), 2);
    assert_eq!(g.player_turns, 1);
    assert_eq!(g.log.last().unwrap(), "Your inventory is full.");
}

#[test]
fn pickup_only_takes_from_own_tile() {
    let mut g = human_game(3);
    let pos = g.player().pos;
    let elsewhere = (pos.0 + 1, pos.1);
    let far = Part::new(g.ids().next(), &HOUND_LEG, LimbPos::Lower);
    g.floor.push((elsewhere, far));
    assert!(!g.player_act(Action::PickUp), "nothing on own tile");
    let near = Part::new(g.ids().next(), &HOUND_LEG, LimbPos::Lower);
    let nid = near.id;
    g.floor.push((pos, near));
    assert!(g.player_act(Action::PickUp));
    assert_eq!(g.inventory.iter().map(|p| p.id).collect::<Vec<_>>(), vec![nid]);
    assert_eq!(g.items_at(elsewhere).len(), 1);
}

#[test]
fn floor_source_only_indexes_players_tile() {
    let mut g = human_game(5);
    let pos = g.player().pos;
    let elsewhere = (pos.0 + 1, pos.1);
    // Floor order: other tile, own tile, other tile.
    let far1 = Part::new(g.ids().next(), &HUMAN_HAND, LimbPos::Lower);
    let mine = Part::new(g.ids().next(), &body::HUMAN_FOOT, LimbPos::Lower);
    let far2 = Part::new(g.ids().next(), &HUMAN_HAND, LimbPos::Lower);
    let mid = mine.id;
    g.floor.push((elsewhere, far1));
    g.floor.push((pos, mine));
    g.floor.push((elsewhere, far2));

    // Free a slot: sever a hand off an arm.
    let hand = find(&g.player().body, &HUMAN_HAND);
    let (arm, slot) = g.player().body.holder_of(hand).unwrap();
    g.actors[0].body.sever(hand);

    // Index 1 does not exist on the player's tile even though the floor has 3.
    assert!(!g.player_act(Action::Graft { holder: arm, slot, source: Source::Floor(1) }));
    assert_eq!(g.log.last().unwrap(), "That isn't here.");
    assert_eq!(g.floor.len(), 3);
    assert_eq!(g.player_turns, 0);

    // Index 0 is the one on the player's tile, not the first in the list.
    assert!(g.player_act(Action::Graft { holder: arm, slot, source: Source::Floor(0) }));
    assert_eq!(g.player().body.holder_of(mid), Some((arm, slot)));
    assert_eq!(g.items_at(elsewhere).len(), 2);
    assert_eq!(g.player_turns, 1);
}

#[test]
fn set_limb_pos_on_non_limb_is_refused() {
    let mut g = human_game(2);
    for def in [&HUMAN_HEAD, &HUMAN_TORSO, &HUMAN_HAND] {
        let id = find(&g.player().body, def);
        let before = g.player().body.part(id).unwrap().pos;
        assert!(!g.player_act(Action::SetLimbPos { part: id, pos: before.flipped() }));
        assert_eq!(g.player().body.part(id).unwrap().pos, before);
        assert_eq!(g.log.last().unwrap(), "Only limbs have upper and lower positions.");
    }
    assert!(!g.player_act(Action::SetLimbPos { part: 9999, pos: LimbPos::Upper }));
    assert_eq!(g.player_turns, 0);
}

#[test]
fn attacking_non_adjacent_enemy_is_refused() {
    let mut g = human_game(4);
    let id = g.place_only_enemy(Species::Hound, (5, 4));
    let energy = g.player().energy;
    assert!(!g.player_act(Action::Attack { target: id, attack: 0, aim: None }));
    assert_eq!(g.log.last().unwrap(), "That is out of reach.");
    assert_eq!(g.player_turns, 0);
    assert_eq!(g.player().energy, energy);
    // A target that does not exist at all.
    assert!(!g.player_act(Action::Attack { target: 999, attack: 0, aim: None }));
    // Adjacent but with a bad attack index or a part that isn't there.
    g.actors[1].pos = (4, 4);
    assert!(!g.player_act(Action::Attack { target: id, attack: 999, aim: None }));
    assert!(!g.player_act(Action::Attack { target: id, attack: 0, aim: Some(9999) }));
    assert_eq!(g.player_turns, 0);
}

#[test]
fn enemy_gets_several_turns_during_a_swap() {
    let mut g = human_game(8);
    g.place_only_enemy(Species::Hound, (4, 4));
    // Keep the player alive through the beating.
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = 1000;
    }
    let claw = loose_claw(&mut g);
    g.inventory.push(claw);
    let hand = find(&g.player().body, &HUMAN_HAND);
    let log_before = g.log.len();
    assert!(g.player_act(Action::Replace { part: hand, source: Source::Inventory(0) }));
    assert_eq!(g.player_turns, 5);
    assert_eq!(g.state, RunState::Playing);
    let hound_lines = g.log[log_before..].iter().filter(|m| m.starts_with("The hound")).count();
    assert!(hound_lines >= 5, "hound acted only {hound_lines} times during a 5-turn swap");

    // A single wait gives it far fewer.
    let log_before = g.log.len();
    assert!(g.player_act(Action::Wait));
    let one_turn = g.log[log_before..].iter().filter(|m| m.starts_with("The hound")).count();
    assert!(one_turn < hound_lines);
}

#[test]
fn only_the_player_remembers_its_slot_layout() {
    for seed in 0..20 {
        let g = Game::arena(seed);
        assert!(g.player().body.memory.is_some(), "seed {seed}");
        assert!(g.actors[1..].iter().all(|a| a.body.memory.is_none()), "seed {seed}");
    }
}

/// Plays random actions (fights, grafts, swaps, bought slots) over many
/// seeds and checks that every part on the floor or carried keeps only its
/// natural slots, and torsos and heads only their natural extra slots
/// (playtest of PR 7; extras rule, Chig 2026-12-11).
#[test]
fn slow_fuzz_dropped_parts_keep_only_natural_slots() {
    use crate::game::Source;
    for seed in 0..300u64 {
        let mut g = Game::arena(seed);
        let mut r = Rng::new(seed ^ 0xabc);
        for step in 0..1500 {
            if g.state != RunState::Playing {
                break;
            }
            g.mulch += 50;
            let body = &g.player().body;
            let ids: Vec<PartId> = body.parts.iter().map(|p| p.id).collect();
            let a = match r.range(0, 9) {
                0 => Action::PickUp,
                1 if !g.inventory.is_empty() => {
                    let pid = ids[r.index(ids.len())];
                    let n = body.part(pid).unwrap().slots.len();
                    if n == 0 {
                        Action::Wait
                    } else {
                        Action::Graft {
                            holder: pid,
                            slot: r.range(0, n as i32 - 1) as usize,
                            source: Source::Inventory(0),
                        }
                    }
                }
                2 => Action::GrowSlot { part: ids[r.index(ids.len())], kind: Category::Limb },
                3 if !g.items_at(g.player().pos).is_empty() => {
                    let pid = ids[r.index(ids.len())];
                    Action::Replace { part: pid, source: Source::Floor(0) }
                }
                _ => {
                    // walk toward nearest enemy
                    let p = g.player().pos;
                    let t =
                        g.actors.iter().skip(1).map(|a| a.pos).min_by_key(|q| (q.0 - p.0).abs().max((q.1 - p.1).abs()));
                    match t {
                        Some(q) => Action::Move((q.0 - p.0).signum(), (q.1 - p.1).signum()),
                        None => Action::Wait,
                    }
                }
            };
            g.player_act(a);
            for (_, p) in &g.floor {
                let bad =
                    p.slot_origins.iter().any(|o| *o != SlotOrigin::Own) || p.slot_kinds != p.def.travelling_slots();
                assert!(
                    !bad,
                    "seed {seed} step {step}: floor {} slots {:?} {:?}",
                    p.name(),
                    p.slot_kinds,
                    p.slot_origins
                );
            }
            for p in &g.inventory {
                let bad =
                    p.slot_origins.iter().any(|o| *o != SlotOrigin::Own) || p.slot_kinds != p.def.travelling_slots();
                assert!(
                    !bad,
                    "seed {seed} step {step}: inv {} slots {:?} {:?}",
                    p.name(),
                    p.slot_kinds,
                    p.slot_origins
                );
            }
        }
    }
}
