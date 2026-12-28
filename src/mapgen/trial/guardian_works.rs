//! Guardian Works: workshops round one great hall, where the seal press
//! stands.

use super::*;

/// Sides of a room, benches in one, and the least of the hall's. GUESS.
const SIDES: (i32, i32) = (9, 18);
const BENCHES: (i32, i32) = (1, 4);
const HALL_MIN: i32 = 12;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = works(rng, SIDES);
    let hall = add_main_machine(&mut lay)?;
    let r = lay.rooms[hall];
    let plain = terrain::plain_tiles(&lay);
    for room in (0..lay.rooms.len()).filter(|r| *r != hall).collect::<Vec<_>>() {
        terrain::scatter(&mut lay, rng, room, &plain, BENCHES, Tile::Bench);
    }
    (r.w.min(r.h) >= HALL_MIN).then_some(lay)
}
