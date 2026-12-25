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
/// Throws of a giant bone into a dinosaur's ring: one that doesn't fit is
/// lost. GUESS.
const BONES: usize = 9;
/// How far a hoard hall's chasms or pools reach sideways, and how far out
/// from the middle they lie, in percent of the arena's sides. GUESS.
const HOLLOW: (i32, i32) = (2, 4);
const HOLLOW_OUT: i32 = 24;
/// Columns from one pillar of a temple's rows to the next. GUESS.
const COLUMN_STEP: i32 = 4;
/// Springs in a mythic beast's grove, how far out they lie, and where trees
/// stand by each. GUESS.
const SPRINGS: usize = 3;
const SPRING_RING: f32 = 0.55;
const TREES_BY_SPRING: [(i32, i32); 6] = [(-2, -2), (2, -2), (-2, 2), (2, 2), (-4, 0), (4, 0)];
/// Weapon racks in a gladiator arena, and how far out they stand. GUESS.
pub const RACKS: usize = 4;
const RACK_RING: f32 = 0.7;
/// How far out an oddity's plates lie. GUESS.
const PLATE_RING: f32 = 0.35;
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
    /// Dinosaurs: pillars and giant bones that a charge breaks.
    BoneRing,
    /// Dragons and serpents: chasms or pools, and pillars to hide behind.
    HoardHall,
    /// Celestials: two rows of pillars and no roof.
    OpenTemple,
    /// Mythic beasts: three springs, each among trees.
    Grove,
    /// Humanoids: weapon racks all round.
    Gladiators,
    /// Oddities: six plates in the floor, and pillars.
    PlateFloor,
}

impl Arena {
    /// The arena of a boss of this type.
    pub fn of(group: Group) -> Arena {
        match group {
            Group::Arthropod => Arena::NestPit,
            Group::Mundane => Arena::FightingPit,
            Group::Undead => Arena::Graveyard,
            Group::Dinosaur => Arena::BoneRing,
            Group::Serpent => Arena::HoardHall,
            Group::Celestial => Arena::OpenTemple,
            Group::MythicBeast => Arena::Grove,
            Group::Humanoid => Arena::Gladiators,
            Group::Oddity => Arena::PlateFloor,
            Group::Young => Arena::Plain,
        }
    }
}

/// The ring while it is being filled.
pub(super) struct Ring<'a> {
    pub map: &'a mut Map,
    pub room: &'a mut Room,
    pub gate: &'a [(i32, i32)],
    pub stairs: (i32, i32),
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
        Arena::FightingPit => ring.replace_rock(Tile::Bars),
        Arena::Graveyard => {
            ring.flood(rng);
            ring.lay_tombs();
        }
        Arena::BoneRing => {
            ring.circle(colosseum::PILLARS, colosseum::PILLAR_RING, Tile::Pillar);
            ring.strew_bones(rng);
        }
        Arena::HoardHall => {
            ring.open_hollows(rng);
            ring.raise_pillars();
        }
        Arena::OpenTemple => ring.raise_colonnades(),
        Arena::Grove => ring.open_springs(),
        Arena::Gladiators => ring.circle(RACKS, RACK_RING, Tile::Rack),
        Arena::PlateFloor => {
            ring.raise_pillars();
            ring.lay_plates();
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
    pub fn put_solid(&mut self, at: (i32, i32), tile: Tile) -> bool {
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
    pub fn circle(&mut self, n: usize, share: f32, tile: Tile) {
        // Half a step round, so that none stands between the gate and the middle.
        for (x, y) in self.round(n, share, 0.5) {
            let mut near: Vec<(i32, i32)> = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (x + dx, y + dy))).collect();
            near.sort_by_key(|t| ((t.0 - x).pow(2) + (t.1 - y).pow(2), t.1, t.0));
            for t in near {
                if self.put_solid(t, tile) {
                    break;
                }
            }
        }
    }

    /// `tile` in place of the rock right round the ring, but for the way in:
    /// nobody sees past the gate.
    pub fn replace_rock(&mut self, tile: Tile) {
        let r = *self.room;
        let gate = self.gate;
        let by_gate = |t: (i32, i32)| gate.iter().any(|g| crate::map::distance(t, *g) <= CLEAR_OF_GATE);
        for t in (r.y - 1..=r.y + r.h).flat_map(|y| (r.x - 1..=r.x + r.w).map(move |x| (x, y))) {
            if self.map.tile(t.0, t.1) == Tile::Wall && r.distance_to(t) == 1 && !by_gate(t) {
                self.map.set(t.0, t.1, tile);
            }
        }
    }

    fn strew_bones(&mut self, rng: &mut Rng) {
        let r = *self.room;
        for _ in 0..BONES {
            self.put_solid((rng.range(r.x, r.x + r.w - 1), rng.range(r.y, r.y + r.h - 1)), Tile::Bone);
        }
    }

    /// Four chasms or four pools of deep water, one to each quarter, with
    /// floor all round them.
    fn open_hollows(&mut self, rng: &mut Rng) {
        let tile = if rng.percent(50) { Tile::Chasm } else { Tile::Deep };
        let r = *self.room;
        let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
        for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (mx, my) = (cx + sx * r.w * HOLLOW_OUT / 100, cy + sy * r.h * HOLLOW_OUT / 100);
            let (rx, ry) = (rng.range(HOLLOW.0, HOLLOW.1), rng.range(1, HOLLOW.0));
            for (dx, dy) in (-ry..=ry).flat_map(|dy| (-rx..=rx).map(move |dx| (dx, dy))) {
                let round = (dx as f32 / (rx as f32 + 0.4)).powi(2) + (dy as f32 / (ry as f32 + 0.4)).powi(2) <= 1.0;
                let t = (mx + dx, my + dy);
                if round && self.room.contains(t) && self.clear_of_ways(t) {
                    self.map.set(t.0, t.1, tile);
                }
            }
        }
    }

    /// Two rows of pillars along the arena.
    fn raise_colonnades(&mut self) {
        let r = *self.room;
        let from_middle = r.h / 4;
        for y in [r.y + r.h / 2 - from_middle, r.y + r.h / 2 + from_middle] {
            for x in terrain::evenly_along(r.w, 1, COLUMN_STEP) {
                self.put_solid((r.x + x, y), Tile::Wall);
            }
        }
    }

    /// `n` tiles in a circle, `share` of the way out to the wall and `turned`
    /// of a step round.
    fn round(&self, n: usize, share: f32, turned: f32) -> Vec<(i32, i32)> {
        let r = *self.room;
        let (rx, ry) = (r.w as f32 / 2.0, r.h as f32 / 2.0);
        let at = |i: usize| {
            let turn = std::f32::consts::TAU * (i as f32 + turned) / n as f32;
            let x = (r.x as f32 + rx + turn.cos() * rx * share).floor() as i32;
            let y = (r.y as f32 + ry + turn.sin() * ry * share).floor() as i32;
            (x, y)
        };
        (0..n).map(at).collect()
    }

    fn open_springs(&mut self) {
        for t in self.round(SPRINGS, SPRING_RING, 0.25) {
            self.map.set(t.0, t.1, Tile::Spring);
            for (dx, dy) in TREES_BY_SPRING {
                self.put_solid((t.0 + dx, t.1 + dy), Tile::Tree);
            }
        }
    }

    fn lay_plates(&mut self) {
        for t in self.round(crate::element::ELEMENT_COUNT, PLATE_RING, 0.5) {
            self.map.set(t.0, t.1, Tile::Plate);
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
