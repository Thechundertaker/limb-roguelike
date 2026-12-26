//! Creature batch 2 (handoff/creature-batch2-handoff.md): Grab, Swallow,
//! Sweep and Bone-crusher, the rules that touch the strike path.
//!
//! Hooks (one line each in the shared code):
//! - `Game::strike_with`: `grab_after_hit` (a hit grabs or swallows).
//! - `Game::resolve_strike`: `armour_pierced` (bone-crusher takes armour off),
//!   `target_inside_worm` (from inside a worm only its segment is hit).
//! - `bump_strike` and `Game::attack`: `natural_sweep` (the rest of the
//!   adjacent tiles).
//! - `Game::cut`: `refresh_grips` (a cut grabbing part or segment lets go).
//! - `end_turn_effects`: `tick_grips` (grab and swallow damage, break-free
//!   rolls, keeping a swallowed actor on its worm's tile).
//! - `player_action_cost`: `grab_refuses_player` (held: no steps; inside a
//!   worm: every attack goes at its segment).
//! - `enemy_act`: `act_while_held` (a held or swallowed creature
//!   fights where it is).
//! - `actor_at`, `visible_enemies`, `blockers`, `plan`, the map and the
//!   attack menu skip a swallowed actor (`Actor::swallowed`).
//!
//! Body-side helpers are in src/creatures/shared/rules_b2.rs.

use super::status_fx::{capitalised, owned_text};
use super::*;
use crate::creatures::rules_b2::{bone_crush_of, grab_damage_of, is_head_attack, swallow_segments, sweeps_all_around};

/// Percent chance a turn for a held actor to break each grip. GUESS.
pub const GRAB_BREAK_CHANCE: i32 = 40;

/// One grip on an actor: a grabbing part, or a worm's segment holding it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Grip {
    /// The actor holding it.
    pub by: u32,
    /// The holding part (the claw, the tentacle, the swallowing segment).
    pub part: PartId,
    /// Damage a turn on the held actor.
    pub damage: i32,
    /// Names kept for the log after the holder or part is gone.
    #[serde(with = "crate::save::by_name")]
    pub who: crate::names::Name,
    #[serde(with = "crate::save::by_name")]
    pub part_name: crate::names::Name,
    /// Whether the holder is the player (for "your claw").
    pub by_player: bool,
}

impl Grip {
    /// "the giant coconut crab's claw" / "your crab claw".
    pub fn holder_text(&self) -> String {
        owned_text(self.by_player, self.who, self.part_name)
    }

    /// "the sandworm" / "you".
    fn who_text(&self) -> String {
        if self.by_player {
            "you".to_string()
        } else {
            format!("the {}", self.who)
        }
    }
}

/// Per-actor grab state, kept on `Actor::grab`: who holds it.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GrabState {
    /// Grips on it (several claws or tentacles can hold one target).
    pub held: Vec<Grip>,
    /// The worm segment it is inside, if swallowed.
    pub swallowed: Option<Grip>,
}

impl Actor {
    /// Swallowed: it shares its worm's tile but is not on the map (not
    /// drawn, hovered, targeted or bumped).
    pub fn swallowed(&self) -> bool {
        self.rules.grab.swallowed.is_some()
    }
}

/// "segment" from "sandworm segment" when the owner is a sandworm.
fn short_segment_name(who: &str, part: &'static str) -> &'static str {
    part.strip_prefix(who).map_or(part, str::trim_start)
}

impl Game {
    /// Index of an actor that is on the map (not swallowed).
    fn index_on_map(&self, id: u32) -> Option<usize> {
        self.index_of(id).filter(|i| !self.actors[*i].swallowed())
    }

    // ---- On hit ----

    /// Hook after a landed hit: the attacking part grabs (`Grab`), or a
    /// head whose body has a `Swallow` segment swallows a small enough
    /// target. Melee only, never with a held weapon.
    pub(super) fn grab_after_hit(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        if atk.range.is_some() || atk.weapon.is_some() || self.state != RunState::Playing {
            return;
        }
        let (Some(a), Some(d)) = (self.index_on_map(att_id), self.index_on_map(def_id)) else { return };
        if a == d || distance(self.actors[a].pos, self.actors[d].pos) > 1 {
            return;
        }
        // Creature batch 3, undead: nothing holds an incorporeal body.
        if super::undead_rules::is_incorporeal(&self.actors[d].body) {
            return;
        }
        let body = &self.actors[a].body;
        let Some(part_name) = body.part(atk.source).map(|p| p.name()) else { return };
        let (who, by_player) = (self.actors[a].name(), self.actors[a].is_player());
        // Swallow first: a swallowed target is no longer there to hold.
        // Only a sharp head attack (a bite, no headbutt), prey at least a
        // size class smaller (and within the gullet's size), one at a time.
        let gullet = self.swallowing_part(a).filter(|g| self.ability_fires(att_id, g, AbilityKind::Swallow));
        if let Some(gullet) =
            gullet.filter(|_| is_head_attack(body, atk.source) && atk.damage_type == DamageType::Sharp)
        {
            let size = self.actors[d].body.size_class();
            let full = self.actors.iter().any(|x| x.rules.grab.swallowed.as_ref().is_some_and(|g| g.by == att_id));
            let seg = swallow_segments(body)
                .into_iter()
                .find(|(_, _, max)| !full && size < body.size_class() && (1..=*max).contains(&size));
            if let Some((seg, damage, _)) = seg {
                let seg_name = body.part(seg).map_or("", |p| p.name());
                self.keyed_part_spent(att_id, gullet, AbilityKind::Swallow);
                let verb = if by_player { "swallow" } else { "swallows" };
                let line = format!("{} {verb} {}!", self.subject(a), self.object(d));
                self.message(line);
                let worm = self.actors[a].pos;
                let v = &mut self.actors[d];
                v.rules.grab.held.clear();
                v.rules.grab.swallowed =
                    Some(Grip { by: att_id, part: seg, damage, who, part_name: seg_name, by_player });
                v.pos = worm;
                if d == 0 {
                    self.message(format!(
                        "SWALLOWED: attack the {who}'s {} to cut free.",
                        short_segment_name(who, seg_name)
                    ));
                }
                return;
            }
        }
        let Some(damage) = grab_damage_of(body, atk.source) else { return };
        let grabber = body.part(atk.source).map(|p| p.def);
        if grabber.is_none_or(|p| !self.ability_fires(att_id, p, AbilityKind::Grab)) {
            return;
        }
        if self.actors[d].rules.grab.held.iter().any(|g| g.by == att_id && g.part == atk.source) {
            return;
        }
        if let Some(p) = grabber {
            self.keyed_part_spent(att_id, p, AbilityKind::Grab);
        }
        let grip = Grip { by: att_id, part: atk.source, damage, who, part_name, by_player };
        let line = format!("{} grabs {}!", capitalised(&grip.holder_text()), self.object(d));
        self.message(line);
        self.actors[d].rules.grab.held.push(grip);
    }

    /// Armour a hit ignores (`BoneCrusher` on the attacking part), at most
    /// the `armour` there is. Logged when it matters.
    pub(super) fn armour_pierced(&mut self, att: usize, atk: &Attack, armour: i32) -> i32 {
        if atk.weapon.is_some() {
            return 0;
        }
        let n = bone_crush_of(&self.actors[att].body, atk.source).min(armour);
        if n > 0 {
            let line = format!("{} crushes through {n} armour.", capitalised(&self.cause(att, atk.source_name)));
            self.message(line);
        }
        n.max(0)
    }

    /// The part a hit from inside a worm must land on: its segment.
    pub(super) fn target_inside_worm(&self, att: usize, def: usize) -> Option<PartId> {
        let g = self.actors[att].rules.grab.swallowed.as_ref()?;
        (g.by == self.actors[def].id).then_some(g.part).filter(|p| self.actors[def].body.part(*p).is_some())
    }

    /// Hook after a melee strike in `bump_strike` and `Game::attack`: a
    /// sweeping part's attack also goes at every other adjacent actor,
    /// a creature's own kind too (GUESS), each rolling its own hit. The
    /// player and their allies spare each other (`sweep_spares`).
    pub(super) fn natural_sweep(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        if atk.range.is_some() || atk.weapon.is_some() || self.state != RunState::Playing {
            return;
        }
        let Some(a) = self.index_on_map(att_id) else { return };
        if !sweeps_all_around(&self.actors[a].body, atk.source) || !self.part_sweeps(att_id, a, atk.source) {
            return;
        }
        let me = self.actors[a].pos;
        let others: Vec<u32> = self
            .actors
            .iter()
            .filter(|x| {
                x.id != att_id
                    && x.id != def_id
                    && !x.swallowed()
                    && distance(x.pos, me) == 1
                    && !self.sweep_spares(a, x)
            })
            .map(|x| x.id)
            .collect();
        if others.is_empty() {
            return;
        }
        let line = format!("{} sweeps round!", capitalised(&self.cause(a, atk.source_name)));
        self.message(line);
        for id in others {
            if self.state != RunState::Playing {
                break;
            }
            let (Some(a), Some(t)) = (self.index_on_map(att_id), self.index_on_map(id)) else { continue };
            if self.actors[a].body.part(atk.source).is_none() {
                break;
            }
            if distance(self.actors[a].pos, self.actors[t].pos) != 1 {
                continue;
            }
            let chance = self.chance(&self.actors[a], atk, &self.actors[t], None);
            let before = self.melee_before(a, t);
            let dealt = self.strike(a, t, atk, None, chance);
            self.after_melee(before, atk, dealt);
        }
    }

    // ---- Keeping grips true ----

    /// Drop every grip that no longer holds (the holder dead or
    /// swallowed, the part cut off or destroyed, the two no longer
    /// adjacent) and let out whoever is inside a dead worm or a lost
    /// segment. Keeps a swallowed actor on its worm's tile.
    pub(super) fn refresh_grips(&mut self) {
        for i in 0..self.actors.len() {
            if let Some(g) = self.actors[i].rules.grab.swallowed.clone() {
                let worm = self.index_of(g.by).filter(|w| self.actors[*w].body.part(g.part).is_some());
                match worm {
                    Some(w) => self.actors[i].pos = self.actors[w].pos,
                    None => self.release_swallowed(i, &g),
                }
                continue;
            }
            if self.actors[i].rules.grab.held.is_empty() {
                continue;
            }
            let held = std::mem::take(&mut self.actors[i].rules.grab.held);
            let me = self.actors[i].pos;
            let (keep, gone): (Vec<Grip>, Vec<Grip>) = held.into_iter().partition(|g| {
                self.index_of(g.by).is_some_and(|h| {
                    let h = &self.actors[h];
                    !h.swallowed() && h.body.part(g.part).is_some_and(|p| p.works()) && distance(h.pos, me) <= 1
                })
            });
            self.actors[i].rules.grab.held = keep;
            if !self.unseen(i) {
                for g in gone {
                    let line = format!("{} no longer holds {}.", capitalised(&g.holder_text()), self.object(i));
                    self.message(line);
                }
            }
        }
    }

    /// Let a swallowed actor out onto the worm's tile if free, else the
    /// nearest free tile.
    pub(super) fn release_swallowed(&mut self, i: usize, g: &Grip) {
        self.actors[i].rules.grab.swallowed = None;
        let id = self.actors[i].id;
        let centre = self.index_of(g.by).map_or(self.actors[i].pos, |w| self.actors[w].pos);
        let free =
            |game: &Game, p: (i32, i32)| game.can_stand(i, p) && !game.actors.iter().any(|a| a.id != id && a.pos == p);
        let mut spot = free(self, centre).then_some(centre);
        for r in 1..=4 {
            if spot.is_some() {
                break;
            }
            spot = (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (centre.0 + dx, centre.1 + dy)))
                .filter(|p| distance(*p, centre) == r)
                .find(|p| free(self, *p));
        }
        if let Some(p) = spot {
            self.actors[i].pos = p;
        }
        let line = if i == 0 {
            format!("You are cut free of {}!", g.who_text())
        } else {
            format!("{} spills out of {}.", self.subject(i), g.who_text())
        };
        if !self.unseen(i) {
            self.message(line);
        }
        if i == 0 {
            self.update_fov();
        }
    }

    // ---- Each turn ----

    /// Hook at the end of each of an actor's turns: each grip and a worm's
    /// segment deal their damage to a random part (weighted by size), then
    /// it rolls to break each grip (`GRAB_BREAK_CHANCE`).
    pub(super) fn tick_grips(&mut self, id: u32) {
        self.refresh_grips();
        let Some(i) = self.index_of(id) else { return };
        let swallowed = self.actors[i].rules.grab.swallowed.clone();
        let grips: Vec<Grip> = self.actors[i].rules.grab.held.iter().chain(&swallowed).cloned().collect();
        for g in grips.iter().filter(|g| g.damage > 0) {
            if self.state != RunState::Playing {
                return;
            }
            let Some(i) = self.index_of(id) else { return };
            let body = &self.actors[i].body;
            // Like a bump, a grip passes the player's disabled limbs by.
            let total: i32 = body.parts.iter().filter(|p| !p.disabled).map(|p| p.def.size).sum();
            let mut roll = self.rng.range(1, total.max(1));
            let Some(target) = body.parts.iter().filter(|p| !p.disabled).find(|p| {
                roll -= p.def.size;
                roll <= 0
            }) else {
                continue;
            };
            let target = target.id;
            let how = if Some(g) == swallowed.as_ref() { "digests" } else { "crushes" };
            let what = format!("{} {how}", capitalised(&g.holder_text()));
            let quiet = self.unseen(i);
            let damage = g.damage.max(self.least_damage());
            self.wear_down(i, target, damage, g.who, &what, quiet);
        }
        if self.state != RunState::Playing {
            return;
        }
        let Some(i) = self.index_of(id) else { return };
        let held = std::mem::take(&mut self.actors[i].rules.grab.held);
        let mut keep = Vec::new();
        for g in held {
            // Creature batch 3: a sticky hide lets go at its own chance.
            let (chance, sticky) = self.grip_break_chance(&g);
            if self.rng.percent(chance) {
                let line = match (i == 0, sticky) {
                    (true, false) => "You break free.".to_string(),
                    (true, true) => format!("You pull free of {}.", g.holder_text()),
                    (false, false) => format!("The {} breaks free of {}.", self.actors[i].name(), g.holder_text()),
                    (false, true) => format!("The {} pulls free of {}.", self.actors[i].name(), g.holder_text()),
                };
                if !self.unseen(i) {
                    self.message(line);
                }
            } else {
                keep.push(g);
            }
        }
        self.actors[i].rules.grab.held = keep;
    }

    // ---- What a held or swallowed actor can do ----

    /// Hook at the top of `player_action_cost`: Some(result) when being
    /// held or swallowed changes what the action does. Held: no step,
    /// leap or stairs (bumping and everything else still works). Inside a
    /// worm: every attack (a bump in any direction, the attack menu) goes
    /// at the segment holding it; no steps, leaps, stairs, shots or
    /// picking up.
    pub(super) fn grab_refuses_player(&mut self, action: &Action) -> Option<Result<Option<i32>, String>> {
        self.refresh_grips();
        if let Some(g) = self.actors[0].rules.grab.swallowed.clone() {
            let inside = format!(
                "You are inside {}: attack its {} to cut free.",
                g.who_text(),
                short_segment_name(g.who, g.part_name)
            );
            return match *action {
                Action::Move(..) => Some(if self.attack_from_inside_worm(0) {
                    Ok(Some(TURN))
                } else {
                    Err("You have nothing to attack with.".to_string())
                }),
                Action::Attack { attack, .. } => {
                    let w = self.index_of(g.by)?;
                    if attack >= self.player().body.attacks().len() {
                        return Some(Err("You no longer have that attack.".to_string()));
                    }
                    self.attack(0, w, attack, Some(g.part));
                    Some(Ok(Some(TURN)))
                }
                Action::Leap { .. }
                | Action::WallStep { .. }
                | Action::Descend
                | Action::DescendTo(_)
                | Action::DescendFed { .. }
                | Action::TakePick { .. }
                | Action::Shoot { .. }
                | Action::PickUp
                | Action::Offer { .. }
                | Action::Operate(_) => Some(Err(inside)),
                _ => None,
            };
        }
        let g = self.actors[0].rules.grab.held.first()?.clone();
        let held =
            format!("You are held by {}! ({}% a turn to break free)", g.holder_text(), self.grip_break_chance(&g).0);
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

    /// Every bump attack of the actor at `idx`, made from inside its worm
    /// at the swallowing segment. False if it has nothing to attack with.
    fn attack_from_inside_worm(&mut self, idx: usize) -> bool {
        let Some(g) = self.actors[idx].rules.grab.swallowed.clone() else { return false };
        let Some(w) = self.index_of(g.by) else { return false };
        let me = self.actors[idx].id;
        let attacks = self.bump_attacks(&self.actors[idx], &self.actors[w]);
        if attacks.is_empty() {
            return false;
        }
        let sources: Vec<PartId> = {
            let all = self.actors[idx].body.attacks();
            attacks.iter().map(|i| all[*i].source).collect()
        };
        for src in sources {
            if self.state != RunState::Playing {
                break;
            }
            let (Some(a), Some(w)) = (self.index_of(me), self.index_of(g.by)) else { break };
            if self.actors[a].rules.grab.swallowed.as_ref() != Some(&g) || self.actors[w].body.part(g.part).is_none() {
                break;
            }
            let Some(i) = self.actors[a].body.attacks().iter().position(|x| x.source == src) else { continue };
            self.attack(a, w, i, Some(g.part));
        }
        true
    }

    /// Hook at the top of `enemy_act`: a swallowed creature attacks the
    /// segment holding it; a held one can't step, so it fights the target
    /// it wanted if that is next to it (or shoots it), else whoever holds
    /// it (GUESS). True if this took its turn.
    pub(super) fn act_while_held(&mut self, idx: usize) -> bool {
        self.refresh_grips();
        if self.actors[idx].swallowed() {
            self.mute = !self.sees(0, self.actors[idx].pos);
            self.attack_from_inside_worm(idx);
            return true;
        }
        let Some(g) = self.actors[idx].rules.grab.held.first().cloned() else { return false };
        self.mute = !self.sees(0, self.actors[idx].pos);
        let me = self.actors[idx].pos;
        if let super::ai_act::Plan::Fight(t) = self.plan(idx) {
            if !self.actors[t].swallowed() {
                self.actors[idx].mind.target = Some(self.actors[t].id);
                if distance(me, self.actors[t].pos) == 1 {
                    self.bump(idx, t);
                    return true;
                }
                if self.enemy_try_ranged(idx, t) {
                    return true;
                }
            }
        }
        if let Some(h) = self.index_on_map(g.by).filter(|h| distance(me, self.actors[*h].pos) == 1) {
            self.bump(idx, h);
        }
        true
    }

    // ---- What the player sees ----

    /// Lines for the sidebar and the hover panel: who holds `a`, and who
    /// it holds.
    pub fn grab_lines(&self, a: &Actor) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(g) = &a.rules.grab.swallowed {
            let seg = short_segment_name(g.who, g.part_name);
            out.push(if a.is_player() {
                format!("SWALLOWED: attack the {}'s {seg} to cut free", g.who)
            } else {
                format!("Swallowed by {}", g.who_text())
            });
        }
        for g in &a.rules.grab.held {
            let tail = if a.is_player() {
                format!(" ({}% a turn to break free)", self.grip_break_chance(g).0)
            } else {
                String::new()
            };
            out.push(format!("Held by {}{tail}", g.holder_text()));
        }
        for other in &self.actors {
            if let Some(g) = other.rules.grab.swallowed.as_ref().filter(|g| g.by == a.id) {
                let who = if other.is_player() { "you".to_string() } else { format!("a {}", other.name()) };
                out.push(format!("Has swallowed {who} (in its {})", short_segment_name(g.who, g.part_name)));
            }
            for g in other.rules.grab.held.iter().filter(|g| g.by == a.id) {
                let who = if other.is_player() { "you".to_string() } else { format!("the {}", other.name()) };
                let (verb, with) = if a.is_player() { ("Holding", "your") } else { ("Holds", "its") };
                out.push(format!("{verb} {who} with {with} {}", short_segment_name(g.who, g.part_name)));
            }
        }
        out
    }

    /// Whether the player may aim at `part` of `target` (from inside a
    /// worm, only the segment holding them).
    pub fn may_aim_at(&self, target: u32, part: PartId) -> bool {
        // Creature batch 3: a hollow body has no head to aim at.
        let hollow_head = self.actor(target).is_some_and(|t| !super::grips_and_rising::aim_allowed_at(&t.body, part));
        match &self.player().rules.grab.swallowed {
            Some(g) => g.by == target && g.part == part,
            None => !hollow_head,
        }
    }

    /// The worm holding the player, for the attack menu (the only thing
    /// they can attack).
    pub fn player_swallower(&self) -> Option<u32> {
        self.player().rules.grab.swallowed.as_ref().map(|g| g.by)
    }
}
