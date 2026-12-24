//! Crypts: small rooms with rows of tombs.

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const CRYPT_SIDES: (i32, i32) = (6, 12);
/// Percent of rooms with rows of tombs in them, and of the places
/// in a row that hold one. GUESS.
pub const TOMB_ROOM_CHANCE: i32 = 80;
pub const TOMB_CHANCE: i32 = 90;
/// Steps from one tomb to the next along a row, and between rows. GUESS.
const TOMB_STEP: usize = 2;
const TOMB_ROW_STEP: usize = 3;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, CRYPT_SIDES, Outlines::Mixed, false);
    let plain = plain_tiles(&lay);
    for r in 0..lay.rooms.len() {
        if rng.percent(TOMB_ROOM_CHANCE) {
            add_tombs(&mut lay, rng, r, &plain);
        }
    }
    Some(lay)
}

/// Rows of tombs, with a way round every one.
fn add_tombs(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) {
    let r = lay.rooms[room];
    let across = rng.percent(50);
    let (long, wide) = if across { (r.w, r.h) } else { (r.h, r.w) };
    for v in (2..wide - 2).step_by(TOMB_ROW_STEP) {
        for u in (2..long - 2).step_by(TOMB_STEP) {
            if rng.percent(TOMB_CHANCE) {
                let at = if across { (r.x + u, r.y + v) } else { (r.x + v, r.y + u) };
                add_solid(lay, room, plain, at, Tile::Tomb);
            }
        }
    }
}
