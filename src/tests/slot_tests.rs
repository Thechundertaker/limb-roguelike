//! Tests for slot ownership (own / layout / acceptance slots, evolve as a
//! graft in place, the acceptance slot at 50%) and the slot menu and
//! evolve cost (handoffs "body-slot-ownership" and "slot-menu-evolve-cost",
//! Chig 2026-12-15).

use crate::body::{
    self, crab, human, random_start, slot_base_cost, upgrade_cost_share, Body, Category, IdGen, LimbPos, Part, PartDef,
    PartId, SlotOrigin, ALL_PARTS, BUYABLE_SLOTS, CAT_WHISKERS, CRAB_CARAPACE, HUMAN_ARM, HUMAN_HAND, HUMAN_HEAD,
    HUMAN_LEG, HUMAN_TORSO, RAT_TAIL, RAT_TORSO, SLOT_COST_GROWTH,
};
use crate::game::{Action, Game, GROW_SLOT_COST};
use crate::mutate::{self, Role};
use crate::rng::Rng;
use crate::test_util::find;

// ---- Helpers ----

/// A part template by name, from the catalogue.
fn def(name: &str) -> &'static PartDef {
    ALL_PARTS.iter().copied().find(|d| d.name == name).unwrap_or_else(|| panic!("no part called {name}"))
}

/// A slot type multiset, as sorted names.
fn multiset(kinds: impl IntoIterator<Item = Category>) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = kinds.into_iter().map(|k| k.name()).collect();
    v.sort();
    v
}

/// The slot types of a part's slots of the given origins.
fn kinds_of(p: &Part, origins: &[SlotOrigin]) -> Vec<Category> {
    (0..p.slots.len()).filter(|&i| origins.contains(&p.slot_origins[i])).map(|i| p.slot_kinds[i]).collect()
}

/// Every slot of a part as (place, type, origin), order-free, for
/// comparing two parts' slot layouts.
fn signature(p: &Part) -> Vec<String> {
    let mut v: Vec<String> = (0..p.slots.len())
        .map(|i| format!("{:?} {:?} {:?}", p.slot_step(i), p.slot_kinds[i], p.slot_origins[i]))
        .collect();
    v.sort();
    v
}

/// A random start that remembers its layout, as the player's body does.
fn start(seed: u64) -> (Body, IdGen) {
    let mut ids = IdGen::default();
    let mut b = random_start(&mut ids, &mut Rng::new(seed));
    b.remember_slots();
    (b, ids)
}

fn remembering_human(ids: &mut IdGen) -> Body {
    let mut b = human(ids);
    b.remember_slots();
    b
}

fn accepted_slots(p: &Part) -> usize {
    p.slot_origins.iter().filter(|o| **o == SlotOrigin::Accepted).count()
}

/// Record events on `id` until it reaches `to` acceptance (or is full).
fn accept_to(b: &mut Body, id: PartId, to: f32) {
    for _ in 0..1000 {
        if b.part(id).unwrap().acceptance >= to {
            return;
        }
        b.record_event(id);
    }
    panic!("acceptance stuck at {}", b.part(id).unwrap().acceptance);
}

/// The arena with a player whose human body remembers its slot layout.
fn remembering_game(seed: u64) -> Game {
    let mut g = Game::arena(seed);
    let b = remembering_human(g.ids());
    g.set_player_body(b);
    g.actors.truncate(1);
    g.enemy_gear_chance = 0;
    g
}

// ---- Evolve = graft the new kind loose in place ----

#[test]
fn slow_evolving_a_torso_or_head_keeps_the_layout_and_swaps_own_slots() {
    let mut checked = 0;
    for seed in 0..25 {
        let (b, _) = start(seed);
        let cores: Vec<PartId> = b
            .parts
            .iter()
            .filter(|p| matches!(p.category(), Category::Head | Category::Structural))
            .map(|p| p.id)
            .collect();
        for id in cores {
            let before = b.part(id).unwrap().clone();
            let kept = kinds_of(&before, &[SlotOrigin::Layout, SlotOrigin::Accepted]);
            let children = b.children(id);
            // Every rung up the ladder, not just the next (fractional
            // element prices made the first rungs narrower).
            let mut tos = before.def.upgrade_options();
            let mut i = 0;
            while i < tos.len() {
                for o in tos[i].upgrade_options() {
                    if !tos.iter().any(|t| std::ptr::eq(*t, o)) {
                        tos.push(o);
                    }
                }
                i += 1;
            }
            for to in tos {
                let mut after = b.clone();
                let fell = after
                    .upgrade(id, to)
                    .unwrap_or_else(|e| panic!("seed {seed}: {} -> {}: {e}", before.name(), to.name));
                let p = after.part(id).unwrap();
                let want = multiset(kept.iter().copied().chain(to.travelling_slots()));
                assert_eq!(
                    multiset(p.slot_kinds.iter().copied()),
                    want,
                    "seed {seed}: {} -> {}",
                    before.name(),
                    to.name
                );
                // The own slots are exactly the new kind's.
                assert_eq!(kinds_of(p, &[SlotOrigin::Own]), to.travelling_slots(), "seed {seed}: {}", to.name);
                // Start parts hold nothing in own slots, so nothing falls
                // off and every child keeps its place.
                assert!(fell.is_empty(), "seed {seed}: {} -> {}", before.name(), to.name);
                // (Same holder and place; the slot index may shift as own
                // slots come first.)
                for c in &children {
                    let (h, i) = after.holder_of(*c).unwrap();
                    let (h0, i0) = b.holder_of(*c).unwrap();
                    assert_eq!(h, h0, "seed {seed}: {} -> {}", before.name(), to.name);
                    assert_eq!(p.slot_step(i), before.slot_step(i0), "seed {seed}: {} -> {}", before.name(), to.name);
                }
                checked += 1;
            }
        }
    }
    assert!(checked > 500, "only {checked} evolves checked");
}

#[test]
fn human_torso_evolved_into_crab_carapace_gets_only_its_extra_slot() {
    let mut seen = 0;
    for seed in 0..10 {
        let (mut b, _) = start(seed);
        let Some(torso) = b.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_TORSO)).map(|p| p.id) else { continue };
        let before = b.part(torso).unwrap().slot_kinds.clone();
        // (The carapace is no longer the torso's very next upgrade since
        // the audit gave armored parts their armour bonus; evolving into
        // it works the same from any rung.)
        assert!(b.upgrade(torso, &CRAB_CARAPACE).unwrap().is_empty());
        let p = b.part(torso).unwrap();
        // Not the carapace's head + 10 limb template on top of the layout:
        // the layout plus one extra slot.
        assert_eq!(p.slots.len(), before.len() + 1, "seed {seed}: {:?}", p.slot_kinds);
        assert_eq!(multiset(p.slot_kinds.iter().copied()), multiset(before.iter().copied().chain([Category::Extra])));
        assert_eq!(kinds_of(p, &[SlotOrigin::Own]), vec![Category::Extra]);
        seen += 1;
    }
    assert!(seen >= 3);
}

#[test]
fn human_head_evolved_into_centipede_head_gets_no_second_torso_slot() {
    // The giant tarantula head: the centipede head this test was written
    // for is no longer one of the human head's next upgrades, and since
    // element prices went unrounded the tarantula head isn't either;
    // evolving into it works the same from any rung.
    let centipede = def("giant tarantula head");
    assert_eq!(centipede.slots, &[Category::Structural]);
    for seed in 0..10 {
        let (mut b, _) = start(seed);
        let head = find(&b, &HUMAN_HEAD);
        let before = b.part(head).unwrap().slot_kinds.clone();
        let structural = |k: &[Category]| k.iter().filter(|k| **k == Category::Structural).count();
        assert!(b.upgrade(head, centipede).unwrap().is_empty());
        let p = b.part(head).unwrap();
        assert_eq!(structural(&p.slot_kinds), structural(&before), "seed {seed}: {:?}", p.slot_kinds);
        assert_eq!(multiset(p.slot_kinds.iter().copied()), multiset(before), "seed {seed}");
        assert!(std::ptr::eq(p.def, centipede));
    }
}

/// A human whose torso is a rat torso with a rat tail in its own extra
/// slot. Returns the body, the torso and the tail.
fn human_with_rat_torso(ids: &mut IdGen) -> (Body, PartId, PartId) {
    let mut b = remembering_human(ids);
    let torso = find(&b, &HUMAN_TORSO);
    let rat = Part::grown(ids.next(), &RAT_TORSO);
    let rat_id = rat.id;
    b.swap(torso, rat).unwrap();
    let slot = b.part(rat_id).unwrap().free_slot(Category::Extra).expect("the rat torso's tail slot");
    assert_eq!(b.part(rat_id).unwrap().slot_origins[slot], SlotOrigin::Own);
    let tail = Part::grown(ids.next(), &RAT_TAIL);
    let tail_id = tail.id;
    b.attach(rat_id, slot, tail).unwrap();
    (b, rat_id, tail_id)
}

#[test]
fn a_child_of_a_lost_own_slot_falls_off_with_no_free_slot() {
    let mut ids = IdGen::default();
    let (mut b, torso, tail) = human_with_rat_torso(&mut ids);
    assert!(HUMAN_TORSO.travelling_slots().is_empty());
    let parts = b.parts.len();
    let fell = b.upgrade(torso, &HUMAN_TORSO).unwrap();
    assert_eq!(fell.iter().map(|p| p.id).collect::<Vec<_>>(), vec![tail]);
    assert!(fell[0].slots.is_empty());
    assert!(b.part(tail).is_none());
    assert_eq!(b.parts.len(), parts - 1);
    assert!(b.part(torso).unwrap().slot_kinds.iter().all(|k| *k != Category::Extra));
}

#[test]
fn a_child_of_a_lost_own_slot_moves_to_a_free_extra_slot() {
    let mut ids = IdGen::default();
    let (mut b, torso, tail) = human_with_rat_torso(&mut ids);
    // Half accepted: the torso grows its (free) acceptance extra slot.
    accept_to(&mut b, torso, 0.5);
    let p = b.part(torso).unwrap();
    let accepted = p.slot_origins.iter().position(|o| *o == SlotOrigin::Accepted).unwrap();
    assert_eq!(p.slots[accepted], None);
    let fell = b.upgrade(torso, &HUMAN_TORSO).unwrap();
    assert!(fell.is_empty());
    let p = b.part(torso).unwrap();
    let (holder, slot) = b.holder_of(tail).unwrap();
    assert_eq!(holder, torso);
    assert_eq!(p.slot_origins[slot], SlotOrigin::Accepted);
    assert_eq!(p.slot_kinds[slot], Category::Extra);
}

#[test]
fn evolve_action_puts_a_fallen_child_in_the_pack_and_says_so() {
    // A head with one extra slot, one of whose upgrades has no extra
    // slot (it was the basilisk head and the stag beetle head until
    // creature batch 2 filled the catalogue; now the first such head in
    // the catalogue). An evolve picks among the upgrades at random, so
    // seeds are tried until it picks one that loses the slot.
    let (basilisk, stags) = crate::body::ALL_PARTS
        .iter()
        .copied()
        .filter(|d| d.category == Category::Head && d.travelling_slots() == vec![Category::Extra])
        .find_map(|d| {
            let opts = d.upgrade_options();
            opts.iter().any(|o| o.travelling_slots().is_empty()).then_some((d, opts))
        })
        .expect("a head with an upgrade that loses its extra slot");

    for seed in 1..200 {
        let mut g = remembering_game(seed);
        let mut b = g.player().body.clone();
        let head = find(&b, &HUMAN_HEAD);
        let new_head = Part::grown(g.ids().next(), basilisk);
        let new_id = new_head.id;
        b.swap(head, new_head).unwrap();
        let slot = b.part(new_id).unwrap().free_slot(Category::Extra).unwrap();
        let whiskers = Part::grown(g.ids().next(), &CAT_WHISKERS);
        let whiskers_id = whiskers.id;
        b.attach(new_id, slot, whiskers).unwrap();
        b.part_mut(new_id).unwrap().acceptance = 0.5;
        g.set_player_body(b);
        g.mulch = 10_000;
        let cost = g.player().body.part(new_id).unwrap().upgrade_price().unwrap();
        assert!(g.player_act(Action::UpgradePart { part: new_id }), "{:?}", g.log);
        assert_eq!(g.mulch, 10_000 - cost);
        let stag = g.player().body.part(new_id).unwrap().def;
        assert!(stags.iter().any(|o| std::ptr::eq(stag, *o)));
        if !stag.travelling_slots().is_empty() {
            continue;
        }
        assert!(g.player().body.part(whiskers_id).is_none());
        assert!(g.inventory.iter().any(|p| p.id == whiskers_id), "the whiskers go to the pack");
        let line = format!("Your {} falls off.", CAT_WHISKERS.name);
        assert!(g.log.contains(&line), "{:?}", g.log);
        return;
    }
    panic!("no seed evolved the {} into a head without an extra slot", basilisk.name);
}

#[test]
fn evolving_a_limb_keeps_the_hand_in_its_end_slot() {
    let mut ids = IdGen::default();
    let b = remembering_human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    let hand = b.children(arm)[0];
    let (_, hand_slot) = b.holder_of(hand).unwrap();
    assert_eq!(b.part(arm).unwrap().slot_origins[hand_slot], SlotOrigin::Own);
    let opts = HUMAN_ARM.upgrade_options();
    assert!(!opts.is_empty());
    for to in opts {
        let mut after = b.clone();
        let fell = after.upgrade(arm, to).unwrap();
        if to.travelling_slots().is_empty() {
            // A wing has no end slot: the hand falls off.
            assert_eq!(fell.iter().map(|p| p.id).collect::<Vec<_>>(), vec![hand], "{}", to.name);
            continue;
        }
        assert!(fell.is_empty(), "{}", to.name);
        let (holder, slot) = after.holder_of(hand).unwrap();
        assert_eq!(holder, arm, "{}", to.name);
        let p = after.part(arm).unwrap();
        assert_eq!(p.slot_origins[slot], SlotOrigin::Own, "{}", to.name);
        assert_eq!(p.slot_kinds, to.travelling_slots(), "{}", to.name);
    }
    // A limb whose new kind has no end slot drops its hand.
    let mut b = b;
    let minotaur = def("minotaur arm");
    let ooze = def("ooze pseudopod");
    assert!(ooze.travelling_slots().is_empty());
    b.upgrade(arm, minotaur).unwrap();
    let fell = b.upgrade(arm, ooze).unwrap();
    assert_eq!(fell.iter().map(|p| p.id).collect::<Vec<_>>(), vec![hand]);
}

#[test]
fn swap_graft_and_evolve_give_the_same_slots() {
    let mut checked = 0;
    for seed in 0..20 {
        let (mut b, mut ids) = start(seed);
        // A bought slot on every part that can buy one, so bought layout
        // slots are in the comparison too.
        let buyers: Vec<PartId> = b.parts.iter().map(|p| p.id).collect();
        for (n, id) in buyers.into_iter().enumerate() {
            let _ = b.grow_slot(id, BUYABLE_SLOTS[n % BUYABLE_SLOTS.len()]);
        }
        let ids_now: Vec<PartId> = b.parts.iter().map(|p| p.id).collect();
        for id in ids_now {
            let p = b.part(id).unwrap();
            let Some(&to) = p.def.upgrade_options().first() else { continue };
            let name = format!("seed {seed}: {} -> {}", p.name(), to.name);

            let mut evolved = b.clone();
            evolved.upgrade(id, to).unwrap();
            let e = evolved.part(id).unwrap();

            let mut swapped = b.clone();
            let new = Part::grown(ids.next(), to);
            let new_id = new.id;
            swapped.swap(id, new).unwrap();
            let s = swapped.part(new_id).unwrap();
            assert_eq!(signature(e), signature(s), "{name}: evolve vs swap");
            assert_eq!(e.bought_slots, s.bought_slots, "{name}: evolve vs swap");

            // Graft: take the part off and put the new kind in its slot.
            if let Some((holder, slot)) = b.holder_of(id) {
                let mut grafted = b.clone();
                grafted.sever(id);
                let new = Part::grown(ids.next(), to);
                let new_id = new.id;
                grafted.attach(holder, slot, new).unwrap();
                let g = grafted.part(new_id).unwrap();
                assert_eq!(signature(e), signature(g), "{name}: evolve vs graft");
                assert_eq!(e.bought_slots, g.bought_slots, "{name}: evolve vs graft");
            }
            checked += 1;
        }
    }
    assert!(checked > 50, "only {checked} checked");
}

// ---- The acceptance slot ----

#[test]
fn the_acceptance_slot_grows_exactly_when_crossing_half() {
    let mut ids = IdGen::default();
    let mut b = remembering_human(&mut ids);
    for def in [&HUMAN_TORSO, &HUMAN_ARM, &HUMAN_LEG] {
        let id = find(&b, def);
        let base = b.part(id).unwrap().slots.len();
        let mut crossed = 0;
        for _ in 0..200 {
            let was = b.part(id).unwrap().acceptance;
            b.record_event(id);
            let p = b.part(id).unwrap();
            let half = p.acceptance >= 0.5 - 1e-4;
            if was < 0.5 - 1e-4 && half {
                crossed += 1;
            }
            assert_eq!(p.accepted_slot, half, "{} at {}", def.name, p.acceptance);
            assert_eq!(accepted_slots(p), half as usize, "{} at {}", def.name, p.acceptance);
            assert_eq!(p.slots.len(), base + half as usize);
        }
        assert_eq!(crossed, 1);
        let p = b.part(id).unwrap();
        assert_eq!(p.acceptance, 1.0, "{} filled", def.name);
        // One acceptance slot, an extra one, still there at 100%.
        assert_eq!(accepted_slots(p), 1);
        assert_eq!(p.slot_kinds.last(), Some(&Category::Extra));
        assert_eq!(p.slot_origins.last(), Some(&SlotOrigin::Accepted));
        // Not a bought slot: no effect on the price.
        assert_eq!(p.bought_slots, 0);
    }
}

#[test]
fn heads_get_an_acceptance_slot_by_mirroring() {
    let mut ids = IdGen::default();
    let mut b = remembering_human(&mut ids);
    let head = find(&b, &HUMAN_HEAD);
    let others: Vec<PartId> = b.parts.iter().filter(|p| p.id != head).map(|p| p.id).collect();
    'outer: for _ in 0..200 {
        for id in &others {
            b.record_event(*id);
            let h = b.part(head).unwrap();
            assert_eq!(h.accepted_slot, h.acceptance >= 0.5 - 1e-4, "head at {}", h.acceptance);
            if h.acceptance >= 0.5 {
                break 'outer;
            }
        }
    }
    let h = b.part(head).unwrap();
    assert!(h.acceptance >= 0.5, "head only reached {}", h.acceptance);
    assert_eq!(kinds_of(h, &[SlotOrigin::Accepted]), vec![Category::Extra]);
}

#[test]
fn appendages_and_extras_never_get_an_acceptance_slot() {
    let mut ids = IdGen::default();
    let mut b = remembering_human(&mut ids);
    let hand = find(&b, &HUMAN_HAND);
    accept_to(&mut b, hand, 1.0);
    let p = b.part(hand).unwrap();
    assert!(p.slots.is_empty() && !p.accepted_slot);
    // An extra gains no acceptance at all, so no slot either.
    let mut c = body::cat(&mut ids);
    let whiskers = find(&c, &CAT_WHISKERS);
    for _ in 0..100 {
        c.record_event(whiskers);
    }
    let p = c.part(whiskers).unwrap();
    assert_eq!(p.acceptance, 0.0);
    assert!(p.slots.is_empty() && !p.accepted_slot);
}

#[test]
fn evolving_keeps_the_acceptance_slot_and_never_grants_a_second() {
    let mut ids = IdGen::default();
    let mut b = remembering_human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    accept_to(&mut b, torso, 0.5);
    let slot = b.part(torso).unwrap().slot_origins.iter().position(|o| *o == SlotOrigin::Accepted).unwrap();
    let whiskers = Part::grown(ids.next(), &CAT_WHISKERS);
    let whiskers_id = whiskers.id;
    b.attach(torso, slot, whiskers).unwrap();
    assert!(b.upgrade(torso, &CRAB_CARAPACE).unwrap().is_empty());
    let p = b.part(torso).unwrap();
    assert_eq!(p.acceptance, 0.0);
    assert!(p.accepted_slot);
    assert_eq!(accepted_slots(p), 1);
    let (holder, at) = b.holder_of(whiskers_id).unwrap();
    assert_eq!(holder, torso);
    assert_eq!(p.slot_origins[at], SlotOrigin::Accepted);
    // Past 50% again: no second acceptance slot.
    let slots = p.slots.len();
    accept_to(&mut b, torso, 1.0);
    let p = b.part(torso).unwrap();
    assert_eq!(accepted_slots(p), 1);
    assert_eq!(p.slots.len(), slots);
}

#[test]
fn a_loose_part_loses_its_acceptance_slot_and_can_grow_a_new_one() {
    let mut ids = IdGen::default();
    let mut b = remembering_human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    let (holder, slot) = b.holder_of(arm).unwrap();
    accept_to(&mut b, arm, 0.5);
    assert_eq!(accepted_slots(b.part(arm).unwrap()), 1);
    let loose = b.sever(arm).into_iter().find(|p| p.id == arm).unwrap();
    assert_eq!(accepted_slots(&loose), 0);
    assert!(!loose.accepted_slot);
    assert_eq!(loose.acceptance, 0.0);
    assert_eq!(loose.slot_kinds, HUMAN_ARM.travelling_slots());
    // Back on, it starts again and grows a fresh one at 50%.
    b.attach(holder, slot, loose).unwrap();
    assert_eq!(accepted_slots(b.part(arm).unwrap()), 0);
    accept_to(&mut b, arm, 0.5);
    assert_eq!(accepted_slots(b.part(arm).unwrap()), 1);
}

#[test]
fn mutated_creatures_with_starting_acceptance_get_no_acceptance_slot() {
    let mut found = 0;
    // (Since element picks went fractional they soak up most leftover
    // budget, so starting acceptance is rarer: try more roles.)
    for (seed, role) in (0..1500).flat_map(|s| [Role::Backfill, Role::Low, Role::Medium].map(|r| (s, r))) {
        let mut rng = Rng::new(seed);
        let kind = mutate::make_kind(role, 6.0 + (seed % 10) as f32, &mut rng);
        let mut body = kind.body(&mut IdGen::default());
        for p in &body.parts {
            assert_eq!(accepted_slots(p), 0, "seed {seed}: {} of {}", p.name(), kind.name);
            assert!(!p.accepted_slot, "seed {seed}");
        }
        // Not even on its next combat event: the slot comes only from
        // crossing 50% in play.
        let half: Vec<PartId> = body
            .parts
            .iter()
            .filter(|p| {
                p.acceptance >= 0.5
                    && p.acceptance < 1.0
                    && !matches!(p.category(), Category::Head | Category::Appendage | Category::Extra)
            })
            .map(|p| p.id)
            .collect();
        for id in half {
            body.record_event(id);
            let p = body.part(id).unwrap();
            assert_eq!(accepted_slots(p), 0, "seed {seed}: {} at {} grew an acceptance slot", p.name(), p.acceptance);
            found += 1;
        }
    }
    assert!(found >= 5, "only {found} parts started at 50% or more");
}

#[test]
fn replace_def_still_gives_the_full_template() {
    // Creature mutation turns a part into another kind with its whole
    // template, own and layout slots, and nothing falls off.
    let mut ids = IdGen::default();
    let c = crab(&mut ids);
    let carapace = find(&c, &CRAB_CARAPACE);
    for to in CRAB_CARAPACE.upgrade_options() {
        let mut b = c.clone();
        let parts = b.parts.len();
        b.replace_def(carapace, to);
        assert_eq!(b.parts.len(), parts, "{}", to.name);
        let p = b.part(carapace).unwrap();
        assert_eq!(&p.slot_kinds[..to.slots.len()], to.slots, "{}", to.name);
        for (i, origin) in p.slot_origins.iter().enumerate().take(to.slots.len()) {
            let want = if to.own_slot(i) { SlotOrigin::Own } else { SlotOrigin::Layout };
            assert_eq!(*origin, want, "{} slot {i}", to.name);
        }
        assert_eq!(kinds_of(p, &[SlotOrigin::Own]), to.travelling_slots(), "{}", to.name);
    }
    // And on a human torso: the crab carapace's head + 10 limbs + extra.
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    b.replace_def(torso, &CRAB_CARAPACE);
    assert_eq!(&b.part(torso).unwrap().slot_kinds[..], CRAB_CARAPACE.slots);
}

// ---- Slot menu prices ----

#[test]
fn slot_prices_per_type_at_distance_one_and_two() {
    let mut ids = IdGen::default();
    let b = remembering_human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    let arm = find(&b, &HUMAN_ARM);
    assert_eq!((b.distance_to_head(torso), b.distance_to_head(arm)), (1, 2));
    use Category::*;
    for (kind, base) in [(Head, 300), (Structural, 200), (Limb, 150), (Appendage, 100)] {
        assert_eq!(slot_base_cost(kind), Some(base as f32));
        assert_eq!(b.slot_cost(torso, kind), Some(base), "{}", kind.name());
        assert_eq!(b.slot_cost(arm, kind), Some(2 * base), "{}", kind.name());
    }
    assert_eq!(slot_base_cost(Extra), None);
    assert_eq!(b.slot_cost(torso, Extra), None);
    assert_eq!(b.cheapest_slot_cost(torso), Some(100));
    assert_eq!(b.cheapest_slot_cost(arm), Some(200));
    // Appendages and extras can't buy any.
    let hand = find(&b, &HUMAN_HAND);
    assert!(BUYABLE_SLOTS.iter().all(|k| b.slot_cost(hand, *k).is_none()));
    assert_eq!(b.cheapest_slot_cost(hand), None);
}

#[test]
fn slot_prices_grow_with_every_bought_slot_of_any_type() {
    let mut ids = IdGen::default();
    let mut b = remembering_human(&mut ids);
    for def in [&HUMAN_TORSO, &HUMAN_ARM] {
        let id = find(&b, def);
        let d = b.distance_to_head(id) as f32;
        for (n, buy) in [Category::Appendage, Category::Head, Category::Limb, Category::Structural, Category::Appendage]
            .into_iter()
            .enumerate()
        {
            assert_eq!(b.part(id).unwrap().bought_slots, n as u32);
            for kind in BUYABLE_SLOTS {
                let want = (slot_base_cost(kind).unwrap() * SLOT_COST_GROWTH.powi(n as i32) * d).round() as u32;
                assert_eq!(b.slot_cost(id, kind), Some(want), "{} {} after {n}", def.name, kind.name());
            }
            b.grow_slot(id, buy).unwrap();
        }
    }
    // Spot checks on the torso (distance 1) after 5 bought: 1.45^5 = 6.41.
    let torso = find(&b, &HUMAN_TORSO);
    assert_eq!(b.slot_cost(torso, Category::Appendage), Some(641));
    assert_eq!(b.slot_cost(torso, Category::Head), Some(1923));
}

// ---- Buying a slot in the game ----

#[test]
fn buying_a_slot_adds_that_type_and_uses_no_randomness() {
    for kind in BUYABLE_SLOTS {
        let mut g = remembering_game(3);
        let torso = find(&g.player().body, &HUMAN_TORSO);
        let before = g.player().body.part(torso).unwrap().slot_kinds.clone();
        let cost = g.player().body.slot_cost(torso, kind).unwrap();
        g.mulch = cost + 7;
        let rng = g.rng_state();
        assert!(g.player_act(Action::GrowSlot { part: torso, kind }), "{:?}", g.log);
        assert_eq!(g.rng_state(), rng, "buying a {} slot used the rng", kind.name());
        assert_eq!(g.mulch, 7);
        assert_eq!(g.player_turns, (GROW_SLOT_COST / crate::game::TURN) as u64);
        let b = &g.player().body;
        let p = b.part(torso).unwrap();
        let mut want = before.clone();
        want.push(kind);
        assert_eq!(p.slot_kinds, want);
        assert_eq!(p.bought_slots, 1);
        assert!(b.slot_bought(torso, p.slots.len() - 1));
    }
}

/// Try an action the game must refuse, and check it spent nothing: no
/// mulch, no turn, no randomness, no slot.
fn assert_refused(g: &mut Game, action: Action, part: PartId, says: &str) {
    let mulch = g.mulch;
    let turns = g.player_turns;
    let rng = g.rng_state();
    let slots = g.player().body.part(part).unwrap().slots.len();
    assert!(!g.player_act(action), "{action:?} went through");
    assert_eq!(g.mulch, mulch);
    assert_eq!(g.player_turns, turns);
    assert_eq!(g.rng_state(), rng);
    assert_eq!(g.player().body.part(part).unwrap().slots.len(), slots);
    assert!(g.log.last().unwrap().contains(says), "{:?}", g.log.last());
}

#[test]
fn slot_refusals_spend_nothing() {
    let mut g = remembering_game(4);
    let torso = find(&g.player().body, &HUMAN_TORSO);
    let hand = find(&g.player().body, &HUMAN_HAND);
    g.mulch = 100_000;
    assert_refused(
        &mut g,
        Action::GrowSlot { part: torso, kind: Category::Extra },
        torso,
        "Extra slots can't be bought",
    );
    assert_refused(
        &mut g,
        Action::GrowSlot { part: hand, kind: Category::Appendage },
        hand,
        "Appendages can't grow slots",
    );
    for kind in BUYABLE_SLOTS {
        let cost = g.player().body.slot_cost(torso, kind).unwrap();
        g.mulch = cost - 1;
        assert_refused(&mut g, Action::GrowSlot { part: torso, kind }, torso, "mulch");
    }
    // An extra part can't buy slots either.
    let mut g = remembering_game(4);
    let mut b = g.player().body.clone();
    let torso = find(&b, &HUMAN_TORSO);
    accept_to(&mut b, torso, 0.5);
    let slot = b.part(torso).unwrap().free_slot(Category::Extra).unwrap();
    let whiskers = Part::grown(g.ids().next(), &CAT_WHISKERS);
    let whiskers_id = whiskers.id;
    b.attach(torso, slot, whiskers).unwrap();
    g.set_player_body(b);
    g.mulch = 100_000;
    assert_refused(
        &mut g,
        Action::GrowSlot { part: whiskers_id, kind: Category::Limb },
        whiskers_id,
        "Extras can't grow slots",
    );
}

// ---- Evolve cost ----

#[test]
fn evolve_cost_at_each_quarter_of_acceptance() {
    // An ape leg (15 mulch) evolves into a 30-mulch leg: 15 x 15 = 225
    // at 0%, then 1 - 1.6a up to 50%, 0.2 - 0.36(a - 0.5) above.
    let ape_leg = def("ape leg");
    assert_eq!(ape_leg.full_mulch_value(), 15);
    assert_eq!(HUMAN_LEG.full_mulch_value(), 30);
    let mut leg = Part::new(1, ape_leg, LimbPos::Lower);
    for (a, share, cost) in [(0.0, 1.0, 225), (0.25, 0.6, 135), (0.5, 0.2, 45), (0.75, 0.11, 25), (1.0, 0.02, 5)] {
        assert!((upgrade_cost_share(a) - share).abs() < 1e-6, "share at {a}: {}", upgrade_cost_share(a));
        leg.acceptance = a;
        assert_eq!(leg.upgrade_cost(&HUMAN_LEG), cost, "at {a}");
        // The price is to the next rung up, a 17-mulch leg (a giant
        // eurypterid paddle leg since the 2026-12-20 re-price).
        let next = ape_leg.upgrade_options()[0];
        assert_eq!(next.full_mulch_value(), 17);
        assert_eq!(leg.upgrade_price(), Some(leg.upgrade_cost(next)), "at {a}");
    }
    // Straight lines between the points, and clamped outside 0-100%.
    assert!((upgrade_cost_share(0.1) - 0.84).abs() < 1e-6);
    assert!((upgrade_cost_share(0.9) - 0.056).abs() < 1e-6);
    assert_eq!(upgrade_cost_share(-1.0), 1.0);
    assert!((upgrade_cost_share(2.0) - 0.02).abs() < 1e-6);
}
