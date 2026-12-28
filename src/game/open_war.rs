//! The console on the conquerors' bridge, and the endings it leads to (Chig,
//! 2026-12-27): once nobody is left to stand in the way, walking into it asks
//! a question like those of the other endings (`endings`). Leaving it alone
//! costs nothing. The accepted texts are Chig's to change; scenes and
//! refusals are a GUESS.

use super::endings::{Ending, Host};
use super::*;

/// One for each intelligence tier, from the lowest.
pub const OPEN_WAR: [Ending; 4] = [
    Ending {
        title: "Open war: the howl",
        scene: "The thing behind him never stopped humming, not even while you fought. It smells of him.",
        accept: "Howl at it",
        deny: "Leave it alone",
        accepted: "The thing behind him hums, so you howl at it. Every ship in the empire hears you. They come to see what made that sound, first one, then a hundred, and you are glad, because you were hungry. They stop counting their dead before you do.",
        denied: "You sniff at it and walk away. It goes on humming.",
    },
    Ending {
        title: "Open war: every button",
        scene: "The thing behind him is all lights. When you lean closer, more of them come on.",
        accept: "Press all of it",
        deny: "Leave it alone",
        accepted: "You press everything that lights up. Outside, the big ships begin to shoot at each other. You don't know which button did it, so you keep pressing. By the time somebody comes to stop you there are two empires, and each of them is sure the other started it.",
        denied: "You keep your hands to yourself. The lights go out one by one.",
    },
    Ending {
        title: "Open war: Earth's answer",
        scene: "The console is still awake. Most of it means nothing to you, but this part finds worlds, that part speaks to them, and near the end of a long list turns a small blue one.",
        accept: "Open a channel home",
        deny: "Leave it alone",
        accepted: "You work out enough to send one message to one small blue world: where the fleet sleeps, how its ships open, and how to kill what is inside. The empire's records gave Earth one line. The war takes up the rest of the book.",
        denied: "You let the list run on. The small blue world slides out of sight.",
    },
    Ending {
        title: "Open war: the challenge",
        scene: "From this console he spoke for the fleet, and the fleet still listens. Nobody thought to lock it. Nobody ever stood here without him.",
        accept: "Address the empire",
        deny: "Leave it alone",
        accepted: "You speak to all of them at once, in their own words. You tell them how the Sergeant died, and that he died well, and that you will do the same for anyone who thinks a world can be owned. By their honor every conqueror has to answer. You take the captain's chair, turn the ship to face them, and wait for the first.",
        denied: "You say nothing. Out there, thousands of them go on listening.",
    },
];

impl Game {
    /// Whether the console answers whoever walks into it. While the Sergeant
    /// lives it is only part of the room.
    pub(super) fn console_answers(&self) -> bool {
        self.at_final_offer() && self.alien_fights.last.sergeant_dead
    }

    /// What the console at the great window is to the player.
    pub(super) fn console_note(&self) -> String {
        let note = if self.console_answers() { "Walk into it to use it." } else { "It hums to itself." };
        note.to_string()
    }

    /// Hook in `act`: walking into the console asks its question, which takes
    /// no time.
    pub(super) fn try_console(&mut self, action: Action) -> bool {
        let Action::Move(dx, dy) = action else { return false };
        let me = self.player().pos;
        let used = self.console_answers() && self.map.tile(me.0 + dx, me.1 + dy) == Tile::Console;
        if used {
            self.make_offer(Host::Console);
        }
        used
    }
}
