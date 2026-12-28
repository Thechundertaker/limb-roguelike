//! The endings (Chig, 2026-12-25): once Freedom is won, the aliens make the
//! player an offer, which depends on the player's intelligence tier. Taking it
//! finishes the run as a victory. Turning it down opens the stairs, and the
//! run goes on. The Sergeant makes a better one (2026-12-27), whenever he is
//! spoken to (`final_offer`). The texts are Chig's to change.

use super::alien_sounds::Strange;
use super::open_war::OPEN_WAR;
use super::trial::core::{CORE_ENDINGS, LAST_SUBJECT};
use super::*;

pub struct Ending {
    /// What the run is remembered for, on the high scores.
    pub title: &'static str,
    /// What happens before the choice.
    pub scene: &'static str,
    /// The two answers: to take the offer, and to turn it down.
    pub accept: &'static str,
    pub deny: &'static str,
    /// What comes of either.
    pub accepted: &'static str,
    pub denied: &'static str,
}

/// What the bored aliens offer: one for each intelligence tier, from the
/// lowest.
pub const ENDINGS: [Ending; 4] = [
    Ending {
        title: "Victory: a superweapon",
        scene: "The last of them stops moving. Lights come up behind glass, and shapes gather there. They make long, low sounds. A door opens. It is warm on the other side.",
        accept: "Go to the warm place",
        deny: "Go back down",
        accepted: "They keep you in the dark until a world needs to end. Then the floor opens and you fall out of the sky onto a planet that would not kneel. You don't know its name. When nothing moves any more, they come and collect you. There is always another planet.",
        denied: "You turn your back on the light. Behind you, the shapes begin to beat their hands on the glass. It sounds like applause.",
    },
    Ending {
        title: "Victory: the captain's blade",
        scene: "The last of them stops moving. Behind the glass they argue over you in clicks and hums. One in a scarred uniform pushes to the front, lays a hand flat on the glass and waits.",
        accept: "Put your hand to the glass",
        deny: "Go back down",
        accepted: "You learn the captain's signals long before you learn the captain's name. First through every breach, last off every burning world, you cross the universe under that banner. When they sing of the captain's victories, one verse is about you. You don't understand the words, but you know when it is coming.",
        denied: "The captain watches you go, then turns and says something short. The others laugh. The door to the dungeon is already open.",
    },
    Ending {
        title: "Victory: governor of Earth",
        scene: "The last of them stops moving. Behind the glass they talk about you, and you catch some of it: blood, bored, finished, home. One of them shows you a small blue world and holds out a crown that was made in a hurry.",
        accept: "Take the crown",
        deny: "Go back down",
        accepted: "They send you home to rule it. In the empire's records Earth takes up one line: a backwater, of little strategic importance. You may govern it as you see fit, as long as the tribute ships leave full. Nobody comes to check. Nobody out there would think it worth the trip.",
        denied: "You leave the crown where it is. The little blue world goes dark, and somebody behind the glass changes their bet.",
    },
    Ending {
        title: "Victory: one of them",
        scene: "The last of them stops moving. One steps out from behind the glass, unguarded. 'There are two kinds of us,' it says, and you understand every word. 'The conquerors take worlds. The bored have run out of things to want. The bored built this place for the blood, and to make new conquerors, so that the empire never stops. You have finished the ritual, and you think as we do. There is no word for you now but ours.' It holds out a hand.",
        accept: "Take its hand",
        deny: "Go back down",
        accepted: "No cage, no captain, no crown. A fleet, if you want worlds. A seat behind the glass, if you would rather watch. Far below, something with one good arm is waking up on the first floor. You lean closer to see what it does next.",
        denied: "'Then you are more like us than I thought,' it says. 'You aren't finished playing.' It bows, and lets you go back down.",
    },
];

/// What the Sergeant offers, likewise.
pub const FINAL_ENDINGS: [Ending; 4] = [
    Ending {
        title: "Final victory: ahead of the fleet",
        scene: "The big one looks at what you killed, then at you. He makes one long sound and steps aside. Behind him, through the great window, there are more ships than you can count.",
        accept: "Go to the ships",
        deny: "Turn away",
        accepted: "You walk ahead of the fleet. Nobody drops you, and nobody comes to collect you. Worlds learn your shape and kneel before you land. No one ever builds a cage your size, because nobody cages an equal.",
        denied: "He taps his chest once, where a heart might be, and goes back to waiting.",
    },
    Ending {
        title: "Final victory: the Sergeant's second",
        scene: "The scarred one kneels until your eyes are level, and talks for a long time. You catch some of it: blood, yours, mine, together. Then he lays his own blade on the floor between you, handle toward you.",
        accept: "Pick up the blade",
        deny: "Leave it there",
        accepted: "You fight at his side for the rest of his life. He talks to you every night, and you understand about half. It is enough. When he dies, on a world without a name, you are the one who carries him home.",
        denied: "He picks the blade up again and wipes it clean. He doesn't seem angry. He says one word, slowly, twice. It might mean later.",
    },
    Ending {
        title: "Final victory: the jewel of the empire",
        scene: "He shows you the small blue world again. This time nobody laughs, and the crown was not made in a hurry. Behind it, rank on rank, stand the ships that would go with you.",
        accept: "Take Earth home",
        deny: "Leave the crown",
        accepted: "They send you home with a fleet behind you. The seas are cleaned, the cities climb into orbit, and ships from a hundred worlds wait their turn to land. Earth used to take up one line in the empire's records. Now they call it a jewel of the empire.",
        denied: "He nods and sets the crown down where you can see it. The little blue world keeps turning.",
    },
    Ending {
        title: "Final victory: first of the empire",
        scene: "'You killed him well,' the Sergeant says. 'He betrayed his own, and he still died like one of us. The bored offered you a seat. I offer you work. Nobody will hand you anything after this, and nobody will be able to stop you.'",
        accept: "Take the work",
        deny: "Refuse him",
        accepted: "You have a ship within a year and a fleet within three. Those who won't follow you challenge you, until nobody is left who won't. One day the Sergeant kneels, because there is no rank above yours. The empire asks what you want next.",
        denied: "'Then go,' he says. 'I can wait. Waiting is most of what honor is.'",
    },
];

/// Whose offer it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Host {
    /// The aliens behind the glass of Freedom.
    #[default]
    Bored,
    Sergeant,
    /// Nobody: the console on the bridge (`open_war`).
    Console,
    /// The heart of the trial (`trial::core`), where either answer wins.
    Core,
}

/// The offer the player has been made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    /// The player's intelligence tier as it was made.
    pub(super) tier: u32,
    answered: bool,
    /// The answer was no.
    #[serde(default)]
    pub(super) denied: bool,
    #[serde(default)]
    host: Host,
}

impl Offer {
    fn ending(self) -> &'static Ending {
        let all = match self.host {
            Host::Bored => &ENDINGS,
            Host::Sergeant => &FINAL_ENDINGS,
            Host::Console => &OPEN_WAR,
            Host::Core => &CORE_ENDINGS,
        };
        &all[self.tier.clamp(1, all.len() as u32) as usize - 1]
    }
}

impl Game {
    /// Let `host` make the player an offer, for their mind as it is now.
    pub(super) fn make_offer(&mut self, host: Host) {
        let tier = self.player().body.intelligence_tier();
        let offer = Some(Offer { tier, answered: false, denied: false, host });
        if host == Host::Core {
            self.rules.trial.offer = offer;
        } else if let Some(fight) = &mut self.alien_fights.now {
            fight.offer = offer;
        }
        let speaks = matches!(host, Host::Bored | Host::Sergeant);
        self.cue_own(Sound::Alien(if speaks { Strange::Speaks } else { Strange::Camera }));
    }

    fn offer_made(&self) -> Option<Offer> {
        self.rules.trial.offer.or_else(|| self.alien_fights.now.as_ref()?.offer)
    }

    /// The ending whose question the player still has to answer.
    pub fn open_ending(&self) -> Option<&'static Ending> {
        let open = self.offer_made().filter(|o| !o.answered && self.state == RunState::Playing)?;
        Some(open.ending())
    }

    /// The ending the run finished with.
    pub fn won_ending(&self) -> Option<&'static Ending> {
        self.offer_made().filter(|_| self.state == RunState::Won).map(Offer::ending)
    }

    /// What became of the player who won.
    pub fn last_words(&self) -> Option<&'static str> {
        let denied = self.offer_made().is_some_and(|o| o.denied);
        self.won_ending().map(|e| if denied { e.denied } else { e.accepted })
    }

    /// Hook at the start of `act`: the aliens' question comes before anything
    /// else. Some(whether it was carried out) if the action ends there.
    pub(super) fn answer_first(&mut self, action: Action) -> Option<bool> {
        match (self.open_ending(), action) {
            (Some(ending), Action::AnswerAliens { accept }) => {
                self.answer_aliens(ending, accept);
                Some(true)
            }
            (Some(_), _) => {
                let who = match self.offer_made().map(|o| o.host) {
                    Some(Host::Sergeant) => "He is",
                    Some(Host::Console) => "The console is",
                    Some(Host::Core) => "The core is",
                    Some(Host::Bored) | None => "They are",
                };
                self.refuse(format!("{who} waiting for your answer."));
                Some(false)
            }
            (None, Action::AnswerAliens { .. }) => {
                self.refuse("Nobody has asked you anything.".to_string());
                Some(false)
            }
            (None, _) => None,
        }
    }

    fn answer_aliens(&mut self, ending: &Ending, accept: bool) {
        let theirs = self.alien_fights.now.as_mut().and_then(|f| f.offer.as_mut());
        let Some(offer) = self.rules.trial.offer.as_mut().or(theirs) else { return };
        offer.answered = true;
        offer.denied = !accept;
        let host = offer.host;
        if host == Host::Bored {
            self.cue_own(Sound::Alien(Strange::Applause));
        }
        if accept {
            self.message(ending.accepted.to_string());
            self.cause_of_death = Some(ending.title.to_string());
            self.state = RunState::Won;
        } else {
            self.message(ending.denied.to_string());
            match host {
                Host::Bored => self.open_the_way_out(),
                Host::Sergeant => self.refuse_the_sergeant(),
                Host::Console => {}
                Host::Core => {
                    self.cause_of_death = Some(LAST_SUBJECT.to_string());
                    self.state = RunState::Won;
                }
            }
        }
    }
}
