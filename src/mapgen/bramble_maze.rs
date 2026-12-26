//! Bramble Maze: lanes between thick hedges, with many loops, and clearings
//! where its creatures live (`game::maze_hunter`). It is dug on a grid of
//! cells three tiles wide with hedge between them: a cell is a piece of lane
//! or part of a clearing.

use super::*;

/// Cells across and down. GUESS.
const CELLS: (i32, i32) = (17, 13);
/// Width of a lane (Chig: three tiles).
pub const LANE: i32 = 3;
/// From one cell to the next: a lane and the hedge beside it.
const PITCH: i32 = LANE + WALL;
/// Clearings on a floor. GUESS.
const CLEARINGS: (i32, i32) = (12, 15);
/// Sides of a clearing, in cells. GUESS.
const CLEARING_SIDES: (i32, i32) = (2, 3);
/// Percent of the places where two lanes lie side by side that join them on
/// top of what the maze needs. GUESS.
const LOOP_CHANCE: i32 = 30;
/// Clearings with a single way in, which special rooms need. GUESS.
const CLOSED_CLEARINGS: usize = 5;
/// Ways into each of the others. GUESS.
const OPENINGS: (i32, i32) = (2, 3);

type Cell = (i32, i32);

/// A block of cells: its first one and how many each way.
#[derive(Clone, Copy)]
struct Block {
    at: Cell,
    w: i32,
    h: i32,
}

impl Block {
    /// Whether a cell is in it, or within `margin` cells of it.
    fn near(&self, c: Cell, margin: i32) -> bool {
        (self.at.0 - margin..self.at.0 + self.w + margin).contains(&c.0)
            && (self.at.1 - margin..self.at.1 + self.h + margin).contains(&c.1)
    }

    fn cells(self) -> impl Iterator<Item = Cell> {
        (0..self.h).flat_map(move |j| (0..self.w).map(move |i| (self.at.0 + i, self.at.1 + j)))
    }

    fn room(self) -> Room {
        let (x, y) = corner(self.at);
        Room::rect(x, y, self.w * PITCH - WALL, self.h * PITCH - WALL)
    }
}

/// The top left tile of a cell. The rim is as thick as any hedge.
fn corner(c: Cell) -> (i32, i32) {
    (WALL + c.0 * PITCH, WALL + c.1 * PITCH)
}

/// The tiles between two cells side by side.
fn gap(a: Cell, b: Cell) -> Vec<(i32, i32)> {
    let (from, to) = (a.min(b), a.max(b));
    let (x, y) = corner(from);
    if from.0 == to.0 {
        (0..WALL).flat_map(|v| (0..LANE).map(move |u| (x + u, y + LANE + v))).collect()
    } else {
        (0..LANE).flat_map(|v| (0..WALL).map(move |u| (x + LANE + u, y + v))).collect()
    }
}

fn beside(c: Cell) -> [Cell; 4] {
    [(c.0 + 1, c.1), (c.0 - 1, c.1), (c.0, c.1 + 1), (c.0, c.1 - 1)]
}

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let blocks = place_clearings(rng)?;
    let lanes: Vec<Cell> = (0..CELLS.1)
        .flat_map(|y| (0..CELLS.0).map(move |x| (x, y)))
        .filter(|c| !blocks.iter().any(|b| b.near(*c, 0)))
        .collect();
    let mut map = Map::solid(2 * WALL + CELLS.0 * PITCH - WALL, 2 * WALL + CELLS.1 * PITCH - WALL);
    let rooms: Vec<Room> = blocks.iter().map(|b| b.room()).collect();
    let mut dug: Vec<(i32, i32)> = rooms.iter().flat_map(Room::tiles).collect();
    for c in &lanes {
        let (x, y) = corner(*c);
        dug.extend((0..LANE).flat_map(|j| (0..LANE).map(move |i| (x + i, y + j))));
    }
    dug.extend(join_lanes(rng, &lanes).into_iter().flat_map(|(a, b)| gap(a, b)));
    let mut doors = Vec::new();
    for (r, block) in blocks.iter().enumerate() {
        let ways = if r < CLOSED_CLEARINGS { 1 } else { rng.range(OPENINGS.0, OPENINGS.1) };
        doors.extend(open_clearing(rng, r, *block, &lanes, ways as usize));
    }
    dug.extend(doors.iter().flat_map(|d| &d.tiles));
    for t in dug {
        map.set(t.0, t.1, Tile::Floor);
    }
    // The player doesn't arrive in one with a single way out.
    let start_room = rng.range(CLOSED_CLEARINGS as i32, rooms.len() as i32 - 1) as usize;
    let start = rooms[start_room].center();
    let steps = walk_distances(&map, start);
    let far = |r: &Room| map.index(r.center()).and_then(|i| steps[i]).unwrap_or(0);
    let stairs_room = (0..rooms.len()).filter(|i| *i != start_room).max_by_key(|i| far(&rooms[*i]))?;
    let stairs = rooms[stairs_room].center();
    map.set(stairs.0, stairs.1, Tile::Stairs);
    map.rewall(Tile::Hedge);
    let shapes = vec![Shape::Rect; rooms.len()];
    let lay = Layout {
        map,
        rooms,
        shapes,
        doors,
        shut: Vec::new(),
        start,
        start_room,
        stairs,
        stairs_room,
        armoury: None,
        prisoners: Vec::new(),
    };
    terrain::walkable_whole(&lay).then_some(lay)
}

/// Clearings with at least a lane between any two, so that the lanes hang
/// together. None if too few found a place.
fn place_clearings(rng: &mut Rng) -> Option<Vec<Block>> {
    let want = rng.range(CLEARINGS.0, CLEARINGS.1) as usize;
    let mut out: Vec<Block> = Vec::new();
    for _ in 0..400 {
        if out.len() >= want {
            break;
        }
        let mut side = || rng.range(CLEARING_SIDES.0, CLEARING_SIDES.1);
        let (w, h) = (side(), side());
        let at = (rng.range(0, CELLS.0 - w), rng.range(0, CELLS.1 - h));
        let block = Block { at, w, h };
        if !block.cells().any(|c| out.iter().any(|o| o.near(c, 1))) {
            out.push(block);
        }
    }
    (out.len() >= CLEARINGS.0 as usize).then_some(out)
}

/// Which lanes side by side are joined: a random tree of them all, some more
/// for loops, and one more wherever a lane would end in a hedge.
fn join_lanes(rng: &mut Rng, lanes: &[Cell]) -> Vec<(Cell, Cell)> {
    let mut pairs: Vec<(Cell, Cell)> = lanes
        .iter()
        .flat_map(|c| [(*c, (c.0 + 1, c.1)), (*c, (c.0, c.1 + 1))])
        .filter(|p| lanes.contains(&p.1))
        .collect();
    for i in (1..pairs.len()).rev() {
        pairs.swap(i, rng.index(i + 1));
    }
    let mut group: Vec<usize> = (0..lanes.len()).collect();
    let at = |c: Cell| lanes.iter().position(|l| *l == c).unwrap_or(0);
    let (mut joined, mut left) = (Vec::new(), Vec::new());
    for (a, b) in pairs {
        let (from, to) = (group[at(a)], group[at(b)]);
        if from != to {
            group.iter_mut().filter(|g| **g == to).for_each(|g| *g = from);
            joined.push((a, b));
        } else if rng.percent(LOOP_CHANCE) {
            joined.push((a, b));
        } else {
            left.push((a, b));
        }
    }
    for c in lanes {
        let ends_here = |p: &(Cell, Cell)| p.0 == *c || p.1 == *c;
        if joined.iter().filter(|p| ends_here(p)).count() == 1 {
            if let Some(i) = left.iter().position(ends_here) {
                joined.push(left.swap_remove(i));
            }
        }
    }
    joined
}

/// Up to `ways` openings of the clearing `room` into the lanes round it.
fn open_clearing(rng: &mut Rng, room: usize, block: Block, lanes: &[Cell], ways: usize) -> Vec<Door> {
    let mut edges: Vec<(Cell, Cell)> =
        block.cells().flat_map(|c| beside(c).map(|n| (c, n))).filter(|(_, n)| lanes.contains(n)).collect();
    let mut doors = Vec::new();
    while doors.len() < ways && !edges.is_empty() {
        let (inside, lane) = edges.swap_remove(rng.index(edges.len()));
        doors.push(Door { a: room, b: room, width: LANE as usize, tiles: gap(inside, lane) });
    }
    doors
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::par_seeds;

    #[test]
    fn lanes_loop_and_only_clearings_are_dead_ends() {
        par_seeds(0..100, |seed| {
            let lay = generate(Theme::BrambleMaze, &mut Rng::new(seed));
            let floor = |t: (i32, i32)| !lay.map.is_solid(t);
            let in_room = |t: (i32, i32)| lay.rooms.iter().any(|r| r.contains(t));
            for c in (0..CELLS.1).flat_map(|y| (0..CELLS.0).map(move |x| (x, y))) {
                let (x, y) = corner(c);
                assert!(floor((x, y)), "seed {seed}: {c:?}");
                if in_room((x, y)) {
                    continue;
                }
                let inside = |n: &(i32, i32)| (0..CELLS.0).contains(&n.0) && (0..CELLS.1).contains(&n.1);
                let near: Vec<Cell> = beside(c).into_iter().filter(inside).collect();
                let ways = near.iter().filter(|n| gap(c, **n).iter().all(|t| floor(*t))).count();
                let lanes = near.iter().filter(|n| !in_room(corner(**n))).count();
                assert!(ways >= lanes.min(2), "seed {seed}: the lane at {c:?} ends in a hedge");
            }
            assert!(lay.map.tiles_of(Tile::Wall).is_empty(), "seed {seed}: bare rock");
        });
    }

    #[test]
    fn the_stairs_are_a_long_walk_off() {
        let steps = par_seeds(0..100, |seed| {
            let lay = generate(Theme::BrambleMaze, &mut Rng::new(seed));
            walk_distances(&lay.map, lay.start)[lay.map.index(lay.stairs).unwrap()].unwrap()
        });
        assert!(steps.iter().all(|s| *s > 40), "{steps:?}");
    }
}
