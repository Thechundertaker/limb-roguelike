//! Coils: round rooms with walls of scales, side by side like scales
//! themselves, so that most have several neighbours. Some of the ways between
//! them are shut, to open once the coils shift (`game::coils`).

use super::*;

/// Rooms on a floor, and how many of them lie side by side. GUESS.
const ROOMS: (i32, i32) = (14, 18);
const ROW: i32 = 5;
/// How wide a room is, and how high a row of them. GUESS.
pub const WIDTH: (i32, i32) = (10, 17);
pub const HEIGHT: (i32, i32) = (8, 13);
/// The most a row starts further in than the leftmost. GUESS.
const SHIFTED: i32 = 8;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let rooms = place_rooms(rng);
    let shapes = vec![Shape::Circle; rooms.len()];
    let mut lay = join_rooms(rng, rooms, shapes, (DOOR_MIN, DOOR_MAX), true)?;
    // Each way must be able to close without a tile of another.
    if lay.doors.iter().enumerate().any(|(i, d)| lay.doors[..i].iter().any(|o| touch(d, o))) {
        return None;
    }
    lay.shut = shut_ways(&mut lay, rng);
    lay.map.rewall(Tile::Coil);
    let ends = dead_ends(lay.rooms.len(), &lay.doors, &[lay.start_room, lay.stairs_room]);
    (!lay.shut.is_empty() && ends.len() >= terrain::PLAIN_DEAD_ENDS).then_some(lay)
}

fn touch(a: &Door, b: &Door) -> bool {
    a.tiles.iter().any(|t| b.tiles.iter().any(|o| crate::map::distance(*t, *o) <= 1))
}

/// Rows of round rooms, the rooms of each row wherever their widths put them:
/// most lie against two of the row above and two of the row below.
fn place_rooms(rng: &mut Rng) -> Vec<Room> {
    let count = rng.range(ROOMS.0, ROOMS.1);
    let (mut rooms, mut y) = (Vec::new(), 1);
    while rooms.len() < count as usize {
        let h = rng.range(HEIGHT.0, HEIGHT.1);
        let mut x = 1 + rng.range(0, SHIFTED);
        for _ in 0..ROW.min(count - rooms.len() as i32) {
            let w = rng.range(WIDTH.0, WIDTH.1);
            rooms.push(shaped_room(Shape::Circle, x, y, w, h));
            x += w + WALL;
        }
        y += h + WALL;
    }
    rooms
}

/// A way for every two neighbours without a door, clear of all the others.
/// The rock is still in them.
fn shut_ways(lay: &mut Layout, rng: &mut Rng) -> Vec<Door> {
    let mut all = lay.doors.clone();
    let open = all.len();
    for a in 0..lay.rooms.len() {
        for b in a + 1..lay.rooms.len() {
            let run = facing(&lay.rooms[a], &lay.rooms[b]);
            if run.len() < FACING_MIN || all.iter().any(|d| (d.a, d.b) == (a, b)) {
                continue;
            }
            if let Some(way) = dig_door(&mut lay.map, rng, &run, (a, b), &all) {
                for t in &way.tiles {
                    lay.map.set(t.0, t.1, Tile::Wall);
                }
                all.push(way);
            }
        }
    }
    all.split_off(open)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::par_seeds;

    #[test]
    fn shut_ways_would_each_join_two_rooms_and_touch_no_other() {
        let shut = par_seeds(0..100, |seed| {
            let mut lay = generate(Theme::Coils, &mut Rng::new(seed));
            for way in &lay.shut {
                assert!(way.tiles.iter().all(|t| lay.map.tile(t.0, t.1) == Tile::Coil), "seed {seed}");
                let mut others = lay.doors.iter().chain(&lay.shut).filter(|d| (d.a, d.b) != (way.a, way.b));
                assert!(!others.any(|d| touch(d, way)), "seed {seed}");
            }
            let way = lay.shut[0].clone();
            for t in &way.tiles {
                lay.map.set(t.0, t.1, Tile::Floor);
            }
            let steps = walk_distances(&lay.map, way.tiles[0]);
            for r in [way.a, way.b] {
                let near = lay.rooms[r].tiles().iter().filter_map(|t| steps[lay.map.index(*t).unwrap()]).min();
                assert!(near.is_some_and(|d| d <= DOOR_DEPTH_MAX), "seed {seed}: {near:?}");
            }
            lay.shut.len()
        });
        let mean = shut.iter().sum::<usize>() as f64 / shut.len() as f64;
        assert!(mean > 5.0, "{mean} ways to open");
    }
}
