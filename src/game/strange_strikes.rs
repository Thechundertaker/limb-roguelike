//! How alien parts strike: at whoever steps away (`StrikesLeavers`), handing
//! on a status of their owner's (`PassStatus`), and severing more often
//! (`SeverBonus`). Striking from 2 tiles off (`LongReach`) is with the reach
//! weapons in `item_hits`.

use super::*;
use crate::status::Inflict;

/// Whether the part `id`, or the limb it grows on the end of, has `e`.
pub(super) fn on_part_or_limb(body: &Body, id: PartId, e: ExtraEffect) -> bool {
    let has = |p: &Part| p.working_effects().any(|x| x == e);
    body.part(id).is_some_and(has) || body.parent(id).filter(|l| l.category() == Category::Limb).is_some_and(has)
}

/// How many times as often sharp hits by the part `id` sever.
pub(super) fn sever_multiplier(body: &Body, id: PartId) -> f32 {
    let bonus = |e| if let ExtraEffect::SeverBonus(x) = e { x } else { 0.0 };
    1.0 + body.part(id).map_or(0.0, |p| p.working_effects().map(bonus).sum())
}

impl Game {
    /// Hook after an actor's action, from where it stood before: whoever it
    /// stepped away from strikes after it with each limb that does so.
    pub(super) fn strike_leavers(&mut self, id: u32, before: (i32, i32)) {
        let Some(idx) = self.index_of(id) else { return };
        let now = self.actors[idx].pos;
        if now == before || self.actors[idx].swallowed() {
            return;
        }
        let strikers: Vec<u32> = self
            .actors
            .iter()
            .filter(|a| distance(a.pos, before) == 1 && distance(a.pos, now) > 1 && !a.swallowed())
            .filter(|a| self.hostile(a, &self.actors[idx]) && !a.status.list.iter().any(|s| s.kind.loses_turns()))
            .map(|a| a.id)
            .collect();
        for striker in strikers {
            let Some(at) = self.index_of(striker) else { continue };
            // One strike a limb, looked up by its part: a strike can cost
            // the striker other parts, and shift every later attack.
            let body = &self.actors[at].body;
            let mut from: Vec<PartId> = body.attacks().iter().map(|a| a.source).collect();
            from.retain(|p| on_part_or_limb(body, *p, ExtraEffect::StrikesLeavers));
            for part in from {
                let (Some(at), Some(idx)) = (self.index_of(striker), self.index_of(id)) else { return };
                if self.state != RunState::Playing {
                    return;
                }
                let Some(i) = self.actors[at].body.attacks().iter().position(|a| a.source == part) else { continue };
                let arm = self.actors[at].body.parts.iter().find(|p| p.has_extra(ExtraEffect::StrikesLeavers));
                let arm = arm.map_or("arm", |p| p.name());
                let line = format!("{} snaps after {}.", self.actors[at].owned(arm), self.object(idx));
                self.message(line);
                self.attack(at, idx, i, None);
            }
        }
    }

    /// Hook in `after_hit`: the attacker's first harmful status that takes
    /// hold on the target leaves the attacker.
    pub(super) fn pass_status(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        let (Some(a), Some(d)) = (self.index_of(att_id), self.index_of(def_id)) else { return };
        let me = &self.actors[a];
        let Some(s) = me.status.list.iter().find(|s| s.kind.harmful()) else { return };
        let (kind, source) = (s.kind, me.name());
        let i = Inflict::new(kind, s.power, s.turns);
        let cause = self.cause(a, atk.source_name);
        if self.inflict(d, i, source, &cause, None) {
            self.actors[a].status.remove(kind);
            self.sync_numbed_part(a);
            let whom =
                if self.actors[a].is_player() { "You are".to_string() } else { format!("{} is", self.subject(a)) };
            self.message(format!("{whom} no longer {}.", kind.adjective()));
        }
    }
}

/// For tests outside `game`.
#[cfg(test)]
impl Game {
    pub fn test_strike_leavers(&mut self, id: u32, before: (i32, i32)) {
        self.strike_leavers(id, before);
    }
}
