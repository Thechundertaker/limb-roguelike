//! The Set Shop: every 30 turns each room is changed into a piece of another
//! kind of floor around whoever is in it (Chig's floor, Claude's numbers). No
//! tile changes under anyone, and every room can always be reached on foot.
//! It ends when the scene changer is stopped. Numbers are GUESS.

use super::super::*;
use crate::map::Moves;
use crate::mapgen::walk_distances_by;

/// Turns from one change to the next, and how far ahead the log warns.
pub const SCENE_TURNS: u64 = 30;
pub const SCENE_WARNING: u64 = 3;

/// What a room can be changed into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Scene {
    Bare,
    Jungle,
    Crypt,
    Lake,
    Foundry,
    Rift,
    Webs,
    TarPit,
}

/// How a scene is laid: patches of one tile over a share of the room, and
/// single things in others of its places, in percent.
struct Laid {
    patches: Option<(Tile, i32)>,
    singles: Option<(Tile, i32)>,
}

impl Scene {
    pub const SHOWN: [Scene; 7] =
        [Scene::Jungle, Scene::Crypt, Scene::Lake, Scene::Foundry, Scene::Rift, Scene::Webs, Scene::TarPit];

    fn name(self) -> &'static str {
        match self {
            Scene::Bare => "an empty room",
            Scene::Jungle => "a jungle",
            Scene::Crypt => "a crypt",
            Scene::Lake => "a lake shore",
            Scene::Foundry => "a foundry",
            Scene::Rift => "a cave with a rift in it",
            Scene::Webs => "a nest of webs",
            Scene::TarPit => "a tar pit",
        }
    }

    fn laid(self) -> Laid {
        let (patches, singles) = match self {
            Scene::Bare => (None, None),
            Scene::Jungle => (Some((Tile::Plants, 45)), Some((Tile::Tree, 6))),
            Scene::Crypt => (None, Some((Tile::Tomb, 12))),
            Scene::Lake => (Some((Tile::Deep, 30)), None),
            Scene::Foundry => (Some((Tile::Embers, 20)), None),
            Scene::Rift => (Some((Tile::Chasm, 20)), None),
            Scene::Webs => (None, Some((Tile::Web, 15))),
            Scene::TarPit => (Some((Tile::Tar, 30)), Some((Tile::Bone, 5))),
        };
        Laid { patches, singles }
    }
}

/// Whether a scene put this tile there.
fn is_scenery(tile: Tile) -> bool {
    matches!(
        tile,
        Tile::Plants
            | Tile::Trampled
            | Tile::Tree
            | Tile::Tomb
            | Tile::Deep
            | Tile::Shallow
            | Tile::Embers
            | Tile::Chasm
            | Tile::Web
            | Tile::Tar
            | Tile::Bone
    )
}

impl Game {
    /// Turns until the scenes change.
    pub(super) fn scene_wait(&self) -> u64 {
        SCENE_TURNS - self.floor_turns % SCENE_TURNS
    }

    /// The first scenes of a new floor.
    pub(super) fn set_scenes(&mut self) {
        self.rules.trial.floor.scenes = vec![Scene::Bare; self.rooms.len()];
        self.change_scenes();
    }

    pub(super) fn scenes_tick(&mut self) {
        if !self.machine_runs() {
            return;
        }
        if self.scene_wait() == SCENE_WARNING {
            self.message("Ropes creak overhead: the sets are about to shift.".to_string());
            self.cue_own(Sound::Place(Place::CoilsTense));
        } else if self.floor_turns.is_multiple_of(SCENE_TURNS) {
            self.change_scenes();
            let here = self.room_at(self.actors[0].pos).and_then(|r| self.rules.trial.floor.scenes.get(r));
            let what = here.map(|s| format!(" You're standing in {} now.", s.name())).unwrap_or_default();
            self.message(format!("The scenes change.{what}"));
            self.cue_own(Sound::Place(Place::CoilsShift));
            self.update_fov();
        }
    }

    /// Every room becomes something else than it was.
    fn change_scenes(&mut self) {
        for room in 0..self.rooms.len() {
            let was = self.rules.trial.floor.scenes.get(room).copied().unwrap_or(Scene::Bare);
            let others: Vec<Scene> = Scene::SHOWN.into_iter().filter(|s| *s != was).collect();
            let next = self.pick(&others);
            self.strike_scene(room);
            self.lay_scene(room, next.laid());
            let whole = self.all_in_reach();
            if !whole {
                self.strike_scene(room);
            }
            if let Some(s) = self.rules.trial.floor.scenes.get_mut(room) {
                *s = if whole { next } else { Scene::Bare };
            }
        }
        self.sweep_tiles(|map, p| map.tile(p.0, p.1).is_gap() || map.is_solid(p));
    }

    /// The tiles of a room that scenes are laid on: a step or more from its
    /// walls, doors and machines, with nobody there.
    fn stage(&self, room: usize) -> Vec<(i32, i32)> {
        let r = &self.rooms[room];
        let inside = |t: &(i32, i32)| (-1..=1).all(|dy| (-1..=1).all(|dx| r.contains((t.0 + dx, t.1 + dy))));
        let ours = |t: &(i32, i32)| {
            let tile = self.map.tile(t.0, t.1);
            tile == Tile::Floor || is_scenery(tile)
        };
        r.tiles().into_iter().filter(|t| inside(t) && ours(t) && !self.occupied(*t)).collect()
    }

    /// Clear a room.
    fn strike_scene(&mut self, room: usize) {
        for t in self.stage(room) {
            if self.map.tile(t.0, t.1) != Tile::Floor {
                self.change_tile(t, Tile::Floor);
            }
        }
    }

    fn lay_scene(&mut self, room: usize, laid: Laid) {
        let stage = self.stage(room);
        let share = |percent: i32| stage.len() * percent as usize / 100;
        if let Some((tile, percent)) = laid.patches {
            let mut left = share(percent);
            for _ in 0..20 {
                if left == 0 || stage.is_empty() {
                    break;
                }
                let (middle, reach) = (stage[self.rng.index(stage.len())], self.rng.range(1, 3));
                let round = |t: &(i32, i32)| (t.0 - middle.0).pow(2) + (t.1 - middle.1).pow(2) <= reach * reach + 1;
                for t in stage.iter().filter(|t| round(t)) {
                    if left > 0 && self.map.tile(t.0, t.1) == Tile::Floor {
                        self.change_tile(*t, tile);
                        left -= 1;
                    }
                }
            }
        }
        if let Some((tile, percent)) = laid.singles {
            let open = |g: &Game, t: (i32, i32)| {
                let near = |d: &(i32, i32)| g.map.tile(t.0 + d.0, t.1 + d.1) != tile;
                g.map.tile(t.0, t.1) == Tile::Floor && (tile == Tile::Web || DIRECTIONS.iter().all(near))
            };
            for t in self.shuffled(stage.clone()).into_iter().take(share(percent)) {
                if open(self, t) {
                    self.change_tile(t, tile);
                }
            }
        }
    }

    /// Whether everything a careful walker could stand on is reached that way.
    fn all_in_reach(&self) -> bool {
        let moves = Moves::ON_FOOT.wary();
        let steps = walk_distances_by(&self.map, moves, self.arrival);
        let held = |i: usize| self.map.holds((i as i32 % self.map.width, i as i32 / self.map.width), moves);
        (0..steps.len()).all(|i| steps[i].is_some() || !held(i))
    }
}
