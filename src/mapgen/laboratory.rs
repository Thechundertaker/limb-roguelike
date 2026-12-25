//! Laboratory: rectangular rooms with rows of benches and broken glass.

use super::terrain::*;
use super::*;

/// Percent of the rooms with benches in them, how long a bench is, and
/// the steps between rows. GUESS.
pub const BENCH_ROOM_CHANCE: i32 = 80;
pub const BENCH_LENGTH: (i32, i32) = (2, 5);
const BENCH_ROW_STEP: usize = 3;
/// Percent of the rooms that may have terrain with glass on the floor, how
/// far a patch reaches, and percent of its tiles with some. GUESS.
const GLASS_CHANCE: i32 = 60;
const GLASS_REACH: (i32, i32) = (1, 2);
const GLASS_COVER: i32 = 50;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Rect, false);
    let plain = plain_tiles(&lay);
    let mut benches = false;
    // The stairs room gets none, so the guardian fight stays as tuned.
    for r in (0..lay.rooms.len()).filter(|r| *r != lay.stairs_room).collect::<Vec<_>>() {
        if rng.percent(BENCH_ROOM_CHANCE) {
            benches |= add_benches(&mut lay, rng, r, &plain);
        }
    }
    for r in terrain_rooms(&lay, rng) {
        if rng.percent(GLASS_CHANCE) {
            let room = lay.rooms[r];
            for t in on_floor(&lay, &room, &plain, blob(rng, &room, GLASS_REACH)) {
                if rng.percent(GLASS_COVER) {
                    lay.map.set(t.0, t.1, Tile::Glass);
                }
            }
        }
    }
    benches.then_some(lay)
}

/// Rows of benches along a room, with a way round each. True if any fit.
fn add_benches(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) -> bool {
    let r = lay.rooms[room];
    let across = r.w >= r.h;
    let (long, wide) = if across { (r.w, r.h) } else { (r.h, r.w) };
    let mut any = false;
    for v in (2..wide - 2).step_by(BENCH_ROW_STEP) {
        let mut u = rng.range(1, 2);
        while u < long - 1 {
            let n = rng.range(BENCH_LENGTH.0, BENCH_LENGTH.1).min(long - 1 - u);
            let bench: Vec<(i32, i32)> =
                (u..u + n).map(|u| if across { (r.x + u, r.y + v) } else { (r.x + v, r.y + u) }).collect();
            any |= add_solid_row(lay, room, plain, &bench, Tile::Bench);
            u += n + 1;
        }
    }
    any
}
