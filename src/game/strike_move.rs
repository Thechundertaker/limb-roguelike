//! Group A game rules: extras that attack and move. Hooked into the shared
//! code with single calls: `Game::bump` (charges, stopping a bump once the
//! target is knocked away), `Game::strike` (`after_hit`: knockback, heal on
//! hit, one-shot parts), `Game::enemy_act` (`enemy_moves`: reach attacks
//! and leaps), `Game::player_act` and the enemy turn loop (`track_motion`
//! for charges) and `Action::Leap`. Body-side helpers are in
//! `src/creatures/effects_a.rs`. All numbers GUESS.

use super::status_fx::turns_text;
use super::*;
use crate::creatures::effects_a::own_effects;

/// Straight steps needed right before a bump for it to be a charge. GUESS.
pub const CHARGE_STEPS: u32 = 2;

/// How an actor has been moving, for charges and leaps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Motion {
    /// Direction of the last step.
    pub dir: (i32, i32),
    /// Steps in a row in `dir`, up to and including its last action (0 if
    /// its last action was not a one-tile step).
    pub run: u32,
    /// The actor's turn count when it last leapt.
    pub last_leap: Option<u64>,
}

/// A charge in progress during one bump: the bonus waits for the first hit.
#[derive(Clone, Copy, Debug)]
pub struct Charge {
    pub bonus: i32,
    pub knockback: bool,
}

impl Game {
    /// Turns an actor has taken (the player counts `player_turns`).
    pub(super) fn turns_of(&self, actor: &Actor) -> u64 {
        if actor.is_player() {
            self.player_turns
        } else {
            actor.turns
        }
    }

    /// Update an actor's run of straight steps after its action, from
    /// where it stood before. A one-tile step in the same direction adds
    /// to the run; any other action (an attack, a wait, a leap) ends it.
    pub(super) fn track_motion(&mut self, idx: usize, before: (i32, i32)) {
        let a = &mut self.actors[idx];
        let step = (a.pos.0 - before.0, a.pos.1 - before.1);
        if distance(before, a.pos) == 1 {
            if a.motion.run > 0 && a.motion.dir == step {
                a.motion.run += 1;
            } else {
                a.motion = Motion { dir: step, run: 1, ..a.motion };
            }
        } else {
            a.motion.run = 0;
        }
    }

    /// The charge a bump starts with, if the attacker has a charging extra
    /// and moved `CHARGE_STEPS`+ tiles in a straight line right before.
    /// Logs it.
    pub(super) fn start_charge(&mut self, att: usize) -> Option<Charge> {
        let a = &self.actors[att];
        let body = &a.body;
        let charge = Charge {
            bonus: body.charge_bonus(),
            knockback: body.charge_knocks_back() && self.player_charge_knocks_back(att),
        };
        // Extras pass: a charge status alone (`ChargeInflict`) makes a charge too.
        if a.motion.run < CHARGE_STEPS || (charge.bonus == 0 && !charge.knockback && body.charge_statuses().is_empty())
        {
            return None;
        }
        let who = if a.is_player() { "You charge".to_string() } else { format!("The {} charges", a.name()) };
        let knock = if charge.knockback { " and knockback" } else { "" };
        self.message(format!("{who}! (+{} damage{knock} on the first hit)", charge.bonus));
        Some(charge)
    }

    /// One attack of a bump (attack index `i`), with any charge still
    /// waiting for its first hit. Returns false if the bump should stop:
    /// the target was knocked out of reach.
    pub(super) fn bump_strike(&mut self, att: usize, def: usize, i: usize, charge: &mut Option<Charge>) -> bool {
        // creature batch 2 (rulesa): a swallowed target is out of reach.
        if distance(self.actors[att].pos, self.actors[def].pos) > 1 || self.actors[def].swallowed() {
            return false;
        }
        let Some(mut atk) = self.actors[att].body.attacks().into_iter().nth(i) else { return true };
        let uncharged = atk.damage;
        if let Some(c) = charge {
            atk.damage = (atk.damage.0 + c.bonus, atk.damage.1 + c.bonus);
        }
        let (att_id, def_id) = (self.actors[att].id, self.actors[def].id);
        // t3ai: a tier 3 attacker's called shot (the bump's first strike).
        let aim = self.t3ai_take_call(att, def, &mut atk);
        let chance = self.chance(&self.actors[att], &atk, &self.actors[def], aim);
        // group B: the same melee hooks as `Game::attack` (thorns,
        // lifesteal, feeding, a retracting neck's "attacked" mark).
        self.mark_attack(att);
        let before = self.melee_before(att, def);
        let dealt = self.strike(att, def, &atk, aim, chance);
        self.after_melee(before, &atk, dealt);
        self.strike_twice(att_id, def_id, &Attack { damage: uncharged, ..atk.clone() }, aim, chance);
        self.keyed_part_after_bump(att_id, &atk); // player abilities: a keyed one-shot is spent
        self.natural_sweep(att_id, def_id, &atk); // creature batch 2 (rulesa): sweep
        self.item_sweep(att_id, def_id, &atk); // item hits: scythe
        if dealt.is_some() {
            if let Some(c) = charge.take() {
                if c.knockback {
                    self.knock_back(att_id, def_id, 1);
                }
                // Extras pass: the charge's first hit passes on its status.
                self.inflict_on_charge(att_id, def_id);
            }
        }
        true
    }

    /// After any hit (melee or ranged), the attacking part's own effects:
    /// knockback, heal on hit, and a one-shot part tearing off. A held
    /// weapon's attack has none.
    pub(super) fn after_hit(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        if atk.weapon.is_some() {
            return;
        }
        let Some(a) = self.index_of(att_id) else { return };
        let effects = own_effects(&self.actors[a].body, atk.source);
        for &e in &effects {
            match e {
                ExtraEffect::Knockback(n) if self.part_knocks_back(att_id, atk.source) => {
                    self.knock_back(att_id, def_id, n)
                }
                ExtraEffect::HealOnHit(n) => self.heal_on_hit(att_id, atk, n),
                ExtraEffect::PassStatus => self.pass_status(att_id, def_id, atk),
                _ => {}
            }
        }
        if effects.contains(&ExtraEffect::OneShot) {
            self.tear_off(att_id, atk);
        }
    }

    /// Push the defender `tiles` tiles straight away from the attacker,
    /// stopping at walls, creatures and the edge of what it can't cross.
    pub(super) fn knock_back(&mut self, att_id: u32, def_id: u32, tiles: i32) {
        let (Some(a), Some(d)) = (self.index_of(att_id), self.index_of(def_id)) else { return };
        let (from, mut pos) = (self.actors[a].pos, self.actors[d].pos);
        let dir = ((pos.0 - from.0).signum(), (pos.1 - from.1).signum());
        let mut moved = 0;
        for _ in 0..tiles {
            let next = (pos.0 + dir.0, pos.1 + dir.1);
            // A creature bound to its room is not knocked out of it.
            if !self.can_stand(d, next) || self.occupied(next) || !self.may_enter(d, next) {
                break;
            }
            pos = next;
            moved += 1;
        }
        let (who, whom) = (self.subject(a), self.object(d));
        if moved == 0 {
            self.message(format!("{who} can't knock {whom} back: no room."));
            return;
        }
        self.actors[d].pos = pos;
        let knocks = if self.actors[a].is_player() { "knock" } else { "knocks" };
        let tiles_text = if moved == 1 { "1 tile".to_string() } else { format!("{moved} tiles") };
        self.message(format!("{who} {knocks} {whom} back {tiles_text}."));
    }

    fn heal_on_hit(&mut self, att_id: u32, atk: &Attack, n: i32) {
        let Some(a) = self.index_of(att_id) else { return };
        let body = &mut self.actors[a].body;
        let before: i32 = body.parts.iter().map(|p| p.hp).sum();
        body.regenerate(n);
        let healed = body.parts.iter().map(|p| p.hp).sum::<i32>() - before;
        if healed > 0 {
            let a = &self.actors[a];
            let whom = if a.is_player() { "you" } else { "it" };
            self.message(format!("{} heals {whom} {healed} HP.", a.owned(atk.source_name)));
        }
    }

    /// A one-shot part (a barbed stinger) tears off after its hit: it is
    /// destroyed and nothing drops.
    fn tear_off(&mut self, att_id: u32, atk: &Attack) {
        let Some(a) = self.index_of(att_id) else { return };
        // A head (or other part that keeps the body alive) that carries
        // OneShot only through an organ or gear stays on: tearing it off
        // would leave an empty, living body (giant bee crash).
        match self.actors[a].body.part(atk.source) {
            Some(p) if !self.actors[a].body.lives_by(p) && !p.is_alien() => {}
            _ => return,
        }
        let fell = self.actors[a].body.destroy(atk.source);
        self.message(format!("{} tears off in the wound!", self.actors[a].owned(atk.source_name)));
        // Nothing hangs from an extra, but drop anything that did.
        let pos = self.actors[a].pos;
        self.floor.extend(fell.into_iter().map(|p| (pos, p)));
    }

    // ---- Leaping ----

    /// The body's leap, and turns until it can leap again (0: ready).
    pub fn leap_wait(&self, actor: &Actor) -> Option<(i32, u64)> {
        // Abilities: the player's leap counts only parts not set to Disabled.
        let (range, every) = if actor.is_player() { self.player_ability_leap()? } else { actor.body.leap()? };
        let now = self.turns_of(actor);
        let wait = actor.motion.last_leap.map_or(0, |t| (t + every as u64).saturating_sub(now));
        Some((range, wait))
    }

    /// Jump an actor to `to` and start its leap's wait.
    fn leap_to(&mut self, idx: usize, to: (i32, i32)) {
        let from = self.actors[idx].pos;
        let turns = self.turns_of(&self.actors[idx]);
        let a = &mut self.actors[idx];
        a.pos = to;
        a.motion.last_leap = Some(turns);
        let n = distance(from, to);
        let line =
            if a.is_player() { format!("You leap {n} tiles.") } else { format!("The {} leaps {n} tiles.", a.name()) };
        self.message(line);
        self.leap_downside(idx); // extras pass: the leaping extra's downside
    }

    /// `Action::Leap`: the player leaps as far as the leap goes in a
    /// direction, stopping before walls and creatures, and landing on a
    /// tile the player can stand on.
    pub(super) fn player_leap(&mut self, dx: i32, dy: i32) -> Result<(), String> {
        let (range, wait) = self.leap_wait(self.player()).ok_or("You have nothing to leap with.")?;
        if wait > 0 {
            return Err(format!("You can leap again in {}.", turns_text(wait)));
        }
        let to = self.leap_landing(dx, dy, range).ok_or("No room to leap that way.")?;
        self.leap_to(0, to);
        self.gather_mulch();
        self.special_step();
        Ok(())
    }

    /// Where a leap of the player's in a direction comes down, `range` tiles
    /// off at most.
    pub(super) fn leap_landing(&self, dx: i32, dy: i32, range: i32) -> Option<(i32, i32)> {
        let me = self.player().pos;
        let way = (1..=range).map(|n| (me.0 + n * dx.signum(), me.1 + n * dy.signum()));
        // It clears water and chasms it can't cross, to land beyond.
        way.take_while(|t| !self.map.is_solid(*t) && !self.occupied(*t)).filter(|t| self.can_stand(0, *t)).last()
    }

    // ---- Enemy AI ----

    /// Group A moves for an enemy that sees its target (the actor at
    /// `t`): a natural ranged attack (a frog's tongue) when the target is
    /// out of bump reach or it has no melee attack, else a leap that
    /// closes in, else (with only a reach attack) a step closer. True if
    /// it acted.
    pub(super) fn enemy_moves(&mut self, idx: usize, t: usize, shoot: bool) -> bool {
        let (me, target) = (self.actors[idx].pos, self.actors[t].pos);
        let d = distance(me, target);
        if d > self.actor_vision(&self.actors[idx]) || !self.map.line_of_sight(me, target) {
            return false;
        }
        let melee = self.best_attack(&self.actors[idx], &self.actors[t]).is_some();
        if shoot && (d > 1 || !melee) && self.enemy_reach(idx, t, d) {
            return true;
        }
        if d >= 3 && self.enemy_leap(idx, t) {
            return true;
        }
        // With only a reach attack it would back away (nothing to bump
        // with): close in instead.
        if !melee && self.actors[idx].body.ranged_attacks().iter().any(|a| a.weapon.is_none()) {
            self.path_step(idx, target);
            return true;
        }
        false
    }

    /// One step along the shortest path to `to`, if that tile is free and
    /// the creature may enter it. True if it stepped.
    pub(super) fn path_step(&mut self, idx: usize, to: (i32, i32)) -> bool {
        let next = self.next_step(idx, to);
        let Some(next) = next.filter(|n| self.may_enter(idx, *n)) else { return false };
        self.actors[idx].pos = next;
        true
    }

    /// The enemy's best natural ranged attack that reaches `d` tiles and
    /// is ready.
    fn enemy_reach(&mut self, idx: usize, t: usize, d: i32) -> bool {
        let (att, def) = (&self.actors[idx], &self.actors[t]);
        let best = att
            .body
            .ranged_attacks()
            .into_iter()
            .filter(|a| a.weapon.is_none() && a.range.is_some_and(|r| r.contains(d)))
            .filter(|a| self.natural_unready(att, a).is_none())
            .map(|a| {
                let r = a.range.unwrap();
                let chance = ranged_chance(self.chance(att, &a, def, None), r.falloff, d);
                (a, chance)
            })
            .max_by(|(a, x), (b, y)| {
                // Elements: damage vs this defender (`damage_vs`).
                (self.damage_vs(att, def, a) * *x as f32).total_cmp(&(self.damage_vs(att, def, b) * *y as f32))
            });
        let Some((atk, _)) = best else { return false };
        self.fire_natural(idx, t, atk.source).is_ok()
    }

    /// Leap to the free tile in reach and in sight that is nearest the
    /// target, if that beats walking (2+ tiles closer). Not onto an islet
    /// it can't leave again.
    fn enemy_leap(&mut self, idx: usize, t: usize) -> bool {
        let Some((range, 0)) = self.leap_wait(&self.actors[idx]) else { return false };
        let (me, target) = (self.actors[idx].pos, self.actors[t].pos);
        let mut best: Option<(i32, i32, (i32, i32))> = None;
        for y in me.1 - range..=me.1 + range {
            for x in me.0 - range..=me.0 + range {
                let t = (x, y);
                if t == me
                    || !self.can_stand(idx, t)
                    || self.shuns(idx, t)
                    || self.occupied(t)
                    || !self.may_enter(idx, t)
                    || !self.map.leap_clear(me, t)
                    || self.cut_off_at(idx, t)
                {
                    continue;
                }
                let key = (distance(t, target), distance(me, t), t);
                if best.is_none_or(|b| (key.0, key.1) < (b.0, b.1)) {
                    best = Some(key);
                }
            }
        }
        match best {
            Some((d, _, t)) if d <= distance(me, target) - 2 => {
                self.leap_to(idx, t);
                true
            }
            _ => false,
        }
    }

    // ---- For the UI ----

    /// Short status lines for an actor's leap and charge, for the sidebar:
    /// "Leap ready: up to 4 tiles (J)", "Leap in 3 turns",
    /// "Charging: +5 damage and knockback on the next bump".
    pub fn motion_status(&self, actor: &Actor) -> Vec<String> {
        let mut out = Vec::new();
        if let Some((range, wait)) = self.leap_wait(actor) {
            out.push(match wait {
                0 => format!("Leap ready: up to {range} tiles{}", if actor.is_player() { " (J)" } else { "" }),
                n => format!("Leap in {}", turns_text(n)),
            });
        }
        let (bonus, knock) = (actor.body.charge_bonus(), actor.body.charge_knocks_back());
        if (bonus > 0 || knock) && actor.motion.run >= CHARGE_STEPS {
            let knock = if knock { " and knockback" } else { "" };
            out.push(format!("Charging: +{bonus} damage{knock} on the next bump"));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::{beasts_b1, bugs, mundane};
    use crate::test_util::{find, logged};

    /// A game with a human player at `me` and one enemy at `them` (no
    /// enemy gear), returning the enemy's index.
    fn duel(species: Species, me: (i32, i32), them: (i32, i32)) -> (Game, usize) {
        let mut g = Game::arena(1);
        let body = body::human(g.ids());
        g.set_player_body(body);
        g.enemy_gear_chance = 0;
        g.actors[0].pos = me;
        let id = g.place_only_enemy(species, them);
        let idx = g.index_of(id).unwrap();
        (g, idx)
    }

    /// The attack a part makes, by its def.
    fn attack_of(body: &Body, def: &'static body::PartDef) -> Attack {
        let id = find(body, def);
        body.attacks().into_iter().find(|a| a.source == id).unwrap()
    }

    #[test]
    fn extra_attacks_join_every_bump() {
        let (g, idx) = duel(Species::Boar, (3, 4), (4, 4));
        let boar = &g.actors[idx];
        let all = boar.body.attacks();
        let bump = g.bump_attacks(boar, g.player());
        let tusks = find(&boar.body, &mundane::BOAR_TUSKS);
        assert!(bump.iter().any(|i| all[*i].source == tusks), "the tusks gore with every bump");
        // The first seven animals' extras still have no attack.
        let hound = body::hound(&mut IdGen::default());
        assert!(hound.attacks().iter().all(|a| hound.part(a.source).unwrap().category() != Category::Extra));
    }

    #[test]
    fn knockback_pushes_the_target_one_tile_away() {
        let (mut g, idx) = duel(Species::GiantRhinocerosBeetle, (5, 4), (4, 4));
        let horn = attack_of(&g.actors[idx].body, &bugs::RHINO_HORN);
        assert!(g.strike(idx, 0, &horn, None, 100).is_some());
        assert_eq!(g.player().pos, (6, 4));
        assert!(logged(&g, "The giant rhinoceros beetle knocks you back 1 tile."));
    }

    #[test]
    fn knockback_into_a_wall_does_nothing() {
        let (mut g, idx) = duel(Species::GiantRhinocerosBeetle, (10, 4), (9, 4));
        let horn = attack_of(&g.actors[idx].body, &bugs::RHINO_HORN);
        g.strike(idx, 0, &horn, None, 100);
        assert_eq!(g.player().pos, (10, 4));
        assert!(logged(&g, "can't knock you back: no room"));
    }

    #[test]
    fn knockback_ends_the_bump() {
        let (mut g, idx) = duel(Species::Bull, (5, 4), (4, 4));
        let mut charge = Some(Charge { bonus: 0, knockback: true });
        // Roll until the first kick lands and knocks the player away.
        for _ in 0..50 {
            g.actors[0].pos = (5, 4);
            charge = Some(Charge { bonus: 0, knockback: true });
            g.bump_strike(idx, 0, 0, &mut charge);
            if charge.is_none() {
                break;
            }
        }
        assert!(charge.is_none(), "a kick landed");
        assert_eq!(g.player().pos, (6, 4));
        assert!(!g.bump_strike(idx, 0, 1, &mut None), "out of reach: the bump stops");
    }

    #[test]
    fn unicorn_horn_heals_its_owner_on_a_hit() {
        let (mut g, idx) = duel(Species::Unicorn, (5, 4), (4, 4));
        let torso = g.actors[idx].body.parts[1].id;
        g.actors[idx].body.damage(torso, 5);
        let horn = attack_of(&g.actors[idx].body, &beasts_b1::UNICORN_HORN);
        assert!(g.strike(idx, 0, &horn, None, 100).is_some());
        let t = g.actors[idx].body.part(torso).unwrap();
        assert_eq!(t.hp, t.max_hp() - 3);
        assert!(logged(&g, "The unicorn's unicorn horn heals it 2 HP."));
    }

    #[test]
    fn barbed_stinger_tears_off_after_one_hit() {
        let (mut g, idx) = duel(Species::GiantBee, (5, 4), (4, 4));
        let sting = attack_of(&g.actors[idx].body, &bugs::BARBED_STINGER);
        let floor = g.floor.len();
        // A miss keeps it.
        assert!(g.strike(idx, 0, &sting, None, 0).is_none());
        assert!(g.actors[idx].body.part(sting.source).is_some());
        assert!(g.strike(idx, 0, &sting, None, 100).is_some());
        assert!(g.actors[idx].body.part(sting.source).is_none());
        assert_eq!(g.floor.len(), floor, "nothing drops");
        assert!(logged(&g, "The giant bee's barbed stinger tears off in the wound!"));
        assert!(g.actors[idx].body.attacks().iter().all(|a| a.verb != "sting"));
    }

    #[test]
    fn straight_steps_build_a_charge_and_anything_else_ends_it() {
        let mut g = Game::arena(1);
        g.actors.truncate(1);
        let mut me = body::human(g.ids());
        let horns = Part::new(g.ids().next(), &crate::creatures::BULL_HORNS, LimbPos::Lower);
        me.add(horns, Some(me.parts.iter().find(|p| p.category() == Category::Head).unwrap().id));
        g.set_player_body(me);
        g.actors[0].pos = (3, 4);
        assert!(g.player_act(Action::Move(1, 0)));
        assert_eq!(g.player().motion.run, 1);
        assert!(g.motion_status(g.player()).is_empty());
        assert!(g.player_act(Action::Move(1, 0)));
        assert_eq!(g.player().motion.run, 2);
        assert_eq!(g.motion_status(g.player()), vec!["Charging: +5 damage and knockback on the next bump"]);
        assert!(g.player_act(Action::Move(0, 1)));
        assert_eq!(g.player().motion.run, 1, "a turn starts a new run");
        assert!(g.player_act(Action::Wait));
        assert_eq!(g.player().motion.run, 0);
    }

    #[test]
    fn a_charging_bump_adds_damage_to_its_first_hit() {
        let (mut g, idx) = duel(Species::Goat, (6, 4), (4, 4));
        g.actors[idx].motion = Motion { dir: (1, 0), run: 2, last_leap: None };
        let charge = g.start_charge(idx).expect("two straight steps make a charge");
        assert_eq!(charge.bonus, 3);
        assert!(!charge.knockback);
        assert!(logged(&g, "The goat charges! (+3 damage on the first hit)"));
        g.actors[idx].motion.run = 1;
        assert!(g.start_charge(idx).is_none());
        // The bonus waits for a hit, then is spent.
        g.actors[0].pos = (5, 4);
        let mut charge = Some(charge);
        for _ in 0..50 {
            g.bump_strike(idx, 0, 0, &mut charge);
            if charge.is_none() {
                break;
            }
        }
        assert!(charge.is_none());
    }

    #[test]
    fn player_leaps_in_a_direction_then_waits() {
        let mut g = Game::arena(1);
        g.actors.truncate(1);
        let flea = bugs::giant_flea(g.ids());
        g.set_player_body(flea);
        g.actors[0].pos = (2, 4);
        assert_eq!(g.motion_status(g.player()), vec!["Leap ready: up to 4 tiles (J)"]);
        assert!(g.player_act(Action::Leap { dx: 1, dy: 0 }));
        assert_eq!(g.player().pos, (6, 4));
        assert!(logged(&g, "You leap 4 tiles."));
        assert!(!g.player_act(Action::Leap { dx: 1, dy: 0 }));
        assert!(logged(&g, "You can leap again in 5 turns."));
        assert_eq!(g.motion_status(g.player()), vec!["Leap in 5 turns"]);
        for _ in 0..5 {
            g.player_act(Action::Wait);
        }
        // Stops before the wall at x = 11.
        g.actors[0].pos = (8, 4);
        assert!(g.player_act(Action::Leap { dx: 1, dy: 0 }));
        assert_eq!(g.player().pos, (10, 4));
        // Nothing to leap with.
        let human = body::human(g.ids());
        g.set_player_body(human);
        assert!(!g.player_act(Action::Leap { dx: -1, dy: 0 }));
    }

    #[test]
    fn enemies_leap_to_close_in() {
        let (mut g, idx) = duel(Species::GiantFlea, (2, 4), (8, 4));
        g.enemy_act(idx);
        let flea = &g.actors[idx];
        assert_eq!(distance(flea.pos, (2, 4)), 2);
        assert!(flea.motion.last_leap.is_some());
        assert!(logged(&g, "The giant flea leaps 4 tiles."));
        // Not again until it has waited.
        let before = g.actors[idx].pos;
        g.actors[idx].pos = (8, 4);
        g.enemy_act(idx);
        assert_ne!(g.actors[idx].pos, before);
        assert_eq!(distance(g.actors[idx].pos, (8, 4)), 1, "it walks instead");
    }

    #[test]
    fn frog_lashes_from_two_tiles_and_the_player_can_too() {
        let (mut g, idx) = duel(Species::Frog, (2, 4), (4, 4));
        g.enemy_act(idx);
        assert_eq!(g.actors[idx].pos, (4, 4), "it stays and lashes");
        assert!(g.log.iter().any(|l| l.starts_with("The frog lashes")));
        // Adjacent with no melee attack, it still lashes.
        let id = g.actors[idx].id;
        g.end_turn_effects(id);
        g.actors[idx].pos = (3, 4);
        let n = g.log.len();
        g.enemy_act(idx);
        assert!(g.log[n..].iter().any(|l| l.starts_with("The frog lashes")));
        // Out of reach it leaps closer (its jumping legs leap 3 tiles).
        g.end_turn_effects(id);
        g.actors[idx].pos = (6, 4);
        g.enemy_act(idx);
        assert_eq!(distance(g.actors[idx].pos, (2, 4)), 1);

        let frog = mundane::frog(g.ids());
        g.set_player_body(frog);
        let lash = g.shot_options().into_iter().find(|o| o.attack.verb == "lash").expect("the tongue is a shot");
        assert_eq!(lash.attack.range.map(|r| r.max), Some(2));
    }

    #[test]
    fn elephant_trunk_holds_a_weapon_and_attacks_with_it() {
        let mut g = Game::arena(1);
        let mut e = mundane::elephant(g.ids());
        let trunk = find(&e, &mundane::ELEPHANT_TRUNK);
        let def =
            items::ALL_GEAR.iter().copied().find(|d| d.melee.is_some() && d.launcher.is_none() && d.size <= 3).unwrap();
        let gear = Gear::new(g.ids().next(), def);
        assert!(e.hold(trunk, gear).is_ok());
        let a = e.attacks().into_iter().find(|a| a.source == trunk).unwrap();
        assert!(a.weapon.is_some());
    }
}
