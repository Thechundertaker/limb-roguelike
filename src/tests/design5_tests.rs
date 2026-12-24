//! Tests for design changes 5: the root head only takes heads, starting
//! head gear, the new mulch spends (heal all, grow a basic part, upgrade a
//! part), and creature glyphs and threat colours.

use crate::body::{
    self, basic_parts, Category, IdGen, LimbPos, Part, PartId, ALL_PARTS, APE_HAND, CAT_HEAD, CAT_PAW, HUMAN_ARM,
    HUMAN_HAND, RAT_LEG,
};
use crate::game::{threat_level, Action, Game, Source, Species};
use crate::items::{Gear, BRACER};
use crate::test_util::{find, human_base as human_game};

fn root(g: &Game) -> PartId {
    g.player().body.parts[0].id
}

// ---- 1. The root head only takes heads ----

#[test]
fn the_root_head_can_only_be_swapped_for_a_head() {
    for seed in 0..10 {
        let mut g = Game::arena(seed);
        g.actors.truncate(1);
        let head = root(&g);
        assert_eq!(g.player().body.part(head).unwrap().category(), Category::Head, "seed {seed}");
        let paw = Part::new(g.ids().next(), &CAT_PAW, LimbPos::Lower);
        g.inventory.push(paw);
        assert!(!g.player_act(Action::Replace { part: head, source: Source::Inventory(0) }), "seed {seed}");
        assert_eq!(g.player().body.part(head).unwrap().category(), Category::Head);
        assert_eq!(g.inventory.len(), 1, "the paw goes back to the pack");
        assert!(g.player().body.preview_swap(head, &g.inventory[0]).is_none());
        // Another head is fine.
        let cat_head = Part::new(g.ids().next(), &CAT_HEAD, LimbPos::Lower);
        g.inventory.push(cat_head);
        assert!(g.player_act(Action::Replace { part: head, source: Source::Inventory(1) }), "seed {seed}");
        assert!(g.player().body.parts.iter().any(|p| std::ptr::eq(p.def, &CAT_HEAD)));
    }
}

// ---- 3. Starting head gear ----

#[test]
fn every_run_starts_with_a_helmet_on_the_root_head() {
    for seed in 0..30 {
        let g = Game::arena(seed);
        let head = &g.player().body.parts[0];
        assert_eq!(head.category(), Category::Head);
        let worn = head.armour.as_ref().unwrap_or_else(|| panic!("seed {seed}: no head armour"));
        // Item generation (Chig 13): a rolled worked piece of head armour.
        assert_eq!(worn.def.armour.map(|a| a.fits), Some(Category::Head), "seed {seed}");
        assert_eq!(worn.roll.make, crate::item_roll::Make::Worked);
        assert!(worn.roll.material.is_some_and(|m| m.is_worked()), "seed {seed}");
    }
}

// ---- 2. Heal all ----

#[test]
fn heal_all_costs_the_sum_of_each_heal() {
    let mut g = human_game(1);
    let arm = find(&g.player().body, &HUMAN_ARM);
    let hand = find(&g.player().body, &HUMAN_HAND);
    assert!(!g.player_act(Action::HealAll), "nothing to heal");
    for id in [arm, hand] {
        g.actors[0].body.part_mut(id).unwrap().hp = 1;
    }
    let each: u32 = [arm, hand].iter().map(|id| g.player().body.part(*id).unwrap().heal_cost()).sum();
    assert_eq!(g.player().body.heal_all_cost(), each);
    g.mulch = each - 1;
    assert!(!g.player_act(Action::HealAll), "can't afford it");
    g.mulch = each + 5;
    assert!(g.player_act(Action::HealAll));
    assert_eq!(g.mulch, 5);
    assert!(g.player().body.parts.iter().all(|p| p.hp == p.max_hp()));
}

// ---- 2. Grow a basic part ----

#[test]
fn basic_parts_are_worth_15_mulch_or_less() {
    for kind in Category::ALL {
        for d in basic_parts(kind) {
            assert_eq!(d.category, kind);
            assert!(d.full_mulch_value() <= 15, "{}", d.name);
        }
    }
    assert!(basic_parts(Category::Appendage).iter().any(|d| std::ptr::eq(*d, &CAT_PAW)));
    assert!(!HUMAN_HAND.is_basic(), "human parts are not low tier");
}

#[test]
fn grow_cost_is_one_and_a_half_times_the_average_basic_part() {
    for kind in Category::ALL {
        let parts = basic_parts(kind);
        match body::grow_cost(kind) {
            None => assert!(parts.is_empty(), "{kind:?}"),
            Some(cost) => {
                let avg = parts.iter().map(|d| d.full_mulch_value() as f32).sum::<f32>() / parts.len() as f32;
                assert_eq!(cost, (1.5 * avg).round() as u32, "{kind:?}");
            }
        }
    }
}

#[test]
fn grow_a_random_basic_part_into_an_empty_slot() {
    let mut g = human_game(2);
    let hand = find(&g.player().body, &HUMAN_HAND);
    let (arm, slot) = g.player().body.holder_of(hand).unwrap();
    g.actors[0].body.sever(hand);
    let cost = body::grow_cost(Category::Appendage).unwrap();
    g.mulch = cost - 1;
    assert!(!g.player_act(Action::GrowPart { holder: arm, slot }), "too poor");
    assert_eq!(g.mulch, cost - 1);
    g.mulch = cost + 10;
    assert!(g.player_act(Action::GrowPart { holder: arm, slot }));
    assert_eq!(g.mulch, 10);
    let grown = g.player().body.part(g.player().body.part(arm).unwrap().slots[slot].unwrap()).unwrap();
    assert!(basic_parts(Category::Appendage).iter().any(|d| std::ptr::eq(*d, grown.def)), "{}", grown.def.name);
    assert_eq!(grown.acceptance, 0.0);
    assert_eq!(grown.hp, grown.max_hp());
    assert!(g.log.last().unwrap().contains(grown.def.name), "the log names what grew");
    g.mulch = 1000;
    assert!(!g.player_act(Action::GrowPart { holder: arm, slot }), "slot is taken now");
    assert_eq!(g.mulch, 1000);
}

#[test]
fn grown_parts_vary_and_replay_with_the_seed() {
    let grow = |seed: u64| {
        let mut g = human_game(seed);
        let hand = find(&g.player().body, &HUMAN_HAND);
        let (arm, slot) = g.player().body.holder_of(hand).unwrap();
        g.actors[0].body.sever(hand);
        g.mulch = 1000;
        assert!(g.player_act(Action::GrowPart { holder: arm, slot }));
        g.player().body.part(g.player().body.part(arm).unwrap().slots[slot].unwrap()).unwrap().def.name
    };
    let names: std::collections::HashSet<&str> = (0..40).map(grow).collect();
    assert!(names.len() > 1 || basic_parts(Category::Appendage).len() == 1, "{names:?}");
    for seed in 0..5 {
        assert_eq!(grow(seed), grow(seed), "same seed, same part");
    }
}

// ---- 2. Upgrade a part ----

#[test]
fn upgrade_options_are_the_next_mulch_value_of_the_same_sort() {
    for d in ALL_PARTS.iter() {
        let opts = d.upgrade_options();
        let mine = d.full_mulch_value();
        let better: Vec<u32> = ALL_PARTS
            .iter()
            .filter(|o| o.category == d.category && o.full_mulch_value() > mine)
            .filter(|o| !matches!(d.category, Category::Limb | Category::Appendage) || o.natural == d.natural)
            // Mutation-only extras never come out of an upgrade.
            .filter(|o| !crate::creatures::mutation_extras::is_mutation_only(o))
            .map(|o| o.full_mulch_value())
            .collect();
        match better.iter().min() {
            None => assert!(opts.is_empty(), "{}", d.name),
            Some(next) => {
                assert!(!opts.is_empty(), "{}", d.name);
                for o in &opts {
                    assert_eq!(o.full_mulch_value(), *next, "{} -> {}", d.name, o.name);
                    assert_eq!(o.category, d.category);
                }
            }
        }
    }
    // The ape hand is up the human hand's ladder (no longer the very next
    // rung since element prices went unrounded).
    let mut ladder = HUMAN_HAND.upgrade_options();
    while !ladder.is_empty() && !ladder.iter().any(|d| std::ptr::eq(*d, &APE_HAND)) {
        ladder = ladder[0].upgrade_options();
    }
    assert!(!ladder.is_empty(), "the ape hand is on the human hand's ladder");
}

#[test]
fn upgrade_cost_falls_with_acceptance() {
    let mut ids = IdGen::default();
    let mut hand = Part::new(ids.next(), &HUMAN_HAND, LimbPos::Upper);
    let diff = APE_HAND.full_mulch_value() - HUMAN_HAND.full_mulch_value();
    // 15 x the value difference at 0%, 20% of that at 50%, 2% at 100%.
    assert_eq!(hand.upgrade_cost(&APE_HAND), 15 * diff);
    hand.acceptance = 0.5;
    assert_eq!(hand.upgrade_cost(&APE_HAND), (15.0 * diff as f32 * 0.2).round() as u32);
    hand.acceptance = 1.0;
    assert_eq!(hand.upgrade_cost(&APE_HAND), (15.0 * diff as f32 * 0.02).round() as u32);
}

#[test]
fn upgrading_keeps_the_part_in_place_and_resets_acceptance() {
    let mut g = human_game(3);
    let hand = find(&g.player().body, &HUMAN_HAND);
    let holder = g.player().body.holder_of(hand);
    {
        let p = g.actors[0].body.part_mut(hand).unwrap();
        p.acceptance = 1.0;
        p.hp = p.max_hp() / 2;
    }
    let cost = g.player().body.part(hand).unwrap().upgrade_price().unwrap();
    for to in HUMAN_HAND.upgrade_options() {
        assert_eq!(cost, g.player().body.part(hand).unwrap().upgrade_cost(to), "every option costs the same");
    }
    g.mulch = cost - 1;
    assert!(!g.player_act(Action::UpgradePart { part: hand }));
    g.mulch = cost;
    assert!(g.player_act(Action::UpgradePart { part: hand }));
    assert_eq!(g.mulch, 0);
    let p = g.player().body.part(hand).expect("same id");
    assert!(HUMAN_HAND.upgrade_options().iter().any(|d| std::ptr::eq(*d, p.def)), "{}", p.def.name);
    assert!(g.log.iter().any(|l| l.contains(p.def.name)), "the log names what it became");
    assert_eq!(p.acceptance, 0.0);
    assert_eq!(g.player().body.holder_of(hand), holder);
    let half = (p.def.max_hp as f32 * 0.5).round() as i32;
    assert!((p.hp - half).abs() <= 1, "{} vs {half}", p.hp);
}

#[test]
fn upgrades_pick_among_the_tied_options() {
    let opts = HUMAN_HAND.upgrade_options();
    let names: std::collections::HashSet<&str> = (0..60)
        .map(|seed| {
            let mut g = human_game(seed);
            let hand = find(&g.player().body, &HUMAN_HAND);
            g.mulch = 10_000;
            g.actors[0].body.part_mut(hand).unwrap().acceptance = 0.5;
            assert!(g.player_act(Action::UpgradePart { part: hand }));
            g.player().body.part(hand).unwrap().def.name
        })
        .collect();
    assert!(names.len() > 1 || opts.len() == 1, "{names:?} from {} options", opts.len());
    let top = ALL_PARTS.iter().find(|d| d.upgrade_options().is_empty()).unwrap();
    let mut ids = IdGen::default();
    assert_eq!(Part::new(ids.next(), top, top.natural).upgrade_price(), None);
}

#[test]
fn upgrading_a_limb_brings_the_new_kinds_natural_slots_and_keeps_children() {
    let mut g = human_game(4);
    // A rat leg has no end slot; the next legs up have one.
    let foot = find(&g.player().body, &body::HUMAN_FOOT);
    let (leg, _) = g.player().body.holder_of(foot).unwrap();
    let rat_leg = Part::new(g.ids().next(), &RAT_LEG, LimbPos::Lower);
    let rat_id = rat_leg.id;
    g.actors[0].body.swap(leg, rat_leg).unwrap();
    assert!(g.player().body.part(rat_id).unwrap().slots.is_empty());
    let to = RAT_LEG.upgrade_options()[0];
    let loose = g.actors[0].body.upgrade(rat_id, to).unwrap();
    assert!(loose.is_empty());
    let p = g.player().body.part(rat_id).unwrap();
    assert_eq!(p.slot_kinds, to.slots.to_vec());
    // And the other way: an arm with a hand keeps it when the arm upgrades
    // into an arm with a hand slot. (The human arm's very next rung, a
    // shovel foreleg since element prices went unrounded, has none: take
    // the cheapest better arm that has one.)
    let arm = find(&g.player().body, &HUMAN_ARM);
    let children = g.player().body.children(arm);
    let to = ALL_PARTS
        .iter()
        .copied()
        .filter(|d| {
            d.category == Category::Limb && d.natural == LimbPos::Upper && d.slots.contains(&Category::Appendage)
        })
        .filter(|d| d.full_mulch_value() > HUMAN_ARM.full_mulch_value())
        .min_by_key(|d| d.full_mulch_value())
        .expect("a better arm with a hand slot");
    g.actors[0].body.upgrade(arm, to).unwrap();
    assert!(!children.is_empty());
    for c in children {
        assert_eq!(g.player().body.holder_of(c).map(|h| h.0), Some(arm), "{}", to.name);
    }
}

#[test]
fn upgrading_keeps_worn_armour() {
    let mut g = human_game(5);
    let arm = find(&g.player().body, &HUMAN_ARM);
    let bracer = Gear::new(g.ids().next(), &BRACER);
    g.actors[0].body.wear(arm, bracer).map_err(|_| ()).unwrap();
    let Some(to) = HUMAN_ARM.upgrade_options().first().copied() else { return };
    g.actors[0].body.upgrade(arm, to).unwrap();
    assert!(g.player().body.part(arm).unwrap().armour.is_some());
}

// ---- 4. Glyphs and threat colours ----

#[test]
fn glyphs_are_the_first_letter_of_the_last_word() {
    for s in Species::ALL {
        let last = s.name().split_whitespace().last().unwrap();
        let letter = last.chars().next().unwrap();
        let expected = if s.size_class() >= 4 { letter.to_ascii_uppercase() } else { letter };
        assert_eq!(s.glyph(), expected, "{}", s.name());
        assert_eq!(s.bold(), s.size_class() >= 5);
    }
    assert_eq!(Species::Cat.glyph(), 'c');
    assert_eq!(Species::Crab.glyph(), 'c');
    assert_eq!(Species::SmallDog.glyph(), 'd');
    assert_eq!(Species::GiantBeetle.glyph(), 'b');
    assert_eq!(Species::Hound.glyph(), 'h');
}

#[test]
fn threat_runs_green_to_yellow_to_red_on_a_log_scale() {
    assert_eq!(threat_level(0.25), 0.0);
    assert_eq!(threat_level(0.5), 0.0);
    assert!((threat_level(1.0) - 0.5).abs() < 1e-6);
    assert!((threat_level(2.0) - 1.0).abs() < 1e-6);
    assert_eq!(threat_level(5.0), 1.0);
    assert!((threat_level(2f32.sqrt()) - 0.75).abs() < 1e-5);
}

#[test]
fn creature_threat_is_fixed_against_the_player_at_map_creation() {
    let mut g = Game::arena(7);
    // Two crabs with the same body: no random gear to tell them apart.
    g.enemy_gear_chance = 0;
    let base = g.player().body.total_effectiveness();
    assert_eq!(g.floor_effectiveness, base);
    let id = g.place_only_enemy(Species::Crab, (4, 4));
    let crab = g.actor(id).unwrap();
    // Item generation: gear it spawned with counts too (Chig 12/21).
    let gear = crab.body.gear_points() * crate::item_body::GEAR_EFFECTIVENESS_PER_POINT;
    let expected = threat_level((crab.body.total_effectiveness() + gear) / base);
    assert!((crab.threat - expected).abs() < 1e-6);
    // Losing parts later doesn't change the colour for this floor.
    let before = crab.threat;
    let head = root(&g);
    let child = g.player().body.children(head)[0];
    let _ = g.actors[0].body.sever(child);
    let id2 = g.place_only_enemy(Species::Crab, (4, 4));
    assert!((g.actor(id2).unwrap().threat - before).abs() < 1e-6);
}
