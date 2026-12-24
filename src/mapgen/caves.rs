//! Caves: rooms of rough outline with lumps of rock in the larger ones.

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const CAVE_SIDES: (i32, i32) = (8, 20);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, CAVE_SIDES, Outlines::Rough, false);
    let plain = plain_tiles(&lay);
    for r in 0..lay.rooms.len() {
        add_lumps(&mut lay, rng, r, &plain);
    }
    Some(lay)
}
