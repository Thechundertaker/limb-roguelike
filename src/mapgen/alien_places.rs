//! The places the player fights aliens in (`game::alien_fights`, the first
//! two are Chig's): a bare white test chamber with cameras in its walls, the
//! round hall of a saucer with a glass gallery all round it, and the bridge of
//! a warship. One room each, and no stairs: `Layout::stairs` says where they will open.

use super::arenas::Ring;
use super::*;

/// Sides of the test chamber's box. GUESS.
const CHAMBER_WIDTH: (i32, i32) = (23, 27);
const CHAMBER_HEIGHT: (i32, i32) = (14, 17);
/// Where the chamber's four pillars stand, in percent of its sides. GUESS.
const PILLARS_AT: [(i32, i32); 4] = [(28, 28), (72, 28), (28, 72), (72, 72)];
/// Where its cameras hang: percent along the wall, and whether it is the
/// upper one. Five, one for each line (`game::alien_speech`).
const CAMERAS_AT: [(i32, bool); 5] = [(15, true), (50, true), (85, true), (30, false), (70, false)];
/// Sides of the saucer's hall. GUESS.
const SAUCER_WIDTH: (i32, i32) = (27, 30);
const SAUCER_HEIGHT: (i32, i32) = (18, 20);
/// Machines round the hall, in an outer and an inner ring: how many, and how
/// far out as a share of the way to the glass. GUESS.
const MACHINES: [(usize, f32); 2] = [(10, 0.68), (4, 0.35)];
/// Sides of the bridge: a long hall. GUESS.
const BRIDGE_WIDTH: (i32, i32) = (31, 35);
const BRIDGE_HEIGHT: (i32, i32) = (11, 13);
/// The rows its consoles stand in, in percent of its height, and the tiles from
/// one console to the next. GUESS.
const CONSOLE_ROWS: [i32; 2] = [30, 70];
const CONSOLES_APART: usize = 3;
/// Tiles at both ends of the bridge without consoles. GUESS.
const BRIDGE_ENDS: i32 = 6;
/// Tiles of wall on both sides of the great window. GUESS.
const BESIDE_THE_WINDOW: i32 = 4;
/// Tiles between the player's arrival and the end of the room. GUESS.
const FROM_THE_END: i32 = 2;
/// Tiles between two aliens at the start. GUESS.
const ALIENS_APART: i32 = 4;

/// The proof.
pub(super) fn build_chamber(rng: &mut Rng) -> Option<Layout> {
    let (w, h) = (rng.range(CHAMBER_WIDTH.0, CHAMBER_WIDTH.1), rng.range(CHAMBER_HEIGHT.0, CHAMBER_HEIGHT.1));
    one_room(Shape::Rect, w, h, GLASS_RIM, rng, |ring| {
        let r = *ring.room;
        for (x, y) in PILLARS_AT {
            ring.put_solid((r.x + r.w * x / 100, r.y + r.h * y / 100), Tile::Wall);
        }
        for (along, upper) in CAMERAS_AT {
            let y = if upper { r.y - 1 } else { r.y + r.h };
            ring.map.set(r.x + r.w * along / 100, y, Tile::Camera);
        }
    })
}

/// Freedom.
pub(super) fn build_saucer(rng: &mut Rng) -> Option<Layout> {
    let (w, h) = (rng.range(SAUCER_WIDTH.0, SAUCER_WIDTH.1), rng.range(SAUCER_HEIGHT.0, SAUCER_HEIGHT.1));
    one_room(Shape::Circle, w, h, GLASS_RIM, rng, |ring| {
        for (n, share) in MACHINES {
            ring.circle(n, share, Tile::Machine);
        }
        ring.replace_rock(Tile::Window);
    })
}

/// Final offer: consoles in two rows, and one great window along the upper wall.
pub(super) fn build_bridge(rng: &mut Rng) -> Option<Layout> {
    let (w, h) = (rng.range(BRIDGE_WIDTH.0, BRIDGE_WIDTH.1), rng.range(BRIDGE_HEIGHT.0, BRIDGE_HEIGHT.1));
    one_room(Shape::Rect, w, h, ship::RIM, rng, |ring| {
        let r = *ring.room;
        for row in CONSOLE_ROWS {
            for x in (BRIDGE_ENDS..r.w - BRIDGE_ENDS).step_by(CONSOLES_APART) {
                ring.put_solid((r.x + x, r.y + r.h * row / 100), Tile::Machine);
            }
        }
        for x in BESIDE_THE_WINDOW..r.w - BESIDE_THE_WINDOW {
            ring.map.set(r.x + x, r.y - 1, Tile::Window);
        }
        // Behind whoever stands `by_the_window`.
        ring.map.set(r.center().0, r.y - 1, Tile::Console);
    })
}

/// The tile nearest the middle of the bridge's window that is `free`.
pub fn by_the_window(room: &Room, free: impl Fn(&(i32, i32)) -> bool) -> Option<(i32, i32)> {
    let want = (room.center().0, room.y);
    let off = |t: &(i32, i32)| ((t.0 - want.0).pow(2) + (t.1 - want.1).pow(2), t.1, t.0);
    room.tiles().into_iter().filter(free).min_by_key(off)
}

/// Tiles of rock round a place. Cameras and glass stand in it: nothing can be
/// set on a map's edge.
pub(super) const GLASS_RIM: i32 = 2;

/// A place that is one room, with `rim` tiles of rock round it: the player arrives at one end of it, and the
/// stairs will open in the middle.
pub(super) fn one_room(
    shape: Shape,
    w: i32,
    h: i32,
    rim: i32,
    rng: &mut Rng,
    dress: impl FnOnce(&mut Ring),
) -> Option<Layout> {
    let mut rooms = vec![shaped_room(shape, 1, 1, w, h)];
    let mut map = dig_rooms_within(&mut rooms, rim);
    let room = &mut rooms[0];
    let stairs = room.center();
    let x = if rng.percent(50) { room.x + FROM_THE_END } else { room.x + room.w - 1 - FROM_THE_END };
    let start = (x, stairs.1);
    dress(&mut Ring { map: &mut map, room, gate: &[], stairs });
    let start = room.contains(start).then_some(start)?;
    Some(Layout {
        map,
        rooms,
        shapes: vec![shape],
        doors: Vec::new(),
        shut: Vec::new(),
        start,
        start_room: 0,
        stairs,
        stairs_room: 0,
        armoury: None,
        prisoners: Vec::new(),
    })
}

/// Tiles for `n` aliens at the other end of the room from `start`, spread
/// across it.
pub fn far_side(room: &Room, start: (i32, i32), n: usize) -> Vec<(i32, i32)> {
    let across = 2 * room.x + room.w - 1 - start.0;
    let mut open = room.tiles();
    let mut out = Vec::new();
    for i in 0..n as i32 {
        let want = (across, start.1 + (2 * i - (n as i32 - 1)) * ALIENS_APART / 2);
        let off = |t: &(i32, i32)| ((t.0 - want.0).pow(2) + (t.1 - want.1).pow(2), t.1, t.0);
        if let Some(at) = open.iter().copied().min_by_key(off) {
            open.retain(|t| *t != at);
            out.push(at);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::distance;

    #[test]
    fn each_place_is_one_whole_room_with_the_aliens_at_its_far_end() {
        for seed in 0..200 {
            for (theme, n) in [(Theme::TheProof, 2), (Theme::Freedom, 3), (Theme::FinalOffer, 1)] {
                let lay = generate(theme, &mut Rng::new(seed));
                let steps = walk_distances(&lay.map, lay.start);
                let reached = |t: &(i32, i32)| lay.map.index(*t).is_some_and(|i| steps[i].is_some());
                let tiles = lay.rooms[0].tiles();
                assert!(lay.rooms.len() == 1 && tiles.iter().all(reached), "{} {seed}", theme.name());
                assert_eq!(lay.map.tile(lay.stairs.0, lay.stairs.1), Tile::Floor, "no stairs yet");
                let far = far_side(&lay.rooms[0], lay.start, n);
                assert_eq!(far.len(), n);
                for (i, a) in far.iter().enumerate() {
                    assert!(distance(*a, lay.start) >= 15 && tiles.contains(a), "{} {seed}", theme.name());
                    assert!(far[..i].iter().all(|b| distance(*a, *b) > 1));
                }
            }
        }
    }

    #[test]
    fn each_place_has_what_makes_it_that_place() {
        for seed in 0..100 {
            let chamber = generate(Theme::TheProof, &mut Rng::new(seed));
            assert_eq!(chamber.map.tiles_of(Tile::Camera).len(), 5);
            let bridge = generate(Theme::FinalOffer, &mut Rng::new(seed));
            let (glass, consoles) = (bridge.map.tiles_of(Tile::Window).len(), bridge.map.tiles_of(Tile::Machine).len());
            assert_eq!(bridge.map.tiles_of(Tile::Console).len(), 1);
            assert!(glass >= 20 && consoles >= 12, "seed {seed}: {glass} and {consoles}");
            let hall = generate(Theme::Freedom, &mut Rng::new(seed));
            assert!(hall.map.tiles_of(Tile::Machine).len() >= 12, "seed {seed}");
            let r = hall.rooms[0];
            for t in (0..hall.map.height).flat_map(|y| (0..hall.map.width).map(move |x| (x, y))) {
                assert!(hall.map.tile(t.0, t.1) != Tile::Wall || r.distance_to(t) > 1, "seed {seed}: rock at {t:?}");
            }
        }
    }
}
