//! What a graft room's operating table does (`game::graft_room`,
//! `body::table_surgery`). Where the rooms go is in `special_room_tests.rs`.

use crate::body::{
    Body, Category, Part, PartDef, PartId, SlotOrigin, APE_ARM, APE_HAND, APE_TORSO, CAT_WHISKERS, HUMAN_ARM,
    HUMAN_HAND, HUMAN_HEAD,
};
use crate::game::graft_room::OPERATION_COST;
use crate::game::special_rooms::{SpecialKind, SpecialRoom};
use crate::game::{Action, Game, Operation, Source, SWAP_COST, TURN};
use crate::map::{Room, Tile};
use crate::save;
use crate::test_util::{find, graft, human_game, logged, spawn, sturdy_player, torso};

/// A human who remembers their slots, alone on a table that works.
fn at_table(seed: u64) -> Game {
    let mut g = human_game(seed);
    g.actors.truncate(1);
    let me = g.player().pos;
    g.map.set(me.0, me.1, Tile::Table);
    g.rooms = vec![Room::rect(me.0 - 1, me.1 - 1, 3, 3)];
    g.special = vec![SpecialRoom { seen: true, table_ready: true, ..SpecialRoom::empty(0, SpecialKind::GraftRoom) }];
    g.actors[0].body.remember_slots();
    g.inventory.clear();
    g
}

fn carry(g: &mut Game, def: &'static PartDef) -> PartId {
    let p = Part::grown(g.ids().next(), def);
    let id = p.id;
    g.inventory.push(p);
    id
}

fn operate(g: &mut Game, operation: Operation) -> bool {
    g.player_act(Action::Operate(operation))
}

fn careful(part: PartId) -> Operation {
    Operation::CarefulGraft { part, source: Source::Inventory(0) }
}

fn accept(g: &mut Game, part: PartId, gain: f32) {
    g.actors[0].body.add_acceptance(part, gain);
}

/// The arm of the player whose hand slot has been emptied, and that slot.
fn bare_arm(g: &mut Game) -> (PartId, usize) {
    let body = &mut g.actors[0].body;
    let hand = find(body, &HUMAN_HAND);
    let at = body.holder_of(hand).unwrap();
    body.sever(hand);
    at
}

fn reshape(holder: PartId, slot: usize, kind: Category) -> Operation {
    Operation::Reshape { holder, slot, kind }
}

/// Checks that `operation` is refused and costs nothing: no turn, no part,
/// and the table still works.
fn assert_refused(g: &mut Game, operation: Operation, what: &str) {
    let shape = |g: &Game| {
        let ids: Vec<PartId> = g.player().body.parts.iter().map(|p| p.id).collect();
        (ids, g.inventory.iter().map(|p| p.id).collect::<Vec<_>>(), g.mulch, g.player_turns)
    };
    let before = shape(g);
    assert!(!operate(g, operation), "{what}");
    assert_eq!(shape(g), before, "{what}");
    assert!(g.table_here(), "{what}");
}

#[test]
fn a_careful_graft_carries_acceptance_its_slot_and_the_extra_in_it() {
    let mut g = at_table(1);
    let arm = find(&g.player().body, &HUMAN_ARM);
    accept(&mut g, arm, 0.6);
    let slot = g.player().body.part(arm).unwrap().free_slot(Category::Extra).expect("the acceptance slot");
    let whiskers = Part::grown(g.ids().next(), &CAT_WHISKERS);
    let extra = whiskers.id;
    g.actors[0].body.attach(arm, slot, whiskers).unwrap();
    let hand = g.player().body.children(arm)[0];
    let new = carry(&mut g, &APE_ARM);
    let plain = g.inventory[0].max_hp();
    assert!(operate(&mut g, careful(arm)), "{:?}", g.log);
    let body = &g.player().body;
    let p = body.part(new).expect("the ape arm is on");
    assert!((p.acceptance - 0.6).abs() < 1e-4 && p.accepted_slot);
    assert!(p.max_hp() > plain, "acceptance raises max HP");
    assert_eq!(p.hp, p.max_hp(), "and the part gains that HP");
    assert_eq!(p.slot_origins.iter().filter(|o| **o == SlotOrigin::Accepted).count(), 1);
    assert_eq!(body.parent(extra).map(|h| h.id), Some(new));
    assert_eq!(body.parent(hand).map(|h| h.id), Some(new));
    let old = g.inventory.iter().find(|p| p.id == arm).expect("the old arm comes off whole");
    assert!(old.acceptance == 0.0 && !old.accepted_slot);
    // It never gets a second acceptance slot.
    accept(&mut g, new, 0.4);
    let slots = &g.player().body.part(new).unwrap().slot_origins;
    assert_eq!(slots.iter().filter(|o| **o == SlotOrigin::Accepted).count(), 1);
}

#[test]
fn the_extra_in_the_acceptance_slot_goes_before_others_that_lose_theirs() {
    let mut g = at_table(1);
    let head = find(&g.player().body, &HUMAN_HEAD);
    // An extra in a slot no other head has, ahead of the accepted one.
    let homeless = graft(&mut g, 0, &CAT_WHISKERS, Some(head));
    accept(&mut g, head, 0.5);
    let slot = g.player().body.part(head).unwrap().free_slot(Category::Extra).unwrap();
    let kept = Part::grown(g.ids().next(), &CAT_WHISKERS);
    let kept_id = kept.id;
    g.actors[0].body.attach(head, slot, kept).unwrap();
    g.actors[0].body.memory = None;
    let new = carry(&mut g, &HUMAN_HEAD);
    assert!(operate(&mut g, careful(head)), "{:?}", g.log);
    let body = &g.player().body;
    assert_eq!(body.parent(kept_id).map(|h| h.id), Some(new));
    assert!(body.part(homeless).is_none(), "there was only the one slot");
}

#[test]
fn an_evolved_parts_empty_meter_still_hands_on_its_slot() {
    let mut g = at_table(1);
    let arm = find(&g.player().body, &HUMAN_ARM);
    accept(&mut g, arm, 0.5);
    g.actors[0].body.part_mut(arm).unwrap().acceptance = 0.0;
    let new = carry(&mut g, &APE_ARM);
    assert!(operate(&mut g, careful(arm)));
    let p = g.player().body.part(new).unwrap();
    assert!(p.acceptance == 0.0 && p.accepted_slot && p.free_slot(Category::Extra).is_some());
}

#[test]
fn an_appendage_keeps_its_acceptance_and_has_no_slot_to_hand_on() {
    let mut g = at_table(1);
    let hand = find(&g.player().body, &HUMAN_HAND);
    accept(&mut g, hand, 1.0);
    let new = carry(&mut g, &APE_HAND);
    assert!(operate(&mut g, careful(hand)));
    let p = g.player().body.part(new).unwrap();
    assert_eq!((p.acceptance, p.accepted_slot, p.slots.len()), (1.0, false, 0));
}

#[test]
fn a_refused_careful_graft_leaves_the_table_and_the_part() {
    let mut g = at_table(1);
    let arm = find(&g.player().body, &HUMAN_ARM);
    carry(&mut g, &APE_ARM);
    assert_refused(&mut g, careful(arm), "nothing to carry over");
    let torso = torso(&g, 0);
    accept(&mut g, torso, 0.5);
    assert_refused(&mut g, careful(torso), "an arm for a torso");
    let extra = graft(&mut g, 0, &CAT_WHISKERS, Some(torso));
    g.inventory.clear();
    carry(&mut g, &CAT_WHISKERS);
    assert_refused(&mut g, careful(extra), "an extra");
    assert_refused(&mut g, Operation::CarefulGraft { part: arm, source: Source::Inventory(5) }, "nothing there");
    // A regrown head takes its slot with it.
    let second = Part::new(g.ids().next(), &HUMAN_HEAD, crate::body::LimbPos::Upper);
    let second = g.actors[0].body.add_regrown(second, torso);
    accept(&mut g, second, 0.5);
    g.inventory.clear();
    carry(&mut g, &HUMAN_HEAD);
    assert_eq!(g.player().body.parent(second).map(|p| p.id), Some(torso));
    assert_refused(&mut g, careful(second), "a regrown head");
}

#[test]
fn a_guided_evolve_gives_the_chosen_part_at_the_normal_price() {
    // The last option: a normal evolve that ignored the choice would have
    // to roll it.
    for seed in 0..4 {
        let mut g = at_table(seed);
        let (part, options) = g
            .player()
            .body
            .parts
            .iter()
            .map(|p| (p.id, p.def.upgrade_options()))
            .find(|(_, o)| o.len() > 1)
            .expect("a human part with a choice");
        accept(&mut g, part, 0.2);
        let cost = g.player().body.part(part).unwrap().upgrade_price().unwrap();
        let into = options[options.len() - 1];
        g.mulch = cost - 1;
        assert_refused(&mut g, Operation::GuidedEvolve { part, into: into.name }, "too little mulch");
        g.mulch = cost + 3;
        assert_refused(&mut g, Operation::GuidedEvolve { part, into: "rat head" }, "not one of its options");
        assert!(operate(&mut g, Operation::GuidedEvolve { part, into: into.name }));
        let p = g.player().body.part(part).unwrap();
        assert_eq!((p.name(), p.acceptance, g.mulch), (into.name, 0.0, 3));
    }
}

#[test]
fn a_guided_evolve_needs_the_normal_acceptance() {
    let mut g = at_table(1);
    let arm = find(&g.player().body, &HUMAN_ARM);
    g.mulch = 10_000;
    let into = HUMAN_ARM.upgrade_options()[0].name;
    accept(&mut g, arm, 0.09);
    assert_refused(&mut g, Operation::GuidedEvolve { part: arm, into }, "9%");
    accept(&mut g, arm, 0.01);
    assert!(operate(&mut g, Operation::GuidedEvolve { part: arm, into }));
}

#[test]
fn a_reshaped_slot_keeps_its_type_when_its_part_is_replaced() {
    let mut g = at_table(1);
    let torso = torso(&g, 0);
    let body = &mut g.actors[0].body;
    body.grow_slot(torso, Category::Appendage).unwrap();
    let slot = body.part(torso).unwrap().slots.len() - 1;
    let price = body.slot_cost(torso, Category::Limb);
    assert!(operate(&mut g, reshape(torso, slot, Category::Head)));
    let body = &mut g.actors[0].body;
    assert_eq!(body.slot_kind(torso, slot), Some(Category::Head));
    assert!(body.slot_bought(torso, slot));
    assert_eq!(body.slot_cost(torso, Category::Limb), price, "the next slot costs what it did");
    // Another torso in its place has the slot as it is now.
    let new = Part::grown(g.ids().next(), g.player().body.part(torso).unwrap().def);
    let id = new.id;
    g.actors[0].body.swap(torso, new).unwrap();
    let p = g.player().body.part(id).unwrap();
    let count = |k| p.slot_kinds.iter().filter(|x| **x == k).count();
    assert_eq!((count(Category::Head), count(Category::Appendage)), (2, 0), "{:?}", p.slot_kinds);
}

#[test]
fn a_limbs_own_slot_becomes_the_bodys_and_the_next_limb_brings_its_own() {
    let mut g = at_table(1);
    let (arm, slot) = bare_arm(&mut g);
    assert!(operate(&mut g, reshape(arm, slot, Category::Limb)));
    let p = g.player().body.part(arm).unwrap();
    assert_eq!((p.slot_kinds[slot], p.slot_origins[slot]), (Category::Limb, SlotOrigin::Layout));
    let new = Part::grown(g.ids().next(), &APE_ARM);
    let id = new.id;
    let loose = g.actors[0].body.swap(arm, new).unwrap();
    assert!(loose[0].slots.is_empty(), "the old arm leaves the slot behind");
    let mut kinds = g.player().body.part(id).unwrap().slot_kinds.clone();
    kinds.sort_by_key(|k| *k == Category::Limb);
    assert_eq!(kinds, [Category::Appendage, Category::Limb]);
}

#[test]
fn a_reshaped_slot_forgets_what_grew_there() {
    let mut g = at_table(1);
    let arm = find(&g.player().body, &HUMAN_ARM);
    let body = &mut g.actors[0].body;
    let (torso, slot) = body.holder_of(arm).unwrap();
    body.grow_slot(arm, Category::Limb).unwrap();
    body.sever(arm);
    assert_eq!(body.remembered_beyond(torso, slot), 1);
    let kept: usize = (0..body.part(torso).unwrap().slots.len())
        .filter(|i| *i != slot)
        .map(|i| body.remembered_beyond(torso, i))
        .sum();
    assert!(operate(&mut g, reshape(torso, slot, Category::Appendage)));
    let hand = Part::grown(g.ids().next(), &HUMAN_HAND);
    let id = hand.id;
    let body = &mut g.actors[0].body;
    body.attach(torso, slot, hand).unwrap();
    assert!(body.part(id).unwrap().slots.is_empty(), "a hand gets no slot bought on an arm");
    let now: usize = (0..body.part(torso).unwrap().slots.len()).map(|i| body.remembered_beyond(torso, i)).sum();
    assert_eq!(now, kept, "the other slots remember what they did");
}

/// Reshaping an earlier slot of a head makes it the head's core, which moves
/// the place of everything the head held in the later one.
#[test]
fn the_torsos_memory_survives_a_new_core_slot_on_its_head() {
    let mut ids = crate::body::IdGen::default();
    // Only a head, which grew a hand slot and then one for a torso.
    let head = ids.next();
    let mut body = Body { parts: vec![Part::grown(head, &HUMAN_HEAD)], ..Body::default() };
    body.grow_slot(head, Category::Appendage).unwrap();
    body.grow_slot(head, Category::Structural).unwrap();
    let core = body.part(head).unwrap().free_slot(Category::Appendage).unwrap();
    let new = Part::grown(ids.next(), &APE_TORSO);
    let torso = new.id;
    body.attach(head, core + 1, new).unwrap();
    body.remember_slots();
    body.grow_slot(torso, Category::Head).unwrap();
    let layout = |b: &Body, id| {
        let p = b.part(id).unwrap();
        let mut kinds: Vec<&str> = (0..p.slots.len())
            .filter(|i| p.slot_origins[*i] == SlotOrigin::Layout)
            .map(|i| p.slot_kinds[i].name())
            .collect();
        kinds.sort();
        kinds
    };
    let want = layout(&body, torso);
    body.reshape_slot(head, core, Category::Structural).unwrap();
    assert_eq!(layout(&body, torso), want);
    let new = Part::grown(ids.next(), &APE_TORSO);
    let id = new.id;
    body.swap(torso, new).unwrap();
    assert_eq!(layout(&body, id), want, "a new torso gets every slot back");
    // And the new core slot starts with nothing.
    let other = Part::grown(ids.next(), &APE_TORSO);
    let other_id = other.id;
    body.attach(head, core, other).unwrap();
    assert!(layout(&body, other_id).is_empty());
}

#[test]
fn slots_that_are_filled_extra_or_that_type_already_are_refused() {
    let mut g = at_table(1);
    let arm = find(&g.player().body, &HUMAN_ARM);
    assert_refused(&mut g, reshape(arm, 0, Category::Limb), "a hand is in it");
    assert_refused(&mut g, reshape(arm, 9, Category::Limb), "no such slot");
    accept(&mut g, arm, 0.5);
    let extra = g.player().body.part(arm).unwrap().free_slot(Category::Extra).unwrap();
    assert_refused(&mut g, reshape(arm, extra, Category::Limb), "an extra slot");
    let (arm, slot) = bare_arm(&mut g);
    assert_refused(&mut g, reshape(arm, slot, Category::Extra), "into an extra slot");
    assert_refused(&mut g, reshape(arm, slot, Category::Appendage), "it is one");
}

#[test]
fn a_table_works_once_and_only_under_your_feet() {
    let mut g = at_table(1);
    let (arm, slot) = bare_arm(&mut g);
    let table = g.player().pos;
    g.actors[0].pos = (table.0 + 1, table.1);
    assert!(!operate(&mut g, reshape(arm, slot, Category::Limb)), "one step off it");
    assert!(logged(&g, "There is no operating table here."));
    g.actors[0].pos = table;
    assert!(operate(&mut g, reshape(arm, slot, Category::Limb)));
    assert_eq!(g.table_at(table), Some(false));
    assert!(!operate(&mut g, reshape(arm, slot, Category::Head)));
    assert_eq!(g.player().body.slot_kind(arm, slot), Some(Category::Limb));
    // Walking back onto it says so.
    let told = |g: &Game| g.log.iter().filter(|l| l.contains("The table is used up.")).count();
    let before = told(&g);
    assert!(g.player_act(Action::Move(1, 0)) && g.player_act(Action::Move(-1, 0)));
    assert_eq!(told(&g), before + 1);
}

#[test]
fn an_operation_takes_five_turns_and_creatures_act_in_them() {
    assert_eq!(OPERATION_COST, SWAP_COST);
    let mut g = at_table(1);
    let (arm, slot) = bare_arm(&mut g);
    sturdy_player(&mut g);
    let me = g.player().pos;
    let rat = spawn(&mut g, crate::game::Species::Rat, (me.0 + 4, me.1));
    let id = g.actors[rat].id;
    let turns = g.player_turns;
    assert!(operate(&mut g, reshape(arm, slot, Category::Limb)));
    assert_eq!(g.player_turns - turns, (OPERATION_COST / TURN) as u64);
    let rat = g.actors.iter().find(|a| a.id == id).expect("nobody hurt it");
    assert_eq!(crate::map::distance(rat.pos, me), 1, "it had the time to come");
}

#[test]
fn a_cursed_ring_stops_what_would_shake_it_off() {
    let mut g = at_table(1);
    let hand = find(&g.player().body, &HUMAN_HAND);
    accept(&mut g, hand, 0.5);
    let mut ring = crate::items::Gear::new(g.ids().next(), &crate::items::RING);
    ring.roll.cursed = true;
    g.actors[0].body.part_mut(hand).unwrap().ring = Some(ring);
    carry(&mut g, &APE_HAND);
    assert_refused(&mut g, careful(hand), "a cursed ring");
    assert!(logged(&g, "is cursed"));
}

#[test]
fn tables_survive_saving_used_or_not() {
    for ready in [true, false] {
        let mut g = at_table(1);
        g.special[0].table_ready = ready;
        let pos = g.player().pos;
        let back = save::decode(&save::encode(&g).unwrap()).unwrap();
        assert_eq!(back.table_at(pos), Some(ready));
    }
}

/// A room as 0.6.2 saved it, before there were tables.
#[test]
fn a_special_room_from_an_older_save_loads() {
    #[derive(serde::Serialize)]
    struct OldRoom {
        room: usize,
        kind: SpecialKind,
        seen: bool,
        prizes: Vec<()>,
        gift: Option<()>,
        dweller: Option<()>,
    }
    let old = OldRoom { room: 3, kind: SpecialKind::Vault, seen: true, prizes: vec![], gift: None, dweller: None };
    let bytes = rmp_serde::to_vec_named(&old).unwrap();
    let room: SpecialRoom = rmp_serde::from_slice(&bytes).unwrap();
    assert!(room.room == 3 && !room.table_ready);
}
