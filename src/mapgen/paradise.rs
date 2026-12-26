//! Paradise: gardens with trees in bloom, beds of flowers, and a pool in some
//! of the rooms (`game::paradise`).

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const SIDES: (i32, i32) = (10, 20);
/// Trees in a room. GUESS.
pub const TREES: (i32, i32) = (2, 6);
/// Beds of flowers in a room, and how far each reaches from its middle. GUESS.
pub const BEDS: (i32, i32) = (1, 3);
const BED_REACH: (i32, i32) = (1, 3);
/// Percent of the rooms with a pool. GUESS.
const POOL_SHARE: usize = 25;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Mixed, false);
    let plain = plain_tiles(&lay);
    let rooms = terrain_rooms(&lay, rng);
    let mut pools = (rooms.len() * POOL_SHARE).div_ceil(100);
    for r in rooms {
        if pools > 0 && add_gap(&mut lay, rng, r, &plain, Tile::Deep) {
            pools -= 1;
        }
        scatter(&mut lay, rng, r, &plain, TREES, Tile::Tree);
        for _ in 0..rng.range(BEDS.0, BEDS.1) {
            let room = lay.rooms[r];
            let bed = blob(rng, &room, BED_REACH);
            for t in on_floor(&lay, &room, &plain, bed) {
                lay.map.set(t.0, t.1, Tile::Flowers);
            }
        }
    }
    Some(lay)
}
