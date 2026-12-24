//! Hunting Grounds: wide rooms with patches of tall plants. Its creatures
//! roam in packs (`game::hunting_packs`).

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const SIDES: (i32, i32) = (12, 20);
/// Percent of the floor's rooms with patches of tall plants, and how much of
/// such a room they cover (percent, least and most). GUESS: as Overgrown,
/// a little thinner, so that you can see a pack come.
pub const PLANT_ROOM_SHARE: usize = 67;
pub const PLANT_COVER: (i32, i32) = (15, 35);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Mixed, true);
    let plain = plain_tiles(&lay);
    let rooms = terrain_rooms(&lay, rng);
    add_plants(&mut lay, rng, &rooms, &plain, PLANT_ROOM_SHARE, PLANT_COVER).then_some(lay)
}
