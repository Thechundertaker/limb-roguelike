//! Battlefield: one huge open field. Underneath it is laid out in rooms,
//! since encounters, loot and refill go by room: a grid of them, with the
//! walls between neighbours opened from end to end. Heaps of the fallen and
//! earthworks (lumps of `Tile::Wall`) break the view. The stairs room and
//! two dead ends at the field's edge keep their walls.

use super::terrain::*;
use super::*;

/// Rooms side by side and one below the other: 12 to 20 in all, less the
/// corners left out. GUESS.
pub const COLUMNS: i32 = 4;
pub const ROWS: (i32, i32) = (3, 5);
/// How wide a column is and how high a row. GUESS.
pub const COLUMN_WIDTH: (i32, i32) = (13, 20);
pub const ROW_HEIGHT: (i32, i32) = (10, 16);
/// The most corners of the grid left out, where the floor keeps
/// `ROOMS_MIN` rooms. GUESS.
const CORNERS_OUT: i32 = 2;
/// Percent of the places where four walls met that are opened too; an
/// earthwork stands on the rest. GUESS.
const CROSSING_OPEN: i32 = 60;
/// Heaps of the fallen in a room. GUESS.
pub const HEAPS: (i32, i32) = (3, 7);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let rows = rng.range(ROWS.0, ROWS.1);
    let mut spans = |n: i32, side: (i32, i32)| {
        let mut at = 1;
        let mut next = || {
            let long = rng.range(side.0, side.1);
            at += long + WALL;
            (at - long - WALL, long)
        };
        (0..n).map(|_| next()).collect::<Vec<(i32, i32)>>()
    };
    let (columns, lines) = (spans(COLUMNS, COLUMN_WIDTH), spans(rows, ROW_HEIGHT));
    let mut cells: Vec<(i32, i32)> = (0..rows).flat_map(|r| (0..COLUMNS).map(move |c| (c, r))).collect();
    let mut corners = vec![(0, 0), (COLUMNS - 1, 0), (0, rows - 1), (COLUMNS - 1, rows - 1)];
    for _ in 0..rng.range(0, CORNERS_OUT) {
        let corner = corners.swap_remove(rng.index(corners.len()));
        if cells.len() > ROOMS_MIN {
            cells.retain(|c| *c != corner);
        }
    }
    let mut rooms: Vec<Room> = cells
        .iter()
        .map(|(c, r)| (columns[*c as usize], lines[*r as usize]))
        .map(|((x, w), (y, h))| Room::rect(x, y, w, h))
        .collect();
    let mut map = dig_rooms(&mut rooms);

    // You arrive somewhere on the edge, the stairs are as far off as the
    // edge goes, and the dead ends lie on it too.
    let beside = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs() + (a.1 - b.1).abs() == 1;
    let edge: Vec<usize> =
        (0..cells.len()).filter(|i| cells.iter().filter(|c| beside(cells[*i], **c)).count() < 4).collect();
    let start_room = edge[rng.index(edge.len())];
    let far = |i: usize| (cells[i].0 - cells[start_room].0).abs() + (cells[i].1 - cells[start_room].1).abs();
    let stairs_room = edge.iter().copied().max_by_key(|i| far(*i))?;
    let mut walled = vec![stairs_room];
    let mut left: Vec<usize> = edge.into_iter().filter(|i| ![start_room, stairs_room].contains(i)).collect();
    while walled.len() <= PLAIN_DEAD_ENDS && !left.is_empty() {
        walled.push(left.swap_remove(rng.index(left.len())));
    }

    let mut doors: Vec<Door> = Vec::new();
    for a in 0..cells.len() {
        for b in (a + 1..cells.len()).filter(|b| beside(cells[a], cells[*b])) {
            if walled.contains(&a) || walled.contains(&b) {
                continue;
            }
            let run = facing(&rooms[a], &rooms[b]);
            doors.push(Door { a, b, width: run.len(), tiles: run.into_iter().flatten().collect() });
        }
    }
    // Where four open rooms meet, most of the corner between them goes too.
    for a in 0..cells.len() {
        let (c, r) = cells[a];
        let four = [(c, r), (c + 1, r), (c, r + 1), (c + 1, r + 1)]
            .map(|at| cells.iter().position(|o| *o == at).filter(|i| !walled.contains(i)));
        if four.iter().all(Option::is_some) && rng.percent(CROSSING_OPEN) {
            let (x, y) = (rooms[a].x + rooms[a].w, rooms[a].y + rooms[a].h);
            let door = doors.iter_mut().find(|d| (Some(d.a), Some(d.b)) == (four[0], four[1]))?;
            door.tiles.extend((0..WALL).flat_map(|j| (0..WALL).map(move |i| (x + i, y + j))));
        }
    }
    for t in doors.iter().flat_map(|d| &d.tiles) {
        map.set(t.0, t.1, Tile::Floor);
    }
    for room in &walled {
        let mut ways: Vec<usize> =
            (0..cells.len()).filter(|i| !walled.contains(i) && beside(cells[*room], cells[*i])).collect();
        if ways.is_empty() {
            return None;
        }
        let to = ways.swap_remove(rng.index(ways.len()));
        doors.push(dig_door(&mut map, rng, &facing(&rooms[*room], &rooms[to]), (to.min(*room), to.max(*room)), &[])?);
    }

    let (start, stairs) = (rooms[start_room].center(), rooms[stairs_room].center());
    map.set(stairs.0, stairs.1, Tile::Stairs);
    let shapes = vec![Shape::Rect; rooms.len()];
    let mut lay = Layout {
        map,
        rooms,
        shapes,
        doors,
        shut: Vec::new(),
        prisoners: Vec::new(),
        start,
        start_room,
        stairs,
        stairs_room,
        armoury: None,
    };
    // The walled rooms can cut the field in two.
    if !walkable_whole(&lay) {
        return None;
    }
    let plain = plain_tiles(&lay);
    for r in 0..lay.rooms.len() {
        add_lumps(&mut lay, rng, r, &plain);
        scatter(&mut lay, rng, r, &plain, HEAPS, Tile::Heap);
    }
    Some(lay)
}
