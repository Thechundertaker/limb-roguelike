//! The Power Plant: rows of tall coils, and three generators far apart
//! (`game::trial::power_plant`).

use super::*;

/// Sides of a room, generators, and the steps from one coil to the next. GUESS.
const SIDES: (i32, i32) = (11, 18);
const GENERATORS: usize = 3;
const COILS_APART: i32 = 5;
/// The fewest coils on a floor. GUESS.
const COILS_MIN: usize = 12;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = works(rng, SIDES);
    let mut rooms = vec![add_main_machine(&mut lay)?];
    while rooms.len() < GENERATORS {
        let room = farthest_from(&lay, &rooms)?;
        if !add_machine_in(&mut lay, room) {
            return None;
        }
        rooms.push(room);
    }
    let plain = terrain::plain_tiles(&lay);
    for room in 0..lay.rooms.len() {
        let r = lay.rooms[room];
        for y in terrain::evenly_along(r.h, 2, COILS_APART) {
            for x in terrain::evenly_along(r.w, 2, COILS_APART) {
                terrain::add_solid(&mut lay, room, &plain, (r.x + x, r.y + y), Tile::PowerCoil);
            }
        }
    }
    (lay.map.tiles_of(Tile::PowerCoil).len() >= COILS_MIN).then_some(lay)
}

/// The room farthest from the nearest of these, but for the arrival's and the
/// one with the stairs.
fn farthest_from(lay: &Layout, rooms: &[usize]) -> Option<usize> {
    let from: Vec<Vec<Option<i32>>> = rooms.iter().map(|r| walk_distances(&lay.map, beside_middle(lay, *r))).collect();
    let far = |r: usize| {
        let at = lay.map.index(beside_middle(lay, r));
        from.iter().map(|steps| at.and_then(|i| steps[i]).unwrap_or(0)).min()
    };
    let taken = |r: &usize| rooms.contains(r) || [lay.start_room, lay.stairs_room].contains(r);
    (0..lay.rooms.len()).filter(|r| !taken(r)).max_by_key(|r| far(*r))
}

/// The room's walkable tile nearest its middle, where a generator may stand.
fn beside_middle(lay: &Layout, room: usize) -> (i32, i32) {
    let c = lay.rooms[room].center();
    let open = lay.rooms[room].tiles().into_iter().filter(|t| lay.map.is_walkable(t.0, t.1));
    open.min_by_key(|t| crate::map::distance(*t, c)).unwrap_or(c)
}
