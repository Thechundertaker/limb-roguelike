//! Water, chasms and embers (themed floors handoffs): who can cross what,
//! and what happens on the way. (Tall plants only block sight: `map`.)
//!
//! - Shallow water: anyone; `SHALLOW_SPEED` slower for a body that neither
//!   swims nor flies.
//! - Tar: anyone; `TAR_SPEED` slower for a body that doesn't fly.
//! - Bars: nobody, but sight and shots pass (`map`).
//! - Deep water: swimmers and fliers. A chasm: fliers.
//! - Entering water puts out Burning. A spring heals once (`springs`).
//! - Nobody falls (Chig). Nothing is pushed, pulled or carried onto a tile
//!   it can't be on: every such move asks `can_stand`.
//! - A creature that can't stand where it is (it lost its wings half way),
//!   or is on an islet with no way off, may still step, but only to tiles
//!   nearer to the mainland (`can_step`, GUESS).
//! - What is dropped over deep water or a chasm goes to the nearest floor:
//!   `settle_terrain` sweeps after every action.
//! - A low tunnel: bodies of size 1 and 2 only. One that grows inside is
//!   stranded like a wingless one over a chasm.
//! - A web between pillars holds whoever steps in (`webs`), and creatures
//!   go round it like embers unless it doesn't hold them.
//! - Embers may set whoever is on them Burning, on stepping there and at the
//!   end of every turn spent there, and standing still doesn't put it out.
//!   They leave fliers alone. A creature with no fire affinity keeps off
//!   them (`ways`), unless they are the only way to what it is after
//!   (`way_to`); one that has nothing to go for steps off (`leave_embers`).
//!
//! What a body can cross is `Body::moves`; what a creature uses of it is
//! `Game::moves` (a guardian never leaves the ground, Chig).

use super::*;
use crate::body::TUNNEL_SIZE;
use crate::element::Element;
use crate::status::{Inflict, StatusKind};

/// Speed a body that neither swims nor flies loses in shallow water (Chig).
pub const SHALLOW_SPEED: i32 = 20;
/// Speed a body that doesn't fly loses in tar (Chig).
pub const TAR_SPEED: i32 = 40;

/// What embers put on whoever is on them, each time they do. GUESS.
pub const EMBER_BURN: Inflict = Inflict { kind: StatusKind::Burning, power: 1, turns: 3, chance: 50, element: None };
/// Who gets the blame for it ("Lost your last head to a bed of embers").
pub(super) const EMBERS: &str = "bed of embers";

/// One creature's terrain state (`actor.rules.terrain`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TerrainState {
    /// Where it stood when `settle_terrain` last looked.
    at: (i32, i32),
    /// The player has been told they can't hold themselves up here.
    stranded: bool,
    /// It came here in the turn it is taking: arriving had its effect, so
    /// that turn's end has none (`ember_turn`).
    arrived: bool,
    /// The player's action put it here (a knockback, a pull): what the
    /// embers do to it here counts as the player's doing.
    shoved: bool,
}

impl Game {
    /// What an actor crosses of its own accord or can be put on. Guardian
    /// creatures keep to walkable ground, so a seal can always be reached
    /// (Chig), and bosses so that one over a chasm can still be fought.
    pub fn moves(&self, who: &Actor) -> Moves {
        if matches!(who.role, Some(Role::Guardian | Role::FloorBoss)) {
            Moves::ON_FOOT
        } else {
            who.body.moves()
        }
    }

    /// What the actor at `idx` crosses when it can choose: `moves`, but
    /// `wary` of embers unless it flies or has fire affinity, and of webs
    /// that would hold it. The player's clicked walks are wary unless nothing
    /// sets them burning or holds them.
    pub(super) fn ways(&self, idx: usize) -> Moves {
        let moves = self.moves(&self.actors[idx]);
        let wary = self.map.has_embers() && self.minds_embers(idx)
            || self.map.has_webs() && webs::holds(&self.actors[idx].body);
        if wary {
            moves.wary()
        } else {
            moves
        }
    }

    fn minds_embers(&self, idx: usize) -> bool {
        let a = &self.actors[idx];
        if a.body.moves().flies {
            return false;
        }
        let affinity = a.body.net_affinity();
        if a.is_player() {
            affinity.status_multiplier(Element::Fire) > 0.0
        } else {
            affinity.get(Element::Fire) <= 0.0
        }
    }

    /// Whether `pos` has embers or a web the actor at `idx` would rather not
    /// be on.
    pub(super) fn shuns(&self, idx: usize, pos: (i32, i32)) -> bool {
        match self.map.tile(pos.0, pos.1) {
            Tile::Embers => self.minds_embers(idx),
            Tile::Web => webs::holds(&self.actors[idx].body),
            _ => false,
        }
    }

    /// Whether the actor at `idx` is on embers that touch it.
    pub(super) fn on_embers(&self, idx: usize) -> bool {
        let a = &self.actors[idx];
        self.map.is_embers(a.pos) && !a.swallowed() && !a.body.moves().flies
    }

    /// Whether only embers join the actor at `idx` to `to`: it can't get
    /// next to it by its `ways`, even with nobody in the way.
    fn only_over_embers(&self, idx: usize, to: (i32, i32)) -> bool {
        let (me, ways) = (self.actors[idx].pos, self.ways(idx));
        let blocked = |p| !self.may_enter(idx, p);
        ways.wary && distance(me, to) > 1 && self.search(me, ways, blocked, |p| distance(p, to) <= 1).is_none()
    }

    /// The way of the actor at `idx` to `to` (`path_by`): round embers if
    /// there is such a way at all, even one that others block now, else
    /// across them.
    fn way_to(&self, idx: usize, to: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        let (me, ways) = (self.actors[idx].pos, self.ways(idx));
        let over = || self.only_over_embers(idx, to).then(|| self.path_by(ways.bold(), me, to)).flatten();
        self.path_by(ways, me, to).or_else(over)
    }

    /// The first step off the embers for an actor that is on some it would
    /// rather not be on. None anywhere else, or with no way off.
    pub(super) fn leave_embers(&self, idx: usize) -> Option<(i32, i32)> {
        let me = self.actors[idx].pos;
        if !self.shuns(idx, me) {
            return None;
        }
        let blocked = |p| self.occupied(p) || !self.may_enter(idx, p);
        self.search(me, self.moves(&self.actors[idx]), blocked, |p| !self.map.is_embers(p)).map(|p| p[0])
    }

    /// Whether the actor at `idx` can be on a tile (walls, water and
    /// chasms only: someone may stand there, and `may_enter` is separate).
    pub(super) fn can_stand(&self, idx: usize, pos: (i32, i32)) -> bool {
        self.map.is_walkable(pos.0, pos.1) || self.map.holds(pos, self.moves(&self.actors[idx]))
    }

    /// Whether the actor at `idx` can step onto the neighbouring tile
    /// `pos`: it can stand there, or it is cut off from the mainland and
    /// the step brings it nearer.
    pub(super) fn can_step(&self, idx: usize, pos: (i32, i32)) -> bool {
        if self.can_stand(idx, pos) {
            return true;
        }
        if self.map.is_solid(pos) || !self.cut_off(idx) {
            return false;
        }
        let steps = self.map.ground_steps();
        let at = |p| self.map.index(p).map_or(-1, |i| steps[i]);
        at(pos) >= 0 && at(pos) < at(self.actors[idx].pos)
    }

    /// Whether the actor at `idx` has no way to the mainland by what it can
    /// cross: over a gap it can't hold itself up on, or on an islet.
    pub(super) fn cut_off(&self, idx: usize) -> bool {
        self.cut_off_at(idx, self.actors[idx].pos)
    }

    /// Whether it would be cut off at `pos`.
    pub(super) fn cut_off_at(&self, idx: usize, pos: (i32, i32)) -> bool {
        if self.map.is_mainland(pos) {
            return false;
        }
        let moves = self.moves(&self.actors[idx]);
        self.search(pos, moves, |_| false, |p| self.map.is_mainland(p)).is_none()
    }

    /// Whether what holds the actor at `idx` up is not under it: it stands
    /// on a gap it can't cross.
    pub fn is_stranded(&self, idx: usize) -> bool {
        !self.can_stand(idx, self.actors[idx].pos)
    }

    /// Breadth first from `from` over what `moves` can be on, never onto a
    /// tile that is `blocked`, to the first tile that is a `goal`: the way
    /// there, without `from`. None if there is none (or `from` is one).
    fn search(
        &self,
        from: (i32, i32),
        moves: Moves,
        blocked: impl Fn((i32, i32)) -> bool,
        goal: impl Fn((i32, i32)) -> bool,
    ) -> Option<Vec<(i32, i32)>> {
        let mut came: Vec<Option<(i32, i32)>> = vec![None; (self.map.width * self.map.height) as usize];
        came[self.map.index(from)?] = Some(from);
        let mut queue = VecDeque::from([from]);
        while let Some(cur) = queue.pop_front() {
            for (dx, dy) in DIRECTIONS {
                let next = (cur.0 + dx, cur.1 + dy);
                let Some(n) = self.map.index(next) else { continue };
                if came[n].is_some() || !self.map.holds(next, moves) || blocked(next) {
                    continue;
                }
                came[n] = Some(cur);
                if goal(next) {
                    return Some(self.trace(&came, from, next));
                }
                queue.push_back(next);
            }
        }
        None
    }

    /// The way back from `to` through a search's `came` list, turned round.
    fn trace(&self, came: &[Option<(i32, i32)>], from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
        let mut path = vec![to];
        let mut cur = to;
        while let Some(prev) = self.map.index(cur).and_then(|i| came[i]).filter(|p| *p != from) {
            path.push(prev);
            cur = prev;
        }
        path.reverse();
        path
    }

    /// The next step of the actor at `idx` on its way to `to`, by what it
    /// can cross (`way_to`); not onto a tile someone is on. One that is cut off makes
    /// for the mainland first. With no way there, on a floor with water or
    /// chasms, it gets as near as it can, so that a target out of reach
    /// is not simply ignored.
    pub(super) fn next_step(&self, idx: usize, to: (i32, i32)) -> Option<(i32, i32)> {
        if self.cut_off(idx) {
            return self.step_to_ground(idx);
        }
        match self.way_to(idx, to) {
            Some(path) => path.first().copied().filter(|p| !self.occupied(*p)),
            None if self.map.has_gaps() => self.nearest_step(idx, to).or_else(|| self.leave_gap(idx)),
            None => None,
        }
    }

    /// The first step to the tile the actor at `idx` can get to that is
    /// nearest `to`, if that is nearer than where it is. It keeps to tiles
    /// it `may_enter`, and off embers unless only they lead there.
    pub(super) fn nearest_step(&self, idx: usize, to: (i32, i32)) -> Option<(i32, i32)> {
        let ways = self.ways(idx);
        let over = || self.only_over_embers(idx, to).then(|| self.nearest_step_by(ways.bold(), idx, to)).flatten();
        self.nearest_step_by(ways, idx, to).or_else(over)
    }

    fn nearest_step_by(&self, moves: Moves, idx: usize, to: (i32, i32)) -> Option<(i32, i32)> {
        let me = self.actors[idx].pos;
        let far = |p: (i32, i32)| (distance(p, to), (p.0 - to.0).pow(2) + (p.1 - to.1).pow(2));
        let mut best = (far(me), None);
        let mut taken = vec![false; (self.map.width * self.map.height) as usize];
        for a in &self.actors {
            if let Some(i) = self.map.index(a.pos) {
                taken[i] = true;
            }
        }
        // Each tile remembers the first step of the way to it.
        let mut first: Vec<Option<(i32, i32)>> = vec![None; taken.len()];
        let mut queue = VecDeque::from([me]);
        while let Some(cur) = queue.pop_front() {
            for (dx, dy) in DIRECTIONS {
                let next = (cur.0 + dx, cur.1 + dy);
                let Some(n) = self.map.index(next) else { continue };
                if first[n].is_some() || taken[n] || !self.map.holds(next, moves) || !self.may_enter(idx, next) {
                    continue;
                }
                let step = if cur == me { next } else { self.map.index(cur).and_then(|c| first[c]).unwrap_or(next) };
                first[n] = Some(step);
                if far(next) < best.0 {
                    best = (far(next), Some(step));
                }
                queue.push_back(next);
            }
        }
        best.1
    }

    /// For a creature over a gap with nothing to shoot with: the first step
    /// back to the mainland, so it doesn't wait where nothing can get at it
    /// (Chig). None on the ground, or with a ranged attack.
    pub(super) fn leave_gap(&self, idx: usize) -> Option<(i32, i32)> {
        let a = &self.actors[idx];
        if self.map.is_mainland(a.pos) || !a.body.ranged_attacks().is_empty() {
            return None;
        }
        if self.cut_off(idx) {
            return self.step_to_ground(idx);
        }
        let blocked = |p| self.occupied(p) || !self.may_enter(idx, p);
        self.search(a.pos, self.moves(a), blocked, |p| self.map.is_mainland(p)).map(|p| p[0])
    }

    /// The free neighbouring tile that brings a cut-off actor nearest to
    /// the mainland.
    fn step_to_ground(&self, idx: usize) -> Option<(i32, i32)> {
        let steps = self.map.ground_steps();
        let at = |p| self.map.index(p).map_or(-1, |i| steps[i]);
        let me = self.actors[idx].pos;
        DIRECTIONS
            .iter()
            .map(|(dx, dy)| (me.0 + dx, me.1 + dy))
            .filter(|p| at(*p) >= 0 && at(*p) < at(me) && !self.occupied(*p) && self.may_enter(idx, *p))
            .min_by_key(|p| at(*p))
    }

    /// Speed lost to the water or tar the actor stands in.
    pub(super) fn wading(&self, who: &Actor) -> i32 {
        match self.map.tile(who.pos.0, who.pos.1) {
            t if t.is_shallow() && who.body.moves().wades() => SHALLOW_SPEED,
            Tile::Tar if !who.body.moves().flies => TAR_SPEED,
            _ => 0,
        }
    }

    /// Whether the player is in a low tunnel.
    fn in_tunnel(&self) -> bool {
        let me = self.player().pos;
        matches!(self.map.tile(me.0, me.1), Tile::Tunnel | Tile::Filter)
    }

    /// Why the player can't step onto `pos`: nothing to say about a wall.
    pub(super) fn step_refusal(&self, pos: (i32, i32)) -> String {
        if !self.map.is_solid(pos) && self.cut_off(0) {
            return if self.in_tunnel() {
                "You are too big to go on: only steps back toward open ground are left.".to_string()
            } else {
                "Nothing holds you up that way: only steps back toward solid ground are left.".to_string()
            };
        }
        self.crossing_note(pos).map_or(String::new(), |note| format!("{}: {note}", self.map.tile(pos.0, pos.1).name()))
    }

    /// What a tile of terrain means to the player, in words: None on plain
    /// ground and walls.
    pub fn crossing_note(&self, pos: (i32, i32)) -> Option<String> {
        let moves = self.player().body.moves();
        let too_small = self.player().body.wing_limit().filter(|_| !moves.flies);
        let size = self.player().body.size_class();
        let text = match self.known_tile(pos) {
            Tile::Wall
            | Tile::Floor
            | Tile::Stairs
            | Tile::Door
            | Tile::Tomb
            | Tile::Tree
            | Tile::Stem
            | Tile::Heap
            | Tile::Altar
            | Tile::Table
            | Tile::HighAltar
            | Tile::Bone
            | Tile::Pillar
            | Tile::Bed
            | Tile::Rack
            | Tile::Bench
            | Tile::Glass
            | Tile::Flowers
            | Tile::CellDoor
            | Tile::Hedge
            | Tile::Coil => return None,
            Tile::Camera => return self.gallery_camera_note().or_else(|| self.camera_note(pos)),
            Tile::Machine => "It hums to itself.".to_string(),
            Tile::Console => self.console_note(),
            tile @ (Tile::Belt(_)
            | Tile::Crate
            | Tile::Crusher
            | Tile::Shelf
            | Tile::Chute
            | Tile::PowerCoil
            | Tile::MainMachine
            | Tile::StoppedMachine) => {
                return self.trial_note(tile);
            }
            Tile::Window if self.theme == Theme::FinalOffer => {
                "Stars behind it, and more ships than you can count.".to_string()
            }
            Tile::Window => "Shapes move behind it.".to_string(),
            Tile::StockedRack => return self.rack_note(pos),
            Tile::Plate => return self.plate_note(pos),
            Tile::Egg => "Walk into it to smash it before it hatches.".to_string(),
            Tile::Bars => "Nobody gets through, but sight and shots do.".to_string(),
            Tile::Tar if moves.flies => "You fly over it, no slower.".to_string(),
            Tile::Tar => format!("You wade, {TAR_SPEED} slower."),
            Tile::Gate => "Step onto it to go in. It shuts behind you until the boss is dead.".to_string(),
            Tile::Plants => "You can't see or shoot through them.".to_string(),
            Tile::Trampled => "Something big came through. You can see and shoot over them.".to_string(),
            Tile::Cloud => "You can't see or shoot through it. It drifts.".to_string(),
            Tile::Web => return Some(self.web_note()),
            Tile::Tunnel | Tile::Filter if moves.fits_tunnels => {
                "You are small enough to crawl through. It hides you.".to_string()
            }
            Tile::Tunnel | Tile::Filter => {
                format!("Only bodies of size {TUNNEL_SIZE} or less fit, and you are size {size}.")
            }
            Tile::Embers if moves.flies => "You fly over them, unharmed.".to_string(),
            Tile::Embers => "They can set you Burning, and standing still there won't put it out.".to_string(),
            Tile::Shallow if moves.wades() => format!("You wade, {SHALLOW_SPEED} slower. It puts out fire."),
            Tile::Shallow => "It doesn't slow you. It puts out fire.".to_string(),
            Tile::Spring => self.spring_note(),
            Tile::Deep if moves.swims => "You can swim it.".to_string(),
            Tile::Deep if moves.flies => "You can fly over it.".to_string(),
            Tile::Chasm if moves.flies => "You can fly over it.".to_string(),
            Tile::Deep => match too_small {
                Some(n) => format!("You can't swim, and your wings carry up to size {n}, not {size}."),
                None => "You can't swim.".to_string(),
            },
            Tile::Chasm => match too_small {
                Some(n) => format!("Your wings carry up to size {n}, and you are size {size}."),
                None => "You can't fly.".to_string(),
            },
        };
        Some(text)
    }

    /// The embers under the actor at `idx` may set it Burning (`EMBER_BURN`,
    /// scaled by its fire affinity like any other source).
    fn ember_burn(&mut self, idx: usize) {
        if !self.on_embers(idx) || self.actors[idx].body.parts.is_empty() {
            return;
        }
        // Rolled here, so that coming off unharmed goes without a line.
        let Some(i) = self.scale_by_affinity(idx, EMBER_BURN) else { return };
        if !self.rng.percent(i.chance) {
            return;
        }
        let a = &self.actors[idx];
        // Whoever set it on fire first keeps the credit.
        let lit = a.status.get(StatusKind::Burning).map(|s| s.source);
        let source = lit.unwrap_or(if a.rules.terrain.shoved { "you" } else { EMBERS });
        // Still burning is not news each turn.
        let hush = self.unseen(idx) || lit.is_some();
        let was = std::mem::replace(&mut self.mute, hush);
        self.inflict_scaled(idx, Inflict { chance: 100, ..i }, source, "the embers", None);
        self.mute = was;
    }

    /// Whether the actor at `idx` came to where it is in the turn it is
    /// taking.
    pub(super) fn just_arrived(&self, idx: usize) -> bool {
        self.actors[idx].rules.terrain.arrived
    }

    /// Hook at the end of each of an actor's turns, once Burning has done
    /// its damage: the embers it spent the turn on.
    pub(super) fn ember_turn(&mut self, idx: usize) {
        if !std::mem::take(&mut self.actors[idx].rules.terrain.arrived) {
            self.ember_burn(idx);
        }
    }

    /// After every action: whoever just entered water stops burning, and
    /// whoever just stepped on embers may start; a player nothing holds up is told so, and whatever lies over deep
    /// water or a chasm goes to the nearest floor.
    pub(super) fn settle_terrain(&mut self) {
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let (pos, id) = (a.pos, a.id);
            if a.rules.terrain.at != pos && !a.swallowed() {
                let t = &mut self.actors[i].rules.terrain;
                t.at = pos;
                t.arrived = self.acting == Some(id);
                t.shoved = self.acting == Some(PLAYER_ID) && id != PLAYER_ID;
                self.ember_burn(i);
                let water = self.map.tile(pos.0, pos.1).is_water();
                if water && self.actors[i].status.has(StatusKind::Burning) {
                    self.actors[i].status.remove(StatusKind::Burning);
                    let line = if id == PLAYER_ID {
                        "The water puts out the fire on you.".to_string()
                    } else {
                        format!("The water puts out the fire on {}.", self.object(i))
                    };
                    if self.player_sees(pos) {
                        self.message(line);
                    }
                }
                self.spring_heals(i);
            }
        }
        let stranded = !self.actors[0].swallowed() && self.is_stranded(0);
        if stranded && !self.actors[0].rules.terrain.stranded && self.state == RunState::Playing {
            let line = if self.in_tunnel() {
                "You are too big for this tunnel now! You can only squeeze back toward open ground."
            } else {
                "Nothing holds you up here any more! You cling on: you can only move back toward solid ground."
            };
            self.message(line.to_string());
        }
        self.actors[0].rules.terrain.stranded = stranded;
        self.settle_webs();
        self.settle_trails();
        self.sweep_gaps();
    }

    /// Move everything lying over deep water or a chasm to the nearest
    /// mainland tile. A corpse goes too, and so does one that will rise
    /// again, so neither gets up over a gap.
    pub(super) fn sweep_gaps(&mut self) {
        self.sweep_tiles(|map, p| map.tile(p.0, p.1).is_gap());
    }

    /// `sweep_gaps` for whatever lies on the tiles `from_here` picks.
    pub(super) fn sweep_tiles(&mut self, from_here: impl Fn(&Map, (i32, i32)) -> bool) {
        let gap = |p: &(i32, i32)| from_here(&self.map, *p);
        let mut from: Vec<(i32, i32)> = self
            .floor
            .iter()
            .map(|(p, _)| *p)
            .chain(self.floor_gear.iter().map(|(p, _)| *p))
            .chain(self.floor_consumables.iter().map(|(p, _)| *p))
            .chain(self.mulch_piles.iter().map(|(p, _)| *p))
            .chain(self.rules.rl3.risers.iter().map(|r| r.pos))
            .chain(self.rules.ud3_corpses.iter().filter(|c| c.depth == self.depth).map(|c| c.pos))
            .filter(gap)
            .collect();
        from.sort();
        from.dedup();
        for p in from {
            if let Some(to) = self.nearest_ground(p) {
                self.move_lying(p, to);
            }
        }
    }

    /// Everything that lies on one tile goes to another.
    pub(super) fn move_lying(&mut self, p: (i32, i32), to: (i32, i32)) {
        for (at, _) in self.floor.iter_mut().filter(|(at, _)| *at == p) {
            *at = to;
        }
        for (at, _) in self.floor_gear.iter_mut().filter(|(at, _)| *at == p) {
            *at = to;
        }
        let (here, rest): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.floor_consumables).into_iter().partition(|(at, _)| *at == p);
        self.floor_consumables = rest;
        for (_, c) in here {
            self.drop_consumable_at(to, c);
        }
        if let Some(i) = self.mulch_piles.iter().position(|(at, _)| *at == p) {
            let (_, n) = self.mulch_piles.remove(i);
            self.add_mulch(to, n);
        }
        for r in self.rules.rl3.risers.iter_mut().filter(|r| r.pos == p) {
            r.pos = to;
        }
        let depth = self.depth;
        for c in self.rules.ud3_corpses.iter_mut().filter(|c| c.depth == depth && c.pos == p) {
            c.pos = to;
        }
    }

    /// The mainland tile nearest `pos` as the crow flies, the first in row
    /// order on a tie.
    fn nearest_ground(&self, pos: (i32, i32)) -> Option<(i32, i32)> {
        let far = |p: (i32, i32)| (distance(p, pos), (p.0 - pos.0).pow(2) + (p.1 - pos.1).pow(2), p.1, p.0);
        (0..self.map.height)
            .flat_map(|y| (0..self.map.width).map(move |x| (x, y)))
            .filter(|p| self.map.is_mainland(*p))
            .min_by_key(|p| far(*p))
    }

    /// Whether a tile is dry ground: what a burrower can dig into.
    pub(super) fn is_dry(&self, pos: (i32, i32)) -> bool {
        matches!(
            self.map.tile(pos.0, pos.1),
            Tile::Floor
                | Tile::Stairs
                | Tile::Altar
                | Tile::Table
                | Tile::Plants
                | Tile::Trampled
                | Tile::Cloud
                | Tile::Glass
                | Tile::Flowers
                | Tile::CellDoor
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::HUMAN_ARM;
    use crate::creatures::{FEATHERED_WINGS, GREAT_FEATHERED_WINGS, SMALL_FEATHERED_WINGS};
    use crate::test_util::{
        all_of, bare_arena, extra_with, give, graft, index, logged, loose, spawn, sturdy, sturdy_player, toughen,
    };

    const FLIPPER: ExtraEffect = ExtraEffect::Swims;

    /// The bare hall with columns `x` of every row turned to `tile`: the
    /// player stands at (3, 4), west of them.
    fn split(tile: Tile, x: std::ops::RangeInclusive<i32>) -> Game {
        let mut g = bare_arena(1, (3, 4));
        for y in 1..g.map.height - 1 {
            for x in x.clone() {
                g.map.set(x, y, tile);
            }
        }
        g
    }

    fn step(g: &mut Game, dx: i32) -> bool {
        g.player_act(Action::Move(dx, 0))
    }

    #[test]
    fn who_crosses_what() {
        for (tile, swims, flies) in [(Tile::Deep, true, true), (Tile::Chasm, false, true)] {
            let mut g = split(tile, 4..=5);
            assert!(!step(&mut g, 1), "nobody walks onto {tile:?}");
            assert_eq!(g.player().pos, (3, 4));
            graft(&mut g, 0, extra_with(FLIPPER), None);
            assert_eq!(step(&mut g, 1), swims, "{tile:?}");
            let mut g = split(tile, 4..=5);
            graft(&mut g, 0, &FEATHERED_WINGS, None);
            assert_eq!(step(&mut g, 1), flies, "{tile:?}");
        }
    }

    #[test]
    fn wings_carry_only_a_body_of_their_size() {
        let mut g = split(Tile::Chasm, 4..=5);
        assert_eq!(g.player().body.size_class(), 3);
        graft(&mut g, 0, &SMALL_FEATHERED_WINGS, None);
        assert!(!step(&mut g, 1));
        assert!(logged(&g, "Your wings carry up to size 2, and you are size 3."));
        graft(&mut g, 0, &GREAT_FEATHERED_WINGS, None);
        assert!(step(&mut g, 1));
    }

    #[test]
    fn the_seven_big_fliers_cross_a_chasm() {
        for s in [
            Species::Roc,
            Species::Simurgh,
            Species::Ziz,
            Species::Dragon,
            Species::Bakunawa,
            Species::Yinglong,
            Species::Dracolich,
        ] {
            let mut g = split(Tile::Chasm, 5..=6);
            sturdy_player(&mut g);
            let i = spawn(&mut g, s, (8, 4));
            assert_eq!(g.actors[i].body.size_class(), 5, "{}", s.name());
            assert!(g.can_stand(i, (6, 4)), "{} flies", s.name());
            let id = g.actors[i].id;
            g.actors[i].pos = (6, 4);
            assert!(g.path_step(index(&g, id), (3, 4)), "{} crosses", s.name());
            assert_eq!(g.map.tile(g.actors[i].pos.0, g.actors[i].pos.1), Tile::Chasm);
            // On any body, but only up to 5.
            assert_eq!(g.actors[i].body.wing_limit(), Some(5));
        }
        let mut g = split(Tile::Chasm, 5..=6);
        let i = spawn(&mut g, Species::Hydra, (8, 4));
        assert!(!g.can_stand(i, (6, 4)), "a wingless size 5 body stays on the ground");
    }

    #[test]
    fn shallow_water_slows_walkers_only() {
        let mut g = split(Tile::Shallow, 4..=5);
        let dry = g.actor_speed(g.player());
        assert!(step(&mut g, 1));
        assert_eq!(g.actor_speed(g.player()), dry - SHALLOW_SPEED);
        graft(&mut g, 0, extra_with(FLIPPER), None);
        assert_eq!(g.actor_speed(g.player()), dry);
    }

    #[test]
    fn water_puts_out_burning() {
        let mut g = split(Tile::Shallow, 4..=5);
        give(&mut g, 0, StatusKind::Burning, 1, 9);
        assert!(step(&mut g, 1));
        assert!(!g.player().status.has(StatusKind::Burning));
        assert!(logged(&g, "The water puts out the fire on you."));
    }

    #[test]
    fn a_leap_clears_a_gap_and_never_ends_in_it() {
        for tile in [Tile::Deep, Tile::Chasm] {
            let mut g = split(tile, 4..=5);
            graft(&mut g, 0, extra_with(ExtraEffect::Leap(3, 1)), None);
            assert!(g.player_act(Action::Leap { dx: 1, dy: 0 }));
            assert_eq!(g.player().pos, (6, 4));
            // Two tiles don't reach the far side: no leap at all.
            let mut g = split(tile, 4..=5);
            graft(&mut g, 0, extra_with(ExtraEffect::Leap(2, 1)), None);
            assert!(!g.player_act(Action::Leap { dx: 1, dy: 0 }));
            assert_eq!(g.player().pos, (3, 4));
        }
    }

    #[test]
    fn knockback_stops_at_the_edge() {
        let mut g = split(Tile::Chasm, 6..=7);
        let i = sturdy(&mut g, Species::Rat, (4, 4));
        let id = g.actors[i].id;
        g.knock_back(PLAYER_ID, id, 3);
        assert_eq!(g.actors[index(&g, id)].pos, (5, 4));
        // A flier is knocked on over it.
        let i = index(&g, id);
        graft(&mut g, i, &GREAT_FEATHERED_WINGS, None);
        g.actors[i].pos = (4, 4);
        g.knock_back(PLAYER_ID, id, 3);
        assert_eq!(g.actors[index(&g, id)].pos, (7, 4));
    }

    #[test]
    fn what_drops_over_a_gap_lands_on_the_nearest_floor() {
        for tile in [Tile::Deep, Tile::Chasm] {
            let mut g = split(tile, 4..=8);
            loose(&mut g, &HUMAN_ARM, (5, 4));
            let sword = crate::items::Gear::new(g.ids().next(), crate::items::ALL_GEAR[0]);
            g.floor_gear.push(((8, 5), sword));
            let potion = g.random_potion();
            g.floor_consumables.push(((5, 6), potion));
            g.add_mulch((5, 4), 7);
            assert!(g.player_act(Action::Wait));
            assert_eq!(g.floor[0].0, (3, 4));
            assert_eq!(g.floor_gear[0].0, (9, 5));
            assert_eq!(g.floor_consumables[0].0, (3, 6));
            assert!(g.mulch_piles.iter().all(|(p, _)| *p == (3, 4)));
        }
    }

    #[test]
    fn losing_a_wing_half_way_leaves_only_the_way_back() {
        let mut g = split(Tile::Chasm, 4..=8);
        let wings = graft(&mut g, 0, &FEATHERED_WINGS, None);
        assert!(step(&mut g, 1) && step(&mut g, 1));
        let hp = g.player().body.parts.iter().map(|p| p.hp).sum::<i32>();
        assert_eq!(g.player().pos, (5, 4));
        assert!(!g.is_stranded(0));
        g.actors[0].body.sever(wings);
        assert!(g.is_stranded(0));
        assert!(g.player_act(Action::Wait));
        assert!(logged(&g, "Nothing holds you up here any more!"));
        assert!(!step(&mut g, 1), "not further out");
        assert!(!g.player_act(Action::Move(0, 1)), "nor along the edge");
        assert!(step(&mut g, -1) && step(&mut g, -1));
        assert_eq!(g.player().pos, (3, 4));
        assert!(!step(&mut g, 1), "back on the ground, it stays there");
        assert!(
            g.player().body.parts.iter().map(|p| p.hp).sum::<i32>() >= hp - FEATHERED_WINGS.max_hp,
            "and nothing was hurt"
        );
    }

    #[test]
    fn a_grounded_creature_makes_for_the_floor() {
        let mut g = split(Tile::Chasm, 5..=8);
        sturdy_player(&mut g);
        let i = spawn(&mut g, Species::Eagle, (7, 4));
        let id = g.actors[i].id;
        for w in all_of(&g.actors[i].body, &FEATHERED_WINGS) {
            g.actors[i].body.sever(w);
        }
        assert!(g.is_stranded(i));
        for _ in 0..6 {
            g.player_act(Action::Wait);
        }
        let Some(a) = g.actor(id) else { panic!("it is still there") };
        assert!(g.map.is_walkable(a.pos.0, a.pos.1), "it walked off the chasm: {:?}", a.pos);
    }

    #[test]
    fn a_guardian_stays_on_the_ground() {
        let mut g = split(Tile::Chasm, 5..=6);
        let i = spawn(&mut g, Species::Dragon, (8, 4));
        assert!(g.can_stand(i, (6, 4)));
        g.actors[i].role = Some(Role::Guardian);
        assert!(!g.can_stand(i, (6, 4)));
        let id = g.actors[i].id;
        g.knock_back(PLAYER_ID, id, 2);
        for _ in 0..10 {
            sturdy_player(&mut g);
            g.player_act(Action::Wait);
            let a = g.actor(id).unwrap();
            assert!(g.map.is_walkable(a.pos.0, a.pos.1));
        }
    }

    #[test]
    fn a_flier_without_a_shot_does_not_wait_over_a_gap() {
        let mut g = split(Tile::Chasm, 5..=8);
        let i = spawn(&mut g, Species::Crow, (6, 4));
        g.actors[i].mind.fixed = Some(Temperament::Roaming);
        assert!(g.actors[i].body.ranged_attacks().is_empty());
        let out = g.leave_gap(i).expect("there is a way back");
        assert_eq!(distance(out, (6, 4)), 1);
        g.actors[i].pos = (4, 4);
        assert_eq!(g.leave_gap(i), None, "on the ground there is nothing to leave");
    }

    #[test]
    fn hover_text_says_who_can_cross() {
        let mut g = split(Tile::Deep, 4..=5);
        g.map.set(6, 4, Tile::Chasm);
        g.map.set(7, 4, Tile::Shallow);
        let note = |g: &Game, x| g.crossing_note((x, 4)).unwrap_or_default();
        assert_eq!(note(&g, 3), "");
        assert_eq!(note(&g, 4), "You can't swim.");
        assert_eq!(note(&g, 6), "You can't fly.");
        assert_eq!(note(&g, 7), "You wade, 20 slower. It puts out fire.");
        graft(&mut g, 0, &FEATHERED_WINGS, None);
        assert_eq!(note(&g, 4), "You can fly over it.");
        assert_eq!(note(&g, 6), "You can fly over it.");
    }

    // ---- Tall plants ----

    #[test]
    fn plants_are_walked_through_but_stop_sight_shots_and_reach() {
        let mut g = split(Tile::Plants, 5..=7);
        let i = spawn(&mut g, Species::Rat, (9, 4));
        assert!(!g.map.line_of_sight((3, 4), g.actors[i].pos) && !g.player_sees((9, 4)));
        g.actors[i].pos = (5, 4);
        assert!(g.player_sees((5, 4)), "the edge of the patch is seen");
        g.actors[i].pos = (6, 4);
        assert!(!g.player_sees((6, 4)), "deeper is not");
        g.actors[i].pos = (9, 4);
        let speed = g.actor_speed(g.player());
        for _ in 0..3 {
            assert!(step(&mut g, 1));
        }
        assert_eq!(g.player().pos, (6, 4));
        assert_eq!(g.actor_speed(g.player()), speed);
        assert!(g.player_sees((7, 4)) && !g.player_sees((8, 4)), "deep in, only the next tiles");
    }

    #[test]
    fn a_missed_throw_and_a_leap_get_into_plants() {
        let mut g = split(Tile::Plants, 4..=6);
        let landed: Vec<(i32, i32)> = (0..60).map(|_| g.landing_tile_beside((3, 4))).collect();
        assert!(landed.iter().any(|t| t.0 == 4));
        graft(&mut g, 0, extra_with(ExtraEffect::Leap(3, 1)), None);
        assert!(g.player_act(Action::Leap { dx: 1, dy: 0 }));
        assert_eq!(g.player().pos, (6, 4));
    }

    // ---- Embers ----

    /// The bare hall with a wall of embers in columns `x`, but for a gap in
    /// row 7 if `bridge`.
    fn channel(x: std::ops::RangeInclusive<i32>, bridge: bool) -> Game {
        let mut g = split(Tile::Embers, x.clone());
        for x in x.filter(|_| bridge) {
            g.map.set(x, 7, Tile::Floor);
        }
        g
    }

    /// Walk the creature at `i` to `to` by `next_step`, and count its steps
    /// on embers.
    fn walk(g: &mut Game, i: usize, to: (i32, i32)) -> usize {
        let mut on = 0;
        for _ in 0..40 {
            if distance(g.actors[i].pos, to) <= 1 {
                return on;
            }
            let next = g.next_step(i, to).expect("a way");
            g.actors[i].pos = next;
            on += g.map.is_embers(next) as usize;
        }
        panic!("it never got there");
    }

    #[test]
    fn creatures_go_round_embers_and_cross_only_when_they_must() {
        let mut g = channel(5..=6, true);
        let i = spawn(&mut g, Species::Rat, (9, 4));
        assert_eq!(walk(&mut g, i, (3, 4)), 0, "over the bridge");
        let mut g = channel(5..=6, false);
        let i = spawn(&mut g, Species::Rat, (9, 4));
        assert_eq!(walk(&mut g, i, (3, 4)), 2, "no other way");
        // A player deep in a pit is reached too.
        let mut g = channel(4..=8, true);
        g.actors[0].pos = (6, 3);
        let i = spawn(&mut g, Species::Rat, (10, 3));
        assert!(walk(&mut g, i, (6, 3)) > 0);
        // One with fire affinity takes the short way.
        let mut g = channel(5..=6, true);
        let i = spawn(&mut g, Species::Salamander, (9, 4));
        assert!(g.actors[i].body.net_affinity().get(Element::Fire) > 0.0);
        assert!(walk(&mut g, i, (3, 4)) > 0);
    }

    #[test]
    fn a_blocked_bridge_is_no_reason_to_cross() {
        let mut g = channel(5..=6, true);
        spawn(&mut g, Species::Rat, (5, 7));
        let i = spawn(&mut g, Species::Rat, (7, 7));
        let next = g.next_step(i, (3, 4));
        assert!(next.is_none_or(|p| !g.map.is_embers(p)), "{next:?}");
    }

    #[test]
    fn a_creature_with_nothing_to_do_steps_off_the_embers() {
        for (x, steps) in [(4, 1), (6, 3)] {
            let mut g = channel(4..=8, false);
            let i = spawn(&mut g, Species::Rat, (x, 4));
            for _ in 0..steps {
                assert!(g.step_off_embers(i));
            }
            assert!(!g.map.is_embers(g.actors[i].pos));
            assert!(!g.step_off_embers(i), "and stays off");
            assert!(g.free_steps(i).all(|p| !g.map.is_embers(p)));
        }
    }

    #[test]
    fn standing_on_embers_burns_and_waiting_does_not_put_it_out() {
        let mut g = channel(4..=6, false);
        sturdy_player(&mut g);
        let mut lit = 0;
        for _ in 0..40 {
            g.actors[0].pos = (3, 4);
            g.actors[0].status.remove(StatusKind::Burning);
            assert!(step(&mut g, 1));
            lit += g.player().status.has(StatusKind::Burning) as i32;
        }
        assert!((8..=32).contains(&lit), "about half the steps: {lit}");
        give(&mut g, 0, StatusKind::Burning, 1, 3);
        let mut burning = 0;
        for _ in 0..100 {
            toughen(&mut g);
            g.player_act(Action::Wait);
            burning += g.player().status.has(StatusKind::Burning) as i32;
        }
        println!("{burning} of 100 turns");
        assert!(burning >= 65, "{burning} of 100 turns");
        assert!(!logged(&g, "You stand still and put out the flames."));
        // Off them, waiting works as ever.
        g.actors[0].pos = (3, 4);
        give(&mut g, 0, StatusKind::Burning, 1, 9);
        g.player_act(Action::Wait);
        g.player_act(Action::Wait);
        assert!(!g.player().status.has(StatusKind::Burning));
    }

    #[test]
    fn fliers_are_safe_over_embers() {
        let mut g = channel(4..=6, false);
        graft(&mut g, 0, &GREAT_FEATHERED_WINGS, None);
        assert!(g.player().body.moves().flies);
        for _ in 0..20 {
            g.actors[0].pos = (3, 4);
            step(&mut g, 1);
            g.player_act(Action::Wait);
            assert!(!g.player().status.has(StatusKind::Burning));
        }
    }

    #[test]
    fn the_embers_kill_scores_only_if_the_player_put_it_there() {
        for shoved in [false, true] {
            let mut g = channel(5..=6, false);
            let i = spawn(&mut g, Species::Rat, (7, 4));
            let id = g.actors[i].id;
            for _ in 0..40 {
                g.actors[i].status.remove(StatusKind::Burning);
                g.actors[i].pos = (7, 4);
                g.acting = None;
                g.settle_terrain();
                g.actors[i].pos = (6, 4);
                g.acting = Some(if shoved { PLAYER_ID } else { id });
                g.settle_terrain();
                if g.actors[i].status.has(StatusKind::Burning) {
                    break;
                }
            }
            let source = g.actors[i].status.get(StatusKind::Burning).expect("lit in 40 tries").source;
            assert_eq!(source, if shoved { "you" } else { EMBERS });
            g.acting = None;
            let head = g.actors[i].body.parts[0].id;
            g.cut(i, head, source, Cut::Destroy);
            assert_eq!(g.kills, shoved as u32);
        }
    }

    #[test]
    fn a_clicked_walk_goes_round_embers_unless_it_ends_on_them() {
        let g = channel(5..=6, true);
        let path = g.known_path((3, 4), (9, 4)).unwrap();
        assert!(path.iter().all(|p| !g.map.is_embers(*p)));
        let path = g.known_path((3, 4), (6, 4)).unwrap();
        assert_eq!(path.last(), Some(&(6, 4)));
        let mut g = channel(5..=6, false);
        assert_eq!(g.known_path((3, 4), (9, 4)), None);
        g.actors[0].pos = (5, 4);
        assert!(g.known_path((5, 4), (9, 4)).is_some(), "from embers it finds its way off");
    }
}
