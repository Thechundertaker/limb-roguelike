//! The machines that work under the trial (`theme::TrialFloor`). They are no
//! species: no roster row, no part list and no group (as with the aliens), and
//! nothing else ever meets them. Each is put together from constructs' parts
//! and mutated up to the strength its floor asks for, under a name of its own.
//! Bodies and names are Claude's, budgets a GUESS of whoever calls them.

use super::oddities_b3::*;
use crate::body::{Body, IdGen, LimbPos::*};
use crate::creatures::parts::assemble;
use crate::game::Species;
use crate::mutate::{self, Kind, Role};
use crate::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrialMachine {
    /// Four arms to carry with: it wants the stock back.
    Porter,
    /// Low, on wheels, with brooms where others have fists.
    Sweeper,
    /// An eye on two legs, with a sword: it comes when a camera calls.
    CameraGuard,
}

impl TrialMachine {
    #[cfg(test)]
    pub const ALL: [TrialMachine; 3] = [TrialMachine::Porter, TrialMachine::Sweeper, TrialMachine::CameraGuard];

    pub fn name(self) -> &'static str {
        match self {
            TrialMachine::Porter => "porter",
            TrialMachine::Sweeper => "sweeper",
            TrialMachine::CameraGuard => "camera guard",
        }
    }

    /// The construct whose ways it has: its temperament and its family.
    fn make(self) -> Species {
        match self {
            TrialMachine::Porter => Species::BrassAutomaton,
            TrialMachine::Sweeper => Species::AnimatedBroom,
            TrialMachine::CameraGuard => Species::ClockworkKnight,
        }
    }

    fn body(self, ids: &mut IdGen) -> Body {
        let arm = (&BRASS_ARM, Some(&BRASS_HAND), Upper);
        let leg = (&BRASS_LEG, Some(&BRASS_FOOT), Lower);
        let wheel = (&CATAPULT_WHEEL, None, Lower);
        let bristles = (&BROOM_BRISTLE_LEG, None, Lower);
        match self {
            TrialMachine::Porter => assemble(
                ids,
                &BRASS_AUTOMATON_HEAD,
                &BRASS_AUTOMATON_TORSO,
                &[arm, arm, arm, arm, leg, leg],
                &[(&BRASS_PLATING, 1)],
            ),
            TrialMachine::CameraGuard => assemble(
                ids,
                &BRASS_AUTOMATON_HEAD,
                &TIN_SOLDIER_BODY,
                &[(&KNIGHT_ARM, Some(&KNIGHT_SWORD_HAND), Upper), arm, leg, leg],
                &[(&BRAZEN_EYES, 0)],
            ),
            TrialMachine::Sweeper => assemble(
                ids,
                &TIN_SOLDIER_HEAD,
                &BRASS_AUTOMATON_TORSO,
                &[wheel, wheel, bristles, bristles],
                &[(&BROOM_BRISTLES, 1)],
            ),
        }
    }

    /// One worth about `budget` points.
    pub fn kind(self, role: Role, budget: f32, rng: &mut Rng) -> Kind {
        let body = self.body(&mut IdGen::default());
        mutate::built_kind(self.make(), self.name(), body, role, budget, rng)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn machines_reach_their_budget_and_keep_their_name() {
        for m in TrialMachine::ALL {
            for seed in 0..20 {
                let budget = 60.0 + 20.0 * seed as f32;
                let kind = m.kind(Role::Medium, budget, &mut Rng::new(seed));
                let what = format!("{} at {budget}: {}", m.name(), kind.points);
                assert!((0.7 * budget..1.2 * budget).contains(&kind.points), "{what}");
                assert_eq!((kind.name, kind.role), (m.name(), Role::Medium), "{what}");
                assert!(kind.proto.is_alive() && kind.proto.speed() > 0, "{what}");
            }
        }
    }

    #[test]
    fn no_roster_row_has_their_names() {
        for m in TrialMachine::ALL {
            assert!(Species::ALL.iter().all(|s| s.name() != m.name()), "{}", m.name());
        }
    }
}
