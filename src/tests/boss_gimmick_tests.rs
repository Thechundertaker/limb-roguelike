//! Each type's arena (`mapgen::arenas`) and gimmick (`game::boss_gimmicks`).

use super::boss_floor_tests::{at_the_gate, boss_id, gate, phase, walk_in};
use crate::creatures::roster::Group;
use crate::game::boss_floor::{bosses_on_offer, Phase};
use crate::game::boss_gimmicks::{fury, summons, Gimmick};
use crate::game::floors::budgets;
use crate::game::{Action, Cut, Game, Species, Way, DIRECTIONS};
use crate::map::Tile;
use crate::mapgen::colosseum::ARENA;
use crate::mapgen::walk_distances;
use crate::mutate::{species_points, Role};
use crate::save::{decode, encode};
use crate::test_util::{find_seed, index, logged, par_seeds, sturdy_player};

/// On the boss floor at `depth` of the first seed from `from` on that offers
/// a boss of this type.
fn facing(group: Group, from: u64, depth: u32) -> Game {
    find_seed(from..from + 500, |seed| {
        let which = bosses_on_offer(seed, depth).iter().position(|b| b.kind.species.group() == group)?;
        let mut g = Game::new(seed);
        g.enter_floor_as(depth, Way::Boss(which));
        sturdy_player(&mut g);
        Some(g)
    })
}

/// The same, with the gate shut behind the player.
fn fighting(group: Group, from: u64) -> Game {
    let mut g = facing(group, from, 5);
    walk_in(&mut g);
    assert_eq!(phase(&g), Phase::Fighting);
    g
}

/// Let the boss (and everyone else) do nothing while turns go by.
fn hold_still(g: &mut Game) {
    for a in &mut g.actors[1..] {
        a.energy = -1_000_000;
    }
}

fn wait(g: &mut Game, turns: u32) {
    for _ in 0..turns {
        hold_still(g);
        assert!(g.player_act(Action::Wait));
    }
}

fn helpers(g: &Game) -> Vec<Species> {
    let boss = boss_id(g);
    g.actors.iter().filter(|a| a.rules.b2.parent == Some(boss)).filter_map(|a| a.species).collect()
}

// ---- Arenas ----

#[test]
fn every_arena_can_be_walked_and_none_shows_past_its_gate() {
    for group in Group::COUNTED {
        par_seeds(0..12, |n| {
            let mut g = facing(group, n * 40, 5);
            let arena = g.rooms[ARENA];
            let steps = walk_distances(&g.map, gate(&g)[0]);
            for t in arena.tiles() {
                assert!(g.map.index(t).is_some_and(|i| steps[i].is_some()), "{group:?} {n}: {t:?} is cut off");
            }
            at_the_gate(&mut g);
            assert!(arena.tiles().into_iter().all(|t| !g.player_sees(t)), "{group:?} {n}: seen from outside");
        });
    }
}

#[test]
fn bars_go_right_round_a_fighting_pit_but_for_the_way_in() {
    par_seeds(0..12, |n| {
        let g = facing(Group::Mundane, n * 40, 5);
        let (arena, gate) = (g.rooms[ARENA], gate(&g));
        for t in (0..g.map.width).flat_map(|x| (0..g.map.height).map(move |y| (x, y))) {
            let by_gate = gate.iter().any(|w| crate::map::distance(t, *w) <= 2);
            if arena.distance_to(t) == 1 && !by_gate {
                assert_eq!(g.map.tile(t.0, t.1), Tile::Bars, "{n}: {t:?}");
            }
        }
    });
}

#[test]
fn each_type_has_its_own_things_in_the_arena() {
    let count = |group, tile| facing(group, 0, 5).map.tiles_of(tile).len();
    assert_eq!(count(Group::Arthropod, Tile::Egg), crate::mapgen::arenas::EGGS);
    assert!(count(Group::Mundane, Tile::Bars) > 30);
    assert!(count(Group::Undead, Tile::Tomb) >= 8);
    assert!(count(Group::Undead, Tile::Shallow) >= 8);
    assert_eq!(count(Group::Mundane, Tile::Egg), 0);
}

#[test]
fn the_gate_shutting_tells_what_to_look_out_for() {
    for (group, line) in [(Group::Arthropod, "smash it"), (Group::Undead, "One death"), (Group::Mundane, "wilder")] {
        let mut g = facing(group, 0, 5);
        assert!(!logged(&g, line));
        walk_in(&mut g);
        assert!(logged(&g, line), "{group:?}");
    }
}

// ---- Arthropods: the nest ----

#[test]
fn eggs_hatch_one_by_one_once_the_gate_is_shut() {
    let mut g = facing(Group::Arthropod, 0, 5);
    wait(&mut g, summons::HATCH_EVERY * 2);
    assert!(helpers(&g).is_empty(), "nothing hatches before the fight");
    let eggs = g.map.tiles_of(Tile::Egg);
    walk_in(&mut g);
    wait(&mut g, summons::HATCH_EVERY);
    assert_eq!(helpers(&g).len(), 1);
    let left = g.map.tiles_of(Tile::Egg);
    assert_eq!(left.len(), eggs.len() - 1);
    let opened = *eggs.iter().find(|e| !left.contains(e)).expect("an egg hatched");
    assert!(g.map.is_walkable(opened.0, opened.1) && g.rooms[ARENA].contains(opened));
    wait(&mut g, summons::HATCH_EVERY * eggs.len() as u32);
    assert_eq!(helpers(&g).len(), eggs.len(), "no more than there were eggs");
}

#[test]
fn walking_into_an_egg_smashes_it_and_takes_the_turn() {
    let mut g = fighting(Group::Arthropod, 0);
    let mut eggs = g.map.tiles_of(Tile::Egg);
    for n in (0..eggs.len()).rev() {
        let egg = eggs.pop().expect("one more");
        let d = DIRECTIONS.into_iter().find(|d| g.map.is_walkable(egg.0 - d.0, egg.1 - d.1)).expect("a way to it");
        g.actors[0].pos = (egg.0 - d.0, egg.1 - d.1);
        hold_still(&mut g);
        let turn = g.player_turns;
        assert!(g.player_act(Action::Move(d.0, d.1)));
        assert_eq!(g.player_turns, turn + 1);
        assert_eq!(g.map.tile(egg.0, egg.1), Tile::Floor);
        assert!(g.map.tiles_of(Tile::Egg).len() <= n);
        eggs = g.map.tiles_of(Tile::Egg);
        if eggs.is_empty() {
            break;
        }
    }
    let hatched = helpers(&g).len();
    wait(&mut g, summons::HATCH_EVERY * 3);
    assert_eq!(helpers(&g).len(), hatched, "no eggs, no more of them");
}

#[test]
fn a_dead_boss_gets_no_more_help() {
    let mut g = fighting(Group::Arthropod, 0);
    g.test_kill(boss_id(&g), "you");
    assert_eq!(phase(&g), Phase::Over);
    let eggs = g.map.tiles_of(Tile::Egg).len();
    wait(&mut g, summons::HATCH_EVERY * 2);
    assert_eq!(g.map.tiles_of(Tile::Egg).len(), eggs);
}

#[test]
fn helpers_are_cheap_kin_with_a_letter_of_their_own() {
    for group in [Group::Arthropod, Group::Undead] {
        for depth in [5, 10, 20] {
            par_seeds(0..20, |n| {
                let g = facing(group, n * 25, depth);
                let fight = g.boss.as_ref().expect("a boss floor");
                let (Gimmick::Nest { hatchling: s } | Gimmick::Graveyard { dead: s, .. }) = fight.gimmick else {
                    panic!("{group:?} has {:?}", fight.gimmick)
                };
                let boss = g.actor(fight.id).and_then(|a| a.species).expect("a boss");
                assert_eq!(s.group(), group);
                assert_ne!(s.glyph(), boss.glyph());
                assert!(species_points(s) <= budgets(depth).0 * summons::SUMMONED_SHARE, "{} on {depth}", s.name());
            });
        }
    }
}

/// The boss and its helpers go for the player, never for each other.
#[test]
fn a_boss_and_its_helpers_leave_each_other_alone() {
    par_seeds(0..12, |n| {
        for group in [Group::Arthropod, Group::Undead] {
            let mut g = fighting(group, n * 40);
            let boss = boss_id(&g);
            for _ in 0..60 {
                sturdy_player(&mut g);
                g.player_act(Action::Wait);
                let team: Vec<u32> =
                    g.actors.iter().filter(|a| a.id == boss || a.rules.b2.parent == Some(boss)).map(|a| a.id).collect();
                for a in g.actors.iter().filter(|a| team.contains(&a.id)) {
                    assert!(!a.mind.foe.is_some_and(|f| team.contains(&f)), "{group:?} {n}: {} turns", a.name());
                }
            }
        }
    });
}

// ---- Undead: the graveyard ----

#[test]
fn the_dead_climb_out_until_there_are_none_left() {
    let mut g = fighting(Group::Undead, 0);
    wait(&mut g, summons::DEAD_EVERY - 1);
    assert_eq!(helpers(&g).len(), 1);
    wait(&mut g, summons::DEAD_EVERY * (summons::GRAVEYARD_DEAD + 2));
    assert_eq!(helpers(&g).len(), summons::GRAVEYARD_DEAD as usize);
}

#[test]
fn an_undead_boss_rises_once_and_only_then_stays_down() {
    par_seeds(0..20, |n| {
        let mut g = fighting(Group::Undead, n * 25);
        let id = boss_id(&g);
        let kill = |g: &mut Game| {
            while let Some(i) = g.actors.iter().position(|a| a.id == id) {
                let head = g.actors[i].body.parts.iter().find(|p| p.keeps_alive()).map(|p| p.id).expect("alive");
                g.test_cut(id, head, "you", Cut::Destroy);
            }
        };
        let was = g.actor(id).map(|a| a.type_name()).expect("the boss");
        kill(&mut g);
        assert_eq!(phase(&g), Phase::Fighting, "seed {n}");
        assert!(g.boss_lives());
        for _ in 0..20 {
            if g.actor(id).is_none() {
                wait(&mut g, 1);
            }
        }
        assert_eq!(g.actor(id).map(|a| a.type_name()), Some(was), "it is the same mutant that gets up");
        kill(&mut g);
        assert_eq!(phase(&g), Phase::Over, "seed {n}");
    });
}

// ---- Mundane animals: fury ----

#[test]
fn a_beast_gets_faster_and_wilder_with_each_part_it_loses() {
    let mut g = fighting(Group::Mundane, 0);
    let id = boss_id(&g);
    let speed = |g: &Game| g.actor_speed(&g.actors[index(g, id)]);
    for n in 1..=3 {
        let i = index(&g, id);
        let spare = |p: &&crate::body::Part| !p.keeps_alive() && p.slots.iter().all(Option::is_none);
        // One with nothing on it, so that just the one comes off.
        let Some(part) = g.actors[i].body.parts.iter().rev().find(spare).map(|p| p.id) else { break };
        let legs = g.actors[i].body.speed();
        let before = speed(&g);
        g.test_cut(id, part, "you", Cut::Sever);
        let i = index(&g, id);
        assert_eq!(speed(&g) - before, g.actors[i].body.speed() - legs + fury::FURY_SPEED);
        assert_eq!(g.fury_damage(&g.actors[i]), n * fury::FURY_DAMAGE);
        assert!(!g.gimmick_lines(&g.actors[i]).is_empty());
    }
    assert!(logged(&g, "rages"));
}

#[test]
fn fury_has_a_limit_and_is_the_bosss_alone() {
    let mut g = fighting(Group::Mundane, 0);
    let boss = index(&g, boss_id(&g));
    g.boss.as_mut().expect("a boss").gimmick = Gimmick::Fury { lost: 50 };
    assert_eq!(g.fury_damage(&g.actors[boss]), fury::FURY_MOST as i32 * fury::FURY_DAMAGE);
    assert_eq!((g.fury_damage(&g.actors[0]), g.fury_speed(&g.actors[0])), (0, 0));
}

// ---- All of them ----

#[test]
fn gimmicks_survive_a_save() {
    for group in Group::COUNTED {
        let mut g = fighting(group, 0);
        wait(&mut g, 3);
        let back = decode(&encode(&g).expect("saves")).expect("loads");
        let (a, b) = (g.boss.as_ref().expect("a boss"), back.boss.as_ref().expect("a boss"));
        assert_eq!(a.turns, b.turns);
        assert_eq!(format!("{:?}", a.gimmick), format!("{:?}", b.gimmick));
    }
}

#[test]
fn only_boss_floors_have_gimmicks() {
    let mut g = Game::new(3);
    g.enter_floor(4);
    assert!(g.boss.is_none());
    assert!(g.actors.iter().all(|a| g.gimmick_lines(a).is_empty() && a.role != Some(Role::FloorBoss)));
}
