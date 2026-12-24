//! Workshop: rectangular rooms with straight rows of pillars.

use super::terrain::*;
use super::*;

/// Steps from one pillar to the next along a row, and between rows. GUESS.
const PILLAR_STEP: i32 = 3;
const PILLAR_ROW_STEP: i32 = 4;
/// Floor kept between a row and the walls. GUESS.
const PILLAR_MARGIN: i32 = 2;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Rect, false);
    let plain = plain_tiles(&lay);
    for r in 0..lay.rooms.len() {
        add_rows(&mut lay, rng, r, &plain);
    }
    Some(lay)
}

/// Rows of single pillars along the room or across it, in its middle, but
/// for those that would stand in someone's way (`add_solid`).
fn add_rows(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) {
    let r = lay.rooms[room];
    let across = rng.percent(50);
    let (long, wide) = if across { (r.w, r.h) } else { (r.h, r.w) };
    // The first of as many as fit at this step, with even margins.
    let line = |side: i32, step: i32| {
        let span = side - 1 - 2 * PILLAR_MARGIN;
        (PILLAR_MARGIN + span.max(0) % step / 2..side - PILLAR_MARGIN).step_by(step as usize)
    };
    for v in line(wide, PILLAR_ROW_STEP) {
        for u in line(long, PILLAR_STEP) {
            let at = if across { (r.x + u, r.y + v) } else { (r.x + v, r.y + u) };
            add_solid(lay, room, plain, at, Tile::Wall);
        }
    }
}
