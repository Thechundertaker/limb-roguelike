//! The Bramble Maze's rule (Chig, 2026-12-26): the creature that hunts alone
//! always knows where the player is, starts far off and comes for them from
//! their first turn. The player hears it roar, and the log says how near.
//! What is decided is Chig's; numbers marked GUESS are not.

use super::cues::{Nearness, Place, Sound};
use super::*;
use crate::mapgen;

/// Its roar is heard again after this many turns, or sooner when it has come
/// nearer. GUESS.
pub const ROAR_TURNS: u32 = 20;
/// How many steps off it still is for each of the words the log has for it,
/// the farthest first. GUESS.
const NEARNESS: [(Nearness, i32); 4] =
    [(Nearness::Far, 60), (Nearness::Nearing, 30), (Nearness::Near, 12), (Nearness::Close, 0)];

/// The Bramble Maze's state for the floor. Empty on other floors.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MazeWorld {
    /// The creature that hunts the player, by id.
    hunter: Option<u32>,
    /// How near it was at its last roar, and the turns since.
    heard: Option<(Nearness, u32)>,
}

impl Game {
    /// The room of `rooms` that is the longest walk from where the player
    /// arrives: where the maze's hunter starts.
    pub(super) fn longest_walk_to(&self, rooms: &[usize]) -> Option<usize> {
        let steps = mapgen::walk_distances(&self.map, self.arrival);
        let far = |r: &usize| self.map.index(self.rooms[*r].center()).and_then(|i| steps[i]);
        rooms.iter().copied().max_by_key(far)
    }

    /// Set the floor's loner on the player, if this is a Bramble Maze.
    pub(super) fn loose_hunter(&mut self, id: u32) {
        if self.theme != Theme::BrambleMaze {
            return;
        }
        self.rules.maze.hunter = Some(id);
        if let Some(i) = self.index_of(id) {
            // One that digs in or passes for gear waits for its prey. This one
            // goes to it.
            self.actors[i].rules.b2.buried = false;
            self.actors[i].rules.b2.disguise = None;
        }
    }

    /// Whether this is the maze's hunter, who needn't see the player to know
    /// where they are. Not once it is on their side.
    pub fn is_maze_hunter(&self, a: &Actor) -> bool {
        self.rules.maze.hunter == Some(a.id) && !a.allied()
    }

    /// Whether the player has heard the hunter of this floor roar.
    pub fn has_heard_hunter(&self) -> bool {
        self.rules.maze.heard.is_some()
    }

    /// Hook in `tick_floor`: the hunter roars on its first turn, whenever it
    /// has come nearer, and every so often. Not while the player sees it.
    pub(super) fn roar_tick(&mut self) {
        let Some(idx) = self.rules.maze.hunter.and_then(|id| self.index_of(id)) else { return };
        if !self.is_maze_hunter(&self.actors[idx]) || self.in_view(self.actors[idx].pos) {
            return;
        }
        let near = self.nearness(idx);
        let since = self.rules.maze.heard.map_or(0, |(_, turns)| turns + 1);
        let news = match self.rules.maze.heard {
            None => true,
            Some((last, _)) => near > last || since >= ROAR_TURNS,
        };
        if !news {
            self.rules.maze.heard = self.rules.maze.heard.map(|(last, _)| (last, since));
            return;
        }
        self.rules.maze.heard = Some((near, 0));
        let line = match near {
            Nearness::Far => "Something roars, far off in the maze.",
            Nearness::Nearing => "Something roars in the maze. It has your scent.",
            Nearness::Near => "Something roars, not far off now.",
            Nearness::Close => "Something roars just behind the hedges!",
        };
        self.message(line.to_string());
        self.cue_own(Sound::Place(Place::MazeRoar(near)));
    }

    /// How near the actor at `idx` is to the player, by the way it would walk.
    fn nearness(&self, idx: usize) -> Nearness {
        let steps = mapgen::walk_distances_by(&self.map, self.moves(&self.actors[idx]), self.actors[idx].pos);
        let away = self.map.index(self.player().pos).and_then(|i| steps[i]).unwrap_or(i32::MAX);
        NEARNESS.iter().find(|(_, from)| away > *from).map_or(Nearness::Close, |(near, _)| *near)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{par_seeds, sturdy_player};

    fn maze(seed: u64, depth: u32) -> Game {
        let mut g = Game::new_themed(seed, Some(Theme::BrambleMaze));
        g.enter_floor(depth);
        g
    }

    fn hunter(g: &Game) -> usize {
        g.rules.maze.hunter.and_then(|id| g.index_of(id)).expect("a hunter")
    }

    fn steps_away(g: &Game) -> i32 {
        let steps = mapgen::walk_distances(&g.map, g.actors[hunter(g)].pos);
        steps[g.map.index(g.player().pos).unwrap()].unwrap()
    }

    #[test]
    fn the_loner_is_the_hunter_and_starts_far_away() {
        for seed in 0..20 {
            let g = maze(seed, 3 + seed as u32 % 5);
            let i = hunter(&g);
            assert_eq!(g.actors[i].role, Some(Role::Loner), "seed {seed}");
            assert!(!g.actors[i].rules.b2.buried, "seed {seed}");
            assert!(steps_away(&g) > 30, "seed {seed}: {} steps away", steps_away(&g));
        }
    }

    /// It crosses the maze whatever its temper, its mind and the odds.
    #[test]
    fn slow_the_hunter_finds_a_player_who_stands_still() {
        let met = par_seeds(0..40, |seed| {
            let mut g = maze(seed, 3 + seed as u32 % 5);
            let id = g.rules.maze.hunter.unwrap();
            g.actors.retain(|a| a.is_player() || a.id == id);
            sturdy_player(&mut g);
            let from = steps_away(&g);
            for turn in 0..400 {
                g.player_act(Action::Wait);
                if g.index_of(id).is_none_or(|i| distance(g.actors[i].pos, g.player().pos) <= 6) {
                    return Some((from, turn));
                }
            }
            None
        });
        assert!(met.iter().all(Option::is_some), "{met:?}");
    }

    #[test]
    fn it_is_no_hunter_once_it_is_dead_or_on_another_floor() {
        let mut g = maze(2, 3);
        let i = hunter(&g);
        g.actors.remove(i);
        let lines = g.log.len();
        for _ in 0..50 {
            g.roar_tick();
        }
        assert_eq!(g.log.len(), lines, "nothing roars");
        g.enter_floor_as(4, Way::Floor(Theme::Halls));
        assert_eq!(g.rules.maze.hunter, None);
    }

    #[test]
    fn it_roars_at_once_then_as_it_comes_nearer_and_every_so_often() {
        let mut g = maze(4, 3);
        let roars = |g: &Game| g.log.iter().filter(|l| l.contains("roars")).count();
        g.cues.clear();
        g.roar_tick();
        assert_eq!(roars(&g), 1);
        assert!(g.has_heard_hunter());
        let (first, _) = g.rules.maze.heard.unwrap();
        assert!(first < Nearness::Near);
        assert_eq!(g.cues[0].sound, Sound::Place(Place::MazeRoar(first)));
        for _ in 0..ROAR_TURNS - 1 {
            g.roar_tick();
        }
        assert_eq!(roars(&g), 1, "not again so soon");
        g.roar_tick();
        assert_eq!(roars(&g), 2);
        // Out of sight, a few steps off: it says so at once.
        let i = hunter(&g);
        let from = mapgen::walk_distances(&g.map, g.player().pos);
        let w = g.map.width;
        let near = (0..from.len() as i32)
            .filter(|n| from[*n as usize].is_some_and(|d| (5..=12).contains(&d)))
            .map(|n| (n % w, n / w))
            .find(|t| !g.in_view(*t));
        g.actors[i].pos = near.expect("a tile behind a hedge");
        g.roar_tick();
        assert_eq!(g.rules.maze.heard, Some((Nearness::Close, 0)));
        assert_eq!(roars(&g), 3);
        // In plain sight it needs no telling.
        let beside = DIRECTIONS.map(|d| (g.player().pos.0 + d.0, g.player().pos.1 + d.1));
        g.actors[i].pos = beside.into_iter().find(|t| g.in_view(*t)).unwrap();
        for _ in 0..50 {
            g.roar_tick();
        }
        assert_eq!(roars(&g), 3);
    }

    #[test]
    fn the_other_creatures_let_it_pass() {
        let mut g = maze(6, 3);
        let i = hunter(&g);
        let other = (1..g.actors.len()).find(|o| *o != i).unwrap();
        assert!(g.overlooks(other, i));
        g.actors[other].rules.t3.stitched_by = Some(PLAYER_ID);
        assert!(!g.overlooks(other, i), "but the player's allies don't");
    }

    #[test]
    fn an_ally_hunts_nobody() {
        let mut g = maze(5, 3);
        let i = hunter(&g);
        assert!(g.is_maze_hunter(&g.actors[i]));
        g.actors[i].rules.t3.stitched_by = Some(PLAYER_ID);
        assert!(!g.is_maze_hunter(&g.actors[i]));
    }
}
