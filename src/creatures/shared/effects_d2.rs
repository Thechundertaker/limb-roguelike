//! Group D2 body rules (roster batch 3): serpent bodies and many heads.
//!
//! - **Serpent bodies.** A structural part may have its own `lower_speed`
//!   and `lower_evasion` (a snake's body, a naga's tail): it slithers. Each
//!   counts like one more lower limb for speed (sorted in with the legs, so
//!   past the second it counts x0.6, x0.36, ...) and adds its evasion, both
//!   raised by the part's acceptance. Human and animal torsos have 0, so
//!   nothing else changes. A serpent body grafted onto you works the same.
//! - **Many heads.** Extra heads hang from head slots on the torso; every
//!   head's best attack joins a bump (`Game::bump_attacks`).
//! - **Regrowing heads** (`ExtraEffect::RegrowHeads`, a hydra's stumps):
//!   the game rules are in `game::regrowing_heads`; the body side is here.
//!
//! All numbers GUESS.

use crate::body::{Body, Category, ExtraEffect, Part, PartDef, PartId, PartStat};

/// "+40", "+1.5".
fn signed(x: f32) -> String {
    let r = (x * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{r:+.0}")
    } else {
        format!("{r:+.1}")
    }
}

/// Info-panel lines for a slithering structural part: its speed and
/// evasion (with acceptance, base in brackets) and how they count.
pub fn slither_stats(part: &Part) -> Vec<PartStat> {
    let d = part.def;
    if d.lower_speed == 0.0 && d.lower_evasion == 0.0 {
        return Vec::new();
    }
    let stat = |label, base: f32| PartStat { label, value: signed(part.accepted(base)), base: signed(base) };
    let rule = "moves without legs: counts as one more leg".to_string();
    vec![
        stat("Slither speed", d.lower_speed),
        stat("Slither evasion", d.lower_evasion),
        PartStat { label: "Serpent body", value: rule.clone(), base: rule },
    ]
}

impl Body {
    /// Speed each slithering structural part adds, like a leg's.
    pub(crate) fn slither_speeds(&self) -> Vec<f32> {
        self.slithering().map(|p| p.accepted(p.def.lower_speed)).collect()
    }

    /// Evasion the slithering structural parts add.
    pub(crate) fn slither_evasion(&self) -> f32 {
        self.slithering().map(|p| p.accepted(p.def.lower_evasion)).sum()
    }

    fn slithering(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(|p| {
            !p.disabled
                && p.category() == Category::Structural
                && (p.def.lower_speed > 0.0 || p.def.lower_evasion > 0.0)
        })
    }

    /// Every head on the body, with its kind.
    pub fn heads_d2(&self) -> Vec<(PartId, &'static PartDef)> {
        self.parts.iter().filter(|p| p.category() == Category::Head).map(|p| (p.id, p.def)).collect()
    }

    /// The body's head regrowth rule (delay, count, cap) and the structural
    /// part new heads grow on: the one holding the extra, else the first
    /// structural part. None without the extra or a structural part.
    pub fn regrowth_d2(&self) -> Option<((u32, u32, u32), PartId)> {
        // Extras pass: stumps doused by fire (`ElementBane`) don't regrow.
        let (holder, rule) = self.parts.iter().find_map(|p| {
            p.working_effects().find_map(|e| match e {
                ExtraEffect::RegrowHeads { delay, count, cap } => Some((p.id, (delay, count, cap))),
                _ => None,
            })
        })?;
        let on = self
            .parent(holder)
            .filter(|h| h.category() == Category::Structural)
            .or_else(|| self.parts.iter().find(|p| p.category() == Category::Structural))?;
        Some((rule, on.id))
    }
}

#[cfg(test)]
mod tests {
    use crate::body::*;

    #[test]
    fn plain_torsos_do_not_slither() {
        let mut ids = IdGen::default();
        let b = human(&mut ids);
        assert!(b.slither_speeds().is_empty());
        assert_eq!(b.slither_evasion(), 0.0);
        let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
        assert!(super::slither_stats(torso).is_empty());
    }
}
