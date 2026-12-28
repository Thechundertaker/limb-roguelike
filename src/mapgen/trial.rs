//! The floors under the trial (`theme::TrialFloor`): fewer rooms than a floor
//! above has, all rectangles, and a main machine in one of them.

use super::*;
use crate::theme::TrialFloor;

mod cold_stores;
mod core;
mod gallery;
mod guardian_works;
mod megaforge;
mod mulch_works;
mod odds_room;
mod power_plant;
mod receiving;
mod set_shop;

/// Rooms a floor. GUESS.
const ROOMS: (usize, usize) = (7, 9);

pub(super) fn builder(floor: TrialFloor) -> fn(&mut Rng) -> Option<Layout> {
    match floor {
        TrialFloor::Receiving => receiving::build,
        TrialFloor::ColdStores => cold_stores::build,
        TrialFloor::Megaforge => megaforge::build,
        TrialFloor::MulchWorks => mulch_works::build,
        TrialFloor::SetShop => set_shop::build,
        TrialFloor::PowerPlant => power_plant::build,
        TrialFloor::GuardianWorks => guardian_works::build,
        TrialFloor::OddsRoom => odds_room::build,
        TrialFloor::Gallery => gallery::build,
        TrialFloor::Core => core::build,
    }
}

/// The rooms, before anything is in them.
fn works(rng: &mut Rng, sides: (i32, i32)) -> Layout {
    room_clusters_of(ROOMS, rng, sides, Outlines::Rect, false)
}

/// Put the main machine, with machinery on both sides of it, in the middle of
/// the room farthest from the arrival but for the one with the stairs. Gives the room, or
/// None if it doesn't fit.
fn add_main_machine(lay: &mut Layout) -> Option<usize> {
    let steps = walk_distances(&lay.map, lay.start);
    let far = |r: usize| lay.map.index(lay.rooms[r].center()).and_then(|i| steps[i]).unwrap_or(0);
    let room =
        (0..lay.rooms.len()).filter(|r| ![lay.start_room, lay.stairs_room].contains(r)).max_by_key(|r| far(*r))?;
    add_machine_in(lay, room).then_some(room)
}

/// A main machine in the middle of a room. True if it fits.
fn add_machine_in(lay: &mut Layout, room: usize) -> bool {
    let (x, y) = lay.rooms[room].center();
    let plain = terrain::plain_tiles(lay);
    let fits = terrain::add_solid_row(lay, room, &plain, &[(x - 1, y), (x, y), (x + 1, y)], Tile::Machine);
    if fits {
        lay.map.set(x, y, Tile::MainMachine);
    }
    fits
}

/// The longest stretch of plain floor along a row of a room, or with `across`
/// false along a column: `at` counts from its edge. Nothing lies on it that
/// `plain` keeps clear.
fn stretch(lay: &Layout, room: usize, plain: &[bool], across: bool, at: i32) -> Lane {
    let r = lay.rooms[room];
    let long = if across { r.w } else { r.h };
    let tile = |u: i32| if across { (r.x + u, r.y + at) } else { (r.x + at, r.y + u) };
    let free = |t: (i32, i32)| {
        r.contains(t) && lay.map.tile(t.0, t.1) == Tile::Floor && lay.map.index(t).is_some_and(|i| !plain[i])
    };
    let (mut best, mut run) = (Lane::new(), Lane::new());
    for t in (0..long).map(tile) {
        if free(t) {
            run.push(t);
        } else {
            run.clear();
        }
        if run.len() > best.len() {
            best.clone_from(&run);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Heading;

    #[test]
    fn every_floor_has_its_machine_in_a_room_of_its_own_and_hangs_together() {
        for floor in TrialFloor::ALL.into_iter().filter(|f| !f.is_core()) {
            for seed in 0..60 {
                let what = format!("{} {seed}", floor.name());
                let lay = generate(Theme::Trial(floor), &mut Rng::new(seed));
                let machines = lay.map.tiles_of(Tile::MainMachine);
                assert!(!machines.is_empty(), "{what}");
                let steps = walk_distances(&lay.map, lay.start);
                let reached = |t: (i32, i32)| lay.map.index(t).is_some_and(|i| steps[i].is_some());
                assert!(reached(lay.stairs), "{what}");
                for m in machines {
                    let near = |r: usize| lay.rooms[r].distance_to(m) <= 1;
                    assert!(!near(lay.start_room) && !near(lay.stairs_room), "{what}");
                    assert!([-1, 1].iter().any(|d| reached((m.0, m.1 + d))), "{what}");
                }
                for t in lay.rooms.iter().flat_map(Room::tiles) {
                    assert!(reached(t), "{what}: {t:?}");
                }
            }
        }
    }

    #[test]
    fn receiving_has_belts_and_the_mulch_works_crushers_and_filters() {
        for seed in 0..60 {
            let lay = generate(Theme::Trial(TrialFloor::Receiving), &mut Rng::new(seed));
            let belts: usize = Heading::ALL.iter().map(|h| lay.map.tiles_of(Tile::Belt(*h)).len()).sum();
            assert!(belts >= 20, "seed {seed}: {belts}");
            let lay = generate(Theme::Trial(TrialFloor::MulchWorks), &mut Rng::new(seed));
            assert!(lay.map.tiles_of(Tile::Crusher).len() >= 20, "seed {seed}");
            assert!(!lay.map.tiles_of(Tile::Filter).is_empty(), "seed {seed}");
        }
    }
}
