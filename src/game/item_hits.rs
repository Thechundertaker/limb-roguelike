//! Item generation (handoff/item-generation-build-handoff.md), the weapon
//! hit side: what a held, thrown or fired item's base rules, affixes and
//! downsides do when it attacks. A launcher's shot uses the launcher's
//! affixes. Body-side (armour, shields, rings) is elsewhere.
//!
//! Hooks (one line each in the shared code):
//! - `Game::chance`: `item_accuracy_bonus` (flail against a shield).
//! - `Game::resolve_strike`: `item_bonus_damage` (Savage, Headhunter,
//!   Limb-cutter, Giant-slayer, banes), `armour_after_item_pierce` (base ignore
//!   protection, Piercing, Crushing), `item_destroys_or_severs` (Severing).
//! - `Game::strike_with`: `begin_item_strike` / `end_item_strike` (which item is striking,
//!   Loud), `item_after_landed_hit` (bolas, net).
//! - `on_hit_effects`: `item_on_hit` (on-hit statuses, scimitar bleed,
//!   Leeching, Bleeding edge).
//! - `Game::cut_inner`: `kills_with_grafting_item` (Grafter's), `harvested_mulch`
//!   (Harvesting), `item_on_kill` (Hungry).
//! - `Game::loose`: `item_hits.thrown` (the thrown item in flight).
//! - `Game::bump` and `Game::attack`: `note_swing_speed` (Swift);
//!   `player_action_cost`: `swing_cost`.
//! - `Game::attack` and `bump_strike`: `item_sweep` (scythe).
//! - `Action::Attack`: `attack_in_reach` (reach 2); the AI's `fight`:
//!   `fight_from_reach`.
//! - Net: `net_refuses_player` (player), `act_while_netted` (AI), `tick_item_effects`
//!   (end of turn).

use super::*;
use crate::creatures::families::families;
use crate::item_roll::{Affix, CreatureFamily, Downside};
use crate::status::{Inflict, StatusKind};

/// Savage, Headhunter, Limb-cutter, Giant-slayer and bane damage: this
/// times P (handoff).
pub const SITUATIONAL_DAMAGE: f32 = 2.0;
/// Swift: a melee swing made only with Swift weapons costs this percent of
/// a turn (handoff).
pub const SWIFT_COST_PCT: i32 = 75;
/// Harvesting: percent more mulch from a kill, times P (handoff).
pub const HARVEST_PCT: f32 = 25.0;
/// Hungry: mulch a kill with it eats from the player (handoff).
pub const HUNGRY_MULCH: u32 = 10;
/// Loud: sleepers within this many tiles wake when it is used (handoff).
pub const LOUD_RADIUS: i32 = 5;
/// Bleeding edge: percent of hits that make the wielder bleed (handoff).
pub const BLEEDING_EDGE_CHANCE: i32 = 10;
/// Bleeding edge: the wielder's Bleed (power 1, handoff; turns GUESS).
pub const BLEEDING_EDGE_BLEED: Inflict = Inflict::new(StatusKind::Bleed, 1, 3);
/// Severing: percent chance per P (handoff).
pub const SEVERING_PCT: f32 = 10.0;
/// Scimitar: Bleed chance per bleed tier on a sharp hit that does damage.
/// There was no tier system for sharp-hit bleeding, so a tier is a
/// Serrated-sized 20% chance of Bleed 1 for 3 turns. GUESS.
pub const BLEED_TIER_CHANCE: i32 = 20;
pub const BLEED_TIER_BLEED: Inflict = Inflict::new(StatusKind::Bleed, 1, 3);

/// The status an on-hit affix puts on: `power` P (from
/// `Gear::on_hit_statuses`) turned into that status's own scale, and its
/// turns. Statuses whose power is a percent or speed take more per P;
/// Stun and Sleep have none. All GUESS, from similar creature effects.
pub fn on_hit_inflict(kind: StatusKind, chance: i32, power: i32) -> Inflict {
    let (power, turns) = match kind {
        StatusKind::Stun => (0, 1),
        StatusKind::Sleep => (0, 2),
        StatusKind::Slow => (10 * power, 3),
        StatusKind::Frightened => (20 * power, 2),
        _ => (power, 3),
    };
    Inflict::new(kind, power, turns).with_chance(chance.clamp(0, 100))
}

/// Bane damage of an item with `bane_levels` (family, P) against a body
/// whose species carries `of` families: +2P for each bane that matches.
pub fn bane_damage(bane_levels: &[(CreatureFamily, f32)], of: &[CreatureFamily]) -> f32 {
    bane_levels.iter().filter(|(f, _)| of.contains(f)).map(|(_, p)| SITUATIONAL_DAMAGE * p).sum()
}

/// Whether two tiles `d` apart are a reach-2 line: two tiles straight or
/// diagonal.
pub fn reach_line(from: (i32, i32), to: (i32, i32)) -> Option<(i32, i32)> {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let ok = |v: i32| v == 0 || v.abs() == 2;
    (ok(dx) && ok(dy) && (dx, dy) != (0, 0)).then_some((from.0 + dx / 2, from.1 + dy / 2))
}

fn round(x: f32) -> i32 {
    x.round() as i32
}

/// What the weapon side keeps between hooks.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ItemHits {
    /// The item making the strike under way: (attacker id, defender id,
    /// the gear). Set by `begin_item_strike` for the length of `strike_with`.
    pub current: Option<(u32, u32, Gear)>,
    /// A thrown item in flight (`Game::loose`): it has left the hand, so
    /// `Attack::weapon` can't find it in a grip.
    pub thrown: Option<Gear>,
    /// The player's last swing was made only with Swift weapons.
    pub player_swift: bool,
    /// Netted actors and the turns of theirs the net still holds them.
    pub netted: Vec<(u32, i32)>,
}

impl Game {
    /// The item making `atk` for the actor at `att`: a held weapon or
    /// launcher, a worn weapon (claw blades), or the thrown item in
    /// flight. None for natural attacks.
    pub(crate) fn striking_item(&self, who: &Actor, atk: &Attack) -> Option<Gear> {
        let id = atk.weapon?;
        if let Some(g) = who.body.gear_by_id(id) {
            return Some(g.clone());
        }
        if atk.range.is_some() {
            return self.item_hits.thrown.clone();
        }
        None
    }

    /// The item of the strike under way, if it is the actor at `att`'s.
    fn current_striking_item(&self, att: usize) -> Option<&Gear> {
        let (a, _, g) = self.item_hits.current.as_ref()?;
        (*a == self.actors.get(att)?.id).then_some(g)
    }

    // ---- Strike start and end ----

    /// Hook at the start of `strike_with`: remember the striking item, and
    /// a Loud one wakes sleepers nearby. Returns what to restore after.
    pub(super) fn begin_item_strike(&mut self, att: usize, def: usize, atk: &Attack) -> Option<(u32, u32, Gear)> {
        let gear = self.striking_item(&self.actors[att], atk);
        let prev = self.item_hits.current.take();
        if let Some(g) = &gear {
            if g.downside_count(Downside::Loud) > 0 {
                self.wake_by_loud_item(att, g.def.name);
            }
        }
        self.item_hits.current = gear.map(|g| (self.actors[att].id, self.actors[def].id, g));
        prev
    }

    /// Hook at the end of `strike_with`.
    pub(super) fn end_item_strike(&mut self, prev: Option<(u32, u32, Gear)>) {
        self.item_hits.current = prev;
    }

    /// Loud: every sleeper within `LOUD_RADIUS` of the actor at `att`
    /// wakes.
    fn wake_by_loud_item(&mut self, att: usize, what: &str) {
        let at = self.actors[att].pos;
        let mut woke = false;
        for i in 0..self.actors.len() {
            if i != att
                && distance(self.actors[i].pos, at) <= LOUD_RADIUS
                && self.actors[i].status.remove(StatusKind::Sleep)
            {
                woke = true;
                if !self.unseen(i) {
                    let line = if self.actors[i].is_player() {
                        "You wake up!".to_string()
                    } else {
                        format!("The {} wakes up!", self.actors[i].name())
                    };
                    self.message(line);
                }
            }
        }
        if woke && !self.unseen(att) {
            let line = format!("{} is loud.", capitalised(&self.cause(att, what)));
            self.message(line);
        }
    }

    // ---- Accuracy, damage, armour ----

    /// Hook in `Game::chance`: accuracy the attack's item adds against
    /// `defender` (a flail against a held shield).
    pub(crate) fn item_accuracy_bonus(&self, attacker: &Actor, atk: &Attack, defender: &Actor) -> i32 {
        if atk.range.is_some() {
            return 0;
        }
        let Some(g) = atk.weapon.and_then(|id| attacker.body.grip_with(id)) else { return 0 };
        let bonus = g.gear.def.rules.vs_shield_accuracy;
        if bonus != 0 && defender.body.grips.iter().any(|x| x.gear.def.shield.is_some() && defender.body.grip_works(x))
        {
            bonus
        } else {
            0
        }
    }

    /// Hook in `resolve_strike`: damage the striking item adds against
    /// part `target` of the actor at `def` (before armour): Savage,
    /// Headhunter, Limb-cutter, Giant-slayer and banes. 0 for an attack
    /// that deals no damage (a net).
    pub(super) fn item_bonus_damage(&self, att: usize, def: usize, target: PartId, atk: &Attack) -> i32 {
        if atk.damage.1 <= 0 {
            return 0;
        }
        let Some(g) = self.current_striking_item(att) else { return 0 };
        let Some(part) = self.actors[def].body.part(target) else { return 0 };
        let mut bonus = 0.0;
        if part.hp * 2 < part.max_hp() {
            bonus += SITUATIONAL_DAMAGE * g.level(Affix::Savage);
        }
        match part.category() {
            Category::Head => bonus += SITUATIONAL_DAMAGE * g.level(Affix::Headhunter),
            Category::Limb | Category::Appendage => bonus += SITUATIONAL_DAMAGE * g.level(Affix::LimbCutter),
            _ => {}
        }
        if self.actors[def].body.size_class() > self.actors[att].body.size_class() {
            bonus += SITUATIONAL_DAMAGE * g.level(Affix::GiantSlayer);
        }
        if let Some(species) = self.actors[def].species {
            bonus += bane_damage(&bane_bonuses(g), families(species));
        }
        round(bonus)
    }

    /// Hook in `resolve_strike`: `armour` after what the striking item
    /// ignores (the base's own rule, Piercing on a sharp hit, Crushing on
    /// a blunt one). Never below 0.
    pub(super) fn armour_after_item_pierce(&self, att: usize, atk: &Attack, armour: i32) -> i32 {
        let Some(g) = self.current_striking_item(att) else { return armour };
        let mut ignore = g.def.rules.ignore_protection as f32;
        match atk.damage_type {
            DamageType::Sharp => ignore += g.level(Affix::Piercing),
            DamageType::Blunt => ignore += g.level(Affix::Crushing),
            DamageType::Elemental => {}
        }
        (armour - round(ignore)).max(0).min(armour.max(0))
    }

    /// Hook in `resolve_strike` when a hit brings part `target` of the
    /// actor at `def` to its end: Severing may cut a limb or appendage off whole
    /// (it keeps 1 HP) instead of destroying it.
    pub(super) fn item_destroys_or_severs(&mut self, att: usize, def: usize, target: PartId) -> Cut {
        let level = self.current_striking_item(att).map_or(0.0, |g| g.level(Affix::Severing));
        let limb = self.actors[def]
            .body
            .part(target)
            .is_some_and(|p| matches!(p.category(), Category::Limb | Category::Appendage));
        if level <= 0.0 || !limb || !self.rng.percent(round(SEVERING_PCT * level)) {
            return Cut::Destroy;
        }
        if let Some(p) = self.actors[def].body.part_mut(target) {
            p.hp = p.hp.max(1);
        }
        Cut::Sever
    }

    // ---- On hit ----

    /// Hook in `on_hit_effects` (a hit that did damage): the item's
    /// on-hit statuses (double chance from a blowgun), a scimitar's bleed,
    /// Leeching, and Bleeding edge.
    pub(super) fn item_on_hit(&mut self, att: usize, def: usize, atk: &Attack, target: PartId) {
        let Some(g) = self.current_striking_item(att).cloned() else { return };
        let source = self.actors[att].name();
        let cause = self.cause(att, g.def.name);
        let double = atk.range.is_some() && g.def.launcher.is_some_and(|l| l.status_double);
        for (kind, chance, power) in g.on_hit_statuses() {
            let chance = if double { chance * 2 } else { chance };
            let i = on_hit_inflict(kind, chance, power);
            if !self.rng.percent(i.chance) {
                continue;
            }
            let part = (kind != StatusKind::Stun).then_some(target);
            self.inflict(def, Inflict { chance: 100, ..i }, source, &cause, part);
        }
        let tier = g.def.rules.bleed_tier;
        if tier > 0 && atk.damage_type == DamageType::Sharp && self.rng.percent(tier * BLEED_TIER_CHANCE) {
            self.inflict(def, BLEED_TIER_BLEED, source, &cause, Some(target));
        }
        if g.has(Affix::Leeching) {
            let body = &mut self.actors[att].body;
            let before: i32 = body.parts.iter().map(|p| p.hp).sum();
            body.regenerate(1);
            let healed = body.parts.iter().map(|p| p.hp).sum::<i32>() - before;
            if healed > 0 {
                let whom = if self.actors[att].is_player() { "you" } else { "it" };
                self.message(format!("{} heals {whom} {healed} HP.", capitalised(&cause)));
            }
        }
        if g.downside_count(Downside::BleedingEdge) > 0 && self.rng.percent(BLEEDING_EDGE_CHANCE) {
            let main = self.actors[att].body.part(atk.source).map(|p| p.id);
            self.inflict(att, BLEEDING_EDGE_BLEED, source, &format!("{cause}'s bleeding edge"), main);
        }
    }

    /// Hook in `strike_with` after any landed hit (even for 0): a thrown
    /// item's own effect (bolas: Slow; net: held for `net_turns`).
    pub(super) fn item_after_landed_hit(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        if atk.range.is_none() {
            return;
        }
        let (Some(a), Some(d)) = (self.index_of(att_id), self.index_of(def_id)) else { return };
        let Some(g) = self.current_striking_item(a).cloned() else { return };
        if g.def.launcher.is_some() {
            return;
        }
        if let Some(i) = g.def.thrown_inflict {
            let cause = self.cause(a, g.def.name);
            self.inflict(d, i, self.actors[a].name(), &cause, None);
        }
        if g.def.net_turns > 0 {
            self.throw_net_over(d, g.def.net_turns);
        }
    }

    /// Hold the actor at `idx` in a net for `turns` of its turns.
    pub(crate) fn throw_net_over(&mut self, idx: usize, turns: i32) {
        let id = self.actors[idx].id;
        match self.item_hits.netted.iter_mut().find(|(n, _)| *n == id) {
            Some(e) => e.1 = e.1.max(turns),
            None => self.item_hits.netted.push((id, turns)),
        }
        let who = if self.actors[idx].is_player() {
            "You are".to_string()
        } else {
            format!("The {} is", self.actors[idx].name())
        };
        self.message(format!("{who} caught in the net ({turns} turns)."));
    }

    /// Turns the net still holds the actor with this id (0: free).
    pub fn net_turns_left(&self, id: u32) -> i32 {
        self.item_hits.netted.iter().find(|(n, _)| *n == id).map_or(0, |e| e.1)
    }

    /// Hook at the end of each actor turn: a net loses a turn.
    pub(super) fn tick_item_effects(&mut self, id: u32) {
        let Some(e) = self.item_hits.netted.iter_mut().find(|(n, _)| *n == id) else { return };
        e.1 -= 1;
        if e.1 > 0 {
            return;
        }
        self.item_hits.netted.retain(|(n, _)| *n != id);
        if let Some(i) = self.index_of(id).filter(|i| !self.unseen(*i)) {
            let who = if self.actors[i].is_player() {
                "You get".to_string()
            } else {
                format!("The {} gets", self.actors[i].name())
            };
            self.message(format!("{who} free of the net."));
        }
    }

    /// Hook in `player_action_cost`: a netted player can't step or leap
    /// (attacking, shooting and using things still work).
    pub(super) fn net_refuses_player(&mut self, action: &Action) -> Option<Result<Option<i32>, String>> {
        self.item_hits.player_swift = false;
        let turns = self.net_turns_left(PLAYER_ID);
        if turns <= 0 {
            return None;
        }
        let held = format!("You are caught in a net ({turns} turns).");
        match *action {
            Action::Move(dx, dy) => {
                let me = self.player().pos;
                let to = (me.0 + dx, me.1 + dy);
                if self.actor_at(to).is_some() || !self.can_step(0, to) {
                    return None;
                }
                Some(Err(held))
            }
            Action::Leap { .. }
            | Action::WallStep { .. }
            | Action::Descend
            | Action::DescendTo(_)
            | Action::DescendFed { .. } => Some(Err(held)),
            _ => None,
        }
    }

    /// Hook in `enemy_act`: a netted creature fights where it stands (a
    /// melee or ranged attack on its target) or waits. True if it was
    /// netted (its turn is used).
    pub(super) fn act_while_netted(&mut self, idx: usize) -> bool {
        if self.net_turns_left(self.actors[idx].id) <= 0 {
            return false;
        }
        self.mute = !self.sees(0, self.actors[idx].pos);
        if let super::ai_act::Plan::Fight(t) = self.plan(idx) {
            if !self.actors[t].swallowed() {
                self.actors[idx].mind.target = Some(self.actors[t].id);
                let d = distance(self.actors[idx].pos, self.actors[t].pos);
                if d == 1 {
                    self.bump(idx, t);
                } else if !self.enemy_try_ranged(idx, t) && d == 2 {
                    self.fight_from_reach(idx, t);
                }
            }
        }
        true
    }

    // ---- Kills and cuts ----

    /// Hook in `cut_inner`: whether the cut of the actor at `idx` comes
    /// from a Grafter's item striking it. Parts that fall off a living body
    /// with the cut then all drop intact (none roll to mulch).
    pub(super) fn kills_with_grafting_item(&self, idx: usize) -> bool {
        let Some((_, d, g)) = &self.item_hits.current else { return false };
        *d == self.actors[idx].id && g.has(Affix::Grafters)
    }

    /// Hook in `cut_inner` on a kill: Harvesting adds 25% x P to the
    /// corpse's mulch.
    pub(super) fn harvested_mulch(&self, idx: usize, alive: bool, amount: u32) -> u32 {
        let Some((_, d, g)) = &self.item_hits.current else { return amount };
        if alive || *d != self.actors[idx].id {
            return amount;
        }
        let pct = HARVEST_PCT * g.level(Affix::Harvesting);
        amount + (amount as f32 * pct / 100.0).round() as u32
    }

    /// Hook in `cut_inner` on a kill: a Hungry item the player killed with
    /// eats `HUNGRY_MULCH` mulch (never below 0). Nothing for creatures.
    pub(super) fn item_on_kill(&mut self, idx: usize) {
        let Some((a, d, g)) = &self.item_hits.current else { return };
        if *a != PLAYER_ID || *d != self.actors[idx].id {
            return;
        }
        let n = g.downside_count(Downside::Hungry) as u32 * HUNGRY_MULCH;
        if n == 0 {
            return;
        }
        let name = g.def.name;
        let eaten = n.min(self.mulch);
        self.mulch -= eaten;
        self.message(format!("Your {name} is hungry: it eats {eaten} mulch."));
    }

    // ---- Swift ----

    /// Hook in `Game::bump` and `Game::attack`: a swing whose attacks are
    /// all made with Swift weapons costs `SWIFT_COST_PCT` of a turn (the
    /// player's cost through `swing_cost`, a creature's here).
    pub(super) fn note_swing_speed<'a>(&mut self, att: usize, attacks: impl IntoIterator<Item = &'a Attack>) {
        let mut any = false;
        let mut all = true;
        for atk in attacks {
            any = true;
            all &= self
                .striking_item(&self.actors[att], atk)
                .is_some_and(|g| g.has(Affix::Swift) && g.def.melee.is_some());
        }
        if !(any && all) {
            return;
        }
        if self.actors[att].is_player() {
            self.item_hits.player_swift = true;
        } else {
            self.actors[att].mind.extra_cost -= TURN - TURN * SWIFT_COST_PCT / 100;
        }
    }

    /// Hook in `player_action_cost`: the cost of the player's melee
    /// action (a whole turn, less for a Swift swing).
    pub(super) fn swing_cost(&mut self) -> i32 {
        if std::mem::take(&mut self.item_hits.player_swift) {
            TURN * SWIFT_COST_PCT / 100
        } else {
            TURN
        }
    }

    // ---- Reach and sweep ----

    /// Whether attack `attack` (an index into `Body::attacks()`) of the
    /// actor at `att` reaches the actor at `def`: next to it, or 2 tiles
    /// off in a straight or diagonal line with a reach-2 weapon and an
    /// open, empty tile between.
    pub(crate) fn attack_in_reach(&self, att: usize, def: usize, attack: usize) -> bool {
        let (from, to) = (self.actors[att].pos, self.actors[def].pos);
        match distance(from, to) {
            1 => true,
            2 => self.actors[att]
                .body
                .attacks()
                .get(attack)
                .is_some_and(|a| self.weapon_reaches(&self.actors[att], a, to)),
            _ => false,
        }
    }

    /// Whether `atk` by `who` reaches the tile `to`, 2 tiles off.
    fn weapon_reaches(&self, who: &Actor, atk: &Attack, to: (i32, i32)) -> bool {
        let arm = strange_strikes::on_part_or_limb(&who.body, atk.source, ExtraEffect::LongReach);
        let weapon = atk.weapon.and_then(|id| who.body.grip_with(id)).map_or(1, |g| g.gear.def.rules.reach);
        let reach = if arm { weapon.max(2) } else { weapon };
        let Some(mid) = reach_line(who.pos, to) else { return false };
        reach >= 2 && atk.range.is_none() && self.map.is_open(mid.0, mid.1) && self.actor_at(mid).is_none()
    }

    /// Indices of the attacks of the actor at `att` that reach the actor
    /// at `def` from 2 tiles off.
    pub fn attacks_reaching(&self, att: usize, def: usize) -> Vec<usize> {
        let who = &self.actors[att];
        let to = self.actors[def].pos;
        if distance(who.pos, to) != 2 {
            return Vec::new();
        }
        who.body.attacks().iter().enumerate().filter(|(_, a)| self.weapon_reaches(who, a, to)).map(|(i, _)| i).collect()
    }

    /// Whether the player can strike the actor with this id from 2 tiles
    /// off (a reach weapon).
    pub fn player_can_reach(&self, id: u32) -> bool {
        self.index_of(id).is_some_and(|d| !self.attacks_reaching(0, d).is_empty())
    }

    /// Seen enemies the player can attack: next to them, or in reach of a
    /// reach weapon.
    pub fn seen_attackable_enemies(&self) -> Vec<u32> {
        let mut out = self.seen_adjacent_enemies();
        let me = self.player().pos;
        for a in &self.actors {
            if !a.is_player()
                && !a.swallowed()
                && distance(a.pos, me) == 2
                && self.player_sees(a.pos)
                && !self.is_hidden(a)
                && self.player_can_reach(a.id)
            {
                out.push(a.id);
            }
        }
        out
    }

    /// Hook in the AI's `fight`: a creature 2 tiles from its target strikes
    /// with its best reach attack. True if it struck.
    pub(super) fn fight_from_reach(&mut self, idx: usize, t: usize) -> bool {
        let reach = self.attacks_reaching(idx, t);
        let previews = self.attack_previews(&self.actors[idx], &self.actors[t]);
        let values = self.preview_values(&self.actors[idx], &self.actors[t], &previews);
        let Some(best) = reach.into_iter().max_by(|a, b| values[*a].total_cmp(&values[*b])) else { return false };
        self.attack(idx, t, best, None);
        true
    }

    /// Hook after a melee strike in `Game::attack` and `bump_strike`: a
    /// sweeping weapon (scythe) also strikes one other foe next to the
    /// attacker, for half damage.
    pub(super) fn item_sweep(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        if atk.range.is_some() || self.state != RunState::Playing {
            return;
        }
        let Some(a) = self.index_of(att_id) else { return };
        let sweeps =
            atk.weapon.and_then(|id| self.actors[a].body.grip_with(id)).is_some_and(|g| g.gear.def.rules.sweep);
        if !sweeps {
            return;
        }
        let me = self.actors[a].pos;
        let Some(o) = self.hostiles_of(a).into_iter().find(|i| {
            self.actors[*i].id != def_id
                && !self.actors[*i].swallowed()
                && distance(self.actors[*i].pos, me) == 1
                && !self.is_hidden(&self.actors[*i])
        }) else {
            return;
        };
        let mut half = atk.clone();
        half.damage = ((atk.damage.0 + 1) / 2, (atk.damage.1 + 1) / 2);
        let line = format!("{} sweeps on!", capitalised(&self.cause(a, atk.source_name)));
        self.message(line);
        let chance = self.chance(&self.actors[a], &half, &self.actors[o], None);
        self.strike(a, o, &half, None, chance);
    }
}

/// The item's banes: (family, P) for each.
fn bane_bonuses(g: &Gear) -> Vec<(CreatureFamily, f32)> {
    let p = g.power();
    g.roll.affixes.iter().filter_map(|a| if let Affix::Bane(f) = a.affix { Some((f, p)) } else { None }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_roll::{AffixRoll, Roll};
    use crate::items::{GearDef, GearId};
    use crate::test_util::{bare_arena, find, give, index, logged, tough, toughen};

    fn roll(affixes: &[Affix], downsides: &[Downside]) -> Roll {
        let mut v: Vec<AffixRoll> = affixes.iter().map(|a| AffixRoll { affix: *a, downside: None }).collect();
        v.extend(downsides.iter().map(|d| AffixRoll { affix: Affix::Keen, downside: Some(*d) }));
        Roll { affixes: v, ..Roll::default() }
    }

    /// Put `def` with these affixes in a free hand of the actor at `idx`.
    fn hold_rolled(g: &mut Game, idx: usize, def: &'static GearDef, r: Roll) -> GearId {
        let gear = Gear::rolled(g.ids().next(), def, r);
        let id = gear.id;
        let body = &mut g.actors[idx].body;
        let hand = body.hands().into_iter().find(|h| body.grip_of(*h).is_none()).expect("a free hand");
        if def.size > 3 {
            // Too big for two human hands: grip it with all of them anyway.
            let hands = body.hands();
            body.grips.push(crate::body::Grip { gear, hands });
        } else {
            assert!(body.hold(hand, gear).is_ok(), "held");
        }
        id
    }

    fn hold(g: &mut Game, idx: usize, def: &'static GearDef, affixes: &[Affix]) -> GearId {
        hold_rolled(g, idx, def, roll(affixes, &[]))
    }

    /// The player's attack with gear `id`.
    fn weapon_attack(g: &Game, id: GearId) -> (usize, Attack) {
        g.player().body.attacks().into_iter().enumerate().find(|(_, a)| a.weapon == Some(id)).expect("weapon attack")
    }

    /// A creature with a human body at `pos` (hands to hold things).
    fn human_foe(g: &mut Game, pos: (i32, i32)) -> usize {
        let b = crate::body::human(g.ids());
        let id = g.add_test_creature(Species::Ape, b, pos);
        let i = index(g, id);
        g.actors[i].mind.fixed = Some(Temperament::Aggressive);
        i
    }

    /// A human arena with a still, tough creature at `pos` (`None`: a
    /// human-bodied one).
    fn arena_with(seed: u64, species: Option<Species>, pos: (i32, i32)) -> (Game, usize) {
        let mut g = bare_arena(seed, (10, 10));
        let id = match species {
            Some(s) => g.add_test_enemy(s, pos),
            None => {
                let i = human_foe(&mut g, pos);
                g.actors[i].id
            }
        };
        let i = index(&g, id);
        tough(&mut g, i);
        g.actors[i].energy = -1_000_000;
        g.update_fov();
        (g, i)
    }

    /// Total HP lost by the actor at `i` over `n` sure hits of `atk` on
    /// part `aim`, from full each time.
    fn dealt(g: &mut Game, i: usize, atk: &Attack, aim: PartId, n: usize) -> i32 {
        let mut total = 0;
        for _ in 0..n {
            let before = g.actors[i].body.part(aim).unwrap().hp;
            g.strike(0, i, atk, Some(aim), 100);
            let after = g.actors[i].body.part(aim).map_or(0, |p| p.hp);
            g.actors[i].body.part_mut(aim).unwrap().hp = before;
            total += before - after;
        }
        total
    }

    fn fixed(mut atk: Attack, d: i32) -> Attack {
        atk.damage = (d, d);
        atk
    }

    #[test]
    fn on_hit_inflicts_scale_power_per_status() {
        assert_eq!(on_hit_inflict(StatusKind::Slow, 20, 2).power, 20);
        assert_eq!(on_hit_inflict(StatusKind::Stun, 10, 2).power, 0);
        assert_eq!(on_hit_inflict(StatusKind::Bleed, 30, 2).power, 2);
        assert_eq!(on_hit_inflict(StatusKind::Bleed, 130, 2).chance, 100);
    }

    #[test]
    fn bane_damage_matches_families() {
        let banes = [(CreatureFamily::Beast, 1.0), (CreatureFamily::Undead, 1.5)];
        assert_eq!(bane_damage(&banes, &[]), 0.0);
        assert_eq!(bane_damage(&banes, &[CreatureFamily::Beast]), 2.0);
        assert_eq!(bane_damage(&banes, &[CreatureFamily::Undead, CreatureFamily::Beast]), 5.0);
        assert_eq!(bane_damage(&banes, &[CreatureFamily::Bird]), 0.0);
        let g = Gear::rolled(1, &items::KNIFE, roll(&[Affix::Bane(CreatureFamily::Bird)], &[]));
        assert_eq!(bane_bonuses(&g), vec![(CreatureFamily::Bird, 1.0)]);
    }

    #[test]
    fn reach_lines_are_straight_or_diagonal() {
        assert_eq!(reach_line((5, 5), (7, 5)), Some((6, 5)));
        assert_eq!(reach_line((5, 5), (3, 3)), Some((4, 4)));
        assert_eq!(reach_line((5, 5), (7, 6)), None);
        assert_eq!(reach_line((5, 5), (5, 5)), None);
    }

    #[test]
    fn situational_damage_affixes_add_two_p() {
        let (mut g, i) = arena_with(1, Some(Species::Hound), (11, 10));
        let head = crate::test_util::heads(&g.actors[i].body)[0];
        let leg = g.actors[i].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
        let bonus = |g: &mut Game, affixes: &[Affix], part: PartId| {
            g.actors[0].body.grips.clear();
            let w = hold(g, 0, &items::SHORT_SWORD, affixes);
            let atk = weapon_attack(g, w).1;
            let prev = g.begin_item_strike(0, i, &atk);
            let b = g.item_bonus_damage(0, i, part, &atk);
            g.end_item_strike(prev);
            b
        };
        assert_eq!(bonus(&mut g, &[], head), 0);
        assert_eq!(bonus(&mut g, &[Affix::Headhunter], head), 2);
        assert_eq!(bonus(&mut g, &[Affix::Headhunter], leg), 0);
        assert_eq!(bonus(&mut g, &[Affix::LimbCutter], leg), 2);
        assert_eq!(bonus(&mut g, &[Affix::LimbCutter, Affix::LimbCutter], leg), 4);
        assert_eq!(bonus(&mut g, &[Affix::LimbCutter], head), 0);
        // Through a real strike: a sure hit on the leg deals 2 more.
        let w = hold(&mut g, 0, &items::SHORT_SWORD, &[Affix::LimbCutter]);
        let atk = fixed(weapon_attack(&g, w).1, 5);
        let mut plain = atk.clone();
        plain.weapon = None;
        let base = dealt(&mut g, i, &plain, leg, 1);
        let more = dealt(&mut g, i, &atk, leg, 1);
        assert!(more == base + 2 || more == 0 || base == 0, "{base} -> {more}");
    }

    #[test]
    fn savage_hits_hurt_parts_and_giant_slayer_big_bodies() {
        let (mut g, i) = arena_with(2, Some(Species::Hound), (11, 10));
        let sv = hold(&mut g, 0, &items::SHORT_SWORD, &[Affix::Savage, Affix::GiantSlayer]);
        let atk = fixed(weapon_attack(&g, sv).1, 5);
        let head = crate::test_util::heads(&g.actors[i].body)[0];
        let max = g.actors[i].body.part(head).unwrap().max_hp();
        g.actors[i].body.part_mut(head).unwrap().hp = max;
        g.begin_item_strike(0, i, &atk);
        let full = g.item_bonus_damage(0, i, head, &atk);
        g.actors[i].body.part_mut(head).unwrap().hp = max / 2 - 1;
        let hurt = g.item_bonus_damage(0, i, head, &atk);
        g.end_item_strike(None);
        assert_eq!(hurt - full, 2, "savage +2 under half HP");
        // A hound is not bigger than a human: no giant-slayer bonus.
        assert!(g.actors[i].body.size_class() <= g.player().body.size_class());
        assert_eq!(full, 0);
    }

    #[test]
    fn piercing_crushing_and_base_rules_ignore_protection() {
        let (mut g, _) = arena_with(3, Some(Species::Hound), (11, 10));
        let p = hold(&mut g, 0, &items::SHORT_SWORD, &[Affix::Piercing]);
        let atk = weapon_attack(&g, p).1;
        g.begin_item_strike(0, 1, &atk);
        assert_eq!(g.armour_after_item_pierce(0, &atk, 3), 2);
        assert_eq!(g.armour_after_item_pierce(0, &atk, 0), 0);
        g.end_item_strike(None);
        g.actors[0].body.grips.clear();
        let w = hold(&mut g, 0, &items::WARHAMMER, &[Affix::Crushing]);
        let atk = weapon_attack(&g, w).1;
        g.begin_item_strike(0, 1, &atk);
        assert_eq!(g.armour_after_item_pierce(0, &atk, 5), 2, "warhammer 2 + crushing 1");
        assert_eq!(g.armour_after_item_pierce(0, &atk, 1), 0);
        g.end_item_strike(None);
    }

    #[test]
    fn flail_gains_accuracy_against_a_shield() {
        let (mut g, i) = arena_with(4, None, (11, 10));
        g.actors[i].body.grips.clear();
        let f = hold(&mut g, 0, &items::FLAIL, &[]);
        let atk = weapon_attack(&g, f).1;
        assert_eq!(g.item_accuracy_bonus(g.player(), &atk, &g.actors[i]), 0);
        hold(&mut g, i, &items::SHIELD, &[]);
        assert_eq!(g.item_accuracy_bonus(g.player(), &atk, &g.actors[i]), 1);
    }

    #[test]
    fn swift_swings_cost_three_quarters_of_a_turn() {
        let (mut g, i) = arena_with(5, None, (11, 10));
        // Two hands, both with swift knives: the bump is all swift.
        hold(&mut g, 0, &items::KNIFE, &[Affix::Swift]);
        hold(&mut g, 0, &items::KNIFE, &[Affix::Swift]);
        toughen(&mut g);
        let all = g.player().body.attacks();
        let swift: Vec<&Attack> = all.iter().filter(|a| a.weapon.is_some()).collect();
        g.note_swing_speed(0, swift);
        assert_eq!(g.swing_cost(), TURN * 3 / 4);
        assert_eq!(g.swing_cost(), TURN, "taken once");
        // A fist joining the swing makes it a whole turn.
        g.note_swing_speed(0, all.iter());
        let has_bare = all.iter().any(|a| a.weapon.is_none());
        assert_eq!(g.swing_cost(), if has_bare { TURN } else { TURN * 3 / 4 });
        // Through the real action: the player's energy drops by 750.
        g.actors[0].energy = 10_000;
        let (k, _) = weapon_attack(&g, g.player().body.grips[0].gear.id);
        let target = g.actors[i].id;
        let before = g.actors[0].energy;
        g.player_act(Action::Attack { target, attack: k, aim: None });
        let spent = before - g.actors[0].energy;
        assert_eq!(spent, TURN * 3 / 4);
        // A creature's swing takes its saving off its next turn's cost.
        hold(&mut g, i, &items::KNIFE, &[Affix::Swift]);
        let atk: Vec<Attack> = g.actors[i].body.attacks().into_iter().filter(|a| a.weapon.is_some()).collect();
        g.note_swing_speed(i, atk.iter());
        assert_eq!(g.actors[i].mind.extra_cost, -(TURN / 4));
    }

    #[test]
    fn reach_weapons_strike_two_tiles_off_in_a_clear_line() {
        let (mut g, i) = arena_with(6, Some(Species::Hound), (12, 10));
        let w = hold(&mut g, 0, &items::WHIP, &[]);
        let (k, _) = weapon_attack(&g, w);
        assert!(g.attack_in_reach(0, i, k));
        assert!(g.player_can_reach(g.actors[i].id));
        assert!(g.seen_attackable_enemies().contains(&g.actors[i].id));
        let target = g.actors[i].id;
        assert!(g.player_act(Action::Attack { target, attack: k, aim: None }));
        assert!(logged(&g, "whip"), "{:?}", g.log);
        // A fist can't reach.
        let fist = g.player().body.attacks().iter().position(|a| a.weapon.is_none()).unwrap();
        assert!(!g.attack_in_reach(0, i, fist));
        // Not a straight or diagonal line.
        g.actors[i].pos = (12, 11);
        assert!(!g.attack_in_reach(0, i, k));
        // Something in between blocks it.
        g.actors[i].pos = (12, 10);
        let other = g.add_test_enemy(Species::Rat, (11, 10));
        let o = index(&g, other);
        g.actors[o].energy = -1_000_000;
        assert!(!g.attack_in_reach(0, i, k));
    }

    #[test]
    fn creatures_with_reach_weapons_strike_from_two_tiles() {
        let (mut g, i) = arena_with(7, None, (12, 10));
        g.actors[i].body.grips.clear();
        hold(&mut g, i, &items::HALBERD, &[]);
        toughen(&mut g);
        assert!(g.fight_from_reach(i, 0));
        assert!(logged(&g, "halberd"), "{:?}", g.log);
    }

    #[test]
    fn scythe_sweeps_one_other_foe_for_half() {
        let (mut g, i) = arena_with(8, Some(Species::Hound), (11, 10));
        let other = g.add_test_enemy(Species::Hound, (9, 10));
        let o = index(&g, other);
        tough(&mut g, o);
        g.actors[o].energy = -1_000_000;
        let s = hold(&mut g, 0, &items::SCYTHE, &[]);
        let (k, _) = weapon_attack(&g, s);
        let hp = |g: &Game, idx: usize| g.actors[idx].body.parts.iter().map(|p| p.hp).sum::<i32>();
        let before = hp(&g, o);
        for _ in 0..20 {
            g.attack(0, i, k, None);
        }
        assert!(logged(&g, "sweeps on"), "{:?}", g.log);
        assert!(hp(&g, o) < before);
    }

    #[test]
    fn on_hit_statuses_land_and_blowgun_doubles_them() {
        let (mut g, i) = arena_with(9, Some(Species::Hound), (11, 10));
        let v = hold_rolled(&mut g, 0, &items::SHORT_SWORD, Roll { floor: 13, ..roll(&[Affix::Venomous], &[]) });
        let atk = fixed(weapon_attack(&g, v).1, 30);
        let mut landed = 0;
        for _ in 0..50 {
            g.actors[i].status.remove(StatusKind::Poison);
            g.strike(0, i, &atk, None, 100);
            if g.actors[i].status.has(StatusKind::Poison) {
                landed += 1;
            }
        }
        // P = 5 at floor 13: 100% chance.
        assert_eq!(landed, 50);
        // Blowgun: 20% doubled to 40%.
        let gun = Gear::rolled(g.ids().next(), &items::BLOWGUN, roll(&[Affix::Lulling, Affix::Stunning], &[]));
        let mut shot = atk.clone();
        shot.range = Some(items::RangeDef { min: 2, max: 6, falloff: 0.0 });
        g.item_hits.current = Some((0, g.actors[i].id, gun));
        let mut slept = 0;
        for _ in 0..400 {
            g.actors[i].status.remove(StatusKind::Sleep);
            g.actors[i].status.remove(StatusKind::Stun);
            g.item_on_hit(0, i, &shot, crate::test_util::heads(&g.actors[i].body)[0]);
            if g.actors[i].status.has(StatusKind::Sleep) {
                slept += 1;
            }
        }
        assert!((50..110).contains(&slept), "about 20% (10% doubled): {slept}");
    }

    #[test]
    fn scimitar_sharp_hits_may_bleed() {
        let (mut g, i) = arena_with(10, Some(Species::Hound), (11, 10));
        let s = hold(&mut g, 0, &items::SCIMITAR, &[]);
        let atk = fixed(weapon_attack(&g, s).1, 30);
        let mut bled = 0;
        for _ in 0..300 {
            g.actors[i].status.remove(StatusKind::Bleed);
            g.strike(0, i, &atk, None, 100);
            if g.actors[i].status.has(StatusKind::Bleed) {
                bled += 1;
            }
        }
        assert!((30..100).contains(&bled), "about 20%: {bled}");
    }

    #[test]
    fn bolas_slow_and_nets_hold() {
        let (mut g, i) = arena_with(11, Some(Species::Hound), (12, 10));
        let bolas = Gear::new(g.ids().next(), &items::BOLAS);
        g.gear.push(bolas);
        let opt = g.shot_options().into_iter().find(|o| o.label.contains("bolas")).unwrap();
        let id = g.actors[i].id;
        let mut a = opt.attack.clone();
        a.accuracy = 1000;
        g.item_hits.thrown = Some(g.gear[0].clone());
        g.strike(0, i, &a, None, 100);
        g.item_hits.thrown = None;
        assert!(g.actors[i].status.has(StatusKind::Slow));
        // Net: held, no damage.
        let net = Gear::new(g.ids().next(), &items::NET);
        g.item_hits.thrown = Some(net.clone());
        let mut n = a.clone();
        n.weapon = Some(net.id);
        n.damage = (0, 0);
        let hp: i32 = g.actors[i].body.parts.iter().map(|p| p.hp).sum();
        g.strike(0, i, &n, None, 100);
        g.item_hits.thrown = None;
        assert_eq!(g.net_turns_left(id), 3);
        assert_eq!(hp, g.actors[i].body.parts.iter().map(|p| p.hp).sum::<i32>());
        for _ in 0..3 {
            g.tick_item_effects(id);
        }
        assert_eq!(g.net_turns_left(id), 0);
        assert!(logged(&g, "free of the net"), "{:?}", &g.log[g.log.len().saturating_sub(6)..]);
    }

    #[test]
    fn a_netted_player_cannot_step() {
        let mut g = bare_arena(12, (10, 10));
        g.throw_net_over(0, 2);
        assert!(!g.player_act(Action::Move(1, 0)));
        assert_eq!(g.player().pos, (10, 10));
        assert!(g.player_act(Action::Wait));
        assert!(g.player_act(Action::Wait));
        assert!(g.player_act(Action::Move(1, 0)));
        assert_eq!(g.player().pos, (11, 10));
    }

    #[test]
    fn a_netted_creature_stays_put() {
        let mut g = bare_arena(13, (10, 10));
        toughen(&mut g);
        let id = g.add_test_enemy(Species::Hound, (14, 10));
        let i = index(&g, id);
        g.actors[i].mind.fixed = Some(Temperament::Aggressive);
        g.throw_net_over(i, 5);
        g.actors[i].energy = ACT_THRESHOLD;
        g.enemy_act(i);
        assert_eq!(g.actors[index(&g, id)].pos, (14, 10));
    }

    #[test]
    fn weapon_elements_apply_damage_and_status() {
        let (mut g, i) = arena_with(14, Some(Species::Hound), (11, 10));
        let f = hold(&mut g, 0, &items::SHORT_SWORD, &[Affix::Element(Element::Fire)]);
        let atk = weapon_attack(&g, f).1;
        assert_eq!(atk.element, Some(Element::Fire));
        assert_eq!(attack_element_of(&g.player().body, &atk), Some(Element::Fire));
        let atk = fixed(atk, 20);
        let mut burned = 0;
        for _ in 0..200 {
            g.actors[i].status.remove(StatusKind::Burning);
            g.strike(0, i, &atk, None, 100);
            if g.actors[i].status.has(StatusKind::Burning) {
                burned += 1;
            }
        }
        assert!(burned > 0, "the fire hit status lands from a weapon");
        assert!(logged(&g, " fire"), "the hit names its element");
    }

    #[test]
    fn leeching_heals_and_bleeding_edge_bleeds_the_wielder() {
        let (mut g, i) = arena_with(15, Some(Species::Hound), (11, 10));
        let l = hold_rolled(&mut g, 0, &items::SHORT_SWORD, roll(&[Affix::Leeching], &[Downside::BleedingEdge]));
        let atk = fixed(weapon_attack(&g, l).1, 30);
        let arm = g.player().body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
        g.actors[0].body.part_mut(arm).unwrap().hp = 1;
        g.strike(0, i, &atk, None, 100);
        assert!(g.player().body.part(arm).unwrap().hp >= 2, "healed 1");
        let mut bled = 0;
        for _ in 0..300 {
            g.actors[0].status.remove(StatusKind::Bleed);
            g.strike(0, i, &atk, None, 100);
            if g.player().status.has(StatusKind::Bleed) {
                bled += 1;
            }
        }
        assert!((10..60).contains(&bled), "about 10%: {bled}");
    }

    #[test]
    fn loud_weapons_wake_sleepers_nearby() {
        let (mut g, i) = arena_with(16, Some(Species::Hound), (11, 10));
        let near = g.add_test_enemy(Species::Rat, (14, 10));
        let far = g.add_test_enemy(Species::Rat, (10, 17));
        for id in [near, far] {
            let k = index(&g, id);
            give(&mut g, k, StatusKind::Sleep, 0, 50);
            g.actors[k].energy = -1_000_000;
        }
        let l = hold_rolled(&mut g, 0, &items::CLUB, roll(&[], &[Downside::Loud]));
        let atk = weapon_attack(&g, l).1;
        g.strike(0, i, &atk, None, 0);
        assert!(!g.actors[index(&g, near)].status.has(StatusKind::Sleep));
        assert!(g.actors[index(&g, far)].status.has(StatusKind::Sleep));
    }

    #[test]
    fn harvesting_adds_mulch_and_hungry_eats_it() {
        let mut g = bare_arena(17, (10, 10));
        let id = g.add_test_enemy(Species::Rat, (11, 10));
        let i = index(&g, id);
        let w = hold_rolled(
            &mut g,
            0,
            &items::SHORT_SWORD,
            Roll { floor: 4, ..roll(&[Affix::Harvesting], &[Downside::Hungry]) },
        );
        let gear = g.player().body.grip_with(w).unwrap().gear.clone();
        g.item_hits.current = Some((0, id, gear));
        assert_eq!(g.harvested_mulch(i, true, 100), 100, "only kills");
        // P = 2: +50%.
        assert_eq!(g.harvested_mulch(i, false, 100), 150);
        g.mulch = 25;
        g.item_on_kill(i);
        assert_eq!(g.mulch, 15);
        g.mulch = 4;
        g.item_on_kill(i);
        assert_eq!(g.mulch, 0);
        g.item_hits.current = None;
    }

    #[test]
    fn grafters_drops_cut_off_parts_intact() {
        // A hound's head destroyed by a Grafter's blade: nothing falls off a
        // head-rooted body that lives, so destroy a leg holding a paw.
        let mut g = bare_arena(18, (10, 10));
        g.mulch_chance = 100;
        let i = human_foe(&mut g, (11, 10));
        let id = g.actors[i].id;
        g.actors[i].body.grips.clear();
        let w = hold(&mut g, 0, &items::SHORT_SWORD, &[Affix::Grafters]);
        let gear = g.player().body.grip_with(w).unwrap().gear.clone();
        let arm = find(&g.actors[i].body, &crate::body::HUMAN_ARM);
        g.item_hits.current = Some((0, id, gear));
        let floor = g.floor.len();
        g.cut(i, arm, "you", Cut::Destroy);
        g.item_hits.current = None;
        assert!(g.floor.len() > floor, "the hand drops intact");
        assert!(g.mulch_at((11, 10)) == 0);
    }

    #[test]
    fn severing_cuts_limbs_off_whole() {
        let mut g = bare_arena(19, (10, 10));
        let i = human_foe(&mut g, (11, 10));
        let id = g.actors[i].id;
        let w = hold_rolled(&mut g, 0, &items::SHORT_SWORD, Roll { floor: 100, ..roll(&[Affix::Severing], &[]) });
        let gear = g.player().body.grip_with(w).unwrap().gear.clone();
        let arm = find(&g.actors[i].body, &crate::body::HUMAN_ARM);
        let head = crate::test_util::heads(&g.actors[i].body)[0];
        g.item_hits.current = Some((0, id, gear));
        g.actors[i].body.part_mut(arm).unwrap().hp = 0;
        assert_eq!(g.item_destroys_or_severs(0, i, head), Cut::Destroy, "not a limb");
        assert_eq!(g.item_destroys_or_severs(0, i, arm), Cut::Sever, "P 34: sure");
        assert_eq!(g.actors[i].body.part(arm).unwrap().hp, 1);
        g.item_hits.current = None;
    }

    #[test]
    fn thrown_items_are_found_in_flight() {
        let (mut g, _) = arena_with(20, Some(Species::Hound), (13, 10));
        let jav = Gear::rolled(g.ids().next(), &items::JAVELIN, roll(&[Affix::Serrated], &[]));
        g.gear.push(jav.clone());
        let opt = g.shot_options().into_iter().find(|o| o.label.contains("javelin")).unwrap();
        assert!(g.striking_item(g.player(), &opt.attack).is_none());
        g.item_hits.thrown = Some(jav);
        assert!(g.striking_item(g.player(), &opt.attack).is_some_and(|x| x.has(Affix::Serrated)));
    }
}
