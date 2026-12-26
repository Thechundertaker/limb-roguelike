//! Charnel House: vaults with heaps of bones in them (`game::loose_limbs`).

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const SIDES: (i32, i32) = (8, 18);
/// Heaps of bones in a room. GUESS.
pub const HEAPS: (i32, i32) = (2, 6);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Mixed, false);
    let plain = plain_tiles(&lay);
    for r in terrain_rooms(&lay, rng) {
        scatter(&mut lay, rng, r, &plain, HEAPS, Tile::Heap);
    }
    Some(lay)
}
