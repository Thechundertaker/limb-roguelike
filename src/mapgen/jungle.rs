//! Jungle: tall plants over most of every room, and trees as thick as houses.
//! Big bodies cut trails through them (`game::jungle`).

use super::terrain::*;
use super::*;

/// Sides of a room's box: not so small that the plain floor at its doors is
/// most of it. GUESS.
pub const SIDES: (i32, i32) = (9, 20);
/// How much of a room the plants cover (percent, least and most): about
/// three quarters (Chig), less in rooms with many doors.
pub const PLANT_COVER: (i32, i32) = (50, 80);
/// What a room's clearings leave covered, where its doors allow (percent,
/// least and most). GUESS.
const LEFT_COVERED: (i32, i32) = (72, 80);
/// How far a clearing reaches from its middle. GUESS.
const CLEARING_REACH: (i32, i32) = (1, 2);
/// Giant trees in a room, two tiles across. GUESS.
pub const TREES: (i32, i32) = (1, 4);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Mixed, false);
    let plain = plain_tiles(&lay);
    for r in terrain_rooms(&lay, rng) {
        add_giant_trees(&mut lay, rng, r, &plain);
        if !overgrow(&mut lay, rng, r, &plain) {
            return None;
        }
    }
    Some(lay)
}

/// Trees of two by two tiles, with a way round each.
fn add_giant_trees(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) {
    let r = lay.rooms[room];
    let want = rng.range(TREES.0, TREES.1);
    let mut placed = 0;
    for _ in 0..60 {
        if placed >= want {
            break;
        }
        let (x, y) = (rng.range(r.x + 1, r.x + r.w - 3), rng.range(r.y + 1, r.y + r.h - 3));
        let trunk = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)];
        placed += add_solid_row(lay, room, plain, &trunk, Tile::Tree) as i32;
    }
}

/// Plants on all of a room that may have them, but for a few clearings. False
/// if its doors leave too little room for them.
fn overgrow(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) -> bool {
    let r = lay.rooms[room];
    let share = |percent: i32| (r.area() * percent / 100) as usize;
    let mut grown = on_floor(lay, &r, plain, r.tiles());
    let want = share(rng.range(LEFT_COVERED.0, LEFT_COVERED.1));
    for _ in 0..60 {
        if grown.len() <= want {
            break;
        }
        let clearing = blob(rng, &r, CLEARING_REACH);
        let left: Vec<(i32, i32)> = grown.iter().copied().filter(|t| !clearing.contains(t)).collect();
        // Not a clearing too many.
        if left.len() >= share(LEFT_COVERED.0) {
            grown = left;
        }
    }
    if grown.len() < share(PLANT_COVER.0) || grown.len() > share(PLANT_COVER.1) {
        return false;
    }
    for t in grown {
        lay.map.set(t.0, t.1, Tile::Plants);
    }
    true
}
