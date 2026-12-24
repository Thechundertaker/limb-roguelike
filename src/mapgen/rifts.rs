//! Rifts: Halls with chasms across the rooms.

use super::terrain::*;
use super::*;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Mixed, true);
    add_gaps(&mut lay, rng, Tile::Chasm).then_some(lay)
}
