//! Ruins: Halls with many openings and broken inner walls.

use super::terrain::*;
use super::*;

/// Percent chance of a door between two rooms that face each other
/// and have none, and of a second one between two that have one. High,
/// because a cluster has few such places (most rooms share a short wall
/// with few others): this gives about 6 doors more than the 15 of Halls.
/// GUESS.
pub const RUIN_DOOR_CHANCE: i32 = 80;
pub const SECOND_DOOR_CHANCE: i32 = 80;
/// Broken inner walls in a room of `STUB_ROOM_AREA` or more, their
/// length, and percent of those of 4 tiles or more with a tile missing.
/// GUESS.
pub const STUB_ROOM_AREA: i32 = 80;
pub const STUBS: (i32, i32) = (1, 3);
pub const STUB_LENGTH: (i32, i32) = (3, 6);
pub const STUB_GAP_CHANCE: i32 = 50;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Mixed, true);
    add_openings(&mut lay, rng);
    let plain = plain_tiles(&lay);
    // The stairs room gets none, so the guardian fight stays as tuned.
    for r in (0..lay.rooms.len()).filter(|r| *r != lay.stairs_room).collect::<Vec<_>>() {
        add_stubs(&mut lay, rng, r, &plain);
    }
    Some(lay)
}

/// More doors, second ones too, and between rooms whose walls are too thick
/// for a door elsewhere (up to `DOOR_DEPTH_MAX`). `PLAIN_DEAD_ENDS` dead
/// ends get none, so that special rooms have a place, and nor does the
/// stairs room, so that the guardian fight stays as it was tuned.
fn add_openings(lay: &mut Layout, rng: &mut Rng) {
    let mut open = vec![true; lay.rooms.len()];
    open[lay.stairs_room] = false;
    let mut ends = dead_ends(lay.rooms.len(), &lay.doors, &[lay.start_room, lay.stairs_room]);
    for _ in 0..PLAIN_DEAD_ENDS.min(ends.len()) {
        open[ends.swap_remove(rng.index(ends.len()))] = false;
    }
    for a in 0..lay.rooms.len() {
        for b in a + 1..lay.rooms.len() {
            let run = facing_across(&lay.rooms[a], &lay.rooms[b], DOOR_DEPTH_MAX);
            if !open[a] || !open[b] || run.len() < FACING_MIN {
                continue;
            }
            let joined = lay.doors.iter().any(|d| (d.a, d.b) == (a, b));
            if rng.percent(if joined { SECOND_DOOR_CHANCE } else { RUIN_DOOR_CHANCE }) {
                lay.doors.extend(dig_door(&mut lay.map, rng, &run, (a, b), &lay.doors));
            }
        }
    }
}

/// Broken inner walls, one tile thick, in a room that is large enough.
/// Like pillars they keep `PILLAR_CLEARANCE` floor tiles all round, so they
/// never close a way.
fn add_stubs(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) {
    if lay.rooms[room].area() < STUB_ROOM_AREA {
        return;
    }
    let want = rng.range(STUBS.0, STUBS.1);
    let mut placed = 0;
    for _ in 0..80 {
        if placed >= want {
            break;
        }
        let r = lay.rooms[room];
        let long = rng.range(STUB_LENGTH.0, STUB_LENGTH.1);
        let across = rng.percent(50);
        let gap = (long >= 4 && rng.percent(STUB_GAP_CHANCE)).then(|| rng.range(1, long - 2));
        let at = (rng.range(r.x, r.x + r.w - 1), rng.range(r.y, r.y + r.h - 1));
        let wall: Vec<(i32, i32)> =
            (0..long).map(|i| if across { (at.0 + i, at.1) } else { (at.0, at.1 + i) }).collect();
        let c = PILLAR_CLEARANCE;
        let clear = |t: &(i32, i32)| {
            (-c..=c).all(|dy| (-c..=c).all(|dx| r.contains((t.0 + dx, t.1 + dy))))
                && lay.map.index(*t).is_some_and(|i| !plain[i])
        };
        if !wall.iter().all(clear) {
            continue;
        }
        for (_, t) in wall.iter().enumerate().filter(|(i, _)| Some(*i as i32) != gap) {
            lay.rooms[room].remove(*t);
            lay.map.set(t.0, t.1, Tile::Wall);
        }
        placed += 1;
    }
}
