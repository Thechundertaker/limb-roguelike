//! Final offer (Chig, 2026-12-27): whoever turned the aliens of Freedom down
//! and then beat two bosses in a row on floors fed to the full is asked again,
//! by the conquerors this time. It is a stop like the other two
//! (`alien_fights`): the bridge of a warship, where a condemned conqueror has
//! to be fought. Then the Sergeant walks in and waits. Walking up to him
//! starts his offer (`endings`), and whoever turns it down is given his
//! summons, which leads back to him from any open stairs. Numbers marked
//! GUESS are proposals Chig has not confirmed.

use super::alien_fights::Stop;
use super::alien_sounds::Strange;
use super::boss_floor::Phase;
use super::endings::Host;
use super::feeding::MAX_FED;
use super::floors::guardian_budgets;
use super::*;
use crate::creatures::conqueror_builder::Conqueror;
use crate::mapgen::alien_places::{by_the_window, far_side};

/// Bosses in a row, on floors fed to the full, that bring it on (Chig).
const FED_BOSSES: u32 = 2;
/// What the Sergeant is worth, in budgets of the floor's mutant guardian.
/// GUESS, from `sim_aliens` (docs/balance/aliens.md).
pub const SERGEANT_BUDGET: f32 = 4.0;
/// What the Sergeant is called, whatever the player's mind.
pub(super) const SERGEANT: &str = "Sergeant";

/// The item that leads back to the Sergeant. Its name and text are always in
/// plain words (Chig). It is no `Gear`: it takes no room, and nothing can
/// throw, drop, steal or destroy it.
pub const SUMMONS: &str = "the Sergeant's summons";
pub const SUMMONS_TEXT: &str = "The Sergeant's summons. Use it on open stairs to go back to him.";

/// How far the run is with the conquerors.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FinalOffer {
    /// Bosses beaten in a row on floors fed to the full, since Freedom.
    fed_bosses: u32,
    /// The player has been there.
    pub been_to: bool,
    /// The prisoner is dead.
    pub prisoner_dead: bool,
    /// The player has turned the Sergeant down.
    pub refused: bool,
    /// The player carries his summons.
    pub summons: bool,
    /// He is dead, and his bridge stands empty.
    pub sergeant_dead: bool,
}

impl Actor {
    /// Whether it is the Sergeant, waiting to be spoken to: he fights nobody
    /// and takes no turns (`run_ticks`), and nothing that isn't meant for him reaches him.
    pub fn at_ease(&self) -> bool {
        self.rules.alien.at_ease
    }
}

impl Game {
    // ---- The way in ----

    /// Hook in `check_boss_dead`: count the bosses that bring Final offer on.
    /// Only those after Freedom do, which nobody leaves without turning its
    /// offer down.
    pub(super) fn count_fed_boss(&mut self) {
        if !self.alien_fights.been_to[Stop::Freedom as usize] || self.alien_fights.last.been_to {
            return;
        }
        let count = &mut self.alien_fights.last.fed_bosses;
        *count = if self.fed == MAX_FED { *count + 1 } else { 0 };
        if *count == 1 {
            self.message("Something far away stops laughing.".to_string());
        }
    }

    /// Whether the stairs of this boss floor lead to Final offer. The alien
    /// parts have to be on the player as they leave (GUESS).
    pub(super) fn final_offer_is_next(&self) -> bool {
        let last = &self.alien_fights.last;
        let boss_beaten = self.boss.as_ref().is_some_and(|b| b.phase == Phase::Over);
        boss_beaten
            && !last.been_to
            && last.fed_bosses >= FED_BOSSES
            && self.alien_parts_worn() >= Stop::FinalOffer.parts_needed()
    }

    // ---- The bridge ----

    /// Whether the player is on the conquerors' bridge.
    pub(super) fn at_final_offer(&self) -> bool {
        self.alien_fights.now.as_ref().is_some_and(|f| f.stop == Stop::FinalOffer)
    }

    /// Hook in `fill_alien_place`: the prisoner at the far end, or on a return
    /// just the Sergeant and open stairs. Gives who has to die.
    pub(super) fn fill_bridge(&mut self) -> Vec<u32> {
        self.alien_fights.last.been_to = true;
        if self.alien_fights.last.prisoner_dead {
            return Vec::new();
        }
        let budget = Stop::FinalOffer.budget_mult() * guardian_budgets(self.depth).0;
        let at = far_side(&self.rooms[0], self.arrival, 1);
        at.into_iter().filter_map(|at| self.add_conqueror(Conqueror::Prisoner, budget, at)).collect()
    }

    /// Hook in `win_alien_fight`: the prisoner is dead, and the Sergeant comes.
    pub(super) fn meet_the_sergeant(&mut self) {
        self.alien_fights.last.prisoner_dead = true;
        self.post_sergeant();
        self.message("Another one walks in, alone, and stops at the great window. He is waiting for you.".to_string());
        self.cue_own(Sound::Alien(Strange::Hatch));
    }

    /// Put the Sergeant at the window, waiting, if he lives.
    pub(super) fn post_sergeant(&mut self) {
        if self.alien_fights.last.sergeant_dead {
            return;
        }
        let stairs = self.alien_fights.now.as_ref().map(|f| f.stairs);
        let free = |t: &(i32, i32)| self.map.is_walkable(t.0, t.1) && !self.occupied(*t) && Some(*t) != stairs;
        let Some(at) = by_the_window(&self.rooms[0], free) else { return };
        let budget = SERGEANT_BUDGET * guardian_budgets(self.depth).0;
        let id = self.add_conqueror(Conqueror::Sergeant, budget, at);
        if let Some(a) = self.actors.iter_mut().find(|a| Some(a.id) == id) {
            a.rules.alien.at_ease = true;
            a.label = Some(SERGEANT);
            a.body.parts.iter_mut().for_each(|p| p.hp = p.max_hp()); // his gear may have raised it
        }
    }

    // ---- Talking to him ----

    /// Let the Sergeant make his offer, if `id` is him. He sizes the player up
    /// afresh each time (Chig).
    fn hail(&mut self, id: u32) -> bool {
        let met = self.state == RunState::Playing && self.actor(id).is_some_and(Actor::at_ease);
        if met {
            self.make_offer(Host::Sergeant);
        }
        met
    }

    /// `hail` for whoever turns to him in some other way than walking up.
    /// Once he has been turned down that does nothing.
    pub fn hail_first(&mut self, id: u32) -> bool {
        !self.alien_fights.last.refused && self.hail(id)
    }

    /// Hook in `act`: walking into the Sergeant starts his offer, and so does
    /// anything done to him before he has been turned down once (Chig). It
    /// takes no time.
    pub(super) fn hail_by(&mut self, action: Action) -> bool {
        let me = self.player().pos;
        match action {
            Action::Move(dx, dy) => {
                let there = self.actor_at((me.0 + dx, me.1 + dy)).map(|a| a.id);
                there.is_some_and(|id| self.hail(id))
            }
            Action::Attack { target, .. } | Action::Shoot { target, .. } => self.hail_first(target),
            _ => false,
        }
    }

    // ---- Fighting him ----

    /// Hook in `act`: a blow or a shot meant for the Sergeant reaches him, now
    /// that he has been turned down (Chig; `hail_by` comes first). Gives his
    /// id, for `fight_the_sergeant`, or `stand_easy` if nothing came of it.
    pub(super) fn provoke_by(&mut self, action: Action) -> Option<u32> {
        let (Action::Attack { target, .. } | Action::Shoot { target, .. }) = action else { return None };
        let him = self.actors.iter_mut().find(|a| a.id == target && a.at_ease())?;
        him.rules.alien.at_ease = false;
        Some(target)
    }

    /// The blow never came: he goes on waiting.
    pub(super) fn stand_easy(&mut self, id: u32) {
        if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
            a.rules.alien.at_ease = true;
        }
    }

    /// He fights, and there is no way out until one of you is dead (Chig).
    pub(super) fn fight_the_sergeant(&mut self, id: u32) {
        let Some(fight) = &mut self.alien_fights.now else { return };
        fight.take_on(id);
        if let Some(at) = self.stairs.take() {
            self.map.set(at.0, at.1, Tile::Floor);
        }
        self.stairs_room = None;
        self.message("The Sergeant draws himself up. Behind you the stairs close.".to_string());
        self.cue_own(Sound::Place(Place::GateShuts));
    }

    /// Hook in `win_alien_fight`: he is dead. The way out opens again, and
    /// the console he stood at is free (`open_war`).
    pub(super) fn bury_the_sergeant(&mut self) {
        self.alien_fights.last.sergeant_dead = true;
        self.open_the_way_out();
    }

    /// The line for arriving at the bridge, which may not be the first time.
    pub(super) fn bridge_arrival(&self) -> Option<&'static str> {
        let back = self.at_final_offer() && !self.aliens_live();
        let last = &self.alien_fights.last;
        back.then_some(match last.sergeant_dead {
            true => "The bridge again. Nobody is here.",
            false => "The bridge again. The Sergeant hasn't moved.",
        })
    }

    /// The player turned him down: the stairs open, if they weren't.
    pub(super) fn refuse_the_sergeant(&mut self) {
        self.alien_fights.last.refused = true;
        if self.stairs.is_none() {
            self.open_the_way_out();
        }
    }

    // ---- The summons ----

    /// Whether the summons would lead back to him from these stairs, once
    /// they are open.
    pub fn summons_works_here(&self) -> bool {
        self.alien_fights.last.summons && self.alien_fights.now.is_none() && self.under_the_trial().is_none()
    }

    /// Hook in `descend`: whoever leaves him for the first time finds his
    /// summons in their pack. Gives the line for it.
    pub(super) fn take_the_summons(&mut self) -> Option<String> {
        let here = self.at_final_offer();
        let last = &mut self.alien_fights.last;
        if !here || last.summons {
            return None;
        }
        last.summons = true;
        Some(format!("There is something in your pack that you didn't put there. {SUMMONS_TEXT}"))
    }
}
