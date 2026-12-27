//! Player versions of combat rules (build handoff sections 1 and 3): burst, cocoon, grab, swallow,
//! one-shot, sweep, knockback, charge knockback, boulder hurl reload, bone knit.
//!
//! Hooks in shared code (one line each):
//! - grab.rs `grab_after_hit`: `ability_fires` gates a grab and a swallow,
//!   `keyed_part_spent` clears a keyed latch once it took; `natural_sweep`: `part_sweeps`
//!   and `sweep_spares`.
//! - abilities.rs `use_ability`: `let_go_of_held` (a key pressed while that part
//!   holds something lets go).
//! - strike_move.rs `after_hit`: `part_knocks_back` (knockback off);
//!   `start_charge`: `player_charge_knocks_back`; `bump_strike`: `keyed_part_spent` for a
//!   keyed one-shot.
//! - game.rs `bump_attacks`: `bump_skips_part` (one-shot off, or keyed and
//!   not armed); status_fx.rs `natural_unready` and `fire_natural`:
//!   `boulder_hurl_has_rock` / `load_carried_rock` (boulder hurl reload).
//! - status_fx.rs `bursts`: Automatic only; `use_combat_ability` fires one part now.
//! - reactive.rs `cocoon_skips`: Automatic only.
//! - ui/sidebar.rs: `combat_warning_lines` (holding, gullet, cocoon warning);
//!   ui/body_screen.rs: `player_part_stats` (dullahan hand, moult notes).
//!
//! Bone knit needs nothing here: the player's own cut parts crawl back
//! through `remember_lost_limbs` / `tick_natural_rules` like a creature's.

use super::abilities::{AbilityKind, AbilityMode, AbilityRow};
use super::*;
use crate::body::PartStat;
use crate::creatures::humanoids_b2::BOULDER_HURL;
use crate::creatures::undead_t3::DULLAHAN_HEAD_HAND;

/// A part's bursts that work right now: (radius, cooldown, status).
fn bursts_of(part: &Part) -> Vec<(i32, u32, crate::status::Inflict)> {
    part.working_effects()
        .filter_map(|e| if let ExtraEffect::Burst(r, cd, i) = e { Some((r, cd, i)) } else { None })
        .collect()
}

/// A part's cocoon, if it has one: (HP percent, turns).
fn cocoon_of(part: &Part) -> Option<(i32, u32)> {
    part.extras().find_map(|e| match e {
        ExtraEffect::Cocoon(pct, t) | ExtraEffect::WhenHurt(_, &ExtraEffect::Cocoon(pct, t)) => Some((pct, t)),
        _ => None,
    })
}

impl Game {
    // ---- Abilities screen and keys ----

    /// The player's parts of this row's kind.
    fn parts_of_ability<'a>(&'a self, row: &'a AbilityRow) -> impl Iterator<Item = &'a Part> + 'a {
        self.player().body.parts.iter().filter(move |p| p.def.name == row.part_name)
    }

    /// Whether some charged part of the player's named `part_name` has a
    /// hostile creature in its burst's range and in sight.
    fn burst_has_target(&self, part_name: &'static str) -> bool {
        let me = self.player().pos;
        let hostiles = self.hostiles_of(0);
        self.player()
            .body
            .parts
            .iter()
            .filter(|p| p.def.name == part_name && self.player().status.charge(p.id, 1).0 > 0)
            .any(|p| {
                bursts_of(p).iter().any(|&(r, _, _)| {
                    hostiles.iter().any(|h| {
                        let at = self.actors[*h].pos;
                        !self.actors[*h].swallowed() && distance(at, me) <= r && self.map.line_of_sight(me, at)
                    })
                })
            })
    }

    /// Turns until this row can be used again (None: ready or no wait).
    pub(super) fn combat_ability_wait(&self, row: &AbilityRow) -> Option<u32> {
        match row.kind {
            AbilityKind::Burst => {
                let st = &self.player().status;
                if self.parts_of_ability(row).any(|p| st.charge(p.id, 1).0 > 0) {
                    return None;
                }
                self.parts_of_ability(row).map(|p| st.charge(p.id, 1).1).min().filter(|w| *w > 0)
            }
            _ => None,
        }
    }

    /// Why this row can't be used now (None: usable).
    pub(super) fn combat_ability_blocked(&self, row: &AbilityRow) -> Option<String> {
        match row.kind {
            AbilityKind::Burst => {
                if let Some(w) = self.combat_ability_wait(row) {
                    return Some(format!("recharging ({})", turns_text(w)));
                }
                (!self.burst_has_target(row.part_name)).then(|| "no enemy in range".to_string())
            }
            AbilityKind::Cocoon => {
                let r = &self.player().reactive;
                if r.cocoon_spun || r.cocoon > 0 {
                    return Some("already spun".to_string());
                }
                let pct = self.parts_of_ability(row).find_map(cocoon_of).map(|c| c.0)?;
                (!self.player().body.below_hp(pct)).then(|| "not hurt enough".to_string())
            }
            _ => None,
        }
    }

    /// Use this keyed row now; the turn cost like `player_action_cost`.
    pub(super) fn use_combat_ability(&mut self, row: &AbilityRow) -> Result<Option<i32>, String> {
        match row.kind {
            // Free, like an automatic burst.
            AbilityKind::Burst => {
                if self.bursts(0, Some(row.part_name)) {
                    Ok(None)
                } else {
                    Err("No enemy in range.".to_string())
                }
            }
            // Spinning takes the turn, as for a creature.
            AbilityKind::Cocoon => {
                let (pct, turns) = self.parts_of_ability(row).find_map(cocoon_of).ok_or("You can't spin a cocoon.")?;
                if !self.player().body.below_hp(pct) {
                    return Err(format!("You can only spin a cocoon below {pct}% HP."));
                }
                let r = &mut self.actors[0].reactive;
                r.cocoon = turns;
                r.cocoon_spun = true;
                self.message(format!("You spin a cocoon ({}): helpless for {turns} turns, then you heal.", row.label));
                Ok(Some(TURN))
            }
            _ => Err(format!("You can't {} now.", row.kind.name())),
        }
    }

    /// Once per player turn: this file's Automatic abilities (none: grab,
    /// swallow, one-shot, burst and cocoon run from their own hooks).
    pub(super) fn tick_player_combat(&mut self) {}

    // ---- Grab, swallow, one-shot ----

    /// A keyed grab / swallow / one-shot of `part`'s kind has been used:
    /// clear its latch. Creatures have none.
    pub(super) fn keyed_part_spent(&mut self, actor: u32, part: &'static body::PartDef, kind: AbilityKind) {
        if actor == PLAYER_ID && matches!(self.ability_mode_of(part.name, kind), AbilityMode::Key(_)) {
            self.set_ability_armed(part.name, kind, false);
        }
    }

    /// Hook in `use_ability`: the key of a grab (or swallow) pressed while
    /// a part of that kind holds something (or the gullet is full) lets go
    /// instead of arming. Free.
    pub(super) fn let_go_of_held(
        &mut self,
        part: &'static str,
        kind: AbilityKind,
    ) -> Option<Result<Option<i32>, String>> {
        match kind {
            AbilityKind::Grab => {
                let mine: Vec<PartId> =
                    self.player().body.parts.iter().filter(|p| p.def.name == part).map(|p| p.id).collect();
                let mut let_go = Vec::new();
                for i in 1..self.actors.len() {
                    let before = self.actors[i].rules.grab.held.len();
                    self.actors[i].rules.grab.held.retain(|g| !(g.by == PLAYER_ID && mine.contains(&g.part)));
                    if self.actors[i].rules.grab.held.len() < before {
                        let_go.push(i);
                    }
                }
                if let_go.is_empty() {
                    return None;
                }
                for i in let_go {
                    let line = format!("You let go of {}.", self.object(i));
                    self.message(line);
                }
                self.set_ability_armed(part, kind, false);
                Some(Ok(None))
            }
            AbilityKind::Swallow => {
                let i = (1..self.actors.len())
                    .find(|i| self.actors[*i].rules.grab.swallowed.as_ref().is_some_and(|g| g.by == PLAYER_ID))?;
                let g = self.actors[i].rules.grab.swallowed.clone()?;
                let line = format!("You spit out {}.", self.object(i));
                self.message(line);
                self.release_swallowed(i, &g);
                self.set_ability_armed(part, kind, false);
                Some(Ok(None))
            }
            _ => None,
        }
    }

    /// The part of the actor at `a` that gives it its swallow (a gullet, or
    /// a segment that swallows by itself).
    pub(super) fn swallowing_part(&self, a: usize) -> Option<&'static body::PartDef> {
        self.actors[a]
            .body
            .parts
            .iter()
            .find(|p| p.extras().any(|e| matches!(e, ExtraEffect::Swallow { .. })))
            .map(|p| p.def)
    }

    /// Hook in `bump_attacks`: whether the attack by `src` sits out the
    /// bump: a one-shot part of the player's that is Disabled, or keyed and
    /// not armed.
    pub(super) fn bump_skips_part(&self, attacker: &Actor, src: PartId) -> bool {
        if !attacker.is_player() {
            return false;
        }
        let Some(part) = attacker.body.part(src) else { return false };
        part.has_extra(ExtraEffect::OneShot) && !self.ability_fires(PLAYER_ID, part.def, AbilityKind::OneShot)
    }

    /// Hook in `bump_strike`: a keyed one-shot that just joined a bump is
    /// spent, hit or miss (the part may already have torn off).
    pub(super) fn keyed_part_after_bump(&mut self, actor: u32, atk: &Attack) {
        // Armed parts go by their template's name, not by how it reads.
        let part = self.player().body.part(atk.source).map_or(atk.source_name, |p| p.def.name);
        if actor == PLAYER_ID && atk.weapon.is_none() {
            self.abilities.armed.retain(|(name, kind)| !(*kind == AbilityKind::OneShot && *name == part));
        }
    }

    // ---- Sweep, knockback, charge knockback ----

    /// Whether `actor`'s sweeping part `src` sweeps (the player: not
    /// Disabled).
    pub(super) fn part_sweeps(&self, actor: u32, a: usize, src: PartId) -> bool {
        self.actors[a].body.part(src).is_some_and(|p| self.ability_on(actor, p.def, AbilityKind::Sweep))
    }

    /// Whether a sweep by the actor at `a` passes over `other`: the player
    /// and their allies spare each other. A creature's sweep hits its own
    /// kind as before.
    pub(super) fn sweep_spares(&self, a: usize, other: &Actor) -> bool {
        let me = &self.actors[a];
        (me.is_player() || me.allied()) && (other.is_player() || other.allied())
    }

    /// Whether `actor`'s part `src` knocks back on a hit (the player: not
    /// Disabled).
    pub(super) fn part_knocks_back(&self, actor: u32, src: PartId) -> bool {
        let Some(a) = self.index_of(actor) else { return true };
        self.actors[a].body.part(src).is_none_or(|p| self.ability_on(actor, p.def, AbilityKind::Knockback))
    }

    /// Whether the actor at `a`'s charge knocks back: some part with
    /// charge knockback that is on (creatures: any).
    pub(super) fn player_charge_knocks_back(&self, a: usize) -> bool {
        let actor = &self.actors[a];
        let on = |p: &Part| {
            p.has_extra(ExtraEffect::ChargeKnockback) && self.ability_on(PLAYER_ID, p.def, AbilityKind::ChargeKnockback)
        };
        !actor.is_player() || actor.body.parts.iter().any(on)
    }

    // ---- Boulder hurl reload ----

    /// Where the player carries a rock: a stack in their gear (Ok, its
    /// index), or held (Err, its id).
    fn carried_rock(&self) -> Option<Result<usize, GearId>> {
        let is_rock = |g: &Gear| std::ptr::eq(g.def, &items::ROCK);
        if let Some(i) = self.gear.iter().position(is_rock) {
            return Some(Ok(i));
        }
        self.player().body.grips.iter().find(|g| is_rock(&g.gear)).map(|g| Err(g.gear.id))
    }

    /// Whether `who`'s natural shot from `part` is the player's recharging
    /// boulder hurl that a carried rock can fire now.
    pub(super) fn boulder_hurl_has_rock(&self, who: &Actor, part: PartId) -> bool {
        who.is_player()
            && who.body.part(part).is_some_and(|p| std::ptr::eq(p.def, &BOULDER_HURL))
            && who.status.charges.iter().any(|c| c.part == part && c.ammo == 0)
            && self.carried_rock().is_some()
    }

    /// Hook at the top of `fire_natural`: a recharging boulder hurl of the
    /// player's spends a carried rock and is ready at once.
    pub(super) fn load_carried_rock(&mut self, att: usize, part: PartId) {
        if att != 0 || !self.boulder_hurl_has_rock(&self.actors[0], part) {
            return;
        }
        match self.carried_rock() {
            Some(Ok(i)) => {
                if self.gear[i].count > 1 {
                    self.gear[i].count -= 1;
                } else {
                    self.gear.remove(i);
                }
            }
            Some(Err(id)) => {
                self.take_equipped(id);
            }
            None => return,
        }
        self.actors[0].status.charges.retain(|c| c.part != part);
        self.message("You hurl a rock.".to_string());
    }

    // ---- What the player sees ----

    /// The sidebar's line on what the player holds: "Holding: rat (your
    /// raptor grip)", "In your gullet: rat (4/turn)". None when nothing.
    pub fn player_holding_line(&self) -> Option<String> {
        let mut held = Vec::new();
        let mut gullet = Vec::new();
        for a in self.actors.iter().skip(1) {
            for g in a.rules.grab.held.iter().filter(|g| g.by == PLAYER_ID) {
                held.push(format!("{} (your {})", a.name(), g.part_name));
            }
            if let Some(g) = a.rules.grab.swallowed.as_ref().filter(|g| g.by == PLAYER_ID) {
                gullet.push(format!("{} ({}/turn)", a.name(), g.damage));
            }
        }
        let mut out = Vec::new();
        if !held.is_empty() {
            out.push(format!("Holding: {}", held.join(", ")));
        }
        if !gullet.is_empty() {
            out.push(format!("In your gullet: {}", gullet.join(", ")));
        }
        (!out.is_empty()).then(|| out.join("  "))
    }

    /// Warning lines for the sidebar: who holds the player (`grab_lines`
    /// without its lines on what the player holds, which
    /// `player_holding_line` sums up in one), then that line, then an
    /// unused Automatic cocoon ("cocoon below 33% HP").
    pub fn combat_warning_lines(&self) -> Vec<String> {
        let p = self.player();
        let mut out: Vec<String> = self
            .grab_lines(p)
            .into_iter()
            .filter(|l| !l.starts_with("Holding ") && !l.starts_with("Has swallowed "))
            .collect();
        out.extend(self.player_holding_line());
        out.extend(self.conqueror_lines());
        if !p.reactive.cocoon_spun {
            let auto = p.body.parts.iter().find_map(|part| {
                cocoon_of(part)
                    .filter(|_| self.ability_mode_of(part.def.name, AbilityKind::Cocoon) == AbilityMode::Auto)
            });
            if let Some((pct, _)) = auto {
                out.push(format!("cocoon below {pct}% HP"));
            }
        }
        out
    }

    /// The body screen's stats for a part on (or going on) the player:
    /// `stats` with notes on rules that work differently for the player.
    pub fn player_part_stats(part: &Part, mut stats: Vec<PartStat>) -> Vec<PartStat> {
        if std::ptr::eq(part.def, &DULLAHAN_HEAD_HAND) {
            let note = "half the hits on it go to your dullahan head".to_string();
            stats.push(PartStat { label: "Note", value: note.clone(), base: note });
        }
        if part.extras().any(|e| matches!(e, ExtraEffect::Moult(_))) {
            for s in stats.iter_mut().filter(|s| s.label == "Effect") {
                s.value.push_str(" (natural limbs only)");
                s.base.push_str(" (natural limbs only)");
            }
        }
        stats
    }
}
