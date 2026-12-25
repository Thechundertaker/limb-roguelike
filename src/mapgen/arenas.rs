//! What a boss's arena looks like: one kind for each type of creature
//! (boss floors handoff, 2026-12-25; the table is Chig's). `colosseum` digs
//! the ring, `dress` puts these things in it, and `game::boss_gimmicks` has
//! the rules that go with them.

use super::*;
use crate::creatures::roster::Group;

/// Eggs round a nest pit. GUESS.
pub const EGGS: usize = 8;
/// How far out from the middle the eggs lie, as a share of the way to the
/// wall. GUESS.
const EGG_RING: f32 = 0.85;
/// Columns and rows from one tomb of a graveyard to the next. GUESS.
const TOMB_STEP: (i32, i32) = (4, 3);
/// Pools of shallow water in a graveyard, and how far each reaches. GUESS.
const POOLS: i32 = 4;
const POOL_REACH: (i32, i32) = (1, 3);
/// Tiles round the gate and round the stairs that nothing is put on.
const CLEAR_OF_GATE: i32 = 2;
const CLEAR_OF_STAIRS: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arena {
    /// A ring of pillars.
    Plain,
    /// Arthropods: a pit ringed with eggs, and pillars.
    NestPit,
    /// Mundane animals: bars all round, and nothing to hide behind.
    FightingPit,
    /// Undead: rows of tombs, some of it under water.
    Graveyard,
}

impl Arena {
    /// The arena of a boss of this type.
    pub fn of(group: Group) -> Arena {
        match group {
            Group::Arthropod => Arena::NestPit,
            Group::Mundane => Arena::FightingPit,
            Group::Undead => Arena::Graveyard,
            Group::Dinosaur
            | Group::MythicBeast
            | Group::Humanoid
            | Group::Oddity
            | Group::Serpent
            | Group::Celestial
            | Group::Young => Arena::Plain,
        }
    }
}

/// The ring while it is being filled.
struct Ring<'a> {
    map: &'a mut Map,
    room: &'a mut Room,
    gate: &'a [(i32, i32)],
    stairs: (i32, i32),
}

/// Fill the arena `room`. Single solid things keep floor all round them, so
/// nothing closes a way.
pub(super) fn dress(
    arena: Arena,
    map: &mut Map,
    room: &mut Room,
    gate: &[(i32, i32)],
    stairs: (i32, i32),
    rng: &mut Rng,
) {
    let mut ring = Ring { map, room, gate, stairs };
    match arena {
        Arena::Plain => ring.raise_pillars(),
        Arena::NestPit => {
            ring.raise_pillars();
            ring.circle(EGGS, EGG_RING, Tile::Egg);
        }
        Arena::FightingPit => ring.put_bars(),
        Arena::Graveyard => {
            ring.flood(rng);
            ring.lay_tombs();
        }
    }
}

impl Ring<'_> {
    /// Whether a tile keeps clear of the gate and the stairs.
    fn clear_of_ways(&self, t: (i32, i32)) -> bool {
        crate::map::distance(t, self.stairs) > CLEAR_OF_STAIRS
            && self.gate.iter().all(|g| crate::map::distance(t, *g) > CLEAR_OF_GATE)
    }

    /// Put something solid on a tile, if there is floor all round it.
    fn put_solid(&mut self, at: (i32, i32), tile: Tile) -> bool {
        let floor = (-1..=1).all(|dy| (-1..=1).all(|dx| self.room.contains((at.0 + dx, at.1 + dy))));
        let fits = floor && self.clear_of_ways(at);
        if fits {
            self.room.remove(at);
            self.map.set(at.0, at.1, tile);
        }
        fits
    }

    fn raise_pillars(&mut self) {
        self.circle(colosseum::PILLARS, colosseum::PILLAR_RING, Tile::Wall);
    }

    /// `n` single things in a circle, `share` of the way out to the wall,
    /// each on the nearest tile that takes it.
    fn circle(&mut self, n: usize, share: f32, tile: Tile) {
        let r = *self.room;
        let (rx, ry) = (r.w as f32 / 2.0, r.h as f32 / 2.0);
        for i in 0..n {
            // Half a step round, so that none stands between the gate and the middle.
            let turn = std::f32::consts::TAU * (i as f32 + 0.5) / n as f32;
            let x = (r.x as f32 + rx + turn.cos() * rx * share).floor() as i32;
            let y = (r.y as f32 + ry + turn.sin() * ry * share).floor() as i32;
            let mut near: Vec<(i32, i32)> = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (x + dx, y + dy))).collect();
            near.sort_by_key(|t| ((t.0 - x).pow(2) + (t.1 - y).pow(2), t.1, t.0));
            for t in near {
                if self.put_solid(t, tile) {
                    break;
                }
            }
        }
    }

    /// Bars in place of the rock right round the ring, but for the way in:
    /// nobody sees past the gate.
    fn put_bars(&mut self) {
        let r = *self.room;
        let gate = self.gate;
        let by_gate = |t: (i32, i32)| gate.iter().any(|g| crate::map::distance(t, *g) <= CLEAR_OF_GATE);
        for t in (r.y - 1..=r.y + r.h).flat_map(|y| (r.x - 1..=r.x + r.w).map(move |x| (x, y))) {
            if self.map.tile(t.0, t.1) == Tile::Wall && r.distance_to(t) == 1 && !by_gate(t) {
                self.map.set(t.0, t.1, Tile::Bars);
            }
        }
    }

    fn flood(&mut self, rng: &mut Rng) {
        for _ in 0..POOLS {
            for t in terrain::blob(rng, self.room, POOL_REACH) {
                if self.room.contains(t) && self.clear_of_ways(t) {
                    self.map.set(t.0, t.1, Tile::Shallow);
                }
            }
        }
    }

    /// Tombs in straight rows, evenly about the middle.
    fn lay_tombs(&mut self) {
        let r = *self.room;
        for y in terrain::evenly_along(r.h, 1, TOMB_STEP.1) {
            for x in terrain::evenly_along(r.w, 1, TOMB_STEP.0) {
                self.put_solid((r.x + x, r.y + y), Tile::Tomb);
            }
        }
    }
}
