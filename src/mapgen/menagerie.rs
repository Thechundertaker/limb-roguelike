//! Menagerie: an old zoo. Rectangular pens with bars in the walls between
//! them, and some large ones split by a row of bars with a gap in it. Every
//! pen has its door. Which animal lives where is `game::pens`.

use super::terrain::*;
use super::*;

/// Percent of the walls between two rooms that may have bars that do. They
/// run as far as the two rooms face each other, but for the tiles next to
/// a door. GUESS.
pub const BARS_CHANCE: i32 = 80;
/// Fewer tiles than this in a row stay wall. GUESS.
pub const BARS_MIN: usize = 3;
/// Percent of the rooms of `PILLAR_ROOM_AREA` or more that a row of bars
/// splits, and how wide the gap in it is. GUESS.
pub const SPLIT_CHANCE: i32 = 60;
pub const SPLIT_GAP: (i32, i32) = (2, 3);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Rect, false);
    let plain = plain_tiles(&lay);
    // Not where you arrive, so that nothing sees you there through them.
    let rooms: Vec<usize> = terrain_rooms(&lay, rng).into_iter().filter(|r| *r != lay.start_room).collect();
    let mut placed = false;
    for a in 0..lay.rooms.len() {
        for b in a + 1..lay.rooms.len() {
            if rooms.contains(&a) && rooms.contains(&b) && rng.percent(BARS_CHANCE) {
                placed |= bar_wall(&mut lay, a, b);
            }
        }
    }
    for r in rooms {
        if lay.rooms[r].area() >= PILLAR_ROOM_AREA && rng.percent(SPLIT_CHANCE) {
            split_room(&mut lay, rng, r, &plain);
        }
    }
    placed.then_some(lay)
}

/// Turn the wall between two rooms into bars, but for a post on each side of
/// a door. True if there was a stretch long enough.
fn bar_wall(lay: &mut Layout, a: usize, b: usize) -> bool {
    let at_door = |t: &(i32, i32)| lay.doors.iter().flat_map(|d| &d.tiles).any(|o| crate::map::distance(*t, *o) <= 1);
    let run = facing(&lay.rooms[a], &lay.rooms[b]);
    let barred: Vec<(i32, i32)> = run
        .split(|lane| lane.iter().any(at_door))
        .filter(|stretch| stretch.len() >= BARS_MIN)
        .flatten()
        .flatten()
        .copied()
        .collect();
    for t in &barred {
        lay.map.set(t.0, t.1, Tile::Bars);
    }
    !barred.is_empty()
}

/// A row of bars across a room, from wall to wall but for a gap, wherever a
/// few tries find a place clear of the doors.
fn split_room(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) {
    let r = lay.rooms[room];
    for _ in 0..20 {
        let across = rng.percent(50);
        let (long, wide) = if across { (r.w, r.h) } else { (r.h, r.w) };
        // At least 3 tiles of floor on either side.
        if wide < 7 {
            continue;
        }
        let v = rng.range(3, wide - 4);
        let row: Vec<(i32, i32)> =
            (0..long).map(|u| if across { (r.x + u, r.y + v) } else { (r.x + v, r.y + u) }).collect();
        if row.iter().any(|t| lay.map.index(*t).is_none_or(|i| plain[i])) {
            continue;
        }
        let gap = rng.range(SPLIT_GAP.0, SPLIT_GAP.1);
        let from = rng.range(0, long - gap);
        for (u, t) in row.iter().enumerate() {
            if !(from..from + gap).contains(&(u as i32)) {
                lay.rooms[room].remove(*t);
                lay.map.set(t.0, t.1, Tile::Bars);
            }
        }
        return;
    }
}
