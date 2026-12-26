//! What aliens and their parts sound like, noted like every other sound
//! (`cues`). Their voice is one of their own, since they are in no creature
//! group. Which moments have a sound is a GUESS, all of it.

use super::cues::Moment;
use super::*;

/// What is heard of the aliens besides their cries (`Sound::AlienVoice`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Strange {
    /// One says something, whether or not the player can read it.
    Speaks,
    /// A blow finds a core, and the whole body shudders.
    Shudders,
    /// What is left of an alien or of its parts.
    Dissolves,
    /// An alien part shoots.
    Ray,
    /// An alien part bursts (the reactor chest).
    Reactor,
    /// Through a wall (the phase leg).
    WallStep,
    /// One alien part more, and they come for the player.
    Watched,
    /// The player reads a camera.
    Camera,
    /// The player arrives at one of the aliens' places.
    Hatch,
    /// Hands on the glass, once the player has answered the aliens' offer.
    Applause,
    /// The same, from far above: a boss died.
    FarApplause,
}

impl Game {
    /// The alien at `idx` says something: heard like a cry, so not on top of
    /// one in the same turn.
    pub(super) fn cue_speech(&mut self, idx: usize) {
        let size = self.actors[idx].shown_body().size_class();
        self.cue_voice_as(idx, size, Sound::Alien(Strange::Speaks));
    }

    /// The part of the actor at `idx` does something only alien parts have a
    /// sound for.
    pub(super) fn cue_alien_part(&mut self, idx: usize, part: PartId, sound: Strange) {
        if self.actors[idx].body.part(part).is_some_and(Part::is_alien) {
            self.cue_at(idx, Sound::Alien(sound));
        }
    }

    /// The voice of the actor at `idx` if it is an alien.
    pub(super) fn alien_voice(&self, idx: usize, moment: Moment) -> Option<Sound> {
        self.actors[idx].rules.alien.is_alien().then_some(Sound::AlienVoice(moment))
    }
}
