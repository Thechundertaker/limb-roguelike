//! Aerie: Rifts with a chasm in nearly every room, and ledges round them.

use super::terrain::*;
use super::*;

/// Percent of the rooms that may have a chasm that get one. GUESS.
pub const CHASM_SHARE: usize = 90;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Mixed, true);
    add_gaps_in(&mut lay, rng, Tile::Chasm, CHASM_SHARE).then_some(lay)
}
