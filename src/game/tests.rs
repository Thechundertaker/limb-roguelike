use super::*;
use crate::body::{human, CRAB_CLAW, HUMAN_HAND};
use crate::map::Tile;

use crate::test_util::{find as find_def, human_game};

#[test]
fn hit_chance_matches_design_doc_examples() {
    assert_eq!(hit_chance(5, 6, 2, 2), 55);
    assert_eq!(hit_chance(5, 5, 5, 4), 68);
    assert_eq!(hit_chance(5, 5, 5, 2), 84);
    assert_eq!(hit_chance(5, 7, 1, 4), 26);
    assert_eq!(hit_chance(0, 20, 1, 5), 5);
    assert_eq!(hit_chance(20, 0, 5, 1), 100);
}

#[test]
fn map_border_and_reachability() {
    let game = human_game(1);
    let start = game.player().pos;
    for y in 0..game.map.height {
        for x in 0..game.map.width {
            let edge = x == 0 || y == 0 || x == game.map.width - 1 || y == game.map.height - 1;
            if edge {
                assert_eq!(game.map.tile(x, y), Tile::Wall);
            } else if game.map.is_walkable(x, y) && (x, y) != start {
                assert!(game.path(start, (x, y)).is_some(), "({x},{y}) unreachable");
            }
        }
    }
}

#[test]
fn walls_block_and_cost_nothing() {
    let mut game = human_game(7);
    assert!(game.player_act(Action::Move(1, 1)));
    game.actors[0].pos = (1, 1);
    assert!(!game.player_act(Action::Move(-1, 0)));
    assert_eq!(game.player_turns, 1);
}

#[test]
fn enemy_chases_and_attacks() {
    let mut game = human_game(11);
    game.place_only_enemy(Species::Hound, (8, 4));
    for _ in 0..10 {
        game.player_act(Action::Wait);
    }
    assert_eq!(distance(game.actors[0].pos, game.actors[1].pos), 1);
    assert!(game.log.iter().any(|m| m.starts_with("The hound scratches")), "{:?}", game.log);
}

/// Aim `verb` at a fresh hound's leg `tries` times and return the
/// log lines of the hits.
fn aimed_hits_on_hound_leg(game: &mut Game, verb: &str, tries: usize) -> Vec<String> {
    let atk = game.player().body.attacks().iter().position(|a| a.verb == verb).unwrap();
    let mut hits = Vec::new();
    for _ in 0..tries {
        let id = game.place_only_enemy(Species::Hound, (4, 4));
        game.actors[1].energy = -1_000_000; // keep it still
        let leg = find_def(&game.actors[1].body, &body::HOUND_LEG);
        let before = game.log.len();
        game.player_act(Action::Attack { target: id, attack: atk, aim: Some(leg) });
        hits.extend(
            game.log[before..]
                .iter()
                .filter(|m| m.starts_with("You ") && !m.contains(" and misses") && !m.contains(" and miss "))
                .cloned(),
        );
        for p in &mut game.actors[0].body.parts {
            p.hp = p.max_hp();
        }
    }
    hits
}

#[test]
fn aimed_hits_can_be_redirected_to_the_torso() {
    let mut game = human_game(9);
    let hits = aimed_hits_on_hound_leg(&mut game, "kick", 300);
    assert!(hits.iter().any(|m| m.contains("hound's hound leg")), "{hits:?}");
    assert!(hits.iter().any(|m| m.contains("hound's hound torso")), "aimed hits never redirected: {hits:?}");
}

#[test]
fn aimed_hits_on_a_head_go_to_its_torso_about_60_percent_of_the_time() {
    // A beetle shell redirects 30%, doubled to 60% for hits on the
    // beetle's head (Chig, 2026-12-11).
    let mut game = human_game(21);
    let atk = game.player().body.attacks().iter().position(|a| a.verb == "kick").unwrap();
    let (mut head_hits, mut shell_hits) = (0, 0);
    for _ in 0..1500 {
        let id = game.place_only_enemy(Species::GiantBeetle, (4, 4));
        game.actors[1].energy = -1_000_000; // keep it still
        let head = find_def(&game.actors[1].body, &body::BEETLE_HEAD);
        let before = game.log.len();
        game.player_act(Action::Attack { target: id, attack: atk, aim: Some(head) });
        for m in &game.log[before..] {
            if !m.starts_with("You kick") || m.contains(" and miss") {
                continue;
            }
            if m.contains("beetle's giant beetle shell") {
                shell_hits += 1;
            } else if m.contains("beetle's giant beetle head") {
                head_hits += 1;
            }
        }
        for p in &mut game.actors[0].body.parts {
            p.hp = p.max_hp();
        }
    }
    let total = head_hits + shell_hits;
    let pct = shell_hits as f32 * 100.0 / total as f32;
    assert!(total > 300, "too few hits: {total}");
    assert!((pct - 60.0).abs() < 6.0, "{pct:.1}% of {total} head hits redirected");
}

#[test]
fn damage_type_comes_from_the_attacking_part() {
    // A fist (human hand) punches blunt; a crab claw grafted in place of
    // the other hand pinches sharp. Blunt hits spill onto the holder
    // (", +N to its ..."); sharp hits never do.
    let mut game = human_game(13);
    let mut crab = body::crab(game.ids());
    let claw = crab.sever(find_def(&crab, &CRAB_CLAW)).remove(0);
    game.inventory.push(claw);
    let hand = find_def(&game.player().body, &HUMAN_HAND);
    assert!(game.player_act(Action::Replace { part: hand, source: Source::Inventory(0) }));
    let attacks = game.player().body.attacks();
    let kind = |verb: &str| attacks.iter().find(|a| a.verb == verb).unwrap().damage_type;
    assert_eq!(kind("punch"), DamageType::Blunt);
    assert_eq!(kind("pinch"), DamageType::Sharp);

    let punches = aimed_hits_on_hound_leg(&mut game, "punch", 200);
    assert!(punches.iter().any(|m| m.contains(", +")), "no blunt spill from a fist: {punches:?}");
    let pinches = aimed_hits_on_hound_leg(&mut game, "pinch", 200);
    assert!(!pinches.is_empty());
    assert!(pinches.iter().all(|m| !m.contains(", +")), "a claw hit spilled like a blunt one: {pinches:?}");
}

#[test]
fn aimed_attack_destroys_part_at_zero_hp() {
    let mut game = human_game(5);
    let id = game.place_only_enemy(Species::Crab, (4, 4));
    game.actors[1].energy = -1_000_000; // keep it still
    let claw = find_def(&game.actors[1].body, &CRAB_CLAW);
    // Hits redirected onto the carapace must not kill the crab first.
    for p in game.actors[1].body.parts.iter_mut().filter(|p| p.id != claw) {
        p.hp = 100_000;
    }
    let kick = game.player().body.attacks().iter().position(|a| a.verb == "kick").unwrap();
    let mut turns = 0;
    while game.actors[1].body.part(claw).is_some() && turns < 300 {
        game.player_act(Action::Attack { target: id, attack: kick, aim: Some(claw) });
        turns += 1;
    }
    assert!(game.actors[1].body.part(claw).is_none(), "claw never destroyed");
    // Kicks are blunt, so the claw reached 0 HP: destroyed, nothing drops.
    assert!(game.items_at((4, 4)).iter().all(|p| p.id != claw));
    assert!(game.mulch_piles.is_empty(), "{:?}", game.log);
    assert!(game.log.iter().any(|m| m == "The crab's crab claw is destroyed!"), "{:?}", game.log);
}

#[test]
fn graft_onto_empty_slot_then_swap() {
    let mut game = human_game(5);
    let mut crab = body::crab(game.ids());
    let claw = crab.sever(find_def(&crab, &CRAB_CLAW)).remove(0);
    let pos = game.player().pos;
    game.floor.push((pos, claw));
    // Free up a hand slot.
    let hand = find_def(&game.player().body, &HUMAN_HAND);
    let (arm, slot) = game.player().body.holder_of(hand).unwrap();
    assert_eq!(game.actors[0].body.sever(hand).len(), 1);
    let before = game.player_turns;
    assert!(game.player_act(Action::Graft { holder: arm, slot, source: Source::Floor(0) }));
    assert_eq!(game.player_turns - before, 1);
    assert!(game.player().body.attacks().iter().any(|a| a.verb == "pinch"));

    // Swapping the other hand for a second claw costs 5 turns.
    let other = find_def(&game.player().body, &HUMAN_HAND);
    let mut crab2 = body::crab(game.ids());
    let claw2 = crab2.sever(find_def(&crab2, &CRAB_CLAW)).remove(0);
    game.inventory.push(claw2);
    let before = game.player_turns;
    assert!(game.player_act(Action::Replace { part: other, source: Source::Inventory(0) }));
    assert_eq!(game.player_turns - before, 5);
    assert_eq!(game.player().body.attacks().iter().filter(|a| a.verb == "pinch").count(), 2);
    // No grasping part left, but claws on arms still carry 2 each
    // (items pass 1), so the old hand goes to the inventory.
    assert_eq!(game.capacity(), 4);
    assert!(game.inventory.iter().any(|p| std::ptr::eq(p.def, &HUMAN_HAND)));
}

#[test]
fn set_limb_pos_is_free() {
    let mut game = human_game(2);
    let arm =
        game.player().body.parts.iter().find(|p| p.category() == Category::Limb && p.pos == LimbPos::Upper).unwrap().id;
    let speed = game.player().body.speed();
    assert!(game.player_act(Action::SetLimbPos { part: arm, pos: LimbPos::Lower }));
    assert_eq!(game.player_turns, 0);
    assert!(game.player().body.speed() > speed);
}

#[test]
fn pickup_needs_grasping_part() {
    let mut game = human_game(3);
    let b = body::hound(game.ids());
    let pos = game.player().pos;
    for p in b.parts.into_iter().take(3) {
        game.floor.push((pos, p));
    }
    assert!(game.player_act(Action::PickUp));
    assert_eq!(game.inventory.len(), 3);
    let hound = body::hound(game.ids());
    game.set_player_body(hound);
    let back = game.inventory.pop().unwrap();
    game.floor.push((pos, back));
    assert!(!game.player_act(Action::PickUp));
}

#[test]
fn killing_enemy_scores_and_drops_parts() {
    let mut game = human_game(5);
    game.mulch_chance = 0; // everything drops intact
    let id = game.place_only_enemy(Species::Hound, (4, 4));
    let worth = game.actors[1].points;
    game.actors[1].energy = -1_000_000;
    let head = game.actors[1].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    let mut turns = 0;
    while game.actor(id).is_some() && turns < 500 {
        let kick = game.player().body.attacks().iter().position(|a| a.verb == "kick").unwrap_or(0);
        game.player_act(Action::Attack { target: id, attack: kick, aim: Some(head) });
        turns += 1;
    }
    assert!(game.actor(id).is_none());
    assert_eq!(game.score, worth);
    assert_eq!(game.kills, 1);
    // The head was destroyed; the other 11 parts drop intact.
    assert_eq!(game.items_at((4, 4)).len(), 11);
    assert!(game.items_at((4, 4)).iter().all(|p| p.id != head));
    assert_eq!(game.actors.len(), 1, "nothing respawns");
}

#[test]
fn player_dies_when_last_head_goes() {
    let mut game = human_game(9);
    // Leave the player as a lone head with 1 HP.
    let torso = game.player().body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    game.actors[0].body.sever(torso);
    game.actors[0].body.parts[0].hp = 1;
    game.place_only_enemy(Species::Ape, (4, 4));
    for _ in 0..200 {
        if game.state == RunState::Dead {
            break;
        }
        game.player_act(Action::Wait);
    }
    assert_eq!(game.state, RunState::Dead);
    assert!(!game.player_act(Action::Wait));
}

#[test]
fn the_arena_starts_with_weak_animals() {
    for seed in 0..50 {
        let game = Game::arena(seed);
        for a in game.actors.iter().skip(1) {
            assert_eq!(a.species.unwrap().tier(), 1, "seed {seed} spawned a {}", a.name());
        }
    }
}

#[test]
fn same_seed_same_run() {
    let run = |seed| {
        let mut g = Game::arena(seed);
        for i in 0..300 {
            g.player_act(Action::Move(DIRECTIONS[i % 8].0, DIRECTIONS[i % 8].1));
        }
        (g.log.clone(), g.player().pos, g.score)
    };
    assert_eq!(run(42), run(42));
}

// ---- Mulch ----

/// A fresh hound at (4,4) that never acts, and its head.
fn still_hound(game: &mut Game) -> (u32, PartId) {
    let id = game.place_only_enemy(Species::Hound, (4, 4));
    game.actors[1].energy = -1_000_000;
    let head = game.actors[1].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    (id, head)
}

/// The mulch the hound's corpse would give if all were mulched when its
/// head is destroyed: the head itself is gone.
fn expected_mulch(game: &Game, head: PartId) -> u32 {
    let mut b = game.actors[1].body.clone();
    let loose = b.destroy(head);
    loose.iter().map(Part::mulch_value).sum()
}

#[test]
fn kill_with_all_parts_mulched_leaves_one_pile() {
    let mut game = human_game(5);
    game.mulch_chance = 100;
    let (_, head) = still_hound(&mut game);
    let want = expected_mulch(&game, head);
    game.cut(1, head, "test", Cut::Destroy);
    assert_eq!(game.kills, 1);
    assert!(game.items_at((4, 4)).is_empty());
    assert_eq!(game.mulch_at((4, 4)), want);
    assert!(game.mulch_piles.iter().filter(|(p, _)| *p == (4, 4)).count() <= 1);
    if want == 0 {
        assert!(game.mulch_piles.is_empty(), "no pile of 0");
    }
    assert!(game.log.iter().any(|m| m.contains("11 parts rot into") && m.contains("0 drop intact")));
}

#[test]
fn kill_with_no_parts_mulched_drops_everything() {
    let mut game = human_game(5);
    game.mulch_chance = 0;
    let (_, head) = still_hound(&mut game);
    game.cut(1, head, "test", Cut::Destroy);
    assert_eq!(game.items_at((4, 4)).len(), 11);
    assert!(game.mulch_piles.is_empty());
    assert!(game.log.iter().any(|m| m.contains("0 parts rot into 0 mulch, 11 drop intact")));
}

#[test]
fn kill_splits_parts_between_mulch_and_drops() {
    let mut total_dropped = 0;
    for seed in 0..20 {
        let mut game = human_game(seed);
        assert_eq!(game.mulch_chance, MULCH_CHANCE);
        let (_, head) = still_hound(&mut game);
        game.cut(1, head, "test", Cut::Destroy);
        let dropped = game.items_at((4, 4)).len();
        total_dropped += dropped;
        let mulched = 11 - dropped;
        let msg = game.log.iter().find(|m| m.contains("dies.")).unwrap();
        assert!(msg.contains(&format!("{mulched} part")), "{msg}");
        assert!(msg.contains(&format!("{dropped} drop intact")), "{msg}");
    }
    // 220 parts at 30% each: about 66 drop.
    assert!((30..=110).contains(&total_dropped), "{total_dropped} of 220 dropped");
}

#[test]
fn parts_severed_before_the_kill_always_drop() {
    let mut game = human_game(5);
    game.mulch_chance = 100;
    let (_, head) = still_hound(&mut game);
    let leg = game.actors[1].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
    let mut branch = game.actors[1].body.branch(leg);
    game.sever(1, leg, "test");
    game.cut(1, head, "test", Cut::Destroy);
    let mut items: Vec<PartId> = game.items_at((4, 4)).iter().map(|p| p.id).collect();
    items.sort();
    branch.sort();
    assert_eq!(items, branch, "only the leg (and its paw) dropped");
}

#[test]
fn mulch_piles_merge_and_skip_zero() {
    let mut game = human_game(1);
    game.add_mulch((5, 5), 0);
    assert!(game.mulch_piles.is_empty());
    game.add_mulch((5, 5), 3);
    game.add_mulch((5, 5), 4);
    game.add_mulch((6, 5), 1);
    assert_eq!(game.mulch_piles.len(), 2);
    assert_eq!(game.mulch_at((5, 5)), 7);
}

#[test]
fn walking_onto_a_pile_gathers_it() {
    let mut game = human_game(1);
    game.add_mulch((4, 4), 7);
    assert!(game.player_act(Action::Move(1, 0)));
    assert_eq!(game.player().pos, (4, 4));
    assert_eq!(game.mulch, 7);
    assert_eq!(game.mulch_at((4, 4)), 0);
    assert!(game.mulch_piles.is_empty());
    assert!(game.log.iter().any(|m| m == "You gather 7 mulch."));
}

#[test]
fn heal_spends_heal_cost_and_restores_hp() {
    let mut game = human_game(1);
    let hand = find_def(&game.player().body, &HUMAN_HAND);
    // Full HP: refused, no time passes.
    game.mulch = 1000;
    assert!(!game.player_act(Action::HealPart { part: hand }));
    assert_eq!(game.mulch, 1000);
    assert!(game.log.last().unwrap().contains("already at full HP"));

    game.actors[0].body.part_mut(hand).unwrap().hp = 1;
    let cost = game.player().body.part(hand).unwrap().heal_cost();
    if cost > 0 {
        game.mulch = cost - 1;
        assert!(!game.player_act(Action::HealPart { part: hand }));
        assert_eq!(game.player().body.part(hand).unwrap().hp, 1);
        assert_eq!(game.mulch, cost - 1);
        assert_eq!(game.player_turns, 0);
        assert!(game.log.last().unwrap().contains("mulch"));
    }
    game.mulch = cost + 5;
    assert!(game.player_act(Action::HealPart { part: hand }));
    let p = game.player().body.part(hand).unwrap();
    assert_eq!(p.hp, p.max_hp());
    assert_eq!(game.mulch, 5);
    assert_eq!(game.player_turns, (HEAL_COST / TURN) as u64);
}

#[test]
fn grow_slot_refused_on_appendage() {
    let mut game = human_game(1);
    let hand = find_def(&game.player().body, &HUMAN_HAND);
    assert_eq!(game.player().body.slot_cost(hand, Category::Limb), None, "appendages can't buy slots");
    game.mulch = 1000;
    let slots = game.player().body.part(hand).unwrap().slots.len();
    assert!(!game.player_act(Action::GrowSlot { part: hand, kind: Category::Limb }));
    assert_eq!(game.mulch, 1000);
    assert_eq!(game.player().body.part(hand).unwrap().slots.len(), slots);
    assert!(game.log.last().unwrap().contains("Appendages can't grow slots"));
}

#[test]
fn grow_slot_refused_on_extra() {
    let mut game = human_game(1);
    let b = body::cat(game.ids());
    game.set_player_body(b);
    let whiskers = find_def(&game.player().body, &body::CAT_WHISKERS);
    game.mulch = 1000;
    assert!(!game.player_act(Action::GrowSlot { part: whiskers, kind: Category::Limb }));
    assert_eq!(game.mulch, 1000);
    assert!(game.log.last().unwrap().contains("Extras can't grow slots"));
}

#[test]
fn grow_slot_spends_slot_cost() {
    let mut game = human_game(1);
    let torso = game.player().body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let slots = game.player().body.part(torso).unwrap().slots.len();
    let cost = game.player().body.slot_cost(torso, Category::Limb).expect("torsos can buy slots");
    assert_eq!(cost, 150, "human torso's first limb slot costs 150");
    game.mulch = cost - 1;
    assert!(!game.player_act(Action::GrowSlot { part: torso, kind: Category::Limb }));
    assert_eq!(game.mulch, cost - 1);
    assert_eq!(game.player().body.part(torso).unwrap().slots.len(), slots);
    assert_eq!(game.player_turns, 0);
    game.mulch = cost + 2;
    assert!(game.player_act(Action::GrowSlot { part: torso, kind: Category::Limb }));
    assert_eq!(game.mulch, 2);
    assert_eq!(game.player().body.part(torso).unwrap().slots.len(), slots + 1);
    assert_eq!(game.player_turns, (GROW_SLOT_COST / TURN) as u64);
}

#[test]
fn grown_slot_has_the_chosen_kind_and_says_so() {
    for (seed, kind) in body::BUYABLE_SLOTS.into_iter().enumerate() {
        let mut game = human_game(seed as u64);
        let torso = find_def(&game.player().body, &body::HUMAN_TORSO);
        game.mulch = 1000;
        assert!(game.player_act(Action::GrowSlot { part: torso, kind }));
        assert_eq!(game.player().body.part(torso).unwrap().slot_kinds.last(), Some(&kind));
        let want = format!("It grows a new {} slot.", kind.name());
        assert!(game.log.iter().any(|m| m.ends_with(&want)), "{:?}", game.log);
    }
}

#[test]
fn graft_into_a_slot_of_the_wrong_kind_is_refused() {
    let mut game = human_game(5);
    let pos = game.player().pos;
    // Free a limb slot on the torso, then try a hand in it.
    let leg = find_def(&game.player().body, &body::HUMAN_LEG);
    let (torso, slot) = game.player().body.holder_of(leg).unwrap();
    game.actors[0].body.sever(leg);
    let hand = Part::new(game.ids().next(), &HUMAN_HAND, LimbPos::Upper);
    game.floor.push((pos, hand));
    assert!(!game.player_act(Action::Graft { holder: torso, slot, source: Source::Floor(0) }));
    assert_eq!(
        game.log.last().unwrap(),
        "You can't: that slot on your human torso only takes a limb, and the human hand is an appendage."
    );
    assert_eq!(game.items_at(pos).len(), 1, "the hand stays on the floor");
    assert_eq!(game.player_turns, 0);
    // Replacing a hand with a leg is refused the same way.
    let my_hand = find_def(&game.player().body, &HUMAN_HAND);
    let leg = Part::new(game.ids().next(), &body::HUMAN_LEG, LimbPos::Lower);
    game.inventory.push(leg);
    assert!(!game.player_act(Action::Replace { part: my_hand, source: Source::Inventory(0) }));
    assert_eq!(
        game.log.last().unwrap(),
        "You can't: that slot on your human arm only takes an appendage, and the human leg is a limb."
    );
    assert_eq!(game.inventory.len(), 1);
    assert_eq!(game.player_turns, 0);
    // A limb in the limb slot is fine.
    assert!(game.player_act(Action::Graft { holder: torso, slot, source: Source::Inventory(0) }));
}

/// How many times an adjacent, unkillable hound bumps the player while
/// the player does `act` `n` times. Every hound bump includes its bite.
fn hound_bumps(slow_player: bool, act: impl Fn(u32) -> Action, n: usize) -> usize {
    let mut game = human_game(9);
    if slow_player {
        // Legs off: the player crawls at speed 50.
        let body = &game.player().body;
        let legs: Vec<PartId> = body
            .parts
            .iter()
            .filter(|p| p.category() == Category::Limb && p.pos == LimbPos::Lower)
            .map(|p| p.id)
            .collect();
        for leg in legs {
            game.actors[0].body.sever(leg);
        }
        assert_eq!(game.player().body.speed(), 50);
    }
    let id = game.place_only_enemy(Species::Hound, (4, 4));
    for actor in game.actors.iter_mut().take(2) {
        for p in actor.body.parts.iter_mut() {
            p.hp = 100_000;
        }
    }
    game.log.clear();
    for _ in 0..n {
        assert!(game.player_act(act(id)));
        assert_eq!(game.state, RunState::Playing);
    }
    game.log.iter().filter(|m| m.starts_with("The hound bites")).count()
}

#[test]
fn attacks_spend_energy_like_steps_so_speed_sets_attack_rate() {
    let attack = |id| Action::Attack { target: id, attack: 0, aim: None };
    // An attack costs one turn, the same as a wait: the hound gets as
    // many bumps in either way.
    let attacking = hound_bumps(false, attack, 40);
    let waiting = hound_bumps(false, |_| Action::Wait, 40);
    // Attacking builds acceptance on the foot and leg, which now raises
    // speed a little, so allow one bump of difference.
    assert!(attacking.abs_diff(waiting) <= 1, "{attacking} vs {waiting}");
    // Hound speed 130 against 110: about 1.2 bumps per player attack.
    assert!((44..=52).contains(&attacking), "{attacking}");
    // A player at speed 50 gets half as many attacks in: the hound
    // bumps about 2.6 times per player attack (130 vs 50).
    let slow = hound_bumps(true, attack, 40);
    assert!((98..=112).contains(&slow), "{slow}");
}

// ---- Damage types ----

#[test]
fn sever_chance_is_a_tenth_of_missing_percent() {
    assert!((sever_chance(4, 10) - 6.0).abs() < 1e-4, "60% missing gives 6%");
    assert_eq!(sever_chance(10, 10), 0.0);
    assert!((sever_chance(0, 10) - 10.0).abs() < 1e-4);
    assert!((sever_chance(-3, 10) - 10.0).abs() < 1e-4);
    assert!((sever_chance(1, 2) - 5.0).abs() < 1e-4);
    assert_eq!(sever_chance(0, 0), 0.0);
}

#[test]
fn blunt_spillover_rounds_up() {
    assert_eq!(blunt_spillover(0), 0);
    assert_eq!(blunt_spillover(1), 1);
    assert_eq!(blunt_spillover(10), 1);
    assert_eq!(blunt_spillover(11), 2);
    assert_eq!(blunt_spillover(25), 3);
}

#[test]
fn points_format_like_the_design() {
    assert_eq!(fmt_points(10.0), "10");
    assert_eq!(fmt_points(2.5), "2.5");
    assert_eq!(fmt_points(0.0), "0");
}

/// Index of the player's first attack of `kind`, if any.
fn attack_of(game: &Game, kind: DamageType) -> Option<usize> {
    game.player().body.attacks().iter().position(|a| a.damage_type == kind)
}

#[test]
fn blunt_hit_spills_onto_the_holder() {
    let mut game = human_game(4);
    let Some(attack) = attack_of(&game, DamageType::Blunt) else { return };
    let (id, _) = still_hound(&mut game);
    let body = &game.actors[1].body;
    let leg = body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
    let torso = body.holder_of(leg).unwrap().0;
    game.actors[1].body.part_mut(leg).unwrap().hp = 100; // survives any hit
    for _ in 0..200 {
        // Read before each swing: a swing redirected onto the torso
        // (a miss on the leg) hurts it too.
        let torso_hp = game.actors[1].body.part(torso).unwrap().hp;
        game.player_act(Action::Attack { target: id, attack, aim: Some(leg) });
        let leg_hp = game.actors[1].body.part(leg).unwrap().hp;
        if leg_hp < 100 {
            let dmg = 100 - leg_hp;
            let now = game.actors[1].body.part(torso).unwrap().hp;
            assert_eq!(torso_hp - now, blunt_spillover(dmg));
            assert!(game.log.iter().any(|m| m.contains(&format!("for {dmg}, +{} to its", blunt_spillover(dmg)))));
            return;
        }
    }
    panic!("never hit the leg");
}

#[test]
fn blunt_hit_on_a_root_torso_spills_nowhere() {
    let mut game = human_game(4);
    let Some(attack) = attack_of(&game, DamageType::Blunt) else { return };
    let (id, _) = still_hound(&mut game);
    // A torso-rooted body (like the player's), standing in for the hound.
    game.actors[1].body = human(game.ids());
    let torso = game.actors[1].body.parts.iter().find(|p| game.actors[1].body.holder_of(p.id).is_none()).unwrap().id;
    assert_eq!(game.actors[1].body.part(torso).unwrap().category(), Category::Structural);
    game.actors[1].body.part_mut(torso).unwrap().hp = 100;
    let others: Vec<i32> = game.actors[1].body.parts.iter().filter(|p| p.id != torso).map(|p| p.hp).collect();
    for _ in 0..200 {
        game.player_act(Action::Attack { target: id, attack, aim: Some(torso) });
        let now = game.actors[1].body.part(torso).unwrap().hp;
        if now < 100 {
            let msg = game.log.last().unwrap();
            assert!(!msg.contains(", +"), "{msg}");
            let rest: Vec<i32> = game.actors[1].body.parts.iter().filter(|p| p.id != torso).map(|p| p.hp).collect();
            assert_eq!(rest, others);
            return;
        }
    }
    panic!("never hit the torso");
}

#[test]
fn blunt_hit_on_a_root_head_takes_the_extra_itself() {
    let mut game = human_game(4);
    let Some(attack) = attack_of(&game, DamageType::Blunt) else { return };
    let (id, head) = still_hound(&mut game);
    game.actors[1].body.part_mut(head).unwrap().hp = 100;
    for _ in 0..200 {
        game.player_act(Action::Attack { target: id, attack, aim: Some(head) });
        let now = game.actors[1].body.part(head).unwrap().hp;
        if now < 100 {
            let msg = game.log.iter().rev().find(|m| m.contains("hound head with")).unwrap();
            let dmg: i32 = msg.split(" for ").nth(1).unwrap().split(',').next().unwrap().parse().unwrap();
            assert_eq!(100 - now, dmg + blunt_spillover(dmg), "{msg}");
            return;
        }
    }
    panic!("never hit the head");
}

#[test]
fn blunt_spillover_can_destroy_the_holder() {
    let mut game = human_game(4);
    let Some(attack) = attack_of(&game, DamageType::Blunt) else { return };
    // Parts falling off a destroyed part may rot into mulch; keep them.
    game.mulch_chance = 0;
    let (id, _) = still_hound(&mut game);
    let body = &game.actors[1].body;
    let paw = body.parts.iter().find(|p| p.category() == Category::Appendage).unwrap().id;
    let leg = body.holder_of(paw).unwrap().0;
    game.actors[1].body.part_mut(paw).unwrap().hp = 100;
    game.actors[1].body.part_mut(leg).unwrap().hp = 1;
    for _ in 0..200 {
        game.player_act(Action::Attack { target: id, attack, aim: Some(paw) });
        if game.actors[1].body.part(leg).is_none() {
            // The leg is destroyed; the paw beyond it drops intact.
            let floor = game.items_at((4, 4));
            assert!(floor.iter().all(|p| p.id != leg));
            assert!(floor.iter().any(|p| p.id == paw && p.hp > 0));
            return;
        }
    }
    panic!("never hit the paw");
}

#[test]
fn sharp_hits_may_sever_and_never_spill() {
    // Find a body with a sharp attack (types come from body.rs).
    let mut game = human_game(8);
    let builders: [fn(&mut IdGen) -> Body; 6] = [human, body::cat, body::crab, body::ape, body::hound, body::rat];
    let mut found = None;
    for build in builders {
        let b = build(game.ids());
        game.set_player_body(b);
        if let Some(a) = attack_of(&game, DamageType::Sharp) {
            found = Some(a);
            break;
        }
    }
    let Some(attack) = found else { return };
    for _ in 0..3000 {
        let (id, _) = still_hound(&mut game);
        let body = &game.actors[1].body;
        let leg = body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
        let torso = body.holder_of(leg).unwrap().0;
        let torso_hp = body.part(torso).unwrap().hp;
        game.actors[1].body.part_mut(leg).unwrap().hp = 1;
        let before = game.log.len();
        game.player_act(Action::Attack { target: id, attack, aim: Some(leg) });
        // Aimed hits can be redirected onto the torso; then the leg is
        // untouched. A hit on the leg must never also hurt the torso.
        let leg_untouched = game.actors[1].body.part(leg).is_some_and(|p| p.hp == 1);
        if !leg_untouched {
            assert_eq!(game.actors[1].body.part(torso).unwrap().hp, torso_hp, "sharp hits don't spill");
        }
        if game.log[before..].iter().any(|m| m.contains("sliced clean off")) {
            assert!(game.actors[1].body.part(leg).is_none());
            assert!(game.items_at((4, 4)).iter().any(|p| p.id == leg));
            return;
        }
        game.floor.clear();
    }
    panic!("a sharp hit on a 1-HP part never severed it");
}

#[test]
fn hits_record_acceptance_events() {
    let mut game = human_game(6);
    let (id, _) = still_hound(&mut game);
    let attack = game.best_attack(game.player(), &game.actors[1]).unwrap();
    let source = game.player().body.attacks()[attack].source;
    // Only meaningful once record_event moves the meter.
    let mut probe = game.player().body.clone();
    probe.record_event(source);
    let before = game.player().body.part(source).unwrap().acceptance;
    if probe.part(source).unwrap().acceptance == before {
        return;
    }
    let torso = game.actors[1].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    game.actors[1].body.part_mut(torso).unwrap().hp = 100;
    for _ in 0..200 {
        game.player_act(Action::Attack { target: id, attack, aim: Some(torso) });
        if game.actors[1].body.part(torso).unwrap().hp < 100 {
            assert!(game.player().body.part(source).unwrap().acceptance > before);
            let mut probe = game.actors[1].body.clone();
            let was = probe.part(torso).unwrap().acceptance;
            probe.record_event(torso);
            if probe.part(torso).unwrap().acceptance != was {
                assert!(was > 0.0, "the hit torso recorded an event");
            }
            return;
        }
    }
    panic!("never hit");
}

// ---- Regeneration extras ----

/// The player's hurt torso after `REGEN_TURNS` waits, as (hp, max).
fn torso_after_regen(extra: Option<&'static body::PartDef>) -> (i32, i32) {
    let mut game = human_game(4);
    let mut b = human(game.ids());
    let torso = find_def(&b, &body::HUMAN_TORSO);
    if let Some(def) = extra {
        // `add` builds a new extra slot on the torso to hold it.
        let part = Part::new(game.ids().next(), def, LimbPos::Lower);
        b.add(part, Some(torso));
    }
    game.set_player_body(b);
    game.actors[0].body.part_mut(torso).unwrap().hp -= 5;
    for _ in 0..REGEN_TURNS {
        game.player_act(Action::Wait);
    }
    let p = game.player().body.part(torso).unwrap();
    (p.hp, p.max_hp())
}

#[test]
fn hound_tongue_adds_to_player_regeneration() {
    let (hp, max) = torso_after_regen(None);
    assert_eq!(hp, max - 4, "1 HP every REGEN_TURNS turns");
    let (hp, max) = torso_after_regen(Some(&body::HOUND_TONGUE));
    assert_eq!(hp, max - 3, "plus 1 from the tongue");
}

#[test]
fn enemies_regenerate_only_through_extras() {
    for (species, bonus) in [(Species::Hound, 1), (Species::Rat, 0)] {
        let mut game = human_game(4);
        let id = game.place_only_enemy(species, (4, 4));
        // Far out of the enemy's reach, so it can't fight.
        let far = (0..game.map.width)
            .flat_map(|x| (0..game.map.height).map(move |y| (x, y)))
            .filter(|p| game.map.is_walkable(p.0, p.1))
            .max_by_key(|p| distance(*p, (4, 4)))
            .unwrap();
        assert!(distance(far, (4, 4)) > 15);
        game.actors[0].pos = far;
        let torso = game.actors[1].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
        game.actors[1].body.part_mut(torso).unwrap().hp -= 3;
        let max = game.actors[1].body.part(torso).unwrap().max_hp();
        while game.actor(id).unwrap().turns < 2 * REGEN_TURNS {
            game.player_act(Action::Wait);
        }
        let a = game.actor(id).unwrap();
        let heals = (a.turns / REGEN_TURNS) as i32;
        assert_eq!(a.body.part(torso).unwrap().hp, max - 3 + bonus * heals, "{}", a.name());
    }
}

// ---- Playtest fixes, 2026-12-11 ----

#[test]
fn human_bump_uses_both_arms_and_one_leg() {
    let mut game = human_game(3);
    let (id, _) = still_hound(&mut game);
    let bump = game.bump_attacks(game.player(), game.actor(id).unwrap());
    let attacks = game.player().body.attacks();
    let verbs: Vec<&str> = bump.iter().map(|i| attacks[*i].verb).collect();
    assert_eq!(verbs.iter().filter(|v| **v == "punch").count(), 2, "{verbs:?}");
    assert_eq!(verbs.iter().filter(|v| **v == "kick").count(), 1, "{verbs:?}");
    assert_eq!(verbs.iter().filter(|v| **v == "headbutt").count(), 1, "{verbs:?}");
    assert_eq!(verbs.len(), 4, "{verbs:?}");
}

#[test]
fn three_lower_limbs_send_one() {
    let mut game = human_game(3);
    let (id, _) = still_hound(&mut game);
    let mut b = human(game.ids());
    // Turn both arms into lower limbs: 4 lower limbs, 2 join.
    let arms: Vec<PartId> = b.parts.iter().filter(|p| std::ptr::eq(p.def, &body::HUMAN_ARM)).map(|p| p.id).collect();
    b.part_mut(arms[0]).unwrap().pos = LimbPos::Lower;
    game.set_player_body(b.clone());
    // 1 upper arm + 3 lower limbs: 1 + 1, plus the headbutt.
    assert_eq!(game.bump_attacks(game.player(), game.actor(id).unwrap()).len(), 3);
    b.part_mut(arms[1]).unwrap().pos = LimbPos::Lower;
    game.set_player_body(b);
    // 0 upper + 4 lower: 2, plus the headbutt.
    assert_eq!(game.bump_attacks(game.player(), game.actor(id).unwrap()).len(), 3);
}

#[test]
fn head_attack_joins_every_bump() {
    // A rat's legs have no feet, so it only bites.
    let mut game = human_game(3);
    let id = game.place_only_enemy(Species::Rat, (4, 4));
    let rat = game.actor(id).unwrap();
    let bump = game.bump_attacks(rat, game.player());
    assert_eq!(bump.len(), 1);
    assert_eq!(rat.body.attacks()[bump[0]].verb, "bite");
}

#[test]
fn each_bump_attack_rolls_its_own_hit() {
    let mut game = human_game(3);
    let (id, _) = still_hound(&mut game);
    for p in game.actors[1].body.parts.iter_mut() {
        p.hp = 1000;
    }
    game.log.clear();
    assert!(game.player_act(Action::Move(1, 0)));
    let rolls =
        game.log.iter().filter(|m| ["You punch", "You kick", "You headbutt"].iter().any(|v| m.starts_with(v))).count();
    assert_eq!(rolls, 4, "{:?}", game.log);
    assert!(game.actor(id).is_some());
}

#[test]
fn destroyed_part_leaves_nothing_and_what_hung_from_it_rolls_for_mulch() {
    for (chance, mulch) in [(100, true), (0, false)] {
        let mut game = human_game(5);
        game.mulch_chance = chance;
        let (_, _) = still_hound(&mut game);
        let body = &game.actors[1].body;
        let paw = body.parts.iter().find(|p| p.category() == Category::Appendage).unwrap().id;
        let leg = body.holder_of(paw).unwrap().0;
        let paw_mulch = body.part(paw).unwrap().mulch_value();
        game.cut(1, leg, "test", Cut::Destroy);
        let floor: Vec<PartId> = game.items_at((4, 4)).iter().map(|p| p.id).collect();
        assert!(!floor.contains(&leg), "the destroyed leg leaves nothing");
        if mulch {
            assert!(floor.is_empty());
            assert_eq!(game.mulch_at((4, 4)), paw_mulch);
            assert!(game.log.iter().any(|m| m.starts_with("1 part falls off: 1 rot into")), "{:?}", game.log);
        } else {
            assert_eq!(floor, vec![paw]);
            assert!(game.mulch_piles.is_empty());
            assert!(
                game.log.iter().any(|m| m == "1 part falls off: 0 rot into 0 mulch, 1 drops intact."),
                "{:?}",
                game.log
            );
        }
    }
}

#[test]
fn severed_parts_always_drop_intact() {
    let mut game = human_game(5);
    game.mulch_chance = 100;
    let (_, _) = still_hound(&mut game);
    let body = &game.actors[1].body;
    let paw = body.parts.iter().find(|p| p.category() == Category::Appendage).unwrap().id;
    let leg = body.holder_of(paw).unwrap().0;
    game.sever(1, leg, "test");
    let mut floor: Vec<PartId> = game.items_at((4, 4)).iter().map(|p| p.id).collect();
    floor.sort();
    let mut want = vec![leg, paw];
    want.sort();
    assert_eq!(floor, want);
    assert!(game.mulch_piles.is_empty());
    assert!(
        game.log.iter().any(|m| m == "The hound's hound leg is severed, taking 1 more part with it!"),
        "{:?}",
        game.log
    );
}

#[test]
fn severing_blow_that_kills_still_drops_the_severed_part() {
    let mut game = human_game(5);
    game.mulch_chance = 100;
    let (_, head) = still_hound(&mut game);
    game.sever(1, head, "test");
    assert_eq!(game.kills, 1);
    let floor: Vec<PartId> = game.items_at((4, 4)).iter().map(|p| p.id).collect();
    assert_eq!(floor, vec![head], "the cut head drops intact, the corpse mulches");
}

#[test]
fn mulching_spares_gives_full_effectiveness_whatever_the_hp() {
    let mut game = human_game(5);
    let mut crab = body::crab(game.ids());
    let mut claw = crab.sever(find_def(&crab, &CRAB_CLAW)).remove(0);
    claw.hp = 1;
    let full = claw.spare_mulch_value();
    assert_eq!(full, (claw.effectiveness()).round() as u32);
    assert!(full > claw.mulch_value());
    game.inventory.push(claw);
    let turns = game.player_turns;
    assert!(game.player_act(Action::MulchPart { source: Source::Inventory(0) }));
    assert_eq!(game.mulch, full);
    assert!(game.inventory.is_empty());
    assert_eq!(game.player_turns, turns + 1);

    // From the floor too, and a 0 HP leftover still gives full value.
    let mut hand = Part::new(game.ids().next(), &HUMAN_HAND, LimbPos::Upper);
    hand.hp = 0;
    let pos = game.player().pos;
    game.floor.push((pos, hand));
    assert!(game.player_act(Action::MulchPart { source: Source::Floor(0) }));
    assert_eq!(game.mulch, full + 30);
    assert!(game.items_at(pos).is_empty());

    // Nothing there: refused, no time passes.
    let turns = game.player_turns;
    assert!(!game.player_act(Action::MulchPart { source: Source::Floor(0) }));
    assert_eq!(game.player_turns, turns);
}

#[test]
fn animals_are_built_head_first() {
    let mut ids = IdGen::default();
    for species in Species::ALL {
        let b = species.body(&mut ids);
        let roots: Vec<&Part> = b.parts.iter().filter(|p| b.holder_of(p.id).is_none()).collect();
        assert_eq!(roots.len(), 1, "{species:?}");
        assert_eq!(roots[0].category(), Category::Head, "{species:?} root");
        // fantastic_b2: the will-o'-wisp is a lone head with no torso.
        let Some(torso) = b.parts.iter().find(|p| p.category() == Category::Structural) else { continue };
        assert_eq!(b.holder_of(torso.id).map(|(h, _)| h), Some(roots[0].id), "{species:?} torso on head");
        assert_eq!(b.distance_to_head(torso.id), 1);
    }
}

#[test]
fn hound_bumps_with_bite_and_two_scratches() {
    let mut game = human_game(3);
    let id = game.place_only_enemy(Species::Hound, (4, 4));
    let hound = game.actor(id).unwrap();
    let attacks = hound.body.attacks();
    let mut verbs: Vec<&str> = game.bump_attacks(hound, game.player()).iter().map(|i| attacks[*i].verb).collect();
    verbs.sort();
    assert_eq!(verbs, vec!["bite", "scratch", "scratch"]);
}

#[test]
fn blunt_hit_on_an_animal_torso_keeps_the_extra() {
    let mut game = human_game(4);
    let Some(attack) = attack_of(&game, DamageType::Blunt) else { return };
    let (id, head) = still_hound(&mut game);
    let torso = game.actors[1].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    game.actors[1].body.part_mut(torso).unwrap().hp = 100;
    let head_hp = game.actors[1].body.part(head).unwrap().hp;
    for _ in 0..200 {
        game.player_act(Action::Attack { target: id, attack, aim: Some(torso) });
        let now = game.actors[1].body.part(torso).unwrap().hp;
        if now < 100 {
            let msg = game
                .log
                .iter()
                .rev()
                .find(|m| m.contains("hound torso with"))
                .unwrap_or_else(|| panic!("{:?}", game.log));
            let dmg: i32 = msg.split(" for ").nth(1).unwrap().split(',').next().unwrap().parse().unwrap();
            assert_eq!(100 - now, dmg + blunt_spillover(dmg), "{msg}");
            assert_eq!(game.actors[1].body.part(head).unwrap().hp, head_hp, "head untouched");
            return;
        }
    }
    panic!("never hit the torso");
}
