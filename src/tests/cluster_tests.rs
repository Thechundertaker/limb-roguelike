//! Tests for what came with room-cluster floors (2026-12-15): the stairs'
//! own view (`floors::STAIRS_VISION`), which shows what is around the
//! stairs all floor long without letting the player aim through it, and
//! the rocks in every room (`floors::ROCKS_PER_ROOM`).

use crate::fov;
use crate::game::floors::{ROCKS_PER_ROOM, STAIRS_VISION};
use crate::game::{Action, Game, Shot, DIRECTIONS};
use crate::items::{RangeDef, ROCK};
use crate::map::{distance, Tile};
use crate::ui::inspect::open_target;
use crate::ui::world::{sight, Sight};

const SEEDS: std::ops::Range<u64> = 0..40;

/// Every tile of the map.
fn all_tiles(g: &Game) -> Vec<(i32, i32)> {
    (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| (x, y))).collect()
}

/// Where the rocks lie.
fn rocks(g: &Game) -> Vec<(i32, i32)> {
    g.floor_gear.iter().filter(|(_, x)| std::ptr::eq(x.def, &ROCK)).map(|(p, _)| *p).collect()
}

/// A floor with the player and one creature only. The creature stands on
/// a free floor tile beside the stairs that the player cannot see.
fn guard_by_the_stairs(seed: u64) -> (Game, u32, (i32, i32)) {
    let mut g = Game::new(seed);
    let stairs = g.stairs.expect("stairs");
    g.actors.truncate(2);
    let beside = DIRECTIONS
        .iter()
        .map(|d| (stairs.0 + d.0, stairs.1 + d.1))
        .find(|p| g.map.tile(p.0, p.1) == Tile::Floor && !g.player_sees(*p))
        .expect("floor beside the stairs, out of the player's sight");
    g.actors[1].pos = beside;
    // Creature batch 2: a burrower may spawn buried and a mimic as gear;
    // this guard must be in plain view.
    g.actors[1].rules.b2.buried = false;
    g.actors[1].rules.b2.disguise = None;
    let id = g.actors[1].id;
    (g, id, beside)
}

/// A walkable tile nothing shows: not the player's eyes, not the stairs.
fn dark_tile(g: &Game) -> (i32, i32) {
    all_tiles(g)
        .into_iter()
        .find(|p| g.map.tile(p.0, p.1) == Tile::Floor && !g.in_view(*p) && g.actor_at(*p).is_none())
        .expect("a floor tile out of every view")
}

#[test]
fn slow_the_stairs_show_what_is_around_them_from_the_first_turn() {
    assert_eq!(STAIRS_VISION, 3);
    let mut far = 0;
    for seed in SEEDS {
        let g = Game::new(seed);
        let stairs = g.stairs.expect("stairs");
        let me = g.player().pos;
        let own = fov::field_of_view(&g.map, me, g.player().body.vision());
        let eye = fov::field_of_view(&g.map, stairs, STAIRS_VISION);
        if !g.player_sees(stairs) {
            far += 1;
        }
        assert!(g.in_view(stairs) && g.has_explored(stairs), "seed {seed}: the stairs cannot be missed");
        for t in all_tiles(&g) {
            let i = g.map.index(t).unwrap();
            // The shown view is the two views together, and nothing else.
            assert_eq!(g.visible[i], own[i] || eye[i], "seed {seed}: {t:?}");
            assert_eq!(g.own_view[i], own[i], "seed {seed}: {t:?}");
            assert_eq!(g.in_view(t), g.visible[i], "seed {seed}: {t:?}");
            assert_eq!(g.player_sees(t), own[i], "seed {seed}: {t:?}");
            assert_eq!(g.stairs_show(t), eye[i], "seed {seed}: {t:?}");
            assert_eq!(g.has_explored(t), g.visible[i], "seed {seed}: a new floor, {t:?}");
            let near = distance(stairs, t) <= STAIRS_VISION;
            if near && g.map.line_of_sight(stairs, t) {
                assert!(g.in_view(t) && g.has_explored(t), "seed {seed}: {t:?} is in the stairs' view");
                assert_eq!(sight(&g, t), Sight::InView, "seed {seed}: {t:?}");
            }
            if eye[i] {
                assert!(near, "seed {seed}: {t:?} is past the stairs' range");
            }
            if !near && !own[i] {
                assert!(!g.in_view(t) && !g.has_explored(t), "seed {seed}: {t:?}");
            }
        }
    }
    assert!(far >= SEEDS.count() * 3 / 4, "the stairs start out of the player's sight on most floors ({far})");
}

#[test]
fn walls_and_pillars_block_the_stairs_view() {
    let mut tried = 0;
    for seed in SEEDS {
        let mut g = Game::new(seed);
        let stairs = g.stairs.expect("stairs");
        // A pillar right beside the stairs, with floor behind it.
        let Some(d) = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().find(|d| {
            let (a, b) = ((stairs.0 + d.0, stairs.1 + d.1), (stairs.0 + 2 * d.0, stairs.1 + 2 * d.1));
            g.map.tile(a.0, a.1) == Tile::Floor
                && g.map.tile(b.0, b.1) == Tile::Floor
                && !g.player_sees(a)
                && !g.player_sees(b)
        }) else {
            continue;
        };
        tried += 1;
        let (pillar, behind) = ((stairs.0 + d.0, stairs.1 + d.1), (stairs.0 + 2 * d.0, stairs.1 + 2 * d.1));
        assert!(g.in_view(behind), "seed {seed}: in view before the pillar stands");
        g.map.set(pillar.0, pillar.1, Tile::Wall);
        g.update_fov();
        assert!(g.in_view(pillar), "seed {seed}: the pillar itself is seen");
        assert!(!g.in_view(behind), "seed {seed}: the tile behind the pillar is hidden");
        assert!(!g.stairs_show(behind));
        // A creature behind the pillar is not shown.
        g.actors.truncate(2);
        g.actors[1].pos = behind;
        assert!(g.seen_actor_at(behind).is_none(), "seed {seed}");
        // Whatever the map, nothing without a line from the stairs is shown.
        for t in all_tiles(&g) {
            if !g.player_sees(t) && g.map.is_walkable(t.0, t.1) && !g.map.line_of_sight(stairs, t) {
                assert!(!g.in_view(t), "seed {seed}: {t:?} has no line from the stairs");
            }
        }
    }
    assert!(tried >= 20, "only {tried} floors could be tried");
}

#[test]
fn a_creature_by_the_stairs_is_shown_but_cannot_be_aimed_at() {
    let mut thrown = 0;
    for seed in SEEDS {
        let (mut g, id, pos) = guard_by_the_stairs(seed);
        // Shown: drawn on the map, described on hover, opened by V.
        assert_eq!(sight(&g, pos), Sight::InView, "seed {seed}");
        assert_eq!(g.seen_actor_at(pos).map(|a| a.id), Some(id), "seed {seed}");
        assert_eq!(open_target(&g, Some(pos)), Ok(id), "seed {seed}");
        // Not in the player's own sight: no target, no threat entry, no
        // reason to stop walking.
        assert!(!g.player_sees(pos), "seed {seed}");
        assert!(!g.visible_enemies().contains(&id), "seed {seed}");
        assert!(g.seen_adjacent_enemies().is_empty(), "seed {seed}");
        // And it cannot be shot, even with an attack that reaches
        // anywhere and that would be fine against a creature in sight.
        let me = g.player().pos;
        let near = g.rooms[g.arrival_room.unwrap()]
            .tiles()
            .into_iter()
            .find(|t| g.player_sees(*t) && distance(me, *t) >= 2 && g.actor_at(*t).is_none())
            .expect("a free tile in sight");
        g.actors[1].pos = near;
        assert!(g.visible_enemies().contains(&id), "seed {seed}: in the player's own sight it is a target");
        let anywhere = Some(RangeDef { min: 1, max: 999, falloff: 0.0 });
        let attack = g
            .player()
            .body
            .attacks()
            .into_iter()
            .map(|a| crate::body::Attack { range: anywhere, ..a })
            .find(|a| g.shot_chance(a, id).is_ok())
            .expect("an attack that works in sight");
        g.actors[1].pos = pos;
        assert_eq!(g.shot_chance(&attack, id), Err("Not in sight.".to_string()), "seed {seed}");
        // A real throw at it is refused and costs no turn.
        let rock = g.floor_gear.iter().position(|(_, x)| std::ptr::eq(x.def, &ROCK)).expect("a rock");
        let rock = g.floor_gear.remove(rock).1;
        g.gear.push(rock);
        if let Some(option) = g.shot_options().into_iter().find(|o| matches!(o.shot, Shot::Throw(_))) {
            thrown += 1;
            let turns = g.player().turns;
            assert!(!g.player_act(Action::Shoot { shot: option.shot, target: id }), "seed {seed}: the shot is refused");
            assert_eq!(g.player().turns, turns, "seed {seed}: and costs nothing");
            assert_eq!(g.actor(id).map(|a| a.pos), Some(pos), "seed {seed}");
        }
    }
    assert!(thrown > 0, "no starting body could throw");
}

#[test]
fn the_stairs_view_stays_live_after_the_player_moves() {
    for seed in SEEDS {
        let (mut g, id, beside) = guard_by_the_stairs(seed);
        let stairs = g.stairs.unwrap();
        // Walk about the start room for a while.
        let mut rng = crate::rng::Rng::new(seed);
        for _ in 0..12 {
            let d = DIRECTIONS[rng.range(0, 7) as usize];
            g.player_act(Action::Move(d.0, d.1));
            // Wherever the creature went, it is shown exactly while one
            // of the two views covers its tile.
            if let Some(a) = g.actor(id) {
                let pos = a.pos;
                // (Creature batch 2: unless it dug in or passes for gear.)
                let shown = (g.player_sees(pos) || g.stairs_show(pos)) && !g.is_hidden(a);
                assert_eq!(g.seen_actor_at(pos).is_some(), shown, "seed {seed}");
            }
            assert!(g.in_view(stairs), "seed {seed}: the stairs stay in view");
            let eye = fov::field_of_view(&g.map, stairs, STAIRS_VISION);
            for t in all_tiles(&g) {
                let i = g.map.index(t).unwrap();
                assert_eq!(g.visible[i], g.own_view[i] || eye[i], "seed {seed}: {t:?}");
            }
        }
        let Some(idx) = g.actors.iter().position(|a| a.id == id) else { continue };
        if g.player_sees(beside) {
            continue;
        }
        // It leaves the stairs' view: gone from the map.
        let dark = dark_tile(&g);
        g.actors[idx].pos = dark;
        assert!(g.seen_actor_at(dark).is_none(), "seed {seed}");
        assert!(g.seen_actor_at(beside).is_none(), "seed {seed}");
        assert!(open_target(&g, Some(dark)).is_err(), "seed {seed}");
        // It walks back in: shown again, and still no target.
        g.actors[idx].pos = beside;
        g.actors[idx].rules.b2.buried = false; // creature batch 2: not dug in
        assert_eq!(g.seen_actor_at(beside).map(|a| a.id), Some(id), "seed {seed}");
        assert!(!g.visible_enemies().contains(&id), "seed {seed}");
    }
}

#[test]
fn the_arena_has_no_stairs_view() {
    let mut g = Game::arena(1);
    assert!(g.stairs.is_none());
    for step in 0..4 {
        let me = g.player().pos;
        let range = g.player().body.vision();
        for t in all_tiles(&g) {
            let i = g.map.index(t).unwrap();
            let sees = distance(me, t) <= range && g.map.line_of_sight(me, t);
            assert_eq!(g.visible[i], sees, "step {step}: {t:?}");
            assert_eq!(g.own_view[i], sees, "step {step}: {t:?}");
            assert_eq!(g.player_sees(t), sees, "step {step}: {t:?}");
            assert_eq!(g.in_view(t), sees, "step {step}: {t:?}");
            assert!(!g.stairs_show(t));
            assert!(g.has_explored(t));
        }
        g.player_act(Action::Move(1, 0));
    }
    assert_eq!(g.stairs_state(), None);
    assert!(rocks(&g).is_empty(), "no rocks are scattered in the arena");
}

#[test]
fn every_room_has_two_rocks_on_its_own_floor() {
    assert_eq!(ROCKS_PER_ROOM, 2);
    for seed in SEEDS {
        let g = Game::new(seed);
        let stairs = g.stairs.unwrap();
        let rocks = rocks(&g);
        assert_eq!(rocks.len(), ROCKS_PER_ROOM * g.rooms.len(), "seed {seed}");
        for (r, room) in g.rooms.iter().enumerate() {
            let here = rocks.iter().filter(|p| room.contains(**p)).count();
            assert_eq!(
                here, ROCKS_PER_ROOM,
                "seed {seed}: room {r} (start {:?}, stairs {:?})",
                g.arrival_room, g.stairs_room
            );
        }
        let other_gear: Vec<(i32, i32)> =
            g.floor_gear.iter().filter(|(_, x)| !std::ptr::eq(x.def, &ROCK)).map(|(p, _)| *p).collect();
        for (i, p) in rocks.iter().enumerate() {
            assert_ne!(*p, stairs, "seed {seed}: never on the stairs");
            assert_eq!(g.map.tile(p.0, p.1), Tile::Floor, "seed {seed}: {p:?}");
            assert!(!rocks[..i].contains(p), "seed {seed}: two rocks on {p:?}");
            assert!(!other_gear.contains(p), "seed {seed}: a rock on the room's gear at {p:?}");
        }
    }
}

#[test]
fn the_same_seed_gives_the_same_rocks() {
    for seed in SEEDS {
        let (a, b) = (Game::new(seed), Game::new(seed));
        assert_eq!(rocks(&a), rocks(&b), "seed {seed}");
        assert!(!rocks(&a).is_empty());
    }
    assert_ne!(rocks(&Game::new(1)), rocks(&Game::new(2)));
    // Deeper floors too.
    let (mut a, mut b) = (Game::new(7), Game::new(7));
    a.enter_floor(3);
    b.enter_floor(3);
    assert_eq!(rocks(&a), rocks(&b));
    assert_eq!(rocks(&a).len(), ROCKS_PER_ROOM * a.rooms.len());
}

#[test]
fn shaped_rooms_are_filled_like_any_other() {
    for seed in SEEDS {
        let mut g = Game::new(seed);
        // Every creature stands on a floor tile of the room it belongs
        // to, alone on its tile.
        for (i, a) in g.actors.iter().enumerate().skip(1) {
            let room = a.mind.room.expect("a room");
            assert!(g.rooms[room].contains(a.pos), "seed {seed}: {} outside room {room}", a.name());
            assert_eq!(g.map.tile(a.pos.0, a.pos.1), Tile::Floor, "seed {seed}");
            assert!(g.actors[..i].iter().all(|b| b.pos != a.pos), "seed {seed}: two on {:?}", a.pos);
        }
        // Gear lies on room floor.
        for (p, _) in &g.floor_gear {
            assert!(g.room_at(*p).is_some() && g.map.tile(p.0, p.1) == Tile::Floor, "seed {seed}: {p:?}");
        }
        // A swarm far bigger than the smallest room stops when it is full.
        let small = (0..g.rooms.len()).min_by_key(|r| g.rooms[*r].area()).unwrap();
        let free = g.rooms[small]
            .tiles()
            .into_iter()
            .filter(|t| g.map.tile(t.0, t.1) == Tile::Floor && g.actor_at(*t).is_none())
            .count();
        let kind = g.kinds[0].clone();
        let ids = g.spawn_group(&kind, small, 500);
        assert_eq!(ids.len(), free, "seed {seed}: room {small} of {} tiles", g.rooms[small].area());
    }
}
