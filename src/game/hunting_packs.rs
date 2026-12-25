//! Roaming packs (Hunting Grounds, subtype floors handoff): a room's group
//! doesn't keep to its room but crosses the floor together (Chig). A pack
//! picks a room far off and walks there, whoever is ahead waiting for the
//! stragglers, then picks another. Everyone in it hunts what it sees, other
//! packs too, and comes to the side of a packmate that is fighting. That
//! keeps the floor about as dangerous as others: with packs at peace, the
//! player took four times the damage on the way to the stairs
//! (docs/balance/themed-floors.md). Packs and the guardian leave each other
//! alone, so that the stairs don't open by themselves (GUESS). The loner is
//! a pack of one (GUESS). The guardian, nests, vault guards and refill creatures
//! stay in their rooms.
//!
//! A pack walks down a field of steps to its goal, so that its creatures
//! don't each look for a way of their own, and two packs in a doorway
//! can't block each other for good (`PACK_PATIENCE`).

use super::*;

/// Nothing walks into the room the player arrives in for this many turns.
/// GUESS.
pub const ARRIVAL_SPARED_TURNS: u64 = 20;
/// Whoever is more than this many steps ahead of the last one waits. GUESS.
pub const PACK_SPREAD: i32 = 3;
/// A pack that has got no nearer to its goal for this many turns leaves
/// behind whoever it is waiting for, or else goes somewhere else. GUESS.
pub const PACK_PATIENCE: u64 = 8;

/// More steps than any floor has.
const CUT_OFF: i32 = 100_000;

/// A pack on a Hunting Grounds floor.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct HuntingPack {
    /// Actor ids. The dead and the player's allies drop out.
    pub members: Vec<u32>,
    /// The tile it is on its way to.
    pub goal: Option<(i32, i32)>,
    /// Rooms it goes round if it can.
    avoid: Vec<usize>,
    /// The fewest steps its members had left, all told, and the player turn
    /// they last got fewer.
    best: i32,
    since: u64,
    /// Steps to the goal from every tile (-1: none). Worked out again after
    /// loading.
    #[serde(skip)]
    steps: Vec<i32>,
}

impl HuntingPack {
    fn new(members: Vec<u32>) -> HuntingPack {
        HuntingPack { members, goal: None, avoid: Vec::new(), best: i32::MAX, since: 0, steps: Vec::new() }
    }

    fn head_for(&mut self, goal: Option<(i32, i32)>, turn: u64) {
        self.goal = goal;
        self.steps.clear();
        self.best = i32::MAX;
        self.since = turn;
    }
}

impl Game {
    /// Make a room's fresh group a pack, on a floor where packs roam.
    pub(super) fn form_pack(&mut self, ids: Vec<u32>) {
        if self.theme != Theme::HuntingGrounds || ids.is_empty() {
            return;
        }
        for a in self.actors.iter_mut().filter(|a| ids.contains(&a.id)) {
            // It attacks what it sees, whatever its kind is like elsewhere.
            a.mind.fixed = Some(Temperament::Aggressive);
            // Nor does it lie in wait, dug in or passing for gear.
            a.rules.b2.buried = false;
            a.rules.b2.disguise = None;
        }
        self.hunting_packs.push(HuntingPack::new(ids));
    }

    /// Whether this creature roams with a pack.
    pub fn in_hunting_pack(&self, a: &Actor) -> bool {
        !a.allied() && self.hunting_packs.iter().any(|p| p.members.contains(&a.id))
    }

    /// Whether `pos` is in the room the player arrived in, which the
    /// creature at `idx` mustn't walk into yet.
    pub(super) fn arrival_is_spared(&self, idx: usize, pos: (i32, i32)) -> bool {
        if self.theme != Theme::HuntingGrounds || self.floor_turns > ARRIVAL_SPARED_TURNS || self.arena {
            return false;
        }
        let a = &self.actors[idx];
        let room = self.arrival_room.and_then(|r| self.rooms.get(r));
        !a.is_player() && !a.allied() && room.is_some_and(|r| r.contains(pos) && !r.contains(a.pos))
    }

    /// The turn of a pack's creature that sees nobody to fight. False if it
    /// is in no pack.
    pub(super) fn prowl_with_pack(&mut self, idx: usize) -> bool {
        let id = self.actors[idx].id;
        let Some(p) = self.hunting_packs.iter().position(|p| p.members.contains(&id)) else { return false };
        let mut pack = std::mem::replace(&mut self.hunting_packs[p], HuntingPack::new(Vec::new()));
        pack.members.retain(|m| self.actor(*m).is_some_and(|a| !a.allied()));
        let split = self.pack_turn(idx, &mut pack);
        self.hunting_packs[p] = pack;
        self.hunting_packs.extend(split.map(|m| HuntingPack::new(vec![m])));
        true
    }

    /// `prowl_with_pack` for the creature at `idx` of `pack`. Returns whom
    /// the pack leaves behind, if anyone.
    fn pack_turn(&mut self, idx: usize, pack: &mut HuntingPack) -> Option<u32> {
        let (me, turn) = (self.actors[idx].pos, self.player_turns);
        // A packmate that is fighting is joined.
        let quarry = |a: &Actor| a.mind.target.and_then(|t| self.actor(t)).filter(|t| !t.swallowed()).map(|t| t.pos);
        let mates = pack.members.iter().filter_map(|m| self.actor(*m)).filter(|a| a.pos != me);
        if let Some(at) = mates.filter_map(quarry).min_by_key(|p| distance(me, *p)) {
            pack.best = i32::MAX;
            pack.since = turn;
            self.step_toward(idx, at);
            return None;
        }
        let room = pack.goal.and_then(|g| self.room_at(g)).map(|r| self.rooms[r]);
        let walking: Vec<(u32, (i32, i32))> = pack
            .members
            .iter()
            .filter_map(|m| self.actor(*m))
            .filter(|a| !a.swallowed())
            .map(|a| (a.id, a.pos))
            .collect();
        if room.is_none_or(|r| walking.iter().all(|(_, p)| r.contains(*p))) {
            self.pick_pack_goal(me, pack);
        }
        let goal = pack.goal?;
        if pack.steps.is_empty() {
            pack.steps = self.steps_round(goal, &pack.avoid).0;
        }
        // One that can't get there at all is the last of all.
        let far = |pack: &HuntingPack, p: (i32, i32)| {
            self.map.index(p).map(|i| pack.steps[i]).filter(|d| *d >= 0).unwrap_or(CUT_OFF)
        };
        let last = walking.iter().copied().max_by_key(|(_, p)| far(pack, *p))?;
        let (mine, behind) = (far(pack, me), far(pack, last.1));
        let left: i32 = walking.iter().map(|(_, p)| far(pack, *p)).sum();
        if left < pack.best {
            pack.best = left;
            pack.since = turn;
        } else if turn >= pack.since + PACK_PATIENCE {
            let nearest = walking.iter().map(|(_, p)| far(pack, *p)).min().unwrap_or(0);
            if behind - nearest > PACK_SPREAD {
                pack.members.retain(|m| *m != last.0);
                pack.best = i32::MAX;
                pack.since = turn;
                return Some(last.0);
            }
            pack.head_for(None, turn);
            return None;
        }
        if mine + PACK_SPREAD < behind {
            return None;
        }
        // Nearer if it can, else sideways, round whoever is in the way.
        let next = self.free_steps(idx).filter(|p| far(pack, *p) <= mine).min_by_key(|p| far(pack, *p));
        if let Some(next) = next {
            self.actors[idx].pos = next;
        }
        None
    }

    /// Send a pack to a random room among the farther half from `from`:
    /// not the stairs room, a special room or, while it is spared, the room
    /// the player arrived in, and not one behind those if it can help it.
    fn pick_pack_goal(&mut self, from: (i32, i32), pack: &mut HuntingPack) {
        pack.avoid = self.stairs_room.into_iter().chain(self.special.iter().map(|s| s.room)).collect();
        if self.floor_turns <= ARRIVAL_SPARED_TURNS {
            pack.avoid.extend(self.arrival_room);
        }
        let (steps, behind) = self.steps_round(from, &pack.avoid);
        let mut rooms: Vec<(bool, i32, (i32, i32))> = Vec::new();
        let here = self.room_at(from);
        for r in (0..self.rooms.len()).filter(|r| !pack.avoid.contains(r) && here != Some(*r)) {
            let tiles: Vec<(i32, i32)> = self.floor_tiles(r).collect();
            if tiles.is_empty() {
                continue;
            }
            let at = self.pick(&tiles);
            if let Some(i) = self.map.index(at).filter(|i| steps[*i] >= 0) {
                rooms.push((behind[i], -steps[i], at));
            }
        }
        rooms.sort();
        if rooms.iter().any(|r| !r.0) {
            rooms.retain(|r| !r.0);
        }
        rooms.truncate(rooms.len().div_ceil(2));
        let goal = (!rooms.is_empty()).then(|| self.pick(&rooms).2);
        pack.head_for(goal, self.player_turns);
    }

    /// Steps on foot from `from` to every tile (-1: none), round the rooms
    /// to `avoid`: only what can't be reached otherwise is reached through
    /// them. Second, which tiles those are, the rooms' own included. Every
    /// tile has a neighbour with fewer steps.
    fn steps_round(&self, from: (i32, i32), avoid: &[usize]) -> (Vec<i32>, Vec<bool>) {
        let n = (self.map.width * self.map.height) as usize;
        let (mut steps, mut behind) = (vec![-1; n], vec![false; n]);
        let Some(i) = self.map.index(from) else { return (steps, behind) };
        steps[i] = 0;
        let mut queue = std::collections::VecDeque::from([from]);
        let mut late: std::collections::VecDeque<((i32, i32), i32)> = Default::default();
        let mut through = false;
        loop {
            while let Some(cur) = queue.pop_front() {
                let d = self.map.index(cur).map_or(0, |i| steps[i]) + 1;
                for (dx, dy) in DIRECTIONS {
                    let next = (cur.0 + dx, cur.1 + dy);
                    let Some(i) = self.map.index(next).filter(|i| steps[*i] < 0) else { continue };
                    if !self.map.holds(next, Moves::ON_FOOT) {
                        continue;
                    }
                    if !through && avoid.iter().any(|r| self.rooms[*r].contains(next)) {
                        late.push_back((next, d));
                        continue;
                    }
                    steps[i] = d;
                    behind[i] = through;
                    queue.push_back(next);
                }
            }
            if through || late.is_empty() {
                return (steps, behind);
            }
            through = true;
            for (t, d) in late.drain(..) {
                if let Some(i) = self.map.index(t).filter(|i| steps[*i] < 0) {
                    steps[i] = d;
                    behind[i] = true;
                    queue.push_back(t);
                }
            }
        }
    }
}
