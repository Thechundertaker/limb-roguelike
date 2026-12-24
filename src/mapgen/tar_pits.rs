//! Tar Pits: wide valleys of rough outline, with the ribs of giants and
//! pools of tar.

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const SIDES: (i32, i32) = (14, 20);
/// Rib cages in a room, or as many as fit, how many ribs long each is, and
/// how far a rib in the middle of one stands from its spine. GUESS.
pub const CAGES: (i32, i32) = (1, 2);
const CAGE_RIBS: (i32, i32) = (3, 5);
const CAGE_WIDTH: (i32, i32) = (2, 3);
/// Percent of the rooms that may have terrain with tar in them, the pools in
/// such a room, how far one reaches from its middle, and its fewest tiles.
/// GUESS.
pub const TAR_CHANCE: i32 = 75;
pub const POOLS: (i32, i32) = (1, 3);
const TAR_REACH: (i32, i32) = (2, 4);
const TAR_AREA_MIN: usize = 9;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Rough, false);
    let plain = plain_tiles(&lay);
    for r in 0..lay.rooms.len() {
        for _ in 0..rng.range(CAGES.0, CAGES.1) {
            add_cage(&mut lay, rng, r, &plain);
        }
    }
    // Put down as chasms first, so that no pool, nor two together, is ever
    // the only way through.
    let mut tar = Vec::new();
    for r in terrain_rooms(&lay, rng) {
        if !rng.percent(TAR_CHANCE) {
            continue;
        }
        let want = rng.range(POOLS.0, POOLS.1);
        let mut placed = 0;
        for _ in 0..20 {
            if placed >= want {
                break;
            }
            let room = lay.rooms[r];
            let pool = on_floor(&lay, &room, &plain, blob(rng, &room, TAR_REACH));
            if pool.len() >= TAR_AREA_MIN && fill_gap(&mut lay, &pool, Tile::Chasm) {
                tar.extend(pool);
                placed += 1;
            }
        }
    }
    for t in &tar {
        lay.map.set(t.0, t.1, Tile::Tar);
    }
    (!tar.is_empty()).then_some(lay)
}

/// Two rows of ribs that curve apart and together again, with a way
/// between any two. Ribs that don't fit are missing.
fn add_cage(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) {
    let r = lay.rooms[room];
    let across = rng.percent(50);
    let ribs = rng.range(CAGE_RIBS.0, CAGE_RIBS.1);
    let wide = rng.range(CAGE_WIDTH.0, CAGE_WIDTH.1);
    let (long_side, wide_side) = if across { (r.w, r.h) } else { (r.h, r.w) };
    let long = 2 * (ribs - 1);
    let from = rng.range(1, (long_side - 2 - long).max(1));
    let spine = rng.range(wide + 1, (wide_side - 2 - wide).max(wide + 1));
    for i in 0..ribs {
        // 0 in the middle of the cage, 1 at both ends.
        let t = (2 * i - ribs + 1) as f32 / (ribs - 1) as f32;
        let out = ((wide as f32) * (1.0 - 0.6 * t * t)).round() as i32;
        for v in [spine - out, spine + out] {
            let u = from + 2 * i;
            add_solid(lay, room, plain, if across { (r.x + u, r.y + v) } else { (r.x + v, r.y + u) }, Tile::Bone);
        }
    }
}
