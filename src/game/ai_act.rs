//! Enemy turns (enemy AI handoff, 2026-12-15): what a creature does on
//! its turn, from its temperament (who it fights or runs from) and its
//! intelligence tier (how it uses gear). Tier 1 fights like an animal and
//! throws what it holds; tier 2 loads and fires launchers and kites; tier
//! 3 also loots, grafts and heals. Numbers marked GUESS are proposals.

mod movement;
mod shooting;
mod upkeep;

use super::ai::*;
use super::*;

/// A creature gives up on whoever hit it once it has not seen them, nor
/// been hit, for this many of its turns. GUESS.
pub const FORGET_TURNS: u32 = 8;
/// A creature at rest (skittish with nothing near, territorial at home)
/// takes a random step this often, in percent. GUESS.
pub const IDLE_STEP_CHANCE: i32 = 30;
/// A territorial creature with nothing to fight counts as home within
/// this many tiles of where it spawned. GUESS.
pub const HOME_RADIUS: i32 = 2;

/// What a creature has decided to do this turn.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Plan {
    /// Fight the actor at this index.
    Fight(usize),
    /// Run from these tiles.
    Flee(Vec<(i32, i32)>),
    /// Walk back to where it spawned.
    Home,
    /// Wander the map.
    Roam,
    /// Hang about: a random step now and then.
    Idle,
    /// Nothing in sight to hunt: drift at random (and, at tier 3, loot).
    Prowl,
}

impl Game {
    /// One enemy turn.
    pub(crate) fn enemy_act(&mut self, idx: usize) {
        // Workshop: a statue stands still.
        if self.statue_act(idx) {
            return;
        }
        // Prison: one in chains does nothing.
        if self.act_in_chains(idx) {
            return;
        }
        // creature batch 2 (rulesa): held or swallowed, it fights where it is.
        if self.act_while_held(idx) {
            return;
        }
        // Item hits: netted, it fights where it stands.
        if self.act_while_netted(idx) {
            return;
        }
        // Item generation: pinned by a shot, it fights where it stands;
        // a Quick-loading launcher loads for free.
        if self.act_while_pinned(idx) {
            return;
        }
        // Webs: caught in one, it fights where it stands.
        if self.act_while_webbed(idx) {
            return;
        }
        // Paradise: a calm one leaves everyone alone.
        if self.act_while_calm(idx) {
            return;
        }
        self.load_quickly(idx);
        // Consistency audit, finding 23: a weapon worse than its bare
        // hands is dropped (no time taken).
        self.drop_weak_weapons(idx);
        // The player's allies have their own mind (`allies`).
        if self.actors[idx].allied() {
            self.ally_act(idx);
            return;
        }
        // Creature rules: raise dead, hidden creatures and burrowers,
        // thieving crows (`rules_ai_act`).
        if self.rules_ai_act(idx) {
            return;
        }
        self.mute = false;
        let id = self.actors[idx].id;
        let plan = self.plan(idx);
        let plan = self.boss_plan(idx, plan);
        // Aerie: it is up there until it wants someone, or flew off after
        // loot (a thief).
        self.actors[idx].rules.perched &= plan == Plan::Prowl && !self.map.is_mainland(self.actors[idx].pos);
        let seen = self.sees(0, self.actors[idx].pos);
        let me = self.actors[idx].pos;
        let target = match plan {
            Plan::Fight(t) => Some(t),
            _ => None,
        };
        self.actors[idx].mind.target = target.map(|t| self.actors[t].id);
        self.mute = !seen && target.is_none_or(|t| self.unseen(t));
        if target == Some(0) {
            self.cue_hunt(idx);
        }
        // Consumables: a carrier drinks a good potion that fits, or throws
        // a bad one at the player, before it carries out its plan.
        if self.enemy_potion(idx, &plan) {
            return;
        }
        match plan {
            Plan::Fight(t) => self.fight(idx, t),
            Plan::Flee(from) => {
                self.flee_step(idx, &from);
            }
            Plan::Home => {
                let home = self.actors[idx].mind.home;
                if !self.step_toward(idx, home) {
                    // Its own tile is taken or cut off: anywhere
                    // in its room will do.
                    if let Some(room) = self.ground(idx) {
                        self.step_toward(idx, room.center());
                    }
                }
            }
            Plan::Roam | Plan::Idle if self.leave_embers(idx).is_some() => {
                self.step_off_embers(idx);
            }
            Plan::Roam => self.roam(idx),
            // Aerie: the loner waits over its chasm.
            Plan::Prowl if self.actors[idx].rules.perched => {}
            // Not where nothing can get at it, unless it can shoot.
            Plan::Idle | Plan::Prowl if self.leave_gap(idx).is_some() => {
                if let Some(p) = self.leave_gap(idx) {
                    self.actors[idx].pos = p;
                }
            }
            Plan::Idle => {
                if self.rng.percent(IDLE_STEP_CHANCE) {
                    // A guard shuffling about stays in its room.
                    let keep =
                        self.ground(idx).filter(|_| self.temperament_of(&self.actors[idx]) == Temperament::Territorial);
                    self.random_step_in(idx, keep);
                }
            }
            Plan::Prowl => {
                // Tier 3 batch: stitching and head-taking come first.
                let busy = self.special_errand(idx) || self.tier_of(&self.actors[idx]) >= 3 && self.t3_errand(idx);
                if !busy && !self.step_off_embers(idx) && !self.prowl_with_pack(idx) {
                    self.random_step_in(idx, None);
                }
            }
        }
        // Creature batch 3: a poltergeist with nothing to fling moves slowly.
        self.end_of_enemy_act(id, me);
        // Tier 3 gathers the mulch it walks over, like the player.
        if let Some(i) = self.index_of(id) {
            if self.actors[i].pos != me && self.tier_of(&self.actors[i]) >= 3 {
                self.enemy_gather_mulch(i);
            }
        }
    }

    /// Decide what the creature at `idx` does this turn, from its
    /// temperament and who it can see.
    pub(super) fn plan(&mut self, idx: usize) -> Plan {
        // t3ai: tier 3 retreat, rally and picking its fights come first.
        if let Some(p) = self.t3ai_plan(idx) {
            return p;
        }
        // The Gallery: one who only watches runs.
        if let Some(p) = self.watcher_plan(idx) {
            return p;
        }
        // Hive, Paradise: called by an alarm, it goes for the player.
        if let Some(p) = self.alarm_plan(idx) {
            return p;
        }
        let temper = self.temperament_of(&self.actors[idx]);
        let me = self.actors[idx].pos;
        let since_hit = self.actors[idx].mind.since_hit;
        // Whoever hit it, while they live and it remembers them.
        // (creature batch 2, rulesa: a swallowed actor can't be targeted.)
        let mut foe =
            self.actors[idx].mind.foe.and_then(|id| self.index_of(id)).filter(|i| !self.actors[*i].swallowed());
        let foe_seen = foe.filter(|f| self.can_target(idx, *f));
        if foe.is_some() && foe_seen.is_none() && since_hit >= FORGET_TURNS {
            foe = None;
        }
        if foe.is_none() {
            self.actors[idx].mind.foe = None;
        }
        // Every creature it can see that passes `want`, nearest first
        // (the player wins ties). Its sight range is worked out once
        // here, not again for every creature on the floor (`sees_within`
        // is `sees` with the range handed in).
        let vision = self.actor_vision(&self.actors[idx]);
        let sense = self.actors[idx].body.sense_range();
        let seen = |g: &Game, want: &dyn Fn(&Actor) -> bool| -> Vec<usize> {
            let mut v: Vec<usize> = (0..g.actors.len())
                .filter(|i| {
                    *i != idx
                        && !g.actors[*i].swallowed()
                        && (distance(me, g.actors[*i].pos) <= sense || g.sees_within(idx, vision, g.actors[*i].pos))
                        && !g.overlooks(idx, *i)
                        && want(&g.actors[*i])
                })
                .collect();
            v.sort_by_key(|i| (distance(me, g.actors[*i].pos), *i));
            v
        };
        // Tier 3 batch: a lich and its stitched horrors never target each other.
        // Horrors of two different liches are not kin (`treats_as_kin`).
        // The player's allies count as the player.
        let foreign = |g: &Game, a: &Actor| !g.spares(&g.actors[idx], a);
        let other_species = |g: &Game, a: &Actor| a.is_player() || a.allied() || foreign(g, a);
        let aggressive_other = |g: &Game, a: &Actor| {
            a.is_player() || a.allied() || (foreign(g, a) && g.temperament_of(a) == Temperament::Aggressive)
        };
        // Who it fought last turn, if it can still see them.
        let last = self.actors[idx].mind.target.and_then(|id| self.index_of(id)).filter(|t| self.can_target(idx, *t));
        match temper {
            Temperament::Aggressive => {
                // It hunts the player and other species on sight (never
                // its own), the nearest first (GUESS); whoever hit it
                // comes before that.
                if let Some(f) = foe_seen {
                    return Plan::Fight(f);
                }
                if let Some(t) = seen(self, &|a| other_species(self, a)).first() {
                    return Plan::Fight(*t);
                }
                foe.map_or(Plan::Prowl, Plan::Fight)
            }
            Temperament::Roaming => {
                if let Some(f) = foe.or(last) {
                    return Plan::Fight(f);
                }
                let near = seen(self, &|a| aggressive_other(self, a));
                match near.first() {
                    Some(t) if distance(me, self.actors[*t].pos) <= ROAMING_RADIUS => Plan::Fight(*t),
                    _ => Plan::Roam,
                }
            }
            Temperament::Territorial => {
                // Hit, it fights back wherever that takes it, until it has
                // gone unhit for a few turns (GUESS).
                if let Some(f) = foe.filter(|_| since_hit < SKITTISH_FIGHT_TURNS) {
                    return Plan::Fight(f);
                }
                let home = self.actors[idx].mind.home;
                // Its ground is its room (Chig), or without one (the
                // arena, a follower) a circle round where it spawned.
                // `away`: how far it is from its ground; `leash`: how far
                // it will chase; `rest`: how close counts as back home.
                let room = self.ground(idx);
                let (away, leash, rest) = match room {
                    Some(r) => (r.distance_to(me), ROOM_LEASH, 0),
                    None => (distance(me, home), TERRITORY_LEASH, HOME_RADIUS),
                };
                // Past its leash it gives up and walks all the way back
                // before it will engage again (`goal` marks the walk).
                if away > leash {
                    self.actors[idx].mind.foe = None;
                    self.actors[idx].mind.goal = Some(home);
                }
                if self.actors[idx].mind.goal.is_some() {
                    if away > rest {
                        return Plan::Home;
                    }
                    self.actors[idx].mind.goal = None;
                }
                if let Some(f) = foe_seen.or(last) {
                    return Plan::Fight(f);
                }
                // Whoever it sees on its ground, the nearest first.
                let trespasses = |p: (i32, i32)| match room {
                    Some(r) => r.distance_to(p) <= ROOM_AGGRO,
                    None => distance(me, p) <= TERRITORY_AGGRO,
                };
                let near = seen(self, &|a| other_species(self, a));
                match near.iter().find(|t| trespasses(self.actors[**t].pos)) {
                    Some(t) => Plan::Fight(*t),
                    None if away > rest => Plan::Home,
                    None => Plan::Idle,
                }
            }
            Temperament::Skittish => {
                // Hit, it fights back until 3 turns pass without another
                // hit (Chig).
                if let Some(f) = foe.filter(|_| since_hit < SKITTISH_FIGHT_TURNS) {
                    return Plan::Fight(f);
                }
                self.actors[idx].mind.foe = None;
                let threats = seen(self, &|a| aggressive_other(self, a));
                if threats.is_empty() {
                    return Plan::Idle;
                }
                let from: Vec<(i32, i32)> = threats.iter().map(|t| self.actors[*t].pos).collect();
                if self.step_away(idx, &from).is_some() {
                    return Plan::Flee(from);
                }
                // Cornered: it fights (Chig).
                match threats.iter().find(|t| distance(me, self.actors[**t].pos) == 1) {
                    Some(t) => Plan::Fight(*t),
                    None => Plan::Idle,
                }
            }
        }
    }

    /// Whether the creature at `idx` can go for the one at `t`: on the map
    /// (not swallowed), seen, and not hidden from it (`overlooks`).
    pub(super) fn can_target(&self, idx: usize, t: usize) -> bool {
        !self.actors[t].swallowed()
            && (self.sees(idx, self.actors[t].pos) || self.senses(idx, t))
            && !self.overlooks(idx, t)
    }

    /// Fight the actor at `t`: shoot, throw, kite, leap, bump or chase.
    pub(super) fn fight(&mut self, idx: usize, t: usize) {
        let tier = self.tier_of(&self.actors[idx]);
        let (me, target) = (self.actors[idx].pos, self.actors[t].pos);
        let d = distance(me, target);
        // t3ai: a tier 3 creature calls its shots (a head shot takes aim
        // for a turn first).
        if self.t3ai_called_shot(idx, t) {
            return;
        }
        if !self.sees(idx, target) {
            if !self.enemy_wall_step(idx, target) {
                self.step_toward(idx, target);
            }
            return;
        }
        // On embers it would rather not be on, it keeps going instead of
        // standing there to shoot.
        if d > 1 && self.shuns(idx, me) && self.step_toward(idx, target) {
            return;
        }
        if tier >= 3 && d > 1 && self.actors[idx].rules.t3.t3ai_call.is_none() && self.t3_heal(idx) {
            return;
        }
        // Tier 3 batch: a lich stitches, a dullahan takes heads, while its
        // target is still far off.
        if d >= super::tier3::ERRAND_DISTANCE && self.special_errand(idx) {
            return;
        }
        // Creature batch 3: a poltergeist keeps its distance until it has
        // something to fling.
        if self.poltergeist_fight(idx, t) {
            return;
        }
        if self.kite(idx, t) {
            return;
        }
        // Only tier 3 minds who else its shot might hit.
        let clear = tier < 3 || self.clear_shot(idx, t);
        if clear && (self.enemy_try_ranged(idx, t) || self.enemy_gear_ranged(idx, t)) {
            return;
        }
        if self.enemy_moves(idx, t, clear) {
            return;
        }
        // (Asked of the body directly: `best_attack` gives none exactly
        // when the body has no attack, and working out every attack's
        // chance to hit just to learn that was a tenth of a turn's cost.)
        if self.actors[idx].body.attacks().is_empty() && !self.actors[idx].rules.alien.is_alien() {
            // Nothing left to attack with: back away. (An alien's limbs are
            // never destroyed, so it could run from the player for good.)
            self.flee_step(idx, &[target]);
            return;
        }
        if d == 1 {
            self.bump(idx, t);
            return;
        }
        // Item hits: a reach weapon strikes from 2 tiles.
        if d == 2 && self.fight_from_reach(idx, t) {
            return;
        }
        self.step_toward(idx, target);
    }

    /// The room a creature belongs to, if it has one.
    fn ground(&self, idx: usize) -> Option<Room> {
        self.actors[idx].mind.room.and_then(|r| self.rooms.get(r).copied())
    }

    /// The room a bound creature (the backfill creature) must stay in.
    fn tether(&self, idx: usize) -> Option<Room> {
        self.ground(idx).filter(|_| self.actors[idx].mind.bound)
    }
}

impl Actor {
    /// Its hurt parts that its mulch can pay to heal.
    pub(super) fn healable(&self) -> impl Iterator<Item = &Part> + '_ {
        self.body.parts.iter().filter(|p| p.can_mend() && p.heal_cost() > 0 && p.heal_cost() <= self.mind.mulch)
    }
}

/// The average melee damage of a piece of gear (0 for none): how tier 3
/// ranks weapons.
pub(super) fn melee_average(g: &Gear) -> f32 {
    g.melee().map_or(0.0, |m| (m.damage.0 + m.damage.1) as f32 / 2.0)
}

/// How a tier 3 creature takes a loose part.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Graft {
    /// Into this empty slot of this holder.
    Attach(PartId, usize),
    /// In place of this part.
    Swap(PartId),
}

/// How a tier 3 creature equips something from its pack.
#[derive(Clone, Copy, Debug)]
enum Equip {
    Wear(PartId),
    Hold(PartId),
    Replace(GearId, PartId),
}

#[cfg(test)]
mod tests;
