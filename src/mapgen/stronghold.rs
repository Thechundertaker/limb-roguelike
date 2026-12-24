//! Stronghold: a lived-in fort. Rectangular rooms, barracks with rows of
//! beds, and one armoury at a dead end (`game::garrison` puts its gear
//! there and arms who lives here).

use super::terrain::*;
use super::*;

/// Percent of the rooms that may be barracks that are. GUESS.
pub const BARRACKS_CHANCE: i32 = 60;
/// Steps from one bed to the next along a row, and between rows, and percent
/// of the places that hold one. GUESS.
const BED_STEP: usize = 2;
const BED_ROW_STEP: usize = 3;
const BED_CHANCE: i32 = 90;
/// Weapon racks in the armoury, or as many as fit. GUESS.
pub const RACKS: (i32, i32) = (2, 4);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, ROOM_SIDES, Outlines::Rect, true);
    // Special rooms need dead ends too.
    let mut ends = dead_ends(lay.rooms.len(), &lay.doors, &[lay.start_room, lay.stairs_room]);
    if ends.len() <= PLAIN_DEAD_ENDS {
        return None;
    }
    let armoury = ends.swap_remove(rng.index(ends.len()));
    lay.armoury = Some(armoury);
    let plain = plain_tiles(&lay);
    scatter(&mut lay, rng, armoury, &plain, RACKS, Tile::Rack);
    let mut beds = false;
    let kept = &ends[..PLAIN_DEAD_ENDS];
    for r in 0..lay.rooms.len() {
        let open = ![armoury, lay.stairs_room, lay.start_room].contains(&r) && !kept.contains(&r);
        if open && rng.percent(BARRACKS_CHANCE) {
            beds |= add_beds(&mut lay, rng, r, &plain);
        }
    }
    beds.then_some(lay)
}

/// Rows of beds, with a way round every one. True if any fit.
fn add_beds(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) -> bool {
    let r = lay.rooms[room];
    let across = r.w >= r.h;
    let (long, wide) = if across { (r.w, r.h) } else { (r.h, r.w) };
    let mut any = false;
    for v in (1..wide - 1).step_by(BED_ROW_STEP) {
        for u in (1..long - 1).step_by(BED_STEP) {
            if rng.percent(BED_CHANCE) {
                let at = if across { (r.x + u, r.y + v) } else { (r.x + v, r.y + u) };
                any |= add_solid(lay, room, plain, at, Tile::Bed);
            }
        }
    }
    any
}
