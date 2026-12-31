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
        scene: "The last fighter stops moving. Lights flare behind the wall, and tall silhouettes crowd close, humming low and steady. A heavy door slides open. Warm air spills out.",
        accept: "Step into the warmth",
        deny: "Turn back down",
        accepted: "They keep you curled in the dark until another world refuses to kneel. Then the bay drops open and you plummet through its sky. You never learn its name. Once nothing down there moves anymore, they haul you back aboard. There is always another world.",
        denied: "You turn your back on the light. Behind you, the silhouettes hammer open palms against the barrier. It sounds almost like applause.",
    },
    Ending {
        title: "Victory: the captain's blade",
        scene: "The last fighter drops. Above you, silhouettes argue in sharp clicks and low hums. One in a scarred uniform shoulders to the front, presses a flat palm to the partition, and waits.",
        accept: "Press your hand to theirs",
        deny: "Turn back down",
        accepted: "You memorise the captain's hand signals long before you ever grasp the captain's name. First through every breach, last off every burning rock, you cross the stars under that banner. Whenever they sing of the captain's conquests, one verse is yours. You still don't know the words, only the beat where you come in.",
        denied: "The captain watches you walk away, then tosses a sharp remark over one shoulder. The others bark with laughter. Ahead of you, the way back down is already open.",
    },
    Ending {
        title: "Victory: governor of Earth",
        scene: "The last of them falls. Behind the one-way glass they chatter over your body, and fragments slip through: blood, bored, finished, home. One lifts a projection of a small blue world and holds out a crown that looks hammered together in a rush.",
        accept: "Take the crown",
        deny: "Turn back down",
        accepted: "They drop you back on Earth to run it. In the empire's ledgers the planet gets a single line: a backwater of negligible value. You govern however you please, so long as the tribute ships lift off full. Nobody ever visits to check. Nobody out there thinks the trip is worth the fuel.",
        denied: "You leave the crown sitting where it is. The small blue world blinks out, and someone behind the glass quietly shifts a wager.",
    },
    Ending {
        title: "Victory: one of them",
        scene: "The last of them goes still. A lone figure walks out from behind the glass, unarmed and unguarded. 'There are two kinds of us,' it says, and every syllable lands clear as daylight. 'Conquerors take worlds. The bored ran out of things to want long ago. We built this pit for the spectacle, and to temper fresh conquerors so the empire never grows soft. You've seen the ritual through, and your mind matches ours. There's no word left for you now except our own.' It extends a hand.",
        accept: "Take its hand",
        deny: "Turn back down",
        accepted: "No cage, no captain, no tin crown. A fleet is yours if you crave conquest; a seat behind the glass if you'd rather watch. Far beneath your boots, something waking up on floor 1 flexes a single good arm. You lean forward to see what it tries next.",
        denied: "'More like us than I gave you credit for,' it says, almost smiling. 'You're not done playing.' It bows once and steps aside so you can descend.",
    },
];

/// What the Sergeant offers, likewise.
pub const FINAL_ENDINGS: [Ending; 4] = [
    Ending {
        title: "Final victory: ahead of the fleet",
        scene: "The huge one stares down at what you killed, then up at you. He lets out one deep, rumbling note and steps aside. Beyond him, filling the great viewport, hang more warships than you have numbers for.",
        accept: "Walk toward the fleet",
        deny: "Turn away",
        accepted: "You stride out ahead of the armada. Nobody drops you from orbit, and nobody reels you back in. Worlds learn your silhouette and kneel before your boots touch soil. Nobody ever builds a cage to fit you, because nobody cages an equal.",
        denied: "He strikes his chest once, over whatever passes for a heart, and returns to his watch.",
    },
    Ending {
        title: "Final victory: the Sergeant's second",
        scene: "The scarred one drops to one knee until your eyes meet and speaks for a long time. You catch only scraps: blood, yours, mine, together. Then he sets his own blade between you, hilt pointed your way.",
        accept: "Pick up the blade",
        deny: "Leave it on the deck",
        accepted: "You fight at his shoulder for the rest of his days. Every night he talks at length, and you follow maybe half of it. That turns out to be plenty. When he finally falls on a nameless world, you are the one who carries him home.",
        denied: "He lifts the blade, wipes it slow and clean, and doesn't look angry at all. He repeats one word twice. You think it might mean 'later'.",
    },
    Ending {
        title: "Final victory: the jewel of the empire",
        scene: "He brings up the little blue world again. Nobody laughs this time, and this crown wasn't thrown together in a hurry. Beyond the window, rank after rank, sit the ships ready to escort you home.",
        accept: "Take Earth home",
        deny: "Leave the crown",
        accepted: "You sail home with an armada at your back. The oceans run clear again, the cities climb into orbit, and traders from a hundred worlds queue for landing clearance. Earth used to merit one footnote in the empire's archives. Now they call it a jewel.",
        denied: "He nods and sets the crown down where you can still see it. The small blue world keeps slowly turning.",
    },
    Ending {
        title: "Final victory: first of the empire",
        scene: "'Clean kill,' the Sergeant says. 'He broke faith with his own, yet he still died like one of us. The bored offered you a spectator's chair; I'm offering you real work. Nothing will be handed to you from here on, and nothing will be able to hold you back.'",
        accept: "Take the work",
        deny: "Refuse him",
        accepted: "You command a ship within a year and a fleet within three. Everyone who balks at your orders challenges you, until nobody is left who dares. Eventually even the Sergeant drops to a knee, because there is no rank left above yours. The empire asks what you want next.",
        denied: "'Go, then,' he says. 'I know how to wait. Most of honour is just waiting anyway.'",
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
