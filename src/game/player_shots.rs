//! Natural ranged attacks and Leap as player abilities (build handoff
//! section 1, O2): their wait and "can't now" reasons for the abilities
//! screen, the leap the player may use (parts set to Disabled don't
//! count), natural shots on Automatic (O2), and the mode tags a part's
//! stats panel shows.
//!
//! Keyed use goes through the UI: a ranged key opens targeting on that
//! shot (then `Action::Shoot`), a leap key opens the direction prompt
//! (then `Action::Leap`).

use super::abilities::{part_abilities, AbilityRow};
use super::*;

/// The leap an effect gives, looking through `WhenHurt` / `WhenStill`.
fn leap_of(e: ExtraEffect) -> Option<(i32, i32)> {
    match e {
        ExtraEffect::Leap(r, t) => Some((r, t)),
        ExtraEffect::WhenHurt(_, inner) | ExtraEffect::WhenStill(inner) => leap_of(*inner),
        _ => None,
    }
}

impl Game {
    /// Whether the player's rule is not Disabled. A row not stored yet
    /// (a part just grafted, before `sync_abilities`) counts as on: it
    /// gets its default at the next action.
    fn ability_enabled(&self, part: &'static str, kind: AbilityKind) -> bool {
        self.abilities
            .settings
            .iter()
            .find(|s| s.part == part && s.kind == kind)
            .is_none_or(|s| s.mode != AbilityMode::Off)
    }

    /// The player's parts of kind `part_name` that have a natural ranged
    /// attack, ready ones first.
    fn natural_shot_parts(&self, part_name: &str) -> Vec<PartId> {
        let me = self.player();
        let mut v: Vec<(bool, PartId)> = me
            .body
            .parts
            .iter()
            .filter(|p| p.def.name == part_name && p.works())
            .filter_map(|p| p.def.ranged.as_ref().map(|r| (me.status.charge(p.id, r.charges).0 == 0, p.id)))
            .collect();
        v.sort_by_key(|&(empty, id)| (empty, id));
        v.into_iter().map(|(_, id)| id).collect()
    }

    /// The part to shoot with for a keyed natural ranged row: a charged
    /// one if any.
    pub fn natural_shot_part(&self, part_name: &str) -> Option<PartId> {
        self.natural_shot_parts(part_name).first().copied()
    }

    /// Whether the player's part `part` may make its natural shot (its
    /// ranged row is not Disabled). The T menu hides the rest.
    pub(super) fn natural_shot_allowed(&self, part: PartId) -> bool {
        self.player().body.part(part).is_none_or(|p| self.ability_enabled(p.def.name, AbilityKind::Ranged))
    }

    /// Hostiles the player's natural shot from `part` can hit now, nearest
    /// first (ties top to bottom, then left to right).
    fn natural_shot_targets(&self, part: PartId) -> Vec<u32> {
        let me = self.player().pos;
        let Some(opt) = self.shot_options().into_iter().find(|o| o.shot == Shot::Natural(part)) else {
            return Vec::new();
        };
        // A calm creature or a prisoner comes last: nobody means to hurt it.
        let mut v: Vec<(bool, i32, i32, i32, u32)> = self
            .visible_enemies()
            .into_iter()
            .filter_map(|id| self.actor(id))
            .filter(|a| !a.allied() && self.shot_chance(&opt.attack, a.id).is_ok())
            .map(|a| (a.is_at_peace(), distance(me, a.pos), a.pos.1, a.pos.0, a.id))
            .collect();
        v.sort();
        v.into_iter().map(|t| t.4).collect()
    }

    /// Why the player can't act with any ability right now (held inside a
    /// worm, or spun in a cocoon), if so.
    pub(super) fn player_stuck_reason(&self) -> Option<String> {
        let me = self.player();
        if me.rules.grab.swallowed.is_some() {
            return Some("You are swallowed.".to_string());
        }
        if me.reactive.cocoon > 0 {
            return Some("You are in your cocoon.".to_string());
        }
        None
    }

    /// Turns until a natural ranged or leap row is ready (None: ready).
    pub(super) fn shot_or_leap_wait(&self, row: &AbilityRow) -> Option<u32> {
        let me = self.player();
        match row.kind {
            AbilityKind::Ranged => {
                let parts = self.natural_shot_parts(row.part_name);
                let mut best: Option<u32> = None;
                for id in parts {
                    let r = me.body.part(id)?.def.ranged.as_ref()?;
                    match me.status.charge(id, r.charges) {
                        (0, cd) => best = Some(best.map_or(cd, |b| b.min(cd))),
                        _ => return None,
                    }
                }
                best.filter(|w| *w > 0)
            }
            AbilityKind::Leap => {
                let (_, every) = row.effect.and_then(leap_of)?;
                let now = self.turns_of(me);
                let wait = me.motion.last_leap.map_or(0, |t| (t + every as u64).saturating_sub(now));
                (wait > 0).then_some(wait as u32)
            }
            _ => None,
        }
    }

    /// Why a natural ranged or leap row can't be used now (None: usable).
    pub(super) fn shot_or_leap_blocked(&self, row: &AbilityRow) -> Option<String> {
        if let Some(why) = self.player_stuck_reason() {
            return Some(why);
        }
        match row.kind {
            AbilityKind::Ranged => {
                if let Some(w) = self.shot_or_leap_wait(row) {
                    return Some(format!("Recharging ({}).", turns_text(w)));
                }
                let any = self
                    .natural_shot_parts(row.part_name)
                    .into_iter()
                    .any(|p| !self.natural_shot_targets(p).is_empty());
                (!any).then(|| "Nothing in range.".to_string())
            }
            AbilityKind::Leap => {
                if !self.player().rules.grab.held.is_empty() {
                    return Some("You are held.".to_string());
                }
                let leaps_now = self
                    .player()
                    .body
                    .part(row.part)
                    .is_some_and(|p| p.working_effects().any(|e| matches!(e, ExtraEffect::Leap(..))));
                if !leaps_now {
                    return Some("Not now.".to_string());
                }
                self.shot_or_leap_wait(row).map(|w| format!("Ready in {}.", turns_text(w)))
            }
            _ => None,
        }
    }

    /// The player's leap: the best leap among parts whose leap is not
    /// Disabled (`Body::leap` for creatures).
    pub(super) fn player_ability_leap(&self) -> Option<(i32, i32)> {
        self.player()
            .body
            .parts
            .iter()
            .filter(|p| self.ability_enabled(p.def.name, AbilityKind::Leap))
            .flat_map(|p| p.working_effects())
            .filter_map(|e| if let ExtraEffect::Leap(r, t) = e { Some((r, t)) } else { None })
            .max_by_key(|(r, t)| (*r, -*t))
    }

    /// Whether the player has a leap but every leap row is Disabled.
    pub fn leap_disabled(&self) -> bool {
        self.player().body.leap().is_some() && self.player_ability_leap().is_none()
    }

    /// O2: natural ranged on Automatic. When the player would bump-attack
    /// a hostile or wait, and a charged natural shot set to Automatic has
    /// a hostile in range and in sight, the player shoots the nearest such
    /// hostile instead. None to do the action as given.
    pub(super) fn auto_shot(&self, action: &Action) -> Option<Action> {
        let me = self.player();
        let trigger = match *action {
            Action::Wait => true,
            Action::Move(dx, dy) => self
                .actor_at((me.pos.0 + dx, me.pos.1 + dy))
                .is_some_and(|a| !a.is_player() && !a.allied() && !a.in_chains()),
            _ => false,
        };
        // Dug in or disguised, a wait keeps you hidden: no shot by itself.
        let hidden = me.rules.b2.buried || self.stealth.disguise.is_some();
        if !trigger || hidden || self.player_stuck_reason().is_some() {
            return None;
        }
        let mut best: Option<(i32, (i32, i32), PartId, u32)> = None;
        for p in me.body.parts.iter().filter(|p| p.works()) {
            let Some(r) = p.def.ranged.as_ref() else { continue };
            if self.ability_mode_of(p.def.name, AbilityKind::Ranged) != AbilityMode::Auto
                || me.status.charge(p.id, r.charges).0 == 0
            {
                continue;
            }
            let Some(t) = self.natural_shot_targets(p.id).first().and_then(|&t| self.actor(t)) else { continue };
            if t.is_at_peace() {
                continue;
            }
            let key = (distance(me.pos, t.pos), (t.pos.1, t.pos.0), p.id, t.id);
            if best.is_none_or(|b| key < b) {
                best = Some(key);
            }
        }
        best.map(|(_, _, part, target)| Action::Shoot { shot: Shot::Natural(part), target })
    }

    /// "Abilities: leap [Key 1], shot [Auto]" for a part's stats panel:
    /// the mode of each ability the part has. With `stored_only` (a loose
    /// part), only rules the player has set before (O7); None when there
    /// is nothing to say.
    pub fn part_ability_text(&self, part: &Part, stored_only: bool) -> Option<String> {
        let tags: Vec<String> = part_abilities(part)
            .into_iter()
            .filter(|(k, _)| {
                !stored_only || self.abilities.settings.iter().any(|s| s.part == part.def.name && s.kind == *k)
            })
            .map(|(k, _)| format!("{} {}", part.as_read(k.name()), self.ability_mode_of(part.def.name, k).tag()))
            .collect();
        (!tags.is_empty()).then(|| format!("Abilities: {}", tags.join(", ")))
    }
}
