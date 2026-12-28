//! Receiving: belts that carry whoever and whatever is on them, and the crates
//! that come in on them. Each opens when the player comes near, and something
//! gets out. Where that comes from is never told (Chig). Numbers are GUESS.

use super::super::*;
use crate::map::Heading;

/// Belts move on by a tile every this many turns. (Every turn, and nobody of
/// ordinary speed would ever get along one the wrong way.)
pub const BELT_EVERY: u64 = 2;

/// How near the player has to come for a crate to open.
pub const CRATE_NEAR: i32 = 2;
/// Turns from one crate coming in to the next, and how many closed ones there
/// are at most.
pub const CRATE_EVERY: u64 = 15;
const CRATES_MOST: usize = 10;
/// One in this many belt tiles starts with a crate on it, up to some.
const TILES_A_CRATE: usize = 9;
const CRATES_AT_FIRST: usize = 6;

/// A closed crate, and the tile it stands on.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Crate {
    pub at: (i32, i32),
    pub under: Tile,
}

fn after(at: (i32, i32), heading: Heading) -> (i32, i32) {
    let (dx, dy) = heading.step();
    (at.0 + dx, at.1 + dy)
}

impl Game {
    /// Put the first crates on the belts of a new floor.
    pub(super) fn load_belts(&mut self) {
        let belts = self.belt_tiles();
        for _ in 0..(belts.len() / TILES_A_CRATE).min(CRATES_AT_FIRST) {
            let (at, _) = belts[self.rng.index(belts.len())];
            self.set_crate(at);
        }
    }

    /// Every belt tile without a crate on it, and where it runs to.
    fn belt_tiles(&self) -> Vec<((i32, i32), Heading)> {
        Heading::ALL
            .into_iter()
            .flat_map(|h| self.map.tiles_of(Tile::Belt(h)).into_iter().map(move |t| (t, h)))
            .collect()
    }

    /// The belt under a tile, whether or not a crate stands on it.
    fn belt_at(&self, at: (i32, i32)) -> Option<Heading> {
        let crate_here = self.rules.trial.floor.crates.iter().find(|c| c.at == at);
        match crate_here.map_or_else(|| self.map.tile(at.0, at.1), |c| c.under) {
            Tile::Belt(heading) => Some(heading),
            _ => None,
        }
    }

    /// A crate appears on a tile, unless someone or something is there.
    fn set_crate(&mut self, at: (i32, i32)) {
        let under = self.map.tile(at.0, at.1);
        if under == Tile::Crate || self.occupied(at) || distance(at, self.actors[0].pos) <= CRATE_NEAR {
            return;
        }
        self.change_tile(at, Tile::Crate);
        self.rules.trial.floor.crates.push(Crate { at, under });
    }

    pub(super) fn belts_tick(&mut self) {
        if self.machine_runs() {
            if self.floor_turns.is_multiple_of(BELT_EVERY) {
                self.run_belts();
            }
            if self.floor_turns.is_multiple_of(CRATE_EVERY) && self.rules.trial.floor.crates.len() < CRATES_MOST {
                self.bring_crate();
            }
        }
        self.open_crates();
    }

    /// Move everything on the belts a tile on, the front of each belt first.
    fn run_belts(&mut self) {
        let mut riders: Vec<((i32, i32), Heading)> = self
            .actors
            .iter()
            .map(|a| a.pos)
            .chain(self.rules.trial.floor.crates.iter().map(|c| c.at))
            .chain(self.lying_tiles())
            .filter_map(|at| self.belt_at(at).map(|h| (at, h)))
            .collect();
        riders.sort_by_key(|((x, y), h)| (-(x * h.step().0 + y * h.step().1), *x, *y));
        riders.dedup();
        let me = self.actors[0].pos;
        for (at, heading) in riders {
            let to = after(at, heading);
            if self.map.tile(at.0, at.1) == Tile::Crate {
                self.carry_crate(at, to);
                continue;
            }
            if let Some(i) = self.actors.iter().position(|a| a.pos == at && !a.swallowed()) {
                self.carry(i, to);
            }
            // Things lie where they are once the belt ends at a wall.
            if !self.map.is_solid(to) {
                self.move_lying(at, to);
            }
        }
        if self.actors[0].pos != me {
            self.gather_mulch();
            self.update_fov();
        }
    }

    /// Tiles with something lying on them.
    fn lying_tiles(&self) -> Vec<(i32, i32)> {
        let parts = self.floor.iter().map(|x| x.0).chain(self.floor_gear.iter().map(|x| x.0));
        parts.chain(self.floor_consumables.iter().map(|x| x.0)).chain(self.mulch_piles.iter().map(|x| x.0)).collect()
    }

    /// The belt takes the actor at `idx` along, unless it flies, something has
    /// hold of it, or there is no room.
    fn carry(&mut self, idx: usize, to: (i32, i32)) {
        let a = &self.actors[idx];
        let holds = self.actors.iter().any(|o| o.rules.grab.held.iter().any(|g| g.by == a.id));
        let stays = self.moves(a).flies || holds || !a.rules.grab.held.is_empty() || a.rules.webbed.is_some();
        if stays || !self.can_stand(idx, to) || self.occupied(to) || !self.may_enter(idx, to) {
            return;
        }
        self.actors[idx].pos = to;
    }

    fn carry_crate(&mut self, at: (i32, i32), to: (i32, i32)) {
        let under = self.map.tile(to.0, to.1);
        if !matches!(under, Tile::Belt(_)) || self.occupied(to) {
            return;
        }
        let Some(i) = self.rules.trial.floor.crates.iter().position(|c| c.at == at) else { return };
        let was = std::mem::replace(&mut self.rules.trial.floor.crates[i], Crate { at: to, under });
        // Remembered crates have moved on by the time the player is back.
        self.map.set(at.0, at.1, was.under);
        self.map.set(to.0, to.1, Tile::Crate);
        // What lies there is under it now, and comes along.
        self.move_lying(to, at);
    }

    /// One more crate at the head of a belt.
    fn bring_crate(&mut self) {
        let heads: Vec<(i32, i32)> = self
            .belt_tiles()
            .into_iter()
            .filter(|(at, h)| {
                let (dx, dy) = h.step();
                self.belt_at((at.0 - dx, at.1 - dy)) != Some(*h) && !self.in_view(*at)
            })
            .map(|(at, _)| at)
            .collect();
        if !heads.is_empty() {
            let at = self.pick(&heads);
            self.set_crate(at);
        }
    }

    /// Crates near the player that they can see open.
    fn open_crates(&mut self) {
        let me = self.actors[0].pos;
        let near = |c: &Crate| distance(c.at, me) <= CRATE_NEAR && self.map.line_of_sight(me, c.at);
        let opening: Vec<Crate> = self.rules.trial.floor.crates.iter().copied().filter(near).collect();
        for c in opening {
            self.rules.trial.floor.crates.retain(|o| o.at != c.at);
            self.map.set(c.at.0, c.at.1, c.under);
            self.unpack(c.at);
        }
    }

    /// Something gets out of a crate, and goes for the player.
    fn unpack(&mut self, at: (i32, i32)) {
        let inside: Vec<Kind> = self.kinds.iter().filter(|k| k.role == Role::Medium).cloned().collect();
        if inside.is_empty() {
            return;
        }
        let kind = inside[self.rng.index(inside.len())].clone();
        let id = self.spawn_kind(&kind, at, self.room_at(at));
        if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
            a.rules.b2.buried = false;
            a.mind.fixed = Some(Temperament::Aggressive);
            a.mind.foe = Some(PLAYER_ID);
            let name = a.name();
            self.message(format!("The crate bursts open, and {} gets out!", floors::with_article(name)));
        }
        self.cue_shatter(at);
        self.update_fov();
    }
}
