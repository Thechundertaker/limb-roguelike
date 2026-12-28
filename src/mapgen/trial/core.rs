//! The Core: one bare white room, with the core in the middle of it.

use super::super::alien_places::{one_room, GLASS_RIM};
use super::*;

/// Sides of the room's box. GUESS.
const WIDTH: (i32, i32) = (25, 29);
const HEIGHT: (i32, i32) = (15, 17);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let (w, h) = (rng.range(WIDTH.0, WIDTH.1), rng.range(HEIGHT.0, HEIGHT.1));
    one_room(Shape::Rect, w, h, GLASS_RIM, rng, |ring| {
        let (x, y) = ring.room.center();
        for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            let tile = if (dx, dy) == (0, 0) { Tile::MainMachine } else { Tile::Machine };
            ring.room.remove((x + dx, y + dy));
            ring.map.set(x + dx, y + dy, tile);
        }
    })
}
