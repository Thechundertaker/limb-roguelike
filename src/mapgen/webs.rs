//! Webs: rooms with a grid of pillars and webs strung from one to the next
//! (`game::webs`). There is always a way round every web.

use super::terrain::*;
use super::*;

/// Sides of a room's box: not so small that no two pillars fit. GUESS.
pub const SIDES: (i32, i32) = (9, 20);
/// Steps from one pillar to the next, both ways, and the floor kept between
/// them and the walls. GUESS.
const PILLAR_STEP: i32 = 4;
const PILLAR_MARGIN: i32 = 2;
/// Percent chance of a web between two pillars side by side, where it would
/// close no way off. GUESS.
pub const WEB_CHANCE: i32 = 50;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Mixed, false);
    let plain = plain_tiles(&lay);
    let mut pillars: Vec<Vec<(i32, i32)>> = Vec::new();
    for r in 0..lay.rooms.len() {
        pillars.push(add_grid(&mut lay, r, &plain));
    }
    let mut webs = 0;
    for r in terrain_rooms(&lay, rng) {
        webs += string_webs(&mut lay, rng, r, &plain, &pillars[r]);
    }
    (webs > 0).then_some(lay)
}

/// Pillars all over a room, evenly spaced, but for those that would stand in
/// someone's way (`add_solid`). Gives those that fit.
fn add_grid(lay: &mut Layout, room: usize, plain: &[bool]) -> Vec<(i32, i32)> {
    let r = lay.rooms[room];
    let mut placed = Vec::new();
    for y in evenly_along(r.h, PILLAR_MARGIN, PILLAR_STEP) {
        for x in evenly_along(r.w, PILLAR_MARGIN, PILLAR_STEP) {
            let at = (r.x + x, r.y + y);
            if add_solid(lay, room, plain, at, Tile::Wall) {
                placed.push(at);
            }
        }
    }
    placed
}

/// Webs from pillars to those next to them, right and down. How many it
/// strung.
fn string_webs(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool], pillars: &[(i32, i32)]) -> usize {
    let r = lay.rooms[room];
    let mut strung = 0;
    for from in pillars {
        for (dx, dy) in [(1, 0), (0, 1)] {
            let to = (from.0 + dx * PILLAR_STEP, from.1 + dy * PILLAR_STEP);
            if !pillars.contains(&to) || !rng.percent(WEB_CHANCE) {
                continue;
            }
            let between: Vec<(i32, i32)> = (1..PILLAR_STEP).map(|n| (from.0 + dx * n, from.1 + dy * n)).collect();
            let cells = on_floor(lay, &r, plain, between);
            // A web with a hole in it would hold nobody up.
            if cells.len() == PILLAR_STEP as usize - 1 && fill_gap(lay, &cells, Tile::Web) {
                strung += 1;
            }
        }
    }
    strung
}
