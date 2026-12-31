//! The conquerors' ship once the Sergeant is dead (Chig, 2026-12-28): its
//! doors open on six small rooms where nobody is, and in one of them, picked
//! by the run's seed, lies a compass that looks like the junk round it. It
//! takes whoever carries it from the stairs of a beaten boss's floor down
//! under the trial (`trial`). Numbers and room lines are a GUESS.
//!
//! Nothing outside these rooms may tell of them, nor any log line of the compass.

use super::boss_floor::Phase;
use super::*;
use crate::mapgen::ship::{open_cabins, Cabin};
use crate::theme::TrialFloor;

/// Pieces of junk in a room, the compass aside.
const JUNK_IN_A_ROOM: (i32, i32) = (1, 3);
/// Sets the dice for what lies on the ship apart from the run's own.
const SHIP_SEED: u64 = 0x0C0A_57A1_5EA2_C4ED;
const DOORS_OPEN: &str = "All round the bridge, doors slide open with a quiet hiss.";
/// The first of the ten floors.
const UNDER_THE_TRIAL: Way = Way::Trial(TrialFloor::ALL[0]);

/// Something the player keeps for good once they have it. It is no `Gear`: it
/// takes no room, and nothing can throw, drop, steal or destroy it. Its name
/// and text are in plain words for every mind (Chig).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keepsake {
    /// Leads back to the Sergeant (`final_offer`).
    Summons,
    Compass,
}

impl Keepsake {
    const ALL: [Keepsake; 2] = [Keepsake::Summons, Keepsake::Compass];

    pub fn name(self) -> &'static str {
        match self {
            Keepsake::Summons => "the Sergeant's summons",
            Keepsake::Compass => "a compass",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Keepsake::Summons => "The Sergeant's summons. Use it on open stairs to go back to him.",
            Keepsake::Compass => {
                "A compass whose needle ignores north. It shivers near stairs and only settles where something great has died."
            }
        }
    }

    /// How to use it, where the body screen says so. The compass's own text is
    /// all there is to go by.
    pub fn use_hint(self) -> &'static str {
        match self {
            Keepsake::Summons => "On open stairs press > to use it. It takes no room.",
            Keepsake::Compass => "It takes no room.",
        }
    }
}

/// What the player reads as they first set foot in a room of the ship.
fn first_look(cabin: Cabin) -> &'static str {
    match cabin {
        Cabin::Barracks => "Rows of bunks, every blanket squared off. The crew departed in good order.",
        Cabin::Armoury => "Empty racks from wall to wall. They took every weapon when they left.",
        Cabin::MapRoom => "Projected worlds turn slowly above the consoles, each stamped with a mark.",
        Cabin::TrophyHall => "Bones of beasts far larger than you, each one polished and lit from below.",
        Cabin::Cell => "A bare cell. Someone scratched tallies for the days across the wall, then stopped.",
        Cabin::Quarters => "One cot, one weapon rack, and bare walls. He lived like a soldier.",
    }
}

impl Game {
    /// What the player keeps for good so far.
    pub fn keepsakes(&self) -> Vec<Keepsake> {
        let last = &self.alien_fights.last;
        let has = |k: &Keepsake| match k {
            Keepsake::Summons => last.summons,
            Keepsake::Compass => last.compass,
        };
        Keepsake::ALL.into_iter().filter(has).collect()
    }

    // ---- The rooms ----

    /// Open the ship's rooms, with what lies in them.
    pub(super) fn open_the_ship(&mut self) {
        let cabins = open_cabins(&mut self.map, &self.rooms[0]);
        if cabins.is_empty() {
            return;
        }
        self.rooms.truncate(1);
        self.rooms.extend(cabins);
        self.strew_the_ship();
    }

    /// The same each time the player comes: junk in every room, and the
    /// compass in one, until they have it.
    fn strew_the_ship(&mut self) {
        let mut dice = Rng::new(self.seed ^ SHIP_SEED);
        for _ in 0..8 {
            dice.next_u64(); // `Rng`'s first rolls follow its seed closely
        }
        let hides_it = 1 + dice.index(Cabin::ALL.len());
        for r in 1..self.rooms.len() {
            let mut open = self.rooms[r].tiles();
            for _ in 0..dice.range(JUNK_IN_A_ROOM.0, JUNK_IN_A_ROOM.1) {
                let at = open.swap_remove(dice.index(open.len()));
                let junk = self.junk_on_the_ship(&mut dice);
                self.floor_gear.push((at, junk));
            }
            let at = open.swap_remove(dice.index(open.len()));
            if r == hides_it && !self.alien_fights.last.compass {
                let it = self.disguised_compass();
                self.floor_gear.push((at, it));
            }
        }
    }

    /// Hook in `bury_the_sergeant`.
    pub(super) fn doors_slide_open(&mut self) {
        self.open_the_ship();
        if self.rooms.len() > 1 {
            self.message(DOORS_OPEN.to_string());
        }
    }

    /// Hook in `tick_floor`: what a room of the ship looks like, the first
    /// time the player is in it.
    pub(super) fn look_round_the_ship(&mut self) {
        if !self.at_final_offer() || !self.alien_fights.last.sergeant_dead {
            return;
        }
        let Some(which) = self.room_at(self.player().pos).and_then(|r| r.checked_sub(1)) else { return };
        let Some(cabin) = Cabin::ALL.get(which) else { return };
        let seen = &mut self.alien_fights.last.cabins_seen[which];
        if !std::mem::replace(seen, true) {
            self.message(first_look(*cabin).to_string());
        }
    }

    // ---- The compass ----

    /// Hook in `pick_up`: the player has the compass in their hand, and sees
    /// what it is. True if it lay here.
    pub(super) fn pocket_the_compass(&mut self) -> bool {
        let me = self.player().pos;
        let Some(i) = self.floor_gear.iter().position(|(at, g)| *at == me && g.is_compass()) else { return false };
        self.floor_gear.remove(i);
        self.alien_fights.last.compass = true;
        self.message(Keepsake::Compass.text().to_string());
        self.cue_own(Sound::Handling(Handling::Handle));
        true
    }

    /// Where the compass leads from these stairs, once they are open: under
    /// the trial, where a boss has died (Chig).
    pub fn compass_way(&self) -> Option<Way> {
        let boss_dead = self.boss.as_ref().is_some_and(|b| b.phase == Phase::Over);
        (self.alien_fights.last.compass && boss_dead).then_some(UNDER_THE_TRIAL)
    }
}
