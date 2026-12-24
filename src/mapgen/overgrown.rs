//! Overgrown: Halls with thick patches of tall plants.

use super::terrain::*;
use super::*;

/// Percent of a floor's rooms that have patches of tall plants, and how
/// much of such a room they cover (percent, least and most). GUESS.
pub const PLANT_ROOM_SHARE: usize = 67;
pub const PLANT_COVER: (i32, i32) = (25, 45);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Mixed, true);
    let plain = plain_tiles(&lay);
    let rooms = terrain_rooms(&lay, rng);
    add_plants(&mut lay, rng, &rooms, &plain, PLANT_ROOM_SHARE, PLANT_COVER).then_some(lay)
}
