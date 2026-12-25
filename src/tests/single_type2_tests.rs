//! The second four single-type floors (single-type floors 2 handoff,
//! 2026-12-22): the Menagerie's pens and bars, tar, the Stronghold's gear and
//! the Laboratory's potions. Who lives there, dead ends and saving are in
//! `single_type_tests.rs` and `terrain_tests.rs` with every other theme.

use std::collections::{BTreeSet, HashSet};

use crate::body::ExtraEffect;
use crate::creatures::humanoids_b3::given_weapons;
use crate::creatures::FEATHERED_WINGS;
use crate::game::garrison::ARMOURY_GEAR;
use crate::game::{Action, Actor, Game, Species, DIRECTIONS, PLAYER_ID};
use crate::items::ROCK;
use crate::map::{distance, Map, Moves, Tile};
use crate::mapgen::{generate, Layout, Shape, WALL};
use crate::rng::Rng;
use crate::test_util::{
    bare_arena, extra_with, graft, index, logged, par_seeds, spawn, sturdy, sturdy_player, toughen,
};
use crate::theme::Theme;

fn tiles_of(map: &Map, tile: Tile) -> Vec<(i32, i32)> {
    (0..map.height).flat_map(|y| (0..map.width).map(move |x| (x, y))).filter(|t| map.tile(t.0, t.1) == tile).collect()
}

/// The bare hall with one column of bars from wall to wall: the player stands
/// at (3, 4), west of it.
fn barred(x: i32) -> Game {
    let mut g = bare_arena(1, (3, 4));
    for y in 1..g.map.height - 1 {
        g.map.set(x, y, Tile::Bars);
    }
    g.update_fov();
    g
}

// ---- Menagerie ----

fn rooms_touch(g: &Game, a: usize, b: usize) -> bool {
    let (a, b) = (g.rooms[a], g.rooms[b]);
    a.x <= b.x + b.w + WALL && b.x <= a.x + a.w + WALL && a.y <= b.y + b.h + WALL && b.y <= a.y + a.h + WALL
}

/// Chig: every room holds a different animal; then they repeat, never next
/// door. Nests, vault guards and the guardian included.
#[test]
fn slow_no_two_neighbouring_pens_share_an_animal() {
    let counts = par_seeds(0..60, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::Menagerie));
        let mut out = Vec::new();
        for depth in [3, 5, 9, 14] {
            g.enter_floor(depth);
            let what = format!("seed {seed} floor {depth}");
            let lives = |r: usize| {
                g.actors
                    .iter()
                    .filter(|a| a.mind.room == Some(r))
                    .filter_map(|a| a.species)
                    .map(|s| s.name())
                    .collect::<BTreeSet<_>>()
            };
            let rooms: Vec<BTreeSet<&str>> = (0..g.rooms.len()).map(lives).collect();
            for a in 0..rooms.len() {
                assert!(rooms[a].len() <= 1, "{what}: room {a} holds {:?}", rooms[a]);
                for b in a + 1..rooms.len() {
                    assert!(
                        !rooms_touch(&g, a, b) || rooms[a].is_disjoint(&rooms[b]),
                        "{what}: {:?} next to each other",
                        rooms[a]
                    );
                }
            }
            // One letter, one species, but for the few that must share.
            let kinds: BTreeSet<(char, &str)> = g.kinds.iter().map(|k| (k.letter(), k.species.name())).collect();
            let letters: BTreeSet<char> = kinds.iter().map(|k| k.0).collect();
            let animals: BTreeSet<&str> = rooms.iter().flatten().copied().collect();
            let filled = rooms.iter().filter(|r| !r.is_empty()).count();
            out.push((animals.len(), filled, kinds.len() - letters.len(), depth));
        }
        out
    });
    for depth in [3, 5, 9, 14] {
        let of: Vec<_> = counts.iter().flatten().filter(|c| c.3 == depth).collect();
        let mean = |f: fn(&(usize, usize, usize, u32)) -> usize| {
            of.iter().map(|c| f(c)).sum::<usize>() as f64 / of.len() as f64
        };
        println!(
            "floor {depth}: {:.1} animals in {:.1} pens, {} letters shared",
            mean(|c| c.0),
            mean(|c| c.1),
            of.iter().map(|c| c.2).sum::<usize>()
        );
        assert!(mean(|c| c.0) > 10.0, "floor {depth}");
    }
    let shared: usize = counts.iter().flatten().map(|c| c.2).sum();
    assert!(shared <= 5, "{shared} letters shared on 240 floors");
}

#[test]
fn menageries_have_bars_in_their_walls_and_across_some_rooms() {
    let (walls, splits) = par_seeds(0..200, |seed| {
        let lay = generate(Theme::Menagerie, &mut Rng::new(seed));
        assert!(lay.shapes.iter().all(|s| *s == Shape::Rect));
        let bars = tiles_of(&lay.map, Tile::Bars);
        let inside = |t: &(i32, i32)| lay.rooms.iter().any(|r| r.in_box(*t));
        for t in &bars {
            assert!(
                !lay.doors.iter().flat_map(|d| &d.tiles).any(|d| distance(*d, *t) <= 1),
                "seed {seed}: bars beside a door"
            );
            for r in [lay.stairs_room, lay.start_room] {
                assert!(lay.rooms[r].distance_to(*t) > 1, "seed {seed}: the arrival and the stairs have none");
            }
        }
        let splits = bars.iter().filter(|t| inside(t)).count();
        (bars.len() - splits, splits)
    })
    .into_iter()
    .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    println!("{} tiles of bars in walls and {} across rooms a floor", walls / 200, splits / 200);
    assert!(walls > 200 * 20 && splits > 200 * 5);
}

#[test]
fn sight_and_shots_pass_bars_both_ways() {
    let mut g = barred(5);
    assert!(g.player_sees((9, 4)) && g.player_sees((5, 4)));
    let i = spawn(&mut g, Species::SpittingCobra, (6, 4));
    let id = g.actors[i].id;
    assert!(g.sees(i, (3, 4)) && g.visible_enemies().contains(&id));
    let hurt = |g: &Game| g.player().body.parts.iter().any(|p| p.hp < p.max_hp()) || !g.player().status.list.is_empty();
    for _ in 0..30 {
        g.player_act(Action::Wait);
        if hurt(&g) {
            break;
        }
    }
    assert!(hurt(&g), "it spat through the bars: {:?}", g.log);
    assert!(g.actor(id).unwrap().pos.0 > 5);
}

/// Every way a body moves in a line: steps, leaps (yours and theirs) and
/// knockback. Fliers too.
#[test]
fn no_body_gets_through_bars() {
    let mut g = barred(6);
    g.actors[0].pos = (5, 4);
    assert!(!g.player_act(Action::Move(1, 0)));
    assert!(logged(&g, "Iron bars: Nobody gets through"), "{:?}", g.log);
    graft(&mut g, 0, &FEATHERED_WINGS, None);
    assert!(!g.player_act(Action::Move(1, 0)), "nor on wings");
    graft(&mut g, 0, extra_with(ExtraEffect::Leap(3, 1)), None);
    assert!(!g.player_act(Action::Leap { dx: 1, dy: 0 }));
    assert_eq!(g.player().pos, (5, 4));
    for wings in [false, true] {
        let mut g = barred(6);
        let i = sturdy(&mut g, Species::Rat, (4, 4));
        let id = g.actors[i].id;
        if wings {
            graft(&mut g, i, &FEATHERED_WINGS, None);
        }
        g.test_knock_back(PLAYER_ID, id, 4);
        assert_eq!(g.actors[index(&g, id)].pos, (5, 4));
    }
    // A leaper that sees you comes no nearer than the bars, with no way round.
    let mut g = barred(6);
    sturdy_player(&mut g);
    let i = spawn(&mut g, Species::Wolf, (9, 4));
    let id = g.actors[i].id;
    graft(&mut g, i, extra_with(ExtraEffect::Leap(3, 1)), None);
    for _ in 0..12 {
        g.player_act(Action::Wait);
        assert!(g.actor(id).unwrap().pos.0 > 6);
    }
    let mut g = barred(20);
    sturdy_player(&mut g);
    let i = spawn(&mut g, Species::Wolf, (9, 4));
    graft(&mut g, i, extra_with(ExtraEffect::Leap(3, 1)), None);
    g.player_act(Action::Wait);
    g.player_act(Action::Wait);
    assert!(logged(&g, "leaps"), "with none between it does leap: {:?}", g.log);
}

/// Bars with one gap far off: whoever sees you through them walks round.
#[test]
fn creatures_walk_round_bars_to_you() {
    for bound in [false, true] {
        let mut g = barred(6);
        // The hall's last row: there is a wall below it.
        let last = 8;
        g.map.set(6, last, Tile::Floor);
        sturdy_player(&mut g);
        let i = spawn(&mut g, Species::Wolf, (8, 4));
        let id = g.actors[i].id;
        if bound {
            // Bound to the far side: it goes to the way out and stays there.
            g.rooms = vec![crate::map::Room::rect(7, 1, 4, 8)];
            g.actors[i].mind.room = Some(0);
            g.actors[i].mind.bound = true;
        }
        let mut near = 99;
        for _ in 0..60 {
            g.player_act(Action::Wait);
            let p = g.actor(id).unwrap().pos;
            near = near.min(distance(p, (3, 4)));
            if bound {
                assert!(p.0 > 6);
            }
        }
        let p = g.actor(id).unwrap().pos;
        if bound {
            assert!(p.1 >= last - 1, "it waits by the gap, not at the bars: {p:?}");
        } else {
            assert_eq!(near, 1, "it came round");
        }
    }
}

/// How much the animals fight each other for seeing through bars, against
/// Halls: the share of a floor's creatures dead after 150 turns with the
/// player asleep in a closed room.
#[test]
#[ignore]
fn count_infighting() {
    for theme in [Theme::Halls, Theme::Wilds, Theme::Menagerie] {
        for depth in [3, 5] {
            let v = par_seeds(0..40, |seed| {
                let mut g = Game::new_themed(seed, Some(theme));
                g.enter_floor(depth);
                let ids: HashSet<u32> = g.actors.iter().skip(1).map(|a| a.id).collect();
                for _ in 0..150 {
                    toughen(&mut g);
                    g.player_act(Action::Wait);
                }
                (ids.len(), ids.iter().filter(|id| g.actor(**id).is_none()).count())
            });
            let (all, dead) = v.into_iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
            println!(
                "{} floor {depth}: {:.0}% of {:.1} a floor are dead",
                theme.name(),
                100.0 * dead as f64 / all as f64,
                all as f64 / 40.0
            );
        }
    }
}

// ---- Tar Pits ----

#[test]
fn tar_slows_all_but_fliers_and_never_stops_anyone() {
    for (extra, slow) in [(None, 40), (Some(extra_with(ExtraEffect::Swims)), 40), (Some(&FEATHERED_WINGS), 0)] {
        let mut g = bare_arena(1, (3, 4));
        if let Some(e) = extra {
            graft(&mut g, 0, e, None);
        }
        g.map.set(4, 4, Tile::Tar);
        let dry = g.actor_speed(g.player());
        assert!(g.player_act(Action::Move(1, 0)));
        assert_eq!(g.actor_speed(g.player()), dry - slow);
    }
    // Every species keeps some speed in it.
    let mut g = bare_arena(1, (3, 4));
    g.map.set(6, 6, Tile::Tar);
    for s in Species::ALL {
        let i = spawn(&mut g, s, (9, 6));
        let dry = g.actor_speed(&g.actors[i]);
        g.actors[i].pos = (6, 6);
        let wet = g.actor_speed(&g.actors[i]);
        assert!(wet > 0 || dry <= 0, "{}: {dry} to {wet}", s.name());
        assert_eq!(wet == dry, g.actors[i].body.moves().flies || dry <= 10, "{}: {dry} to {wet}", s.name());
        g.actors.truncate(1);
    }
}

#[test]
fn tar_neither_burns_nor_puts_out_fire() {
    use crate::status::StatusKind;
    let mut g = bare_arena(1, (3, 4));
    g.map.set(4, 4, Tile::Tar);
    crate::test_util::give(&mut g, 0, StatusKind::Burning, 1, 9);
    g.player_act(Action::Move(1, 0));
    assert!(g.player().status.has(StatusKind::Burning));
    assert_eq!(g.map.tile(4, 4), Tile::Tar);
}

/// Every room, door and the stairs without setting foot in tar.
#[test]
fn tar_is_never_the_only_way() {
    let (tar, bones) = par_seeds(0..200, |seed| {
        let lay = generate(Theme::TarPits, &mut Rng::new(seed));
        let mut seen = HashSet::from([lay.start]);
        let mut open = vec![lay.start];
        while let Some(at) = open.pop() {
            for (dx, dy) in DIRECTIONS {
                let next = (at.0 + dx, at.1 + dy);
                if lay.map.is_walkable(next.0, next.1) && lay.map.tile(next.0, next.1) != Tile::Tar && seen.insert(next)
                {
                    open.push(next);
                }
            }
        }
        for t in lay.rooms.iter().flat_map(|r| r.tiles()).chain(lay.doors.iter().flat_map(|d| d.tiles.clone())) {
            assert!(seen.contains(&t) || lay.map.tile(t.0, t.1) == Tile::Tar, "seed {seed}: {t:?} only through tar");
        }
        let tar = tiles_of(&lay.map, Tile::Tar);
        assert!(!tar.iter().any(|t| lay.rooms[lay.stairs_room].contains(*t)), "seed {seed}");
        (tar.len(), tiles_of(&lay.map, Tile::Bone).len())
    })
    .into_iter()
    .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    println!("{} tiles of tar and {} ribs a floor", tar / 200, bones / 200);
    assert!(tar > 200 * 60 && bones > 200 * 40);
}

// ---- Stronghold ----

/// Chig: half of the creatures that can hold gear start with some. Species
/// that always bring a weapon of their own come on top.
#[test]
fn half_of_the_garrison_is_armed() {
    let armed = |theme: Theme| {
        par_seeds(0..60, |seed| {
            let mut g = Game::new_themed(seed, Some(theme));
            g.enter_floor(3 + seed as u32 % 3);
            let own =
                |a: &Actor| a.species.is_some_and(|s| s == Species::ThreeHeadedOgre || given_weapons(s).is_some());
            let hands: Vec<_> = g.actors.iter().skip(1).filter(|a| !a.body.hands().is_empty() && !own(a)).collect();
            let n = hands
                .iter()
                .filter(|a| {
                    !a.body.grips.is_empty()
                        || !a.mind.pack.is_empty()
                        || a.body.parts.iter().any(|p| p.worn().next().is_some())
                })
                .count();
            (hands.len(), n)
        })
        .into_iter()
        .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    };
    let (all, n) = armed(Theme::Stronghold);
    let share = 100 * n / all;
    let (others, m) = armed(Theme::Ruins);
    println!("{share}% of {all} with hands are armed, {}% of {others} in Ruins", 100 * m / others);
    assert!((45..=55).contains(&share), "{share}% of {all}");
}

#[test]
fn an_armoury_holds_two_more_pieces_of_gear_at_a_dead_end() {
    let gear = |g: &Game, room: usize| {
        g.floor_gear.iter().filter(|(p, x)| g.rooms[room].contains(*p) && !std::ptr::eq(x.def, &ROCK)).count()
    };
    let doors = |lay: &Layout, r: usize| lay.doors.iter().filter(|d| d.a == r || d.b == r).count();
    par_seeds(0..100, |seed| {
        let lay = generate(Theme::Stronghold, &mut Rng::new(seed));
        let r = lay.armoury.expect("one");
        assert!(doors(&lay, r) == 1 && r != lay.stairs_room && r != lay.start_room, "seed {seed}");
        assert!(!tiles_of(&lay.map, Tile::Rack).iter().any(|t| !lay.rooms[r].in_box(*t)), "seed {seed}");
        assert!(!tiles_of(&lay.map, Tile::Bed).is_empty(), "seed {seed}");
        assert!(lay.shapes.iter().all(|s| *s == Shape::Rect), "seed {seed}");
        let mut g = Game::new_themed(seed, Some(Theme::Stronghold));
        g.enter_floor(3);
        // The racks mark it on a floor in play.
        let racks = tiles_of(&g.map, Tile::Rack);
        let Some(room) = (0..g.rooms.len()).find(|r| racks.iter().any(|t| g.rooms[*r].in_box(*t))) else { return };
        assert!(gear(&g, room) >= ARMOURY_GEAR, "seed {seed}");
        assert!(!g.special.iter().any(|s| s.room == room), "seed {seed}: it is no special room");
    });
}

// ---- Laboratory ----

/// Chig: twice the usual potions, organs as usual.
#[test]
fn a_laboratory_has_twice_the_potions() {
    let count = |theme: Theme| {
        par_seeds(0..150, |seed| {
            let mut g = Game::new_themed(seed, Some(theme));
            g.enter_floor(3);
            let of = |potion: bool| {
                g.floor_consumables.iter().filter(|(_, c)| c.is_potion() == potion).map(|(_, c)| c.count).sum::<u32>()
            };
            (of(true), of(false), g.rooms.len() as u32)
        })
        .into_iter()
        .fold((0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2))
    };
    let (lab, plain) = (count(Theme::Laboratory), count(Theme::Ruins));
    let per = |n: u32, rooms: u32| f64::from(n) / f64::from(rooms);
    let (potions, organs) = (per(lab.0, lab.2) / per(plain.0, plain.2), per(lab.1, lab.2) / per(plain.1, plain.2));
    println!("{potions:.2} times the potions a room, {organs:.2} times the organs");
    assert!((1.75..2.25).contains(&potions) && (0.75..1.25).contains(&organs));
}

#[test]
fn laboratories_have_benches_and_glass() {
    par_seeds(0..100, |seed| {
        let lay = generate(Theme::Laboratory, &mut Rng::new(seed));
        assert!(lay.shapes.iter().all(|s| *s == Shape::Rect), "seed {seed}");
        assert!(tiles_of(&lay.map, Tile::Bench).len() > 20, "seed {seed}");
        assert!(
            tiles_of(&lay.map, Tile::Glass).iter().all(|t| lay.map.holds(*t, Moves::ON_FOOT.wary())),
            "seed {seed}"
        );
    });
}

#[test]
#[ignore]
fn print_floors() {
    for theme in [Theme::Menagerie, Theme::TarPits, Theme::Stronghold, Theme::Laboratory] {
        let lay = generate(theme, &mut Rng::new(4));
        println!("{} start {:?} stairs {:?}", theme.name(), lay.start, lay.stairs);
        for y in 0..lay.map.height {
            println!(
                "{}",
                (0..lay.map.width)
                    .map(|x| if (x, y) == lay.start { '@' } else { lay.map.tile(x, y).glyph() })
                    .collect::<String>()
            );
        }
    }
}
