//! Tier 3 creatures healing, grafting and equipping.

use super::*;

impl Game {
    /// Spend mulch to heal the most hurt part it can afford (1 turn).
    pub(super) fn t3_heal(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        let part = a
            .healable()
            .filter(|p| !self.rot_blocks_mulch(idx, p.id))
            .max_by_key(|p| p.max_hp() - p.hp)
            .map(|p| (p.id, p.heal_cost(), p.name()));
        let Some((id, cost, name)) = part else { return false };
        let a = &mut self.actors[idx];
        a.mind.mulch -= cost;
        a.body.heal(id);
        let line = format!("The {} spends {cost} mulch and heals its {name}.", a.name());
        self.message(line);
        true
    }

    /// What a tier 3 creature does with nobody to fight: heal, graft a
    /// better part lying under it, equip better gear, pick gear up, or
    /// walk to loot it can see. True if it used its turn.
    pub(super) fn t3_errand(&mut self, idx: usize) -> bool {
        if self.t3_heal(idx) || self.t3_graft(idx) || self.t3_equip(idx) || self.t3_pick_up(idx) {
            return true;
        }
        let me = self.actors[idx].pos;
        let worth = |p: &Part| self.graft_plan(&self.actors[idx].body, p).is_some();
        let room = self.actors[idx].mind.pack.len() < self.actors[idx].body.carry_capacity();
        // Sight is checked first: working out whether a part is worth
        // grafting is slow, and most of the floor's litter is out of view.
        let wanted = |p: &(i32, i32)| *p != me && self.sees(idx, *p) && !self.occupied(*p);
        let parts = self.floor.iter().filter(|(pos, p)| wanted(pos) && worth(p)).map(|(pos, _)| *pos);
        let gear = self.floor_gear.iter().filter(|(_, g)| room && !g.is_junk()).map(|(pos, _)| *pos);
        let mulch = self.mulch_piles.iter().map(|(pos, _)| *pos);
        let goal = parts.chain(gear).chain(mulch).filter(wanted).min_by_key(|p| distance(me, *p));
        goal.is_some_and(|g| self.step_toward(idx, g))
    }

    /// How a tier 3 body would take a loose part: into an empty slot of
    /// its kind (holder, slot), or in place of its weakest part of the
    /// same category if the loose part has higher effectiveness (GUESS).
    /// Heads are left alone. A swap must also leave the whole body
    /// stronger: what hangs from the old part falls off when the new one
    /// has no slot for it (an arm's hand, and the weapon in it, for a
    /// bug's leg), and that is no improvement (GUESS).
    pub(super) fn graft_plan(&self, body: &Body, part: &Part) -> Option<Graft> {
        let kind = part.category();
        // An alien never grafts anything on (Chig).
        if kind == Category::Head || part.is_alien() || body.core.is_some() {
            return None;
        }
        if let Some((holder, slot)) = body.parts.iter().find_map(|h| h.free_slot(kind).map(|i| (h.id, i))) {
            return Some(Graft::Attach(holder, slot));
        }
        let now = body.total_effectiveness();
        // dinos_a: a swap that drops held gear is no improvement either (a
        // fast dinosaur leg in an arm slot, its hand no longer a hand).
        let stronger = |old: PartId| {
            body.preview_swap(old, part)
                .is_some_and(|mut after| after.check_grips().is_empty() && after.total_effectiveness() > now)
        };
        body.parts
            .iter()
            .skip(1)
            // A guardian never swaps its seal away: a seal only ever crumbles.
            .filter(|p| {
                !p.left_alone() && p.category() == kind && p.effectiveness() < part.effectiveness() && stronger(p.id)
            })
            .min_by(|a, b| a.effectiveness().total_cmp(&b.effectiveness()))
            .map(|p| Graft::Swap(p.id))
    }

    /// Graft the best part lying under it that improves its body: 1 turn
    /// into an empty slot, 5 turns for a swap (Chig: normal turn costs).
    pub(super) fn t3_graft(&mut self, idx: usize) -> bool {
        let pos = self.actors[idx].pos;
        let mut here: Vec<usize> = (0..self.floor.len()).filter(|i| self.floor[*i].0 == pos).collect();
        here.sort_by(|a, b| self.floor[*b].1.effectiveness().total_cmp(&self.floor[*a].1.effectiveness()));
        // The first one worth taking (a failed graft waits for next turn).
        let Some((i, plan)) = here
            .into_iter()
            .find_map(|i| self.graft_plan(&self.actors[idx].body, &self.floor[i].1).map(|plan| (i, plan)))
        else {
            return false;
        };
        let (_, part) = self.floor.remove(i);
        let (name, part_name) = (self.actors[idx].name(), part.name());
        let line = match plan {
            Graft::Attach(holder, slot) => self.actors[idx]
                .body
                .attach(holder, slot, part.clone())
                .ok()
                .map(|()| format!("The {name} grafts the {part_name} onto itself.")),
            Graft::Swap(old) => {
                let old_name = self.actors[idx].body.part(old).map_or("", |p| p.name());
                self.actors[idx].body.swap(old, part.clone()).ok().map(|loose| {
                    self.floor.extend(loose.into_iter().map(|p| (pos, p)));
                    self.actors[idx].mind.extra_cost = SWAP_COST - TURN;
                    format!("The {name} swaps its {old_name} for the {part_name}.")
                })
            }
        };
        match line {
            Some(line) => {
                self.message(line);
                true
            }
            None => {
                self.floor.push((pos, part));
                false
            }
        }
    }

    /// Equip something better from its pack (1 turn): armour onto a bare
    /// part, a launcher or weapon into a free hand, or a weapon in place
    /// of a weaker held one.
    pub(crate) fn t3_equip(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        let body = &a.body;
        let free_hand = |size: i32| {
            body.hands().into_iter().find(|h| {
                body.grip_of(*h).is_none()
                    && body.hands_for(*h, size).is_ok_and(|hs| hs.iter().all(|x| body.grip_of(*x).is_none()))
            })
        };
        let mut choice: Option<(usize, Equip)> = None;
        // Item generation (Chig 33): the pack's best items by item points first.
        let mut order: Vec<usize> = (0..a.mind.pack.len()).collect();
        order.sort_by(|x, y| a.mind.pack[*y].points().total_cmp(&a.mind.pack[*x].points()));
        for i in order {
            let g = &a.mind.pack[i];
            if g.armour().is_some() {
                if let Some(p) = body.parts.iter().find(|p| body.can_wear_free(p.id, g)) {
                    choice = Some((i, Equip::Wear(p.id)));
                    break;
                }
                // In place of worn armour worth fewer item points.
                let ring = g.armour().is_some_and(|x| x.ring);
                let worn_pts =
                    |p: &Part| if ring { p.ring.as_ref() } else { p.armour.as_ref() }.map_or(0.0, |w| w.points());
                let swap = body
                    .parts
                    .iter()
                    .filter(|p| body.wear_check(p.id, g).is_ok() && worn_pts(p) < g.points())
                    .min_by(|x, y| worn_pts(x).total_cmp(&worn_pts(y)));
                if let Some(p) = swap {
                    choice = Some((i, Equip::Wear(p.id)));
                    break;
                }
            } else if g.def.holdable() {
                let usable = g.launcher().is_none() || g.loaded.is_some() || self.ammo_for(a, g).is_some();
                if !usable {
                    continue;
                }
                if let Some(h) = free_hand(g.size()) {
                    // Finding 23: not a weapon worse than the bare hand
                    // (a launcher it can fire is worth the hand).
                    if g.launcher().is_none() && crate::game::weapon_would_weaken(body, h, g) {
                        continue;
                    }
                    choice = Some((i, Equip::Hold(h)));
                    break;
                }
                if g.launcher().is_some() {
                    continue;
                }
                // In place of the held weapon with the fewest item points
                // it beats (item generation, Chig 33), and never one worse
                // than the bare hand: it would only be dropped again
                // (finding 23). A held shield is kept.
                let better = |o: &&crate::body::Grip| {
                    o.gear.launcher().is_none()
                        && o.gear.def.shield.is_none()
                        && !o.gear.roll.cursed // item generation: a cursed weapon stays
                        && o.gear.size() >= g.size()
                        && g.points() > o.gear.points()
                        && crate::game::worth_in_hand(body, o.hands[0], g).is_some_and(|(armed, bare)| armed >= bare || body.given_gear == Some(g.id))
                };
                let worse = body.grips.iter().filter(better).min_by(|x, y| x.gear.points().total_cmp(&y.gear.points()));
                if let Some(o) = worse {
                    choice = Some((i, Equip::Replace(o.gear.id, o.hands[0])));
                    break;
                }
            }
        }
        let Some((i, how)) = choice else { return false };
        let a = &mut self.actors[idx];
        let g = a.mind.pack.remove(i);
        let (name, label) = (a.name(), g.label());
        let result = match how {
            Equip::Wear(part) => a.body.wear(part, g).map(|old| old.into_iter().collect::<Vec<Gear>>()),
            Equip::Hold(hand) => a.body.hold(hand, g),
            Equip::Replace(old, hand) => {
                let dropped = a.body.release(old);
                let held = a.body.hold(hand, g);
                // Whether or not the new one fits, the old one goes back
                // in the pack rather than vanishing.
                match held {
                    Ok(mut back) => {
                        back.extend(dropped);
                        Ok(back)
                    }
                    Err(e) => {
                        a.mind.pack.extend(dropped);
                        Err(e)
                    }
                }
            }
        };
        match result {
            Ok(back) => {
                a.mind.pack.extend(back);
                self.message(format!("The {name} equips the {label}."));
                true
            }
            Err((g, _)) => {
                // It didn't fit after all: drop it rather than try forever.
                let pos = a.pos;
                self.floor_gear.push((pos, g));
                false
            }
        }
    }

    /// Pick up one piece of gear lying under it, if it has room to carry
    /// it (the player's carry rules). 1 turn.
    pub(super) fn t3_pick_up(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        if a.mind.pack.len() >= a.body.carry_capacity() {
            return false;
        }
        let pos = a.pos;
        // Item generation (Chig 33): the one worth the most item points.
        let here =
            (0..self.floor_gear.len()).filter(|i| self.floor_gear[*i].0 == pos && !self.floor_gear[*i].1.is_junk());
        let Some(i) = here.max_by(|x, y| self.floor_gear[*x].1.points().total_cmp(&self.floor_gear[*y].1.points()))
        else {
            return false;
        };
        let (_, g) = self.floor_gear.remove(i);
        let line = format!("The {} picks up the {}.", self.actors[idx].name(), g.label());
        self.message(line);
        let pack = &mut self.actors[idx].mind.pack;
        match pack.iter_mut().find(|o| o.stacks_with(&g)) {
            Some(stack) => stack.count += g.count,
            None => pack.push(g),
        }
        true
    }
}
