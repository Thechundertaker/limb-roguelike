//! What alien flesh does when it is hurt: a carapace that sheds young when
//! struck hard (`HatchWhenStruck`), and a second pulse that turns one
//! killing blow a floor (`SecondPulse`).

use super::*;

impl Game {
    /// Hook in `strike_with`: a hit for `dealt` damage on the actor
    /// `def_id` may shake a young loose from it. The player's are allies.
    pub(super) fn hatch_when_struck(&mut self, def_id: u32, dealt: i32) {
        let Some(idx) = self.index_of(def_id) else { return };
        let a = &self.actors[idx];
        // An ally sheds none (no more allies, nor hostile young beside them).
        if self.state != RunState::Playing || a.allied() || a.swallowed() {
            return;
        }
        let found = a.body.parts.iter().find_map(|p| {
            p.working_effects().find_map(|e| match e {
                ExtraEffect::HatchWhenStruck { damage, every, young } if dealt >= damage => {
                    Some((p.name(), every, young))
                }
                _ => None,
            })
        });
        let Some((part, every, young)) = found else { return };
        let now = self.turns_of(a);
        if a.rules.last_hatch.is_some_and(|t| now < t + every as u64) {
            return;
        }
        let next_to = DIRECTIONS.iter().map(|(dx, dy)| (a.pos.0 + dx, a.pos.1 + dy));
        let Some(at) = next_to.into_iter().find(|p| self.map.is_walkable(p.0, p.1) && !self.occupied(*p)) else {
            return;
        };
        self.actors[idx].rules.last_hatch = Some(now);
        self.add_young(idx, young, at);
        if self.sees(0, at) {
            let whose = self.actors[idx].owned(part);
            self.message(format!("{whose} splits, and {} crawls out.", floors::with_article(young.name())));
        }
    }

    /// Hook in `cut_inner`: a second pulse undoes the cut that would kill
    /// its owner, once a floor. True if it did.
    pub(super) fn pulses_again(&mut self, idx: usize, part: PartId, how: Cut) -> bool {
        let a = &self.actors[idx];
        let pulse = a.body.parts.iter().find(|p| p.working_effects().any(|e| e == ExtraEffect::SecondPulse));
        let Some(pulse) = pulse.map(|p| p.name()) else { return false };
        if a.rules.pulse_spent_on == Some(self.depth) || !cutting::would_kill(&a.body, part, how) {
            return false;
        }
        let a = &mut self.actors[idx];
        a.rules.pulse_spent_on = Some(self.depth);
        for p in a.body.parts.iter_mut().filter(|p| p.id == part || p.category() == Category::Head) {
            p.hp = p.hp.max(1);
        }
        let (whose, who) = (a.owned(pulse), if a.is_player() { "You stay" } else { "It stays" });
        self.message(format!("{whose} beats once. {who} up."));
        true
    }
}
