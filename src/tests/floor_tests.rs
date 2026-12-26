//! Tests for the floors handoff (2026-12-15) through the public API:
//! floor generation and replay from the seed, the player's field of
//! view, the stairs and what is left behind, guardian seals, the creature
//! types and room encounters, kills, followers, the backfill creature,
//! and a fuzz run down several floors. The hooks named `test_...` live at
//! the end of `game::floors`.

use crate::body::{human, Category, IdGen, LimbPos, Part, PartId, HUMAN_ARM, RAT_LEG};
use crate::game::floors::{
    budgets, group_share, group_size, guardian_budgets, room_budget, room_copies, Follower, BACKFILL_MAX_PER_ROOM,
    BACKFILL_TURNS, BUDGET_GROWTH, FLOOR_BUDGETS, FLOOR_GROWTH_BASE, GEAR_ROOM_SHARE, GUARDIAN_BUDGETS, HOARD_GEAR,
    LOW_MUTATION_SHARES, ROOM_BUDGET_GROWTH, ROOM_BUDGET_MULT,
};
use crate::game::garrison::ARMOURY_GEAR;
use crate::game::loose_limbs::LOOSE_LIMBS;
use crate::game::paradise::TREASURES;
use crate::game::special_rooms::SpecialKind;
use crate::game::{Action, Cut, Game, RunState, Species, Temperament, DIRECTIONS, PLAYER_ID};
use crate::items::{Gear, HELMET, KNIFE};
use crate::map::{distance, Tile};
use crate::mapgen::prison::PRISONERS;
use crate::mapgen::{self, CANVAS, ROOMS_MAX, ROOMS_MIN};
use crate::mutate::{self, Kind, Role};
use crate::rng::Rng;
use crate::status::{Status, StatusKind};
use crate::test_util::{find_seed, par_seeds, toughen};
use crate::theme::Theme;

const OPEN_LINE: &str = "The last seal is gone: the stairs are open.";

// ---- Helpers ----

/// Stop every creature from ever taking a turn.
fn freeze(g: &mut Game) {
    for a in g.actors.iter_mut().skip(1) {
        a.energy = -1_000_000_000;
    }
}

/// Put the player somewhere and work out the view from there.
fn teleport(g: &mut Game, pos: (i32, i32)) {
    g.actors.retain(|a| a.is_player() || a.pos != pos);
    g.actors[0].pos = pos;
    g.update_fov();
}

/// Remove every seal carrier, cut the player out of any net, stand on the
/// stairs and take them.
fn go_down(g: &mut Game) {
    g.actors.retain(|a| !a.body.has_seal());
    g.item_hits.netted.retain(|(id, _)| *id != PLAYER_ID);
    let stairs = g.stairs.expect("a generated floor has stairs");
    teleport(g, stairs);
    assert!(g.player_act(Action::Descend), "the open stairs can be taken");
}

fn count_lines(g: &Game, text: &str) -> usize {
    g.log.iter().filter(|l| l.contains(text)).count()
}

/// A room that is neither the start room nor the stairs room.
fn other_room(g: &Game) -> usize {
    (0..g.rooms.len()).find(|r| Some(*r) != g.arrival_room && Some(*r) != g.stairs_room).expect("12 rooms or more")
}

/// A door tile: a walkable tile outside every room (doors belong to no
/// room, and there are no corridors).
fn door_tile(g: &Game) -> (i32, i32) {
    (0..g.map.height)
        .flat_map(|y| (0..g.map.width).map(move |x| (x, y)))
        .find(|p| g.map.is_walkable(p.0, p.1) && g.room_at(*p).is_none())
        .expect("a door")
}

/// A free floor tile next to `pos` (east of it if that one is free). A
/// tile beside a room tile can be rock: a pillar, or the edge of a
/// round or three-cornered room.
fn beside(g: &Game, pos: (i32, i32)) -> (i32, i32) {
    [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)]
        .iter()
        .map(|d| (pos.0 + d.0, pos.1 + d.1))
        .find(|t| g.map.tile(t.0, t.1) == Tile::Floor && g.actor_at(*t).is_none())
        .expect("a free floor tile beside it")
}

/// Somewhere to stand in a room well away from the arrival room: the
/// stairs tile (the stairs room is the farthest room from the start).
/// The corner of a room's box won't do: it can be rock.
fn far_spot(g: &Game) -> (i32, i32) {
    g.stairs.expect("a generated floor has stairs")
}

/// What the player sees with their own eyes, tile by tile, row by row.
/// (`Game::visible` may hold more than that: what the stairs show.)
fn own_view(g: &Game) -> Vec<bool> {
    (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| (x, y))).map(|p| g.player_sees(p)).collect()
}

/// Whether a room is a plain rectangle with no pillar in it.
fn plain_room(r: &crate::map::Room) -> bool {
    r.area() == r.w * r.h
}

/// The seal on a creature.
fn seal_of(g: &Game, id: u32) -> PartId {
    g.actor(id).unwrap().body.parts.iter().find(|p| p.is_seal()).expect("a seal").id
}

/// What the creature holds, wears and carries, by name.
fn gear_of(a: &crate::game::Actor) -> Vec<String> {
    let mut out: Vec<String> = a.body.clone().strip_gear().iter().map(|g| g.label()).collect();
    out.extend(a.mind.pack.iter().map(|g| format!("pack {}", g.label())));
    out.sort();
    out
}

/// The floor's shape: every tile, the rooms, the start and the stairs.
fn layout(g: &Game) -> String {
    let tiles: String = (0..g.map.height)
        .flat_map(|y| (0..g.map.width).map(move |x| (x, y)))
        // A Jungle's plants, whoever has walked on them since.
        .map(|p| Some(g.map.tile(p.0, p.1)).filter(|t| *t != Tile::Trampled).unwrap_or(Tile::Plants).glyph())
        .collect();
    format!("{tiles} {:?} {:?} {:?} {:?} {:?}", g.rooms, g.arrival, g.arrival_room, g.stairs, g.stairs_room)
}

/// The floor's creature types.
fn kinds(g: &Game) -> Vec<String> {
    g.kinds.iter().map(|k| format!("{:?} {} {} {:?}", k.role, k.name, k.points, k.changes)).collect()
}

/// Every creature: what it is, the room it belongs to and its gear, and
/// with `places` also where it stands.
fn creatures(g: &Game, places: bool) -> Vec<String> {
    let mut out: Vec<String> = g
        .actors
        .iter()
        .skip(1)
        .map(|a| {
            let at = if places { format!("{:?}", a.pos) } else { String::new() };
            format!(
                "{:?} {} room {:?} {at} parts {} gear {:?}",
                a.role,
                a.name(),
                a.mind.room,
                a.body.parts.len(),
                gear_of(a)
            )
        })
        .collect();
    out.sort();
    out
}

fn lying_gear(g: &Game) -> Vec<String> {
    let mut out: Vec<String> = g.floor_gear.iter().map(|(p, gear)| format!("{p:?} {}", gear.label())).collect();
    out.sort();
    out
}

/// Random steps (bumping into whatever is in the way) for some turns.
fn wander(g: &mut Game, rng: &mut Rng, turns: usize) {
    for _ in 0..turns {
        let d = DIRECTIONS[rng.range(0, 7) as usize];
        g.player_act(Action::Move(d.0, d.1));
        g.player_act(Action::PickUp);
    }
}

/// A new run with nothing alive on floor 1 but the player.
fn empty_floor(seed: u64) -> Game {
    let mut g = Game::new(seed);
    g.enemy_gear_chance = 0;
    g.actors.truncate(1);
    // Consumables build: floor organs would rot into mulch on the stairs.
    g.floor_consumables.clear();
    // A nest holds some mulch.
    g.mulch_piles.clear();
    g
}

/// Two free tiles of the start room, away from the player.
fn two_spots(g: &Game) -> ((i32, i32), (i32, i32)) {
    let room = g.rooms[g.arrival_room.unwrap()];
    let tiles: Vec<(i32, i32)> = room.tiles().into_iter().filter(|t| distance(*t, g.player().pos) >= 2).collect();
    (tiles[0], tiles[tiles.len() - 1])
}

/// A guardian copy of one of the floor's low types on `pos`, frozen.
fn guardian_copy(g: &mut Game, pos: (i32, i32)) -> u32 {
    let kind = Kind { role: Role::Guardian, ..g.kinds[0].clone() };
    let id = g.spawn_kind(&kind, pos, g.stairs_room);
    freeze(g);
    id
}

// ---- 1. Floor generation ----

#[test]
fn a_new_run_starts_in_a_room_on_a_floor_of_12_to_20_connected_rooms() {
    for seed in 0..40 {
        let g = Game::new(seed);
        assert!(g.map.width <= CANVAS && g.map.height <= CANVAS, "seed {seed}");
        assert!((ROOMS_MIN..=ROOMS_MAX).contains(&g.rooms.len()), "seed {seed}: {} rooms", g.rooms.len());
        assert_eq!((ROOMS_MIN, ROOMS_MAX), (12, 20));
        assert_eq!(g.depth, 1);
        let start = g.arrival_room.expect("a start room");
        assert_eq!(g.player().pos, g.arrival);
        assert!(g.rooms[start].contains(g.player().pos), "seed {seed}: the player starts in a room");
        let steps = mapgen::walk_distances(&g.map, g.arrival);
        for r in &g.rooms {
            for t in r.tiles() {
                assert!(steps[g.map.index(t).unwrap()].is_some(), "seed {seed}: room tile {t:?} can't be reached");
            }
        }
        // The edge of the map is wall all round.
        for x in 0..g.map.width {
            assert!(!g.map.is_walkable(x, 0) && !g.map.is_walkable(x, g.map.height - 1));
        }
        for y in 0..g.map.height {
            assert!(!g.map.is_walkable(0, y) && !g.map.is_walkable(g.map.width - 1, y));
        }
    }
}

#[test]
fn the_one_stairs_tile_is_in_the_room_farthest_from_the_start_by_walking() {
    for seed in 0..40 {
        let g = Game::new(seed);
        let stairs = g.stairs.expect("stairs");
        let all: Vec<(i32, i32)> = (0..g.map.height)
            .flat_map(|y| (0..g.map.width).map(move |x| (x, y)))
            .filter(|p| g.map.tile(p.0, p.1) == Tile::Stairs)
            .collect();
        assert_eq!(all, vec![stairs], "seed {seed}: exactly one stairs tile");
        let room = g.stairs_room.unwrap();
        assert_ne!(Some(room), g.arrival_room, "seed {seed}");
        assert!(g.rooms[room].contains(stairs));
        let steps = mapgen::walk_distances(&g.map, g.arrival);
        let far = |r: usize| steps[g.map.index(g.rooms[r].center()).unwrap()].unwrap();
        for r in 0..g.rooms.len() {
            if Some(r) != g.arrival_room {
                assert!(far(r) <= far(room), "seed {seed}: room {r} is farther than the stairs room");
            }
        }
    }
}

#[test]
fn slow_the_same_seed_gives_the_same_run_twice() {
    for seed in [0, 5, 77] {
        let (mut a, mut b) = (Game::new(seed), Game::new(seed));
        let same = |a: &Game, b: &Game| {
            assert_eq!(layout(a), layout(b), "seed {seed}");
            assert_eq!(kinds(a), kinds(b), "seed {seed}");
            assert_eq!(creatures(a, true), creatures(b, true), "seed {seed}");
            assert_eq!(lying_gear(a), lying_gear(b), "seed {seed}");
            assert_eq!(a.visible, b.visible);
            assert_eq!(a.explored, b.explored);
            assert_eq!(a.log, b.log, "seed {seed}");
            assert_eq!((a.score, a.kills, a.mulch, a.player_turns), (b.score, b.kills, b.mulch, b.player_turns));
            let hp = |g: &Game| {
                g.actors.iter().map(|x| x.body.parts.iter().map(|p| p.hp).collect()).collect::<Vec<Vec<i32>>>()
            };
            assert_eq!(hp(a), hp(b), "seed {seed}");
        };
        same(&a, &b);
        // The same keys give the same run, fights and all.
        let (mut ra, mut rb) = (Rng::new(9), Rng::new(9));
        wander(&mut a, &mut ra, 200);
        wander(&mut b, &mut rb, 200);
        same(&a, &b);
    }
}

#[test]
fn slow_a_seed_gives_the_same_floors_whatever_the_player_did_on_the_way() {
    for seed in [1, 2, 3, 4] {
        // One player runs straight for the stairs; the other wanders,
        // fights and picks things up first, differently on every floor.
        let mut quick = Game::new(seed);
        let mut slow = Game::new(seed);
        let mut rng = Rng::new(seed + 100);
        for depth in 2..=4 {
            go_down(&mut quick);
            toughen(&mut slow);
            wander(&mut slow, &mut rng, 120);
            assert_eq!(slow.state, RunState::Playing);
            go_down(&mut slow);
            assert_eq!((quick.depth, slow.depth), (depth, depth));
            assert_eq!(layout(&quick), layout(&slow), "seed {seed} floor {depth}");
            assert_eq!(kinds(&quick), kinds(&slow), "seed {seed} floor {depth}");
            // One turn has passed since arriving, so creatures may have
            // stepped, and two that spawned next to each other may have
            // fought (the combat rolls differ between the two runs, and a
            // player still slowed from above gives them more turns): compare
            // everything but where they stand and what fighting changes
            // (parts and held gear). The loop below checks those exactly,
            // the moment each floor is made.
            // A creature may also die in that turn (more fights since item
            // generation gave creatures thrown weapons), so each run's
            // creatures are those of the floor as made, less at most a
            // couple, never more or different.
            let unfought = |g: &Game| {
                creatures(g, false)
                    .into_iter()
                    .map(|c| c.split(" parts ").next().unwrap_or_default().to_string())
                    .collect::<Vec<_>>()
            };
            let mut made = Game::new(seed);
            // By way of the floors above, whose looks the stairs go by.
            for d in 2..=depth {
                made.enter_floor(d);
            }
            for g in [&quick, &slow] {
                let mut left = unfought(&made);
                for c in unfought(g) {
                    let i = left.iter().position(|x| *x == c);
                    assert!(i.is_some(), "seed {seed} floor {depth}: {c} not on the floor as made");
                    left.remove(i.unwrap());
                }
                assert!(left.len() <= 2, "seed {seed} floor {depth}: gone in one turn: {left:?}");
            }
        }
        // The moment a floor is made it is the same to the tile, for a
        // player fresh from floor 1 and one who played down to it.
        for depth in 2..=5 {
            let mut fresh = Game::new(seed);
            // What the stairs offer goes by the looks of the floors above.
            fresh.theme = slow.theme;
            fresh.themes_taken = slow.themes_taken.clone();
            // Which junk comes next goes by how much there was.
            fresh.junk_placed = slow.junk_placed;
            fresh.enter_floor(depth);
            slow.enter_floor(depth);
            assert_eq!(layout(&fresh), layout(&slow), "seed {seed} floor {depth}");
            assert_eq!(kinds(&fresh), kinds(&slow), "seed {seed} floor {depth}");
            assert_eq!(creatures(&fresh, true), creatures(&slow, true), "seed {seed} floor {depth}");
            assert_eq!(lying_gear(&fresh), lying_gear(&slow), "seed {seed} floor {depth}");
        }
    }
}

#[test]
fn different_floors_and_different_seeds_differ() {
    let mut g = Game::new(11);
    let first = layout(&g);
    g.enter_floor(2);
    assert_ne!(first, layout(&g));
    assert_ne!(first, layout(&Game::new(12)));
}

// ---- 2. Field of view ----

#[test]
fn the_player_sees_the_room_they_stand_in_out_to_their_vision_range() {
    // Tiles of plain rectangular start rooms checked, and tiles in range
    // that a pillar (or a shaped room's own rock) hides.
    let (mut plain, mut hidden) = (0, 0);
    for seed in 0..20 {
        let mut g = empty_floor(seed);
        let b = human(g.ids());
        g.set_player_body(b);
        g.update_fov();
        let range = g.player().body.vision();
        assert!(range > 0);
        let me = g.player().pos;
        let room = g.rooms[g.arrival_room.unwrap()];
        for t in room.tiles() {
            // In range and nothing in the way (a pillar, or the rock
            // round a room that is not a rectangle).
            assert_eq!(g.player_sees(t), distance(me, t) <= range && g.map.line_of_sight(me, t), "seed {seed}: {t:?}");
            if plain_room(&room) {
                plain += 1;
                assert_eq!(g.player_sees(t), distance(me, t) <= range, "seed {seed}: {t:?} in a plain rectangle");
            } else if distance(me, t) <= range && !g.player_sees(t) {
                hidden += 1;
            }
        }
        for y in 0..g.map.height {
            for x in 0..g.map.width {
                if g.player_sees((x, y)) {
                    assert!(distance(me, (x, y)) <= range, "seed {seed}: sees past the range");
                    assert!(g.has_explored((x, y)));
                }
            }
        }
    }
    assert!(plain > 0, "no start room was a plain rectangle");
    assert!(hidden > 0, "no pillar hid a tile of a start room");
}

#[test]
fn a_longer_or_shorter_vision_range_changes_what_is_seen() {
    // The species with the shortest and the longest sight.
    let sight = |s: &Species| s.body(&mut IdGen::default()).vision();
    let near = *Species::ALL.iter().min_by_key(|s| sight(s)).unwrap();
    let far = *Species::ALL.iter().max_by_key(|s| sight(s)).unwrap();
    assert!(sight(&near) < sight(&far));
    for seed in 0..10 {
        let mut g = empty_floor(seed);
        let mut seen = Vec::new();
        for s in [near, far] {
            let b = s.body(g.ids());
            g.set_player_body(b);
            g.update_fov();
            let range = g.player().body.vision();
            assert_eq!(range, sight(&s));
            let me = g.player().pos;
            let tiles: Vec<(i32, i32)> = (0..g.map.height)
                .flat_map(|y| (0..g.map.width).map(move |x| (x, y)))
                .filter(|p| g.player_sees(*p))
                .collect();
            assert!(tiles.iter().all(|t| distance(me, *t) <= range), "seed {seed}");
            let room = g.rooms[g.arrival_room.unwrap()];
            for t in room.tiles() {
                // A pillar in the room can hide what is behind it.
                let clear = plain_room(&room) || g.map.line_of_sight(me, t);
                assert_eq!(g.player_sees(t), distance(me, t) <= range && clear, "seed {seed}: {t:?}");
            }
            seen.push(tiles);
        }
        assert!(seen[0].len() < seen[1].len(), "seed {seed}: longer sight sees more");
        assert!(seen[0].iter().all(|t| seen[1].contains(t)), "seed {seed}: and everything shorter sight sees");
    }
}

#[test]
fn moving_updates_the_view_and_explored_tiles_are_remembered() {
    let mut g = empty_floor(3);
    let start = g.player().pos;
    // (In view: what the player sees, and what the stairs show of the
    // tiles round them.)
    let before = g.visible.clone();
    assert_eq!(g.explored, before, "a new floor: only what is in view is explored");
    assert!(own_view(&g).iter().zip(&before).all(|(own, shown)| !*own || *shown), "what the player sees is in view");
    // Walk toward another room.
    let goal = g.rooms[other_room(&g)].center();
    let path = g.path(start, goal).expect("rooms connect");
    for step in &path {
        let me = g.player().pos;
        assert!(g.player_act(Action::Move(step.0 - me.0, step.1 - me.1)));
        assert_eq!(
            own_view(&g),
            crate::fov::field_of_view(&g.map, g.player().pos, g.player().body.vision()),
            "the view follows the player"
        );
    }
    assert_eq!(g.player().pos, goal);
    assert_ne!(g.visible, before);
    assert!(!g.player_sees(start), "the start is out of view from the other room");
    assert!(g.has_explored(start), "but remembered");
    for (i, was) in before.iter().enumerate() {
        assert!(!*was || g.explored[i], "everything seen on the way stays explored");
    }
    assert!(g.explored.iter().filter(|e| **e).count() > before.iter().filter(|e| **e).count());
}

#[test]
fn what_was_explored_is_forgotten_on_a_new_floor() {
    let mut g = empty_floor(4);
    let goal = g.rooms[other_room(&g)].center();
    teleport(&mut g, goal);
    go_down(&mut g);
    assert_eq!(g.explored.len(), (g.map.width * g.map.height) as usize);
    assert_eq!(g.explored, g.visible, "only the view from the arrival point is explored");
    assert!(g.player_sees(g.arrival));
}

#[test]
fn only_creatures_in_view_are_listed_as_visible() {
    for seed in 0..15 {
        let mut g = Game::new(seed);
        freeze(&mut g);
        // Everything listed stands on a tile in view, and nothing in view is left out.
        for a in g.actors.iter().skip(1) {
            assert_eq!(
                g.visible_enemies().contains(&a.id),
                g.player_sees(a.pos) && !g.is_hidden(a),
                "seed {seed} {}",
                a.name()
            );
        }
        let near = beside(&g, g.arrival);
        let hidden = (0..g.rooms.len())
            .map(|r| g.rooms[r].center())
            .find(|c| !g.player_sees(*c) && g.actor_at(*c).is_none() && g.map.tile(c.0, c.1) == Tile::Floor)
            .expect("a room out of view");
        let a = g.add_test_enemy(Species::Rat, near);
        let b = g.add_test_enemy(Species::Rat, hidden);
        freeze(&mut g);
        assert!(g.visible_enemies().contains(&a), "seed {seed}: a rat beside the player is seen");
        assert!(!g.visible_enemies().contains(&b), "seed {seed}: a rat in an unseen room is not");
        // Walk the player over: now it is.
        let next = beside(&g, hidden);
        teleport(&mut g, next);
        assert!(g.visible_enemies().contains(&b), "seed {seed}");
        assert!(!g.visible_enemies().contains(&a), "seed {seed}");
    }
}

// ---- 3. Stairs ----

#[test]
fn the_stairs_can_only_be_taken_from_the_stairs_tile() {
    let mut g = empty_floor(1);
    let turns = g.player_turns;
    assert!(!g.on_stairs());
    assert!(!g.player_act(Action::Descend));
    assert_eq!(g.log.last().unwrap(), "There are no stairs here.");
    assert_eq!((g.player_turns, g.depth), (turns, 1), "no time passes");
    // One step short is still not on them.
    let stairs = g.stairs.unwrap();
    let short = beside(&g, stairs);
    teleport(&mut g, short);
    assert!(!g.player_act(Action::Descend));
    assert_eq!((g.player_turns, g.depth), (turns, 1));
}

#[test]
fn the_stairs_are_refused_while_a_seal_is_left_and_no_time_passes() {
    let mut g = Game::new(2);
    freeze(&mut g);
    let stairs = g.stairs.unwrap();
    teleport(&mut g, stairs);
    let seals = g.seals();
    assert!(seals >= 1);
    let (turns, floor_turns) = (g.player_turns, g.floor_turns);
    assert!(!g.player_act(Action::Descend));
    assert!(g.log.last().unwrap().starts_with("The stairs are sealed"), "{:?}", g.log.last());
    assert_eq!((g.player_turns, g.floor_turns, g.depth), (turns, floor_turns, 1));
    // Kill all but one seal carrier: still shut.
    let carriers: Vec<u32> = g.actors.iter().filter(|a| a.body.has_seal()).map(|a| a.id).collect();
    for id in &carriers[1..] {
        g.test_kill(*id, "you");
    }
    assert_eq!(g.seals(), 1);
    assert!(!g.player_act(Action::Descend));
    assert_eq!(g.log.last().unwrap(), "The stairs are sealed: 1 seal is left on this floor.");
    g.test_kill(carriers[0], "you");
    assert!(g.player_act(Action::Descend));
    assert_eq!(g.depth, 2);
}

#[test]
fn taking_the_stairs_costs_one_turn_and_the_player_keeps_everything_they_carry() {
    let mut g = empty_floor(6);
    let b = human(g.ids());
    g.set_player_body(b);
    // A wound, a status, a carried part, carried gear, held gear, mulch.
    let arm = g.player().body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_ARM)).unwrap().id;
    g.actors[0].body.damage(arm, 2);
    g.actors[0].status.add(Status {
        kind: StatusKind::Slow,
        power: 10,
        turns: 50,
        source: "rat",
        part: None,
        fresh: false,
        uses: 0,
    });
    let spare = Part::new(g.ids().next(), &RAT_LEG, LimbPos::Lower);
    g.inventory.push(spare);
    let helmet = Gear::new(g.ids().next(), &HELMET);
    g.gear.push(helmet);
    let knife = Gear::new(g.ids().next(), &KNIFE);
    let hand = g.player().body.hands()[0];
    assert!(g.actors[0].body.hold(hand, knife).is_ok());
    g.mulch = 17;
    g.score = 12.5;
    g.kills = 3;
    let parts: Vec<PartId> = g.player().body.parts.iter().map(|p| p.id).collect();
    let held = gear_of(g.player());
    let turns = g.player_turns;
    go_down(&mut g);
    assert_eq!(g.depth, 2);
    assert_eq!(g.player_turns, turns + 1, "exactly one turn");
    assert_eq!(g.floor_turns, 1);
    assert_eq!(g.player().pos, g.arrival);
    assert_eq!(g.player().body.parts.iter().map(|p| p.id).collect::<Vec<_>>(), parts);
    let arm = g.player().body.part(arm).unwrap();
    assert!(arm.hp < arm.max_hp(), "wounds are kept");
    assert!(g.player().status.has(StatusKind::Slow), "statuses are kept");
    assert_eq!(g.inventory.len(), 1);
    assert_eq!(g.gear.len(), 1);
    assert_eq!(gear_of(g.player()), held);
    assert_eq!(g.mulch, 17, "nothing was left behind, so no mulch is added");
    assert_eq!((g.score, g.kills), (12.5, 3), "score and kills are untouched");
    assert_eq!(count_lines(&g, "You take the stairs down to floor 2."), 1);
    assert_eq!(count_lines(&g, "left behind"), 0);
}

#[test]
fn loose_parts_left_behind_rot_into_half_their_full_value_rounded_once_on_the_total() {
    // Rounding: each part's full mulch value is already a whole number;
    // the halves are added up and the total is rounded once, half up
    // (3 + 3 + 3 -> 4.5 -> 5), rather than rounding each part (2 + 2 + 2).
    for seed in 0..12 {
        let mut g = empty_floor(seed);
        g.mulch = 5;
        // Parts all over the floor, some hurt, most never seen.
        let mut rng = Rng::new(seed);
        let mut full = 0;
        let mut n = 0;
        for r in 0..g.rooms.len() {
            let species = Species::ALL[rng.index(Species::ALL.len())];
            let body = species.body(g.ids());
            let pos = g.rooms[r].center();
            for mut p in body.parts.into_iter().take(1 + r % 3) {
                p.slots.clear();
                full += p.def.full_mulch_value();
                assert_eq!(p.def.full_mulch_value(), p.spare_mulch_value());
                // Damage does not lower what it rots into: it is the full value.
                p.hp = 1;
                g.floor.push((pos, p));
                n += 1;
            }
        }
        let expect = (full as f32 * 0.5).round() as u32;
        // Gear and mulch piles lying about.
        let old_gear: Vec<_> = g.floor_gear.iter().map(|(_, x)| x.id).collect();
        assert!(!old_gear.is_empty());
        let old_parts: Vec<_> = g.floor.iter().map(|(_, p)| p.id).collect();
        let old_pile = (g.rooms[0].center(), 40);
        g.mulch_piles.push(old_pile);
        go_down(&mut g);
        assert_eq!(g.mulch, 5 + expect, "seed {seed}");
        assert_eq!(
            count_lines(&g, &format!("{n} parts left behind rot into {expect} mulch.")),
            1,
            "seed {seed}: {:?}",
            g.log.last()
        );
        // Creatures on the new floor may already have fought (a shot
        // that hits a bystander starts a fight), so only the old floor's
        // parts are checked.
        assert!(g.floor.iter().all(|(_, p)| !old_parts.contains(&p.id)), "no loose part comes along");
        assert!(g.floor_gear.iter().all(|(_, x)| !old_gear.contains(&x.id)), "gear left behind is destroyed");
        assert!(!g.mulch_piles.contains(&old_pile), "mulch piles left lying are lost");
    }
}

#[test]
fn one_part_left_behind_is_worded_in_the_singular() {
    let mut g = empty_floor(1);
    let p = Part::new(g.ids().next(), &HUMAN_ARM, LimbPos::Upper);
    let half = (p.def.full_mulch_value() as f32 * 0.5).round() as u32;
    g.floor.push((g.arrival, p));
    go_down(&mut g);
    assert_eq!(g.log.last().unwrap(), &format!("1 part left behind rots into {half} mulch."));
}

// ---- 4. Seals ----

#[test]
fn every_guardian_creature_has_exactly_one_seal_and_nothing_else_has_any() {
    for seed in 0..40 {
        let g = Game::new(seed);
        let mut guardians = 0;
        for a in g.actors.iter().skip(1) {
            let seals = a.body.parts.iter().filter(|p| p.is_seal()).count();
            if a.role == Some(Role::Guardian) {
                guardians += 1;
                assert_eq!(seals, 1, "seed {seed}");
                let seal = a.body.parts.iter().find(|p| p.is_seal()).unwrap();
                assert_eq!(seal.name(), "seal");
                assert!(a.body.holder_of(seal.id).is_some(), "the seal hangs from a part");
            } else {
                assert_eq!(seals, 0, "seed {seed}");
            }
        }
        assert!(guardians >= 1, "seed {seed}");
        assert_eq!(g.seals(), guardians);
        assert!(!g.player().body.has_seal());
    }
}

#[test]
fn the_stairs_open_once_when_the_last_seal_carrier_dies() {
    for seed in 0..25 {
        let mut g = Game::new(seed);
        freeze(&mut g);
        let carriers: Vec<u32> = g.actors.iter().filter(|a| a.body.has_seal()).map(|a| a.id).collect();
        for (i, id) in carriers.iter().enumerate() {
            assert_eq!(count_lines(&g, OPEN_LINE), 0, "seed {seed}: still sealed");
            g.test_kill(*id, "you");
            assert_eq!(g.seals(), carriers.len() - i - 1, "seed {seed}");
        }
        assert_eq!(count_lines(&g, OPEN_LINE), 1, "seed {seed}");
        // More deaths don't say it again.
        let rest: Vec<u32> = g.actors.iter().skip(1).map(|a| a.id).collect();
        for id in rest {
            g.test_kill(id, "you");
        }
        assert_eq!(count_lines(&g, OPEN_LINE), 1, "seed {seed}");
        assert!(g.floor.iter().all(|(_, p)| !p.is_seal()), "seed {seed}: no seal lies on the floor");
        assert!(g.inventory.iter().all(|p| !p.is_seal()));
    }
}

#[test]
fn a_seal_cut_off_or_destroyed_crumbles_and_opens_the_stairs_with_its_creature_alive() {
    for how in [Cut::Sever, Cut::Destroy] {
        let mut g = empty_floor(8);
        let (spot, _) = two_spots(&g);
        let id = guardian_copy(&mut g, spot);
        let seal = seal_of(&g, id);
        let parts = g.actor(id).unwrap().body.parts.len();
        g.test_cut(id, seal, "you", how);
        assert_eq!(g.seals(), 0);
        assert_eq!(g.actor(id).unwrap().body.parts.len(), parts - 1, "only the seal came off");
        assert!(g.floor.is_empty(), "{how:?}: the seal never drops");
        assert!(g.mulch_piles.is_empty(), "{how:?}: and gives no mulch");
        assert_eq!((g.score, g.kills), (0.0, 0));
        assert_eq!(count_lines(&g, OPEN_LINE), 1);
        if how == Cut::Sever {
            assert_eq!(count_lines(&g, "The seal crumbles to dust."), 1);
        }
        let stairs = g.stairs.unwrap();
        teleport(&mut g, stairs);
        assert!(g.player_act(Action::Descend), "{how:?}: the stairs are open with the guardian alive");
    }
}

/// `guardian_and_twin`'s game, spots, creatures and the parts that hold the seal.
type GuardianAndTwin = (Game, (i32, i32), (i32, i32), u32, u32, PartId, PartId);

/// `a_seal_lost_with_the_part_it_hangs_from_crumbles_too`'s floor: a
/// guardian copy of the first low type at `a` and the same creature without a
/// seal at `b`, frozen. Also the guardian's part that holds the seal and the
/// twin's matching part.
fn guardian_and_twin(seed: u64, chance: i32) -> GuardianAndTwin {
    let mut g = empty_floor(seed);
    g.mulch_chance = chance;
    let (a, b) = two_spots(&g);
    let id = guardian_copy(&mut g, a);
    // The same creature without a seal, to compare what falls.
    let plain = g.kinds[0].clone();
    let twin = g.spawn_kind(&plain, b, None);
    freeze(&mut g);
    let holder = g.actor(id).unwrap().body.holder_of(seal_of(&g, id)).unwrap().0;
    let twin_holder = {
        let (guardian, other) = (&g.actor(id).unwrap().body, &g.actor(twin).unwrap().body);
        let i = guardian.parts.iter().position(|p| p.id == holder).unwrap();
        other.parts[i].id
    };
    (g, a, b, id, twin, holder, twin_holder)
}

#[test]
fn a_seal_lost_with_the_part_it_hangs_from_crumbles_too() {
    // A floor whose first low type lives on without the part that holds
    // the seal (a dead guardian rots its guardian-only parts into mulch too), and
    // whose copies don't pick their own element (golem, elemental, jotun),
    // so guardian and twin drop the same.
    let seed = find_seed(9..109, |seed| {
        let (mut g, _, _, id, _, holder, _) = guardian_and_twin(seed, 0);
        if mutate::picks_random_element(g.kinds[0].species) {
            return None;
        }
        g.test_cut(id, holder, "you", Cut::Sever);
        g.actor(id).is_some().then_some(seed)
    });
    for chance in [0, 100] {
        let (mut g, a, b, id, twin, holder, twin_holder) = guardian_and_twin(seed, chance);
        g.test_cut(id, holder, "you", Cut::Sever);
        g.test_cut(twin, twin_holder, "you", Cut::Sever);
        assert_eq!(g.seals(), 0);
        assert_eq!(count_lines(&g, OPEN_LINE), 1);
        assert!(g.floor.iter().all(|(_, p)| !p.is_seal()), "chance {chance}");
        let dropped = |pos| g.floor.iter().filter(|(p, _)| *p == pos).count();
        assert_eq!(dropped(a), dropped(b), "chance {chance}: the seal adds no loose part");
        assert_eq!(g.mulch_at(a), g.mulch_at(b), "chance {chance}: and no mulch");
        assert_eq!(count_lines(&g, "The seal crumbles to dust."), 1);
    }
}

#[test]
fn a_seal_on_a_corpse_gives_no_part_no_mulch_and_no_points() {
    for chance in [0, 100] {
        let mut g = empty_floor(10);
        g.mulch_chance = chance;
        let (a, b) = two_spots(&g);
        let id = guardian_copy(&mut g, a);
        let plain = g.kinds[0].clone();
        let twin = g.spawn_kind(&plain, b, None);
        freeze(&mut g);
        assert_eq!(g.actor(id).unwrap().points, g.actor(twin).unwrap().points, "the seal is not worth points");
        assert_eq!(g.actor(id).unwrap().points, plain.points);
        g.test_kill(id, "you");
        g.test_kill(twin, "you");
        assert_eq!(g.kills, 2);
        assert_eq!(g.score, 2.0 * plain.points);
        assert!(g.floor.iter().all(|(_, p)| !p.is_seal()), "chance {chance}");
        let dropped = |pos| g.floor.iter().filter(|(p, _)| *p == pos).count();
        assert_eq!(dropped(a), dropped(b), "chance {chance}");
        assert_eq!(g.mulch_at(a), g.mulch_at(b), "chance {chance}");
        assert_eq!(count_lines(&g, OPEN_LINE), 1);
    }
}

#[test]
fn a_seal_carrier_killed_by_another_creature_out_of_sight_still_opens_the_stairs_and_says_so() {
    let mut g = Game::new(12);
    freeze(&mut g);
    let carriers: Vec<u32> = g.actors.iter().filter(|a| a.body.has_seal()).map(|a| a.id).collect();
    assert!(carriers.iter().all(|id| !g.player_sees(g.actor(*id).unwrap().pos)));
    let log = g.log.len();
    // A fight between creatures the player can't see is silent.
    g.test_set_mute(true);
    for id in carriers {
        g.test_kill(id, "rat");
    }
    g.test_set_mute(false);
    assert_eq!(g.seals(), 0);
    assert_eq!((g.score, g.kills), (0.0, 0), "not the player's kills");
    assert_eq!(g.log[log..], [OPEN_LINE.to_string()], "the one thing the player hears of it");
}

#[test]
fn the_player_can_aim_at_a_seal_and_break_it() {
    let mut g = empty_floor(13);
    let b = human(g.ids());
    g.set_player_body(b);
    // A guardian that frightens when hit (a chattering skull) must not make
    // the player panic and back off mid-test.
    crate::test_util::graft(&mut g, 0, &crate::creatures::mundane_b3::FEARLESS_HEART, None);
    let next = beside(&g, g.player().pos);
    let id = guardian_copy(&mut g, next);
    let seal = seal_of(&g, id);
    // The rest of the guardian is far too tough to kill by accident.
    for p in g.actors.iter_mut().find(|a| a.id == id).unwrap().body.parts.iter_mut().filter(|p| !p.is_seal()) {
        p.hp = 1_000_000;
    }
    let attack = g.best_attack(g.player(), g.actor(id).unwrap()).expect("a human can punch");
    for _ in 0..400 {
        if g.seals() == 0 {
            break;
        }
        toughen(&mut g);
        assert!(g.player_act(Action::Attack { target: id, attack, aim: Some(seal) }));
    }
    assert_eq!(g.seals(), 0, "aimed hits wear the seal down");
    assert!(g.actor(id).is_some());
    assert_eq!(count_lines(&g, OPEN_LINE), 1);
    assert!(g.floor.iter().all(|(_, p)| !p.is_seal()));
    assert!(g.log.iter().any(|l| l.contains("'s seal is ")), "the log calls it a seal");
}

#[test]
fn a_guardian_phoenix_that_rises_from_its_ashes_keeps_its_seal() {
    // Like a revenant, it is not dead yet: the stairs stay shut until the
    // second death.
    let mut g = empty_floor(17);
    let (spot, _) = two_spots(&g);
    let id = g.spawn_kind(&Kind::plain(Species::Phoenix, Role::Guardian), spot, g.stairs_room);
    freeze(&mut g);
    assert_eq!(g.seals(), 1);
    let head = g.actor(id).unwrap().body.parts[0].id;
    g.test_cut(id, head, "you", Cut::Destroy);
    assert!(g.actor(id).is_some(), "it rose");
    assert_eq!(g.seals(), 1);
    assert_eq!(count_lines(&g, OPEN_LINE), 0);
    assert!(g.floor.iter().all(|(_, p)| !p.is_seal()));
    g.test_kill(id, "you");
    assert!(g.actor(id).is_none());
    assert_eq!(g.seals(), 0);
    assert_eq!(count_lines(&g, OPEN_LINE), 1);
}

#[test]
fn a_phoenix_whose_seal_was_broken_rises_without_one() {
    let mut g = empty_floor(17);
    let (spot, _) = two_spots(&g);
    let id = g.spawn_kind(&Kind::plain(Species::Phoenix, Role::Guardian), spot, g.stairs_room);
    freeze(&mut g);
    let body = &g.actor(id).unwrap().body;
    let (head, seal) = (body.parts[0].id, body.parts.iter().find(|p| p.is_seal()).unwrap().id);
    g.test_cut(id, seal, "you", Cut::Destroy);
    assert_eq!(count_lines(&g, OPEN_LINE), 1);
    g.test_cut(id, head, "you", Cut::Destroy);
    assert!(g.actor(id).is_some(), "it rose");
    assert_eq!(g.seals(), 0);
    assert_eq!(count_lines(&g, OPEN_LINE), 1, "said once");
}

// ---- 5. Creature types and room encounters ----

#[test]
fn budgets_come_from_the_table_then_grow_a_quarter_of_the_growth_base_per_floor() {
    assert_eq!(budgets(1), FLOOR_BUDGETS[0]);
    assert_eq!(budgets(2), FLOOR_BUDGETS[1]);
    assert_eq!(budgets(3), FLOOR_BUDGETS[2]);
    assert_eq!(BUDGET_GROWTH, 0.25);
    let two = FLOOR_GROWTH_BASE;
    for (depth, grow) in [(4, 1.5), (5, 1.75), (6, 2.0), (10, 3.0)] {
        let b = budgets(depth);
        for (got, base) in [(b.0, two.0), (b.1, two.1), (b.2, two.2)] {
            assert!((got - base * grow).abs() < 1e-4, "floor {depth}: {got} vs {}", base * grow);
        }
    }
    for depth in 1..12 {
        let (low, medium, loner) = budgets(depth);
        assert!(low < medium && medium < loner, "floor {depth}");
        let (mutant, swarm) = guardian_budgets(depth);
        assert!(loner < mutant && mutant < swarm, "floor {depth}");
        if depth > 1 {
            assert!(
                guardian_budgets(depth).0 > guardian_budgets(depth - 1).0
                    && guardian_budgets(depth).1 > guardian_budgets(depth - 1).1
            );
        }
        if depth <= 3 {
            assert_eq!(guardian_budgets(depth), GUARDIAN_BUDGETS[depth as usize - 1]);
        }
        if depth > 1 {
            assert!(budgets(depth).0 > budgets(depth - 1).0);
        }
    }
}

#[test]
fn room_copies_are_the_room_budget_over_the_type_points() {
    assert_eq!(room_copies(4.0, 1.0), 4);
    assert_eq!(room_copies(4.0, 2.0), 2);
    assert_eq!(room_copies(4.0, 1.5), 2, "rounded down");
    // Always at least one copy.
    assert_eq!(room_copies(4.0, 4.0), 1);
    assert_eq!(room_copies(4.0, 6.0), 1);
    // Cheaper types make bigger groups.
    assert!(room_copies(4.0, 0.5) > room_copies(4.0, 1.0));
    for points in [0.5, 1.0, 2.5, 7.0] {
        assert!(room_copies(4.0, points) >= 1);
        assert!(room_copies(8.0, points) >= room_copies(4.0, points));
    }
}

#[test]
fn every_room_on_a_floor_has_one_budget_and_low_types_three_mutation_budgets() {
    assert_eq!(room_budget(1), budgets(1).0 * ROOM_BUDGET_MULT);
    assert_eq!(room_budget(2), budgets(2).0 * ROOM_BUDGET_MULT);
    assert_eq!(ROOM_BUDGET_GROWTH, 0.1);
    for (depth, mult) in [(3, 2.75), (4, 3.0), (6, 3.5), (12, 5.0)] {
        let want = budgets(depth).0 * mult;
        assert!((room_budget(depth) - want).abs() < 1e-3, "floor {depth}: {} vs {want}", room_budget(depth));
    }
    for depth in 2..12 {
        assert!(
            room_budget(depth) / budgets(depth).0 >= room_budget(depth - 1) / budgets(depth - 1).0 - 1e-4,
            "the multiplier never shrinks"
        );
    }
    assert_eq!(LOW_MUTATION_SHARES, [0.0, 0.5, 1.0]);
    for depth in [1, 2] {
        let low = budgets(depth).0;
        for seed in 0..40u64 {
            let mut rng = Rng::new(seed);
            let kinds = crate::game::floors::roll_kinds(crate::theme::Theme::Halls, depth, &mut rng);
            // The first low type is its plain template; none goes over
            // the low budget unless it is a plain template.
            let plain = mutate::species_points(kinds[0].species);
            assert!(
                kinds[0].changes.is_empty() && (kinds[0].points - plain).abs() < 1e-3,
                "seed {seed}: {} changed",
                kinds[0].name
            );
            for k in &kinds[..3] {
                assert!(
                    k.points <= low + 1e-3 || k.changes.is_empty(),
                    "seed {seed}: {} {} over {low}",
                    k.name,
                    k.points
                );
            }
        }
    }
}

#[test]
fn two_rocks_lie_in_every_room_of_a_generated_floor_and_throw() {
    for seed in 0..20u64 {
        let g = Game::new(seed);
        let rocks: Vec<_> = g.floor_gear.iter().filter(|(_, x)| x.is_litter()).collect();
        // Two in every room (Chig: "a couple of rocks per room"), the
        // start room and the stairs room included.
        assert_eq!(rocks.len(), 2 * g.rooms.len(), "seed {seed}");
        for r in 0..g.rooms.len() {
            let here = rocks.iter().filter(|(p, _)| g.room_at(*p) == Some(r)).count();
            assert_eq!(here, 2, "seed {seed}: room {r} has {here} rocks");
        }
        for (p, _) in rocks {
            assert!(g.room_at(*p).is_some() && g.map.tile(p.0, p.1) == Tile::Floor, "seed {seed}: rock at {p:?}");
        }
    }
    let rock = &crate::items::ROCK;
    assert!(!rock.holdable());
    assert_eq!(rock.kind_name(), "throwable");
    assert_eq!(rock.thrown_damage().0, (1, 3));
    assert!(
        !crate::items::ALL_GEAR.iter().any(|d| std::ptr::eq(*d, rock)),
        "rocks are never room gear or creature gear"
    );
}

/// The points a creature of type `k` got on top of the type's for free
/// when it picked its element as it spawned (`mutate::random_element_kind`:
/// golem, elemental, jotun), else 0. The seal is worth nothing to it.
fn free_element_points(a: &crate::game::Actor, k: &Kind) -> f32 {
    if !mutate::picks_random_element(k.species) {
        return 0.0;
    }
    let body = crate::creatures::points::body_points(a.body.parts.iter().filter(|p| !p.is_seal()).map(|p| p.def));
    body - k.proto.total_points()
}

/// Everything sections 4 to 6 say about a floor the moment it is made.
fn check_floor(g: &Game, what: &str) {
    // Six main types and the backfill type, then the guardian form if the
    // guardian is a mutant.
    let roles: Vec<Role> = g.kinds.iter().map(|k| k.role).collect();
    let main = [Role::Low, Role::Low, Role::Low, Role::Medium, Role::Medium, Role::Loner, Role::Backfill];
    assert_eq!(roles[..7], main, "{what}");
    // A vault adds its guard's type last. What special rooms hold is
    // checked in `special_room_tests.rs`.
    let special = |r: usize| g.special.iter().find(|s| s.room == r).map(|s| s.kind);
    let vault = g.special.iter().any(|s| s.kind == SpecialKind::Vault);
    // A Hive has a ruler and her workers instead (`subtype_tests.rs`).
    let court = g.theme == Theme::Hive;
    let mutant = !court && roles.contains(&Role::Guardian);
    let guardians = if court { 2 } else { mutant as usize };
    let rest: Vec<Role> = std::iter::repeat_n(Role::Guardian, guardians).chain(vault.then_some(Role::Guard)).collect();
    // A Menagerie has more low and medium types after the first seven.
    let more = g.kinds[7..]
        .iter()
        .take_while(|k| g.theme == Theme::Menagerie && matches!(k.role, Role::Low | Role::Medium))
        .count();
    let types: Vec<_> = g.kinds[..5].iter().chain(&g.kinds[7..7 + more]).collect();
    // A Prison's prisoners have types of their own, known apart from the rest.
    let of_floor: Vec<Role> = roles[7 + more..].iter().copied().filter(|r| *r != Role::Prisoner).collect();
    assert_eq!(of_floor, rest, "{what}");
    let prisoners = if g.theme == Theme::Prison { PRISONERS } else { 0 };
    assert_eq!(roles.len() - 7 - more - rest.len(), prisoners, "{what}: prisoners");
    for k in &types {
        assert!(k.proto.intelligence_tier() < 3, "{what}: only the loner may be tier 3");
    }
    // The backfill type is the lowest-tier template on the floor.
    let lowest = g.kinds[..6].iter().map(|k| k.species.tier()).min().unwrap();
    assert_eq!(g.kinds[6].species.tier(), lowest, "{what}");
    assert!(g.kinds[..6].iter().any(|k| k.species == g.kinds[6].species), "{what}");

    let (_, _, loner_budget) = budgets(g.depth);
    let budget = room_budget(g.depth) * group_share(g.theme);
    let (start, stairs) = (g.arrival_room.unwrap(), g.stairs_room.unwrap());
    let mut loners = 0;
    for a in g.actors.iter().skip(1) {
        let room = a.mind.room.unwrap_or_else(|| panic!("{what}: every creature belongs to a room"));
        assert!(g.rooms[room].contains(a.pos), "{what}: and starts inside it");
        let ground = matches!(g.map.tile(a.pos.0, a.pos.1), Tile::Floor | Tile::Plants | Tile::Cloud)
            || a.rules.perched && a.role == Some(Role::Loner);
        assert!(ground, "{what}: never on the stairs or embers");
        assert!(!a.mind.bound, "{what}: only backfill creatures are bound");
    }
    for r in 0..g.rooms.len() {
        let here: Vec<&crate::game::Actor> = g.actors.iter().skip(1).filter(|a| a.mind.room == Some(r)).collect();
        if r == start {
            assert!(here.is_empty(), "{what}: the start room is empty");
            continue;
        }
        if special(r).is_some() || court && r == stairs {
            continue;
        }
        if here.iter().any(|a| a.in_chains()) {
            assert!(here.len() == 1 && g.theme == Theme::Prison, "{what}: a prisoner's guards live next door");
            continue;
        }
        assert!(!here.is_empty(), "{what}: room {r} has no creature");
        let first = here[0];
        // A golem, elemental or jotun picks its element as each copy
        // spawns (`mutate::random_element_kind`), so copies of one type may
        // differ in name and points: they still share species and changes.
        let same_type = |a: &&crate::game::Actor| {
            a.role == first.role
                && a.species == first.species
                && a.changes == first.changes
                && (first.species.is_some_and(mutate::picks_random_element)
                    || a.real_name() == first.real_name() && a.points == first.points)
        };
        assert!(here.iter().all(same_type), "{what}: room {r} mixes types");
        if r == stairs {
            assert!(
                here.iter().all(|a| a.role == Some(Role::Guardian)),
                "{what}: only guardian creatures in the stairs room"
            );
            let base = g.kinds[..6]
                .iter()
                .find(|k| k.species == first.species.unwrap())
                .unwrap_or_else(|| panic!("{what}: the guardian comes from a main type"));
            if mutant {
                assert_eq!(here.len(), 1, "{what}: a mutant guardian is one creature");
                assert!(first.points >= base.points, "{what}");
            } else {
                // A swarm: as many as the budget buys and the room fits
                // (the stairs tile stays free).
                let kind =
                    g.kinds[..6].iter().find(|k| k.species == first.species.unwrap() && k.changes == first.changes);
                let kind = kind.unwrap_or_else(|| panic!("{what}: the swarm is a main type"));
                let buys = ((guardian_budgets(g.depth).1 / kind.points.max(0.5)).floor() as usize).max(1);
                assert_eq!(here.len(), buys.min(g.rooms[r].area() as usize - 1), "{what}: swarm size");
                for a in &here {
                    assert_eq!(a.points, kind.points + free_element_points(a, kind), "{what}");
                    assert!(a.real_name() == kind.name || mutate::picks_random_element(kind.species), "{what}");
                }
            }
            for a in &here {
                if g.tier_of(a) < 3 {
                    assert_eq!(
                        g.temperament_of(a),
                        Temperament::Territorial,
                        "{what}: guardians guard the stairs room"
                    );
                }
                assert!(a.body.has_seal());
            }
            continue;
        }
        match first.role {
            Some(Role::Loner) => {
                loners += 1;
                assert_eq!(here.len(), 1, "{what}: the loner is alone");
                assert_eq!(g.temperament_of(first), Temperament::Aggressive, "{what}");
                // Worth its type's points, plus what a free element pick
                // added (golem, elemental, jotun); the budget bounds the
                // type, not the free pick.
                assert_eq!(first.points, g.kinds[5].points + free_element_points(first, &g.kinds[5]), "{what}");
                assert!(g.kinds[5].points <= loner_budget + 1e-3 || g.kinds[5].changes.is_empty(), "{what}");
            }
            Some(Role::Low | Role::Medium) => {
                let kind = types.iter().find(|k| {
                    Some(k.role) == first.role && k.species == first.species.unwrap() && k.changes == first.changes
                });
                let kind = kind.unwrap_or_else(|| panic!("{what}: room {r} holds a main type"));
                let want = group_size(g.theme, budget, kind.points).min(g.rooms[r].area() as usize);
                assert_eq!(here.len(), want, "{what}: room {r} copies");
                for a in &here {
                    assert_eq!(a.points, kind.points + free_element_points(a, kind), "{what}");
                    assert!(a.real_name() == kind.name || mutate::picks_random_element(kind.species), "{what}");
                }
            }
            other => panic!("{what}: a {other:?} creature in an ordinary room"),
        }
    }
    assert_eq!(loners, 1, "{what}: the loner spawns exactly once");
    assert_eq!(g.actors.iter().filter(|a| a.role == Some(Role::Loner)).count(), 1, "{what}");
    assert!(g.actors.iter().all(|a| a.role != Some(Role::Backfill)), "{what}: no backfill creature at the start");
    // Gear: one piece each in a third of the rooms (rocks apart).
    let want = (g.rooms.len() / 3).max(1);
    assert_eq!(GEAR_ROOM_SHARE, 3);
    // A creature may also start with a weapon lying under it: one worse
    // than its bare hands, which it let go of as it spawned (consistency
    // audit, finding 23). Creatures spawn before the rooms get their gear,
    // so those pieces come first.
    let all: Vec<&((i32, i32), crate::items::Gear)> =
        g.floor_gear.iter().filter(|(p, x)| !x.is_litter() && !g.map.islets.contains(p)).collect();
    // A vault's guard may let one go too, after the rooms got theirs.
    let (dropped, all): (Vec<_>, Vec<_>) =
        all.into_iter().partition(|(p, _)| g.room_at(*p).and_then(special).is_some());
    assert!(
        dropped.iter().all(|(p, _)| g.actors.iter().skip(1).any(|a| a.pos == *p)),
        "{what}: no gear is laid out in a special room"
    );
    // A Stronghold's armoury gets its own pieces last.
    let mut all = all;
    if g.theme == Theme::Stronghold {
        let extra = all.split_off(all.len() - ARMOURY_GEAR);
        assert_eq!(g.room_at(extra[0].0), g.room_at(extra[1].0), "{what}: both in the armoury");
    }
    // A Dragon Hoard's guardian room gets its pieces last too.
    if g.theme == Theme::DragonHoard {
        let extra = all.split_off(all.len() - HOARD_GEAR);
        assert!(
            extra.iter().all(|(p, _)| g.room_at(*p) == Some(stairs)),
            "{what}: the hoard is in the guardian's room"
        );
    }
    // Paradise's treasures come last, each in the open on its own floor tile.
    if g.theme == Theme::Paradise {
        let own: Vec<_> = g.open_treasures().map(|(_, x)| x.id).collect();
        let extra = all.split_off(all.len() - own.len());
        assert!(own.len() <= TREASURES && extra.iter().all(|(_, x)| own.contains(&x.id)), "{what}: treasures");
    }
    let (shed, gear) = all.split_at(all.len().saturating_sub(want));
    for (p, x) in shed {
        assert!(
            x.def.melee.is_some() && g.actors.iter().skip(1).any(|a| a.pos == *p),
            "{what}: a let-go weapon lies under its creature"
        );
    }
    assert_eq!(gear.len(), want, "{what}: gear count");
    let mut rooms: Vec<usize> =
        gear.iter().map(|(p, _)| g.room_at(*p).unwrap_or_else(|| panic!("{what}: gear outside a room"))).collect();
    rooms.sort();
    rooms.dedup();
    assert_eq!(rooms.len(), want, "{what}: one piece per room");
    // What a creature let go of lies where it stands, in tall plants and clouds too.
    let hides = |t: Tile| matches!(t, Tile::Plants | Tile::Cloud);
    let under = |p: &(i32, i32)| hides(g.map.tile(p.0, p.1)) && shed.iter().any(|(s, _)| s == p);
    assert!(g.floor_gear.iter().all(|(p, _)| g.map.tile(p.0, p.1) == Tile::Floor || under(p)), "{what}");
    let loose = if g.theme == Theme::CharnelHouse { LOOSE_LIMBS } else { 0 };
    assert_eq!(g.floor.len(), loose, "{what}: loose parts");
    assert!(
        g.mulch_piles.iter().all(|(p, _)| g.room_at(*p).and_then(special) == Some(SpecialKind::Nest)),
        "{what}: mulch only in a nest"
    );
    // Nobody shares a tile.
    let mut at: Vec<(i32, i32)> = g.actors.iter().map(|a| a.pos).collect();
    at.sort();
    at.dedup();
    assert_eq!(at.len(), g.actors.len(), "{what}");
}

#[test]
fn slow_every_floor_has_its_types_one_encounter_per_room_a_lone_loner_and_a_sealed_guardian() {
    for seed in 0..40 {
        let mut g = Game::new(seed);
        check_floor(&g, &format!("seed {seed} floor 1"));
        for depth in [2, 3, 4, 6, 7] {
            g.enter_floor(depth);
            check_floor(&g, &format!("seed {seed} floor {depth}"));
        }
    }
    // The themes with rules of their own about types and gear.
    for theme in [
        Theme::Menagerie,
        Theme::Stronghold,
        Theme::Laboratory,
        Theme::TarPits,
        Theme::WolfDen,
        Theme::HuntingGrounds,
        Theme::GiantsHall,
        Theme::DragonHoard,
        Theme::Paradise,
        Theme::CharnelHouse,
        Theme::Prison,
        Theme::Confluence,
        Theme::Cloudtops,
        Theme::BrambleMaze,
        Theme::Coils,
    ] {
        for seed in 0..8 {
            let mut g = Game::new_themed(seed, Some(theme));
            for depth in [3, 6] {
                g.enter_floor(depth);
                check_floor(&g, &format!("{} seed {seed} floor {depth}", theme.name()));
            }
        }
    }
}

#[test]
fn slow_the_guardian_is_a_mutant_about_half_the_time_and_a_swarm_the_rest() {
    let runs = 300;
    let mutants = (0..runs).filter(|seed| Game::new(*seed).kinds.iter().any(|k| k.role == Role::Guardian)).count();
    assert!(
        (runs as usize * 35 / 100..=runs as usize * 65 / 100).contains(&mutants),
        "{mutants} mutants in {runs} floors"
    );
}

#[test]
fn a_swarm_that_does_not_fit_its_room_is_cut_to_the_free_tiles() {
    let mut g = empty_floor(14);
    let room = other_room(&g);
    let kind = Kind { role: Role::Guardian, ..g.kinds[0].clone() };
    let area = g.rooms[room].area() as usize;
    let ids = g.spawn_group(&kind, room, area + 50);
    assert_eq!(ids.len(), area, "every free tile and no more");
    let mut at: Vec<(i32, i32)> = ids.iter().map(|id| g.actor(*id).unwrap().pos).collect();
    at.sort();
    at.dedup();
    assert_eq!(at.len(), area);
    assert_eq!(g.seals(), area);
}

#[test]
fn a_type_keeps_its_species_temperament_but_the_loner_is_always_aggressive() {
    for seed in 0..30 {
        let g = Game::new(seed);
        for a in g.actors.iter().skip(1) {
            let tier = g.tier_of(a);
            match a.role {
                Some(Role::Loner) => assert_eq!(g.temperament_of(a), Temperament::Aggressive, "seed {seed}"),
                // Creatures in a nest guard it.
                _ if g.special.iter().any(|s| Some(s.room) == a.mind.room) => {
                    assert_eq!(g.temperament_of(a), Temperament::Territorial, "seed {seed}")
                }
                Some(Role::Low | Role::Medium) if tier == 1 => {
                    assert_eq!(g.temperament_of(a), g.species_temperament(a.species.unwrap()), "seed {seed}")
                }
                _ => {}
            }
        }
    }
}

// ---- 6. Kills ----

#[test]
fn nothing_respawns_when_a_creature_dies() {
    let mut g = Game::new(15);
    freeze(&mut g);
    let ids: Vec<u32> = g.actors.iter().skip(1).map(|a| a.id).collect();
    let mut left = ids.len();
    for id in ids {
        g.test_kill(id, "you");
        left -= 1;
        assert_eq!(g.actors.len() - 1, left);
    }
    assert_eq!(g.actors.len(), 1);
    // Kills change nothing about the floor's types or budgets.
    assert_eq!(kinds(&g), kinds(&Game::new(15)));
}

#[test]
fn the_player_scores_for_killing_a_creature_of_a_generated_type() {
    let mut g = Game::new(16);
    freeze(&mut g);
    let id = g.actors.iter().find(|a| a.role == Some(Role::Low)).unwrap().id;
    let name = mutate::intern("two-headed rat");
    let points = {
        let a = g.actors.iter_mut().find(|a| a.id == id).unwrap();
        a.label = Some(name);
        a.points
    };
    assert_eq!(g.actor(id).unwrap().name(), "two-headed rat");
    g.test_kill(id, "you");
    assert_eq!((g.score, g.kills), (points, 1));
    assert!(g.log.iter().any(|l| l.starts_with("The two-headed rat dies. +")), "{:?}", g.log.last());
}

#[test]
fn a_creature_killed_by_a_creature_of_a_generated_type_scores_nothing() {
    let mut g = Game::new(16);
    freeze(&mut g);
    let ids: Vec<u32> = g.actors.iter().skip(1).filter(|a| !a.body.has_seal()).map(|a| a.id).collect();
    let (victim, killer) = (ids[0], ids[1]);
    let name = mutate::intern("clawed horse");
    g.actors.iter_mut().find(|a| a.id == killer).unwrap().label = Some(name);
    // The victim stands beside the player, so the log reports it.
    let next = beside(&g, g.player().pos);
    g.actors.iter_mut().find(|a| a.id == victim).unwrap().pos = next;
    g.test_kill(victim, "clawed horse");
    assert!(g.actor(victim).is_none());
    assert_eq!((g.score, g.kills), (0.0, 0));
    assert!(g.log.last().unwrap().contains("is killed by the clawed horse"), "{:?}", g.log.last());
    // The same goes for a plain species name, and for a follower on its way.
    g.test_kill(ids[2], "rat");
    assert_eq!((g.score, g.kills), (0.0, 0));
}

// ---- 7. Followers ----

/// An empty floor 1 with a stunned dragon (tier 3) in an ordinary room
/// and a rat (tier 1) beside it. Returns the game and their ids.
fn dragon_floor(seed: u64) -> (Game, u32, u32) {
    let mut g = empty_floor(seed);
    let c = g.rooms[other_room(&g)].center();
    let dragon = g.add_test_enemy(Species::Dragon, c);
    let next = beside(&g, c);
    let rat = g.add_test_enemy(Species::Rat, next);
    let a = g.actors.iter_mut().find(|a| a.id == dragon).unwrap();
    assert_eq!(a.body.intelligence_tier(), 3);
    // Stunned for good, so it stays where the test expects it.
    a.status.add(Status {
        kind: StatusKind::Stun,
        power: 0,
        turns: 1_000_000,
        source: "you",
        part: None,
        fresh: false,
        uses: 0,
    });
    freeze(&mut g);
    (g, dragon, rat)
}

/// Turns a follower needs for `steps` tiles at its speed.
fn turns_for(steps: i32, speed: i32) -> u32 {
    (steps as f32 * 100.0 / speed as f32).ceil() as u32
}

/// Steps from the stairs to a tile on the current floor.
fn steps_from_stairs(g: &Game, to: (i32, i32)) -> i32 {
    mapgen::walk_distances(&g.map, g.stairs.unwrap())[g.map.index(to).unwrap()].unwrap()
}

/// Wait in a room away from the arrival room until the followers have
/// all arrived. Returns how many turns that took.
fn wait_for_followers(g: &mut Game) -> u32 {
    g.actors.truncate(1);
    let far = far_spot(g);
    teleport(g, far);
    let mut turns = 0;
    while !g.followers.is_empty() {
        assert!(g.player_act(Action::Wait));
        freeze(g);
        turns += 1;
        assert!(turns < 10_000);
    }
    turns
}

#[test]
fn only_tier_three_creatures_follow_and_they_take_their_walking_time_to_arrive() {
    for seed in [1, 2, 3] {
        let (mut g, dragon, rat) = dragon_floor(seed);
        // Creature batch 4: the run's one tier 3 notice is not under test
        // here, so it must not take the newest log line.
        g.rules.t3_noticed = true;
        let pos = g.actor(dragon).unwrap().pos;
        let speed = g.actor_speed(g.actor(dragon).unwrap());
        let expect = turns_for(steps_from_stairs(&g, pos), speed);
        assert!(expect > 0);
        go_down(&mut g);
        assert!(g.actor(dragon).is_none() && g.actor(rat).is_none(), "seed {seed}: nobody is on the new floor yet");
        assert_eq!(g.followers.len(), 1, "seed {seed}: the rat stays behind");
        assert_eq!(g.followers[0].actor.id, dragon);
        assert_eq!(g.followers[0].turns, expect, "seed {seed}: path length over speed");
        g.actors.truncate(1);

        // Waiting in the arrival room: the countdown does not run.
        for _ in 0..5 {
            assert!(g.player_act(Action::Wait));
        }
        assert_eq!(g.followers[0].turns, expect, "seed {seed}");
        assert!(!g.left_arrival);
        // Nor in a doorway: a door tile belongs to no room, so that is
        // not yet a room away.
        let c = door_tile(&g);
        assert!(g.room_at(c).is_none());
        teleport(&mut g, c);
        for _ in 0..3 {
            assert!(g.player_act(Action::Wait));
        }
        assert_eq!(g.followers[0].turns, expect, "seed {seed}");
        assert!(!g.left_arrival, "seed {seed}");
        // In another room it runs, one per player turn, and keeps
        // running back in the arrival room.
        let far = far_spot(&g);
        teleport(&mut g, far);
        assert!(!g.player_sees(g.arrival), "seed {seed}: the arrival point is out of sight");
        assert!(g.player_act(Action::Wait));
        assert!(g.left_arrival);
        let mut left = expect - 1;
        while left > 0 {
            assert_eq!(g.followers[0].turns, left, "seed {seed}");
            assert!(g.actor(dragon).is_none());
            assert!(g.player_act(Action::Wait));
            left -= 1;
        }
        assert!(g.followers.is_empty(), "seed {seed}");
        let a = g.actor(dragon).expect("the dragon is here");
        assert_eq!(a.pos, g.arrival, "seed {seed}: it arrives where the player did");
        assert_eq!(g.log.last().unwrap(), "The dragon followed you down.", "seed {seed}: told even out of sight");
        assert_eq!(count_lines(&g, "followed you down"), 1);
    }
}

#[test]
fn a_follower_keeps_its_wounds_gear_pack_mulch_and_statuses() {
    let (mut g, dragon, _) = dragon_floor(4);
    let knife = Gear::new(g.ids().next(), &KNIFE);
    let helmet = Gear::new(g.ids().next(), &HELMET);
    let (hurt, hp, parts, gear) = {
        let a = g.actors.iter_mut().find(|a| a.id == dragon).unwrap();
        let head = a.body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
        assert!(a.body.wear(head, helmet).is_ok());
        a.mind.pack.push(knife);
        a.mind.mulch = 23;
        let torso = a.body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
        a.body.damage(torso, 3);
        let wing = a.body.parts.iter().rev().find(|p| p.category() != Category::Head && p.id != torso).unwrap().id;
        a.body.sever(wing);
        (torso, a.body.part(torso).unwrap().hp, a.body.parts.len(), gear_of(a))
    };
    assert_eq!(gear.len(), 2);
    go_down(&mut g);
    wait_for_followers(&mut g);
    let a = g.actor(dragon).unwrap();
    assert_eq!(a.body.parts.len(), parts, "lost parts stay lost");
    assert_eq!(a.body.part(hurt).unwrap().hp, hp, "wounds stay");
    assert_eq!(gear_of(a), gear);
    assert_eq!(a.mind.mulch, 23);
    assert!(a.status.has(StatusKind::Stun));
    assert_eq!(a.mind.room, None, "it belongs to no room here");
}

#[test]
fn a_follower_arrives_on_the_nearest_free_tile_when_the_arrival_point_is_taken() {
    let (mut g, dragon, _) = dragon_floor(5);
    go_down(&mut g);
    g.actors.truncate(1);
    let arrival = g.arrival;
    let far = far_spot(&g);
    teleport(&mut g, far);
    let rat = g.add_test_enemy(Species::Rat, arrival);
    let mut turns = 0;
    while !g.followers.is_empty() {
        freeze(&mut g);
        assert!(g.player_act(Action::Wait));
        turns += 1;
        assert!(turns < 10_000, "the follower never arrives");
    }
    let a = g.actor(dragon).unwrap();
    assert_eq!(distance(a.pos, arrival), 1, "right beside the arrival point");
    assert!(g.map.is_walkable(a.pos.0, a.pos.1));
    assert_eq!(g.actor(rat).unwrap().pos, arrival);
    // And with the player standing on it.
    let (mut g, dragon, _) = dragon_floor(5);
    go_down(&mut g);
    g.actors.truncate(1);
    g.left_arrival = true;
    let mut turns = 0;
    while !g.followers.is_empty() {
        assert!(g.player_act(Action::Wait));
        freeze(&mut g);
        turns += 1;
        assert!(turns < 10_000, "the follower never arrives");
    }
    assert_eq!(g.player().pos, g.arrival);
    assert_eq!(distance(g.actor(dragon).unwrap().pos, g.arrival), 1);
}

#[test]
fn a_follower_still_on_its_way_keeps_following_down_the_next_stairs() {
    let (mut g, dragon, _) = dragon_floor(6);
    go_down(&mut g);
    let first = g.followers[0].turns;
    g.actors.truncate(1);
    // Straight down again: it now has this floor to cross as well.
    let speed = g.actor_speed(&g.followers[0].actor);
    let across = turns_for(steps_from_stairs(&g, g.arrival), speed);
    go_down(&mut g);
    assert_eq!(g.depth, 3);
    assert_eq!(g.followers.len(), 1);
    assert_eq!(g.followers[0].actor.id, dragon);
    assert_eq!(g.followers[0].turns, first + across);
    let waited = wait_for_followers(&mut g);
    assert_eq!(waited, first + across);
    assert_eq!(g.actor(dragon).unwrap().pos, g.arrival);
    assert_eq!(count_lines(&g, "The dragon followed you down."), 1);
    // And it follows again from here.
    go_down(&mut g);
    assert_eq!(g.depth, 4);
    assert_eq!(g.followers.len(), 1);
}

#[test]
fn a_dead_tier_three_creature_does_not_follow() {
    let (mut g, dragon, _) = dragon_floor(7);
    g.test_kill(dragon, "you");
    assert!(g.actor(dragon).is_none());
    go_down(&mut g);
    assert!(g.followers.is_empty());
}

#[test]
fn a_follower_that_somehow_carries_a_seal_loses_it_on_the_stairs() {
    // The stairs only open when every seal is gone, so this can't come
    // up in play; if it ever does, the seal must not lock the next floor.
    let mut g = Game::new(8);
    freeze(&mut g);
    let guardian = g.actors.iter().find(|a| a.body.has_seal()).unwrap().clone();
    go_down(&mut g);
    g.followers.push(Follower { actor: guardian.clone(), turns: 2 });
    wait_for_followers(&mut g);
    let a = g.actor(guardian.id).expect("it arrived");
    assert!(!a.body.has_seal());
    assert_eq!(a.body.parts.len(), guardian.body.parts.len() - 1);
    assert_eq!(g.seals(), 0);
    go_down(&mut g);
    assert_eq!(g.depth, 3);
}

// ---- 8. Backfill ----

/// Wait some turns with every creature frozen.
fn wait(g: &mut Game, turns: u64) {
    for _ in 0..turns {
        freeze(g);
        assert!(g.player_act(Action::Wait));
    }
    freeze(g);
}

fn backfill(g: &Game) -> Vec<&crate::game::Actor> {
    g.actors.iter().filter(|a| a.role == Some(Role::Backfill)).collect()
}

#[test]
fn nothing_backfills_while_no_cleared_room_is_out_of_sight() {
    let mut g = Game::new(20);
    freeze(&mut g);
    // Every room but the start room still has its encounter, and the
    // player is standing in the start room.
    assert!(g.backfill_rooms().is_empty());
    let n = g.actors.len();
    wait(&mut g, 3 * BACKFILL_TURNS);
    assert_eq!(g.actors.len(), n);
    assert!(backfill(&g).is_empty());
    assert_eq!(g.spawn_backfill(), None);
}

#[test]
fn every_hundred_turns_one_backfill_creature_spawns_in_a_cleared_unseen_room_up_to_three() {
    assert_eq!((BACKFILL_TURNS, BACKFILL_MAX_PER_ROOM), (100, 3));
    let mut g = Game::new(21);
    freeze(&mut g);
    // Clear one room the player can't see.
    let room = (0..g.rooms.len())
        .find(|r| {
            Some(*r) != g.arrival_room
                && Some(*r) != g.stairs_room
                && g.rooms[*r].tiles().into_iter().all(|t| !g.player_sees(t))
        })
        .expect("an unseen room");
    g.actors.retain(|a| a.mind.room != Some(room));
    assert_eq!(g.backfill_rooms(), vec![room]);
    assert_eq!(g.floor_turns, 0);
    for n in 1..=5 {
        wait(&mut g, BACKFILL_TURNS - 1);
        assert_eq!(backfill(&g).len(), (n - 1).min(3), "nothing before the hundredth turn");
        wait(&mut g, 1);
        assert_eq!(g.floor_turns, n as u64 * BACKFILL_TURNS);
        let here = backfill(&g);
        assert_eq!(here.len(), n.min(3), "one per hundred turns, three at most");
        for a in here {
            assert_eq!(a.mind.room, Some(room));
            assert!(g.rooms[room].contains(a.pos));
            assert!(a.mind.bound, "it never leaves its room");
            assert!(!g.player_sees(a.pos));
            assert_eq!(a.name(), g.kinds[6].name);
            assert!(!a.body.has_seal());
        }
    }
    assert!(g.backfill_rooms().is_empty(), "the room is full");
    // One dies: there is room for one more.
    let id = backfill(&g)[0].id;
    g.test_kill(id, "rat");
    assert_eq!(g.backfill_rooms(), vec![room]);
    wait(&mut g, BACKFILL_TURNS);
    assert_eq!(backfill(&g).len(), 3);
}

#[test]
fn a_room_in_view_or_with_a_living_main_creature_is_never_backfilled() {
    let mut g = Game::new(22);
    freeze(&mut g);
    // A room out of the player's sight (a wide door can show the next room).
    let room = (0..g.rooms.len())
        .find(|r| {
            Some(*r) != g.arrival_room
                && Some(*r) != g.stairs_room
                && !g.rooms[*r].tiles().into_iter().any(|t| g.player_sees(t))
        })
        .expect("a room out of sight");
    // One survivor of the room's encounter keeps it uncleared, even
    // after it has wandered out.
    let ids: Vec<u32> = g.actors.iter().filter(|a| a.mind.room == Some(room)).map(|a| a.id).collect();
    for id in &ids[1..] {
        g.test_kill(*id, "rat");
    }
    let c = door_tile(&g);
    g.actors.iter_mut().find(|a| a.id == ids[0]).unwrap().pos = c;
    assert!(!g.backfill_rooms().contains(&room));
    g.test_kill(ids[0], "rat");
    assert!(g.backfill_rooms().contains(&room), "cleared and unseen");
    // The player walks in: it is in view, so nothing spawns there.
    let centre = g.rooms[room].center();
    teleport(&mut g, centre);
    assert!(!g.backfill_rooms().contains(&room));
    // A backfill creature alone does not keep a room uncleared.
    let start = g.arrival_room.unwrap();
    assert!(g.backfill_rooms().contains(&start), "the empty start room counts as cleared once out of sight");
    for _ in 0..40 {
        if let Some(id) = g.spawn_backfill() {
            let a = g.actor(id).unwrap();
            assert!(!g.player_sees(a.pos), "never spawns in view");
            assert_ne!(a.mind.room, Some(room));
        }
    }
    for r in 0..g.rooms.len() {
        assert!(
            g.actors.iter().filter(|a| a.role == Some(Role::Backfill) && a.mind.room == Some(r)).count()
                <= BACKFILL_MAX_PER_ROOM
        );
    }
    assert_eq!(backfill(&g).len(), 3, "only the start room was open to them");
}

#[test]
fn the_backfill_timer_starts_again_on_each_floor() {
    let mut g = empty_floor(23);
    wait(&mut g, 60);
    assert_eq!(g.floor_turns, 60);
    go_down(&mut g);
    assert_eq!(g.floor_turns, 1, "the turn on the stairs is the new floor's first");
    g.actors.truncate(1);
    // With everything dead every room but the one in view is cleared.
    wait(&mut g, 98);
    assert!(backfill(&g).is_empty(), "turn 99 of this floor, 159 of the run");
    wait(&mut g, 1);
    assert_eq!(backfill(&g).len(), 1);
}

#[test]
fn a_stunned_players_lost_turns_still_count_on_the_floor() {
    let mut g = empty_floor(24);
    g.actors[0].status.add(Status {
        kind: StatusKind::Stun,
        power: 0,
        turns: 30,
        source: "rat",
        part: None,
        fresh: false,
        uses: 0,
    });
    let turns = g.player_turns;
    assert!(g.player_act(Action::Wait));
    let passed = g.player_turns - turns;
    assert!(passed >= 1);
    assert_eq!(g.floor_turns, passed, "every turn that passes is a turn on the floor");
}

// ---- 9. Robustness ----

/// Things that must hold after every turn of any run.
fn check_state(g: &Game, what: &str) {
    let mut at = Vec::new();
    for a in &g.actors {
        assert!(!g.map.is_solid(a.pos), "{what}: the {} stands in a wall at {:?}", a.name(), a.pos);
        assert!(
            a.body.is_alive() || (a.is_player() && g.state == RunState::Dead),
            "{what}: a dead {} is still around",
            a.name()
        );
        if let Some(r) = a.mind.room {
            assert!(r < g.rooms.len(), "{what}");
        }
        // A swallowed creature shares its worm's tile by design (creature
        // batch 2 Swallow); every other creature has a tile to itself.
        if !a.swallowed() {
            at.push(a.pos);
        }
    }
    let on_map = at.len();
    at.sort();
    at.dedup();
    assert_eq!(at.len(), on_map, "{what}: two creatures share a tile");
    assert_eq!(g.actors[0].id, PLAYER_ID);
    let size = (g.map.width * g.map.height) as usize;
    assert_eq!((g.visible.len(), g.explored.len()), (size, size), "{what}");
    assert!(g.player_sees(g.player().pos) || g.player().body.vision() == 0, "{what}");
    assert!(g.floor_turns <= g.player_turns, "{what}");
    for (p, _) in &g.floor {
        assert!(g.map.is_walkable(p.0, p.1), "{what}: a loose part in a wall");
    }
    assert!(g.floor.iter().all(|(_, p)| !p.is_seal()), "{what}: a seal lies on the floor");
    for (p, _) in &g.floor_gear {
        assert!(g.map.is_walkable(p.0, p.1), "{what}: gear in a wall");
    }
    assert!(g.stairs.is_some_and(|s| g.map.tile(s.0, s.1) == Tile::Stairs), "{what}");
}

#[test]
fn slow_fuzz_runs_down_five_floors_without_breaking_anything() {
    let depths = par_seeds(0..14, |seed| {
        let mut g = Game::new(seed);
        let mut rng = Rng::new(seed ^ 0xF00D);
        // Odd seeds play a player who can't die, so the run gets deep;
        // even seeds may die on the way.
        let tough = seed % 2 == 1;
        let mut turns = g.player_turns;
        for step in 0..700 {
            let what = format!("seed {seed} step {step} floor {}", g.depth);
            if g.state != RunState::Playing {
                break;
            }
            if tough {
                toughen(&mut g);
            }
            // Every so often the seal carriers, or the boss, drop dead and the player
            // finds the stairs.
            if step % 90 == 89 {
                let carriers: Vec<u32> =
                    g.actors.iter().filter(|a| a.body.has_seal() || g.is_floor_boss(a.id)).map(|a| a.id).collect();
                for id in carriers {
                    g.test_kill(id, if rng.percent(50) { "you" } else { "rat" });
                }
                assert!(g.stairs_open(), "{what}");
                let stairs = g.stairs.unwrap();
                // (A swallowed or netted player can't take the stairs.)
                let free = g.player_swallower().is_none() && g.net_turns_left(PLAYER_ID) == 0;
                if g.actor_at(stairs).is_none() && free {
                    g.actors[0].pos = stairs;
                    g.update_fov();
                    let depth = g.depth;
                    assert!(g.player_act(Action::Descend), "{what}");
                    assert_eq!(g.depth, depth + 1, "{what}");
                }
            } else {
                let acted = match rng.range(0, 9) {
                    0 => g.player_act(Action::Wait),
                    1 => g.player_act(Action::PickUp),
                    2 => g.player_act(Action::Descend),
                    _ => {
                        // Mostly head for the nearest creature in view to pick a fight.
                        let me = g.player().pos;
                        let target = g
                            .visible_enemies()
                            .into_iter()
                            .filter_map(|id| g.actor(id))
                            .map(|a| a.pos)
                            .min_by_key(|p| distance(me, *p));
                        let d = match target.and_then(|t| g.path(me, t)).and_then(|p| p.first().copied()) {
                            Some(next) if rng.percent(70) => (next.0 - me.0, next.1 - me.1),
                            _ => DIRECTIONS[rng.range(0, 7) as usize],
                        };
                        g.player_act(Action::Move(d.0, d.1))
                    }
                };
                if !acted {
                    assert_eq!(g.player_turns, turns, "{what}: a refused action takes no time");
                }
            }
            assert!(
                g.player_turns >= turns && g.player_turns <= turns + 400,
                "{what}: turns jumped from {turns} to {}",
                g.player_turns
            );
            turns = g.player_turns;
            check_state(&g, &what);
        }
        if tough {
            assert_eq!(g.state, RunState::Playing, "seed {seed}");
            assert!(g.depth >= 6, "seed {seed}: reached floor {}", g.depth);
        }
        g.depth
    });
    assert!(depths.into_iter().max() >= Some(6));
}

#[test]
fn deep_floors_generate_without_trouble() {
    for seed in 0..6 {
        let mut g = Game::new(seed);
        for depth in [7, 10, 15, 25, 40] {
            g.enter_floor(depth);
            check_state(&g, &format!("seed {seed} floor {depth}"));
            assert!(!g.stairs_open());
            assert_eq!(g.depth, depth);
        }
    }
}

// ---- 10. The arena ----

#[test]
fn the_arena_has_no_floors_stairs_seals_or_backfill() {
    let mut g = Game::arena(3);
    assert!(g.arena);
    assert!(g.rooms.is_empty() && g.stairs.is_none() && g.kinds.is_empty());
    assert_eq!(g.seals(), 0);
    assert!(g.explored.iter().all(|e| *e), "the whole hall is known");
    let turns = g.player_turns;
    assert!(!g.player_act(Action::Descend));
    assert_eq!(g.player_turns, turns);
    assert!(g.backfill_rooms().is_empty());
    for _ in 0..250 {
        toughen(&mut g);
        assert!(g.player_act(Action::Wait));
    }
    assert_eq!(g.floor_turns, 0, "floor logic never ticks in the arena");
    assert_eq!(g.depth, 1);
    assert!(g.actors.iter().all(|a| a.role.is_none()), "no generated or backfill creatures");
    assert!(g.followers.is_empty());
    for y in 0..g.map.height {
        for x in 0..g.map.width {
            assert_ne!(g.map.tile(x, y), Tile::Stairs);
        }
    }
}
