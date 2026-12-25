//! The four endings (Chig, 2026-12-25): once Freedom is won, the aliens make
//! the player an offer, which depends on the player's intelligence tier.
//! Taking it finishes the run as a victory. Turning it down opens the stairs,
//! and the run goes on without aliens. The texts are Chig's to change.

use super::alien_sounds::Strange;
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

/// One for each intelligence tier, from the lowest.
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

/// The aliens' offer at the end of Freedom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    /// The player's intelligence tier as the last alien died.
    tier: u32,
    answered: bool,
}

impl Offer {
    fn ending(self) -> &'static Ending {
        &ENDINGS[self.tier.clamp(1, ENDINGS.len() as u32) as usize - 1]
    }
}

impl Game {
    /// Let the aliens make their offer. The player, just healed, is as clever
    /// as they get.
    pub(super) fn make_offer(&mut self) {
        let tier = self.player().body.intelligence_tier();
        if let Some(fight) = &mut self.alien_fights.now {
            fight.offer = Some(Offer { tier, answered: false });
        }
        self.cue_own(Sound::Alien(Strange::Speaks));
    }

    fn offer_made(&self) -> Option<Offer> {
        self.alien_fights.now.as_ref()?.offer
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

    /// Hook at the start of `act`: the aliens' question comes before anything
    /// else. Some(whether it was carried out) if the action ends there.
    pub(super) fn answer_first(&mut self, action: Action) -> Option<bool> {
        match (self.open_ending(), action) {
            (Some(ending), Action::AnswerAliens { accept }) => {
                self.answer_aliens(ending, accept);
                Some(true)
            }
            (Some(_), _) => {
                self.refuse("They are waiting for your answer.".to_string());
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
        if let Some(offer) = self.alien_fights.now.as_mut().and_then(|f| f.offer.as_mut()) {
            offer.answered = true;
        }
        self.cue_own(Sound::Alien(Strange::Applause));
        if accept {
            self.message(ending.accepted.to_string());
            self.cause_of_death = Some(ending.title.to_string());
            self.state = RunState::Won;
        } else {
            self.message(ending.denied.to_string());
            self.open_the_way_out();
        }
    }
}
