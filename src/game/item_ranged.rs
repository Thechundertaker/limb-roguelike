//! Item generation, ranged items (handoff
//! `item-generation-build-handoff.md`): bolts and darts, the crossbow's
//! reload turn, slings firing rocks, thrown stacks, the ranged affixes
//! (Returning, Volley, Pinning, Unbreaking, Quick-loading, Ricochet; Far-
//! flying and True live in the `Gear` getters) and the Make ammo action.
//!
//! Reload model: a shot from a launcher with `LauncherDef::reload` sets
//! `Gear::reloading`; a reloading launcher offers no shot
//! (`Body::ranged_attacks` skips it) until `Action::Reload` (1 turn) or
//! loading more ammo into it (`Action::Equip`, the usual equip cost)
//! clears it. A creature spends its turn reloading where it would load.
//! Quick-loading launchers never need the reload turn and load for free.

use super::*;
use crate::item_roll::Affix;
use crate::items::{AmmoDef, AmmoKind, GearDef};
use crate::status::{Inflict, StatusKind};

/// The ammo stats of a piece of gear that loads into a launcher: real
/// ammo, or a rock, which a stone launcher fires as stone ammo dealing
/// its thrown damage (Chig 31).
pub(crate) fn ammo_def(g: &Gear) -> Option<AmmoDef> {
    if let Some(a) = g.def.ammo {
        return Some(a);
    }
    if std::ptr::eq(g.def, &items::ROCK) {
        let (damage, damage_type) = items::ROCK.thrown?;
        return Some(AmmoDef { kind: AmmoKind::Stone, damage, damage_type });
    }
    None
}

/// Whether `g` loads into a launcher for `kind`.
pub(crate) fn fits_launcher(g: &Gear, kind: AmmoKind) -> bool {
    ammo_def(g).is_some_and(|a| a.kind == kind)
}

/// The plain ammo base of a kind (the first in `ALL_GEAR`).
pub(crate) fn ammo_base(kind: AmmoKind) -> Option<&'static GearDef> {
    items::ALL_GEAR.iter().copied().find(|d| d.ammo.is_some_and(|a| a.kind == kind))
}

/// Something made only to be thrown (throwing stars, bolas, a net, a
/// rock): not held, worn or loaded. A creature carries these in its pack.
pub(crate) fn thrown_only(g: &Gear) -> bool {
    g.def.thrown.is_some() && !g.def.holdable() && g.def.armour.is_none() && g.def.ammo.is_none()
}

/// Mulch one Make ammo stack of `kind` costs: `mulch_cost` a shot.
pub(crate) fn make_ammo_cost(kind: AmmoKind) -> u32 {
    kind.mulch_cost() * items::AMMO_STACK
}

/// The ranged affixes on a shot: of the thrown thing itself, or of the
/// launcher that fired it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Flight {
    pub returning: bool,
    pub unbreaking: bool,
    pub pinning: bool,
    pub ricochet: bool,
}

impl Flight {
    fn of(g: &Gear, thrown: bool) -> Flight {
        Flight {
            returning: thrown && g.has(Affix::Returning),
            unbreaking: g.has(Affix::Unbreaking),
            pinning: g.has(Affix::Pinning),
            ricochet: g.has(Affix::Ricochet),
        }
    }
}

impl Game {
    /// The `Flight` of a shot by the actor at `att`: fired ammo takes the
    /// held launcher's (the attack's weapon); thrown gear its own (one
    /// thrown from a stack has a new id, so it goes by what is held).
    pub(super) fn flight_of(&self, att: usize, atk: &Attack, projectile: Option<&Projectile>) -> Flight {
        let Some(w) = atk.weapon else { return Flight::default() };
        if let Some(grip) = self.actors[att].body.grip_with(w).filter(|g| g.gear.launcher().is_some()) {
            return Flight::of(&grip.gear, false);
        }
        match projectile {
            Some(Projectile::Gear(g)) => Flight::of(g, true),
            _ => Flight::default(),
        }
    }

    /// `fly_at`, returning the id and the tile of whoever the shot was
    /// rolled against (where a projectile lands on a hit), and pinning it
    /// on a hit with Pinning.
    pub(super) fn fly_from(
        &mut self,
        att: usize,
        def: usize,
        atk: &Attack,
        chance: i32,
        flight: Flight,
    ) -> (u32, (i32, i32), Option<i32>) {
        let positions: Vec<(u32, (i32, i32))> = self.actors.iter().map(|a| (a.id, a.pos)).collect();
        let att_id = self.actors[att].id;
        let (id, dealt) = self.fly_at(att, def, atk, chance);
        let at = positions.iter().find(|(i, _)| *i == id).map_or(self.actors[0].pos, |(_, p)| *p);
        if flight.pinning && dealt.is_some() {
            self.pin_target(att_id, id, atk);
        }
        (id, at, dealt)
    }

    /// Pinning: the creature `victim` can't move on its next turn.
    fn pin_target(&mut self, att_id: u32, victim: u32, atk: &Attack) {
        let Some(v) = self.index_of(victim) else { return };
        let source = if att_id == PLAYER_ID { "you" } else { self.actor(att_id).map_or("something", |a| a.name()) };
        let cause =
            if att_id == PLAYER_ID { format!("your {}", atk.source_name) } else { format!("the {}", atk.source_name) };
        self.inflict(v, Inflict::new(StatusKind::Pinned, 0, PIN_TURNS), source, &cause, None);
    }

    /// Where thrown or fired gear that survived its flight ends up:
    /// Ricochet sends it on after a kill, Returning brings it back to its
    /// thrower. Returns it if it lands on the floor as usual.
    pub(super) fn land_projectile(
        &mut self,
        att_id: u32,
        hit: (u32, (i32, i32)),
        was_hit: bool,
        atk: &Attack,
        flight: Flight,
        g: Gear,
    ) -> Option<Gear> {
        let (hit_id, hit_at) = hit;
        let att = self.index_of(att_id)?;
        let mut g = g;
        if flight.ricochet && was_hit && self.index_of(hit_id).is_none() {
            if let Some(next) = self.ricochet_target(att, hit_at, atk) {
                let line = format!("The {} carries on at {}!", g.name(), self.object(next));
                self.message(line);
                let chance = self.enemy_shot_chance(att, next, atk);
                self.loose(att, next, atk, chance, Some(Projectile::Gear(g)));
                return None;
            }
        }
        if flight.returning {
            g = match self.return_to_thrower(att, atk.source, g) {
                Ok(()) => return None,
                Err(g) => g,
            };
        }
        Some(g)
    }

    /// Ricochet: the nearest foe of the actor at `att` on the line from it
    /// through `from`, beyond `from`, within the attack's range, in a
    /// clear line of fire.
    fn ricochet_target(&self, att: usize, from: (i32, i32), atk: &Attack) -> Option<usize> {
        let me = self.actors[att].pos;
        let (dx, dy) = (from.0 - me.0, from.1 - me.1);
        let max = atk.range.map_or(1, |r| r.max);
        let gone = distance(me, from);
        if gone == 0 || gone >= max {
            return None;
        }
        // Far enough along the same line to cover the whole range.
        let k = max / gone + 1;
        let end = (me.0 + dx * k, me.1 + dy * k);
        for t in crate::map::line_between(me, end).into_iter().chain([end]) {
            let d = distance(me, t);
            if d <= gone {
                continue;
            }
            if d > max {
                return None;
            }
            if let Some(i) = self.actors.iter().position(|a| a.pos == t && !a.swallowed() && !self.is_hidden(a)) {
                let ok = self.hostile(&self.actors[att], &self.actors[i]) && self.map.line_of_sight(me, t);
                return ok.then_some(i);
            }
            // A wall, or tall plants: whoever stands at their edge is hit, no
            // one past it.
            if !self.map.is_open(t.0, t.1) {
                return None;
            }
        }
        None
    }

    /// Returning: thrown gear flies back to the hand that threw it if
    /// that hand is free (and it can be held), else into the pack. Err
    /// gives it back if it can't (the thrower's pack is full: it lands).
    fn return_to_thrower(&mut self, att: usize, hand: PartId, g: Gear) -> Result<(), Gear> {
        let name = g.name();
        let free = self.actors[att].body.part(hand).is_some() && self.actors[att].body.grip_of(hand).is_none();
        let g = if g.def.holdable() && free {
            match self.actors[att].body.hold(hand, g) {
                Ok(freed) => {
                    // A big weapon may take a helper hand back from
                    // something else it held.
                    for f in freed {
                        if att == 0 {
                            self.stash_freed(f);
                        } else {
                            self.actors[att].mind.pack.push(f);
                        }
                    }
                    let line = if att == 0 {
                        format!("The {name} flies back into your hand.")
                    } else {
                        format!("The {name} flies back into the {}'s grip.", self.actors[att].name())
                    };
                    self.message(line);
                    return Ok(());
                }
                Err((g, _)) => g,
            }
        } else {
            g
        };
        if att == 0 {
            if !self.gear.iter().any(|s| s.stacks_with(&g)) && self.carried() >= self.capacity() {
                return Err(g);
            }
            self.stash_gear(g);
            self.message(format!("The {name} flies back to you."));
        } else {
            let pack = &mut self.actors[att].mind.pack;
            match pack.iter_mut().find(|o| o.stacks_with(&g)) {
                Some(s) => s.count += g.count,
                None => pack.push(g),
            }
            let line = format!("The {name} flies back to the {}.", self.actors[att].name());
            self.message(line);
        }
        Ok(())
    }

    // ---- Firing ----

    /// Take one shot's ammo (a fresh id, count 1) out of the launcher
    /// `launcher` held by the actor at `idx`.
    pub(super) fn take_shot_ammo(&mut self, idx: usize, launcher: GearId) -> Option<Gear> {
        let new_id = self.ids.next();
        let grip = self.actors[idx].body.grips.iter_mut().find(|g| g.gear.id == launcher)?;
        let loaded = grip.gear.loaded.as_mut()?;
        let mut one = (**loaded).clone();
        one.count = 1;
        one.id = new_id;
        loaded.count -= 1;
        if loaded.count == 0 {
            grip.gear.loaded = None;
        }
        Some(one)
    }

    /// After a launcher shot by actor `att_id` at `target_id`: Volley
    /// looses a second piece of ammo (its own hit roll) while the target
    /// still stands in range and sight and ammo is left; then a crossbow
    /// needs its reload turn (none with Quick-loading).
    pub(super) fn launcher_after_shot(&mut self, att_id: u32, target_id: u32, launcher: GearId, atk: &Attack) {
        let Some(att) = self.index_of(att_id) else { return };
        let Some(gear) = self.actors[att].body.grip_with(launcher).map(|g| &g.gear) else { return };
        let volley = gear.has(Affix::Volley) && gear.loaded.is_some();
        if volley && self.state == RunState::Playing {
            if let Some(t) = self.index_of(target_id) {
                let (me, there) = (self.actors[att].pos, self.actors[t].pos);
                let d = distance(me, there);
                let ready = atk.range.is_some_and(|r| r.contains(d)) && self.map.line_of_sight(me, there);
                if ready {
                    if let Some(one) = self.take_shot_ammo(att, launcher) {
                        let who =
                            if att == 0 { "Your".to_string() } else { format!("The {}'s", self.actors[att].name()) };
                        self.message(format!("{who} {} looses a second {} (volley).", atk.source_name, one.name()));
                        let chance = self.enemy_shot_chance(att, t, atk);
                        self.loose(att, t, atk, chance, Some(Projectile::Gear(one)));
                    }
                }
            }
        }
        let Some(att) = self.index_of(att_id) else { return };
        if let Some(grip) = self.actors[att].body.grips.iter_mut().find(|g| g.gear.id == launcher) {
            if grip.gear.launcher().is_some_and(|l| l.reload) && !grip.gear.has(Affix::QuickLoading) {
                grip.gear.reloading = true;
            }
        }
    }

    // ---- Reloading and loading ----

    /// `Action::Reload`: every held launcher waiting on its reload is
    /// ready again.
    pub(super) fn reload_launcher(&mut self) -> Result<(), String> {
        let mut names = Vec::new();
        for grip in self.actors[0].body.grips.iter_mut().filter(|g| g.gear.reloading) {
            grip.gear.reloading = false;
            names.push(grip.gear.name());
        }
        if names.is_empty() {
            return Err("Nothing you hold needs reloading.".to_string());
        }
        self.message(format!("You reload your {}.", names.join(" and ")));
        self.cue_own(Sound::Handling(Handling::Reload));
        Ok(())
    }

    /// The cost of `Action::Equip`: 0 for ammo loaded into a
    /// Quick-loading launcher, else `normal`.
    pub(super) fn equip_cost(&self, source: GearSource, on: PartId, normal: i32) -> i32 {
        let Some(g) = self.peek_gear(source) else { return normal };
        let Some(ammo) = ammo_def(g) else { return normal };
        let quick = self.player().body.grips.iter().any(|grip| {
            grip.hands[0] == on
                && grip.gear.def.launcher.is_some_and(|l| l.ammo == ammo.kind)
                && grip.gear.has(Affix::QuickLoading)
        });
        if quick {
            0
        } else {
            normal
        }
    }

    /// A creature's held launcher that has shot and is still loaded
    /// takes its reload turn. True if it did.
    pub(super) fn enemy_reloads(&mut self, idx: usize) -> bool {
        let a = &mut self.actors[idx];
        let Some(grip) = a.body.grips.iter_mut().find(|g| g.gear.reloading && g.gear.loaded.is_some()) else {
            return false;
        };
        grip.gear.reloading = false;
        let launcher = grip.gear.name();
        let line = format!("The {} reloads its {launcher}.", a.name());
        self.message(line);
        self.cue_at(idx, Sound::Handling(Handling::Reload));
        true
    }

    /// Tier 2 and up: an empty Quick-loading launcher loads from the
    /// pack at no cost in time.
    pub(super) fn load_quickly(&mut self, idx: usize) {
        if idx == 0 || self.tier_of(&self.actors[idx]) < 2 {
            return;
        }
        let a = &self.actors[idx];
        let found = a.body.grips.iter().enumerate().find_map(|(i, g)| {
            if g.gear.loaded.is_some() || !g.gear.has(Affix::QuickLoading) {
                return None;
            }
            self.ammo_for(a, &g.gear).map(|ammo| (i, ammo))
        });
        let Some((grip, ammo)) = found else { return };
        let a = &mut self.actors[idx];
        let stack = a.mind.pack.remove(ammo);
        a.body.grips[grip].gear.loaded = Some(Box::new(stack));
        a.body.grips[grip].gear.reloading = false;
    }

    // ---- Throwing from a creature's pack ----

    /// Throw one of the things made only for throwing (`thrown_only`) in
    /// the creature's pack at `t`, if `t` is in its range. True if it did
    /// (the turn is used).
    pub(super) fn throw_from_pack(&mut self, idx: usize, t: usize) -> bool {
        let a = &self.actors[idx];
        let d = distance(a.pos, self.actors[t].pos);
        let Some(hand) = a.body.hands().first().copied() else { return false };
        let Some(i) = a.mind.pack.iter().position(|g| thrown_only(g) && g.throw_range().contains(d)) else {
            return false;
        };
        let new_id = self.ids.next();
        let pack = &mut self.actors[idx].mind.pack;
        let g = if pack[i].count > 1 {
            pack[i].count -= 1;
            let mut one = pack[i].clone();
            one.count = 1;
            one.id = new_id;
            one
        } else {
            pack.remove(i)
        };
        let atk = self.gear_throw_by(&self.actors[idx], hand, &g);
        let line = format!("{} throws {} at {}.", self.subject(idx), a_or_an(&g.name()), self.object(t));
        self.message(line);
        let chance = self.enemy_shot_chance(idx, t, &atk);
        self.loose(idx, t, &atk, chance, Some(Projectile::Gear(g)));
        true
    }

    // ---- Pinned ----

    /// Hook in `player_action_cost`: a pinned player can't step onto a
    /// free tile, leap or take the stairs.
    pub(super) fn pin_refuses_player(&self, action: &Action) -> Option<Result<Option<i32>, String>> {
        if !self.player().status.has(StatusKind::Pinned) {
            return None;
        }
        let pinned = "You are pinned in place this turn!".to_string();
        match *action {
            Action::Move(dx, dy) => {
                let me = self.player().pos;
                let to = (me.0 + dx, me.1 + dy);
                if self.actor_at(to).is_some() || !self.can_step(0, to) {
                    return None;
                }
                Some(Err(pinned))
            }
            Action::Leap { .. }
            | Action::WallStep { .. }
            | Action::Descend
            | Action::DescendTo(_)
            | Action::DescendFed { .. } => Some(Err(pinned)),
            _ => None,
        }
    }

    /// Hook at the top of `enemy_act`: a pinned creature fights its
    /// target if it is next to it, shoots it if it can, else waits. True
    /// if this took its turn.
    pub(super) fn act_while_pinned(&mut self, idx: usize) -> bool {
        if idx == 0 || !self.actors[idx].status.has(StatusKind::Pinned) {
            return false;
        }
        self.mute = !self.sees(0, self.actors[idx].pos);
        if let super::ai_act::Plan::Fight(t) = self.plan(idx) {
            if !self.actors[t].swallowed() {
                self.actors[idx].mind.target = Some(self.actors[t].id);
                if distance(self.actors[idx].pos, self.actors[t].pos) == 1 {
                    self.bump(idx, t);
                    return true;
                }
                if self.sees(idx, self.actors[t].pos)
                    && (self.enemy_try_ranged(idx, t) || self.enemy_gear_ranged(idx, t))
                {
                    return true;
                }
            }
        }
        true
    }

    // ---- Make ammo ----

    /// `Action::MakeAmmo`: a stack of `AMMO_STACK` plain ammo for the
    /// held launcher `launcher`, for `make_ammo_cost` mulch, into the
    /// pack (or onto the floor with no room).
    pub(super) fn make_ammo(&mut self, launcher: GearId) -> Result<(), String> {
        let grip = self.player().body.grip_with(launcher).ok_or("You aren't holding that.")?;
        let l = grip.gear.launcher().ok_or("That doesn't shoot anything.")?;
        let name = grip.gear.name();
        let cost = make_ammo_cost(l.ammo);
        if self.mulch < cost {
            return Err(format!(
                "Making {} {} takes {cost} mulch; you have {}.",
                items::AMMO_STACK,
                l.ammo.plural(),
                self.mulch
            ));
        }
        let def = ammo_base(l.ammo).ok_or("Nothing to make.")?;
        self.mulch -= cost;
        let g = Gear::new(self.ids.next(), def);
        let label = g.label();
        let to = if self.stash_gear(g) { "into your pack" } else { "onto the floor" };
        self.message(format!("You shape {cost} mulch into {label} for your {name}; they go {to}."));
        Ok(())
    }

    /// The names of the held launchers that `Action::Reload` would ready,
    /// for the throw / fire menu; None if there are none.
    pub fn reload_names(&self) -> Option<String> {
        let names: Vec<String> =
            self.player().body.grips.iter().filter(|g| g.gear.reloading).map(|g| g.gear.name()).collect();
        (!names.is_empty()).then(|| names.join(" and "))
    }

    /// What `make_ammo_action` makes and its price in mulch, for the throw
    /// / fire menu; None without a launcher.
    pub fn make_ammo_offer(&self) -> Option<(String, u32)> {
        let l = self.player().body.grips.iter().find_map(|g| g.gear.launcher())?;
        Some((format!("{} {}", items::AMMO_STACK, l.ammo.plural()), make_ammo_cost(l.ammo)))
    }

    /// The Make ammo action for the first launcher the player holds, or
    /// why there is none (for the map key).
    pub fn make_ammo_action(&self) -> Result<Action, String> {
        let grip = self.player().body.grips.iter().find(|g| g.gear.launcher().is_some());
        grip.map(|g| Action::MakeAmmo { launcher: g.gear.id })
            .ok_or_else(|| "You hold nothing that shoots.".to_string())
    }
}

/// Pinning lasts the target's next turn. GUESS.
pub const PIN_TURNS: i32 = 1;

/// "a throwing star", "an iron bolas".
fn a_or_an(name: &str) -> String {
    let vowel = name.chars().next().is_some_and(|c| "aeiouAEIOU".contains(c));
    format!("{} {name}", if vowel { "an" } else { "a" })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_roll::{AffixRoll, Roll};
    use crate::items::{BLOWGUN, BOLTS, CROSSBOW, DARTS, ROCK, SHORTBOW, SLING, THROWING_STARS};
    use crate::test_util::{bare_arena, logged, spawn, sturdy, toughen};

    const ME: (i32, i32) = (20, 7);

    fn with(affixes: &[Affix]) -> Roll {
        Roll { affixes: affixes.iter().map(|a| AffixRoll { affix: *a, downside: None }).collect(), ..Roll::default() }
    }

    /// Put gear in a free hand of the actor at `idx`; its id.
    fn hold(g: &mut Game, idx: usize, def: &'static GearDef, roll: Roll) -> GearId {
        let gear = Gear::rolled(g.ids().next(), def, roll);
        let id = gear.id;
        let body = &mut g.actors[idx].body;
        let hand = body
            .hands()
            .into_iter()
            .find(|h| body.grip_of(*h).is_none() && body.hands_for(*h, gear.size()).is_ok())
            .unwrap();
        assert!(body.hold(hand, gear).is_ok());
        id
    }

    fn stack(g: &mut Game, def: &'static GearDef, n: u32) -> Gear {
        let mut s = Gear::new(g.ids().next(), def);
        s.count = n;
        s
    }

    /// Load `n` of `ammo` straight into the held launcher `id`.
    fn load(g: &mut Game, idx: usize, id: GearId, ammo: &'static GearDef, n: u32) {
        let s = stack(g, ammo, n);
        g.actors[idx].body.grips.iter_mut().find(|x| x.gear.id == id).unwrap().gear.loaded = Some(Box::new(s));
    }

    fn launcher(g: &Game, idx: usize, id: GearId) -> &Gear {
        &g.actors[idx].body.grip_with(id).unwrap().gear
    }

    fn loaded(g: &Game, idx: usize, id: GearId) -> u32 {
        launcher(g, idx, id).loaded.as_ref().map_or(0, |l| l.count)
    }

    fn can_fire(g: &Game, id: GearId) -> bool {
        g.shot_options().iter().any(|o| o.shot == Shot::Fire(id))
    }

    /// A player in a bare arena with a sturdy rat `d` tiles east.
    fn range_game(d: i32) -> (Game, u32) {
        let mut g = bare_arena(1, ME);
        toughen(&mut g);
        let r = sturdy(&mut g, Species::Rat, (ME.0 + d, ME.1));
        let id = g.actors[r].id;
        (g, id)
    }

    fn fire(g: &mut Game, id: GearId, target: u32) -> bool {
        g.player_act(Action::Shoot { shot: Shot::Fire(id), target })
    }

    #[test]
    fn bolts_load_crossbows_and_darts_load_blowguns_only() {
        let (mut g, _) = range_game(4);
        let bow = hold(&mut g, 0, &crate::items::HAND_CROSSBOW, Roll::default());
        let pipe = hold(&mut g, 0, &BLOWGUN, Roll::default());
        let bolts = stack(&mut g, &BOLTS, 8);
        let darts = stack(&mut g, &DARTS, 8);
        g.gear = vec![bolts, darts];
        let hand_of = |g: &Game, id| g.player().body.grip_with(id).unwrap().hands[0];
        assert_eq!(g.equip_targets(GearSource::Inventory(0)), vec![hand_of(&g, bow)]);
        assert_eq!(g.equip_targets(GearSource::Inventory(1)), vec![hand_of(&g, pipe)]);
        // Bolts refused by the blowgun.
        let pipe_hand = hand_of(&g, pipe);
        assert!(!g.player_act(Action::Equip { source: GearSource::Inventory(0), on: pipe_hand }));
        let bow_hand = hand_of(&g, bow);
        assert!(g.player_act(Action::Equip { source: GearSource::Inventory(0), on: bow_hand }));
        assert!(g.player_act(Action::Equip { source: GearSource::Inventory(0), on: pipe_hand }));
        assert_eq!((loaded(&g, 0, bow), loaded(&g, 0, pipe)), (8, 8));
        let opts = g.shot_options();
        let bolt = opts.iter().find(|o| o.shot == Shot::Fire(bow)).unwrap();
        assert_eq!(bolt.attack.damage, (4, 7));
        let dart = opts.iter().find(|o| o.shot == Shot::Fire(pipe)).unwrap();
        assert_eq!(dart.attack.damage, (1, 2));
    }

    #[test]
    fn a_crossbow_needs_a_reload_turn_after_each_shot() {
        let (mut g, rat) = range_game(4);
        let bow = hold(&mut g, 0, &CROSSBOW, Roll::default());
        load(&mut g, 0, bow, &BOLTS, 5);
        assert!(!g.player_act(Action::Reload), "nothing to reload yet");
        assert!(fire(&mut g, bow, rat));
        assert!(launcher(&g, 0, bow).reloading);
        assert!(!can_fire(&g, bow), "no shot while reloading");
        assert!(!fire(&mut g, bow, rat));
        let turns = g.player_turns;
        assert!(g.player_act(Action::Reload));
        assert_eq!(g.player_turns, turns + 1, "reloading takes a turn");
        assert!(logged(&g, "You reload your crossbow."));
        assert!(can_fire(&g, bow));
        assert_eq!(loaded(&g, 0, bow), 4);
        // Loading more bolts does the reload as well.
        assert!(fire(&mut g, bow, rat));
        g.gear = vec![stack(&mut g, &BOLTS, 2)];
        let hand = g.player().body.grip_with(bow).unwrap().hands[0];
        assert!(g.player_act(Action::Equip { source: GearSource::Inventory(0), on: hand }));
        assert!(can_fire(&g, bow));
        // A bow has no reload.
        let (mut g, rat) = range_game(4);
        let short = hold(&mut g, 0, &SHORTBOW, Roll::default());
        load(&mut g, 0, short, &crate::items::ARROWS, 5);
        assert!(fire(&mut g, short, rat));
        assert!(can_fire(&g, short));
    }

    #[test]
    fn quick_loading_skips_the_reload_and_loads_for_free() {
        let (mut g, rat) = range_game(4);
        let bow = hold(&mut g, 0, &CROSSBOW, with(&[Affix::QuickLoading]));
        g.gear = vec![stack(&mut g, &BOLTS, 3)];
        let hand = g.player().body.grip_with(bow).unwrap().hands[0];
        let turns = g.player_turns;
        assert!(g.player_act(Action::Equip { source: GearSource::Inventory(0), on: hand }));
        assert_eq!(g.player_turns, turns, "loading cost no turn");
        assert_eq!(loaded(&g, 0, bow), 3);
        assert!(fire(&mut g, bow, rat));
        assert!(!launcher(&g, 0, bow).reloading);
        assert!(can_fire(&g, bow));
    }

    #[test]
    fn slings_fire_carried_rocks_which_land_as_rocks() {
        let (mut g, rat) = range_game(3);
        let sling = hold(&mut g, 0, &SLING, Roll::default());
        // Fresh rocks stack, so the sling loads them all.
        g.gear.clear();
        for _ in 0..3 {
            let r = Gear::new(g.ids().next(), &ROCK);
            g.stash_gear(r);
        }
        assert_eq!(g.gear.len(), 1);
        assert_eq!(g.gear[0].count, 3);
        let hand = g.player().body.grip_with(sling).unwrap().hands[0];
        assert_eq!(g.equip_targets(GearSource::Inventory(0)), vec![hand]);
        assert!(g.player_act(Action::Equip { source: GearSource::Inventory(0), on: hand }));
        assert_eq!(loaded(&g, 0, sling), 3);
        let opt = g.shot_options().into_iter().find(|o| o.shot == Shot::Fire(sling)).unwrap();
        assert_eq!((opt.attack.damage, opt.attack.damage_type), ((1, 3), DamageType::Blunt));
        assert!(fire(&mut g, sling, rat));
        assert_eq!(loaded(&g, 0, sling), 2);
        // The rock (durability 20, at most 3 damage) lands near the rat.
        let rocks: Vec<_> = g.floor_gear.iter().filter(|(_, x)| std::ptr::eq(x.def, &ROCK)).collect();
        assert_eq!(rocks.len(), 1);
        assert!(distance(rocks[0].0, (ME.0 + 3, ME.1)) <= 1);
        assert!(rocks[0].1.durability >= 17);
    }

    #[test]
    fn throwing_one_star_leaves_the_rest_of_the_stack() {
        let (mut g, rat) = range_game(3);
        let stars = Gear::new(g.ids().next(), &THROWING_STARS);
        assert_eq!(stars.count, 6);
        g.gear = vec![stars];
        assert!(g.player_act(Action::Shoot { shot: Shot::Throw(Thing::Gear(GearSource::Inventory(0))), target: rat }));
        assert_eq!(g.gear[0].count, 5);
        let thrown: Vec<_> = g.floor_gear.iter().filter(|(_, x)| std::ptr::eq(x.def, &THROWING_STARS)).collect();
        assert!(thrown.len() == 1 || logged(&g, "breaks"));
        assert!(thrown.iter().all(|(_, x)| x.count == 1 && x.id != g.gear[0].id));
    }

    #[test]
    fn returning_stars_fly_back_to_the_pack() {
        let (mut g, rat) = range_game(3);
        let stars = Gear::rolled(g.ids().next(), &THROWING_STARS, with(&[Affix::Returning, Affix::Unbreaking]));
        g.gear = vec![stars];
        for _ in 0..3 {
            assert!(
                g.player_act(Action::Shoot { shot: Shot::Throw(Thing::Gear(GearSource::Inventory(0))), target: rat })
            );
        }
        assert!(
            g.floor_gear.is_empty(),
            "nothing on the floor: {:?} {:?}",
            g.floor_gear.iter().map(|x| x.1.label()).collect::<Vec<_>>(),
            g.log
        );
        // Unbreaking keeps them whole, so they stack back.
        assert_eq!(g.gear.len(), 1);
        assert_eq!(g.gear[0].count, 6);
        assert!(logged(&g, "flies back to you"));
    }

    #[test]
    fn a_returning_held_weapon_comes_back_to_the_hand() {
        let (mut g, rat) = range_game(3);
        let spear = hold(&mut g, 0, &crate::items::SPEAR, with(&[Affix::Returning, Affix::Unbreaking]));
        assert!(g.player_act(Action::Shoot { shot: Shot::Throw(Thing::Equipped(spear)), target: rat }));
        assert!(g.player().body.grip_with(spear).is_some(), "{:?}", g.log);
        assert!(logged(&g, "flies back into your hand"));
    }

    #[test]
    fn volley_looses_two_bolts_a_shot() {
        let (mut g, rat) = range_game(4);
        let bow = hold(&mut g, 0, &CROSSBOW, with(&[Affix::Volley]));
        load(&mut g, 0, bow, &BOLTS, 5);
        assert!(fire(&mut g, bow, rat));
        assert_eq!(loaded(&g, 0, bow), 3);
        assert!(logged(&g, "looses a second bolt"));
        assert!(launcher(&g, 0, bow).reloading, "one reload for the pair");
        // With one bolt left, one shot.
        assert!(g.player_act(Action::Reload));
        load(&mut g, 0, bow, &BOLTS, 1);
        assert!(fire(&mut g, bow, rat));
        assert_eq!(loaded(&g, 0, bow), 0);
    }

    /// Loose the player's shot from `bow` at the actor at `t` with a sure hit.
    fn sure_shot(g: &mut Game, bow: GearId, t: usize) {
        let atk = g.player().body.ranged_attacks().into_iter().find(|a| a.weapon == Some(bow)).unwrap();
        let one = g.take_shot_ammo(0, bow).unwrap();
        g.loose(0, t, &atk, 100, Some(Projectile::Gear(one)));
    }

    #[test]
    fn pinning_keeps_a_creature_in_place_for_its_next_turn() {
        let (mut g, _) = range_game(5);
        let bow = hold(&mut g, 0, &CROSSBOW, with(&[Affix::Pinning]));
        load(&mut g, 0, bow, &BOLTS, 5);
        let rat = 1;
        g.actors[rat].energy = 0;
        sure_shot(&mut g, bow, rat);
        assert!(g.actors[rat].status.has(StatusKind::Pinned), "{:?}", g.log);
        let at = g.actors[rat].pos;
        g.enemy_act(rat);
        assert_eq!(g.actors[rat].pos, at, "pinned: no step");
        g.end_turn_effects(g.actors[rat].id);
        assert!(!g.actors[rat].status.has(StatusKind::Pinned), "only its next turn");
        g.enemy_act(rat);
        assert_ne!(g.actors[rat].pos, at, "free again, it closes in");
    }

    #[test]
    fn a_pinned_player_cant_step() {
        let mut g = bare_arena(1, ME);
        crate::test_util::give(&mut g, 0, StatusKind::Pinned, 0, 1);
        assert!(!g.player_act(Action::Move(1, 0)));
        assert!(logged(&g, "pinned in place"));
        assert!(g.player_act(Action::Wait));
        assert!(g.player_act(Action::Move(1, 0)));
        assert_eq!(g.player().pos, (ME.0 + 1, ME.1));
    }

    #[test]
    fn unbreaking_ammo_takes_no_damage() {
        let (mut g, _) = range_game(3);
        let bow = hold(&mut g, 0, &CROSSBOW, with(&[Affix::Unbreaking]));
        load(&mut g, 0, bow, &BOLTS, 5);
        for _ in 0..4 {
            sure_shot(&mut g, bow, 1);
        }
        assert_eq!(g.floor_gear.len(), 4);
        assert!(g.floor_gear.iter().all(|(_, b)| b.durability == BOLTS.durability));
    }

    #[test]
    fn ricochet_carries_a_killing_shot_on_to_the_next_foe() {
        let (mut g, _) = range_game(6);
        let far = 1;
        let bow = hold(&mut g, 0, &CROSSBOW, with(&[Affix::Ricochet, Affix::Unbreaking]));
        load(&mut g, 0, bow, &BOLTS, 50);
        let near = spawn(&mut g, Species::Rat, (ME.0 + 2, ME.1));
        let near_id = g.actors[near].id;
        for p in g.actors[near].body.parts.iter_mut() {
            p.hp = 1;
        }
        let mut killed = false;
        for _ in 0..40 {
            let Some(n) = g.index_of(near_id) else { break };
            let atk = g.player().body.ranged_attacks().into_iter().find(|a| a.weapon == Some(bow)).unwrap();
            let one = g.take_shot_ammo(0, bow).unwrap();
            g.loose(0, n, &atk, 100, Some(Projectile::Gear(one)));
            killed = g.index_of(near_id).is_none();
        }
        assert!(killed, "{:?}", g.log);
        assert!(logged(&g, "The bolt carries on at the rat"), "{:?}", g.log);
        // The bolt ended by the far rat, not where the near one died.
        let last = g.floor_gear.last().unwrap().0;
        assert!(distance(last, g.actors[far].pos) <= 1, "{last:?}");
    }

    #[test]
    fn ricochet_only_carries_on_within_range_and_to_foes() {
        let (mut g, _) = range_game(9);
        let bow = hold(&mut g, 0, &crate::items::HAND_CROSSBOW, with(&[Affix::Ricochet]));
        load(&mut g, 0, bow, &BOLTS, 5);
        let atk = g.player().body.ranged_attacks().into_iter().find(|a| a.weapon == Some(bow)).unwrap();
        // Hand crossbow range 6: the rat at 9 is beyond it.
        assert_eq!(g.ricochet_target(0, (ME.0 + 2, ME.1), &atk), None);
        let close = spawn(&mut g, Species::Rat, (ME.0 + 5, ME.1));
        assert_eq!(g.ricochet_target(0, (ME.0 + 2, ME.1), &atk), Some(close));
        g.actors[close].rules.b2.parent = Some(PLAYER_ID);
        assert_eq!(g.ricochet_target(0, (ME.0 + 2, ME.1), &atk), None, "not an ally");
    }

    #[test]
    fn make_ammo_spends_mulch_and_a_turn() {
        let mut g = bare_arena(1, ME);
        assert!(g.make_ammo_action().is_err(), "no launcher");
        let bow = hold(&mut g, 0, &CROSSBOW, Roll::default());
        assert_eq!(g.make_ammo_action(), Ok(Action::MakeAmmo { launcher: bow }));
        assert_eq!(make_ammo_cost(AmmoKind::Bolt), 32);
        assert_eq!(make_ammo_cost(AmmoKind::Arrow), 24);
        assert_eq!(make_ammo_cost(AmmoKind::Stone), 16);
        assert_eq!(make_ammo_cost(AmmoKind::Dart), 16);
        g.mulch = 40;
        g.gear.clear();
        let turns = g.player_turns;
        assert!(g.player_act(Action::MakeAmmo { launcher: bow }));
        assert_eq!(g.player_turns, turns + 1);
        assert_eq!(g.mulch, 8);
        assert_eq!(g.gear.len(), 1);
        assert!(std::ptr::eq(g.gear[0].def, &BOLTS));
        assert_eq!(g.gear[0].count, items::AMMO_STACK);
        assert!(!g.player_act(Action::MakeAmmo { launcher: bow }));
        assert_eq!((g.mulch, g.player_turns), (8, turns + 1), "refused: nothing spent");
        assert!(logged(&g, "takes 32 mulch"));
        // Darts for a blowgun cost 2 a shot.
        let mut g = bare_arena(1, ME);
        let pipe = hold(&mut g, 0, &BLOWGUN, Roll::default());
        g.mulch = 16;
        g.gear.clear();
        assert!(g.player_act(Action::MakeAmmo { launcher: pipe }));
        assert_eq!(g.mulch, 0);
        assert!(std::ptr::eq(g.gear[0].def, &DARTS));
    }

    // ---- AI ----

    fn ape_with(def: &'static GearDef, ammo: Option<(&'static GearDef, u32)>, d: i32) -> (Game, usize, GearId) {
        let mut g = bare_arena(1, ME);
        toughen(&mut g);
        let a = spawn(&mut g, Species::Ape, (ME.0 + d, ME.1));
        assert_eq!(g.tier_of(&g.actors[a]), 2);
        let id = hold(&mut g, a, def, Roll::default());
        if let Some((ammo, n)) = ammo {
            let s = stack(&mut g, ammo, n);
            g.actors[a].mind.pack.push(s);
        }
        (g, a, id)
    }

    #[test]
    fn a_creature_loads_fires_and_reloads_its_crossbow() {
        let (mut g, a, bow) = ape_with(&CROSSBOW, Some((&BOLTS, 5)), 5);
        g.enemy_act(a);
        assert!(logged(&g, "The ape loads its crossbow (5 bolts)."));
        g.enemy_act(a);
        assert!(logged(&g, "The ape shoots its crossbow at you."));
        assert!(launcher(&g, a, bow).reloading);
        g.enemy_act(a);
        assert!(logged(&g, "The ape reloads its crossbow."));
        assert_eq!(g.actors[a].pos, (ME.0 + 5, ME.1), "reloading was its turn");
        assert_eq!(g.log.iter().filter(|l| l.contains("shoots its crossbow")).count(), 1);
        g.enemy_act(a);
        assert_eq!(g.log.iter().filter(|l| l.contains("shoots its crossbow")).count(), 2);
        assert_eq!(loaded(&g, a, bow), 3);
    }

    #[test]
    fn a_creature_puffs_darts_from_a_blowgun() {
        let (mut g, a, pipe) = ape_with(&BLOWGUN, Some((&DARTS, 4)), 4);
        g.enemy_act(a);
        g.enemy_act(a);
        g.enemy_act(a);
        assert_eq!(g.log.iter().filter(|l| l.contains("puffs its blowgun at you")).count(), 2, "{:?}", g.log);
        assert_eq!(loaded(&g, a, pipe), 2);
    }

    #[test]
    fn a_creature_with_a_quick_loading_crossbow_loads_and_shoots_at_once() {
        let mut g = bare_arena(1, ME);
        toughen(&mut g);
        let a = spawn(&mut g, Species::Ape, (ME.0 + 5, ME.1));
        let bow = hold(&mut g, a, &CROSSBOW, with(&[Affix::QuickLoading]));
        let s = stack(&mut g, &BOLTS, 5);
        g.actors[a].mind.pack.push(s);
        g.enemy_act(a);
        assert!(logged(&g, "The ape shoots its crossbow at you."), "{:?}", g.log);
        g.enemy_act(a);
        assert_eq!(g.log.iter().filter(|l| l.contains("shoots its crossbow")).count(), 2);
        assert_eq!(loaded(&g, a, bow), 3);
    }

    #[test]
    fn a_creature_throws_stars_from_its_pack() {
        let mut g = bare_arena(1, ME);
        toughen(&mut g);
        let a = spawn(&mut g, Species::Ape, (ME.0 + 4, ME.1));
        let stars = Gear::new(g.ids().next(), &THROWING_STARS);
        g.actors[a].mind.pack.push(stars);
        g.enemy_act(a);
        assert!(logged(&g, "The ape throws a throwing star at you."), "{:?}", g.log);
        assert_eq!(g.actors[a].mind.pack[0].count, 5);
        assert_eq!(g.actors[a].pos, (ME.0 + 4, ME.1));
    }

    #[test]
    fn enemies_get_bolts_and_darts_with_their_launchers_and_stars_in_the_pack() {
        assert!(std::ptr::eq(ammo_base(AmmoKind::Bolt).unwrap(), &BOLTS));
        assert!(std::ptr::eq(ammo_base(AmmoKind::Dart).unwrap(), &DARTS));
        let stars = Gear::new(0, &THROWING_STARS);
        assert!(thrown_only(&stars));
        assert!(!thrown_only(&Gear::new(0, &BOLTS)));
        assert!(!thrown_only(&Gear::new(0, &CROSSBOW)));
        assert!(fits_launcher(&Gear::new(0, &ROCK), AmmoKind::Stone));
        assert!(!fits_launcher(&Gear::new(0, &ROCK), AmmoKind::Arrow));
        assert!(!fits_launcher(&Gear::new(0, &junk::PIECES[0].def), AmmoKind::Stone), "junk is no ammo");
    }
}
