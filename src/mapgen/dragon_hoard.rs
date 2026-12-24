//! Dragon Hoard: big caves with embers in about half of them, never in the
//! stairs room, where the dragon lies.

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const SIDES: (i32, i32) = (12, 20);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Rough, false);
    let plain = plain_tiles(&lay);
    for r in 0..lay.rooms.len() {
        add_lumps(&mut lay, rng, r, &plain);
    }
    add_gaps(&mut lay, rng, Tile::Embers).then_some(lay)
}
