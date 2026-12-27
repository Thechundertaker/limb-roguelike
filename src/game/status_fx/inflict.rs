//! Putting a status on a part.

use super::*;

impl Game {
    /// `inflict_with_element` for an effect of part `part` of the actor at `idx` (a
    /// part already gone leaves the status as it is).
    pub(super) fn inflict_from_part(&self, idx: usize, part: PartId, i: Inflict) -> Inflict {
        self.actors[idx].body.part(part).map_or(i, |p| inflict_with_element(i, p.def))
    }

    /// Put a status on the actor at `victim`, if its chance rolls. `cause`
    /// is "the giant spider's web" and the like; `source` the inflicting
    /// species (or "you"). Logs what happened. Returns true if it took.
    ///
    /// Elemental statuses (handoff sections 5 and 6) first take the
    /// victim's affinity multiplier on power, turns and chance (random
    /// rounding, rolling only on a fraction); at a multiplier of 0 or below,
    /// or scaled down to nothing, they don't take. One that lands is
    /// contact with its element (`element_contact`).
    pub(crate) fn inflict(
        &mut self,
        victim: usize,
        i: Inflict,
        source: &'static str,
        cause: &str,
        part: Option<PartId>,
    ) -> bool {
        self.inflict_on_part(victim, i, source, cause, part, true)
    }

    /// `inflict`, for a status already scaled by the victim's affinity
    /// (`scale_by_affinity`): it isn't scaled again.
    pub(crate) fn inflict_scaled(
        &mut self,
        victim: usize,
        i: Inflict,
        source: &'static str,
        cause: &str,
        part: Option<PartId>,
    ) -> bool {
        self.inflict_on_part(victim, i, source, cause, part, false)
    }

    pub(super) fn inflict_on_part(
        &mut self,
        victim: usize,
        i: Inflict,
        source: &'static str,
        cause: &str,
        part: Option<PartId>,
        scale: bool,
    ) -> bool {
        // Creature batch 2: poison-proof and bleed-proof bodies.
        if self.actors[victim].at_ease() || self.rules_shrug_status(victim, i.kind) {
            return false;
        }
        // Just lost a turn and not yet had one of its own: no new stun or
        // sleep (`StatusSet::recovering`).
        if i.kind.loses_turns() && self.actors[victim].status.recovering {
            return false;
        }
        // Item generation: a ward on worn or held gear.
        if self.ward_blocks(victim, i.kind) {
            return false;
        }
        let element = i.element();
        let scaled = if scale { self.scale_by_affinity(victim, i) } else { Some(i) };
        let Some(i) = scaled else {
            if !self.unseen(victim) {
                let v = &self.actors[victim];
                let e = element.or(i.kind.good_element()).map_or("", |e| e.name());
                let who = if v.is_player() { "you resist".to_string() } else { format!("the {} resists", v.name()) };
                self.message(format!("{} can't take hold: {who} {e}.", capitalised(cause)));
            }
            return false;
        };
        if i.chance < 100 && !self.rng.percent(i.chance) {
            let who = if self.actors[victim].is_player() {
                "you shake".to_string()
            } else {
                format!("the {} shakes", self.actors[victim].name())
            };
            self.message(format!("{} misses its mark: {who} it off.", capitalised(cause)));
            return false;
        }
        // Put on during the victim's own turn: that turn's end doesn't
        // count against it (review 3).
        let fresh = self.acting == Some(self.actors[victim].id);
        // Rotting or Numbed with no struck part (a spray, a potion) takes a
        // part where a hit would land: random, weighted by size. GUESS.
        let part = if matches!(i.kind, StatusKind::Rotting | StatusKind::Numbed) && part.is_none() {
            self.random_part_by_size(victim)
        } else {
            part
        };
        let uses = if i.kind == StatusKind::StaticCharge { STATIC_HITS } else { 0 };
        let v = &mut self.actors[victim];
        if i.kind == StatusKind::Poison && i.power >= v.status.power(StatusKind::Poison) {
            v.status.poison_element = i.element;
        }
        let caught = v.is_player() && i.kind.harmful() && v.status.get(i.kind).is_none();
        v.status.add(Status { kind: i.kind, power: i.power, turns: i.turns, source, part, fresh, uses });
        if caught {
            self.cue_warning(cues::Warning::Status);
        }
        self.sync_numbed_part(victim);
        let v = &mut self.actors[victim];
        // Just lost a turn: chilled, but not frozen solid again before it acts.
        if i.kind == StatusKind::Freezing && v.status.recovering {
            if let Some(s) = v.status.list.iter_mut().find(|s| s.kind == StatusKind::Freezing) {
                s.power = s.power.min(FREEZE_POWER - 1);
            }
        }
        let frozen = i.kind == StatusKind::Freezing && v.status.power(StatusKind::Freezing) >= FREEZE_POWER;
        let who = match v.body.parts.iter().find(|p| p.numbed).filter(|_| i.kind == StatusKind::Numbed) {
            Some(p) => format!("{} is", v.owned(p.name())),
            None if v.is_player() => "You are".to_string(),
            None => format!("The {} is", v.name()),
        };
        // Freezing adds up: the line shows the total it has now.
        let (power, turns) = match v.status.get(i.kind) {
            Some(s) if i.kind == StatusKind::Freezing => (s.power, s.turns),
            _ => (i.power, i.turns),
        };
        let line =
            format!("{who} {} by {cause} ({}).", i.kind.passive(), detail_and_turns(i.kind.detail(power), turns));
        self.message(line);
        if frozen && !self.unseen(victim) {
            let v = &self.actors[victim];
            let line = if v.is_player() {
                "You freeze solid!".to_string()
            } else {
                format!("The {} freezes solid!", v.name())
            };
            self.message(line);
        }
        self.bane_after_inflict(victim, i); // extras pass: burning douses fire-bane extras
        if let Some(e) = element {
            self.element_contact(victim, e);
        }
        true
    }

    /// `i` after the victim's affinity for its element (handoff section
    /// 5): power, turns and chance each times the multiplier, random
    /// rounding. None when it can't take: a multiplier of 0 or below, or
    /// power, turns or chance scaled to 0. Non-elemental statuses and
    /// neutral victims are untouched (no roll).
    ///
    /// A good status (consumables) scales by its `good_element` the same
    /// way, though it isn't of that element (no contact, never cleared).
    pub(crate) fn scale_by_affinity(&mut self, victim: usize, i: Inflict) -> Option<Inflict> {
        let affinity = self.actors[victim].body.net_affinity();
        let m = match (i.element(), i.kind.good_element()) {
            (Some(e), _) => affinity.status_multiplier(e),
            (None, Some(e)) => affinity.good_status_multiplier(e),
            (None, None) => return Some(i),
        };
        if m <= 0.0 {
            return None;
        }
        if m == 1.0 {
            return Some(i);
        }
        let power = if i.power > 0 { self.elem_scale(i.power, m) } else { i.power };
        let turns = self.elem_scale(i.turns, m);
        let chance = self.elem_scale(i.chance, m);
        if (i.power > 0 && power <= 0) || turns <= 0 || chance <= 0 {
            return None;
        }
        Some(Inflict { power, turns, chance, ..i })
    }

    /// A random part of the actor at `idx`, weighted by size (where a hit
    /// lands). None for a body with no parts.
    pub(in crate::game) fn random_part_by_size(&mut self, idx: usize) -> Option<PartId> {
        let total: i32 = self.actors[idx].body.parts.iter().map(|p| p.def.size.max(1)).sum();
        if total <= 0 {
            return None;
        }
        let mut roll = self.rng.range(1, total);
        for p in &self.actors[idx].body.parts {
            roll -= p.def.size.max(1);
            if roll <= 0 {
                return Some(p.id);
            }
        }
        None
    }
}
