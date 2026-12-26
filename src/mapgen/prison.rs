//! Prison: guardrooms, and blocks with a row of barred cells along the wall.
//! Two cells hold a prisoner (`game::prison`).

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const SIDES: (i32, i32) = (8, 20);
/// Percent of the rooms that may have cells that do; the rest are for the
/// guards. GUESS.
pub const BLOCK_CHANCE: i32 = 60;
/// A cell's floor, along the wall and away from it. GUESS.
pub const CELL_WIDTH: i32 = 3;
pub const CELL_DEPTH: i32 = 2;
/// A block at least this wide has cells along both walls. GUESS.
const TWO_ROWS_FROM: i32 = 11;
/// Prisoners on a floor, each in a room of its own (Chig).
pub const PRISONERS: usize = 2;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Rect, false);
    let plain = plain_tiles(&lay);
    let mut blocks: Vec<(usize, Vec<(i32, i32)>)> = Vec::new();
    for r in terrain_rooms(&lay, rng) {
        if r == lay.start_room || !rng.percent(BLOCK_CHANCE) {
            continue;
        }
        let cells = add_cells(&mut lay, r, &plain);
        if !cells.is_empty() {
            blocks.push((r, cells));
        }
    }
    lock_up(&mut lay, rng, blocks).then_some(lay)
}

/// Rows of cells along one or both long walls of a room, but for where they
/// would stand in a door's way. Gives the back of each.
fn add_cells(lay: &mut Layout, room: usize, plain: &[bool]) -> Vec<(i32, i32)> {
    let r = lay.rooms[room];
    let across = r.w >= r.h;
    let (long, wide) = if across { (r.w, r.h) } else { (r.h, r.w) };
    let mut backs = Vec::new();
    for far_wall in [false, true] {
        if far_wall && wide < TWO_ROWS_FROM {
            break;
        }
        for u in (0..=long - CELL_WIDTH).step_by(CELL_WIDTH as usize + 1) {
            // `along` the wall and `out` from it.
            let at = |along: i32, out: i32| {
                let v = if far_wall { wide - 1 - out } else { out };
                if across {
                    (r.x + along, r.y + v)
                } else {
                    (r.x + v, r.y + along)
                }
            };
            backs.extend(add_cell(lay, room, plain, u, at));
        }
    }
    backs
}

/// One cell at `u` along the wall: bars to both sides and in front, and a
/// door in the middle of those. Gives the middle of its back, or None if it
/// doesn't fit.
fn add_cell(
    lay: &mut Layout,
    room: usize,
    plain: &[bool],
    u: i32,
    at: impl Fn(i32, i32) -> (i32, i32),
) -> Option<(i32, i32)> {
    let door = u + CELL_WIDTH / 2;
    let whole = (u - 1..=u + CELL_WIDTH).flat_map(|along| (0..=CELL_DEPTH).map(move |out| (along, out)));
    let tiles: Vec<((i32, i32), (i32, i32))> = whole.map(|c| (c, at(c.0, c.1))).collect();
    // A side can be the room's own wall, or bars shared with the next cell.
    if tiles.iter().any(|(_, t)| lay.map.index(*t).is_none_or(|i| plain[i])) {
        return None;
    }
    for ((along, out), t) in tiles {
        let inside = (u..u + CELL_WIDTH).contains(&along);
        if lay.map.tile(t.0, t.1) != Tile::Floor || (inside && out < CELL_DEPTH) {
            continue;
        }
        if inside && along == door {
            lay.map.set(t.0, t.1, Tile::CellDoor);
        } else {
            lay.rooms[room].remove(t);
            lay.map.set(t.0, t.1, Tile::Bars);
        }
    }
    Some(at(door, 0))
}

/// Pick the cells that hold a prisoner, in rooms apart from each other, each
/// with a room next door where its guards can be. False if there are too few.
fn lock_up(lay: &mut Layout, rng: &mut Rng, mut blocks: Vec<(usize, Vec<(i32, i32)>)>) -> bool {
    let mut held: Vec<usize> = Vec::new();
    while held.len() < PRISONERS && !blocks.is_empty() {
        let (room, cells) = blocks.swap_remove(rng.index(blocks.len()));
        let next_door: Vec<usize> = lay
            .doors
            .iter()
            .filter(|d| d.a == room || d.b == room)
            .map(|d| if d.a == room { d.b } else { d.a })
            .collect();
        let guarded = next_door.iter().any(|r| *r != lay.start_room && *r != lay.stairs_room);
        if guarded && !next_door.iter().any(|r| held.contains(r)) {
            held.push(room);
            lay.prisoners.push(cells[rng.index(cells.len())]);
        }
    }
    held.len() == PRISONERS
}
