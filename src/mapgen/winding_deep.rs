//! Winding Deep: one chain of long curving halls, each with a door to the
//! next only, near its far end, so that you walk the length of every one.
//! You arrive in the first and the stairs are in the last (Chig: no
//! shortcuts). A few side rooms hang off the chain as dead ends. Pools as
//! in Flooded.

use super::terrain::*;
use super::*;

/// Halls in the chain. GUESS: with the side rooms a floor has 15 to 20
/// rooms, so no more creatures than other floors can have.
pub const HALLS: (i32, i32) = (12, 16);
/// How wide and how long a hall is, and how far it swings to one side. GUESS.
pub const HALL_WIDTH: (i32, i32) = (6, 9);
pub const HALL_LENGTH: (i32, i32) = (14, 20);
pub const HALL_SWING: (i32, i32) = (2, 5);
/// A door between two halls is within this many tiles of an end of both.
/// GUESS.
pub const NEAR_END: i32 = 6;
/// Side rooms, and the sides of their boxes. GUESS.
pub const SIDE_ROOMS: (i32, i32) = (3, 4);
pub const SIDE_ROOM_SIDES: (i32, i32) = (7, 12);
/// Places tried for the next hall before the chain backs out of a corner,
/// and how often it may do that before the floor starts over.
const HALL_TRIES: usize = 150;
const BACK_OUTS: usize = 30;

/// A hall of the chain on the canvas.
#[derive(Clone)]
struct Hall {
    room: Room,
    shape: Shape,
    across: bool,
    /// Whether the way on is at its east or south end, not west or north.
    onward: bool,
    /// The rock to dig the door from the hall before it through.
    door: Vec<Lane>,
}

impl Hall {
    /// Whether a tile beside it is near its east or south end (`far`), or
    /// near the other one.
    fn near_end(&self, t: (i32, i32), far: bool) -> bool {
        let r = &self.room;
        let (at, from, long) = if self.across { (t.0, r.x, r.w) } else { (t.1, r.y, r.h) };
        if far {
            at >= from + long - NEAR_END
        } else {
            at < from + NEAR_END
        }
    }
}

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let halls = chain(rng)?;
    let mut rooms: Vec<Room> = halls.iter().map(|h| h.room).collect();
    let mut shapes: Vec<Shape> = halls.iter().map(|h| h.shape).collect();
    let last = halls.len() - 1;
    let mut runs: Vec<(usize, usize, Vec<Lane>)> = (1..=last).map(|i| (i - 1, i, halls[i].door.clone())).collect();
    // Side rooms: not off the first hall or the last, and one a hall.
    let want = halls.len() + rng.range(SIDE_ROOMS.0, SIDE_ROOMS.1) as usize;
    for _ in 0..3000 {
        if rooms.len() >= want {
            break;
        }
        let hall = rng.range(1, last as i32 - 1) as usize;
        let (w, h) = (rng.range(SIDE_ROOM_SIDES.0, SIDE_ROOM_SIDES.1), rng.range(SIDE_ROOM_SIDES.0, SIDE_ROOM_SIDES.1));
        let shape = if rng.percent(50) { Shape::Circle } else { Shape::Rect };
        let Some((x, y)) = beside(rng, &rooms[hall], w, h) else { continue };
        let room = shaped_room(shape, x, y, w, h);
        let run = facing(&rooms[hall], &room);
        let taken = runs.iter().any(|(a, b, _)| *a == hall && *b > last);
        if taken || run.len() < FACING_MIN || !rooms.iter().all(|o| apart(&room, o)) {
            continue;
        }
        runs.push((hall, rooms.len(), run));
        rooms.push(room);
        shapes.push(shape);
    }
    if rooms.len() < halls.len() + SIDE_ROOMS.0 as usize {
        return None;
    }
    let was = rooms[0];
    let mut map = dig_rooms(&mut rooms);
    let (dx, dy) = (rooms[0].x - was.x, rooms[0].y - was.y);
    let mut doors: Vec<Door> = Vec::new();
    for (a, b, run) in runs {
        let run: Vec<Lane> = run.into_iter().map(|l| l.into_iter().map(|t| (t.0 + dx, t.1 + dy)).collect()).collect();
        let door = dig_door(&mut map, rng, &run, (a, b), &doors)?;
        doors.push(door);
    }
    let (start, stairs) = (rooms[0].center(), rooms[last].center());
    map.set(stairs.0, stairs.1, Tile::Stairs);
    let mut lay = Layout {
        map,
        rooms,
        shapes,
        doors,
        shut: Vec::new(),
        start,
        start_room: 0,
        stairs,
        stairs_room: last,
        armoury: None,
        prisoners: Vec::new(),
    };
    add_gaps(&mut lay, rng, Tile::Deep).then_some(lay)
}

/// The halls in order. None if the chain got stuck too often.
fn chain(rng: &mut Rng) -> Option<Vec<Hall>> {
    let want = rng.range(HALLS.0, HALLS.1) as usize;
    let first = |rng: &mut Rng| {
        let (shape, across, w, h) = roll_hall(rng);
        // Anywhere: the floor is cropped, and a chain has no middle.
        let (x, y) = (rng.range(1, CANVAS - 1 - w), rng.range(1, CANVAS - 1 - h));
        Hall { room: shaped_room(shape, x, y, w, h), shape, across, onward: rng.percent(50), door: Vec::new() }
    };
    let mut halls = vec![first(rng)];
    let mut backed = 0;
    while halls.len() < want {
        if let Some(hall) = (0..HALL_TRIES).find_map(|_| next_hall(rng, &halls)) {
            halls.push(hall);
            continue;
        }
        backed += 1;
        if backed > BACK_OUTS {
            return None;
        }
        halls.truncate(halls.len().saturating_sub(3).max(1));
    }
    Some(halls)
}

/// A hall's outline, whether it runs west to east, and the sides of its box.
fn roll_hall(rng: &mut Rng) -> (Shape, bool, i32, i32) {
    let across = rng.percent(50);
    let width = rng.range(HALL_WIDTH.0, HALL_WIDTH.1);
    let long = rng.range(HALL_LENGTH.0, HALL_LENGTH.1);
    let wide = width + rng.range(HALL_SWING.0, HALL_SWING.1);
    let shape = Shape::Bend { across, width, flip: rng.percent(50) };
    let (w, h) = if across { (long, wide) } else { (wide, long) };
    (shape, across, w, h)
}

/// One try at a hall that goes on from the last: against it, clear of all
/// the others, with room for a door at the end of both.
fn next_hall(rng: &mut Rng, halls: &[Hall]) -> Option<Hall> {
    let last = halls.last()?;
    let (shape, across, w, h) = roll_hall(rng);
    let (x, y) = beside(rng, &last.room, w, h)?;
    let room = shaped_room(shape, x, y, w, h);
    if !halls.iter().all(|o| apart(&room, &o.room)) {
        return None;
    }
    let onward = rng.percent(50);
    let mut hall = Hall { room, shape, across, onward, door: Vec::new() };
    // In from the end that isn't the way on.
    let mut run = facing(&last.room, &room);
    run.retain(|lane| lane.iter().all(|t| last.near_end(*t, last.onward) && hall.near_end(*t, !onward)));
    if run.len() < FACING_MIN {
        return None;
    }
    hall.door = run;
    Some(hall)
}
