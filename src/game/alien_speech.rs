//! What the aliens say (Chig: everything in their language, which only a tier
//! 4 mind reads): their cameras in The proof, and their remarks as they
//! fight. A remark is always true, so whoever can read it learns something:
//! which part is about to be struck, or that a blow found a core.

use super::alien_sounds::Strange;
use super::*;
use crate::subject_code::code;

/// What the cameras of The proof say, one each (Chig approved the lines).
const CAMERA_LINES: [&str; 5] = [
    "Subject {code}. Still standing. Adjust the odds.",
    "The conquerors want this one. The bored want it to last longer.",
    "Camera six is for the children. Keep it clean.",
    "If it wins, mend it and send it back down. The next part is better.",
    "Nobody wrote down the last subject's name.",
];
/// Turns before the same alien speaks again. GUESS.
const QUIET_TURNS: u64 = 6;

/// What an alien remarks on. The words are a GUESS.
pub(super) enum Remark {
    /// It sees the player for the first time.
    Sees,
    /// It is about to strike this part of the player's.
    AimsAt(PartId),
    /// Its core was hurt.
    CoreHurt,
    /// Another alien of the fight died.
    OneLess,
}

impl Game {
    /// What the camera at `pos` says to whoever looks at it.
    pub(super) fn camera_note(&self, pos: (i32, i32)) -> Option<String> {
        let which = self.map.tiles_of(Tile::Camera).iter().position(|t| *t == pos)?;
        let line = CAMERA_LINES[which % CAMERA_LINES.len()].replace("{code}", &code(self.seed));
        Some(format!("\"{}\"", self.in_alien_script(&line)))
    }

    /// The player walks into a camera and reads it, which is free. False if
    /// there is none at `pos`.
    pub(super) fn read_camera(&mut self, pos: (i32, i32)) -> bool {
        if self.map.tile(pos.0, pos.1) != Tile::Camera {
            return false;
        }
        let line = self.step_refusal(pos);
        self.message(line);
        self.cue_own(Sound::Alien(Strange::Camera));
        true
    }

    /// Let an alien remark on something, unless it spoke a moment ago. Does
    /// nothing for anyone who is no alien.
    pub(super) fn alien_remarks(&mut self, idx: usize, on: Remark) {
        let Some(a) = self.actors.get(idx).filter(|a| a.rules.alien.is_alien()) else { return };
        let quiet = a.rules.alien.spoke.is_some_and(|t| self.player_turns < t + QUIET_TURNS);
        if quiet {
            return;
        }
        let part = |id| self.actors[0].body.part(id).map(|p| p.def.name);
        let line = match on {
            Remark::Sees if self.at_final_offer() => "You killed the bored ones. Good. Now earn this.".to_string(),
            Remark::Sees => "There. Ours, by the smell of it.".to_string(),
            Remark::AimsAt(id) => match part(id) {
                Some(name) => format!("Watch the {name}. It comes off next."),
                None => return,
            },
            Remark::CoreHurt => "Not there! Everything I am is in there!".to_string(),
            Remark::OneLess => "One less to share the last blow with.".to_string(),
        };
        let line = self.in_alien_script(&line);
        self.actors[idx].rules.alien.spoke = Some(self.player_turns);
        self.message(format!("The {} says: \"{line}\"", self.actors[idx].name()));
        self.cue_speech(idx);
    }
}
