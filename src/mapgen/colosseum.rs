//! A boss floor (boss floors handoff, 2026-12-25; the rooms are Chig's): the
//! entrance, a small room, a shrine, a graft room and one big arena. The
//! small room joins the other four, one on each side of it. The way into the
//! arena is a gate (`Tile::Gate`), and the stairs are at the arena's far end.

use super::arenas::{dress, Arena};
use super::*;

/// The rooms' places in `Layout::rooms`.
pub const SMALL_ROOM: usize = 0;
pub const ENTRANCE: usize = 1;
pub const SHRINE: usize = 2;
pub const GRAFT_ROOM: usize = 3;
pub const ARENA: usize = 4;
/// Sides of the box of each of the four small rooms. GUESS.
pub const SMALL_SIDES: (i32, i32) = (7, 9);
/// Width and height of the arena's box: as big as a room gets. GUESS.
pub const ARENA_WIDTH: (i32, i32) = (27, 31);
pub const ARENA_HEIGHT: (i32, i32) = (18, 20);
/// Pillars in a ring about the middle of the arena, this share of the way out
/// to its wall, to hide behind. GUESS.
pub const PILLARS: usize = 8;
pub const PILLAR_RING: f32 = 0.6;
/// Rock between the stairs and the arena's wall. GUESS.
const STAIRS_CLEARANCE: i32 = 1;

/// A boss floor with this arena.
pub fn generate(arena: Arena, rng: &mut Rng) -> Layout {
    loop {
        if let Some(lay) = build_with(arena, rng) {
            return lay;
        }
    }
}

/// One with the plain arena, for whoever only knows the floor's theme.
pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    build_with(Arena::Plain, rng)
}

fn build_with(arena: Arena, rng: &mut Rng) -> Option<Layout> {
    let mut rooms = place_rooms(rng)?;
    // Room for bars round the arena: nothing can be set on a map's edge.
    let mut map = dig_rooms_within(&mut rooms, 2);
    let mut doors: Vec<Door> = Vec::new();
    for to in [ENTRANCE, SHRINE, GRAFT_ROOM, ARENA] {
        let run = facing(&rooms[SMALL_ROOM], &rooms[to]);
        doors.push(dig_door(&mut map, rng, &run, (SMALL_ROOM, to), &doors)?);
    }
    let gate = shut_off_arena(&mut map, &rooms[ARENA], &doors.last()?.tiles);
    let start = rooms[ENTRANCE].center();
    let stairs = far_end(&map, &rooms[ARENA], *gate.first()?)?;
    map.set(stairs.0, stairs.1, Tile::Stairs);
    dress(arena, &mut map, &mut rooms[ARENA], &gate, stairs, rng);
    let mut shapes = vec![Shape::Rect; ARENA];
    shapes.push(Shape::Circle);
    Some(Layout {
        map,
        rooms,
        shapes,
        doors,
        shut: Vec::new(),
        start,
        start_room: ENTRANCE,
        stairs,
        stairs_room: ARENA,
        armoury: None,
        prisoners: Vec::new(),
    })
}

/// The small room with the others round it, a random one on each side. None
/// if two of them got in each other's way.
fn place_rooms(rng: &mut Rng) -> Option<Vec<Room>> {
    let side = |rng: &mut Rng| rng.range(SMALL_SIDES.0, SMALL_SIDES.1);
    let (w, h) = (side(rng), side(rng));
    let small = Room::rect((CANVAS - w) / 2, (CANVAS - h) / 2, w, h);
    let mut sides = vec![0, 1, 2, 3];
    let mut rooms = vec![small];
    for which in [ENTRANCE, SHRINE, GRAFT_ROOM, ARENA] {
        let (shape, w, h) = if which == ARENA {
            let (w, h) = (rng.range(ARENA_WIDTH.0, ARENA_WIDTH.1), rng.range(ARENA_HEIGHT.0, ARENA_HEIGHT.1));
            (Shape::Circle, w, h)
        } else {
            (Shape::Rect, side(rng), side(rng))
        };
        // Middle to middle, so that the arena's curve is nearest at the gate.
        let (mx, my) = (small.x + (small.w - w) / 2, small.y + (small.h - h) / 2);
        let (x, y) = match sides.remove(rng.index(sides.len())) {
            0 => (small.x + small.w + WALL, my),
            1 => (small.x - WALL - w, my),
            2 => (mx, small.y + small.h + WALL),
            _ => (mx, small.y - WALL - h),
        };
        rooms.push(shaped_room(shape, x, y, w, h));
    }
    let clear = (0..rooms.len()).all(|i| (0..i).all(|j| apart(&rooms[i], &rooms[j])));
    clear.then_some(rooms)
}

/// Put a gate on every tile of the way in that touches the arena, at a corner
/// too, so that nobody walks or looks past it. Returns the gate's tiles.
fn shut_off_arena(map: &mut Map, arena: &Room, way_in: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let gate: Vec<(i32, i32)> = way_in.iter().copied().filter(|t| arena.distance_to(*t) == 1).collect();
    for t in &gate {
        map.set(t.0, t.1, Tile::Gate);
    }
    gate
}

/// The arena's floor tile farthest on foot from the gate, but for those right
/// by a wall.
fn far_end(map: &Map, arena: &Room, gate: (i32, i32)) -> Option<(i32, i32)> {
    let steps = walk_distances(map, gate);
    let c = STAIRS_CLEARANCE;
    let clear = |t: &(i32, i32)| (-c..=c).all(|dy| (-c..=c).all(|dx| arena.contains((t.0 + dx, t.1 + dy))));
    let mid = arena.center();
    // Of those just as far, the one most in line with the middle.
    let aside = |t: &(i32, i32)| (t.0 - mid.0).abs().min((t.1 - mid.1).abs());
    arena.tiles().into_iter().filter(clear).max_by_key(|t| (map.index(*t).and_then(|i| steps[i]), -aside(t)))
}
