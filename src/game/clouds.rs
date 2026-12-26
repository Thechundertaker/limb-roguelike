//! The clouds of Cloudtops (Chig, 2026-12-26): they hide what is in them as
//! tall plants do, and all drift the same way, back in at the other side of
//! their room. They only ever cover plain floor, so nothing is lost under one.
//! What is decided is Chig's; numbers marked GUESS are not.

use super::*;

/// The clouds move a tile every this many turns (Chig).
pub const DRIFT_TURNS: u64 = 2;

/// The clouds of one room.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Bank {
    room: usize,
    /// Where they are in the room's box, those over its pillars and corners
    /// included: they come out again on the other side.
    cells: Vec<(i32, i32)>,
}

/// Cloudtops' state for the floor. Empty on other floors.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CloudWorld {
    /// Which way everything drifts: straight along a row or a column.
    pub wind: (i32, i32),
    banks: Vec<Bank>,
}

impl Game {
    /// Let the clouds of a new floor go, whichever way the wind blows.
    pub(super) fn raise_wind(&mut self) {
        if self.theme != Theme::Cloudtops {
            return;
        }
        self.rules.clouds.wind = [(1, 0), (-1, 0), (0, 1), (0, -1)][self.rng.index(4)];
        for (room, r) in self.rooms.iter().enumerate() {
            let cells: Vec<(i32, i32)> =
                r.tiles().into_iter().filter(|t| self.map.tile(t.0, t.1) == Tile::Cloud).collect();
            if !cells.is_empty() {
                self.rules.clouds.banks.push(Bank { room, cells });
            }
        }
    }

    /// Hook in `tick_floor`: every other turn the clouds are a tile further.
    pub(super) fn drift_clouds(&mut self) {
        if self.rules.clouds.banks.is_empty() || !self.floor_turns.is_multiple_of(DRIFT_TURNS) {
            return;
        }
        let mut world = std::mem::take(&mut self.rules.clouds);
        let (dx, dy) = world.wind;
        for bank in &mut world.banks {
            let Some(room) = self.rooms.get(bank.room).copied() else { continue };
            for t in &bank.cells {
                if self.map.tile(t.0, t.1) == Tile::Cloud {
                    self.map.set(t.0, t.1, Tile::Floor);
                }
            }
            for t in &mut bank.cells {
                *t = (room.x + (t.0 - room.x + dx).rem_euclid(room.w), room.y + (t.1 - room.y + dy).rem_euclid(room.h));
                if room.contains(*t) && self.map.tile(t.0, t.1) == Tile::Floor {
                    self.map.set(t.0, t.1, Tile::Cloud);
                }
            }
        }
        self.rules.clouds = world;
        // Who acts next is told of by what the player sees now.
        self.update_fov();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloudtops(seed: u64) -> Game {
        let mut g = Game::new_themed(seed, Some(Theme::Cloudtops));
        g.enter_floor(3);
        g
    }

    fn turns(g: &mut Game, n: u32) {
        for _ in 0..n {
            g.floor_turns += 1;
            g.drift_clouds();
        }
    }

    #[test]
    fn every_cloud_drifts_the_same_way_and_comes_back_round() {
        for seed in 0..20 {
            let mut g = cloudtops(seed);
            let before = g.map.tiles_of(Tile::Cloud);
            assert!(!before.is_empty(), "seed {seed}");
            let (dx, dy) = g.rules.clouds.wind;
            assert_eq!(dx.abs() + dy.abs(), 1, "seed {seed}");
            turns(&mut g, 1);
            assert_eq!(g.map.tiles_of(Tile::Cloud), before, "seed {seed}: nothing moves on the first turn");
            turns(&mut g, 1);
            for t in &before {
                let next = (t.0 + dx, t.1 + dy);
                let room = g.rooms[g.room_at(*t).unwrap()];
                if room.contains(next) && g.map.tile(next.0, next.1) != Tile::Floor {
                    assert_eq!(g.map.tile(next.0, next.1), Tile::Cloud, "seed {seed}: {t:?}");
                }
                assert!(!room.contains(next) || g.map.tile(next.0, next.1) == Tile::Cloud, "seed {seed}: {t:?}");
            }
            // Once round a room's box, they are all where they were.
            let bank = g.rules.clouds.banks[0].clone();
            let room = g.rooms[bank.room];
            let round = if dx != 0 { room.w } else { room.h };
            turns(&mut g, 2 * round as u32);
            assert_eq!(g.rules.clouds.banks[0], bank, "seed {seed}");
        }
    }

    #[test]
    fn clouds_leave_everything_but_plain_floor_alone() {
        for seed in 0..20 {
            let mut g = cloudtops(seed);
            let others = |g: &Game| -> Vec<(i32, Tile)> {
                (0..g.map.width * g.map.height)
                    .map(|i| (i, g.map.tile(i % g.map.width, i / g.map.width)))
                    .filter(|(_, t)| !matches!(t, Tile::Floor | Tile::Cloud))
                    .collect()
            };
            let before = others(&g);
            for _ in 0..50 {
                turns(&mut g, 1);
                assert_eq!(others(&g), before, "seed {seed}");
                let out = |t: &(i32, i32)| g.room_at(*t).is_none_or(|r| Some(r) == g.stairs_room);
                assert!(!g.map.tiles_of(Tile::Cloud).iter().any(out), "seed {seed}: in a doorway or by the stairs");
            }
        }
    }

    #[test]
    fn a_cloud_hides_what_is_behind_it_and_is_not_remembered() {
        let mut g = Game::new(3);
        g.actors.truncate(1);
        let room = g.rooms[g.arrival_room.unwrap()];
        let row: Vec<(i32, i32)> = room.tiles().into_iter().filter(|t| t.1 == room.center().1).collect();
        g.actors[0].pos = row[0];
        g.update_fov();
        assert!(g.in_view(row[3]));
        for y in room.y..room.y + room.h {
            g.map.set(row[1].0, y, Tile::Cloud);
        }
        g.update_fov();
        assert!(!g.in_view(row[3]), "nobody sees past it");
        assert_eq!(g.known_tile(row[1]), Tile::Cloud, "it is there to see");
        assert!(g.crossing_note(row[1]).is_some());
        assert!(g.known_path(row[0], row[3]).is_some(), "anyone walks through");
        g.actors[0].pos = g.rooms.iter().map(|r| r.center()).max_by_key(|c| distance(*c, row[0])).unwrap();
        g.update_fov();
        assert_eq!(g.known_tile(row[1]), Tile::Floor, "it may be anywhere by now");
        assert_eq!(g.crossing_note(row[1]), None);
    }

    #[test]
    fn no_clouds_come_along_to_the_next_floor() {
        let mut g = cloudtops(1);
        g.theme = Theme::Halls;
        g.enter_floor_as(4, Way::Floor(Theme::Halls));
        assert!(g.rules.clouds.banks.is_empty());
        turns(&mut g, 4);
        assert!(g.map.tiles_of(Tile::Cloud).is_empty());
    }
}
