//! Wilds: big open rooms with a few trees.

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const WILDS_SIDES: (i32, i32) = (12, 20);
/// Trees in a room. GUESS.
pub const TREES: (i32, i32) = (3, 8);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, WILDS_SIDES, Outlines::Mixed, false);
    let plain = plain_tiles(&lay);
    for r in 0..lay.rooms.len() {
        scatter(&mut lay, rng, r, &plain, TREES, Tile::Tree);
    }
    Some(lay)
}
