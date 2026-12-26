//! Creature batch 3, the shared rules (one part each, so the player can
//! take any of them by grafting the part):
//!
//! - Sticky hide (`ExtraEffect::StickyHide(pct)`, the kelpie): a natural
//!   melee hit that lands on the body sticks the attacker to it, like a
//!   grab in reverse: the attacker is held (no stepping away) by the hide
//!   part until it pulls free, `pct`% each of its turns. A held weapon
//!   doesn't stick (only a limb touches the hide).
//! - Snatch (`ExtraEffect::Snatch(size)`, the roc): a landed melee hit of
//!   the part (or of an extra growing on it) lifts a target of that size
//!   class or smaller, carries it up to `SNATCH_TILES` tiles in a
//!   straight line to a free tile and drops it there for
//!   `SNATCH_FALL_DAMAGE` on one part (armour no help).
//! - Telekinesis (`ExtraEffect::Telekinesis(reach)`, the poltergeist): a
//!   ranged attack that flings the most damaging loose part or gear lying
//!   within `reach` tiles of the user (and in its line of sight) at a
//!   target within `reach`, for that item's thrown damage (`part_throw` /
//!   `GearDef::thrown_damage`); the item lands where it hits, like any
//!   thrown thing (`Game::loose`). Creatures use it like a natural shot;
//!   the player gets it in the shot menu (`Shot::Natural` of the part).
//!   A creature whose only attack it is (the poltergeist) keeps its
//!   distance while nothing lies in reach, and its steps then cost
//!   `POLTERGEIST_MOVE_PENALTY` more, so it can be caught.
//! - Rise again (`ExtraEffect::RiseAgain(n)`, the revenant): up to `n`
//!   times, a creature that dies leaves its corpse where it fell and gets
//!   up `RISE_TURNS` turns later at half health, unless the killing
//!   blow carried an element its body is weak to (damage multiplier above
//!   1, `Affinity::damage_multiplier`). The corpse is a marker: nothing
//!   drops, rots or scores (its held and worn gear falls, as the corpse
//!   can't hold it); it rises in a fresh copy of its type's body (the
//!   `Actor::proto` kept at spawn, else its species' body), like the
//!   phoenix's ash heart (a guardian keeps its seal, so the stairs stay shut
//!   while it lies there). Only the last, final death drops parts and
//!   scores. A player who would die instead lies helpless (stunned) for
//!   `RISE_TURNS` turns with every part back to at least half.
//! - Element-fed (`ExtraEffect::ElementFed`): a hit of element `e` heals
//!   the part it lands on by its damage instead, while the body's net
//!   affinity for `e` is above 0.
//! - Hollow (`ExtraEffect::Hollow`): the hollow part keeps the body alive
//!   without a head (`Part::keeps_alive`, `Body::prune`) and sees for it
//!   (`HOLLOW_VISION`); a hollow body can't be head-shot and is never
//!   Blinded, Frightened or put to Sleep (timed or by an aura).
//! - Random-element species (`mutate::RANDOM_ELEMENT_NAMES`: golem,
//!   elemental, jotun): each one picks its element when it spawns, for
//!   free, and is named for it ("stone golem", "fire elemental").
//!
//! Hooks (one line each in the shared code):
//! - `Game::strike_with`: `snatch_after_hit` (snatch, sticky hide).
//! - `Game::resolve_strike`, `burn_for_a_turn`, `spread_poison`: `rl3.blow`
//!   (the element of the blow that may kill).
//! - `Game::cut_inner`: `player_rises_again`, `plan_rise`, `fall_to_rise_again`.
//! - `Game::player_act`'s turn loop: `tick_risers`.
//! - `Game::elem_hit_damage`: `feed_on_element`.
//! - `inflict_on_part`: `hollow_shrugs`; `aura_power`: `hollow_never_takes`.
//! - `aim_refusal`, `may_aim_at`, `t3ai_pick_target`: `aim_allowed_at`.
//! - `fire_natural`: `fire_telekinesis`; `enemy_try_ranged`: `enemy_telekinesis`;
//!   `shot_options`: `telekinesis_shot_options`.
//! - `fight`: `poltergeist_fight`; `enemy_act`: `end_of_enemy_act`.
//! - `tick_grips`, `grab_refuses_player`, `grab_lines`: `grip_break_chance`.
//! - `add_enemy`: `element_on_spawn`; `spawn_kind`:
//!   `mutate::random_element_kind`.

use super::grab::Grip;
use super::status_fx::capitalised;
use super::*;
use crate::status::{Status, StatusKind};

/// Turns a dead riser lies before it gets up (snapshot: 5).
pub const RISE_TURNS: i32 = 5;
/// Tiles a snatch carries its target at most (snapshot: 3).
pub const SNATCH_TILES: i32 = 3;
/// Damage the drop deals to one part of a snatched target (armour no
/// help). GUESS.
pub const SNATCH_FALL_DAMAGE: (i32, i32) = (2, 4);
/// Extra energy each step costs a creature whose only attack is
/// telekinesis while nothing lies within its reach (half a turn: it
/// moves at two thirds of its speed). GUESS.
pub const POLTERGEIST_MOVE_PENALTY: i32 = TURN / 2;
/// A poltergeist with nothing to fling backs off from a foe nearer than
/// this many tiles. GUESS.
pub const POLTERGEIST_KEEP_DISTANCE: i32 = 3;
/// The verb of a telekinetic throw.
const FLING_VERB: &str = "fling";

/// Per-actor state for the batch 3 rules, kept on `Actor::rl3`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RiseState {
    /// Times it has risen again.
    pub risen: u32,
}

/// A creature that died with a rise again left: it lies where it fell
/// (its corpse is drawn there) and gets up when `turns` reaches 0.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Riser {
    /// The creature, already in the body it will rise in.
    pub actor: Actor,
    pub pos: (i32, i32),
    /// Player turns left before it gets up.
    pub turns: i32,
    /// It fell this turn: the count starts with the next one.
    pub fresh: bool,
}

/// Floor state for the batch 3 rules, kept on `Game::rl3`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RiseWorld {
    /// Corpses that will rise again, on this floor.
    pub risers: Vec<Riser>,
    /// The element of the blow being dealt right now (a strike, a burn, a
    /// poison), for rise again: set just before the damage, cleared
    /// after.
    pub blow: Option<Element>,
}

/// What rise again does when a creature dies (`Game::plan_rise`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlannedRise {
    /// It gets up again later, still carrying this many guardian seals.
    Rises { seals: usize },
    /// The killing blow's element is one the body is weak to: it stays
    /// down.
    Banned(Element),
}

// ---- What a body has ----

/// The first living part with a sticky hide, and its percent chance a
/// turn to pull free.
pub fn sticky_hide(body: &Body) -> Option<(PartId, i32)> {
    body.parts.iter().filter(|p| p.hp > 0).find_map(|p| {
        p.extras().find_map(|e| match e {
            ExtraEffect::StickyHide(pct) => Some((p.id, pct)),
            _ => None,
        })
    })
}

/// The largest size class the attacking part `source` snatches: its own
/// `Snatch`, or one on an extra growing on it.
pub fn snatch_size(body: &Body, source: PartId) -> Option<i32> {
    let of = |p: &Part| {
        p.extras().find_map(|e| match e {
            ExtraEffect::Snatch(s) => Some(s),
            _ => None,
        })
    };
    let part = body.part(source)?;
    of(part).or_else(|| {
        body.children(source)
            .into_iter()
            .filter_map(|c| body.part(c))
            .filter(|c| c.category() == Category::Extra)
            .find_map(of)
    })
}

/// The living part with the longest telekinesis, and its reach.
pub fn longest_telekinesis(body: &Body) -> Option<(PartId, i32)> {
    body.parts
        .iter()
        .filter(|p| p.hp > 0 && p.works())
        .filter_map(|p| {
            p.extras().find_map(|e| match e {
                ExtraEffect::Telekinesis(r) => Some((p.id, r)),
                _ => None,
            })
        })
        .max_by_key(|&(_, r)| r)
}

/// The telekinesis reach of part `part`, if it has one.
pub fn telekinesis_reach(body: &Body, part: PartId) -> Option<i32> {
    body.part(part)?.extras().find_map(|e| match e {
        ExtraEffect::Telekinesis(r) => Some(r),
        _ => None,
    })
}

/// Whether telekinesis is the body's only attack: no melee attack and no
/// other shot (the poltergeist).
pub fn only_telekinesis(body: &Body) -> bool {
    longest_telekinesis(body).is_some() && body.attacks().is_empty() && body.ranged_attacks().is_empty()
}

/// How many times the body rises again: its best `RiseAgain` (0 if none).
pub fn rise_count(body: &Body) -> i32 {
    body.parts
        .iter()
        .flat_map(|p| p.extras())
        .map(|e| if let ExtraEffect::RiseAgain(n) = e { n } else { 0 })
        .max()
        .unwrap_or(0)
}

/// Whether a killing blow of element `blow` keeps this body from rising:
/// the body is weak to it (damage multiplier above 1).
pub fn rise_prevented_by(body: &Body, blow: Option<Element>) -> Option<Element> {
    blow.filter(|e| body.net_affinity().damage_multiplier(*e) > 1.0)
}

/// Whether a living part of the body is element-fed.
pub fn is_element_fed(body: &Body) -> bool {
    body.parts.iter().any(|p| p.hp > 0 && p.has_extra(ExtraEffect::ElementFed))
}

/// Whether element-fed turns a hit of `e` on this body into healing: it
/// is element-fed and its net affinity for `e` is above 0.
pub fn feeds_on(body: &Body, e: Element) -> bool {
    is_element_fed(body) && body.net_affinity().get(e) > 0.0
}

/// The statuses a hollow body never takes.
pub fn hollow_never_takes(body: &Body, kind: StatusKind) -> bool {
    matches!(kind, StatusKind::Blinded | StatusKind::Frightened | StatusKind::Sleep) && body.is_hollow()
}

/// Whether part `part` of `body` may be aimed at: never a head of a
/// hollow body.
pub fn aim_allowed_at(body: &Body, part: PartId) -> bool {
    !body.is_hollow() || body.part(part).is_none_or(|p| p.category() != Category::Head)
}

/// Something loose that telekinesis can fling: an index into
/// `Game::floor` (a part) or `Game::floor_gear`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlungItem {
    Part(usize),
    Gear(usize),
}

impl Game {
    // ---- Sticky hide and snatch (on a landed hit) ----

    /// Hook after a landed hit in `strike_with`: a snatching part carries
    /// its target off; then, if the two still stand side by side, a
    /// sticky hide on the target holds the attacker. Melee only, never
    /// with a held weapon.
    pub(super) fn snatch_after_hit(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        if atk.range.is_some() || atk.weapon.is_some() || self.state != RunState::Playing {
            return;
        }
        let on_map = |g: &Game, id: u32| g.index_of(id).filter(|i| !g.actors[*i].swallowed());
        let (Some(a), Some(d)) = (on_map(self, att_id), on_map(self, def_id)) else { return };
        if a == d || distance(self.actors[a].pos, self.actors[d].pos) > 1 {
            return;
        }
        if let Some(max) = snatch_size(&self.actors[a].body, atk.source) {
            if self.actors[d].body.size_class() <= max {
                self.snatch_and_carry(a, d, atk);
            }
        }
        let (Some(a), Some(d)) = (on_map(self, att_id), on_map(self, def_id)) else { return };
        if self.state != RunState::Playing || distance(self.actors[a].pos, self.actors[d].pos) > 1 {
            return;
        }
        let Some((hide, _)) = sticky_hide(&self.actors[d].body) else { return };
        if self.actors[a].rules.grab.held.iter().any(|g| g.by == def_id && g.part == hide) {
            return;
        }
        let part_name = self.actors[d].body.part(hide).map_or("hide", |p| p.name());
        let grip = Grip { by: def_id, part: hide, damage: 0, who: self.actors[d].name(), part_name, by_player: d == 0 };
        let limb = capitalised(&self.cause(a, atk.source_name));
        self.message(format!("{limb} sticks to {}!", grip.holder_text()));
        self.actors[a].rules.grab.held.push(grip);
    }

    /// The snatching part of the actor at `a` lifts the one at `d`,
    /// carries it as far as it can (up to `SNATCH_TILES`) in a random
    /// one of the straight lines that go furthest, and drops it there for
    /// `SNATCH_FALL_DAMAGE` on a random part (weighted by size).
    fn snatch_and_carry(&mut self, a: usize, d: usize, atk: &Attack) {
        let start = self.actors[d].pos;
        let reach = |g: &Game, (dx, dy): (i32, i32)| {
            let mut n = 0;
            for k in 1..=SNATCH_TILES {
                let p = (start.0 + dx * k, start.1 + dy * k);
                if !g.can_stand(d, p) || g.occupied(p) || !g.may_enter(d, p) {
                    break;
                }
                n = k;
            }
            n
        };
        let lines: Vec<((i32, i32), i32)> = DIRECTIONS.iter().map(|&dir| (dir, reach(self, dir))).collect();
        let best = lines.iter().map(|l| l.1).max().unwrap_or(0);
        let who = capitalised(&self.cause(a, atk.source_name));
        let them = self.object(d);
        let pronoun = if d == 0 { "you" } else { "it" };
        let killer = self.actors[a].name();
        if best > 0 {
            let far: Vec<(i32, i32)> = lines.iter().filter(|l| l.1 == best).map(|l| l.0).collect();
            let (dx, dy) = self.pick(&far);
            self.actors[d].pos = (start.0 + dx * best, start.1 + dy * best);
            let tiles = if best == 1 { "1 tile".to_string() } else { format!("{best} tiles") };
            self.message(format!("{who} snatches {them} up, carries {pronoun} {tiles} and drops {pronoun}!"));
            // Grips the carried one held, or was held by, no longer reach.
            self.refresh_grips();
            if d == 0 {
                self.update_fov();
            }
        } else {
            self.message(format!("{who} snatches {them} up but has nowhere to carry {pronoun}, and drops {pronoun}!"));
        }
        let body = &self.actors[d].body;
        let total: i32 = body.parts.iter().map(|p| p.def.size.max(1)).sum();
        if total <= 0 {
            return;
        }
        let mut roll = self.rng.range(1, total);
        let Some(target) = body.parts.iter().find(|p| {
            roll -= p.def.size.max(1);
            roll <= 0
        }) else {
            return;
        };
        let target = target.id;
        let dmg = self.rng.range(SNATCH_FALL_DAMAGE.0, SNATCH_FALL_DAMAGE.1);
        let quiet = self.unseen(d);
        self.wear_down(d, target, dmg, killer, "The fall jars", quiet);
    }

    /// A grip's chance a turn to be broken, and whether it is a sticky
    /// hide's (`StickyHide` on the holding part, holding for no damage).
    pub(super) fn grip_break_chance(&self, g: &Grip) -> (i32, bool) {
        let pct = (g.damage == 0)
            .then(|| self.index_of(g.by))
            .flatten()
            .and_then(|h| self.actors[h].body.part(g.part))
            .and_then(|p| {
                p.extras().find_map(|e| match e {
                    ExtraEffect::StickyHide(pct) => Some(pct),
                    _ => None,
                })
            });
        match pct {
            Some(pct) => (pct, true),
            None => (super::grab::GRAB_BREAK_CHANCE, false),
        }
    }

    // ---- Element-fed and hollow ----

    /// Hook in `elem_hit_damage`: Some(heal) when an element-fed body
    /// heals from a hit of `e` dealing `dmg` instead of being hurt.
    pub(super) fn feed_on_element(&self, def: usize, e: Element, dmg: i32) -> Option<i32> {
        feeds_on(&self.actors[def].body, e).then_some(dmg.max(0))
    }

    /// Hook at the top of `inflict_on_part`: a hollow body shrugs off
    /// blinding, fright and sleep. True if it did (logged in sight).
    pub(super) fn hollow_shrugs(&mut self, victim: usize, kind: StatusKind) -> bool {
        if !hollow_never_takes(&self.actors[victim].body, kind) {
            return false;
        }
        let what = match kind {
            StatusKind::Blinded => "has no eyes to blind",
            StatusKind::Sleep => "never sleeps",
            _ => "knows no fear",
        };
        let a = &self.actors[victim];
        let line = if a.is_player() {
            format!("Your hollow body {what}.")
        } else {
            format!("The {} is hollow: it {what}.", a.name())
        };
        if !self.unseen(victim) {
            self.message(line);
        }
        true
    }

    // ---- Telekinesis ----

    /// The most damaging loose thing (a part on `Game::floor` or gear on
    /// `Game::floor_gear`, not a potion) within `reach` tiles of `from`
    /// with a clear line to it, for the actor at `idx` (nearest wins a
    /// tie, then the first listed).
    pub fn telekinesis_item(&self, idx: usize, from: (i32, i32), reach: i32) -> Option<FlungItem> {
        let near = |p: (i32, i32)| distance(from, p) <= reach && self.map.line_of_sight(from, p);
        let parts =
            self.floor.iter().enumerate().filter(|(_, (p, _))| near(*p)).map(|(i, (p, _))| (FlungItem::Part(i), *p));
        let gear = self
            .floor_gear
            .iter()
            .enumerate()
            .filter(|(_, (p, g))| near(*p) && (self.actors[idx].is_player() || !g.is_junk()))
            .map(|(i, (p, _))| (FlungItem::Gear(i), *p));
        let mut best: Option<(f32, i32, FlungItem)> = None;
        for (item, pos) in parts.chain(gear) {
            let atk = self.telekinesis_attack(idx, None, reach, item);
            let key = (atk.average_damage(), distance(from, pos));
            if best.is_none_or(|(v, d, _)| key.0 > v || (key.0 == v && key.1 < d)) {
                best = Some((key.0, key.1, item));
            }
        }
        best.map(|b| b.2)
    }

    /// The attack of flinging `item` with part `part` (reach `reach`) of
    /// the actor at `idx`: the item's thrown damage, size and kind, the
    /// body's accuracy from that part (and a weapon's own bonus), range 1
    /// to `reach` with the item's throw falloff. With no part (only to
    /// weigh items) the accuracy is 0.
    pub fn telekinesis_attack(&self, idx: usize, part: Option<PartId>, reach: i32, item: FlungItem) -> Attack {
        let who = &self.actors[idx];
        let acc = part.map_or(0, |id| who.body.accuracy_from(id).round() as i32);
        let (name, damage, kind, size, falloff, element, bonus) = match item {
            FlungItem::Part(i) => {
                let p = &self.floor[i].1;
                let (damage, kind) = match &p.def.attack {
                    Some(a) => (a.damage, a.damage_type()),
                    None => {
                        let d = ((p.def.size + 1) / 2).max(1);
                        ((d, d), DamageType::Blunt)
                    }
                };
                (
                    p.name(),
                    damage,
                    kind,
                    p.def.size,
                    items::default_throw_range(p.def.size).falloff,
                    p.def.attack_element(),
                    0,
                )
            }
            FlungItem::Gear(i) => {
                let g = &self.floor_gear[i].1;
                let (damage, kind) = g.def.thrown_damage();
                let size = g.def.melee.map_or(g.def.size, |m| m.size);
                (
                    g.base_name(),
                    damage,
                    kind,
                    size,
                    g.throw_range().falloff,
                    None,
                    g.def.melee.map_or(0, |m| m.accuracy),
                )
            }
        };
        Attack {
            source: part.unwrap_or(who.body.parts.first().map_or(PartId::MAX, |p| p.id)),
            source_name: name,
            verb: FLING_VERB,
            damage,
            size,
            accuracy: acc + bonus,
            damage_type: kind,
            element,
            weapon: None,
            helpers: Vec::new(),
            range: Some(RangeDef { min: 1, max: reach, falloff }),
        }
    }

    /// The player's telekinesis shots for the shot menu: one per
    /// telekinesis part with something in reach, as `Shot::Natural` of
    /// the part ("fling knife (telekinesis)").
    pub(super) fn telekinesis_shot_options(&self) -> Vec<ShotOption> {
        let me = self.player();
        let mut out = Vec::new();
        for p in &me.body.parts {
            if p.hp <= 0 {
                continue;
            }
            let Some(reach) = telekinesis_reach(&me.body, p.id) else { continue };
            let Some(item) = self.telekinesis_item(0, me.pos, reach) else { continue };
            let attack = self.telekinesis_attack(0, Some(p.id), reach, item);
            out.push(ShotOption {
                shot: Shot::Natural(p.id),
                label: format!("fling {} (telekinesis)", attack.source_name),
                attack,
            });
        }
        out
    }

    /// Hook at the top of `fire_natural`: if `part` has telekinesis, fling
    /// the best thing in its reach at the actor at `def` (in range and
    /// sight: the caller checks). None for any other part.
    pub(crate) fn fire_telekinesis(&mut self, att: usize, def: usize, part: PartId) -> Option<Result<(), String>> {
        let reach = telekinesis_reach(&self.actors[att].body, part)?;
        let from = self.actors[att].pos;
        let Some(item) = self.telekinesis_item(att, from, reach) else {
            return Some(Err("Nothing lies within reach to fling.".to_string()));
        };
        let attack = self.telekinesis_attack(att, Some(part), reach, item);
        let d = distance(from, self.actors[def].pos);
        if d > reach {
            return Some(Err(format!("Out of range (max {reach}).")));
        }
        let falloff = attack.range.map_or(0.0, |r| r.falloff);
        let chance = ranged_chance(self.chance(&self.actors[att], &attack, &self.actors[def], None), falloff, d);
        let projectile = match item {
            FlungItem::Part(i) => Projectile::Part(self.floor.remove(i).1),
            FlungItem::Gear(i) => {
                if self.floor_gear[i].1.count > 1 {
                    let new_id = self.ids.next();
                    let stack = &mut self.floor_gear[i].1;
                    stack.count -= 1;
                    let mut one = stack.clone();
                    one.count = 1;
                    one.id = new_id;
                    Projectile::Gear(one)
                } else {
                    Projectile::Gear(self.floor_gear.remove(i).1)
                }
            }
        };
        self.mark_fought(att);
        let subject = self.subject(att);
        let verb = if att == 0 { FLING_VERB.to_string() } else { third_person(FLING_VERB) };
        let object = self.object(def);
        self.message(format!("{subject} {verb} the {} at {object} with telekinesis!", attack.source_name));
        self.loose(att, def, &attack, chance, Some(projectile));
        Some(Ok(()))
    }

    /// Hook at the top of `enemy_try_ranged`: a creature with telekinesis
    /// flings something at `t` when `t` is in its reach and in sight,
    /// something lies within reach, and biting wouldn't do better. True if
    /// it did (the turn is used).
    pub(super) fn enemy_telekinesis(&mut self, idx: usize, t: usize) -> bool {
        let me = &self.actors[idx];
        let Some((part, reach)) = longest_telekinesis(&me.body) else { return false };
        let d = distance(me.pos, self.actors[t].pos);
        if d > reach || d > self.actor_vision(me) || !self.map.line_of_sight(me.pos, self.actors[t].pos) {
            return false;
        }
        let Some(item) = self.telekinesis_item(idx, me.pos, reach) else { return false };
        let atk = self.telekinesis_attack(idx, Some(part), reach, item);
        if self.melee_beats_shot(idx, t, &atk, None) {
            return false;
        }
        self.fire_telekinesis(idx, t, part).is_some_and(|r| r.is_ok())
    }

    /// Hook in `fight`, before kiting: a creature whose only attack is
    /// telekinesis flings when it can; with something in reach but its
    /// target out of it, it closes in; with nothing to fling it keeps at
    /// least `POLTERGEIST_KEEP_DISTANCE` from its target, drifting toward the
    /// nearest loose thing it can see. True if it took the turn.
    pub(super) fn poltergeist_fight(&mut self, idx: usize, t: usize) -> bool {
        if !only_telekinesis(&self.actors[idx].body) {
            return false;
        }
        let Some((_, reach)) = longest_telekinesis(&self.actors[idx].body) else { return false };
        let (me, target) = (self.actors[idx].pos, self.actors[t].pos);
        if self.telekinesis_item(idx, me, reach).is_some() {
            if self.enemy_telekinesis(idx, t) {
                return true;
            }
            self.step_toward(idx, target);
            return true;
        }
        let d = distance(me, target);
        if d < POLTERGEIST_KEEP_DISTANCE {
            if let Some(step) = self.step_away(idx, &[target]) {
                self.actors[idx].pos = step;
            }
            return true;
        }
        // The nearest loose thing it can see, as long as going for it
        // doesn't bring it within reach of its target's fists.
        let vision = self.actor_vision(&self.actors[idx]);
        let spot = self
            .floor
            .iter()
            .map(|(p, _)| *p)
            .chain(self.floor_gear.iter().filter(|(_, g)| !g.is_junk()).map(|(p, _)| *p))
            .filter(|p| self.sees_within(idx, vision, *p))
            .min_by_key(|p| (distance(me, *p), p.1, p.0));
        let next = spot.and_then(|s| self.next_step(idx, s));
        if let Some(next) =
            next.filter(|n| self.may_enter(idx, *n) && distance(*n, target) >= POLTERGEIST_KEEP_DISTANCE)
        {
            self.actors[idx].pos = next;
        }
        true
    }

    /// Hook at the end of `enemy_act`: a creature whose only attack is
    /// telekinesis and that had nothing in reach pays
    /// `POLTERGEIST_MOVE_PENALTY` for a step it took.
    pub(super) fn end_of_enemy_act(&mut self, id: u32, start: (i32, i32)) {
        let Some(i) = self.index_of(id) else { return };
        if self.actors[i].pos == start || !only_telekinesis(&self.actors[i].body) {
            return;
        }
        let Some((_, reach)) = longest_telekinesis(&self.actors[i].body) else { return };
        if self.telekinesis_item(i, start, reach).is_none() {
            self.actors[i].mind.extra_cost += POLTERGEIST_MOVE_PENALTY;
        }
    }

    // ---- Rise again ----

    /// Asked before a cut on a creature: what rise again would do if this
    /// cut kills it. None when it can't rise (the player, no rule or none
    /// left, no species, or an ash heart that rises first).
    pub(super) fn plan_rise(&self, idx: usize, heart: Option<PartId>) -> Option<PlannedRise> {
        let a = &self.actors[idx];
        if a.is_player() || a.species.is_none() || (heart.is_some() && !a.rules.d3.risen) {
            return None;
        }
        if a.rules.rl3.risen as i32 >= rise_count(&a.body) {
            return None;
        }
        Some(match rise_prevented_by(&a.body, self.rules.rl3.blow) {
            Some(e) => PlannedRise::Banned(e),
            None => PlannedRise::Rises { seals: a.body.parts.iter().filter(|p| p.is_seal()).count() },
        })
    }

    /// Hook in `cut_inner` once the creature at `idx` is dead: with a
    /// rise left (`plan`), its corpse stays where it fell and it gets up
    /// in `RISE_TURNS` turns; its gear falls. True if so (the death
    /// drops, rots and scores nothing). A banned rise is logged and the
    /// death goes on as usual.
    pub(super) fn fall_to_rise_again(&mut self, idx: usize, plan: Option<PlannedRise>) -> bool {
        let name = self.actors[idx].name();
        let seals = match plan {
            None => return false,
            Some(PlannedRise::Banned(e)) => {
                self.message(format!("The {} keeps the {name} from rising again.", e.name()));
                return false;
            }
            Some(PlannedRise::Rises { seals }) => seals,
        };
        let Some(species) = self.actors[idx].species else { return false };
        let pos = self.actors[idx].pos;
        let mut a = self.actors.remove(idx);
        let gear = a.body.strip_gear();
        if !gear.is_empty() {
            let names: Vec<String> = gear.iter().map(|g| g.label()).collect();
            self.message(format!("The {name} drops {}.", names.join(", ")));
            for g in gear {
                self.floor_gear.push((pos, g));
            }
        }
        let mut body = match a.proto.clone() {
            Some(proto) => proto.reissued(&mut self.ids),
            None => species.body(&mut self.ids),
        };
        self.fortify_if_boss(a.id, &mut body);
        body.halve_hp();
        // A guardian keeps its seal while it lies dead and rises with it
        // (`Game::seals` counts the risers' seals too).
        for _ in 0..seals {
            self.add_seal(&mut body);
        }
        a.body = body;
        a.rules.rl3.risen += 1;
        a.status = StatusSet::default();
        a.reactive = Reactive::default();
        a.motion = Motion::default();
        a.rules.grab = GrabState::default();
        a.energy = 0;
        self.message(format!("The {name} falls... but it will rise again."));
        self.rules.rl3.risers.push(Riser { actor: a, pos, turns: RISE_TURNS, fresh: true });
        true
    }

    /// Hook in the player's turn loop: each corpse waiting to rise counts
    /// down (from the turn after it fell), and at 0 gets up where it fell (or the nearest free tile
    /// within 2; with none it waits another turn).
    pub(super) fn tick_risers(&mut self) {
        if self.rules.rl3.risers.is_empty() || self.state != RunState::Playing {
            return;
        }
        for r in self.rules.rl3.risers.iter_mut() {
            if !std::mem::take(&mut r.fresh) {
                r.turns -= 1;
            }
        }
        let mut i = 0;
        while i < self.rules.rl3.risers.len() {
            if self.rules.rl3.risers[i].turns > 0 {
                i += 1;
                continue;
            }
            let at = self.rules.rl3.risers[i].pos;
            let free = |g: &Game, p: (i32, i32)| g.map.is_walkable(p.0, p.1) && !g.occupied(p);
            let spot = (0..=2).find_map(|r| {
                (-r..=r)
                    .flat_map(|dy| (-r..=r).map(move |dx| (at.0 + dx, at.1 + dy)))
                    .filter(|p| distance(*p, at) == r)
                    .find(|p| free(self, *p))
            });
            let Some(spot) = spot else {
                i += 1;
                continue;
            };
            let mut r = self.rules.rl3.risers.remove(i);
            r.actor.pos = spot;
            let name = r.actor.name();
            self.actors.push(r.actor);
            if self.player_sees(spot) {
                self.message(format!("The {name} rises again!"));
            }
        }
    }

    /// Hook in `cut_inner`, before the cut: the player is about to lose
    /// `part` (cut `how`) and with it the last part that keeps them alive.
    /// With a rise again left and a killing blow they are not weak to,
    /// the cut doesn't happen: every part (the doomed one too) heals to at
    /// least half its HP and they lie helpless (stunned) for
    /// `RISE_TURNS` turns. True if so.
    pub(super) fn player_rises_again(&mut self, idx: usize, part: PartId, how: Cut) -> bool {
        let a = &self.actors[idx];
        if !a.is_player() || a.rules.rl3.risen as i32 >= rise_count(&a.body) {
            return false;
        }
        if !cutting::would_kill(&a.body, part, how) {
            return false;
        }
        if let Some(e) = rise_prevented_by(&a.body, self.rules.rl3.blow) {
            self.message(format!("The {} keeps you from rising again.", e.name()));
            return false;
        }
        let a = &mut self.actors[idx];
        for p in a.body.parts.iter_mut() {
            p.hp = p.hp.max((p.max_hp() + 1) / 2);
        }
        a.rules.rl3.risen += 1;
        a.status.add(Status {
            kind: StatusKind::Stun,
            power: 1,
            turns: RISE_TURNS,
            source: "rise again",
            part: None,
            fresh: false,
            uses: 0,
        });
        self.message(format!("You fall... and rise again, at half health, after {RISE_TURNS} turns lying still."));
        true
    }

    // ---- Random-element species ----

    /// Hook in `add_enemy`: a golem, elemental or jotun
    /// (`mutate::picks_random_element`) picks its element and takes its
    /// name ("stone golem"). Any other body comes back as it was, with no
    /// roll made.
    pub(super) fn element_on_spawn(&mut self, species: Species, body: Body) -> (Body, Option<&'static str>) {
        match crate::mutate::random_element_kind(species, &body, &crate::mutate::History::default(), &mut self.rng) {
            Some((b, name, _)) => (b, Some(name)),
            None => (body, None),
        }
    }
}
