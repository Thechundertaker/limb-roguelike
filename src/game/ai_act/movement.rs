//! Where a creature steps: roaming, fleeing and keeping its range.

use super::*;

impl Game {
    /// Whether the creature at `idx` may end a move on `pos`. A bound
    /// creature only moves inside its room (Chig: it never tries to
    /// leave); should it ever be outside, it may only move closer to the
    /// room. Every way a creature moves, or is moved, asks this.
    pub(in crate::game) fn may_enter(&self, idx: usize, pos: (i32, i32)) -> bool {
        if self.arrival_is_spared(idx, pos) {
            return false;
        }
        match self.tether(idx) {
            Some(room) => room.contains(pos) || room.distance_to(pos) < room.distance_to(self.actors[idx].pos),
            None => true,
        }
    }

    /// The tiles next to the creature at `idx` that it could step onto of
    /// its own accord: embers it shuns only from embers, with no other step.
    pub(in crate::game) fn free_steps(&self, idx: usize) -> impl Iterator<Item = (i32, i32)> + '_ {
        let me = self.actors[idx].pos;
        let free = move |p: &(i32, i32)| self.can_step(idx, *p) && !self.occupied(*p) && self.may_enter(idx, *p);
        let steps = move || DIRECTIONS.iter().map(move |(dx, dy)| (me.0 + dx, me.1 + dy)).filter(free);
        let caught = self.shuns(idx, me) && steps().all(|p| self.shuns(idx, p));
        steps().filter(move |p| caught || !self.shuns(idx, *p))
    }

    /// Step off embers the creature at `idx` shuns, if it is on some. True
    /// if it moved.
    pub(in crate::game) fn step_off_embers(&mut self, idx: usize) -> bool {
        let step = self.leave_embers(idx);
        if let Some(p) = step {
            self.actors[idx].pos = p;
        }
        step.is_some()
    }

    /// One step along the shortest path to `to`, if the next tile is free.
    /// A bound creature takes the step inside its room that gets closest
    /// instead, and stops at the room's edge. That is enough in any room
    /// of the plain halls: a rectangle, a circle and a triangle have no
    /// dents to get caught in, and a pillar (2x2 at most, with 2 floor
    /// tiles clear all round it) always leaves a nearer tile to one side
    /// (`ai_tests`: "a hunter comes round a pillar"). Themed rooms have
    /// pools, chasms, rows of tombs, rough edges and broken walls, so there it looks for a way
    /// through its room (`nearest_step`). With bars about, what it sees
    /// may be round a corner: it goes to the door that leads there, and
    /// doesn't press against them.
    pub(in crate::game) fn step_toward(&mut self, idx: usize, to: (i32, i32)) -> bool {
        let me = self.actors[idx].pos;
        let next = if self.tether(idx).is_some() && self.map.has_bars() {
            self.next_step(idx, to).filter(|p| self.may_enter(idx, *p))
        } else if self.tether(idx).is_some() && self.theme != Theme::Halls {
            if self.cut_off(idx) {
                self.next_step(idx, to)
            } else {
                self.nearest_step(idx, to)
            }
        } else if self.tether(idx).is_some() {
            // Nearest in steps, then as the crow flies, so that it ends up
            // squarely facing a target it can't reach.
            let far = |p: (i32, i32)| (distance(p, to), (p.0 - to.0).pow(2) + (p.1 - to.1).pow(2));
            self.free_steps(idx).min_by_key(|p| far(*p)).filter(|p| far(*p) < far(me))
        } else {
            self.next_step(idx, to)
        };
        let next = next.filter(|p| !self.arrival_is_spared(idx, *p));
        if let Some(next) = next {
            self.actors[idx].pos = next;
        }
        next.is_some()
    }

    /// Steps a body that moves like `moves` takes from the nearest of
    /// `sources` to every tile it
    /// was worked out for (-1 elsewhere), round walls but through
    /// creatures. The search stops once every tile of `until` has its
    /// distance, so nearby questions stay cheap on a big floor.
    pub(super) fn walk_distances(&self, moves: Moves, sources: &[(i32, i32)], until: &[(i32, i32)]) -> Vec<i32> {
        let w = self.map.width;
        let at = |p: (i32, i32)| (p.1 * w + p.0) as usize;
        let mut dist = vec![-1; (w * self.map.height) as usize];
        let mut queue = std::collections::VecDeque::new();
        for s in sources.iter().filter(|s| self.map.in_bounds(s.0, s.1)) {
            dist[at(*s)] = 0;
            queue.push_back(*s);
        }
        let mut left = until.iter().filter(|u| self.map.holds(**u, moves) && dist[at(**u)] < 0).count();
        while let Some(cur) = queue.pop_front() {
            if left == 0 {
                break;
            }
            for (dx, dy) in DIRECTIONS {
                let next = (cur.0 + dx, cur.1 + dy);
                if !self.map.holds(next, moves) || dist[at(next)] >= 0 {
                    continue;
                }
                dist[at(next)] = dist[at(cur)] + 1;
                if until.contains(&next) {
                    left -= 1;
                }
                queue.push_back(next);
            }
        }
        dist
    }

    /// The shortest way from `from` to `to` for a body that moves like
    /// `moves`, ignoring creatures: every step, the last one (`to`) first and the next one
    /// to take last. Empty if there is no way.
    pub(super) fn walk_route(&self, moves: Moves, from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
        if from == to || !self.map.holds(to, moves) {
            return Vec::new();
        }
        let dist = self.walk_distances(moves, &[from], &[to]);
        let at = |p: (i32, i32)| dist[(p.1 * self.map.width + p.0) as usize];
        let mut route = Vec::new();
        let mut cur = to;
        while at(cur) > 0 {
            route.push(cur);
            let back = DIRECTIONS
                .iter()
                .map(|(dx, dy)| (cur.0 + dx, cur.1 + dy))
                .find(|p| self.map.in_bounds(p.0, p.1) && at(*p) == at(cur) - 1);
            match back {
                Some(p) => cur = p,
                None => return Vec::new(),
            }
        }
        if cur == from {
            route
        } else {
            Vec::new()
        }
    }

    /// The free neighbouring tile that gets furthest from the nearest of
    /// `from`, if any gets further than staying put. Distance is counted
    /// in steps round walls. Where no step gets further at once (the
    /// corner of a corridor, where the way on is sideways), it takes a
    /// step that keeps its distance and has a further tile beyond it; so
    /// a creature counts as cornered only when it really has no way on.
    /// Failing that, one on embers at least gets off them.
    pub(in crate::game) fn step_away(&self, idx: usize, from: &[(i32, i32)]) -> Option<(i32, i32)> {
        let steps: Vec<(i32, i32)> = self.free_steps(idx).collect();
        if steps.is_empty() {
            return None;
        }
        self.further_step(idx, from, steps).or_else(|| self.leave_embers(idx))
    }

    pub(super) fn further_step(&self, idx: usize, from: &[(i32, i32)], steps: Vec<(i32, i32)>) -> Option<(i32, i32)> {
        let me = self.actors[idx].pos;
        // What it or whoever it runs from can cross counts as a way.
        let moves = self
            .actors
            .iter()
            .filter(|a| from.contains(&a.pos))
            .fold(self.moves(&self.actors[idx]), |m, a| m.or(self.moves(a)));
        // Distances are needed two steps out, for the look beyond.
        let around: Vec<(i32, i32)> = (-2..=2)
            .flat_map(|dy| (-2..=2).map(move |dx| (me.0 + dx, me.1 + dy)))
            .filter(|p| self.map.holds(*p, moves))
            .collect();
        let dist = self.walk_distances(moves, from, &around);
        // A tile nothing can walk to from them is as far as can be.
        let near = |p: (i32, i32)| match dist[(p.1 * self.map.width + p.0) as usize] {
            -1 => i32::MAX,
            d => d,
        };
        let further = steps.iter().copied().max_by_key(|p| near(*p)).filter(|p| near(*p) > near(me));
        if further.is_some() {
            return further;
        }
        let beyond = |p: (i32, i32)| {
            let next = DIRECTIONS.iter().map(move |(dx, dy)| (p.0 + dx, p.1 + dy));
            next.filter(|q| self.can_stand(idx, *q) && self.may_enter(idx, *q)).map(near).max().unwrap_or(0)
        };
        steps.into_iter().filter(|p| near(*p) == near(me)).max_by_key(|p| beyond(*p)).filter(|p| beyond(*p) > near(me))
    }

    /// Take the step `step_away` finds, if any. True if it moved.
    pub(super) fn flee_step(&mut self, idx: usize, from: &[(i32, i32)]) -> bool {
        let step = self.step_away(idx, from);
        if let Some(p) = step {
            self.actors[idx].pos = p;
        }
        step.is_some()
    }

    /// A step in a random direction, if one of a few tries is free; only
    /// onto tiles of `keep` if a room is given.
    pub(in crate::game) fn random_step_in(&mut self, idx: usize, keep: Option<Room>) {
        let me = self.actors[idx].pos;
        for _ in 0..4 {
            let (dx, dy) = DIRECTIONS[self.rng.range(0, 7) as usize];
            let p = (me.0 + dx, me.1 + dy);
            let kept = keep.is_none_or(|r| r.contains(p)) && self.may_enter(idx, p);
            if kept && self.map.is_walkable(p.0, p.1) && !self.shuns(idx, p) && !self.occupied(p) {
                self.actors[idx].pos = p;
                break;
            }
        }
    }

    /// Where a roaming creature heads next: a random floor tile of another
    /// room (so it crosses the floor and never dawdles in a doorway), a
    /// random tile of its own room if it is bound to it, or on a map
    /// without rooms any random floor tile.
    pub(super) fn roam_goal(&mut self, idx: usize) -> Option<(i32, i32)> {
        let me = self.actors[idx].pos;
        let room = match self.tether(idx) {
            Some(room) => Some(room),
            None if self.rooms.is_empty() => None,
            None => {
                let n = self.rooms.len();
                let mut r = self.rng.range(0, n as i32 - 1) as usize;
                if n > 1 && self.rooms[r].contains(me) {
                    r = (r + 1) % n;
                }
                Some(self.rooms[r])
            }
        };
        let (x, y) = match room {
            Some(r) => {
                let tiles = r.tiles();
                if tiles.is_empty() {
                    return None;
                }
                self.pick(&tiles)
            }
            None => (self.rng.range(1, self.map.width - 2), self.rng.range(1, self.map.height - 2)),
        };
        (self.map.is_walkable(x, y) && !self.shuns(idx, (x, y))).then_some((x, y))
    }

    /// A roaming creature walks to random spots across the map (Chig).
    /// It remembers its route; when another creature stands on its next
    /// step it walks round if that is short, else waits, and after
    /// `ROAM_PATIENCE` turns of waiting goes somewhere else.
    pub(super) fn roam(&mut self, idx: usize) {
        let me = self.actors[idx].pos;
        if self.actors[idx].mind.goal.is_none_or(|g| g == me) {
            let goal = self.roam_goal(idx);
            let mind = &mut self.actors[idx].mind;
            mind.goal = goal;
            mind.route.clear();
            mind.blocked = 0;
        }
        let Some(goal) = self.actors[idx].mind.goal else { return };
        if self.tether(idx).is_some() {
            if !self.step_toward(idx, goal) {
                self.actors[idx].mind.goal = None;
            }
            return;
        }
        if self.cut_off(idx) {
            self.step_toward(idx, goal);
            return;
        }
        // The route is stale after a fight or a shove moved it, or once it
        // can't take the next step (a wing lost).
        let mind = &self.actors[idx].mind;
        let fresh = mind.route.first() == Some(&goal)
            && mind
                .route
                .last()
                .is_some_and(|n| distance(me, *n) == 1 && self.can_stand(idx, *n) && !self.shuns(idx, *n));
        if !fresh {
            self.actors[idx].mind.route = self.walk_route(self.ways(idx), me, goal);
        }
        let Some(next) = self.actors[idx].mind.route.last().copied() else {
            self.actors[idx].mind.goal = None;
            return;
        };
        if !self.occupied(next) {
            let a = &mut self.actors[idx];
            a.pos = next;
            a.mind.route.pop();
            a.mind.blocked = 0;
            return;
        }
        // Someone is in the way: is there a short way round?
        let left = self.actors[idx].mind.route.len();
        if let Some(mut round) =
            self.path_by(self.ways(idx), me, goal).filter(|p| p.len() <= left + ROAM_DETOUR && !self.occupied(p[0]))
        {
            round.reverse();
            let a = &mut self.actors[idx];
            a.pos = round.pop().expect("a path has a first step");
            a.mind.route = round;
            a.mind.blocked = 0;
            return;
        }
        let mind = &mut self.actors[idx].mind;
        mind.blocked += 1;
        if mind.blocked >= ROAM_PATIENCE {
            mind.goal = None;
        }
    }

    // ---- Ranged gear ----

    /// A tier 2 or 3 creature with something to shoot keeps its distance:
    /// with nothing ready to fire it loads its launcher, steps back when
    /// the target is inside its longest range, and holds at that range.
    /// Only if it has room and is at least as fast as the target (GUESS).
    /// True if it used its turn.
    pub(super) fn kite(&mut self, idx: usize, t: usize) -> bool {
        let a = &self.actors[idx];
        if self.tier_of(a) < 2 {
            return false;
        }
        let Some(max) = self.kite_range(a) else { return false };
        let target = self.actors[t].pos;
        let d = distance(a.pos, target);
        if self.can_fire_now(idx, t) {
            return false;
        }
        if d > 1 && self.enemy_load(idx) {
            return true;
        }
        let a = &self.actors[idx];
        if self.actor_speed(a) < self.actor_speed(&self.actors[t]) || d > max {
            return false;
        }
        d == max || self.flee_step(idx, &[target])
    }

    /// The longest range of what a creature can shoot: natural ranged
    /// parts, and a launcher it has ammo for.
    pub(super) fn kite_range(&self, a: &Actor) -> Option<i32> {
        let natural = a.body.parts.iter().filter_map(|p| p.def.ranged.as_ref()).map(|r| r.range.max);
        let launchers = a
            .body
            .grips
            .iter()
            .filter(|g| g.gear.loaded.is_some() || self.ammo_for(a, &g.gear).is_some())
            .filter_map(|g| g.gear.launcher().map(|l| l.range.max));
        natural.chain(launchers).max()
    }
}
