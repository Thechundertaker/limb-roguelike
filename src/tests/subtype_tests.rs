//! Floors for one narrow kind of creature (subtype floors handoff,
//! 2026-12-22): who is placed there, their layouts, and each one's own rule.
//! What holds for every theme (reachable, saved, walked about in) is in
//! `terrain_tests.rs`, and the fallback on a wider group in
//! `single_type_tests.rs`.

use std::collections::{BTreeMap, BTreeSet};

use crate::creatures::roster::Group;
use crate::game::floors::{self, GuardianPlan};
use crate::game::hive::ALARM_TURNS;
use crate::game::statues::WAKE_REACH;
use crate::game::{Action, Game, Species, Temperament, PLAYER_ID};
use crate::map::{distance, Tile};
use crate::mapgen::hive::{CELLS, CELL_SIDES};
use crate::mapgen::{generate, Shape};
use crate::mutate::{Kind, Role};
use crate::rng::Rng;
use crate::save::{decode, encode};
use crate::status::StatusKind;
use crate::test_util::{bare_arena, find_seed, give, index, logged, par_seeds, spawn, spawn_as, toughen};
use crate::theme::{Home, Kin, Set, Theme};

fn subtypes() -> impl Iterator<Item = (Theme, Kin, Group)> {
    Theme::ALL.into_iter().filter_map(|t| match t.home() {
        Home::Kin(kin, g) => Some((t, kin, g)),
        _ => None,
    })
}

fn floor(seed: u64, theme: Theme, depth: u32) -> Game {
    let mut g = Game::new_themed(seed, Some(theme));
    g.enter_floor(depth);
    g
}

/// One sure hit by the actor at `att` on creature `id`.
fn strike(g: &mut Game, att: usize, id: u32) {
    let atk = g.actors[att].body.attacks()[0].clone();
    let def = index(g, id);
    // Toughened: it lives, and armour doesn't stop the blow.
    for _ in 0..40 {
        if g.strike(att, def, &atk, None, 100).is_some_and(|d| d > 0) {
            return;
        }
    }
    panic!("no blow of 40 hurt it");
}

/// Set the player down next to nobody, seeing nobody.
fn alone(g: &mut Game) {
    for a in g.actors.iter_mut().skip(1) {
        a.mind.target = None;
    }
}

// ---- Who lives there ----

/// Only the kind the floor is for or its wider group, whatever the budget.
#[test]
fn slow_only_the_subtype_or_its_group_is_placed() {
    let floors_seen = 16;
    let tally = par_seeds(0..floors_seen, |seed| {
        let mut out: Vec<((&str, u32), usize)> = Vec::new();
        for (theme, kin, group) in subtypes() {
            for depth in [3, 4, 5, 8, 12, 16].into_iter().filter(|d| *d >= theme.first_floor()) {
                let mut g = floor(seed, theme, depth);
                let what = format!("seed {seed} {} floor {depth}", theme.name());
                let cleared = g.actors.iter().find(|a| a.role == Some(Role::Low)).and_then(|a| a.mind.room);
                g.actors.retain(|a| a.id == PLAYER_ID || a.mind.room != cleared);
                g.spawn_backfill();
                let ok = |s: Species| kin.has(s) || s.group() == group;
                for k in &g.kinds {
                    assert!(ok(k.species), "{what}: {}", k.name);
                }
                for a in g.actors.iter().skip(1) {
                    assert!(ok(a.species.unwrap()), "{what}: {}", a.name());
                }
                for role in [Role::Guardian, Role::Loner] {
                    assert!(g.actors.iter().any(|a| a.role == Some(role)), "{what}: no {role:?}");
                }
                out.push(((theme.name(), depth), g.kinds[..6].iter().filter(|k| !kin.has(k.species)).count()));
            }
        }
        out
    });
    let mut sums: BTreeMap<(&str, u32), usize> = BTreeMap::new();
    for (at, n) in tally.into_iter().flatten() {
        *sums.entry(at).or_default() += n;
    }
    for ((name, depth), n) in sums {
        let mean = n as f64 / floors_seen as f64;
        println!("{name} floor {depth}: {mean:.2} of the six main types fill in");
        // The hive's kinds are small: deep down few of them fit (Chig: the
        // wider group fills in).
        assert!(
            mean <= if name == "Hive" && depth > 12 { 5.0 } else { 3.0 },
            "{name} floor {depth}: most of it is the subtype, but {mean:.1} of six aren't"
        );
    }
}

#[test]
fn subtypes_come_once_a_run_and_from_floor_3() {
    for (t, ..) in subtypes() {
        assert_eq!(t.set(), Set::Subtype, "{}", t.name());
        assert_eq!(
            t.first_floor(),
            if matches!(t, Theme::GiantsHall) {
                8
            } else if matches!(t, Theme::DragonHoard) {
                5
            } else {
                3
            },
            "{}",
            t.name()
        );
        for seed in 0..300 {
            assert!(!crate::theme::on_offer(seed, 9, Theme::Halls, &[(3, t)]).contains(&t), "{} again", t.name());
            assert!(
                crate::theme::on_offer(seed, 9, t, &[(8, t)]).iter().all(|o| o.set() != Set::Subtype),
                "never two running"
            );
        }
    }
}

// ---- Hive ----

#[test]
fn a_hive_is_many_small_round_cells() {
    par_seeds(0..100, |seed| {
        let lay = generate(Theme::Hive, &mut Rng::new(seed));
        assert!((CELLS.0..=CELLS.1).contains(&lay.rooms.len()), "seed {seed}: {}", lay.rooms.len());
        assert!(lay.shapes.iter().all(|s| *s == Shape::Circle), "seed {seed}");
        let sides = CELL_SIDES.0..=CELL_SIDES.1;
        assert!(lay.rooms.iter().all(|r| sides.contains(&r.w) && sides.contains(&r.h)), "seed {seed}");
    });
}

/// Chig: one queen or king, the rest workers of her kind, all with seals.
#[test]
fn a_hive_is_ruled_by_one_queen_or_king() {
    let courts = par_seeds(0..40, |seed| {
        let depth = [3, 5, 9, 15][seed as usize % 4];
        let g = floor(seed, Theme::Hive, depth);
        let guardian: Vec<_> = g.actors.iter().filter(|a| a.role == Some(Role::Guardian)).collect();
        let rules =
            |s: Species| matches!(s, Species::GiantAntQueen | Species::GiantBeeQueen | Species::GiantTermiteKing);
        let rulers: Vec<Species> = guardian.iter().filter_map(|a| a.species).filter(|s| rules(*s)).collect();
        assert_eq!(rulers.len(), 1, "seed {seed} floor {depth}");
        assert!((4..=16).contains(&guardian.len()), "seed {seed} floor {depth}: {} in all", guardian.len());
        let last = |s: Species| s.name().split(' ').next_back().unwrap();
        for a in &guardian {
            assert!(a.body.has_seal() && a.mind.room == g.stairs_room, "seed {seed}");
            let s = a.species.unwrap();
            let kind = if rulers[0] == Species::GiantBeeQueen {
                "bee"
            } else if rulers[0] == Species::GiantAntQueen {
                "ant"
            } else {
                "termite"
            };
            assert!(rules(s) || last(s) == kind, "seed {seed}: {} round a {}", s.name(), rulers[0].name());
        }
        // Worth a swarm's budget, all told.
        let worth: f32 = guardian.iter().map(|a| a.points).sum();
        let budget = floors::guardian_budgets(depth).1;
        assert!(worth <= budget + 0.1 && worth > budget * 0.7, "seed {seed} floor {depth}: {worth} of {budget}");
        rulers[0]
    });
    assert_eq!(courts.iter().map(|s| s.name()).collect::<BTreeSet<_>>().len(), 3, "each of the three rules some");
}

/// A room of a hive with a neighbour that has creatures and a room further
/// off with some, all of them common ones.
fn hive_with_neighbours() -> (Game, usize, Vec<usize>) {
    find_seed(0..200, |seed| {
        let g = floor(seed, Theme::Hive, 3);
        let common = |r: usize| {
            let mut here = g.actors.iter().filter(|a| a.mind.room == Some(r)).peekable();
            here.peek().is_some() && here.all(|a| matches!(a.role, Some(Role::Low | Role::Medium)))
        };
        let room =
            (0..g.rooms.len()).find(|r| common(*r) && next_door(&g, *r).iter().filter(|n| common(**n)).count() >= 2)?;
        let near = next_door(&g, room);
        Some((g, room, near))
    })
}

fn next_door(g: &Game, room: usize) -> Vec<usize> {
    let other = |(a, b): &(usize, usize)| if *a == room { Some(*b) } else { (*b == room).then_some(*a) };
    g.rules.hive_doors.iter().filter_map(other).collect()
}

fn called(g: &Game) -> BTreeSet<u32> {
    g.actors.iter().filter(|a| a.rules.alarmed > 0).map(|a| a.id).collect()
}

fn of_rooms(g: &Game, rooms: &[usize]) -> BTreeSet<u32> {
    let guardian = |a: &crate::game::Actor| a.role == Some(Role::Guardian);
    g.actors.iter().filter(|a| a.mind.room.is_some_and(|r| rooms.contains(&r)) && !guardian(a)).map(|a| a.id).collect()
}

#[test]
fn hurting_one_calls_the_rooms_next_door_and_no_further() {
    let (mut g, room, near) = hive_with_neighbours();
    let id = *of_rooms(&g, &[room]).first().unwrap();
    toughen(&mut g);
    strike(&mut g, 0, id);
    let mut rooms = near.clone();
    rooms.push(room);
    assert_eq!(called(&g), of_rooms(&g, &rooms));
    assert!(logged(&g, "the next rooms come running"), "{:?}", g.log);
    // Hurting one that comes calls nobody else (nor does being called).
    let comer = *of_rooms(&g, &[near[0]]).first().or(of_rooms(&g, &[near[1]]).first()).unwrap();
    let before = called(&g);
    strike(&mut g, 0, comer);
    assert_eq!(called(&g), before);
}

#[test]
fn an_alarm_never_spreads_by_itself_and_the_called_come() {
    let (mut g, room, near) = hive_with_neighbours();
    g.actors[0].pos = g.rooms[room].center();
    if let Some(i) = g.actors.iter().skip(1).position(|a| a.pos == g.rooms[room].center()) {
        g.actors.remove(i + 1);
    }
    g.update_fov();
    alone(&mut g);
    let first = *of_rooms(&g, &[room]).first().unwrap_or_else(|| panic!("one is left"));
    strike(&mut g, 0, first);
    let mut rooms = near.clone();
    rooms.push(room);
    let theirs = of_rooms(&g, &rooms);
    let next: BTreeSet<u32> = of_rooms(&g, &near);
    let mut arrived = BTreeSet::new();
    for _ in 0..30 {
        toughen(&mut g);
        g.player_act(Action::Wait);
        assert!(called(&g).is_subset(&theirs), "nobody else was called");
        let me = g.player().pos;
        arrived.extend(g.actors.iter().filter(|a| next.contains(&a.id) && distance(a.pos, me) <= 3).map(|a| a.id));
    }
    assert!(arrived.len() * 3 >= next.len() * 2, "{} of {} came", arrived.len(), next.len());
}

#[test]
fn the_called_give_up_and_only_the_players_blows_call() {
    let (mut g, room, _) = hive_with_neighbours();
    let ids: Vec<u32> = of_rooms(&g, &[room]).into_iter().collect();
    // Another creature's blow calls nobody.
    let far = g.actors.iter().position(|a| a.role == Some(Role::Loner)).unwrap();
    strike(&mut g, far, ids[0]);
    assert!(called(&g).is_empty());
    strike(&mut g, 0, ids[0]);
    assert!(!called(&g).is_empty());
    // They never find the player: walled in, out of sight.
    let at = g.arrival;
    g.actors[0].pos = at;
    for y in -1..=1 {
        for x in -1..=1 {
            if (x, y) != (0, 0) {
                g.map.set(at.0 + x, at.1 + y, Tile::Wall);
            }
        }
    }
    g.actors.retain(|a| a.id == PLAYER_ID || distance(a.pos, at) > 1);
    g.update_fov();
    for _ in 0..ALARM_TURNS * 3 {
        toughen(&mut g);
        g.player_act(Action::Wait);
    }
    assert!(called(&g).is_empty(), "they give up");
}

#[test]
fn hurting_the_guardian_calls_the_next_rooms_but_no_alarm_draws_it_out() {
    let (g, guardian) = find_seed(0..100, |seed| {
        let mut g = floor(seed, Theme::Hive, 3);
        let stairs = g.stairs_room.unwrap();
        let near = next_door(&g, stairs);
        let theirs = of_rooms(&g, &near);
        let from = *theirs.first()?;
        let guardian = g.actors.iter().find(|a| a.role == Some(Role::Guardian)).unwrap().id;
        strike(&mut g, 0, from);
        assert!(g.actors.iter().all(|a| a.role != Some(Role::Guardian) || a.rules.alarmed == 0));
        let mut fresh = floor(seed, Theme::Hive, 3);
        strike(&mut fresh, 0, guardian);
        assert_eq!(called(&fresh), theirs);
        Some((fresh, guardian))
    });
    assert_eq!(g.actor(guardian).unwrap().rules.alarmed, 0);
}

#[test]
fn nobody_is_called_on_other_floors() {
    let mut g = floor(3, Theme::Undergrowth, 3);
    let id = g.actors[1].id;
    strike(&mut g, 0, id);
    assert!(called(&g).is_empty() && g.rules.hive_doors.is_empty());
    let mut g = floor(3, Theme::Hive, 3);
    assert!(!g.rules.hive_doors.is_empty());
    g.only_theme = Some(Theme::Halls);
    g.enter_floor(4);
    assert!(g.rules.hive_doors.is_empty(), "the next floor is no hive");
}

// ---- Aerie ----

#[test]
fn nearly_every_room_of_an_aerie_has_a_chasm() {
    let shares = par_seeds(0..100, |seed| {
        let lay = generate(Theme::Aerie, &mut Rng::new(seed));
        let has = |r: &crate::map::Room| r.tiles().iter().any(|t| lay.map.tile(t.0, t.1) == Tile::Chasm);
        lay.rooms.iter().filter(|r| has(r)).count() as f64 / lay.rooms.len() as f64
    });
    let mean = shares.iter().sum::<f64>() / shares.len() as f64;
    println!("{:.0}% of rooms", 100.0 * mean);
    assert!(mean > 0.65, "{mean}: but for the stairs room and two dead ends");
}

/// Chig: the loner starts out over a chasm, one that flies at its size.
#[test]
fn the_loner_of_an_aerie_waits_over_a_chasm_and_comes() {
    let out = par_seeds(0..60, |seed| {
        let mut g = floor(seed, Theme::Aerie, [3, 5, 8, 14][seed as usize % 4]);
        let loner = g.actors.iter().position(|a| a.role == Some(Role::Loner)).unwrap();
        let (id, at) = (g.actors[loner].id, g.actors[loner].pos);
        let over = g.map.tile(at.0, at.1) == Tile::Chasm;
        assert_eq!(over, g.actors[loner].body.moves().flies, "seed {seed}: on the ground only if it can't fly");
        assert_eq!(over, g.actors[loner].rules.perched);
        if !over {
            return (false, false);
        }
        // A thief goes for loot from wherever it is.
        if g.actors[loner].body.has_thieving_crop() {
            return (true, true);
        }
        // Nobody near: it stays where it is.
        g.actors.retain(|a| a.id == PLAYER_ID || a.id == id);
        g.update_fov();
        if g.player_sees(at) || g.sees(1, g.player().pos) {
            return (true, false);
        }
        for _ in 0..15 {
            toughen(&mut g);
            g.player_act(Action::Wait);
            assert_eq!(g.actor(id).unwrap().pos, at, "seed {seed}: {}", g.actor(id).unwrap().name());
        }
        // The player comes into its sight.
        let room = g.actor(id).unwrap().mind.room.unwrap();
        let sight = g.actor_vision(g.actor(id).unwrap());
        let ledge = |t: &(i32, i32)| {
            g.map.tile(t.0, t.1) == Tile::Floor && distance(*t, at) <= sight.min(6) && g.map.line_of_sight(*t, at)
        };
        let Some(me) = g.rooms[room].tiles().into_iter().find(ledge) else { return (true, false) };
        g.actors[0].pos = me;
        g.update_fov();
        for _ in 0..6 {
            toughen(&mut g);
            g.player_act(Action::Wait);
        }
        (true, g.actor(id).is_none_or(|a| a.pos != at && !a.rules.perched))
    });
    let (over, came) = (out.iter().filter(|o| o.0).count(), out.iter().filter(|o| o.1).count());
    println!("{over} of 60 over a chasm, {came} came");
    assert!(over >= 55, "{over} of 60 start over a chasm");
    assert!(came * 10 >= over * 7, "{came} of {over} came");
}

// ---- Workshop ----

#[test]
fn the_workshop_has_rows_of_pillars_in_square_rooms() {
    par_seeds(0..60, |seed| {
        let lay = generate(Theme::Workshop, &mut Rng::new(seed));
        assert!(lay.shapes.iter().all(|s| *s == Shape::Rect), "seed {seed}");
        let pillars = |r: &crate::map::Room| r.w * r.h - r.area();
        let with = lay.rooms.iter().filter(|r| pillars(r) > 0).count();
        assert!(with * 10 >= lay.rooms.len() * 8, "seed {seed}: {with} of {}", lay.rooms.len());
    });
}

/// A hall with statues at `at`.
fn statues(me: (i32, i32), at: &[(i32, i32)]) -> (Game, Vec<u32>) {
    let mut g = bare_arena(1, me);
    let ids = at
        .iter()
        .map(|p| {
            let i = spawn_as(&mut g, Species::Scarecrow, *p, Temperament::Aggressive);
            g.actors[i].rules.statue = true;
            g.actors[i].id
        })
        .collect();
    (g, ids)
}

fn still(g: &Game, id: u32) -> bool {
    g.actor(id).unwrap().rules.statue
}

#[test]
fn constructs_stand_still_and_the_rest_are_awake() {
    let seen = par_seeds(0..30, |seed| {
        let mut g = floor(seed, Theme::Workshop, 3);
        let Home::Kin(kin, _) = Theme::Workshop.home() else { panic!() };
        let mut n = 0;
        for a in g.actors.iter().skip(1) {
            let common = matches!(a.role, Some(Role::Low | Role::Medium));
            assert_eq!(a.rules.statue, common && kin.has(a.species.unwrap()), "seed {seed}: {}", a.name());
            n += a.rules.statue as usize;
        }
        let was: Vec<_> = g.actors.iter().filter(|a| a.rules.statue).map(|a| (a.id, a.pos)).collect();
        // Saved in the middle of standing still.
        let mut g2 = decode(&encode(&g).unwrap()).unwrap();
        for g in [&mut g, &mut g2] {
            for _ in 0..25 {
                toughen(g);
                g.player_act(Action::Wait);
            }
            for (id, pos) in &was {
                let Some(a) = g.actor(*id) else { continue };
                assert!(!a.rules.statue || a.pos == *pos, "seed {seed}");
            }
            let left = g.actors.iter().filter(|a| a.rules.statue).count();
            assert!(left * 10 >= was.len() * 7, "seed {seed}: {left} of {} still stand", was.len());
        }
        n
    });
    assert!(seen.iter().sum::<usize>() > 300);
}

#[test]
fn a_statue_wakes_within_three_tiles_in_plain_sight() {
    let (mut g, ids) = statues((3, 4), &[(3 + WAKE_REACH + 1, 4), (12, 4)]);
    for _ in 0..5 {
        g.player_act(Action::Wait);
    }
    assert!(still(&g, ids[0]));
    // Behind a wall it doesn't notice.
    let mut behind = statues((3, 4), &[(5, 4)]).0;
    for y in 1..behind.map.height - 1 {
        behind.map.set(4, y, Tile::Wall);
    }
    behind.player_act(Action::Wait);
    assert!(behind.actors[1].rules.statue);
    g.player_act(Action::Move(1, 0));
    g.player_act(Action::Wait);
    assert!(!still(&g, ids[0]) && still(&g, ids[1]));
    assert!(logged(&g, "comes to life!"), "{:?}", g.log);
}

#[test]
fn a_hit_wakes_those_within_three_tiles_of_it() {
    let (mut g, ids) = statues((2, 4), &[(8, 4), (8 + WAKE_REACH, 4), (8 + WAKE_REACH + 1, 4)]);
    toughen(&mut g);
    strike(&mut g, 0, ids[0]);
    assert_eq!(ids.iter().map(|id| still(&g, *id)).collect::<Vec<_>>(), [false, false, true]);
    // Killed at a blow, it still wakes the others.
    let (mut g, ids) = statues((2, 4), &[(8, 4), (9, 4)]);
    let i = index(&g, ids[0]);
    for p in g.actors[i].body.parts.iter_mut() {
        p.hp = 1;
    }
    while g.actor(ids[0]).is_some() {
        strike(&mut g, 0, ids[0]);
    }
    assert!(!still(&g, ids[1]));
    // So does what burns or gasses it, on its own turn.
    let (mut g, ids) = statues((2, 4), &[(9, 4)]);
    let i = index(&g, ids[0]);
    g.actors[i].body.parts[0].hp -= 1;
    for _ in 0..3 {
        g.player_act(Action::Wait);
    }
    assert!(!still(&g, ids[0]));
}

#[test]
fn other_creatures_take_a_statue_for_one() {
    let (mut g, ids) = statues((2, 2), &[(12, 5)]);
    let w = spawn(&mut g, Species::Wolf, (13, 5));
    // It can't get at the player, and hunts everything it knows of.
    let wolf = g.actors[w].id;
    g.actors[w].mind.home = (13, 5);
    for y in 1..g.map.height - 1 {
        g.map.set(7, y, Tile::Wall);
    }
    let hp = |g: &Game| g.actor(ids[0]).unwrap().body.parts.iter().map(|p| p.hp).sum::<i32>();
    let before = hp(&g);
    for _ in 0..30 {
        g.player_act(Action::Wait);
        assert_ne!(g.actor(wolf).unwrap().mind.target, Some(ids[0]));
    }
    assert!(still(&g, ids[0]) && hp(&g) == before);
}

// ---- Haunt ----

/// Chig: everyone sees 2 tiles less far, you included, never less than 1.
#[test]
fn it_is_dark_in_a_haunt() {
    let mut g = bare_arena(1, (3, 7));
    let i = spawn(&mut g, Species::Wolf, (20, 7));
    let light = (g.actor_vision(g.player()), g.actor_vision(&g.actors[i]));
    let all =
        |g: &Game| (0..g.map.height * g.map.width).map(|i| (i % g.map.width, i / g.map.width)).collect::<Vec<_>>();
    let edge = all(&g).into_iter().find(|t| distance(*t, (3, 7)) == light.0 && g.player_sees(*t));
    let edge = edge.expect("as far as the player sees");
    g.theme = Theme::Haunt;
    assert_eq!((g.actor_vision(g.player()), g.actor_vision(&g.actors[i])), (light.0 - 2, light.1 - 2));
    assert!(!g.player_sees(edge) && g.player_sees((4, 7)));
    give(&mut g, 0, StatusKind::Blinded, 50, 5);
    assert_eq!(g.actor_vision(g.player()), 1);
    // On a real floor the view and what the stairs show follow it.
    let mut g = floor(4, Theme::Haunt, 3);
    let range = g.actor_vision(g.player());
    let me = g.player().pos;
    assert!(range == (g.player().body.vision() - 2).max(1));
    g.update_fov();
    for (x, y) in (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| (x, y))) {
        assert!(!g.player_sees((x, y)) || distance(me, (x, y)) <= range);
        assert_eq!(g.in_view((x, y)), g.player_sees((x, y)) || g.stairs_show((x, y)));
    }
}

/// The run screen and the vault guard know the hive's court too.
#[test]
fn a_court_keeps_letters_of_its_own_where_it_can() {
    let mut shared = 0;
    for seed in 0..200 {
        let mut rng = Rng::new(seed);
        let depth = 3 + seed as u32 % 10;
        let kinds = floors::roll_kinds(Theme::Hive, depth, &mut rng);
        let GuardianPlan::Court(ruler, worker, n) = floors::roll_guardian(Theme::Hive, &kinds, depth, &mut rng) else {
            panic!("a court")
        };
        assert!(n >= 3 && ruler.species != worker.species, "{n} workers");
        let clash = |k: &Kind| kinds.iter().any(|o| o.species != k.species && o.letter() == k.letter());
        shared += (clash(&ruler) || clash(&worker)) as usize;
    }
    println!("{shared} of 200 courts share a letter");
    assert!(shared <= 60, "{shared}");
}
