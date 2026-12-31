//! The Core, the last floor under the trial (Chig, 2026-12-28): one white room
//! round the heart of it all. It defends itself with the best subject it has
//! on record: a copy of the player's body as it was when they came down here,
//! with what it wore and held. Nothing of the copy can be taken. Once it is
//! dead the player fuses with the core or dies, and either wins the run.
//! The scenes and the words of the choice are a GUESS, the rest is Chig's.

use super::super::endings::{Ending, Host};
use super::super::*;
use crate::mapgen::alien_places::far_side;
use crate::theme::TrialFloor;

/// What the copy is called.
pub(in crate::game) const COPY: &str = "double";
const FUSE: &str = "Fuse with the core";
const DIE: &str = "Let go, and die";
/// What the run is remembered for if the player dies here by choice, and the
/// last words.
pub const LAST_SUBJECT: &str = "Victory: the last subject";
const LET_GO: &str = "You sit down against the core and let go. As you fade, its light goes out with you.";

/// The choice at the core, one for each intelligence tier from the lowest.
/// `accepted` closes the run after the cutscene (`ui::cutscene`).
pub const CORE_ENDINGS: [Ending; 4] = [
    Ending {
        title: "Victory: the trial that ate an empire",
        scene: "The double collapses and vanishes. Ahead, the big warm shape at the room's centre opens a fraction, carrying the scent of everything that ever lived down here.",
        accept: FUSE,
        deny: DIE,
        accepted: "One by one, worlds go dark and silent, and the trial carves another floor. It is still hungry.",
        denied: LET_GO,
    },
    Ending {
        title: "Victory: the grey tide",
        scene: "The double comes apart like soaked paper. Nothing stands between you and the heart of the trial now. It turns toward you and waits, as though you hold the answers.",
        accept: FUSE,
        deny: DIE,
        accepted: "A vast stretch of the sky is you now. You still want more, though you've forgotten what the question ever was.",
        denied: LET_GO,
    },
    Ending {
        title: "Victory: Earth's guardian",
        scene: "The copy looks startled as it falls, wearing the face you must have worn at the start. The core has no one stronger left to throw at you. It opens. You could plunge your hands inside, or stop right here and end it with yourself.",
        accept: FUSE,
        deny: DIE,
        accepted: "In the end, the ships turn around. On a quiet beach, a child picks up a shell and presses it to an ear. You say hello.",
        denied: LET_GO,
    },
    Ending {
        title: "Victory: everything after",
        scene: "You anticipated every move it made, and it knew yours too, right up to the moment the core copied you. That sliver of time made the difference. No defences remain; what waits ahead is a space cut exactly to your shape.",
        accept: FUSE,
        deny: DIE,
        accepted: "You have never been this vast, or this completely free. You haven't decided what comes next. There is no hurry.",
        denied: LET_GO,
    },
];

/// How often the copy closes all its wounds, as the player does with mulch,
/// and how hurt its trunk or a head has to be for it. GUESS: without, none
/// of the bots that got there lost to it (`run_sim::trial`).
const MENDS: u32 = 3;
const MENDS_BELOW: f32 = 0.5;
const IT_MENDS: &str = "The double packs mulch over its wounds just like you do, and the flesh knits shut.";

/// The copy, while it lives.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Copy {
    id: u32,
    /// What it wears and holds, by id: it goes as the copy does.
    gear: Vec<PartId>,
    /// How often it can still close its wounds.
    mends: u32,
}

impl Game {
    /// Hook in `enter_floor_as`: the trial puts its best subject on record as
    /// they set foot under it.
    pub(in crate::game) fn put_on_record(&mut self) {
        if self.under_the_trial().is_none() {
            self.rules.trial.subject = Some(self.player().body.clone());
        }
    }

    /// The copy at the far end, and nothing else. No stairs lead on.
    pub(super) fn fill_core(&mut self) {
        self.kinds.clear();
        self.stairs = None;
        self.stairs_room = None;
        // Under `--theme=` there may be nobody on record.
        let subject = self.rules.trial.subject.clone().unwrap_or_else(|| self.player().body.clone());
        let body = subject.doubled(&mut self.ids);
        let gear = body.all_gear().map(|(g, _)| g.id).collect();
        let Some(at) = far_side(&self.rooms[0], self.arrival, 1).first().copied() else { return };
        let id = self.place_creature(None, body, Vec::new(), at);
        let look = self.player().glyph();
        if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
            a.label = Some(COPY);
            a.look = Some((look, true));
            a.mind.fixed = Some(Temperament::Aggressive);
            a.mind.room = Some(0);
            a.rules.copy = true;
            // A mimic's body: it comes as the player, not as something to pick up.
            a.rules.b2.disguise = None;
        }
        self.rules.trial.floor.copy = Some(Copy { id, gear, mends: MENDS });
    }

    /// Whether the core still has somebody to send.
    pub fn copy_lives(&self) -> bool {
        self.rules.trial.floor.copy.is_some()
    }

    /// Whether this is the player's copy.
    pub(in crate::game) fn copy_is(&self, id: u32) -> bool {
        self.the_copy() == Some(id)
    }

    pub(in crate::game) fn the_copy(&self) -> Option<u32> {
        self.rules.trial.floor.copy.as_ref().map(|c| c.id)
    }

    pub(super) fn core_tick(&mut self) {
        let Some(copy) = self.rules.trial.floor.copy.clone() else { return };
        self.floor_gear.retain(|(_, g)| !copy.gear.contains(&g.id));
        let rises = self.rules.rl3.risers.iter().any(|r| r.actor.id == copy.id);
        if self.index_of(copy.id).is_none() && !rises {
            self.rules.trial.floor.copy = None;
            self.make_offer(Host::Core);
        }
        self.copy_mends(copy);
    }

    /// The copy looks after itself before what keeps it alive gives out.
    fn copy_mends(&mut self, copy: Copy) {
        let Some(idx) = self.index_of(copy.id).filter(|_| copy.mends > 0) else { return };
        let vital = |p: &&body::Part| matches!(p.category(), Category::Head | Category::Structural);
        let low = |p: &body::Part| (p.hp as f32) < p.max_hp() as f32 * MENDS_BELOW;
        if !self.actors[idx].body.parts.iter().filter(vital).any(low) {
            return;
        }
        let body = &mut self.actors[idx].body;
        body.parts.iter_mut().for_each(|p| p.hp = p.max_hp());
        body.refresh_disabled();
        self.rules.trial.floor.copy = Some(Copy { mends: copy.mends - 1, ..copy });
        if self.player_sees(self.actors[idx].pos) {
            self.message(IT_MENDS.to_string());
        }
    }

    /// What the core is to the player.
    pub(super) fn core_note(&self) -> String {
        let note = if self.copy_lives() {
            "It still has one last subject to show you."
        } else {
            "It waits in silence for you."
        };
        format!("The heart of the trial. {note}")
    }

    /// The intelligence tier the player fused with the core at, if that is how
    /// the run was won.
    pub fn fused(&self) -> Option<u32> {
        let offer = self.rules.trial.offer.filter(|o| self.state == RunState::Won && !o.denied)?;
        Some(offer.tier)
    }
}

impl TrialFloor {
    /// Whether it is the last one.
    pub fn is_core(self) -> bool {
        self == TrialFloor::Core
    }
}
