//! The two alien fights (aliens handoff, 2026-12-25). Alien parts on the
//! player draw their makers: the next stairs after the third lead to The
//! proof, and after the sixth to Freedom (Chig). Each is a stop between two
//! numbered floors: one arena with some of the run's five aliens, and no
//! stairs until all of them are dead. Numbers marked GUESS are proposals
//! Chig has not confirmed.

use super::alien_sounds::Strange;
use super::alien_speech::Remark;
use super::endings::Offer;
use super::floors::guardian_budgets;
use super::*;
use crate::mapgen::alien_places::far_side;
use crate::status::StatusKind;

/// One of the two places the aliens fight the player in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stop {
    TheProof,
    Freedom,
}

impl Stop {
    /// In the order they come, whatever the player wears (GUESS).
    pub const ALL: [Stop; 2] = [Stop::TheProof, Stop::Freedom];

    pub fn theme(self) -> Theme {
        match self {
            Stop::TheProof => Theme::TheProof,
            Stop::Freedom => Theme::Freedom,
        }
    }

    pub fn of(theme: Theme) -> Option<Stop> {
        Stop::ALL.into_iter().find(|s| s.theme() == theme)
    }

    /// Alien parts grafted on the player that bring it on (Chig).
    pub fn parts_needed(self) -> usize {
        match self {
            Stop::TheProof => 3,
            Stop::Freedom => 6,
        }
    }

    /// Which of the run's aliens wait there: two, then the other three (Chig).
    pub fn aliens(self) -> std::ops::Range<usize> {
        match self {
            Stop::TheProof => 0..2,
            Stop::Freedom => 2..5,
        }
    }

    /// What its aliens are worth together, in budgets of the floor's mutant
    /// guardian. GUESS, from `sim_aliens` (docs/balance/aliens.md).
    fn budget_mult(self) -> f32 {
        match self {
            Stop::TheProof => 2.0,
            Stop::Freedom => 3.5,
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
    /// Which stops of `Stop::ALL` the player has been to.
    pub been_to: [bool; 2],
    /// The stop the player is at.
    pub now: Option<AlienFight>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AlienFight {
    pub stop: Stop,
    /// The ids of those of its aliens that live.
    pub aliens: Vec<u32>,
    /// Whether one of them has seen the player yet.
    seen: bool,
    /// Where the stairs will be.
    stairs: (i32, i32),
    /// Whether all of them are dead.
    pub over: bool,
    /// What they offer the winner of Freedom.
    #[serde(default)]
    pub offer: Option<Offer>,
}

impl Game {
    // ---- At the stairs ----

    /// The stop the next stairs lead to, if any. The stairs out of a stop
    /// always lead to a numbered floor, so two never come in a row (GUESS).
    pub fn next_stop(&self) -> Option<Stop> {
        let fights = &self.alien_fights;
        if self.arena || self.tutorial.is_some() || fights.now.is_some() {
            return None;
        }
        let next = Stop::ALL.into_iter().zip(fights.been_to).find(|(_, been)| !been)?.0;
        (fights.most_parts >= next.parts_needed()).then_some(next)
    }

    /// The look of the last numbered floor: the choice at the stairs goes by
    /// it, so a stop doesn't change what is on offer.
    pub(super) fn numbered_theme(&self) -> Theme {
        let last = self.themes_taken.last().map(|(_, theme)| *theme);
        last.filter(|_| self.alien_fights.now.is_some()).unwrap_or(self.theme)
    }

    /// Hook in `player_act`: remember how many alien parts the player has
    /// had grafted, and say so when one more would bring the aliens.
    pub(super) fn count_alien_parts(&mut self) {
        if self.arena || self.tutorial.is_some() {
            return;
        }
        let worn = self.player().body.parts.iter().filter(|p| p.is_alien()).count();
        let before = self.alien_fights.most_parts;
        if worn <= before {
            return;
        }
        self.alien_fights.most_parts = worn;
        if Stop::ALL.iter().any(|s| (before + 1..=worn).contains(&(s.parts_needed() - 1))) {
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
        let which = stop.aliens();
        let budget = stop.budget_mult() * guardian_budgets(self.depth).0 / which.len() as f32;
        let places = far_side(&self.rooms[0], self.arrival, which.len());
        let aliens = which.zip(places).filter_map(|(i, at)| self.add_alien(i, budget, at)).collect();
        self.alien_fights.been_to[stop as usize] = true;
        self.alien_fights.now = Some(AlienFight { stop, aliens, seen: false, stairs, over: false, offer: None });
    }

    // ---- The fight ----

    /// Whether aliens still have to die before there is a way out.
    pub fn aliens_live(&self) -> bool {
        self.alien_fights.now.as_ref().is_some_and(|f| !f.over)
    }

    /// Whether this is one of the aliens of the fight under way: they always
    /// go for the player.
    pub(super) fn hunts_for_the_ritual(&self, id: u32) -> bool {
        self.alien_fights.now.as_ref().is_some_and(|f| !f.over && f.aliens.contains(&id))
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
    /// whole again (Chig), and the stairs open. In Freedom that waits for the
    /// player's answer to the aliens.
    fn win_alien_fight(&mut self) {
        let Some(fight) = &mut self.alien_fights.now else { return };
        fight.over = true;
        let stop = fight.stop;
        self.actors.retain(|a| a.is_player() || !a.rules.alien.sides_with_aliens);
        self.refresh_grips();
        self.heal_player_fully();
        let was = std::mem::replace(&mut self.mute, false);
        self.message("The last of them is dead, and every wound you have closes.".to_string());
        self.mute = was;
        match stop {
            Stop::TheProof => self.open_the_way_out(),
            Stop::Freedom => self.make_offer(),
        }
        self.update_fov();
    }

    /// Open the stairs out of a stop.
    pub(super) fn open_the_way_out(&mut self) {
        let Some(at) = self.alien_fights.now.as_ref().map(|f| f.stairs) else { return };
        self.map.set(at.0, at.1, Tile::Stairs);
        self.stairs = Some(at);
        self.stairs_room = Some(0);
        self.message("Stairs open in the middle of the floor.".to_string());
        self.cue_own(Sound::Place(Place::StairsOpen));
        self.update_fov();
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
