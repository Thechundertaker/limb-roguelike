//! Floors where only one creature group lives (single-type floors handoff,
//! 2026-12-22): who is placed there, their layouts, and each one's own rule.
//! What the stairs offer is tested in `theme.rs`, and what holds for every
//! theme (reachable, saved, walked about in) in `terrain_tests.rs`.

use std::collections::BTreeSet;

use crate::body;
use crate::creatures::roster::Group;
use crate::game::floors::{self, GuardianPlan, MAIN_KINDS};
use crate::game::grips_and_rising::RISE_TURNS;
use crate::game::second_life::SECOND_LIFE_CHANCE;
use crate::game::{Action, Cut, Game, Species, Temperament, DIRECTIONS, PLAYER_ID};
use crate::item_roll::CreatureFamily;
use crate::map::Tile;
use crate::mapgen::sacred_grove::SPRINGS;
use crate::mapgen::winding_deep::SIDE_ROOMS;
use crate::mapgen::{
    battlefield, dead_ends, generate, undergrowth, walk_distances, Layout, DOOR_MAX, ROOMS_MAX, ROOMS_MIN,
};
use crate::mutate::{self, Kind, Role};
use crate::rng::Rng;
use crate::test_util::{bare_arena, gearless_arena, index, logged, par_seeds, spawn, spawn_as, toughen};
use crate::theme::{Home, Kin, Set, Theme};

fn singles() -> impl Iterator<Item = (Theme, Group)> {
    Theme::ALL.into_iter().filter_map(|t| match t.home() {
        Home::Only(g) => Some((t, g)),
        _ => None,
    })
}

// ---- Who lives there ----

/// Chig: every main type, the guardian, the refill creatures, nests and vault
/// guards. Deep floors too, where few of a group fit a budget.
#[test]
fn slow_nobody_else_is_ever_placed() {
    let (guards, nests, refills) = par_seeds(0..24, |seed| {
        let (mut guards, mut nests, mut refills) = (0, 0, 0);
        for (theme, group) in singles() {
            let mut g = Game::new_themed(seed, Some(theme));
            for depth in [3, 4, 5, 8, 14] {
                g.enter_floor(depth);
                let what = format!("seed {seed} {} floor {depth}", theme.name());
                // Clear a room, so that the refill creatures have one.
                let cleared = g.actors.iter().find(|a| a.role == Some(Role::Low)).and_then(|a| a.mind.room);
                g.actors.retain(|a| a.id == PLAYER_ID || a.mind.room != cleared);
                for _ in 0..3 {
                    g.spawn_backfill();
                }
                refills += g.actors.iter().filter(|a| a.role == Some(Role::Backfill)).count();
                assert!(g.actors.iter().any(|a| a.role == Some(Role::Guardian)), "{what}: a guardian");
                for k in &g.kinds {
                    assert_eq!(k.species.group(), group, "{what}: {}", k.name);
                }
                for a in g.actors.iter().skip(1) {
                    assert_eq!(a.species.unwrap().group(), group, "{what}: {}", a.name());
                }
                guards += g.actors.iter().filter(|a| a.role == Some(Role::Guard)).count();
                nests += g.special.iter().filter(|s| s.dweller.is_some()).count();
            }
        }
        (guards, nests, refills)
    })
    .into_iter()
    .fold((0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
    assert!(
        guards > 50 && nests > 50 && refills > 500,
        "{guards} guards, {nests} nests and {refills} refill creatures seen"
    );
}

/// Types of one group share a letter only when they must.
#[test]
fn letters_are_hardly_ever_shared() {
    for (theme, _) in singles() {
        let shared: usize = par_seeds(0..150, |seed| {
            [3, 5, 9, 14]
                .into_iter()
                .filter(|depth| {
                    let kinds = floors::roll_kinds(theme, *depth, &mut Rng::new(seed * 977 + *depth as u64));
                    kinds[..MAIN_KINDS].iter().map(Kind::letter).collect::<BTreeSet<_>>().len() < MAIN_KINDS
                })
                .count()
        })
        .into_iter()
        .sum();
        println!("{}: {shared} of 600 floors share a letter", theme.name());
        assert!(shared <= 12, "{}: {shared} of 600", theme.name());
    }
}

/// With every letter taken, a group shares one rather than let anyone in,
/// and a budget nothing fits takes the nearest of the group.
#[test]
fn a_group_keeps_to_itself_when_nothing_fits() {
    let all: Vec<char> = ('a'..='z').collect();
    for seed in 0..20 {
        let mut rng = Rng::new(seed);
        for (_, group) in singles() {
            for budget in [0.5, 6.0, 500.0] {
                let k = mutate::make_kind_with(Role::Low, budget, 0.0, false, &all, Home::Only(group), &mut rng);
                assert_eq!(k.species.group(), group, "budget {budget}: {}", k.name);
                assert!(!mutate::is_smart(&k), "{}", k.name);
            }
        }
    }
}

/// A subtype floor's list or family comes first, and the wider group fills
/// in where nothing of it fits or has a free letter.
#[test]
fn a_kin_falls_back_on_its_wider_group() {
    const ANTS: &[Species] = &[Species::GiantAnt, Species::GiantFireAnt];
    let mut rng = Rng::new(5);
    let mut pick = |home, budget, taken: &[char]| {
        mutate::make_kind_with(Role::Low, budget, 0.0, false, taken, home, &mut rng).species
    };
    let ants = Home::Kin(Kin::Species(ANTS), Group::Arthropod);
    let points = mutate::species_points(Species::GiantAnt);
    for _ in 0..40 {
        assert!(ANTS.contains(&pick(ants, points * 1.2, &[])));
        for s in [pick(ants, points * 1.2, &['a']), pick(ants, points * 40.0, &[])] {
            assert!(s.group() == Group::Arthropod && !ANTS.contains(&s), "{}", s.name());
        }
        let bird = pick(Home::Kin(Kin::Family(CreatureFamily::Bird), Group::MythicBeast), 12.0, &[]);
        assert!(bird.families().contains(&CreatureFamily::Bird), "{}", bird.name());
    }
}

// ---- Layouts ----

fn doors_of(lay: &Layout, room: usize) -> usize {
    lay.doors.iter().filter(|d| d.a == room || d.b == room).count()
}

#[test]
fn every_floor_has_its_rooms_and_two_plain_dead_ends_where_it_can() {
    for (theme, _) in singles() {
        let ends = par_seeds(0..200, |seed| {
            let lay = generate(theme, &mut Rng::new(seed));
            assert!(
                (ROOMS_MIN..=ROOMS_MAX).contains(&lay.rooms.len()),
                "{} seed {seed}: {} rooms",
                theme.name(),
                lay.rooms.len()
            );
            let plain = |r: &usize| lay.rooms[*r].tiles().iter().all(|t| lay.map.tile(t.0, t.1) == Tile::Floor);
            dead_ends(lay.rooms.len(), &lay.doors, &[lay.start_room, lay.stairs_room])
                .iter()
                .filter(|r| plain(r))
                .count()
        });
        let few = ends.iter().filter(|n| **n < 2).count();
        assert!(few <= 2, "{}: {few} of 200 floors have under two", theme.name());
    }
}

/// Chig: the halls come one after the other, no shortcuts, with a few side
/// rooms as dead ends.
#[test]
fn the_winding_deep_is_one_chain() {
    let walks = par_seeds(0..200, |seed| {
        let lay = generate(Theme::WindingDeep, &mut Rng::new(seed));
        let last = lay.stairs_room;
        assert_eq!(lay.start_room, 0, "seed {seed}");
        assert_eq!(lay.doors.len(), lay.rooms.len() - 1, "seed {seed}: no loops");
        for i in 0..last {
            assert!(lay.doors.iter().any(|d| (d.a, d.b) == (i, i + 1)), "seed {seed}: hall {i} opens into the next");
        }
        let sides = lay.rooms.len() - 1 - last;
        assert!((SIDE_ROOMS.0..=SIDE_ROOMS.1).contains(&(sides as i32)), "seed {seed}: {sides} side rooms");
        assert!((last + 1..lay.rooms.len()).all(|r| doors_of(&lay, r) == 1), "seed {seed}");
        assert_eq!((doors_of(&lay, 0), doors_of(&lay, last)), (1, 1), "seed {seed}: nothing hangs off either end");
        walk_distances(&lay.map, lay.start)[lay.map.index(lay.stairs).unwrap()].unwrap()
    });
    let mean = walks.iter().sum::<i32>() / 200;
    println!("{mean} steps to the stairs");
    assert!(mean > 150, "you walk the length of the halls: {mean} steps");
}

/// Chig: you may pass the lone hunter by.
#[test]
fn the_loner_of_the_winding_deep_keeps_to_a_side_room() {
    par_seeds(0..40, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::WindingDeep));
        g.enter_floor(3);
        let loner = g.actors.iter().find(|a| a.role == Some(Role::Loner)).unwrap();
        // The side rooms come after the last hall.
        assert!(loner.mind.room > g.stairs_room, "seed {seed}: {:?} of {:?}", loner.mind.room, g.stairs_room);
    });
}

#[test]
fn the_battlefield_is_one_open_field() {
    par_seeds(0..200, |seed| {
        let lay = generate(Theme::Battlefield, &mut Rng::new(seed));
        let walled: Vec<usize> = (0..lay.rooms.len())
            .filter(|r| lay.doors.iter().filter(|d| d.a == *r || d.b == *r).all(|d| d.width <= DOOR_MAX))
            .collect();
        assert!(walled.len() <= 3 && walled.contains(&lay.stairs_room), "seed {seed}: {walled:?}");
        for d in &lay.doors {
            // A gap between two open rooms is as wide as the rooms are.
            assert!(
                walled.contains(&d.a) || walled.contains(&d.b) || d.width as i32 >= battlefield::ROW_HEIGHT.0,
                "seed {seed}"
            );
        }
        for r in 0..lay.rooms.len() {
            let b = lay.rooms[r];
            let heaps = (0..b.h)
                .flat_map(|j| (0..b.w).map(move |i| (b.x + i, b.y + j)))
                .filter(|t| lay.map.tile(t.0, t.1) == Tile::Heap)
                .count();
            assert!(heaps as i32 <= battlefield::HEAPS.1 && heaps > 0, "seed {seed}: {heaps} heaps");
        }
    });
}

/// How many creatures are after the player at once, for a player who walks
/// to the stairs, on open floors against Halls.
#[test]
#[ignore]
fn count_hunters() {
    for theme in [Theme::Halls, Theme::Wilds, Theme::Battlefield] {
        for depth in [3, 5] {
            let v: Vec<(usize, usize, usize)> = par_seeds(0..60, |seed| {
                let mut g = Game::new_themed(seed, Some(theme));
                g.enter_floor(depth);
                let b = body::human(g.ids());
                g.set_player_body(b);
                let (mut most, mut sum, mut turns) = (0, 0, 0);
                while g.player().pos != g.stairs.unwrap() && turns < 400 {
                    toughen(&mut g);
                    let me = g.player().pos;
                    let step = g.path(me, g.stairs.unwrap()).and_then(|p| p.first().copied());
                    let go = step.map_or(Action::Wait, |s| Action::Move(s.0 - me.0, s.1 - me.1));
                    if !g.player_act(go) {
                        g.player_act(Action::Wait);
                    }
                    turns += 1;
                    let after = g.actors.iter().skip(1).filter(|a| a.mind.target == Some(PLAYER_ID)).count();
                    most = most.max(after);
                    sum += after;
                }
                (most, sum, turns)
            });
            let n = v.len() as f64;
            let turns: usize = v.iter().map(|x| x.2).sum();
            println!(
                "{} floor {depth}: at most {:.1} at once, {:.1} on average, {:.0} turns",
                theme.name(),
                v.iter().map(|x| x.0).sum::<usize>() as f64 / n,
                v.iter().map(|x| x.1).sum::<usize>() as f64 / turns as f64,
                turns as f64 / n
            );
        }
    }
}

// ---- Undergrowth ----

#[test]
fn undergrowth_creatures_start_in_the_litter_the_deep_of_it_first() {
    let (deep, litter) = par_seeds(0..30, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::Undergrowth));
        g.enter_floor(3);
        let (mut deep, mut litter) = (0, 0);
        for r in 0..g.rooms.len() {
            let plants = |t: (i32, i32)| g.map.tile(t.0, t.1) == Tile::Plants;
            let is_deep =
                |t: (i32, i32)| plants(t) && DIRECTIONS.iter().all(|(dx, dy)| !g.map.is_open(t.0 + dx, t.1 + dy));
            let all = g.rooms[r].tiles();
            let (room_deep, room_litter) =
                (all.iter().filter(|t| is_deep(**t)).count(), all.iter().filter(|t| plants(**t)).count());
            let here: Vec<_> = g.actors.iter().filter(|a| a.mind.room == Some(r)).map(|a| a.pos).collect();
            let hidden = here.iter().filter(|p| is_deep(**p)).count();
            assert_eq!(hidden, here.len().min(room_deep), "seed {seed} room {r}: the deep litter fills first");
            let in_litter = here.iter().filter(|p| plants(**p)).count();
            assert_eq!(in_litter, here.len().min(room_litter), "seed {seed} room {r}");
            deep += hidden;
            litter += in_litter;
        }
        // Hidden by sight alone, not dug in.
        (deep, litter)
    })
    .into_iter()
    .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    assert!(deep * 2 > litter && deep > 200, "{deep} deep of {litter} in litter");
    for seed in 0..50 {
        let lay = generate(Theme::Undergrowth, &mut Rng::new(seed));
        let tiles = |tile: Tile| {
            (0..lay.map.height)
                .flat_map(|y| (0..lay.map.width).map(move |x| (x, y)))
                .filter(|t| lay.map.tile(t.0, t.1) == tile)
                .count()
        };
        assert!(tiles(Tile::Stem) > lay.rooms.len() * undergrowth::STEMS.0 as usize / 2, "seed {seed}");
        assert_eq!(tiles(Tile::Deep), 0, "seed {seed}: dew is shallow");
    }
}

// ---- Battlefield: some get up once more ----

/// An arena under the Battlefield's rule.
fn field(seed: u64) -> Game {
    let mut g = gearless_arena(seed, (3, 4));
    g.theme = Theme::Battlefield;
    g
}

/// Destroy what keeps creature `id` alive, once.
fn kill(g: &mut Game, id: u32, killer: &str) {
    while let Some(a) = g.actor(id) {
        let head = a.body.parts.iter().find(|p| p.keeps_alive()).unwrap().id;
        g.test_cut(id, head, killer, Cut::Destroy);
    }
}

#[test]
fn one_kill_in_four_gets_up_once_more_and_pays_once() {
    let mut rose = 0;
    for seed in 0..400 {
        let mut g = field(seed);
        let i = spawn_as(&mut g, Species::Rat, (9, 4), Temperament::Skittish);
        let (id, points) = (g.actors[i].id, g.actors[i].points);
        kill(&mut g, id, "you");
        if g.rules.rl3.risers.is_empty() {
            assert_eq!((g.score, g.kills), (points, 1));
            continue;
        }
        rose += 1;
        assert_eq!(
            (g.score, g.kills, g.floor.len(), g.mulch_piles.len()),
            (0.0, 0, 0, 0),
            "the first death pays nothing"
        );
        assert!(logged(&g, "it will rise again"));
        // It was killed between turns, so one more passes before the count.
        for _ in 0..=RISE_TURNS {
            assert!(g.actor(id).is_none());
            g.player_act(Action::Wait);
        }
        let a = g.actor(id).expect("it got up");
        assert!(a.body.parts.iter().all(|p| p.hp == (p.max_hp() + 1) / 2), "at half health");
        assert!(logged(&g, "The rat rises again!"), "{:?}", g.log);
        kill(&mut g, id, "you");
        assert!(g.rules.rl3.risers.is_empty(), "nothing rises twice");
        assert_eq!((g.score, g.kills), (points, 1));
    }
    let want = 400 * SECOND_LIFE_CHANCE / 100;
    assert!((want - 30..=want + 30).contains(&rose), "{rose} of 400 rose");
}

#[test]
fn guardians_others_kills_and_other_floors_stay_down() {
    for seed in 0..60 {
        for case in 0..5 {
            let mut g = field(seed);
            let i = spawn_as(&mut g, Species::Rat, (9, 4), Temperament::Skittish);
            let id = g.actors[i].id;
            match case {
                0 => g.actors[i].role = Some(Role::Guardian),
                1 => g.theme = Theme::Crypts,
                2 => g.actors[i].rules.rl3.risen = 1,
                3 => g.actors[i].rules.d3.risen = true,
                _ => {}
            }
            kill(&mut g, id, if case == 4 { "wolf" } else { "you" });
            assert!(g.rules.rl3.risers.is_empty(), "seed {seed} case {case}");
        }
    }
}

/// A mutated creature gets up with its mutations, and one that followed the
/// player down as it was when it came.
#[test]
fn they_get_up_in_their_own_body() {
    let names = |b: &body::Body| b.parts.iter().map(|p| p.def.name).collect::<Vec<_>>();
    let mut seen = 0;
    for seed in 11..15 {
        let mut g = Game::new_themed(seed, Some(Theme::Battlefield));
        g.enter_floor(3);
        assert!(g.actors.iter().skip(1).all(|a| a.proto.is_some()));
        let ids: Vec<u32> = g.actors.iter().skip(1).filter(|a| a.role != Some(Role::Guardian)).map(|a| a.id).collect();
        for id in ids {
            let was = names(&g.actor(id).unwrap().body);
            kill(&mut g, id, "you");
            if let Some(r) = g.rules.rl3.risers.iter().find(|r| r.actor.id == id) {
                assert_eq!(names(&r.actor.body), was);
                seen += 1;
            }
        }
    }
    assert!(seen > 2, "{seen} rose");
}

// ---- Sacred Grove: springs ----

fn springs(g: &Game) -> Vec<(i32, i32)> {
    (0..g.map.height)
        .flat_map(|y| (0..g.map.width).map(move |x| (x, y)))
        .filter(|t| g.map.tile(t.0, t.1) == Tile::Spring)
        .collect()
}

#[test]
fn a_grove_has_two_or_three_springs_with_nothing_on_them() {
    par_seeds(0..60, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::SacredGrove));
        for depth in [3, 5] {
            g.enter_floor(depth);
            let at = springs(&g);
            assert!((SPRINGS.0..=SPRINGS.1).contains(&(at.len() as i32)), "seed {seed}: {}", at.len());
            for p in at {
                let empty = !g.actors.iter().any(|a| a.pos == p)
                    && g.gear_at(p).is_empty()
                    && !g.floor_consumables.iter().any(|(q, _)| *q == p);
                assert!(empty && g.map.is_mainland(p) && g.room_at(p) != g.stairs_room, "seed {seed} {p:?}");
            }
        }
    });
}

#[test]
fn a_spring_heals_the_first_hurt_one_and_runs_dry() {
    let mut g = bare_arena(1, (3, 4));
    g.depth = 3;
    let n = crate::consumables::potency(3) as usize;
    g.map.set(4, 4, Tile::Spring);
    // Unhurt, you only wade through.
    g.player_act(Action::Move(1, 0));
    assert_eq!(g.map.tile(4, 4), Tile::Spring);
    assert!(g.crossing_note((4, 4)).unwrap().contains("runs dry"));
    g.player_act(Action::Move(-1, 0));
    let arm = g.player().body.parts.iter().find(|p| p.def.name == body::HUMAN_ARM.name).unwrap().id;
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = if p.id == arm { -1 } else { p.max_hp() - 1 };
    }
    g.note_limbs(0);
    assert!(g.player().body.part(arm).unwrap().disabled);
    g.player_act(Action::Move(1, 0));
    assert_eq!(g.map.tile(4, 4), Tile::Shallow, "it is dry");
    let me = &g.player().body;
    assert!(!me.part(arm).unwrap().disabled, "the arm works again");
    assert_eq!(me.parts.iter().filter(|p| p.hp == p.max_hp()).count(), n, "as a mending potion here");
    assert!(logged(&g, "The spring heals you, and runs dry."), "{:?}", g.log);
    assert!(logged(&g, "work again"), "{:?}", g.log);
    // It is spent: nobody else gets anything.
    g.player_act(Action::Move(-1, 0));
    g.player_act(Action::Move(1, 0));
    assert_eq!(g.player().body.parts.iter().filter(|p| p.hp == p.max_hp()).count(), n);
}

#[test]
fn a_creature_can_drink_a_spring_dry_first() {
    let mut g = bare_arena(1, (3, 4));
    // A line of them, so that it can't walk past.
    for y in 1..g.map.height - 1 {
        g.map.set(7, y, Tile::Spring);
    }
    let i = spawn(&mut g, Species::Wolf, (8, 4));
    let id = g.actors[i].id;
    for p in g.actors[i].body.parts.iter_mut() {
        p.hp = (p.max_hp() - 1).max(1);
    }
    let hurt = |g: &Game| g.actors[index(g, id)].body.parts.iter().filter(|p| p.hp < p.max_hp()).count();
    let before = hurt(&g);
    for _ in 0..20 {
        toughen(&mut g);
        g.player_act(Action::Wait);
        if hurt(&g) < before {
            break;
        }
    }
    let dry = (1..g.map.height - 1).filter(|y| g.map.tile(7, *y) == Tile::Shallow).count();
    assert_eq!(dry, 1, "it came through one spring");
    assert_eq!(hurt(&g), before - 1);
}

/// A run on each of these floors saves and loads with its rule at work.
#[test]
fn risers_and_springs_are_saved() {
    let mut g = (0..50)
        .find_map(|seed| {
            let mut g = field(seed);
            let i = spawn(&mut g, Species::Rat, (9, 4));
            let id = g.actors[i].id;
            kill(&mut g, id, "you");
            (!g.rules.rl3.risers.is_empty()).then_some(g)
        })
        .expect("one in four");
    g.map.set(12, 4, Tile::Spring);
    let back = crate::save::decode(&crate::save::encode(&g).unwrap()).unwrap();
    assert_eq!(back.rules.rl3.risers.len(), 1);
    assert_eq!((back.theme, back.map.tile(12, 4)), (Theme::Battlefield, Tile::Spring));
}

/// The guardian is one of the floor's group, a mutant or a swarm.
#[test]
fn guardians_come_from_the_group() {
    for (theme, group) in singles() {
        for seed in 0..30 {
            let mut rng = Rng::new(seed);
            let kinds = floors::roll_kinds(theme, 4, &mut rng);
            let (GuardianPlan::Mutant(k) | GuardianPlan::Swarm(k, _) | GuardianPlan::Court(k, ..)) =
                floors::roll_guardian(theme, &kinds, 4, &mut rng);
            assert_eq!(k.species.group(), group, "{} seed {seed}", theme.name());
        }
    }
    assert!(Theme::ALL.iter().filter(|t| t.set() == Set::Single).count() >= 4);
}
