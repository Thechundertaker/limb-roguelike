//! Flooded: Halls with pools, shallow at the edge and deep in the middle.

use super::terrain::*;
use super::*;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Mixed, true);
    add_gaps(&mut lay, rng, Tile::Deep).then_some(lay)
}
