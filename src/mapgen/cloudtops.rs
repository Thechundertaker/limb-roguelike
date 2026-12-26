//! Cloudtops: wide halls open to the sky, with clouds in them that drift
//! (`game::clouds`).

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const SIDES: (i32, i32) = (13, 20);
/// How much of a room its clouds cover at first (percent, least and most).
/// GUESS.
pub const CLOUD_COVER: (i32, i32) = (20, 32);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Mixed, false);
    let plain = plain_tiles(&lay);
    let mut cloudy = 0;
    for r in terrain_rooms(&lay, rng) {
        cloudy += patch_room(&mut lay, rng, r, &plain, CLOUD_COVER, Tile::Cloud) as usize;
    }
    (cloudy > 0).then_some(lay)
}
