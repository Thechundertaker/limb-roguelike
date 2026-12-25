//! An alien's core: the one part its life hangs on (Chig). Any kind of part
//! can be it. It is the root of the body, so nothing cuts it off, and it
//! thinks and sees for the body when no head does.
//!
//! All numbers are GUESS.

use super::*;

/// How many times its template's max HP a core has.
const CORE_HP: f32 = 6.0;
/// A body with no better head sees this far and aims this well.
const CORE_VISION: i32 = 9;
const CORE_ACCURACY: f32 = 7.0;

impl Body {
    /// Whether this part is the body's core.
    pub fn is_core(&self, id: PartId) -> bool {
        self.core == Some(id)
    }

    /// Whether the part is one the body lives by: its core, or without one
    /// any head and any hollow part (`Part::keeps_alive`).
    pub fn lives_by(&self, p: &Part) -> bool {
        match self.core {
            Some(core) => p.id == core && p.hp > 0,
            None => p.keeps_alive(),
        }
    }

    fn core_lives(&self) -> bool {
        self.core.is_some() && self.is_alive()
    }

    /// What the core adds to the body's intelligence.
    pub(super) fn core_intelligence(&self) -> f32 {
        if self.core_lives() {
            ALIEN_INTELLIGENCE
        } else {
            0.0
        }
    }

    /// How far the core sees, if there is one.
    pub(super) fn core_vision(&self) -> Option<i32> {
        self.core_lives().then_some(CORE_VISION)
    }

    /// How well the core aims.
    pub(super) fn core_accuracy(&self) -> f32 {
        if self.core_lives() {
            CORE_ACCURACY
        } else {
            0.0
        }
    }

    /// The body with only its first `n` parts, for one whose parts each come
    /// after the part that holds them. Slots of the rest stay, empty.
    pub fn cut_to(&self, n: usize) -> Body {
        let mut body = self.clone();
        body.parts.truncate(n);
        let kept: Vec<PartId> = body.parts.iter().map(|p| p.id).collect();
        for slot in body.parts.iter_mut().flat_map(|p| p.slots.iter_mut()) {
            slot.take_if(|id| !kept.contains(id));
        }
        body
    }

    /// Give every part `times` its max HP, and the core `CORE_HP` times that.
    pub fn toughen_with_core(&mut self, times: f32) {
        let core = self.core;
        for p in &mut self.parts {
            let times = if Some(p.id) == core { times * CORE_HP } else { times };
            p.fortified = (p.def.max_hp as f32 * (times - 1.0)).round() as i32;
            p.hp = p.max_hp();
        }
    }
}
