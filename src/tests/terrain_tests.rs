//! Themed floors (themes, water, chasms, plants, embers, who swims and flies) over many
//! seeds. The rules one by one are tested in `src/game/terrain.rs`.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::body::{ExtraEffect, IdGen};
use crate::creatures::families::families;
use crate::creatures::FEATHERED_WINGS;
use crate::game::{Action, Game, RunState, Species, DIRECTIONS};
use crate::item_roll::CreatureFamily;
use crate::map::{Moves, Tile};
use crate::mapgen::caves::CAVE_SIDES;
use crate::mapgen::overgrown::PLANT_COVER;
use crate::mapgen::ruins::STUB_ROOM_AREA;
use crate::mapgen::terrain::{LUMPS, LUMP_TILES, PLAIN_ARRIVAL};
use crate::mapgen::undergrowth::LITTER_COVER;
use crate::mapgen::{dead_ends, generate, shaped_room, Layout, Shape, DOOR_MAX, DOOR_MIN, PILLAR_ROOM_AREA};
use crate::mapgen::{hunting_grounds, jungle};
use crate::mutate::Role;
use crate::rng::Rng;
use crate::test_util::{extra_with, graft, par_seeds, temp_store, toughen};
use crate::theme::{Home, Theme};

const MIXED: [Theme; 9] = [
    Theme::Flooded,
    Theme::Rifts,
    Theme::Crypts,
    Theme::Wilds,
    Theme::Overgrown,
    Theme::Foundry,
    Theme::Caves,
    Theme::Ruins,
    Theme::Temple,
];

/// Every theme but the plain Halls.
fn themed() -> impl Iterator<Item = Theme> {
    Theme::ALL.into_iter().filter(|t| *t != Theme::Halls)
}

/// Every tile reached on foot from `from` without touching embers or webs.
fn on_foot(map: &crate::map::Map, from: (i32, i32)) -> HashSet<(i32, i32)> {
    let mut seen = HashSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some(at) = queue.pop_front() {
        for (dx, dy) in DIRECTIONS {
            let next = (at.0 + dx, at.1 + dy);
            if map.holds(next, Moves::ON_FOOT.wary()) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen
}

#[test]
fn slow_every_themed_floor_is_whole_on_foot() {
    par_seeds(0..300, |seed| {
        for theme in themed() {
            let what = format!("seed {seed} {}", theme.name());
            let lay = generate(theme, &mut Rng::new(seed));
            let reached = on_foot(&lay.map, lay.start);
            assert!(reached.contains(&lay.stairs), "{what}: the stairs");
            for t in lay.doors.iter().flat_map(|d| &d.tiles) {
                assert!(reached.contains(t) && lay.map.tile(t.0, t.1) == Tile::Floor, "{what}: a door");
            }
            let (mut gaps, mut plants, mut embers) = (0, 0, 0);
            for (r, room) in lay.rooms.iter().enumerate() {
                assert!(room.tiles().iter().any(|t| reached.contains(t)), "{what}: room {r}");
                for t in room.tiles() {
                    let tile = lay.map.tile(t.0, t.1);
                    gaps += tile.is_gap() as usize;
                    plants += (tile == Tile::Plants) as usize;
                    embers += (tile == Tile::Embers) as usize;
                    let kept_off = matches!(tile, Tile::Embers | Tile::Web);
                    assert!(
                        reached.contains(&t) || tile.is_gap() || kept_off || lay.map.islets.contains(&t),
                        "{what}: {t:?} is cut off"
                    );
                    if r == lay.stairs_room {
                        assert!(
                            !tile.is_water()
                                && !tile.is_gap()
                                && !matches!(tile, Tile::Plants | Tile::Embers | Tile::Web | Tile::Cloud),
                            "{what}: the stairs room is plain"
                        );
                    }
                    let near = (t.0 - lay.start.0).abs().max((t.1 - lay.start.1).abs()) <= PLAIN_ARRIVAL;
                    assert!(!near || tile == Tile::Floor || tile == Tile::Stairs, "{what}: the arrival is plain");
                }
            }
            let wet =
                [Theme::Flooded, Theme::Rifts, Theme::Aerie, Theme::WindingDeep, Theme::SacredGrove, Theme::Paradise];
            assert_eq!(gaps > 0, wet.contains(&theme), "{what}");
            let cover = match theme {
                Theme::Overgrown => PLANT_COVER,
                Theme::Undergrowth => LITTER_COVER,
                Theme::HuntingGrounds => hunting_grounds::PLANT_COVER,
                Theme::Jungle => jungle::PLANT_COVER,
                _ => (0, 0),
            };
            assert_eq!(plants > 0, cover.1 > 0, "{what}");
            assert_eq!(embers > 0, matches!(theme, Theme::Foundry | Theme::DragonHoard), "{what}");
            for room in &lay.rooms {
                let n = room.tiles().iter().filter(|t| lay.map.tile(t.0, t.1) == Tile::Plants).count() as i32;
                let covers = (room.area() * cover.0 / 100..=room.area() * cover.1 / 100).contains(&n);
                assert!(n == 0 || covers, "{what}: {n} plants in a room of {}", room.area());
            }
            // Dead ends without a gap, as many as the floor has up to 2.
            let doors = |r: usize| lay.doors.iter().filter(|d| d.a == r || d.b == r).count();
            let ends: Vec<usize> = (0..lay.rooms.len())
                .filter(|r| *r != lay.start_room && *r != lay.stairs_room && doors(*r) == 1)
                .collect();
            let plain = ends
                .iter()
                .filter(|r| lay.rooms[**r].tiles().iter().all(|t| lay.map.tile(t.0, t.1) == Tile::Floor))
                .count();
            if !matches!(theme, Theme::Crypts | Theme::Wilds | Theme::Haunt) {
                assert!(plain >= ends.len().min(2), "{what}: {plain} of {} dead ends are plain", ends.len());
            }
        }
    });
}

#[test]
fn slow_nobody_spawns_stranded_and_loot_lies_on_the_ground() {
    par_seeds(0..24, |seed| {
        for theme in themed() {
            let mut g = Game::new_themed(seed, Some(theme));
            for depth in [2, 3, 5] {
                g.enter_floor(depth);
                let what = format!("seed {seed} {} floor {depth}", theme.name());
                assert_eq!(g.theme, theme);
                // (The loner of an Aerie starts out over a chasm, flying.)
                for a in g.actors.iter().filter(|a| !(a.rules.perched && a.body.moves().flies)) {
                    let tile = g.map.tile(a.pos.0, a.pos.1);
                    assert!(
                        matches!(tile, Tile::Floor | Tile::Stairs | Tile::Plants | Tile::Trampled | Tile::Cloud),
                        "{what}: {} on {tile:?}",
                        a.name()
                    );
                    assert!(g.map.is_mainland(a.pos), "{what}: {} on an islet", a.name());
                }
                let finds = g
                    .floor_gear
                    .iter()
                    .map(|(p, _)| p)
                    .chain(g.floor_consumables.iter().map(|(p, _)| p))
                    .filter(|p| g.map.islets.contains(p))
                    .count();
                assert_eq!(finds, usize::from(!g.map.islets.is_empty()), "{what}: one find on an islet");
                let ground = |p: &(i32, i32)| g.map.is_walkable(p.0, p.1) && !g.map.is_embers(*p);
                assert!(
                    g.floor_gear.iter().all(|(p, _)| ground(p)) && g.floor_consumables.iter().all(|(p, _)| ground(p)),
                    "{what}"
                );
            }
        }
    });
}

#[test]
fn three_main_types_come_from_the_themes_groups() {
    par_seeds(0..12, |seed| {
        for theme in MIXED {
            let mut g = Game::new_themed(seed, Some(theme));
            g.enter_floor(3);
            let Home::Half(groups, _) = theme.home() else { panic!("two groups") };
            let fit = g.kinds[..6].iter().filter(|k| groups.contains(&k.species.group())).count();
            assert!(fit >= 3, "seed {seed} {}: only {fit} fit", theme.name());
        }
    });
}

#[test]
fn a_floor_depends_on_the_seed_and_the_stairs_taken_only() {
    for seed in 0..6 {
        let mut a = Game::new(seed);
        let mut b = Game::new(seed);
        for _ in 0..25 {
            b.player_act(Action::Wait);
        }
        for depth in 2..5 {
            a.enter_floor(depth);
            b.enter_floor(depth);
            assert_eq!(a.theme, b.theme);
            assert_eq!((a.map.width, a.map.height, a.stairs), (b.map.width, b.map.height, b.stairs));
            for (x, y) in (0..a.map.height).flat_map(|y| (0..a.map.width).map(move |x| (x, y))) {
                assert_eq!(a.map.tile(x, y), b.map.tile(x, y));
            }
        }
    }
}

#[test]
fn arriving_names_the_theme() {
    let mut g = Game::new_themed(3, Some(Theme::Rifts));
    g.enter_floor(2);
    let stairs = g.stairs.unwrap();
    for id in g.actors.iter().filter(|a| a.body.has_seal()).map(|a| a.id).collect::<Vec<_>>() {
        g.test_kill(id, "you");
    }
    if let Some(id) = g.actor_at(stairs).map(|a| a.id) {
        g.test_kill(id, "you");
    }
    g.actors[0].pos = stairs;
    g.update_fov();
    assert!(g.player_act(Action::Descend));
    assert!(g.log.iter().any(|l| l.contains(Theme::Rifts.arrival())));
}

#[test]
fn a_themed_floor_is_saved_and_loaded() {
    let (store, _dir) = temp_store("themed");
    for theme in themed() {
        let mut g = Game::new_themed(5, Some(theme));
        g.enter_floor(2);
        store.save(&g).unwrap();
        let mut back = store.load().unwrap();
        assert_eq!((back.theme, back.depth, &back.map.islets), (theme, 2, &g.map.islets));
        for (x, y) in (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| (x, y))) {
            assert_eq!(g.map.tile(x, y), back.map.tile(x, y));
        }
        // They play on the same.
        for i in 0..20 {
            let d = DIRECTIONS[i % 8];
            assert_eq!(g.player_act(Action::Move(d.0, d.1)), back.player_act(Action::Move(d.0, d.1)));
        }
        assert_eq!(g.log, back.log);
    }
}

/// Every aquatic species swims, with a part of its own that can be grafted.
#[test]
fn aquatic_species_swim() {
    for s in Species::ALL {
        let body = s.body(&mut IdGen::default());
        if families(s).contains(&CreatureFamily::Aquatic) {
            assert!(body.moves().swims, "{} swims", s.name());
            let graftable = body.parts.iter().any(|p| {
                p.def.extra.contains(&ExtraEffect::Swims)
                    && crate::body::ALL_PARTS.iter().any(|d| std::ptr::eq(*d, p.def))
            });
            assert!(graftable, "{} has a part that swims to take", s.name());
        }
    }
}

/// The wings Chig named that don't fly, and the shrieker's gills.
#[test]
fn beetles_and_stubs_do_not_fly() {
    for s in [Species::GiantBeetle, Species::Ostrich, Species::Cassowary, Species::Shrieker] {
        let moves = s.body(&mut IdGen::default()).moves();
        assert!(!moves.flies && !moves.swims, "{}", s.name());
    }
}

/// Random walks on every theme: nobody ends a turn where nothing holds them
/// up unless they just lost what did (or are getting off an islet), guardians never leave the ground, and
/// nothing lies over a gap.
#[test]
fn slow_random_walks_keep_everyone_on_their_feet() {
    let (mut over, mut burnt) = (0, 0);
    let themes: Vec<Theme> = themed().filter(|t| !matches!(t, Theme::Crypts | Theme::Wilds)).collect();
    let n = themes.len() as u64;
    for (o, b) in par_seeds(0..n * 6, |seed| {
        let theme = themes[(seed % n) as usize];
        let mut g = Game::new_themed(seed, Some(theme));
        let mut rng = Rng::new(seed ^ 0xF100D);
        let (mut over, mut burnt) = (0, 0);
        for depth in [2, 4] {
            g.enter_floor(depth);
            let human = crate::body::human(g.ids());
            g.set_player_body(human);
            // A walker, a swimmer and a flier.
            match seed / n % 3 {
                1 => drop(graft(&mut g, 0, extra_with(ExtraEffect::Swims), None)),
                2 => drop(graft(&mut g, 0, &FEATHERED_WINGS, None)),
                _ => {}
            }
            let mut before: HashMap<u32, (Moves, bool, bool)> = HashMap::new();
            for step in 0..220 {
                assert_eq!(g.state, RunState::Playing);
                toughen(&mut g);
                let me = g.player().pos;
                let foe = g.visible_enemies().into_iter().filter_map(|id| g.actor(id)).map(|a| a.pos).next();
                let d = match foe {
                    Some(p) if rng.percent(50) => ((p.0 - me.0).signum(), (p.1 - me.1).signum()),
                    _ => DIRECTIONS[rng.range(0, 7) as usize],
                };
                if !g.player_act(Action::Move(d.0, d.1)) {
                    g.player_act(Action::Wait);
                }
                let what = format!("seed {seed} {} floor {depth} step {step}", theme.name());
                let mut now = HashMap::new();
                for (i, a) in g.actors.iter().enumerate().filter(|(_, a)| !a.swallowed()) {
                    assert!(!g.map.is_solid(a.pos), "{what}: {} in a wall", a.name());
                    if a.role == Some(Role::Guardian) {
                        assert!(
                            g.map.is_walkable(a.pos.0, a.pos.1),
                            "{what}: the guardian {} left the ground",
                            a.name()
                        );
                    }
                    let (moves, stranded) = (g.moves(a), g.is_stranded(i));
                    burnt += (i > 0 && g.map.is_embers(a.pos)) as usize;
                    over += g.map.tile(a.pos.0, a.pos.1).is_gap() as usize;
                    if stranded {
                        let excused = before.get(&a.id).is_none_or(|(had, was, islet)| *had != moves || *was || *islet);
                        assert!(excused, "{what}: {} is over a gap that {moves:?} can't cross", a.name());
                    }
                    now.insert(a.id, (moves, stranded, g.map.islets.contains(&a.pos)));
                }
                before = now;
                let lies = g
                    .floor
                    .iter()
                    .map(|(p, _)| *p)
                    .chain(g.floor_gear.iter().map(|(p, _)| *p))
                    .chain(g.floor_consumables.iter().map(|(p, _)| *p))
                    .chain(g.mulch_piles.iter().map(|(p, _)| *p));
                for p in lies {
                    assert!(g.map.is_walkable(p.0, p.1), "{what}: something lies over a gap at {p:?}");
                }
            }
        }
        (over, burnt)
    }) {
        over += o;
        burnt += b;
    }
    println!("{over} creature turns over gaps, {burnt} on embers");
    assert!(over > 100, "the walks did see creatures over gaps: {over}");
}

/// Sight on Overgrown floors: the same from both ends, never past a plant,
/// and nobody deep in a patch is seen from more than a tile off.
#[test]
fn plants_hide_what_stands_deep_in_them() {
    par_seeds(0..12, |seed| {
        let lay = generate(Theme::Overgrown, &mut Rng::new(seed));
        let map = &lay.map;
        for room in &lay.rooms {
            let tiles = room.tiles();
            let deep =
                |t: (i32, i32)| (-1..=1).all(|dy| (-1..=1).all(|dx| map.tile(t.0 + dx, t.1 + dy) == Tile::Plants));
            for a in &tiles {
                let seen = crate::fov::field_of_view(map, *a, 30);
                for b in &tiles {
                    let sees = map.line_of_sight(*a, *b);
                    assert_eq!(sees, map.line_of_sight(*b, *a), "seed {seed}: {a:?} {b:?}");
                    let far = (a.0 - b.0).abs().max((a.1 - b.1).abs()) > 1;
                    assert!(!(sees && far && (deep(*a) || deep(*b))), "seed {seed}: {a:?} sees {b:?} deep in plants");
                    // What is drawn as seen is what the lines say.
                    assert_eq!(seen[map.index(*b).unwrap()], sees || a == b, "seed {seed}: {a:?} {b:?}");
                }
            }
        }
    });
}

/// The tiles of a list that hang together, group by group.
fn clumps(tiles: Vec<(i32, i32)>) -> Vec<Vec<(i32, i32)>> {
    let mut left: HashSet<(i32, i32)> = tiles.iter().copied().collect();
    let mut out = Vec::new();
    for t in tiles {
        if !left.remove(&t) {
            continue;
        }
        let mut clump = vec![t];
        let mut i = 0;
        while i < clump.len() {
            let at = clump[i];
            clump.extend(DIRECTIONS.map(|(dx, dy)| (at.0 + dx, at.1 + dy)).into_iter().filter(|n| left.remove(n)));
            i += 1;
        }
        out.push(clump);
    }
    out
}

/// The rock standing inside a room: what its outline has and its floor
/// hasn't.
fn rock_in(lay: &Layout, room: usize) -> Vec<(i32, i32)> {
    let r = lay.rooms[room];
    shaped_room(lay.shapes[room], r.x, r.y, r.w, r.h).tiles().into_iter().filter(|t| !r.contains(*t)).collect()
}

#[test]
fn caves_have_rough_rooms_in_one_piece_with_lumps_of_rock() {
    let (mut large, mut lumps, mut uneven, mut rooms) = (0, 0, 0, 0);
    for seed in 0..200 {
        let lay = generate(Theme::Caves, &mut Rng::new(seed));
        for (i, room) in lay.rooms.iter().enumerate() {
            let what = format!("seed {seed} room {i}");
            assert!(matches!(lay.shapes[i], Shape::Rough(_)), "{what}");
            assert!(
                (CAVE_SIDES.0..=CAVE_SIDES.1).contains(&room.w) && (CAVE_SIDES.0..=CAVE_SIDES.1).contains(&room.h),
                "{what}"
            );
            assert_eq!(clumps(room.tiles()).len(), 1, "{what} is in one piece without its doors");
            let whole = shaped_room(lay.shapes[i], room.x, room.y, room.w, room.h);
            rooms += 1;
            let starts: HashSet<i32> = (room.y + 3..room.y + room.h - 3)
                .filter_map(|y| (room.x..room.x + room.w).find(|x| whole.contains((*x, y))))
                .collect();
            uneven += (starts.len() > 1) as usize;
            let rock = clumps(rock_in(&lay, i));
            assert!(rock.is_empty() || whole.area() >= PILLAR_ROOM_AREA, "{what}: a lump in a small room");
            large += (whole.area() >= PILLAR_ROOM_AREA) as usize;
            lumps += rock.len();
            assert!(rock.len() <= LUMPS.1 as usize, "{what}: {} lumps", rock.len());
            for lump in rock {
                assert!((LUMP_TILES.0..=LUMP_TILES.1).contains(&(lump.len() as i32)), "{what}: {lump:?}");
                assert!(lump.iter().all(|t| !lay.map.is_walkable(t.0, t.1)), "{what}");
            }
        }
    }
    println!("{rooms} rooms, {large} large with {lumps} lumps, {uneven} with an uneven left side");
    assert!(lumps > large, "large rooms have lumps: {lumps} in {large}");
    assert!(uneven * 10 > rooms * 8, "{uneven} of {rooms} rooms have a rough side");
}

/// Ruins are Halls (the same rolls give the same rooms and first doors)
/// with more openings and with broken walls.
#[test]
fn ruins_have_many_openings_and_broken_walls_but_keep_their_dead_ends() {
    let (mut halls_doors, mut doors, mut second, mut stubs, mut two_ends, mut halls_two_ends) = (0, 0, 0, 0, 0, 0);
    for seed in 0..300 {
        let what = format!("seed {seed}");
        let halls = generate(Theme::Halls, &mut Rng::new(seed));
        let lay = generate(Theme::Ruins, &mut Rng::new(seed));
        assert_eq!((lay.start, lay.stairs, &lay.shapes), (halls.start, halls.stairs, &halls.shapes), "{what}");
        assert_eq!(lay.doors[..halls.doors.len()], halls.doors, "{what}");
        let extra = &lay.doors[halls.doors.len()..];
        halls_doors += halls.doors.len();
        doors += lay.doors.len();
        for (i, d) in extra.iter().enumerate() {
            assert!(d.a != lay.stairs_room && d.b != lay.stairs_room, "{what}: the stairs room gets no more");
            assert!((DOOR_MIN..=DOOR_MAX).contains(&d.width), "{what}");
            // Rock between it and every door before it, so none runs
            // together with another into a wider one.
            let before = &lay.doors[..halls.doors.len() + i];
            for o in before {
                assert!(
                    d.tiles.iter().all(|t| o.tiles.iter().all(|u| crate::map::distance(*t, *u) > 1)),
                    "{what}: two doors touch"
                );
            }
            let twins = before.iter().filter(|o| (o.a, o.b) == (d.a, d.b)).count();
            assert!(twins <= 1, "{what}: a third door between two rooms");
            second += twins;
        }
        let ends = |lay: &Layout| dead_ends(lay.rooms.len(), &lay.doors, &[lay.start_room, lay.stairs_room]).len();
        assert!(ends(&lay) >= ends(&halls).min(2), "{what}: dead ends are kept");
        two_ends += (ends(&lay) >= 2) as usize;
        halls_two_ends += (ends(&halls) >= 2) as usize;
        for (i, room) in lay.rooms.iter().enumerate() {
            assert_eq!(clumps(room.tiles()).len(), 1, "{what} room {i} is in one piece");
            let pillars = rock_in(&halls, i);
            let broken: Vec<(i32, i32)> = rock_in(&lay, i).into_iter().filter(|t| !pillars.contains(t)).collect();
            assert!(
                broken.is_empty() || (i != lay.stairs_room && halls.rooms[i].area() >= STUB_ROOM_AREA),
                "{what} room {i}"
            );
            for t in &broken {
                assert!(!lay.map.is_walkable(t.0, t.1), "{what}");
                // Two tiles off the room's edge.
                let whole = shaped_room(lay.shapes[i], room.x, room.y, room.w, room.h);
                assert!(
                    (-2..=2).all(|dy| (-2..=2).all(|dx| whole.contains((t.0 + dx, t.1 + dy)))),
                    "{what} room {i}: {t:?}"
                );
            }
            stubs += clumps(broken).len();
        }
    }
    println!("doors a floor: Halls {}, Ruins {} ({} second ones); {} pieces of broken wall; two dead ends on {two_ends} of 300 floors, {halls_two_ends} in Halls",
        halls_doors as f32 / 300.0, doors as f32 / 300.0, second as f32 / 300.0, stubs as f32 / 300.0);
    assert!(doors * 10 > halls_doors * 13, "Ruins have many more doors: {doors} against {halls_doors}");
    assert!(second > 300 && stubs > 1500, "{second} second doors, {stubs} pieces of wall");
}

/// The guardian and all of a swarm find a place in a cave's stairs room, the
/// small ones too: placing stops only where a room has no free tile left.
#[test]
fn guardian_swarms_fit_the_stairs_room_of_caves() {
    let fullest = par_seeds(0..40, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::Caves));
        let mut most = 0.0f32;
        for depth in 2..=6 {
            g.enter_floor(depth);
            let room = g.stairs_room.unwrap();
            let guardians = g.actors.iter().filter(|a| a.role == Some(Role::Guardian)).count();
            let tiles = g.rooms[room].area() as usize;
            assert!(guardians >= 1 && guardians < tiles - 1, "seed {seed} floor {depth}: {guardians} on {tiles} tiles");
            most = most.max(guardians as f32 / tiles as f32);
        }
        most
    });
    println!("the fullest stairs room: {:.0}%", 100.0 * fullest.into_iter().fold(0.0, f32::max));
}

/// Creatures come at a player who waits on every Foundry floor, and hardly
/// ever over embers: those without fire affinity only when pushed there or
/// when nothing else leads to the player.
#[test]
fn creatures_keep_off_the_embers_on_their_way() {
    let (mut turns, mut on) = (0, 0);
    for (t, o) in par_seeds(0..16, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::Foundry));
        g.enter_floor(3);
        let (mut turns, mut on) = (0, 0);
        for _ in 0..120 {
            toughen(&mut g);
            g.player_act(Action::Wait);
            for a in g.actors.iter().skip(1).filter(|a| !a.swallowed() && !a.body.moves().flies) {
                if a.body.net_affinity().get(crate::element::Element::Fire) <= 0.0 {
                    turns += 1;
                    on += g.map.is_embers(a.pos) as usize;
                }
            }
        }
        (turns, on)
    }) {
        turns += t;
        on += o;
    }
    println!("{on} of {turns} creature turns on embers");
    assert!(on * 1000 <= turns, "{on} of {turns} creature turns on embers");
}
