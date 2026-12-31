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
        scene: "The machine behind him never stopped humming, not even while you fought. It reeks of him.",
        accept: "Howl into it",
        deny: "Leave it alone",
        accepted: "The console hums at you, so you throw your head back and howl right into it. Every ship in the empire hears. They drop out of the dark to see what made that sound: first one, then a hundred. You're glad, because you're starving. They stop counting their dead long before you get your fill.",
        denied: "You sniff at the warm metal and pad away. It keeps humming.",
    },
    Ending {
        title: "Open war: every button",
        scene: "The console behind him bristles with lights. As you lean in, even more flicker awake.",
        accept: "Mash every button",
        deny: "Leave it alone",
        accepted: "You slam your hands across everything that glows. Beyond the viewport, the capital ships wheel round and open fire on each other. You have no idea which switch started it, so you keep slapping them. By the time anyone fights through to stop you, the empire has split in two, each half dead certain the other fired first.",
        denied: "You keep your hands to yourself. One by one, the lights blink back out.",
    },
    Ending {
        title: "Open war: Earth's answer",
        scene: "The console is still live. Most of it is gibberish, though one bank tracks worlds, another hails them, and buried near the bottom of a long index, a small blue globe is turning.",
        accept: "Open a channel home",
        deny: "Leave it alone",
        accepted: "You piece together just enough to beam a single packet home to that small blue world: where the fleet sleeps, how its hulls crack open, and how to kill what lives inside. The empire's records once gave Earth a single line. The war fills the rest of the book.",
        denied: "You let the list scroll past. The little blue world drifts out of view.",
    },
    Ending {
        title: "Open war: the challenge",
        scene: "From this console he spoke for the entire fleet, and the fleet is still listening. Nobody ever bothered locking it; nobody else had ever stood here alive.",
        accept: "Address the empire",
        deny: "Leave it alone",
        accepted: "You broadcast to all of them at once, in their own tongue. You tell them how the Sergeant fell, that he died well, and that you will grant the same death to anyone who still thinks a world can be owned. Honour binds every conqueror to answer. You drop into the captain's chair, swing the ship about to face the armada, and wait for the first challenger.",
        denied: "You keep your silence. Out in the dark, thousands of listeners keep waiting.",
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
