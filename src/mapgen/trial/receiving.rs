//! Receiving: long halls with belts along them.

use super::*;
use crate::map::Heading;

/// Sides of a room, belts in one, and the fewest tiles worth a belt. GUESS.
const SIDES: (i32, i32) = (9, 18);
const BELTS: (i32, i32) = (1, 2);
const BELT_MIN: usize = 5;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = works(rng, SIDES);
    add_main_machine(&mut lay)?;
    let plain = terrain::plain_tiles(&lay);
    let laid = (0..lay.rooms.len()).filter(|r| add_belts(&mut lay, rng, *r, &plain)).count();
    (laid * 2 >= lay.rooms.len()).then_some(lay)
}

/// Belts along a room, side by side ones running opposite ways. True if any fit.
fn add_belts(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) -> bool {
    let r = lay.rooms[room];
    let across = r.w >= r.h;
    let wide = if across { r.h } else { r.w };
    let mut back = rng.percent(50);
    let mut any = false;
    for _ in 0..rng.range(BELTS.0, BELTS.1) {
        let mut lane = stretch(lay, room, plain, across, rng.range(1, wide - 2));
        if lane.len() < BELT_MIN {
            continue;
        }
        let heading = match (across, back) {
            (true, false) => Heading::East,
            (true, true) => Heading::West,
            (false, false) => Heading::South,
            (false, true) => Heading::North,
        };
        for t in lane.drain(..) {
            lay.map.set(t.0, t.1, Tile::Belt(heading));
        }
        back = !back;
        any = true;
    }
    any
}
