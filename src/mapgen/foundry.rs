//! Foundry: Halls with channels and pits of embers.

use super::terrain::*;
use super::*;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Mixed, true);
    add_gaps(&mut lay, rng, Tile::Embers).then_some(lay)
}
