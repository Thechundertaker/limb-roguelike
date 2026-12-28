//! Warren: rough chambers in the earth, with low tunnels through the rock
//! between them that only small bodies fit (`Tile::Tunnel`).

use super::terrain::*;
use super::*;

/// Sides of a room's box. GUESS.
pub const SIDES: (i32, i32) = (8, 16);
/// Percent chance of a tunnel, where one fits, between two rooms that no door
/// joins, and between two that have a door. GUESS.
pub const TUNNEL_CHANCE: i32 = 95;
pub const SECOND_WAY_CHANCE: i32 = 80;
/// The most rock a tunnel is dug through. GUESS.
pub const TUNNEL_LENGTH: i32 = 9;
/// Tiles of rock kept between a tunnel and any other opening. GUESS.
const CLEAR: i32 = 2;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, SIDES, Outlines::Rough, false);
    let plain = plain_tiles(&lay);
    for r in 0..lay.rooms.len() {
        add_lumps(&mut lay, rng, r, &plain);
    }
    let dug = add_ways_for_the_small(&mut lay, rng, Tile::Tunnel);
    (dug > 0).then_some(lay)
}

/// A `way` of tiles between two rooms, for each pair with rock to dig one through.
/// None into the stairs room, so the guardian fight stays as it was tuned,
/// nor the dead ends kept plain. How many it dug.
pub(super) fn add_ways_for_the_small(lay: &mut Layout, rng: &mut Rng, way: Tile) -> usize {
    let mut rooms = terrain_rooms(lay, rng);
    rooms.sort();
    let mut dug = 0;
    for (i, &a) in rooms.iter().enumerate() {
        for &b in &rooms[i + 1..] {
            let joined = lay.doors.iter().any(|d| (d.a, d.b) == (a, b));
            let wanted = rng.percent(if joined { SECOND_WAY_CHANCE } else { TUNNEL_CHANCE });
            let ways = if wanted { ways_through(lay, a, b) } else { Vec::new() };
            if ways.is_empty() {
                continue;
            }
            for t in &ways[rng.index(ways.len())] {
                lay.map.set(t.0, t.1, way);
            }
            dug += 1;
        }
    }
    dug
}

/// Every straight way from one room to the other through nothing but rock,
/// at most `TUNNEL_LENGTH` long and `CLEAR` of everything else.
fn ways_through(lay: &Layout, a: usize, b: usize) -> Vec<Lane> {
    let mut out = Vec::new();
    for (from, to) in [(a, b), (b, a)] {
        for t in lay.rooms[from].tiles() {
            for (dx, dy) in [(1, 0), (0, 1)] {
                let at = |n: i32| (t.0 + dx * n, t.1 + dy * n);
                let rock = (1..=TUNNEL_LENGTH + 1).find(|n| lay.map.tile(at(*n).0, at(*n).1) != Tile::Wall);
                let Some(end) = rock.filter(|n| *n > 1 && lay.rooms[to].contains(at(*n))) else { continue };
                let lane: Lane = (1..end).map(at).collect();
                if in_solid_rock(lay, &lane, (a, b)) {
                    out.push(lane);
                }
            }
        }
    }
    out
}

/// Whether a tunnel along `lane` from room to room would keep `CLEAR` tiles
/// of rock between it and everything else that is dug: other rooms, doors
/// and tunnels.
fn in_solid_rock(lay: &Layout, lane: &Lane, (a, b): (usize, usize)) -> bool {
    let own = |t: (i32, i32)| lay.rooms[a].contains(t) || lay.rooms[b].contains(t);
    let near = |t: &(i32, i32)| {
        (-CLEAR..=CLEAR).all(|dy| {
            (-CLEAR..=CLEAR).all(|dx| {
                let at = (t.0 + dx, t.1 + dy);
                own(at) || lay.map.tile(at.0, at.1) == Tile::Wall
            })
        })
    };
    lane.iter().all(near)
}
