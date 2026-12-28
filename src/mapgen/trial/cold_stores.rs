//! Cold Stores: halls with rows of shelves (`game::trial::cold_stores`).

use super::*;

/// Sides of a room, tiles of shelf in a row, and between two rows. GUESS.
const SIDES: (i32, i32) = (9, 17);
const SHELF: i32 = 3;
const AISLE: i32 = 3;
/// The fewest shelves on a floor, in tiles. GUESS.
const SHELVES_MIN: usize = 24;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = works(rng, SIDES);
    add_main_machine(&mut lay)?;
    let plain = terrain::plain_tiles(&lay);
    for room in (0..lay.rooms.len()).filter(|r| *r != lay.start_room).collect::<Vec<_>>() {
        let r = lay.rooms[room];
        for y in terrain::evenly_along(r.h, 2, AISLE) {
            for x in terrain::evenly_along(r.w, 3, SHELF + 2) {
                let row: Vec<(i32, i32)> = (x - 1..x - 1 + SHELF).map(|x| (r.x + x, r.y + y)).collect();
                terrain::add_solid_row(&mut lay, room, &plain, &row, Tile::Shelf);
            }
        }
    }
    (lay.map.tiles_of(Tile::Shelf).len() >= SHELVES_MIN).then_some(lay)
}
