//! What floors of several themes put in their rooms: trees, lumps of rock,
//! tall plants, water, chasms and embers, and where none of it may go.

use super::*;

/// Dead-end rooms kept without water, chasms, plants or embers, where
/// the floor has them, for special rooms.
pub const PLAIN_DEAD_ENDS: usize = 2;
/// Tiles round the arrival point that stay plain floor. GUESS.
pub const PLAIN_ARRIVAL: i32 = 2;
/// Width of a chasm across a room, and of the floor bridge over it. GUESS.
pub const CHASM_WIDTH: (i32, i32) = (2, 4);
pub const BRIDGE_WIDTH: (i32, i32) = (2, 3);
/// Percent of chasms that run across the whole room; the rest are pits.
/// GUESS.
pub const CROSSING_CHANCE: i32 = 70;
/// Fewer tiles than this is not worth calling a pool or a chasm. GUESS.
pub(super) const GAP_AREA_MIN: usize = 9;
/// Percent chance that a floor with room for an islet has one. GUESS.
pub const ISLET_CHANCE: i32 = 60;
/// The most tiles an islet has. GUESS.
pub const ISLET_MAX: usize = 3;
/// How far a patch of plants reaches from its middle. GUESS.
pub(super) const PATCH_REACH: (i32, i32) = (1, 4);
/// Width of a channel of embers, how far a pit reaches from its middle, and
/// the fewest tiles either has. Channels are `CROSSING_CHANCE` percent of
/// them, with a bridge as wide as a chasm's (`BRIDGE_WIDTH`). GUESS.
pub const CHANNEL_WIDTH: (i32, i32) = (1, 2);
pub(super) const PIT_REACH: (i32, i32) = (1, 2);
pub(super) const EMBER_AREA_MIN: usize = 4;
/// Lumps of rock in a room of `PILLAR_ROOM_AREA` or more, and the
/// tiles in each. GUESS.
pub const LUMPS: (i32, i32) = (1, 4);
pub const LUMP_TILES: (i32, i32) = (2, 6);

/// Tiles nothing is put on, row by row: doors and the floor next to them,
/// the stairs and the floor next to them, and round the arrival point.
pub(super) fn plain_tiles(lay: &Layout) -> Vec<bool> {
    let mut plain = vec![false; (lay.map.width * lay.map.height) as usize];
    let mut keep = |at: (i32, i32), r: i32| {
        for t in (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (at.0 + dx, at.1 + dy))) {
            if let Some(i) = lay.map.index(t) {
                plain[i] = true;
            }
        }
    };
    for t in lay.doors.iter().flat_map(|d| &d.tiles) {
        keep(*t, 1);
    }
    keep(lay.stairs, 1);
    keep(lay.start, PLAIN_ARRIVAL);
    plain
}

/// Put something solid on a tile of a room if nothing else is there and
/// all eight tiles round it are the room's floor, so that single tombs and
/// trees never close a way. True if it did.
pub(super) fn add_solid(lay: &mut Layout, room: usize, plain: &[bool], at: (i32, i32), tile: Tile) -> bool {
    let clear = (-1..=1).all(|dy| (-1..=1).all(|dx| lay.rooms[room].contains((at.0 + dx, at.1 + dy))));
    if !clear || lay.map.index(at).is_none_or(|i| plain[i]) {
        return false;
    }
    lay.rooms[room].remove(at);
    lay.map.set(at.0, at.1, tile);
    true
}

/// Single solid things (trees, ...) strewn about a room, as many as
/// `count` rolls, or fewer where there is no place for them (`add_solid`).
pub(super) fn scatter(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool], count: (i32, i32), tile: Tile) {
    let r = lay.rooms[room];
    let want = rng.range(count.0, count.1);
    let mut placed = 0;
    for _ in 0..60 {
        if placed >= want {
            break;
        }
        let at = (rng.range(r.x + 1, r.x + r.w - 2), rng.range(r.y + 1, r.y + r.h - 2));
        placed += add_solid(lay, room, plain, at, tile) as i32;
    }
}

/// `add_solid` for a row of tiles side by side: all of it, with floor all
/// round it, or none.
pub(super) fn add_solid_row(lay: &mut Layout, room: usize, plain: &[bool], row: &[(i32, i32)], tile: Tile) -> bool {
    let r = lay.rooms[room];
    let clear = |t: &(i32, i32)| {
        (-1..=1).all(|dy| (-1..=1).all(|dx| r.contains((t.0 + dx, t.1 + dy))))
            && lay.map.index(*t).is_some_and(|i| !plain[i])
    };
    if row.is_empty() || !row.iter().all(clear) {
        return false;
    }
    for t in row {
        lay.rooms[room].remove(*t);
        lay.map.set(t.0, t.1, tile);
    }
    true
}

/// The places along a side with a thing every `step` tiles: as many as fit,
/// `margin` or more from both ends and as far from one as from the other.
pub(super) fn evenly_along(side: i32, margin: i32, step: i32) -> impl Iterator<Item = i32> {
    let span = side - 1 - 2 * margin;
    (margin + span.max(0) % step / 2..side - margin).step_by(step as usize)
}

/// Lumps of rock in a large cave room, in place of pillars. Each keeps a
/// tile of floor all round it, and one that cut anything off for walkers
/// would be taken out again.
pub(super) fn add_lumps(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) {
    if lay.rooms[room].area() < PILLAR_ROOM_AREA {
        return;
    }
    let want = rng.range(LUMPS.0, LUMPS.1);
    let mut placed = 0;
    for _ in 0..60 {
        if placed >= want {
            break;
        }
        let before = lay.rooms[room];
        let fits = |t: (i32, i32)| {
            (-1..=1).all(|dy| (-1..=1).all(|dx| before.contains((t.0 + dx, t.1 + dy))))
                && lay.map.index(t).is_some_and(|i| !plain[i])
        };
        let size = rng.range(LUMP_TILES.0, LUMP_TILES.1) as usize;
        let mut lump =
            vec![(rng.range(before.x, before.x + before.w - 1), rng.range(before.y, before.y + before.h - 1))];
        if !fits(lump[0]) {
            continue;
        }
        for _ in 0..20 {
            if lump.len() >= size {
                break;
            }
            let from = lump[rng.index(lump.len())];
            let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)][rng.index(4)];
            let t = (from.0 + dx, from.1 + dy);
            if fits(t) && !lump.contains(&t) {
                lump.push(t);
            }
        }
        if lump.len() < LUMP_TILES.0 as usize {
            continue;
        }
        for t in &lump {
            lay.rooms[room].remove(*t);
            lay.map.set(t.0, t.1, Tile::Wall);
        }
        if walkable_whole(lay) {
            placed += 1;
        } else {
            lay.rooms[room] = before;
            for t in &lump {
                lay.map.set(t.0, t.1, Tile::Floor);
            }
        }
    }
}

/// The rooms that may have terrain, in random order: not the stairs room,
/// so the guardian fight stays as it was tuned, and not `PLAIN_DEAD_ENDS` dead
/// ends.
pub(super) fn terrain_rooms(lay: &Layout, rng: &mut Rng) -> Vec<usize> {
    let mut rooms: Vec<usize> = (0..lay.rooms.len()).filter(|r| *r != lay.stairs_room).collect();
    for i in (1..rooms.len()).rev() {
        rooms.swap(i, rng.range(0, i as i32) as usize);
    }
    let ends = dead_ends(lay.rooms.len(), &lay.doors, &[lay.start_room, lay.stairs_room]);
    let mut kept = 0;
    rooms.retain(|r| {
        let keep = ends.contains(r) && kept < PLAIN_DEAD_ENDS;
        kept += keep as usize;
        !keep
    });
    rooms
}

/// Patches of tall plants in `share` percent of the floor's rooms, as far
/// as there are enough `rooms` that may have them; each covers `cover`
/// percent of its room, least and most. False if no room took any.
pub(super) fn add_plants(
    lay: &mut Layout,
    rng: &mut Rng,
    rooms: &[usize],
    plain: &[bool],
    share: usize,
    cover: (i32, i32),
) -> bool {
    let want = (lay.rooms.len() * share).div_ceil(100);
    let mut placed = 0;
    for &r in rooms {
        if placed >= want {
            break;
        }
        placed += patch_room(lay, rng, r, plain, cover, Tile::Plants) as usize;
    }
    placed > 0
}

/// Patches of a tile that can be walked through, in one room, until they cover
/// the share of it that was rolled, never more than the most. True if it took
/// at least the least.
pub(super) fn patch_room(
    lay: &mut Layout,
    rng: &mut Rng,
    room: usize,
    plain: &[bool],
    cover: (i32, i32),
    tile: Tile,
) -> bool {
    let r = lay.rooms[room];
    let share = |percent: i32| (r.area() * percent / 100) as usize;
    let want = share(rng.range(cover.0, cover.1));
    let mut grown: Vec<(i32, i32)> = Vec::new();
    for _ in 0..60 {
        if grown.len() >= want {
            break;
        }
        let patch: Vec<(i32, i32)> =
            on_floor(lay, &r, plain, blob(rng, &r, PATCH_REACH)).into_iter().filter(|t| !grown.contains(t)).collect();
        if grown.len() + patch.len() <= share(cover.1) {
            grown.extend(patch);
        }
    }
    if grown.len() < share(cover.0).max(1) {
        return false;
    }
    for t in grown {
        lay.map.set(t.0, t.1, tile);
    }
    true
}

/// Those of `cells` that are a room's plain floor and may have terrain.
pub(super) fn on_floor(lay: &Layout, r: &Room, plain: &[bool], cells: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    let free = |t: &(i32, i32)| {
        r.contains(*t) && lay.map.tile(t.0, t.1) == Tile::Floor && lay.map.index(*t).is_some_and(|i| !plain[i])
    };
    cells.into_iter().filter(free).collect()
}

/// `add_gaps_in` half the rooms that may have one (GUESS).
pub(super) fn add_gaps(lay: &mut Layout, rng: &mut Rng, gap: Tile) -> bool {
    add_gaps_in(lay, rng, gap, 50)
}

/// Pools (`Tile::Deep`), chasms (`Tile::Chasm`) or embers (`Tile::Embers`)
/// in `share` percent of the rooms that may have one. Then maybe an islet,
/// but not in embers. False if no room took any.
pub(super) fn add_gaps_in(lay: &mut Layout, rng: &mut Rng, gap: Tile, share: usize) -> bool {
    let plain = plain_tiles(lay);
    let rooms = terrain_rooms(lay, rng);
    let want = (rooms.len() * share).div_ceil(100);
    let mut placed = 0;
    for r in rooms {
        if placed >= want {
            break;
        }
        placed += add_gap(lay, rng, r, &plain, gap) as usize;
    }
    if placed == 0 {
        return false;
    }
    if gap.is_gap() && rng.percent(ISLET_CHANCE) {
        add_islet(lay, rng);
    }
    true
}

/// One pool, chasm or bed of embers in a room, wherever a few tries find a
/// place that cuts nothing off for walkers. True if one fit.
pub(super) fn add_gap(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool], gap: Tile) -> bool {
    let r = lay.rooms[room];
    for _ in 0..30 {
        let (width, reach, least) = match gap {
            Tile::Embers => (CHANNEL_WIDTH, PIT_REACH, EMBER_AREA_MIN),
            _ => (CHASM_WIDTH, (2, ROOM_SIDE_MAX), GAP_AREA_MIN),
        };
        let cells = if gap != Tile::Deep && rng.percent(CROSSING_CHANCE) {
            crossing(rng, &r, width)
        } else {
            blob(rng, &r, reach)
        };
        let cells = on_floor(lay, &r, plain, cells);
        if cells.len() >= least && fill_gap(lay, &cells, gap) {
            return true;
        }
    }
    false
}

/// Turn tiles of plain floor into one pool, chasm or bed of embers, unless
/// that cuts something off for walkers. True if it did.
pub(super) fn fill_gap(lay: &mut Layout, cells: &[(i32, i32)], gap: Tile) -> bool {
    for t in cells {
        // A pool is shallow all along its edge.
        let inside = (-1..=1).all(|dy| (-1..=1).all(|dx| cells.contains(&(t.0 + dx, t.1 + dy))));
        lay.map.set(t.0, t.1, if gap == Tile::Deep && !inside { Tile::Shallow } else { gap });
    }
    let whole = !cells.is_empty() && walkable_whole(lay);
    if !whole {
        for t in cells {
            lay.map.set(t.0, t.1, Tile::Floor);
        }
    }
    whole
}

/// Whether every tile that can be walked on without touching embers is
/// reached that way from where the player arrives.
pub(super) fn walkable_whole(lay: &Layout) -> bool {
    let moves = Moves::ON_FOOT.wary();
    let steps = walk_distances_by(&lay.map, moves, lay.start);
    (0..steps.len() as i32)
        .all(|i| steps[i as usize].is_some() || !lay.map.holds((i % lay.map.width, i / lay.map.width), moves))
}

/// The tiles of an ellipse somewhere in a room's box, its half axes within
/// `reach` and half the room's sides.
pub(super) fn blob(rng: &mut Rng, r: &Room, reach: (i32, i32)) -> Vec<(i32, i32)> {
    let mut half = |side: i32| rng.range(reach.0, (side / 2).clamp(reach.0, reach.1));
    let (rx, ry) = (half(r.w), half(r.h));
    let (cx, cy) = (rng.range(r.x + 1, r.x + r.w - 2), rng.range(r.y + 1, r.y + r.h - 2));
    let inside = |dx: i32, dy: i32| {
        let (fx, fy) = (dx as f32 / (rx as f32 + 0.4), dy as f32 / (ry as f32 + 0.4));
        fx * fx + fy * fy <= 1.0
    };
    (-ry..=ry)
        .flat_map(|dy| (-rx..=rx).map(move |dx| (dx, dy)))
        .filter(|d| inside(d.0, d.1))
        .map(|d| (cx + d.0, cy + d.1))
        .collect()
}

/// The tiles of a winding chasm or channel, of a rolled `width`, across a
/// room's box, but for a bridge.
pub(super) fn crossing(rng: &mut Rng, r: &Room, width: (i32, i32)) -> Vec<(i32, i32)> {
    let across = rng.percent(50);
    let (long, wide) = if across { (r.w, r.h) } else { (r.h, r.w) };
    let width = rng.range(width.0, width.1);
    let last = wide - 1 - width;
    if last < 1 {
        return Vec::new();
    }
    let bridge = rng.range(BRIDGE_WIDTH.0, BRIDGE_WIDTH.1);
    let bridge_at = rng.range(1, long - 1 - bridge);
    let mut v = rng.range(1, last);
    let mut out = Vec::new();
    for u in 0..long {
        if rng.percent(35) {
            v = (v + if rng.percent(50) { 1 } else { -1 }).clamp(1, last);
        }
        if (bridge_at..bridge_at + bridge).contains(&u) {
            continue;
        }
        out.extend((v..v + width).map(|v| if across { (r.x + u, r.y + v) } else { (r.x + v, r.y + u) }));
    }
    out
}

/// A few tiles of floor in the middle of deep water or a chasm, out of
/// reach on foot: at most one a floor, for one extra find (`Map::islets`).
pub(super) fn add_islet(lay: &mut Layout, rng: &mut Rng) {
    // A tile fits with nothing but gap (or islet) all round.
    let fits = |lay: &Layout, t: (i32, i32)| {
        let near = |dx, dy| (t.0 + dx, t.1 + dy);
        lay.map.tile(t.0, t.1).is_gap()
            && (-1..=1).all(|dy| {
                (-1..=1).all(|dx| {
                    lay.map.tile(near(dx, dy).0, near(dx, dy).1).is_gap() || lay.map.islets.contains(&near(dx, dy))
                })
            })
    };
    let (w, h) = (lay.map.width, lay.map.height);
    let all: Vec<(i32, i32)> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|t| fits(lay, *t)).collect();
    if all.is_empty() {
        return;
    }
    let first = all[rng.index(all.len())];
    for t in [first].into_iter().chain(all.iter().copied().filter(|t| crate::map::distance(*t, first) == 1)) {
        if lay.map.islets.len() < ISLET_MAX && fits(lay, t) {
            lay.map.set(t.0, t.1, Tile::Floor);
            lay.map.islets.push(t);
        }
    }
}
