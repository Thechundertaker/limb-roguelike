//! The Warren (Chig, 2026-12-26): who fits its low tunnels and what becomes
//! of one that no longer does. Who lives there and that the floor is whole
//! on foot is in `single_type_tests.rs` and `terrain_tests.rs`.

use crate::body::{Body, IdGen, TUNNEL_SIZE};
use crate::creatures::bugs;
use crate::game::cues::{Ground, Sound};
use crate::game::{Action, Game, Species, Temperament, PLAYER_ID};
use crate::map::{distance, Map, Moves, Tile};
use crate::mapgen::{generate, walk_distances_by};
use crate::rng::Rng;
use crate::test_util::{bare_arena, logged, loose, par_seeds, spawn_as, sturdy, sturdy_player, toughen};
use crate::theme::Theme;

/// The bare hall cut in two by rock at x = 6 to 9, with a tunnel through it
/// at y = 4 and nothing else. The player is at (4, 4), west of it.
fn dug(way_round: bool) -> Game {
    let mut g = bare_arena(1, (4, 4));
    for y in 1..g.map.height - 1 {
        for x in 6..=9 {
            let tile = if y == 4 { Tile::Tunnel } else { Tile::Wall };
            if !(way_round && y == 8) {
                g.map.set(x, y, tile);
            }
        }
    }
    g
}

fn small(g: &mut Game) -> Body {
    let flea = bugs::giant_flea(g.ids());
    assert!(flea.size_class() <= TUNNEL_SIZE);
    flea
}

fn east(g: &mut Game) -> bool {
    g.player_act(Action::Move(1, 0))
}

#[test]
fn only_small_bodies_fit() {
    let mut g = dug(false);
    assert!(east(&mut g) && !east(&mut g), "a human is size 3");
    assert!(logged(&g, "Low tunnel: Only bodies of size 2 or less fit, and you are size 3."));
    let flea = small(&mut g);
    g.set_player_body(flea);
    assert!((0..5).all(|_| east(&mut g)));
    assert_eq!(g.player().pos, (10, 4));
    let mut ids = IdGen::default();
    for s in Species::ALL {
        let b = s.body(&mut ids);
        assert_eq!(Tile::Tunnel.holds(b.moves()), b.size_class() <= 2, "{}", s.name());
    }
}

#[test]
fn whoever_grows_too_big_inside_can_only_go_back() {
    let mut g = dug(false);
    let flea = small(&mut g);
    g.set_player_body(flea);
    assert!((0..3).all(|_| east(&mut g)));
    assert_eq!(g.player().pos, (7, 4));
    let human = crate::body::human(g.ids());
    g.set_player_body(human);
    assert!(g.player_act(Action::Wait));
    assert!(logged(&g, "You are too big for this tunnel now!"));
    assert!(!east(&mut g), "not deeper in");
    assert!(logged(&g, "You are too big to go on"));
    assert!((0..2).all(|_| g.player_act(Action::Move(-1, 0))));
    assert!(!east(&mut g), "nor back in");
}

#[test]
fn a_knockback_stops_at_a_tunnel_it_does_not_fit() {
    for (species, x) in [(Species::Lion, 5), (Species::Rat, 6)] {
        let mut g = dug(false);
        let i = sturdy(&mut g, species, (5, 4));
        let id = g.actors[i].id;
        g.test_knock_back(PLAYER_ID, id, 1);
        assert_eq!(g.actor(id).unwrap().pos, (x, 4), "{}", species.name());
    }
}

#[test]
fn sight_does_not_pass_and_nothing_stays_lying_in_one() {
    let mut g = dug(false);
    assert!(!g.player_sees((10, 4)) && g.player_sees((6, 4)));
    loose(&mut g, &crate::body::HUMAN_ARM, (6, 4));
    assert!(g.player_act(Action::Wait));
    assert_eq!(g.floor[0].0, (5, 4));
}

/// It hunts the player, who is past the rock with a way round.
#[test]
fn small_hunters_come_through_and_big_ones_go_round() {
    for (species, through) in [(Species::Rat, true), (Species::Lion, false)] {
        let mut g = dug(true);
        sturdy_player(&mut g);
        let i = spawn_as(&mut g, species, (10, 4), Temperament::Aggressive);
        let id = g.actors[i].id;
        g.actors[i].mind.foe = Some(PLAYER_ID);
        let mut used = false;
        for _ in 0..40 {
            toughen(&mut g);
            g.actors.iter_mut().filter(|a| a.id == id).for_each(|a| a.mind.since_hit = 0);
            g.player_act(Action::Wait);
            let at = g.actor(id).unwrap().pos;
            used |= g.map.tile(at.0, at.1) == Tile::Tunnel;
            if distance(at, g.player().pos) == 1 {
                break;
            }
        }
        assert_eq!(distance(g.actor(id).unwrap().pos, g.player().pos), 1, "{} got here", species.name());
        assert_eq!(used, through, "{}", species.name());
    }
}

/// The tiles of the tunnel that `from` is part of.
fn tunnel_at(map: &Map, from: (i32, i32)) -> Vec<(i32, i32)> {
    let mut tiles = vec![from];
    let mut i = 0;
    while i < tiles.len() {
        let at = tiles[i];
        for next in map.tiles_of(Tile::Tunnel) {
            if distance(at, next) == 1 && !tiles.contains(&next) {
                tiles.push(next);
            }
        }
        i += 1;
    }
    tiles
}

#[test]
fn tunnels_join_two_rooms_and_shorten_the_way_for_the_small() {
    let seen = par_seeds(0..100, |seed| {
        let lay = generate(Theme::Warren, &mut Rng::new(seed));
        let mut left = lay.map.tiles_of(Tile::Tunnel);
        let (mut tunnels, mut without_door) = (0, 0);
        while let Some(first) = left.first().copied() {
            let tunnel = tunnel_at(&lay.map, first);
            left.retain(|t| !tunnel.contains(t));
            let ends: Vec<usize> =
                (0..lay.rooms.len()).filter(|r| tunnel.iter().any(|t| lay.rooms[*r].distance_to(*t) == 1)).collect();
            assert_eq!(ends.len(), 2, "seed {seed}: a tunnel at {first:?} joins {ends:?}");
            assert!(!ends.contains(&lay.stairs_room), "seed {seed}: the stairs room has none");
            without_door += !lay.doors.iter().any(|d| (d.a, d.b) == (ends[0], ends[1])) as usize;
            tunnels += 1;
        }
        // Halfway round the floor a small body is there sooner, or as soon.
        let steps = |moves| walk_distances_by(&lay.map, moves, lay.start);
        let (big, tiny) = (steps(Moves::ON_FOOT), steps(Moves { fits_tunnels: true, ..Moves::ON_FOOT }));
        let sum = |v: &[Option<i32>]| big.iter().zip(v).filter(|(b, _)| b.is_some()).filter_map(|p| *p.1).sum::<i32>();
        assert!(sum(&tiny) <= sum(&big));
        (tunnels, without_door)
    });
    let (all, new) = seen.iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    println!("{} tunnels a floor, {} between rooms with no door", all / 100, new / 100);
    assert!(all >= 700 && new >= 300);
}

#[test]
fn a_squeeze_and_a_step_on_earth_are_heard() {
    let mut g = dug(false);
    g.theme = Theme::Warren;
    let flea = small(&mut g);
    g.set_player_body(flea);
    for want in [Ground::Earth, Ground::Tunnel] {
        assert!(east(&mut g));
        assert!(g.cues.iter().any(|c| c.sound == Sound::Step(want)), "{want:?}");
    }
}
