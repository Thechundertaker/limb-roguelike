//! Mulch Works: strips of floor that crush whoever is on them right across the
//! rooms, and filters through the rock that only small bodies fit.

use super::*;

/// Sides of a room, and how wide a strip is: a step gets anyone off it. GUESS.
const SIDES: (i32, i32) = (8, 16);
const STRIP: i32 = 2;
/// Percent of the rooms with a second strip. GUESS.
const SECOND_CHANCE: i32 = 40;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = works(rng, SIDES);
    add_main_machine(&mut lay)?;
    let filters = warren::add_ways_for_the_small(&mut lay, rng, Tile::Filter);
    let plain = terrain::plain_tiles(&lay);
    let laid = (0..lay.rooms.len()).filter(|r| add_strips(&mut lay, rng, *r, &plain)).count();
    clear_traps(&mut lay);
    (filters > 0 && laid * 2 >= lay.rooms.len()).then_some(lay)
}

/// Leave out the tiles that machinery keeps from being a step off a strip.
fn clear_traps(lay: &mut Layout) {
    for t in lay.map.tiles_of(Tile::Crusher) {
        let off = |d: &(i32, i32)| {
            let n = (t.0 + d.0, t.1 + d.1);
            lay.map.is_walkable(n.0, n.1) && lay.map.tile(n.0, n.1) != Tile::Crusher
        };
        if !crate::game::DIRECTIONS.iter().any(off) {
            lay.map.set(t.0, t.1, Tile::Floor);
        }
    }
}

/// A strip or two across the short way of a room. True if any fit.
fn add_strips(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) -> bool {
    let r = lay.rooms[room];
    let across = r.w < r.h;
    let long = if across { r.h } else { r.w };
    let mut any = false;
    let mut first: Option<i32> = None;
    for _ in 0..1 + i32::from(rng.percent(SECOND_CHANCE)) {
        let at = rng.range(1, long - 1 - STRIP);
        // Two that touch would be too wide to step off.
        if first.is_some_and(|f| (f - at).abs() <= STRIP) {
            continue;
        }
        first = Some(at);
        for lane in (at..at + STRIP).map(|at| stretch(lay, room, plain, across, at)).collect::<Vec<_>>() {
            for t in lane {
                lay.map.set(t.0, t.1, Tile::Crusher);
                any = true;
            }
        }
    }
    any
}
