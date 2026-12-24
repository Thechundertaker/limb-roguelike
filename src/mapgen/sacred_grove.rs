//! Sacred Grove: round rooms with a ring of trees in each, a pool in the
//! middle of about half of them, and in the middle of two or three others a
//! spring (`game::springs`).

use super::terrain::*;
use super::*;

/// Sides of a room's box: not so small that no ring fits. GUESS.
pub const SIDES: (i32, i32) = (10, 20);
/// How far out the ring of trees stands, as a share of the way from the
/// middle to the wall, and the steps from one tree to the next. GUESS.
const RING: f32 = 0.68;
const RING_STEP: f32 = 3.0;
/// Percent of the rooms with a pool in the middle, as far as they may have
/// one. GUESS ("about half").
pub const POOL_SHARE: usize = 50;
/// How far a pool reaches, as a share of the way to the wall. GUESS.
const POOL: f32 = 0.36;
/// Springs on a floor (Chig).
pub const SPRINGS: (i32, i32) = (2, 3);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Round, false);
    let plain = plain_tiles(&lay);
    for r in 0..lay.rooms.len() {
        add_ring(&mut lay, rng, r, &plain);
    }
    let mut rooms = terrain_rooms(&lay, rng);
    rooms.retain(|r| *r != lay.start_room);
    let mut springs = rng.range(SPRINGS.0, SPRINGS.1);
    rooms.retain(|r| {
        let at = lay.rooms[*r].center();
        let here = springs > 0 && lay.map.index(at).is_some_and(|i| !plain[i]);
        if here {
            lay.map.set(at.0, at.1, Tile::Spring);
            springs -= 1;
        }
        !here
    });
    let mut pools = (lay.rooms.len() * POOL_SHARE).div_ceil(100);
    for r in rooms {
        if pools > 0 && add_pool(&mut lay, r, &plain) {
            pools -= 1;
        }
    }
    (springs == 0).then_some(lay)
}

/// Half the sides of a room's box.
fn reach(r: &Room) -> (f32, f32) {
    (r.w as f32 / 2.0, r.h as f32 / 2.0)
}

fn add_ring(lay: &mut Layout, rng: &mut Rng, room: usize, plain: &[bool]) {
    let r = lay.rooms[room];
    let (rx, ry) = reach(&r);
    let (cx, cy) = (r.x as f32 + rx, r.y as f32 + ry);
    let n = (std::f32::consts::TAU * RING * (rx + ry) / 2.0 / RING_STEP).round().max(4.0);
    let turn = rng.range(0, 359) as f32 / 360.0;
    for i in 0..n as i32 {
        let a = std::f32::consts::TAU * (i as f32 / n + turn);
        let at = ((cx + RING * rx * a.cos()).floor() as i32, (cy + RING * ry * a.sin()).floor() as i32);
        add_solid(lay, room, plain, at, Tile::Tree);
    }
}

/// A round pool in the middle of a room, shallow all along its edge. False
/// if there is no place for one.
fn add_pool(lay: &mut Layout, room: usize, plain: &[bool]) -> bool {
    let r = lay.rooms[room];
    let (rx, ry) = reach(&r);
    let inside = |t: &(i32, i32)| {
        let (dx, dy) = ((t.0 - r.x) as f32 + 0.5 - rx, (t.1 - r.y) as f32 + 0.5 - ry);
        (dx / (POOL * rx)).powi(2) + (dy / (POOL * ry)).powi(2) <= 1.0
    };
    let middle = r.tiles().into_iter().filter(inside).collect();
    let cells = on_floor(lay, &r, plain, middle);
    fill_gap(lay, &cells, Tile::Deep)
}
