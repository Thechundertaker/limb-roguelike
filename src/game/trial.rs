//! The floors under the trial (`theme::TrialFloor`): one way from floor to
//! floor, and on each a main machine that keeps the stairs shut until the
//! player has stopped it (Chig). Everything else here is a GUESS.
//!
//! - They number on from the floor above, and none of them is a boss floor.
//! - No special rooms, no seals and no followers; allies next to the player
//!   come along (Chig).
//! - What a floor does while its machine runs is in a file of its own.
//!
//! Hooks: `enter_floor_as` (`fill_trial_floor`), `tick_floor` (`trial_tick`),
//! `step_or_bump` (`work_on_machine`), `way_and_depth` (`next_trial_floor`).

pub mod belts;
pub mod cold_stores;
pub mod crushers;
pub mod megaforge;
pub mod power_plant;
pub mod set_shop;

use super::boss_gimmicks::marks::Blow;
use super::floors::{roll_guardian, roll_kinds, GuardianPlan};
use super::*;
use crate::creatures::trial_machines::TrialMachine;
use crate::theme::TrialFloor;

/// Turns of work it takes to stop a main machine.
pub const MACHINE_WORK: u32 = 3;

/// Percent of the groups that are sweepers, and how many those are.
const SWEEPER_ROOMS: i32 = 20;
const SWEEPERS: usize = 2;

/// What the floors under the trial remember.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TrialWorld {
    /// About the floor the player is on: gone with it.
    pub floor: FloorState,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FloorState {
    /// Turns of work done on the machines that still run.
    worked: Vec<((i32, i32), u32)>,
    pub(crate) crates: Vec<belts::Crate>,
    /// Cold Stores: the stock still there and where it lies, and turns since
    /// it began to thaw.
    pub(crate) stock: Vec<(PartId, (i32, i32))>,
    thawing: u32,
    /// Megaforge: the pieces off the line that nobody has taken.
    pub(crate) forged: Vec<u32>,
    /// Set Shop: what each room is now.
    pub(crate) scenes: Vec<set_shop::Scene>,
    /// Power Plant: which generator feeds each room.
    pub(crate) feeds: power_plant::Feeds,
}

impl TrialFloor {
    /// Percent of its rooms that hold creatures from the start, besides the
    /// room of its machine.
    fn crowd(self) -> i32 {
        match self {
            // The rest come in crates.
            TrialFloor::Receiving => 60,
            // Porters come as well.
            TrialFloor::ColdStores => 70,
            TrialFloor::Megaforge | TrialFloor::MulchWorks | TrialFloor::SetShop | TrialFloor::PowerPlant => 100,
        }
    }
}

impl Game {
    // ---- From floor to floor ----

    /// The floor under the trial the player is on.
    pub fn under_the_trial(&self) -> Option<TrialFloor> {
        match self.theme {
            Theme::Trial(floor) => Some(floor),
            _ => None,
        }
    }

    /// Where the stairs of a floor under the trial lead. Under `--theme=`
    /// that is its own look again.
    pub(super) fn next_trial_floor(&self) -> Option<Way> {
        let next = self.under_the_trial()?.next()?;
        self.only_theme.is_none().then_some(Way::Trial(next))
    }

    // ---- Making the floor ----

    /// Everything that lives and lies on a new floor: a group in most rooms,
    /// the loner alone in one, and a guardian without a seal at the machine.
    pub(super) fn fill_trial_floor(&mut self, floor: TrialFloor) {
        self.special.clear();
        self.rules.hive_doors.clear();
        self.rules.calm = Default::default();
        self.kinds = roll_kinds(self.theme, self.depth, &mut self.rng);
        let at_machine = self.machine_rooms();
        let mut open: Vec<usize> =
            (0..self.rooms.len()).filter(|r| Some(*r) != self.arrival_room && !at_machine.contains(r)).collect();
        if let Some(loner) = self.kinds.iter().find(|k| k.role == Role::Loner).cloned() {
            let r = open.remove(self.rng.index(open.len()));
            for id in self.spawn_group(&loner, r, 1) {
                self.give_name(id, 0);
            }
        }
        for r in open {
            if self.rng.percent(floor.crowd()) {
                self.spawn_room_group(r);
            }
        }
        // One of them is guarded by more than a usual group.
        let guarded = at_machine.get(self.rng.index(at_machine.len().max(1))).copied();
        for r in at_machine {
            if Some(r) == guarded {
                self.guard_machine(r);
            } else {
                self.spawn_room_group(r);
            }
        }
        self.place_gear();
        self.scatter_rocks();
        self.place_consumables();
        match floor {
            TrialFloor::Receiving => self.load_belts(),
            TrialFloor::ColdStores => self.stock_shelves(),
            TrialFloor::SetShop => self.set_scenes(),
            TrialFloor::PowerPlant => self.wire_rooms(),
            TrialFloor::Megaforge | TrialFloor::MulchWorks => {}
        }
    }

    /// A group of one of the floor's low and medium types.
    fn spawn_room_group(&mut self, room: usize) {
        if self.rng.percent(SWEEPER_ROOMS) {
            let budget = self.group_budget();
            let kind = TrialMachine::Sweeper.kind(Role::Medium, budget / SWEEPERS as f32, &mut self.rng);
            self.spawn_group(&kind, room, SWEEPERS);
            return;
        }
        let pool: Vec<Kind> =
            self.kinds.iter().filter(|k| matches!(k.role, Role::Low | Role::Medium)).cloned().collect();
        let kind = pool[self.rng.index(pool.len())].clone();
        let copies = floors::group_size(self.theme, self.group_budget(), kind.points);
        let ids = self.spawn_group(&kind, room, copies);
        self.form_pack(ids);
    }

    /// The rooms with a main machine in them.
    fn machine_rooms(&self) -> Vec<usize> {
        let machines = self.map.tiles_of(Tile::MainMachine);
        (0..self.rooms.len()).filter(|r| machines.iter().any(|m| self.rooms[*r].distance_to(*m) <= 1)).collect()
    }

    /// What a floor's guardian would be, but nothing about it locks the
    /// stairs: it guards the machine.
    fn guard_machine(&mut self, room: usize) {
        let unsealed = |kind: Kind| Kind { role: Role::Guard, ..kind };
        match roll_guardian(self.theme, &self.kinds, self.depth, &mut self.rng) {
            GuardianPlan::Mutant(kind) => {
                let kind = unsealed(kind);
                for id in self.spawn_group(&kind, room, 1) {
                    self.give_name(id, 1);
                }
                self.kinds.push(kind);
            }
            GuardianPlan::Swarm(kind, copies) | GuardianPlan::Court(kind, _, copies) => {
                let ids = self.spawn_group(&unsealed(kind), room, copies);
                self.name_pack(&ids, 1);
            }
        }
    }

    // ---- The machine ----

    /// The floor's main machine, while it runs (or any of them does).
    pub fn running_machine(&self) -> Option<&'static str> {
        let floor = self.under_the_trial()?;
        (!self.map.tiles_of(Tile::MainMachine).is_empty()).then(|| floor.machine())
    }

    pub(super) fn machine_runs(&self) -> bool {
        self.running_machine().is_some()
    }

    /// Hook in the player's move: walking into a running main machine works on
    /// it, and enough of that stops it. True if that was the turn.
    pub(super) fn work_on_machine(&mut self, at: (i32, i32)) -> bool {
        let Some(floor) = self.under_the_trial().filter(|_| self.map.tile(at.0, at.1) == Tile::MainMachine) else {
            return false;
        };
        let worked = &mut self.rules.trial.floor.worked;
        let i = worked.iter().position(|(p, _)| *p == at).unwrap_or_else(|| {
            worked.push((at, 0));
            worked.len() - 1
        });
        worked[i].1 += 1;
        let left = MACHINE_WORK.saturating_sub(worked[i].1);
        let what = floor.machine();
        if left > 0 {
            self.message(format!("You work on the {what}. ({} more)", turns_text(left)));
            self.cue_own(Sound::Place(Place::ChainWorked));
            return true;
        }
        worked.remove(i);
        self.map.set(at.0, at.1, Tile::StoppedMachine);
        self.cue_own(Sound::Place(Place::ChainBreaks));
        self.message(format!("You stop the {what}."));
        let still = self.map.tiles_of(Tile::MainMachine).len();
        if still > 0 {
            self.message(format!("{still} more to stop."));
        } else {
            if floor == TrialFloor::Megaforge {
                self.cool_channels();
            }
            self.message(format!("{} The stairs are open.", floor.standstill()));
            self.cue_own(Sound::Place(Place::StairsOpen));
        }
        true
    }

    // ---- While it runs ----

    /// Hook in `tick_floor`: what the floor does each turn.
    pub(super) fn trial_tick(&mut self) {
        let Some(floor) = self.under_the_trial().filter(|_| self.state == RunState::Playing) else { return };
        match floor {
            TrialFloor::Receiving => self.belts_tick(),
            TrialFloor::ColdStores => self.stock_tick(),
            TrialFloor::Megaforge => self.forge_tick(),
            TrialFloor::MulchWorks => self.crushers_tick(),
            TrialFloor::SetShop => self.scenes_tick(),
            TrialFloor::PowerPlant => self.bolts_tick(),
        }
    }

    /// What the floor itself does to one creature, by id: as many hits as this
    /// kind of blow deals, blamed on nobody else.
    fn floor_hits(&mut self, id: u32, blow: Blow, element: Option<Element>, source: &'static str, what: &str) {
        let ((low, high), parts) = blow.damage(self.depth);
        for _ in 0..parts {
            let Some(v) = self.index_of(id).filter(|_| self.state == RunState::Playing) else { return };
            let Some(target) = self.random_part_by_size(v) else { return };
            let roll = self.rng.range(low, high);
            self.hit_from_outside(v, target, roll, element, (id, source), what);
        }
    }

    /// The tiles the player sees that the floor is about to hit, at the end of
    /// the turn under way.
    pub fn trial_marks(&self) -> Vec<(i32, i32)> {
        let marked = match self.under_the_trial() {
            Some(TrialFloor::MulchWorks) if self.crushers_fall_next() => self.map.tiles_of(Tile::Crusher),
            Some(TrialFloor::PowerPlant) if self.bolts_wait() == 1 => self.next_bolts(),
            _ => Vec::new(),
        };
        marked.into_iter().filter(|t| self.in_view(*t)).collect()
    }

    /// For whoever points at a tile of `trial_marks`.
    pub fn trial_warning(&self) -> &'static str {
        match self.under_the_trial() {
            Some(TrialFloor::PowerPlant) => "Lightning jumps through here next turn",
            _ => "The crusher comes down here next turn",
        }
    }

    /// What one of these floors' tiles means to the player, in words.
    pub(super) fn trial_note(&self, tile: Tile) -> Option<String> {
        let runs = self.machine_runs();
        let what = self.under_the_trial().map_or("machine", TrialFloor::machine);
        let text = match tile {
            Tile::Belt(heading) if runs => {
                format!("It carries whoever is on it a tile {} every {} turns.", heading.name(), belts::BELT_EVERY)
            }
            Tile::Belt(_) => "It lies still.".to_string(),
            Tile::Crate => "Something in it moves. It opens when you come close.".to_string(),
            Tile::Crusher if runs => format!(
                "It comes down every {} turns, next in {}. What it kills gives double mulch.",
                crushers::CRUSH_EVERY,
                self.crushers_wait()
            ),
            Tile::Crusher => "It stays up.".to_string(),
            Tile::Shelf => "Parts lie by it, for anyone to take. Somebody counts them.".to_string(),
            Tile::Chute if runs => {
                format!(
                    "Gear drops out of one of these every {} turns, next in {}.",
                    megaforge::FORGE_EVERY,
                    self.forge_wait()
                )
            }
            Tile::PowerCoil if runs => format!(
                "Lightning jumps between coils that face each other every {} turns, next in {}.",
                power_plant::BOLT_EVERY,
                self.bolts_wait()
            ),
            Tile::Chute | Tile::PowerCoil => "It is still.".to_string(),
            Tile::MainMachine if self.under_the_trial() == Some(TrialFloor::SetShop) => format!(
                "The {what}: every room changes in {}. Walk into it to stop it: {} of work.",
                turns_text(self.scene_wait() as u32),
                turns_text(MACHINE_WORK)
            ),
            Tile::MainMachine => {
                format!("The {what}. Walk into it to stop it: {} of work.", turns_text(MACHINE_WORK))
            }
            Tile::StoppedMachine => format!("The {what} stands still."),
            _ => return None,
        };
        Some(text)
    }
}
