//! Each type's arena (`mapgen::arenas`) and gimmick (`game::boss_gimmicks`).

use super::boss_floor_tests::{at_the_gate, boss_id, gate, phase, walk_in};
use crate::creatures::{effects_d1::MOLE_DIGGING_CLAW, roster::Group};
use crate::game::boss_floor::{bosses_on_offer, Phase};
use crate::game::boss_gimmicks::{fury, plates, racks, springs, summons, Gimmick};
use crate::game::floors::budgets;
use crate::game::{Action, Cut, Game, Species, Way, DIRECTIONS};
use crate::map::Tile;
use crate::mapgen::colosseum::ARENA;
use crate::mapgen::walk_distances;
use crate::mutate::{species_points, Role};
use crate::save::{decode, encode};
use crate::status::StatusKind;
use crate::test_util::{find_seed, give, graft, index, logged, par_seeds, sturdy_player};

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
                let reached = g.map.index(t).is_some_and(|i| steps[i].is_some());
                assert!(reached || !g.map.is_walkable(t.0, t.1), "{group:?} {n}: {t:?} is cut off");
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
    assert_eq!(count(Group::MythicBeast, Tile::Spring), 3);
    assert!(count(Group::MythicBeast, Tile::Tree) >= 12);
    assert_eq!(count(Group::Humanoid, Tile::StockedRack), crate::mapgen::arenas::RACKS);
    assert_eq!(count(Group::Oddity, Tile::Plate), 6);
    assert!(count(Group::Dinosaur, Tile::Pillar) >= 6);
    assert!(count(Group::Dinosaur, Tile::Bone) >= 1);
    assert!(count(Group::Serpent, Tile::Chasm) + count(Group::Serpent, Tile::Deep) >= 20);
}

#[test]
fn the_gate_shutting_tells_what_to_look_out_for() {
    for (group, line) in [
        (Group::Arthropod, "smash it"),
        (Group::Undead, "One death"),
        (Group::Mundane, "wilder"),
        (Group::MythicBeast, "bathe"),
        (Group::Humanoid, "clear it"),
        (Group::Oddity, "that is lit"),
        (Group::Dinosaur, "charge"),
        (Group::Serpent, "breathes in"),
        (Group::Celestial, "light up"),
    ] {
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

// ---- Blows marked a turn ahead: dinosaurs, serpents, celestials ----

const MARKERS: [Group; 3] = [Group::Dinosaur, Group::Serpent, Group::Celestial];

fn marked(g: &Game) -> Option<Vec<(i32, i32)>> {
    g.boss.as_ref().and_then(|b| b.mark.as_ref()).map(|m| m.tiles.clone())
}

/// A tough player and the boss, still and `apart` tiles from each other in
/// the middle row of an arena with nothing in it, with a blow due.
fn face_to_face(group: Group, from: u64, apart: i32) -> Game {
    let mut g = fighting(group, from);
    for t in g.rooms[ARENA].tiles() {
        if g.map.tile(t.0, t.1) != Tile::Stairs {
            g.map.set(t.0, t.1, Tile::Floor);
        }
    }
    let r = g.rooms[ARENA];
    let mid = (r.x + r.w / 2, r.y + r.h / 2);
    let boss = index(&g, boss_id(&g));
    g.actors[0].pos = mid;
    g.actors[boss].pos = (mid.0 + apart, mid.1);
    let fight = g.boss.as_mut().expect("a boss");
    fight.mark = None;
    if let Gimmick::Marks { ready, .. } = &mut fight.gimmick {
        *ready = 0;
    }
    g.update_fov();
    g.log.clear();
    g
}

fn hp(g: &Game) -> i32 {
    g.actors[0].body.parts.iter().map(|p| p.hp).sum()
}

/// Off the marks with one step, or none.
fn dodge(g: &mut Game) {
    let tiles = marked(g).expect("marks");
    let me = g.actors[0].pos;
    if tiles.contains(&me) {
        let safe = |d: &(i32, i32)| {
            let t = (me.0 + d.0, me.1 + d.1);
            !tiles.contains(&t) && g.map.is_walkable(t.0, t.1) && g.actor_at(t).is_none()
        };
        let d = DIRECTIONS.into_iter().find(safe).expect("a safe tile a step away");
        hold_still(g);
        assert!(g.player_act(Action::Move(d.0, d.1)), "{:?}", g.log.last());
    } else {
        wait(g, 1);
    }
}

#[test]
fn a_marked_blow_falls_a_turn_later_on_whoever_stays() {
    for group in MARKERS {
        let mut hurt = 0;
        for n in 0..6 {
            let mut g = face_to_face(group, n * 40, 4);
            let before = hp(&g);
            wait(&mut g, 1);
            let tiles = marked(&g).expect("marked");
            assert_eq!(hp(&g), before, "{group:?}: only a mark so far");
            assert!(g.blow_marks().is_some_and(|(_, seen)| !seen.is_empty()));
            let hit = tiles.contains(&g.actors[0].pos);
            assert!(hit || group == Group::Celestial);
            wait(&mut g, 1);
            assert!(marked(&g).is_none(), "{group:?}: it has fallen");
            if hit {
                hurt += (hp(&g) < before) as i32;
            } else {
                assert_eq!(hp(&g), before);
            }
        }
        assert!(hurt >= 3, "{group:?} hurt {hurt} of 6");
    }
}

/// On the arenas as they are, with everything in them.
#[test]
fn every_marked_blow_can_be_dodged() {
    for group in MARKERS {
        par_seeds(0..10, |n| {
            let mut g = fighting(group, n * 40);
            let mut dodged = 0;
            for _ in 0..100 {
                // Held still, a stunned boss would never come round.
                let boss = index(&g, boss_id(&g));
                g.actors[boss].status = Default::default();
                g.actors[0].status = Default::default();
                if marked(&g).is_some() {
                    let before = hp(&g);
                    dodge(&mut g);
                    assert_eq!(hp(&g), before, "{group:?} {n}: {:?}", g.log.last());
                    dodged += 1;
                } else {
                    // From place to place, so that every shape comes up.
                    let d = DIRECTIONS[dodged % 8];
                    hold_still(&mut g);
                    if !g.player_act(Action::Move(d.0, d.1)) {
                        wait(&mut g, 1);
                    }
                }
            }
            assert!(dodged >= 5 || group == Group::Serpent, "{group:?} {n}: {dodged} blows");
        });
    }
}

#[test]
fn a_dinosaur_that_misses_you_runs_into_the_wall_and_is_stunned() {
    let mut g = face_to_face(Group::Dinosaur, 0, 5);
    let id = boss_id(&g);
    wait(&mut g, 1);
    let lane = marked(&g).expect("a charge");
    dodge(&mut g);
    let boss = &g.actors[index(&g, id)];
    assert!(boss.status.has(StatusKind::Stun), "{:?}", g.log.last());
    assert_eq!(boss.pos, lane[lane.len() - 2], "right by the wall");
    assert!(logged(&g, "runs into the wall"));
}

#[test]
fn a_charge_knocks_you_back_and_breaks_pillars_and_bones() {
    let mut g = face_to_face(Group::Dinosaur, 0, 5);
    let me = g.actors[0].pos;
    wait(&mut g, 2);
    assert_eq!(g.actors[0].pos, (me.0 - 2, me.1), "knocked back");
    for tile in [Tile::Pillar, Tile::Bone] {
        let mut g = face_to_face(Group::Dinosaur, 0, 5);
        let (me, id) = (g.actors[0].pos, boss_id(&g));
        let at = (me.0 + 2, me.1);
        g.map.set(at.0, at.1, tile);
        g.rooms[ARENA].remove(at);
        let before = hp(&g);
        wait(&mut g, 2);
        assert_eq!(g.map.tile(at.0, at.1), Tile::Floor);
        assert!(g.rooms[ARENA].contains(at), "the boss may walk there now");
        assert_eq!(hp(&g), before, "it stopped there");
        assert!(!g.actors[index(&g, id)].status.has(StatusKind::Stun));
    }
}

#[test]
fn a_boss_that_is_stunned_or_pushed_loses_its_charge_and_its_breath() {
    for group in [Group::Dinosaur, Group::Serpent] {
        for pushed in [false, true] {
            let mut g = face_to_face(group, 0, 4);
            let boss = index(&g, boss_id(&g));
            wait(&mut g, 1);
            assert!(marked(&g).is_some());
            let before = hp(&g);
            if pushed {
                g.actors[boss].pos.0 += 1;
            } else {
                give(&mut g, boss, StatusKind::Stun, 1, 3);
            }
            wait(&mut g, 1);
            assert_eq!(hp(&g), before, "{group:?}");
            assert!(logged(&g, "comes to nothing"));
        }
    }
}

#[test]
fn a_boss_that_can_burrow_does_not_dig_in_during_its_fight() {
    for shut in [false, true] {
        let mut g = if shut { fighting(Group::Dinosaur, 0) } else { facing(Group::Dinosaur, 0, 5) };
        let boss = index(&g, boss_id(&g));
        g.actors[boss].rules.b2.buried = false;
        graft(&mut g, boss, &MOLE_DIGGING_CLAW, None);
        // Walled in, nobody sees it.
        let at = g.actors[boss].pos;
        for d in DIRECTIONS {
            g.map.set(at.0 + d.0, at.1 + d.1, Tile::Wall);
        }
        g.test_b2_enemy_act(boss);
        assert_eq!(g.actors[boss].rules.b2.buried, !shut);
    }
}

#[test]
fn a_dug_in_boss_does_not_charge_or_breathe() {
    for group in [Group::Dinosaur, Group::Serpent] {
        let mut g = face_to_face(group, 0, 4);
        let boss = index(&g, boss_id(&g));
        g.actors[boss].rules.b2.buried = true;
        wait(&mut g, 2);
        assert!(marked(&g).is_none(), "{group:?}");
    }
}

#[test]
fn a_boss_does_nothing_else_while_it_readies_its_blow() {
    for group in [Group::Dinosaur, Group::Serpent] {
        let mut g = face_to_face(group, 0, 4);
        let boss = index(&g, boss_id(&g));
        let from = g.actors[boss].pos;
        // With all the turns it could want once the marks are up.
        g.actors[boss].energy = 1000;
        assert!(g.player_act(Action::Wait));
        assert!(g.actors[boss].energy < 1000, "it had turns");
        assert_eq!(g.actors[boss].pos, from);
        assert!(marked(&g).is_some());
    }
}

#[test]
fn breath_stops_at_pillars() {
    let mut g = face_to_face(Group::Serpent, 0, 4);
    let me = g.actors[0].pos;
    g.map.set(me.0 + 1, me.1, Tile::Wall);
    g.update_fov();
    wait(&mut g, 3);
    assert!(marked(&g).is_none(), "it can't see you, so it doesn't breathe at you");
}

#[test]
fn a_dead_boss_leaves_no_marks() {
    for group in MARKERS {
        let mut g = face_to_face(group, 0, 4);
        wait(&mut g, 1);
        assert!(g.blow_marks().is_some());
        let before = hp(&g);
        g.test_kill(boss_id(&g), "you");
        assert!(g.blow_marks().is_none());
        wait(&mut g, 3);
        assert_eq!(hp(&g), before);
    }
}

#[test]
fn marks_survive_a_save() {
    for group in MARKERS {
        let mut g = face_to_face(group, 0, 4);
        wait(&mut g, 1);
        let back = decode(&encode(&g).expect("saves")).expect("loads");
        assert_eq!(marked(&back), marked(&g));
    }
}

/// So that somebody with nothing but blows can get at it.
#[test]
fn bosses_keep_to_the_ground() {
    par_seeds(0..12, |n| {
        let g = facing(Group::Serpent, n * 40, 5);
        let boss = g.actor(boss_id(&g)).expect("the boss");
        assert_eq!(g.moves(boss), crate::map::Moves::ON_FOOT);
        assert!(g.map.is_walkable(boss.pos.0, boss.pos.1));
    });
}

// ---- Mythic beasts: springs ----

fn springs(g: &Game) -> usize {
    g.map.tiles_of(Tile::Spring).len()
}

fn hurt_all(g: &mut Game, idx: usize, percent: i32) {
    for p in &mut g.actors[idx].body.parts {
        p.hp = (p.max_hp() * percent / 100).max(1);
    }
}

#[test]
fn a_badly_hurt_beast_bathes_and_the_spring_runs_dry() {
    par_seeds(0..10, |n| {
        for (percent, bathes) in [(100, false), (90, false), (springs::BATHE_BELOW - 15, true)] {
            let mut g = fighting(Group::MythicBeast, n * 40);
            let id = boss_id(&g);
            let boss = index(&g, id);
            let spring = g.map.tiles_of(Tile::Spring)[1];
            g.actors[boss].pos = (spring.0 + 1, spring.1);
            hurt_all(&mut g, boss, percent);
            let before: i32 = g.actors[boss].body.parts.iter().map(|p| p.hp).sum();
            assert_eq!(g.test_boss_gimmick_turn(boss), bathes, "{n}: at {percent}%");
            if bathes {
                assert_eq!(g.actors[boss].pos, spring);
                wait(&mut g, 1);
                assert_eq!(springs(&g), 2, "{n}: it is dry");
                let after: i32 = g.actors[index(&g, id)].body.parts.iter().map(|p| p.hp).sum();
                assert!(after > before, "{n}: healed");
            }
        }
    });
}

#[test]
fn stepping_into_a_spring_drains_it_even_unhurt() {
    let mut g = fighting(Group::MythicBeast, 0);
    let spring = g.map.tiles_of(Tile::Spring)[0];
    g.actors[0].pos = (spring.0 - 1, spring.1);
    for p in &mut g.actors[0].body.parts {
        p.hp = p.max_hp();
    }
    hold_still(&mut g);
    assert!(g.player_act(Action::Move(1, 0)));
    assert_eq!((springs(&g), g.map.tile(spring.0, spring.1)), (2, Tile::Shallow));
    assert!(logged(&g, "runs dry"));
    // With none left the hurt boss fights on.
    for t in g.map.tiles_of(Tile::Spring) {
        g.map.set(t.0, t.1, Tile::Shallow);
    }
    let boss = index(&g, boss_id(&g));
    hurt_all(&mut g, boss, 20);
    assert!(!g.test_boss_gimmick_turn(boss));
}

// ---- Humanoids: weapon racks ----

fn racks(g: &Game) -> Vec<racks::Rack> {
    match &g.boss.as_ref().expect("a boss floor").gimmick {
        Gimmick::Racks { racks, .. } => racks.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn racks_hold_weapons_and_launchers_turn_about() {
    par_seeds(0..10, |n| {
        let g = facing(Group::Humanoid, n * 40, 5);
        for (i, r) in racks(&g).iter().enumerate() {
            assert_eq!(g.map.tile(r.at.0, r.at.1), Tile::StockedRack);
            assert_eq!(r.holds[0].launcher().is_some(), i % 2 == 1);
            assert_eq!(r.holds.len(), 1 + i % 2, "a launcher has its ammo");
            assert!(r.holds.iter().all(|h| !h.roll.cursed) || !r.suits);
            assert!(g.crossing_note(r.at).is_some_and(|t| t.contains(&r.holds[0].label())));
        }
    });
}

#[test]
fn a_boss_takes_a_launcher_from_afar_and_a_weapon_up_close() {
    let used = par_seeds(0..16, |n| {
        let mut used = 0;
        for launcher in [true, false] {
            let mut g = fighting(Group::Humanoid, n * 40);
            let boss = index(&g, boss_id(&g));
            // Empty hands, so that it wants what the rack has.
            for held in g.actors[boss].body.grips.iter().map(|x| x.gear.id).collect::<Vec<_>>() {
                g.actors[boss].body.release(held);
            }
            let rack = racks(&g).into_iter().find(|r| r.holds[0].launcher().is_some() == launcher && r.suits);
            let Some(rack) = rack else { continue };
            let weapon = rack.holds[0].id;
            g.actors[boss].pos = (rack.at.0 + 1, rack.at.1);
            g.actors[0].pos = (rack.at.0 + if launcher { 8 } else { 3 }, rack.at.1);
            if !g.map.is_walkable(g.actors[0].pos.0, g.actors[0].pos.1) {
                g.actors[0].pos.0 = rack.at.0 - if launcher { 8 } else { 1 };
            }
            assert!(g.test_boss_gimmick_turn(boss), "{n}");
            assert!(g.actors[boss].body.grips.iter().any(|x| x.gear.id == weapon), "{n}: {:?}", g.log.last());
            assert_eq!(g.map.tile(rack.at.0, rack.at.1), Tile::Rack, "{n}: cleared");
            assert!(!g.test_boss_gimmick_turn(boss), "{n}: not twice");
            used += 1;
        }
        used
    });
    assert!(used.iter().sum::<usize>() >= 16, "{used:?}");
}

#[test]
fn walking_into_a_rack_clears_it_for_you() {
    let mut g = fighting(Group::Humanoid, 0);
    let all = racks(&g);
    for (i, rack) in all.iter().enumerate() {
        g.actors[0].pos = (rack.at.0 + 1, rack.at.1);
        hold_still(&mut g);
        assert!(g.player_act(Action::Move(-1, 0)), "{:?}", g.log.last());
        assert_eq!(g.map.tile(rack.at.0, rack.at.1), Tile::Rack);
        let id = rack.holds[0].id;
        assert!(g.gear.iter().chain(g.floor_gear.iter().map(|(_, x)| x)).any(|x| x.id == id), "rack {i}");
        assert!(g.crossing_note(rack.at).is_none());
        hold_still(&mut g);
        assert!(!g.player_act(Action::Move(-1, 0)), "an empty rack is only in the way");
    }
    let boss = index(&g, boss_id(&g));
    assert!(!g.test_boss_gimmick_turn(boss), "nothing left for it");
}

// ---- Oddities: plates ----

#[test]
fn an_oddity_turns_to_the_lit_plates_element_and_keeps_its_wounds() {
    par_seeds(0..16, |n| {
        let mut g = fighting(Group::Oddity, n * 40);
        let id = boss_id(&g);
        let given = g.actor(id).and_then(|a| a.given).expect("a name").0;
        let boss = index(&g, id);
        hurt_all(&mut g, boss, 60);
        let mut seen = Vec::new();
        for _ in 0..6 {
            let Gimmick::Plates { plates, next } = &g.boss.as_ref().expect("a boss").gimmick else { panic!() };
            let (at, e) = plates[*next];
            assert_eq!(g.map.tile(at.0, at.1), Tile::Plate);
            let a = &g.actors[index(&g, id)];
            let (parts, max) = (a.body.parts.len(), a.body.parts.iter().map(|p| p.max_hp()).sum::<i32>());
            let turns = g.boss.as_ref().map_or(0, |b| b.turns);
            g.actors[0].pos = g.rooms[ARENA].center();
            wait(&mut g, plates::TURN_EVERY - turns % plates::TURN_EVERY);
            let a = &g.actors[index(&g, id)];
            assert_eq!((a.body.parts.len(), a.body.parts.iter().map(|p| p.max_hp()).sum::<i32>()), (parts, max));
            assert!(a.body.parts.iter().any(|p| p.hp < p.max_hp()), "{n}: still hurt");
            assert!(a.body.parts.iter().any(|p| p.def.element == Some(e)), "{n}: {e:?}");
            assert!(a.name().ends_with(given), "{n}: {}", a.name());
            seen.push(e);
        }
        seen.sort_by_key(|e| e.name());
        seen.dedup();
        assert_eq!(seen.len(), 6, "{n}: every element comes round");
    });
}

#[test]
fn a_changed_oddity_survives_a_save() {
    let mut g = fighting(Group::Oddity, 0);
    wait(&mut g, plates::TURN_EVERY);
    let back = decode(&encode(&g).expect("saves")).expect("loads");
    let elements = |g: &Game| -> Vec<_> {
        g.actor(boss_id(g)).expect("the boss").body.parts.iter().map(|p| (p.def.element, p.hp)).collect()
    };
    assert_eq!(elements(&back), elements(&g));
    assert_eq!(back.actor(boss_id(&g)).map(|a| a.name()), g.actor(boss_id(&g)).map(|a| a.name()));
}
