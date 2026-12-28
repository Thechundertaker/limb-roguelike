//! The Megaforge: wide halls with channels of molten metal, and the mouths of
//! the line that gear drops out of (`game::trial::megaforge`).

use super::*;

/// Sides of a room, mouths of the line, and percent of the rooms with a
/// channel. GUESS.
const SIDES: (i32, i32) = (11, 19);
const MOUTHS: usize = 4;
const CHANNELS: usize = 80;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = works(rng, SIDES);
    add_main_machine(&mut lay)?;
    let plain = terrain::plain_tiles(&lay);
    let mut rooms: Vec<usize> = (0..lay.rooms.len()).filter(|r| *r != lay.start_room).collect();
    for i in (1..rooms.len()).rev() {
        rooms.swap(i, rng.index(i + 1));
    }
    for r in rooms.into_iter().take(MOUTHS) {
        terrain::scatter(&mut lay, rng, r, &plain, (1, 1), Tile::Chute);
    }
    let mouths = lay.map.tiles_of(Tile::Chute).len();
    (mouths == MOUTHS && terrain::add_gaps_in(&mut lay, rng, Tile::Embers, CHANNELS)).then_some(lay)
}
