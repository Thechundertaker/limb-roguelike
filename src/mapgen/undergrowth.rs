//! Undergrowth: rough rooms seen from down among the grass: stems, litter
//! nobody sees through (`Tile::Plants`) and dew pools. Its creatures start
//! in the litter (`Game::hiding_tiles`).

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS: from 8, as in Caves, since a rough outline
/// takes up to 4 tiles off.
pub const SIDES: (i32, i32) = (8, 20);
/// Grass stems in a room, or as many as fit. GUESS.
pub const STEMS: (i32, i32) = (6, 14);
/// Percent of the floor's rooms with litter in them, and how much of such a
/// room it covers (percent, least and most). GUESS.
pub const LITTER_ROOM_SHARE: usize = 80;
pub const LITTER_COVER: (i32, i32) = (30, 50);
/// Percent of the rooms that may have terrain with a dew pool, how far one
/// reaches from its middle, and its fewest tiles. GUESS.
pub const DEW_CHANCE: i32 = 35;
const DEW_REACH: (i32, i32) = (1, 2);
const DEW_AREA_MIN: usize = 3;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Rough, false);
    let plain = plain_tiles(&lay);
    let rooms = terrain_rooms(&lay, rng);
    for r in 0..lay.rooms.len() {
        scatter(&mut lay, rng, r, &plain, STEMS, Tile::Stem);
    }
    for &r in &rooms {
        if rng.percent(DEW_CHANCE) {
            let room = lay.rooms[r];
            let pool = on_floor(&lay, &room, &plain, blob(rng, &room, DEW_REACH));
            if pool.len() >= DEW_AREA_MIN {
                for t in pool {
                    lay.map.set(t.0, t.1, Tile::Shallow);
                }
            }
        }
    }
    add_plants(&mut lay, rng, &rooms, &plain, LITTER_ROOM_SHARE, LITTER_COVER).then_some(lay)
}
