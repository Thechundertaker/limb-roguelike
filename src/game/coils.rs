//! The Coils' rule (Chig, 2026-12-26): every 40 turns about a third of the
//! ways between rooms close and others open, with a warning in the log. Every
//! room can always be reached, and no way closes on anyone.
//! What is decided is Chig's; numbers marked GUESS are not.

use super::cues::{Place, Sound};
use super::*;
use crate::mapgen::Door;

/// The coils shift every this many turns (Chig).
pub const SHIFT_TURNS: u64 = 40;
/// The log warns this many turns ahead (Chig).
pub const WARNING_TURNS: u64 = 3;
/// One in this many of the open ways closes (Chig: about a third).
const SHIFT_SHARE: usize = 3;

/// A way between two rooms, and whether it is open now.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Passage {
    a: usize,
    b: usize,
    tiles: Vec<(i32, i32)>,
    open: bool,
    /// It never closes: it was there from the start, and leads to the arrival,
    /// the stairs or a special room.
    stays: bool,
}

/// The Coils' state for the floor. Empty on other floors.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CoilWorld {
    ways: Vec<Passage>,
    /// How many are open between two shifts, unless someone stood in one that
    /// should have closed.
    open: usize,
}

impl Game {
    /// Take note of a new floor's ways, open and `shut`, once its special
    /// rooms are chosen.
    pub(super) fn lay_coils(&mut self, doors: &[Door], shut: &[Door]) {
        if self.theme != Theme::Coils {
            return;
        }
        let special = |d: &Door| self.special.iter().any(|s| [d.a, d.b].contains(&s.room));
        let ends = |d: &Door| [self.arrival_room, self.stairs_room].iter().any(|r| [Some(d.a), Some(d.b)].contains(r));
        let way = |d: &Door, open: bool| Passage {
            a: d.a,
            b: d.b,
            tiles: d.tiles.clone(),
            open,
            stays: open && (special(d) || ends(d)),
        };
        let mut ways: Vec<Passage> = doors.iter().map(|d| way(d, true)).collect();
        // A special room has one way in and no more.
        ways.extend(shut.iter().filter(|d| !special(d)).map(|d| way(d, false)));
        self.rules.coils = CoilWorld { ways, open: doors.len() };
    }

    /// Hook in `tick_floor`: the warning, and the shift it is of.
    pub(super) fn coils_tick(&mut self) {
        if self.rules.coils.ways.is_empty() {
            return;
        }
        let turn = self.floor_turns % SHIFT_TURNS;
        if turn == SHIFT_TURNS - WARNING_TURNS {
            self.message("The coils tense: the walls are about to move.".to_string());
            self.cue_own(Sound::Place(Place::CoilsTense));
        } else if turn == 0 {
            self.shift_coils();
        }
    }

    fn shift_coils(&mut self) {
        let mut world = std::mem::take(&mut self.rules.coils);
        let order = self.shuffled((0..world.ways.len()).collect());
        let closed: Vec<usize> = order.iter().copied().filter(|i| !world.ways[*i].open).collect();
        let changing = world.ways.iter().filter(|w| w.open).count().div_ceil(SHIFT_SHARE).min(closed.len());
        let may_close: Vec<usize> =
            order.into_iter().filter(|i| world.ways[*i].open && !world.ways[*i].stays).collect();
        for i in &closed[..changing] {
            self.turn_way(&mut world.ways[*i], true);
        }
        // One that just opened goes again if no other can.
        for i in may_close.into_iter().chain(closed[..changing].iter().copied()) {
            if world.ways.iter().filter(|w| w.open).count() <= world.open {
                break;
            }
            let free = !world.ways[i].tiles.iter().any(|t| self.occupied(*t));
            if free && joined_without(&world.ways, i, self.rooms.len()) {
                self.turn_way(&mut world.ways[i], false);
            }
        }
        self.rules.coils = world;
        self.sweep_tiles(|map, p| map.tile(p.0, p.1) == Tile::Coil);
        self.update_fov();
        self.message("The coils shift. Some ways close, and others open.".to_string());
        self.cue_own(Sound::Place(Place::CoilsShift));
    }

    /// Open a way, or close it.
    fn turn_way(&mut self, way: &mut Passage, open: bool) {
        way.open = open;
        for t in &way.tiles {
            self.change_tile(*t, if open { Tile::Floor } else { Tile::Coil });
        }
    }
}

/// Whether the open ways still join all the rooms with the way `gone` shut.
fn joined_without(ways: &[Passage], gone: usize, rooms: usize) -> bool {
    let mut reached = vec![false; rooms];
    let mut todo = vec![0];
    while let Some(r) = todo.pop() {
        if std::mem::replace(&mut reached[r], true) {
            continue;
        }
        let open = ways.iter().enumerate().filter(|(i, w)| w.open && *i != gone).map(|(_, w)| w);
        todo.extend(open.filter(|w| w.a == r || w.b == r).map(|w| if w.a == r { w.b } else { w.a }));
    }
    reached.into_iter().all(|r| r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::par_seeds;

    fn coils(seed: u64) -> Game {
        let mut g = Game::new_themed(seed, Some(Theme::Coils));
        g.enter_floor(3 + seed as u32 % 4);
        g
    }

    fn open(g: &Game) -> Vec<bool> {
        g.rules.coils.ways.iter().map(|w| w.open).collect()
    }

    fn turns(g: &mut Game, n: u64) {
        for _ in 0..n {
            g.floor_turns += 1;
            g.coils_tick();
        }
    }

    #[test]
    fn a_shift_closes_about_a_third_and_every_room_stays_in_reach() {
        let changed = par_seeds(0..60, |seed| {
            let mut g = coils(seed);
            g.actors.truncate(1);
            let (mut closed, mut were_open) = (0, 0);
            for shift in 0..6 {
                let what = format!("seed {seed} shift {shift}");
                let before = open(&g);
                turns(&mut g, SHIFT_TURNS);
                let after = open(&g);
                let count = |v: &[bool]| v.iter().filter(|o| **o).count();
                assert_eq!(count(&after), g.rules.coils.open, "{what}: as many ways as before");
                closed += before.iter().zip(&after).filter(|(b, a)| **b && !**a).count();
                were_open += count(&before);
                for w in &g.rules.coils.ways {
                    let want = if w.open { Tile::Floor } else { Tile::Coil };
                    assert!(w.tiles.iter().all(|t| g.map.tile(t.0, t.1) == want), "{what}");
                    assert!(!w.stays || w.open, "{what}: a way that stays has closed");
                }
                let steps = crate::mapgen::walk_distances(&g.map, g.arrival);
                for r in &g.rooms {
                    assert!(steps[g.map.index(r.center()).unwrap()].is_some(), "{what}: a room is cut off");
                }
            }
            (closed, were_open)
        });
        let (closed, were_open) = changed.iter().fold((0, 0), |sum, n| (sum.0 + n.0, sum.1 + n.1));
        let share = closed as f64 / were_open as f64;
        assert!((0.2..0.4).contains(&share), "{share:.2} of the open ways close");
    }

    #[test]
    fn the_first_ways_to_the_arrival_the_stairs_and_special_rooms_stay() {
        for seed in 0..30 {
            let mut g = coils(seed);
            let special = |g: &Game, r: usize| g.special.iter().any(|s| s.room == r);
            let ends = [g.arrival_room.unwrap(), g.stairs_room.unwrap()];
            for w in &g.rules.coils.ways {
                let to_special = special(&g, w.a) || special(&g, w.b);
                let kept = to_special || ends.contains(&w.a) || ends.contains(&w.b);
                assert_eq!(w.stays, w.open && kept, "seed {seed}");
                assert!(w.open || !to_special, "seed {seed}: no second way in");
            }
            let first: Vec<usize> = (0..g.rules.coils.ways.len()).filter(|i| g.rules.coils.ways[*i].stays).collect();
            turns(&mut g, 5 * SHIFT_TURNS);
            assert!(first.iter().all(|i| g.rules.coils.ways[*i].open), "seed {seed}");
        }
    }

    #[test]
    fn the_log_warns_three_turns_ahead() {
        let mut g = coils(1);
        let told = |g: &Game, what: &str| g.log.iter().any(|l| l.contains(what));
        turns(&mut g, 36);
        assert!(!told(&g, "coils tense"));
        turns(&mut g, 1);
        assert!(told(&g, "coils tense"));
        assert!(g.cues.iter().any(|c| c.sound == Sound::Place(Place::CoilsTense)));
        turns(&mut g, 2);
        assert!(!told(&g, "coils shift"));
        turns(&mut g, 1);
        assert!(told(&g, "coils shift"));
        assert!(g.cues.iter().any(|c| c.sound == Sound::Place(Place::CoilsShift)));
    }

    #[test]
    fn no_way_closes_on_anyone() {
        for seed in 0..20 {
            let mut g = coils(seed);
            g.actors.truncate(1);
            let doorway = g.rules.coils.ways.iter().find(|w| w.open && !w.stays).map(|w| w.tiles[0]);
            let Some(at) = doorway else { continue };
            g.actors[0].pos = at;
            for _ in 0..5 {
                turns(&mut g, SHIFT_TURNS);
                assert_eq!(g.map.tile(at.0, at.1), Tile::Floor, "seed {seed}");
            }
        }
    }

    /// What lies in a way that closes is not lost, and a change out of sight
    /// is not given away: neither on the map nor by a clicked walk.
    #[test]
    fn a_closed_way_keeps_nothing_and_is_remembered_open() {
        let mut found = 0;
        for seed in 0..20 {
            let mut g = coils(seed);
            g.actors.truncate(1);
            g.explored.fill(true);
            let rock = g.floor_gear[0].1.clone();
            g.floor_gear.clear();
            for w in &g.rules.coils.ways {
                g.floor_gear.extend(w.tiles.iter().filter(|_| w.open).map(|t| (*t, rock.clone())));
            }
            let lying = g.floor_gear.len();
            let before = open(&g);
            turns(&mut g, SHIFT_TURNS);
            assert_eq!(g.floor_gear.len(), lying, "seed {seed}");
            assert!(g.floor_gear.iter().all(|(p, _)| g.map.is_walkable(p.0, p.1)), "seed {seed}");
            let closed = (0..before.len()).find(|i| before[*i] && !g.rules.coils.ways[*i].open);
            let Some(way) = closed.map(|i| g.rules.coils.ways[i].clone()) else { continue };
            let t = way.tiles[0];
            if g.in_view(t) {
                continue;
            }
            found += 1;
            assert_eq!(g.known_tile(t), Tile::Floor, "seed {seed}: still thought open");
            let near = g.rooms[way.a].tiles().into_iter().min_by_key(|p| distance(*p, t)).unwrap();
            assert!(g.known_path(near, t).is_some(), "seed {seed}");
            g.actors[0].pos = near;
            g.update_fov();
            assert!(g.in_view(t), "seed {seed}");
            assert_eq!(g.known_tile(t), Tile::Coil, "seed {seed}: now they know");
            assert_eq!(g.known_path(near, t), None, "seed {seed}");
        }
        assert!(found > 5, "{found}");
    }

    #[test]
    fn a_shift_carries_on_after_loading() {
        let mut g = coils(3);
        turns(&mut g, SHIFT_TURNS + 5);
        let bytes = rmp_serde::to_vec_named(&g.rules.coils).unwrap();
        let again: CoilWorld = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!((again.ways, again.open), (g.rules.coils.ways.clone(), g.rules.coils.open));
    }
}
