//! The Gallery: rooms with a wall of dark glass, benches before it, and
//! cameras in the other walls (`game::trial::gallery`).

use super::*;

/// Sides of a room, tiles between two rows of seats, and percent of the rooms
/// with a camera. GUESS.
const SIDES: (i32, i32) = (9, 18);
const ROWS_APART: i32 = 3;
const SEATS: i32 = 4;
const CAMERA_ROOMS: i32 = 75;
/// The fewest cameras on a floor. GUESS.
const CAMERAS_MIN: usize = 3;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = works(rng, SIDES);
    add_main_machine(&mut lay)?;
    let plain = terrain::plain_tiles(&lay);
    for room in 0..lay.rooms.len() {
        let r = lay.rooms[room];
        glaze(&mut lay, room);
        for y in terrain::evenly_along(r.h, 2, ROWS_APART) {
            for x in terrain::evenly_along(r.w, 3, SEATS + 2) {
                let row: Vec<(i32, i32)> = (x - 1..x - 1 + SEATS).map(|x| (r.x + x, r.y + y)).collect();
                terrain::add_solid_row(&mut lay, room, &plain, &row, Tile::Bench);
            }
        }
        if room != lay.start_room && rng.percent(CAMERA_ROOMS) {
            hang_camera(&mut lay, rng, room);
        }
    }
    (lay.map.tiles_of(Tile::Camera).len() >= CAMERAS_MIN).then_some(lay)
}

/// Dark glass for the upper wall of a room, where it is wall and nothing
/// lies right behind it.
fn glaze(lay: &mut Layout, room: usize) {
    let r = lay.rooms[room];
    let wall = |lay: &Layout, x: i32, y: i32| lay.map.tile(x, y) == Tile::Wall;
    for x in r.x + 1..r.x + r.w - 1 {
        if wall(lay, x, r.y - 1) && wall(lay, x, r.y - 2) {
            lay.map.set(x, r.y - 1, Tile::Window);
        }
    }
}

/// A camera in one of the other walls of a room.
fn hang_camera(lay: &mut Layout, rng: &mut Rng, room: usize) {
    let r = lay.rooms[room];
    let sides = (r.y + 1..r.y + r.h - 1).flat_map(|y| [(r.x - 1, y), (r.x + r.w, y)]);
    let below = (r.x + 1..r.x + r.w - 1).map(|x| (x, r.y + r.h));
    let walls: Vec<(i32, i32)> =
        sides.chain(below).filter(|t| t.0 > 0 && t.1 > 0 && lay.map.tile(t.0, t.1) == Tile::Wall).collect();
    if !walls.is_empty() {
        let at = walls[rng.index(walls.len())];
        lay.map.set(at.0, at.1, Tile::Camera);
    }
}
