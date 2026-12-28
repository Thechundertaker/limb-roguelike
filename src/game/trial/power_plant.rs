//! The Power Plant: on a beat, lightning jumps from coil to coil along tiles
//! that light up a turn ahead. Each of its generators feeds the rooms nearest
//! to it, and stopping one ends the lightning there, and the light (Chig's
//! floor, Claude's numbers). Numbers are GUESS.

use super::super::boss_gimmicks::marks::Blow;
use super::super::*;
use crate::map::Moves;
use crate::mapgen::walk_distances_by;
use crate::theme::TrialFloor;

/// Turns from one jump to the next.
pub const BOLT_EVERY: u64 = 5;
/// How far lightning jumps between two coils.
const BOLT_FAR: i32 = 8;
/// How many tiles less far everyone sees where the light is out.
pub const OUTAGE_DARK: i32 = 4;
/// Who gets the blame.
pub(in crate::game) const COIL: &str = "power coil";

/// The generator that feeds a room.
pub type Feeds = Vec<(i32, i32)>;

/// How many steps off each tile of the map is, if it can be walked to.
type Steps = Vec<Option<i32>>;

impl Game {
    /// Share the rooms out among the generators, each to the nearest.
    pub(super) fn wire_rooms(&mut self) {
        let generators = self.map.tiles_of(Tile::MainMachine);
        let reach: Vec<((i32, i32), Steps)> = generators
            .iter()
            .map(|g| {
                // (It is solid: the way starts from beside it.)
                let beside = DIRECTIONS.iter().map(|d| (g.0 + d.0, g.1 + d.1)).find(|t| self.map.is_walkable(t.0, t.1));
                (*g, walk_distances_by(&self.map, Moves::ON_FOOT, beside.unwrap_or(*g)))
            })
            .collect();
        let feeds = |room: &Room| {
            let at = self.map.index(room.center());
            let far = |steps: &Steps| at.and_then(|i| steps[i]).unwrap_or(i32::MAX);
            reach.iter().min_by_key(|(g, steps)| (far(steps), *g)).map(|(g, _)| *g)
        };
        let fed: Option<Feeds> = self.rooms.iter().map(feeds).collect();
        self.rules.trial.floor.feeds = fed.unwrap_or_default();
    }

    /// Whether the generator that feeds a room still runs.
    fn has_power(&self, room: usize) -> bool {
        self.rules.trial.floor.feeds.get(room).is_some_and(|g| self.map.tile(g.0, g.1) == Tile::MainMachine)
    }

    /// How many tiles less far whoever is here sees for want of light.
    pub(in crate::game) fn outage_dark(&self, pos: (i32, i32)) -> i32 {
        let here = self.theme == Theme::Trial(TrialFloor::PowerPlant) && !self.rules.trial.floor.feeds.is_empty();
        let dark = here && self.room_at(pos).is_some_and(|r| !self.has_power(r));
        if dark {
            OUTAGE_DARK
        } else {
            0
        }
    }

    pub(super) fn bolts_wait(&self) -> u64 {
        BOLT_EVERY - self.floor_turns % BOLT_EVERY
    }

    /// The tiles the next jump hits: half of the ways between two coils that
    /// face each other, turn about.
    pub fn next_bolts(&self) -> Vec<(i32, i32)> {
        let turn = (self.floor_turns / BOLT_EVERY) as i32;
        self.bolts_of(turn)
    }

    fn bolts_of(&self, turn: i32) -> Vec<(i32, i32)> {
        let coils = self.map.tiles_of(Tile::PowerCoil);
        let live = |c: &(i32, i32)| {
            let room = (0..self.rooms.len()).find(|r| self.rooms[*r].distance_to(*c) <= 1);
            room.is_some_and(|r| self.has_power(r))
        };
        let mut hit = Vec::new();
        for c in coils.iter().filter(|c| live(c)) {
            for (n, (dx, dy)) in [(1, 0), (0, 1)].into_iter().enumerate() {
                if (c.0 / 2 + c.1 / 2 + n as i32 + turn) % 2 != 0 {
                    continue;
                }
                let way: Vec<(i32, i32)> = (1..=BOLT_FAR)
                    .map(|k| (c.0 + dx * k, c.1 + dy * k))
                    .take_while(|t| !self.map.is_solid(*t))
                    .collect();
                let end = (c.0 + dx * (way.len() as i32 + 1), c.1 + dy * (way.len() as i32 + 1));
                if coils.contains(&end) && live(&end) {
                    hit.extend(way);
                }
            }
        }
        hit.sort();
        hit.dedup();
        hit
    }

    pub(super) fn bolts_tick(&mut self) {
        if !self.machine_runs() || !self.floor_turns.is_multiple_of(BOLT_EVERY) {
            return;
        }
        // What was marked during the turn before this one.
        let tiles = self.bolts_of((self.floor_turns / BOLT_EVERY) as i32 - 1);
        if tiles.iter().any(|t| self.in_view(*t)) {
            self.message("Lightning jumps between the coils.".to_string());
        }
        let hit: Vec<u32> =
            self.actors.iter().filter(|a| !a.swallowed() && tiles.contains(&a.pos)).map(|a| a.id).collect();
        for id in hit {
            self.floor_hits(id, Blow::Breath, Some(Element::Lightning), COIL, "The lightning hits");
        }
    }
}
