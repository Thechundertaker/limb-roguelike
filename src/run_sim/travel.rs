//! How the bot finds its way over a floor.

use super::*;

impl Bot<'_> {
    /// Where to next: loot, a creature to hunt, new ground, the guardian, the
    /// stairs.
    pub(super) fn travel(&mut self, g: &mut Game) -> Option<Action> {
        let me = g.player().pos;
        // Done with this tile, until more lies on it.
        if self.kills != g.kills {
            self.kills = g.kills;
            self.nooks = 0;
            self.dropped = 0;
        }
        self.skip.insert(me, lying(g, me));
        // Enough of this floor: only the way down counts now.
        let late = g.floor_turns > 3000;
        let sealed = !g.stairs_open();
        let body = &g.player().body;
        let carry = body.can_carry() && g.carried() < g.capacity();
        // What lies about, by tile.
        let mut wanted: HashSet<(i32, i32)> = HashSet::new();
        wanted.extend(g.mulch_piles.iter().map(|m| m.0));
        wanted.extend(g.floor.iter().map(|p| p.0));
        wanted.extend(g.floor_consumables.iter().map(|c| c.0));
        wanted.extend(
            g.floor_gear
                .iter()
                .filter(|x| {
                    !self.tried_gear.contains(&x.1.id)
                        && (carry && self.wants_to_throw(g, &x.1) || x.1.def.holdable() || x.1.armour().is_some())
                })
                .map(|x| x.0),
        );
        wanted.retain(|t| {
            g.has_explored(*t)
                && self.skip.get(t).is_none_or(|n| lying(g, *t) > *n)
                && *t != me
                && !(sealed && Self::is_guardian_room(g, *t))
        });
        // Creatures in sight that mind their own business.
        let mut prey: HashSet<(i32, i32)> = HashSet::new();
        if late {
            wanted.clear();
        }
        if self.style.clears && !late {
            for id in g.visible_enemies() {
                let Some(a) = g.actor(id) else { continue };
                let left = self.let_go(g, id);
                if a.role == Some(Role::Guardian)
                    || a.at_ease()
                    || left
                    || self.style.shy && a.role == Some(Role::Loner)
                    || sealed && Self::is_guardian_room(g, a.pos)
                {
                    continue;
                }
                prey.insert(a.pos);
            }
            // One that went out of sight: look where it was last.
            if let Some((id, t)) = self.quarry {
                if t == me || self.let_go(g, id) || sealed && Self::is_guardian_room(g, t) {
                    self.quarry = None;
                } else if prey.is_empty() {
                    prey.insert(t);
                }
            }
        }
        let moves = body.moves().wary();
        // One search over known ground for all of it.
        let w = g.map.width;
        let at = |p: (i32, i32)| (p.1 * w + p.0) as usize;
        let mut from: Vec<Option<(i32, i32)>> = vec![None; (w * g.map.height) as usize];
        let taken: HashSet<(i32, i32)> =
            g.actors.iter().filter(|a| g.in_view(a.pos) && !a.swallowed()).map(|a| a.pos).collect();
        from[at(me)] = Some(me);
        let mut queue = VecDeque::from([me]);
        let (mut loot, mut hunt, mut new, mut stairs) = (None, None, None, None);
        while let Some(c) = queue.pop_front() {
            if c != me {
                if wanted.contains(&c) && (loot.is_none() || self.goal == Some(c)) {
                    loot = Some(c);
                }
                if (new.is_none() || self.goal == Some(c))
                    && DIRS
                        .iter()
                        .any(|d| g.map.in_bounds(c.0 + d.0, c.1 + d.1) && !g.has_explored((c.0 + d.0, c.1 + d.1)))
                    && !self.skip.contains_key(&c)
                {
                    new = Some(c);
                }
                if stairs.is_none() && g.map.tile(c.0, c.1) == Tile::Stairs {
                    stairs = Some(c);
                }
            }
            for d in DIRS {
                let n = (c.0 + d.0, c.1 + d.1);
                if !g.map.holds(n, moves) || !g.has_explored(n) || from[at(n)].is_some() {
                    continue;
                }
                if prey.contains(&n) && hunt.is_none() {
                    from[at(n)] = Some(c);
                    hunt = Some(n);
                    continue;
                }
                // The guardian's room is for the end.
                if taken.contains(&n)
                    || sealed
                        && !self.guardian_on
                        && (Self::is_guardian_room(g, n) && !Self::is_guardian_room(g, me)
                            || g.map.tile(n.0, n.1) == Tile::Gate)
                {
                    continue;
                }
                from[at(n)] = Some(c);
                queue.push_back(n);
            }
        }
        let first = |to: (i32, i32)| {
            let mut s = to;
            while let Some(p) = from[at(s)] {
                if p == me {
                    break;
                }
                s = p;
            }
            Action::Move(s.0 - me.0, s.1 - me.1)
        };
        if let Some(t) = loot {
            // On the way to new ground, finish that first.
            self.goal = Some(t);
            self.why = "loot";
            return Some(first(t));
        }
        if let Some(t) = hunt {
            self.why = "hunt";
            let id = g.actor_at(t).filter(|a| g.player_sees(a.pos)).map(|a| a.id).or(self.quarry.map(|q| q.0));
            if let Some(id) = id {
                self.quarry = Some((id, t));
                let e = self.chase.entry(id).or_insert((0, 0));
                e.0 += 1;
                if e.0 > 40 {
                    self.dropped += 1;
                    *e = (0, g.player_turns + 150 * self.dropped as u64);
                }
            }
            return Some(first(t));
        }
        let known = g.stairs.filter(|s| g.has_explored(*s));
        if !sealed && !self.style.clears {
            if let Some(t) = stairs {
                return Some(first(t));
            }
        }
        // Someone going straight for the stairs explores toward them.
        if let (false, Some(t)) = (self.guardian_on, new) {
            if self.style.clears || known.is_none() || stairs.is_none() && !self.near_guardian(g) {
                let t = if self.style.clears { t } else { self.toward_stairs(g, &from).unwrap_or(t) };
                self.goal = Some(t);
                self.why = "explore";
                return Some(first(t));
            }
        }
        self.why = "guardian or stairs";
        if sealed {
            if !self.guardian_on {
                // Ready first: mulch, then the fight.
                self.guardian_on = true;
                if g.mulch > 0 && Self::health(body) < 0.97 {
                    if let Some(a) = self.mulch_heal(g) {
                        return Some(a);
                    }
                }
            }
            if self.v.guardian_health.is_none() && Self::is_guardian_room(g, me) {
                self.v.guardian_health = Some(Self::health(body));
            }
            if let Some(a) = self.to_machine(g) {
                return Some(a);
            }
            // The nearest of them, else the stairs.
            let mut guardians: Vec<(i32, (i32, i32))> = g
                .actors
                .iter()
                .filter(|a| a.body.has_seal() || g.is_floor_boss(a.id) || g.is_unfinished_guardian(a.id))
                .map(|a| (distance(me, a.pos), a.pos))
                .collect();
            guardians.sort();
            let goal =
                guardians.iter().find_map(|b| self.way(g, b.1)).or_else(|| g.stairs.and_then(|s| self.way(g, s)));
            return goal.map(|(s, _)| Action::Move(s.0, s.1));
        }
        if let Some(t) = stairs {
            return Some(first(t));
        }
        g.stairs.and_then(|s| self.way(g, s)).map(|(s, _)| Action::Move(s.0, s.1))
    }

    /// Toward the nearest main machine that still runs, and into it.
    fn to_machine(&self, g: &Game) -> Option<Action> {
        let me = g.player().pos;
        let machines = if g.under_the_trial().is_some() { g.map.tiles_of(Tile::MainMachine) } else { Vec::new() };
        if let Some(m) = machines.iter().find(|m| distance(me, **m) == 1) {
            return Some(Action::Move(m.0 - me.0, m.1 - me.1));
        }
        let beside = machines.iter().flat_map(|m| DIRS.map(|d| (m.0 + d.0, m.1 + d.1)));
        let (step, _) = beside.filter_map(|t| self.way(g, t)).min_by_key(|(_, far)| *far)?;
        Some(Action::Move(step.0, step.1))
    }

    pub(super) fn near_guardian(&self, g: &Game) -> bool {
        g.stairs_room.is_some_and(|r| g.rooms[r].distance_to(g.player().pos) <= 2)
    }

    /// The edge of known ground nearest the stairs.
    pub(super) fn toward_stairs(&self, g: &Game, from: &[Option<(i32, i32)>]) -> Option<(i32, i32)> {
        let s = g.stairs?;
        (0..from.len() as i32)
            .filter(|i| from[*i as usize].is_some())
            .map(|i| (i % g.map.width, i / g.map.width))
            .filter(|c| *c != g.player().pos && !self.skip.contains_key(c))
            .filter(|c| {
                DIRS.iter().any(|d| g.map.in_bounds(c.0 + d.0, c.1 + d.1) && !g.has_explored((c.0 + d.0, c.1 + d.1)))
            })
            .min_by_key(|c| (distance(*c, s), c.0, c.1))
    }
}
