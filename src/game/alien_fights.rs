//! The two alien fights (aliens handoff, 2026-12-25). Alien parts on the
//! player draw their makers: the next stairs after the third lead to The
//! proof, and after the sixth to Freedom (Chig). Each is a stop between two
//! numbered floors: one arena with some of the run's five aliens, and no
//! stairs until all of them are dead. The third stop, Final offer, has rules
//! of its own (`final_offer`). Numbers marked GUESS are proposals Chig has not
//! confirmed.

use super::alien_sounds::Strange;
use super::alien_speech::Remark;
use super::endings::{Host, Offer};
use super::final_offer::FinalOffer;
use super::floors::guardian_budgets;
use super::*;
use crate::mapgen::alien_places::far_side;
use crate::status::StatusKind;

/// One of the places the aliens fight the player in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stop {
    TheProof,
    Freedom,
    /// The conquerors' (`final_offer`).
    FinalOffer,
}

impl Stop {
    pub const ALL: [Stop; 3] = [Stop::TheProof, Stop::Freedom, Stop::FinalOffer];
    /// Those that alien parts alone bring on, in the order they come, whatever
    /// the player wears (GUESS).
    const FOR_PARTS: [Stop; 2] = [Stop::TheProof, Stop::Freedom];

    pub fn theme(self) -> Theme {
        match self {
            Stop::TheProof => Theme::TheProof,
            Stop::Freedom => Theme::Freedom,
            Stop::FinalOffer => Theme::FinalOffer,
        }
    }

    pub fn of(theme: Theme) -> Option<Stop> {
        Stop::ALL.into_iter().find(|s| s.theme() == theme)
    }

    /// Alien parts grafted on the player that bring it on (Chig).
    pub fn parts_needed(self) -> usize {
        match self {
            Stop::TheProof => 3,
            Stop::Freedom | Stop::FinalOffer => 6,
        }
    }

    /// Which of the run's five aliens wait there: two, then the other three
    /// (Chig). The conquerors are none of them.
    pub fn aliens(self) -> std::ops::Range<usize> {
        match self {
            Stop::TheProof => 0..2,
            Stop::Freedom => 2..5,
            Stop::FinalOffer => 0..0,
        }
    }

    /// What its aliens are worth together, in budgets of the floor's mutant
    /// guardian. GUESS, from `sim_aliens` (docs/balance/aliens.md).
    pub(super) fn budget_mult(self) -> f32 {
        match self {
            Stop::TheProof => 2.0,
            Stop::Freedom => 3.5,
            Stop::FinalOffer => 3.0,
        }
    }
}

/// How far the run is with the aliens.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct AlienFights {
    /// The most alien parts the player has had on their body at once: taking
    /// one off doesn't call a fight off (GUESS).
    pub most_parts: usize,
    /// Which stops of `Stop::FOR_PARTS` the player has been to.
    pub been_to: [bool; 2],
    /// The stop the player is at.
    pub now: Option<AlienFight>,
    pub last: FinalOffer,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AlienFight {
    pub stop: Stop,
    /// The ids of those of its aliens that live.
    pub aliens: Vec<u32>,
    /// Whether one of them has seen the player yet.
    seen: bool,
    /// Where the stairs will be.
    pub(super) stairs: (i32, i32),
    /// Whether all of them are dead.
    pub over: bool,
    /// What the aliens offer the winner of Freedom, or the Sergeant whoever
    /// speaks to him.
    #[serde(default)]
    pub offer: Option<Offer>,
}

impl AlienFight {
    /// Whoever `id` is has to die now before there is a way out.
    pub(super) fn take_on(&mut self, id: u32) {
        self.aliens = vec![id];
        self.over = false;
        self.seen = true;
    }
}

impl Game {
    // ---- At the stairs ----

    /// The stop the next stairs lead to, if any. The stairs out of a stop
    /// always lead to a numbered floor, so two never come in a row (GUESS).
    pub fn next_stop(&self) -> Option<Stop> {
        let fights = &self.alien_fights;
        if self.arena || self.tutorial.is_some() || fights.now.is_some() || self.under_the_trial().is_some() {
            return None;
        }
        match Stop::FOR_PARTS.into_iter().zip(fights.been_to).find(|(_, been)| !been) {
            Some((next, _)) => (fights.most_parts >= next.parts_needed()).then_some(next),
            None => self.final_offer_is_next().then_some(Stop::FinalOffer),
        }
    }

    /// The look of the last numbered floor: the choice at the stairs goes by
    /// it, so a stop doesn't change what is on offer.
    pub(super) fn numbered_theme(&self) -> Theme {
        let last = self.themes_taken.last().map(|(_, theme)| *theme);
        last.filter(|_| self.alien_fights.now.is_some()).unwrap_or(self.theme)
    }

    /// Alien parts on the player's body.
    pub(super) fn alien_parts_worn(&self) -> usize {
        self.player().body.parts.iter().filter(|p| p.is_alien()).count()
    }

    /// Hook in `player_act`: remember how many alien parts the player has
    /// had grafted, and say so when one more would bring the aliens.
    pub(super) fn count_alien_parts(&mut self) {
        if self.arena || self.tutorial.is_some() {
            return;
        }
        let worn = self.alien_parts_worn();
        let before = self.alien_fights.most_parts;
        if worn <= before {
            return;
        }
        self.alien_fights.most_parts = worn;
        if Stop::FOR_PARTS.iter().any(|s| (before + 1..=worn).contains(&(s.parts_needed() - 1))) {
            self.message("Something far away turns to look at you.".to_string());
            self.cue_own(Sound::Alien(Strange::Watched));
        }
    }

    // ---- Making the place ----

    /// Put the aliens in, and nothing else (GUESS). `stairs`: where the way
    /// down will be. It is bare floor until then.
    pub(super) fn fill_alien_place(&mut self, stop: Stop, stairs: (i32, i32)) {
        self.kinds.clear();
        self.special.clear();
        self.rules.hive_doors.clear();
        self.stairs = None;
        self.stairs_room = None;
        let aliens = match stop {
            Stop::FinalOffer => self.fill_bridge(),
            Stop::TheProof | Stop::Freedom => self.add_some_of_the_five(stop),
        };
        let over = aliens.is_empty();
        self.alien_fights.now = Some(AlienFight { stop, aliens, seen: false, stairs, over, offer: None });
        if over {
            // Back at the Sergeant's.
            self.lay_stairs(stairs);
            self.post_sergeant();
            if self.alien_fights.last.sergeant_dead {
                self.open_the_ship();
            }
        }
    }

    fn add_some_of_the_five(&mut self, stop: Stop) -> Vec<u32> {
        self.alien_fights.been_to[stop as usize] = true;
        let which = stop.aliens();
        let budget = stop.budget_mult() * guardian_budgets(self.depth).0 / which.len() as f32;
        let places = far_side(&self.rooms[0], self.arrival, which.len());
        which.zip(places).filter_map(|(i, at)| self.add_alien(i, budget, at)).collect()
    }

    // ---- The fight ----

    /// Whether aliens still have to die before there is a way out.
    pub fn aliens_live(&self) -> bool {
        self.alien_fights.now.as_ref().is_some_and(|f| !f.over)
    }

    /// Whether this is one of the aliens of the fight under way, or the
    /// player's copy (`trial::core`): they always go for the player.
    pub(super) fn hunts_for_the_ritual(&self, id: u32) -> bool {
        self.copy_is(id) || self.alien_fights.now.as_ref().is_some_and(|f| !f.over && f.aliens.contains(&id))
    }

    /// Hook in `player_act`: see who of the aliens is left, and end the fight
    /// if nobody is.
    pub(super) fn settle_alien_fight(&mut self) {
        let playing = self.state == RunState::Playing;
        let Some(fight) = self.alien_fights.now.as_mut().filter(|f| playing && !f.over) else { return };
        let (before, seen) = (fight.aliens.len(), fight.seen);
        fight.aliens.retain(|id| self.actors.iter().any(|a| a.id == *id));
        if fight.aliens.is_empty() {
            return self.win_alien_fight();
        }
        let lost_one = fight.aliens.len() < before;
        let aliens = fight.aliens.clone();
        let near = aliens.iter().filter_map(|id| self.index_of(*id)).find(|i| self.player_sees(self.actors[*i].pos));
        let Some(speaker) = near else { return };
        if let Some(fight) = &mut self.alien_fights.now {
            fight.seen = true;
        }
        if lost_one {
            self.alien_remarks(speaker, Remark::OneLess);
        } else if !seen {
            self.alien_remarks(speaker, Remark::Sees);
        }
    }

    /// The aliens are dead: what they shed dies with them, the player is
    /// whole again (Chig), and the stairs open. After Freedom and Final offer
    /// that waits for the player's answer.
    fn win_alien_fight(&mut self) {
        let Some(fight) = &mut self.alien_fights.now else { return };
        fight.over = true;
        let stop = fight.stop;
        self.actors.retain(|a| a.is_player() || !a.rules.alien.sides_with_aliens);
        self.refresh_grips();
        self.heal_player_fully();
        let was = std::mem::replace(&mut self.mute, false);
        // The Sergeant only fights once the prisoner is dead.
        let sergeant = stop == Stop::FinalOffer && self.alien_fights.last.prisoner_dead;
        let who = match stop {
            Stop::FinalOffer if sergeant => "The Sergeant",
            Stop::FinalOffer => "The condemned one",
            Stop::TheProof | Stop::Freedom => "The last of them",
        };
        self.message(format!("{who} is dead, and every wound you have closes."));
        self.mute = was;
        match stop {
            Stop::TheProof => self.open_the_way_out(),
            Stop::Freedom => self.make_offer(Host::Bored),
            Stop::FinalOffer if sergeant => self.bury_the_sergeant(),
            Stop::FinalOffer => self.meet_the_sergeant(),
        }
        self.update_fov();
    }

    /// Open the stairs out of a stop.
    pub(super) fn open_the_way_out(&mut self) {
        let Some(at) = self.alien_fights.now.as_ref().map(|f| f.stairs) else { return };
        self.lay_stairs(at);
        self.message("Stairs grind open in the centre of the floor.".to_string());
        self.cue_own(Sound::Place(Place::StairsOpen));
        self.update_fov();
    }

    fn lay_stairs(&mut self, at: (i32, i32)) {
        self.change_known_tile(at, Tile::Stairs);
        self.stairs = Some(at);
        self.stairs_room = Some(0);
    }

    /// Every part of the player to full HP, and nothing harmful left on them.
    fn heal_player_fully(&mut self) {
        let me = &mut self.actors[0];
        for p in &mut me.body.parts {
            p.hp = p.max_hp();
        }
        me.body.refresh_disabled();
        let harmful: Vec<StatusKind> = me.status.list.iter().map(|s| s.kind).filter(|k| k.harmful()).collect();
        for kind in harmful {
            me.status.remove(kind);
        }
        self.sync_numbed_part(0);
        self.read_alien_parts();
    }
}
