//! Regrown-head slots are not permanent (Chig 2026-12-15 22:38): the head
//! slot a torso with regrowth stumps grows for a regrown head on the
//! player belongs to that head (`SlotOrigin::Regrown`). It goes when the
//! head comes off for any reason and is never part of the layout memory.
#![allow(unused_imports, dead_code)]

use crate::body::{self, Body, Category, Part, PartId, SlotOrigin, Step};
use crate::creatures::serpents_d2::{HYDRA_HEAD, REGROWTH_STUMPS};
use crate::game::{Action, Cut, Game, Source, Species, PLAYER_ID};

/// A human player with regrowth stumps and one hydra head, both on the
/// torso in slots of the starting layout. Returns the game, the torso and
/// the hydra head. `bought_head_slots` empty head slots are bought on the
/// torso first.
fn hydra_player(bought_head_slots: usize) -> (Game, PartId, PartId) {
    let mut g = Game::arena(1);
    let mut b = body::human(g.ids());
    let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let stumps = Part::grown(g.ids().next(), &REGROWTH_STUMPS);
    b.add(stumps, Some(torso));
    let hydra = Part::grown(g.ids().next(), &HYDRA_HEAD);
    let hydra = b.add(hydra, Some(torso));
    b.remember_slots();
    for _ in 0..bought_head_slots {
        b.grow_slot(torso, Category::Head).unwrap();
    }
    g.set_player_body(b);
    g.actors.truncate(1);
    g.enemy_gear_chance = 0;
    (g, torso, hydra)
}

fn wait(g: &mut Game, turns: usize) {
    for _ in 0..turns {
        g.player_act(Action::Wait);
    }
}

/// (slot index, head in it) of every regrown slot on the torso.
fn regrown_slots(g: &Game, torso: PartId) -> Vec<(usize, PartId)> {
    let t = g.player().body.part(torso).unwrap();
    (0..t.slots.len())
        .filter(|&i| t.slot_origins[i] == SlotOrigin::Regrown)
        .map(|i| (i, t.slots[i].expect("a regrown slot is never empty")))
        .collect()
}

fn head_slots(g: &Game, torso: PartId) -> usize {
    let t = g.player().body.part(torso).unwrap();
    t.slot_kinds.iter().filter(|k| **k == Category::Head).count()
}

fn heads(g: &Game) -> usize {
    g.player().body.heads_d2().len()
}

/// The layout memory, in a form that can be compared.
fn memory(b: &Body) -> Vec<String> {
    let mut out: Vec<String> = b
        .memory
        .as_ref()
        .unwrap()
        .iter()
        .flat_map(|(pos, v)| v.iter().map(move |r| format!("{pos:?} {r:?}")))
        .collect();
    out.sort();
    out
}

/// Nothing regrown is in the memory: no remembered regrown slot, and
/// nothing remembered at a position reached through one that is gone.
/// Every regrown slot on the body holds a living part of the body.
fn check(g: &Game) {
    let b = &g.player().body;
    let positions = b.positions();
    for (pos, slots) in b.memory.as_ref().unwrap() {
        for r in slots {
            assert!(!matches!(r.step, Step::Down(SlotOrigin::Regrown, _)), "a regrown slot is remembered at {pos:?}");
        }
        if let Some(k) = pos.iter().rposition(|s| matches!(s, Step::Down(SlotOrigin::Regrown, _))) {
            assert!(positions.values().any(|p| p[..] == pos[..=k]), "stale memory at {pos:?}");
        }
    }
    for p in &b.parts {
        for i in 0..p.slots.len() {
            if p.slot_origins[i] == SlotOrigin::Regrown {
                assert!(p.slots[i].is_some_and(|c| b.part(c).is_some()), "{} has an empty regrown slot", p.name());
                assert!(!b.slot_bought(p.id, i));
            }
        }
    }
}

/// The player after the first regrowth: the severed hydra head came back
/// as two, one in the start slot it left and one in a slot the torso grew
/// for it. Returns that slot's head too.
fn regrown_player(bought_head_slots: usize) -> (Game, PartId, PartId) {
    let (mut g, torso, hydra) = hydra_player(bought_head_slots);
    g.test_cut(PLAYER_ID, hydra, "test", Cut::Sever);
    wait(&mut g, 8);
    assert_eq!(heads(&g), 3, "{:?}", g.log);
    let regrown = regrown_slots(&g, torso);
    assert_eq!(regrown.len(), 1 - bought_head_slots.min(1), "{:?}", g.player().body.part(torso).unwrap().slot_origins);
    let head = regrown.first().map_or(hydra, |r| r.1);
    check(&g);
    (g, torso, head)
}

#[test]
fn the_slot_grown_for_a_regrown_head_is_not_in_the_layout() {
    let (mut g, torso, _) = hydra_player(0);
    let before = memory(&g.player().body);
    let slots = head_slots(&g, torso);
    let cost = g.player().body.slot_cost(torso, Category::Limb);
    let (g2, torso2, head) = regrown_player(0);
    assert_eq!(torso, torso2);
    g = g2;
    assert_eq!(head_slots(&g, torso), slots + 1);
    assert_eq!(memory(&g.player().body), before, "the regrown slot joined the layout memory");
    // Not a bought slot: the next slot costs the same.
    assert_eq!(g.player().body.slot_cost(torso, Category::Limb), cost);
    assert_eq!(g.player().body.part(torso).unwrap().bought_slots, 0);
    // The regrown head brought only its own slots.
    assert_eq!(g.player().body.part(head).unwrap().slot_kinds, HYDRA_HEAD.travelling_slots());
}

#[test]
fn the_regrown_slot_goes_when_its_head_is_cut_off_or_destroyed() {
    for how in [Cut::Sever, Cut::Destroy] {
        let (mut g, torso, head) = regrown_player(0);
        let before = memory(&g.player().body);
        let slots = head_slots(&g, torso);
        g.test_cut(PLAYER_ID, head, "test", how);
        assert!(g.player().body.part(head).is_none());
        assert!(regrown_slots(&g, torso).is_empty(), "{how:?}");
        assert_eq!(head_slots(&g, torso), slots - 1, "{how:?}");
        // Nothing is left to graft another head into.
        assert_eq!(g.player().body.part(torso).unwrap().free_slot(Category::Head), None, "{how:?}");
        assert_eq!(memory(&g.player().body), before, "{how:?}");
        check(&g);
        // Any later sync brings nothing back.
        g.mulch = 10_000;
        assert!(g.player_act(Action::GrowSlot { part: torso, kind: Category::Limb }));
        assert!(regrown_slots(&g, torso).is_empty());
        assert_eq!(head_slots(&g, torso), slots - 1, "{how:?}");
        check(&g);
    }
}

/// The only way the player takes an attached part off is swapping another
/// in (`Action::Replace`). The regrown slot goes with the old head, so
/// with no other free head slot the new part is not grafted: both come
/// back loose.
#[test]
fn swapping_a_regrown_head_out_takes_its_slot_too() {
    let (mut g, torso, head) = regrown_player(0);
    let before = memory(&g.player().body);
    let slots = head_slots(&g, torso);
    let new = Part::grown(g.ids().next(), &body::HUMAN_HEAD);
    let new_id = new.id;
    g.inventory.push(new);
    let at = g.inventory.len() - 1;
    assert!(g.player_act(Action::Replace { part: head, source: Source::Inventory(at) }), "{:?}", g.log);
    let b = &g.player().body;
    assert!(b.part(head).is_none() && b.part(new_id).is_none());
    assert!(regrown_slots(&g, torso).is_empty());
    assert_eq!(head_slots(&g, torso), slots - 1);
    assert_eq!(heads(&g), 2);
    assert_eq!(memory(&g.player().body), before);
    let loose: Vec<PartId> = g.inventory.iter().chain(g.floor.iter().map(|(_, p)| p)).map(|p| p.id).collect();
    assert!(loose.contains(&head) && loose.contains(&new_id), "both parts are loose now");
    assert!(g.log.iter().any(|l| l.contains("Its slot withers away")), "{:?}", g.log);
    check(&g);
}

/// With another head slot free on the torso, the swapped-in part goes
/// there, and the regrown slot still goes.
#[test]
fn a_part_swapped_in_for_a_regrown_head_takes_a_free_head_slot() {
    let (mut g, torso, head) = regrown_player(0);
    let slots = head_slots(&g, torso);
    g.mulch = 10_000;
    assert!(g.player_act(Action::GrowSlot { part: torso, kind: Category::Head }));
    let new = Part::grown(g.ids().next(), &body::HUMAN_HEAD);
    let new_id = new.id;
    g.inventory.push(new);
    let at = g.inventory.len() - 1;
    assert!(g.player_act(Action::Replace { part: head, source: Source::Inventory(at) }), "{:?}", g.log);
    let b = &g.player().body;
    assert!(b.part(head).is_none());
    let (holder, slot) = b.holder_of(new_id).expect("the new head is grafted");
    assert_eq!(holder, torso);
    assert_eq!(b.part(torso).unwrap().slot_origins[slot], SlotOrigin::Layout);
    assert!(b.slot_bought(torso, slot));
    assert!(regrown_slots(&g, torso).is_empty());
    assert_eq!(head_slots(&g, torso), slots, "one bought, one gone");
    check(&g);
}

/// A slot bought on the regrown head is remembered at its position while
/// the head is there, and forgotten with the regrown slot, so the next
/// head regrown there starts clean.
#[test]
fn what_was_remembered_under_a_regrown_head_goes_with_its_slot() {
    let (mut g, torso, head) = regrown_player(0);
    let before = memory(&g.player().body);
    g.mulch = 10_000;
    assert!(g.player_act(Action::GrowSlot { part: head, kind: Category::Appendage }));
    assert_eq!(memory(&g.player().body).len(), before.len() + 1);
    check(&g);
    g.test_cut(PLAYER_ID, head, "test", Cut::Sever);
    assert_eq!(memory(&g.player().body), before);
    wait(&mut g, 8);
    let again = regrown_slots(&g, torso);
    assert_eq!(again.len(), 2, "{:?}", g.log);
    for (_, h) in again {
        assert_eq!(g.player().body.part(h).unwrap().slot_kinds, HYDRA_HEAD.travelling_slots());
    }
    assert_eq!(memory(&g.player().body), before);
    check(&g);
}

#[test]
fn start_and_bought_head_slots_stay_when_a_regrown_head_leaves_them() {
    // One start slot (the severed hydra head's) and one bought slot: the
    // two regrown heads fill them, so the torso grows nothing.
    let (mut g, torso, _) = regrown_player(1);
    let before = memory(&g.player().body);
    let slots = head_slots(&g, torso);
    let t = g.player().body.part(torso).unwrap();
    let in_slots: Vec<(usize, PartId)> = (0..t.slots.len())
        .filter(|&i| t.slot_kinds[i] == Category::Head)
        .filter_map(|i| t.slots[i].map(|c| (i, c)))
        .filter(|(_, c)| std::ptr::eq(g.player().body.part(*c).unwrap().def, &HYDRA_HEAD))
        .collect();
    assert_eq!(in_slots.len(), 2);
    let bought: Vec<bool> = in_slots.iter().map(|(i, _)| g.player().body.slot_bought(torso, *i)).collect();
    assert_eq!(bought.iter().filter(|b| **b).count(), 1, "one head in the bought slot, one in the start slot");
    for (n, (i, head)) in in_slots.iter().enumerate() {
        let how = if n == 0 { Cut::Sever } else { Cut::Destroy };
        g.test_cut(PLAYER_ID, *head, "test", how);
        let t = g.player().body.part(torso).unwrap();
        assert_eq!(head_slots(&g, torso), slots, "the slot stays");
        assert_eq!(t.slots[*i], None);
        assert_eq!(t.slot_origins[*i], SlotOrigin::Layout);
        assert_eq!(g.player().body.slot_bought(torso, *i), bought[n]);
        assert_eq!(memory(&g.player().body), before);
        check(&g);
    }
    // And they can be refilled by grafting.
    let i = g.player().body.part(torso).unwrap().free_slot(Category::Head).unwrap();
    let spare = Part::grown(g.ids().next(), &body::HUMAN_HEAD);
    g.inventory.push(spare);
    let at = g.inventory.len() - 1;
    assert!(g.player_act(Action::Graft { holder: torso, slot: i, source: Source::Inventory(at) }), "{:?}", g.log);
}

#[test]
fn a_head_regrows_again_after_the_regrown_one_is_gone_and_its_slot_is_transient_again() {
    let (mut g, torso, head) = regrown_player(0);
    let before = memory(&g.player().body);
    let slots = head_slots(&g, torso);
    g.test_cut(PLAYER_ID, head, "test", Cut::Sever);
    assert_eq!(heads(&g), 2);
    assert_eq!(head_slots(&g, torso), slots - 1);
    wait(&mut g, 8);
    // Two for the one lost, each in a slot grown for it.
    assert_eq!(heads(&g), 4, "{:?}", g.log);
    let again = regrown_slots(&g, torso);
    assert_eq!(again.len(), 2);
    assert_eq!(head_slots(&g, torso), slots + 1);
    assert_eq!(memory(&g.player().body), before);
    check(&g);
    // Destroy both: both slots go, and four more heads are on the way.
    for (_, h) in again {
        g.test_cut(PLAYER_ID, h, "test", Cut::Destroy);
    }
    assert!(regrown_slots(&g, torso).is_empty());
    assert_eq!(head_slots(&g, torso), slots - 1);
    assert_eq!(memory(&g.player().body), before);
    wait(&mut g, 8);
    assert_eq!(heads(&g), 6, "{:?}", g.log);
    assert_eq!(regrown_slots(&g, torso).len(), 4);
    assert_eq!(memory(&g.player().body), before);
    check(&g);
}

/// An evolved regrown head is still that head: its slot stays, and still
/// goes when the head comes off.
#[test]
fn an_evolved_regrown_head_keeps_its_slot_until_it_comes_off() {
    let (mut g, torso, head) = regrown_player(0);
    let before = memory(&g.player().body);
    let loose = g.actors[0].body.upgrade(head, &body::HUMAN_HEAD).unwrap();
    assert!(loose.is_empty());
    assert_eq!(regrown_slots(&g, torso).iter().map(|r| r.1).collect::<Vec<_>>(), vec![head]);
    check(&g);
    g.test_cut(PLAYER_ID, head, "test", Cut::Sever);
    assert!(regrown_slots(&g, torso).is_empty());
    assert_eq!(memory(&g.player().body), before);
    check(&g);
}

/// Swapping the torso: the new torso has no regrown slots, so the regrown
/// head moves to a free head slot of the layout or falls off. Either way
/// no regrown slot is left empty and nothing regrown is remembered.
#[test]
fn swapping_the_torso_leaves_no_regrown_slot_behind() {
    let (mut g, torso, head) = regrown_player(0);
    let new = Part::grown(g.ids().next(), &body::HUMAN_TORSO);
    let new_id = new.id;
    let loose = g.actors[0].body.swap(torso, new).unwrap();
    assert!(loose.iter().any(|p| p.id == torso));
    assert!(loose.iter().all(|p| p.slot_origins.iter().all(|o| *o == SlotOrigin::Own)));
    assert!(regrown_slots(&g, new_id).is_empty());
    let b = &g.player().body;
    if let Some((h, i)) = b.holder_of(head) {
        assert_eq!(b.part(h).unwrap().slot_origins[i], SlotOrigin::Layout);
    }
    check(&g);
}

/// Creatures are unchanged: a hydra's regrown heads sit in ordinary slots,
/// and it keeps regrowing up to its cap of 9.
#[test]
fn a_hydra_enemy_still_regrows_heads_up_to_its_cap() {
    let mut g = Game::arena(2);
    let b = body::human(g.ids());
    g.set_player_body(b);
    g.actors.truncate(1);
    g.enemy_gear_chance = 0;
    g.actors[0].pos = (3, 4);
    let id = g.place_only_enemy(Species::Hydra, (9, 4));
    let hydra_heads = |g: &Game| g.actor(id).unwrap().body.heads_d2();
    assert_eq!(hydra_heads(&g).len(), 5);
    for round in 0..6 {
        let hs = hydra_heads(&g);
        let victim = hs.last().unwrap().0;
        g.test_cut(id, victim, "test", Cut::Destroy);
        assert_eq!(hydra_heads(&g).len(), hs.len() - 1);
        for _ in 0..8 {
            // The hydra bites all the while: keep the player standing.
            for p in g.actors[0].body.parts.iter_mut() {
                p.hp = 1_000_000;
            }
            wait(&mut g, 1);
        }
        let want = (hs.len() + 1).min(9);
        assert_eq!(hydra_heads(&g).len(), want, "round {round}: {:?}", g.log);
        let body = &g.actor(id).unwrap().body;
        assert!(body.parts.iter().all(|p| !p.slot_origins.contains(&SlotOrigin::Regrown)));
    }
    assert_eq!(hydra_heads(&g).len(), 9);
}
