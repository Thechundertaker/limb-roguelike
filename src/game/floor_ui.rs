//! Read-only questions the screens ask about a floor, answered from what
//! the player knows (the field of view and the explored tiles) rather
//! than from the real state, so the UI cannot show what is hidden.

use super::alien_fights::Stop;
use super::*;

/// What the player knows about the floor's stairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StairsState {
    /// Locked: this many guardian seals are left on the floor.
    Sealed(usize),
    /// Shut until the boss is dead.
    Boss,
    /// Shut while this main machine runs (`trial`).
    Machine(&'static str),
    /// Shut until the guardian of Guardian Works is dead.
    Guardian,
    Open,
}

/// The log line for stepping onto the stairs. `ways`: what they lead to, if
/// there is something to pick from. `stop`: the stop they lead to instead.
fn stairs_hint(state: StairsState, ways: Option<[Way; 2]>, stop: Option<Stop>) -> String {
    match (state, ways) {
        (StairsState::Open, _) if stop.is_some() => "Stairs down, and only one way. Press > to look.".to_string(),
        (StairsState::Open, Some([Way::Boss(_), _])) => {
            "Stairs down. Press > to choose between two bosses.".to_string()
        }
        (StairsState::Open, Some(_)) => "Stairs down. Press > to choose between two floors.".to_string(),
        (StairsState::Open, None) => "Stairs down. Press > to descend.".to_string(),
        (StairsState::Boss, _) => "Stairs down, shut until the boss is dead.".to_string(),
        (StairsState::Machine(what), _) => format!("Stairs down, shut while the {what} runs."),
        (StairsState::Guardian, _) => "Stairs down, shut until the unfinished guardian is dead.".to_string(),
        (StairsState::Sealed(1), _) => "Stairs down, sealed: 1 seal left on this floor.".to_string(),
        (StairsState::Sealed(n), _) => format!("Stairs down, sealed: {n} seals left on this floor."),
    }
}

impl Game {
    /// What to tell the player who steps onto the stairs.
    pub(super) fn stairs_line(&self) -> String {
        stairs_hint(self.stairs_lock(), self.ways_below(), self.next_stop())
    }

    /// What keeps the floor's stairs shut, if anything.
    fn stairs_lock(&self) -> StairsState {
        match self.seals() {
            _ if self.boss_lives() => StairsState::Boss,
            0 => match self.running_machine() {
                Some(what) => StairsState::Machine(what),
                None if self.unfinished_guardian_lives() => StairsState::Guardian,
                None => StairsState::Open,
            },
            n => StairsState::Sealed(n),
        }
    }

    /// The stairs' state, once the player has seen them. On a generated
    /// floor that is from the first turn, since the stairs show
    /// themselves (`floors::STAIRS_VISION`); None only where there are no
    /// stairs (the arena).
    pub fn stairs_state(&self) -> Option<StairsState> {
        let stairs = self.stairs.filter(|s| self.has_explored(*s))?;
        debug_assert_eq!(self.map.tile(stairs.0, stairs.1), Tile::Stairs);
        Some(self.stairs_lock())
    }

    /// The creature on a tile, if that tile is shown as in view (by the
    /// player's own eyes or by the stairs): the creature the map draws
    /// there and the hover panel describes. The player is always found.
    /// Not for aiming: ask `player_sees` or `visible_enemies` for that.
    pub fn seen_actor_at(&self, pos: (i32, i32)) -> Option<&Actor> {
        // creature batch 2: buried creatures and mimics can't be seen.
        self.actor_at(pos).filter(|a| a.is_player() || (self.in_view(a.pos) && !self.out_of_sight(a)))
    }

    /// Ids of the creatures next to the player that the player can see
    /// with their own eyes.
    pub fn seen_adjacent_enemies(&self) -> Vec<u32> {
        // creature batch 2 (rulesa): inside a worm, only the worm.
        if let Some(w) = self.player_swallower() {
            return vec![w];
        }
        let me = self.player().pos;
        self.actors
            .iter()
            .filter(|a| {
                !a.is_player()
                    && !a.swallowed()
                    && distance(a.pos, me) == 1
                    && self.player_sees(a.pos)
                    && !self.is_hidden(a)
            })
            .map(|a| a.id)
            .collect()
    }

    /// Like `path_by` for the player, but only over explored tiles, and only
    /// creatures in view block it: a clicked walk must not find its way
    /// through corridors the player has never seen, or bend round a
    /// creature the player cannot see. An ally doesn't: a step onto one swaps
    /// places, or one in a cell's doorway would shut the player in. It goes
    /// round embers, unless it ends or starts on some.
    pub fn known_path(&self, from: (i32, i32), to: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        let ways = self.ways(0);
        let over = ways.wary && (self.map.is_embers(from) || self.map.is_embers(to));
        self.known_path_by(ways, from, to).or_else(|| over.then(|| self.known_path_by(ways.bold(), from, to)).flatten())
    }

    fn known_path_by(&self, moves: Moves, from: (i32, i32), to: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        let open = |p: (i32, i32)| {
            self.has_explored(p) && self.known_tile(p).holds(if p == to { moves.bold() } else { moves })
        };
        if from == to || !open(to) || !self.map.in_bounds(from.0, from.1) {
            return None;
        }
        let w = self.map.width;
        let idx = |p: (i32, i32)| (p.1 * w + p.0) as usize;
        let mut came_from: Vec<Option<(i32, i32)>> = vec![None; (w * self.map.height) as usize];
        let mut queue = VecDeque::from([from]);
        came_from[idx(from)] = Some(from);
        while let Some(cur) = queue.pop_front() {
            if cur == to {
                let mut path = vec![to];
                let mut step = to;
                while let Some(prev) = came_from[idx(step)] {
                    if prev == from {
                        break;
                    }
                    path.push(prev);
                    step = prev;
                }
                path.reverse();
                return Some(path);
            }
            for (dx, dy) in DIRECTIONS {
                let next = (cur.0 + dx, cur.1 + dy);
                if !open(next) || came_from[idx(next)].is_some() {
                    continue;
                }
                if next != to && self.seen_actor_at(next).is_some_and(|a| !a.allied()) {
                    continue;
                }
                came_from[idx(next)] = Some(cur);
                queue.push_back(next);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stairs_hint_counts_seals() {
        assert_eq!(stairs_hint(StairsState::Open, None, None), "Stairs down. Press > to descend.");
        let floors = Some([Way::Floor(Theme::Halls), Way::Floor(Theme::Caves)]);
        let bosses = Some([Way::Boss(0), Way::Boss(1)]);
        assert_eq!(stairs_hint(StairsState::Open, floors, None), "Stairs down. Press > to choose between two floors.");
        assert_eq!(stairs_hint(StairsState::Open, bosses, None), "Stairs down. Press > to choose between two bosses.");
        assert_eq!(stairs_hint(StairsState::Boss, floors, None), "Stairs down, shut until the boss is dead.");
        assert_eq!(
            stairs_hint(StairsState::Sealed(1), floors, None),
            "Stairs down, sealed: 1 seal left on this floor."
        );
        assert_eq!(stairs_hint(StairsState::Sealed(3), None, None), "Stairs down, sealed: 3 seals left on this floor.");
        let stop = Some(Stop::TheProof);
        assert_eq!(stairs_hint(StairsState::Open, None, stop), "Stairs down, and only one way. Press > to look.");
    }

    #[test]
    fn stairs_are_known_from_the_first_turn() {
        // The arena has no stairs to know about.
        assert_eq!(Game::arena(5).stairs_state(), None);
        let mut g = Game::new(5);
        let stairs = g.stairs.expect("a generated floor has stairs");
        assert!(!g.player_sees(stairs), "the stairs are in the farthest room");
        assert!(g.has_explored(stairs), "but they show themselves");
        assert_eq!(g.stairs_state(), Some(StairsState::Sealed(g.seals())));
        // With every seal gone the stairs are open.
        for a in g.actors.iter_mut() {
            let seals: Vec<PartId> = a.body.parts.iter().filter(|p| p.is_seal()).map(|p| p.id).collect();
            for id in seals {
                a.body.sever(id);
            }
        }
        assert_eq!(g.seals(), 0);
        assert_eq!(g.stairs_state(), Some(StairsState::Open));
    }

    #[test]
    fn creatures_out_of_view_are_not_found() {
        let g = Game::new(5);
        let me = g.player().pos;
        assert!(g.seen_actor_at(me).is_some_and(|a| a.is_player()));
        let hidden = g.actors.iter().find(|a| !a.is_player() && !g.in_view(a.pos)).expect("someone out of view");
        assert!(g.actor_at(hidden.pos).is_some());
        assert!(g.seen_actor_at(hidden.pos).is_none());
    }

    #[test]
    fn known_path_stays_on_explored_tiles() {
        let g = Game::new(5);
        let me = g.player().pos;
        // The stairs are reachable on the real map and known from the
        // start, but the way to them is not yet explored.
        let stairs = g.stairs.unwrap();
        assert!(g.has_explored(stairs));
        assert!(g.path(me, stairs).is_some());
        assert_eq!(g.known_path(me, stairs), None);
        // Any explored floor tile in the start room can be walked to, and
        // the way there only uses explored tiles.
        let room = g.rooms[g.arrival_room.unwrap()];
        let far = room
            .tiles()
            .into_iter()
            .filter(|t| g.has_explored(*t) && g.map.is_walkable(t.0, t.1))
            .max_by_key(|t| distance(me, *t))
            .unwrap();
        let path = g.known_path(me, far).expect("a way across the start room");
        assert_eq!(path.last(), Some(&far));
        assert!(path.iter().all(|t| g.has_explored(*t)));
        assert_eq!(path.len() as i32, distance(me, far), "a room is open floor: the path is straight");
    }

    #[test]
    fn known_path_works_in_the_arena() {
        // The arena counts as explored everywhere.
        let g = Game::arena(1);
        let me = g.player().pos;
        let to = (me.0 + 4, me.1 + 2);
        assert_eq!(g.known_path(me, to).map(|p| p.len()), g.path(me, to).map(|p| p.len()));
    }

    #[test]
    fn stepping_onto_the_stairs_says_so() {
        let mut g = Game::new(5);
        let stairs = g.stairs.unwrap();
        // Stand the player beside the stairs, with nobody else about.
        g.actors.truncate(1);
        let beside = DIRECTIONS
            .iter()
            .map(|d| (stairs.0 + d.0, stairs.1 + d.1))
            .find(|p| g.map.tile(p.0, p.1) == Tile::Floor)
            .expect("floor beside the stairs");
        g.actors[0].pos = beside;
        g.player_act(Action::Move(stairs.0 - beside.0, stairs.1 - beside.1));
        assert!(g.on_stairs());
        assert!(g.log.iter().any(|m| m == "Stairs down. Press > to choose between two floors."), "{:?}", g.log);
    }
}
