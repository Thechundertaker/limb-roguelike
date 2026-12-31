//! The tutorial (handoff/tutorial-build-handoff.md): seven small rooms in
//! a row, each teaching one or two ideas. It is a `Game` like any other,
//! with `Game::tutorial` set: the rooms and creatures are placed by hand
//! here, and after every player action `tutorial_tick` looks whether the
//! step's task is done. A closed door (`Tile::Door`) leads to each next
//! room. What to do is said by `Game::tutorial_text`, drawn by
//! `ui::tutorial_box`.
//!
//! Nothing here is saved: `Game::tutorial` is skipped by the save, and the
//! main loop never writes a tutorial to disk or the high scores. A player's
//! first run starts here (`crate::first_run`): `into_run` takes the character
//! on to floor 1.

use super::*;
use crate::body::{human, BodyRow, APE_ARM, CRAB_CLAW};

/// Rooms in the tutorial.
const ROOMS: i32 = 7;
/// A room's floor, each way.
const ROOM_W: i32 = 7;
const ROOM_H: i32 = 7;
/// Rock above the rooms, so the text box covers no floor.
const TOP: i32 = 6;
const MID_Y: i32 = TOP + ROOM_H / 2;
/// Energy of a creature that waits for the player to come in: it won't
/// act before it is woken (`wake`).
const ASLEEP: i32 = -1_000_000;
/// The mulch a step leaves you at least, so nobody gets stuck. GUESS.
const SPARE_MULCH: u32 = 10;

/// The tutorial's steps, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    Walk,
    Wait,
    Rat,
    Aim,
    Beetle,
    Gather,
    Graft,
    Heal,
    Slot,
    Fill,
    Crab,
    Disabled,
    Mend,
    Evolve,
    Guardian,
    Stairs,
}

/// Every step with the room it is in, counted from 0.
pub const STEPS: [(Step, i32); 16] = [
    (Step::Walk, 0),
    (Step::Wait, 0),
    (Step::Rat, 1),
    (Step::Aim, 1),
    (Step::Beetle, 1),
    (Step::Gather, 2),
    (Step::Graft, 2),
    (Step::Heal, 3),
    (Step::Slot, 3),
    (Step::Fill, 3),
    (Step::Crab, 4),
    (Step::Disabled, 4),
    (Step::Mend, 4),
    (Step::Evolve, 5),
    (Step::Guardian, 6),
    (Step::Stairs, 6),
];

/// Where the player is in the tutorial.
#[derive(Clone, Default)]
pub struct Tutorial {
    /// Index into `STEPS`.
    at: usize,
    /// The step's room is done and its door open: walk on.
    door_open: bool,
    /// The stairs were taken.
    pub complete: bool,
    /// The stairs lead on to floor 1: nobody finished the tutorial before.
    pub leads_on: bool,
    /// Successful actions of the kind this step waits for.
    done: usize,
    /// The game as it was when the player came into this room, for
    /// starting it again (`crate::save::encode`).
    snapshot: Vec<u8>,
    /// Times a room was started again, so the dice differ on each try.
    retries: usize,
}

impl Tutorial {
    pub fn step(&self) -> Step {
        STEPS[self.at].0
    }
    fn room(&self) -> i32 {
        STEPS[self.at].1
    }
    /// "Room 3 of 7".
    pub fn progress(&self) -> String {
        format!("Room {} of {ROOMS}", self.room() + 1)
    }
}

/// The left column of a room.
fn room_x(room: i32) -> i32 {
    1 + room * (ROOM_W + 1)
}

/// The door out of a room.
fn door_after(room: i32) -> (i32, i32) {
    (room_x(room) + ROOM_W, MID_Y)
}

/// A tile of a room, from its top-left corner.
fn spot(room: i32, dx: i32, dy: i32) -> (i32, i32) {
    (room_x(room) + dx, TOP + dy)
}

fn build_map() -> Map {
    let mut map = Map::solid(room_x(ROOMS) + 1, TOP + ROOM_H + 2);
    for room in 0..ROOMS {
        for x in 0..ROOM_W {
            for y in 0..ROOM_H {
                let (x, y) = spot(room, x, y);
                map.set(x, y, Tile::Floor);
            }
        }
        if room + 1 < ROOMS {
            let (x, y) = door_after(room);
            map.set(x, y, Tile::Door);
        }
    }
    map
}

impl Game {
    /// The tutorial, from its first room.
    pub fn new_tutorial() -> Game {
        Game::tutorial_for(false)
    }

    /// The tutorial as the start of a run.
    pub fn new_tutorial_run() -> Game {
        Game::tutorial_for(true)
    }

    fn tutorial_for(leads_on: bool) -> Game {
        // Always the same seed: the rooms are the same every time.
        let mut game = Game::base(7, build_map(), spot(0, 1, ROOM_H / 2));
        let mut body = human(&mut game.ids);
        body.remember_slots();
        game.set_player_body(body);
        game.sync_abilities();
        game.floor_effectiveness = game.player().body.total_effectiveness();
        game.enemy_gear_chance = 0;
        // Corpses rot to mulch, so every fight leaves some to gather.
        game.mulch_chance = 100;
        game.tutorial = Some(Tutorial { leads_on, ..Tutorial::default() });
        game.update_fov();
        if leads_on {
            game.message(OPENING.to_string());
        }
        game.message("Welcome. You can't die here: if you fall, the room resets.".to_string());
        game.tutorial_snapshot();
        game
    }

    /// The run that goes on from the finished tutorial: floor 1 of `seed`,
    /// with the tutorial's character, healed, and all they carry.
    pub fn into_run(mut self, seed: u64) -> Game {
        self.heal_whole_body();
        let mut run = Game::base(seed, Map::solid(3, 3), (1, 1));
        // `base` rolled a body of its own, whose head gear may have been
        // identified: nobody ever wore it.
        run.lore = crate::consumables::Lore::new(seed);
        run.uniques_found.clear();
        run.log.clear();
        run.log_turns.clear();
        self.actors.truncate(1);
        run.actors = self.actors;
        run.ids = self.ids;
        run.inventory = self.inventory;
        run.gear = self.gear;
        run.consumables = self.consumables;
        run.mulch = self.mulch;
        run.abilities = self.abilities;
        run.from_tutorial = true;
        run.enter_floor(1);
        run.message("You take the stairs down to floor 1. From here on, death is final.".to_string());
        run.note_special_rooms();
        run.check_t3_notice();
        run
    }

    /// Mend every part of the player. Returns whether any was hurt.
    fn heal_whole_body(&mut self) -> bool {
        let hurt = !self.player().body.damaged_parts().is_empty();
        let ids: Vec<PartId> = self.player().body.parts.iter().map(|p| p.id).collect();
        for id in ids {
            self.actors[0].body.heal(id);
        }
        self.note_limbs(0);
        hurt
    }

    /// What to do now: one to three short lines. Keys stand in square
    /// brackets.
    pub fn tutorial_text(&self) -> &'static [&'static str] {
        let Some(t) = &self.tutorial else { return &[] };
        if t.door_open {
            return &["The door is open. Head east through it."];
        }
        match t.step() {
            Step::Walk => &[
                "The @ is you. Walk with the arrow keys, the numpad or [Q W E A D Z X C],",
                "or click a tile. Take a few steps.",
            ],
            Step::Wait => &["Everything else moves only when you do.", "Press [S] or [.] to wait a turn."],
            Step::Rat => {
                &["A rat! Walk into it, or click it once you're next to it.", "That attacks with every part you have."]
            }
            Step::Aim => &[
                "You can aim too. With the giant beetle next to you, press [F] or right-click it.",
                "Pick an attack with [1-9] or a click, then a leg with its letter or a click.",
                "Small parts are harder to hit. Each lost leg slows it down.",
            ],
            Step::Beetle => &[
                "Finish the beetle. A creature dies when it loses its last head.",
                "Blunt hits also bruise the part behind. Sharp hits can sever wounded parts.",
            ],
            Step::Gather => &["Corpses rot into mulch, the brown *.", "Walk onto the pile to gather it."],
            Step::Graft => &[
                "The purple , is a loose crab claw. Stand on it and press [Tab].",
                "Select a human hand (Up/Down or click), then press the claw's letter",
                "or click it twice. [Enter] or a click on Confirm swaps them.",
            ],
            Step::Heal => &[
                "Your arm is wounded. You can mend it with mulch.",
                "Press [Tab], select the arm (Up/Down or click) and press [H].",
            ],
            Step::Slot => &[
                "Mulch also makes room for more parts.",
                "Press [Tab], select your torso and press [N]. Then [3] or a click",
                "buys a limb slot.",
            ],
            Step::Fill => &[
                "Stand on the ape arm, the purple /. Press [Tab], select the empty slot",
                "and press the arm's letter or click it twice.",
                "([N] on an empty slot grows a random part instead.)",
            ],
            Step::Crab => &[
                "A one-clawed crab. Close in and fight it.",
                "That claw hits hard. Keep an eye on your parts in the sidebar.",
            ],
            Step::Disabled => &[
                "Your arm is disabled: below 1 HP it can't attack or use held gear.",
                "If it drops far enough below zero, it is destroyed.",
                "Fight on with the rest of your body and finish the crab.",
            ],
            Step::Mend => &[
                "Press [Tab], select the disabled part (under 1 HP) and press [H].",
                "The \"accept\" column is acceptance. Parts earn it in combat",
                "and perform better as it rises.",
            ],
            Step::Evolve => &[
                "At 10% acceptance, a part can evolve into a stronger form.",
                "Press [Tab], select a part at 10% or higher, and press [P].",
            ],
            Step::Guardian => &[
                "The stairs are sealed. Each of these dogs carries a guardian's seal.",
                "Kill both to open the stairs.",
            ],
            Step::Stairs if t.leads_on => &[
                "The seals are gone. Walk onto the > and press [>] or [Enter] to go down.",
                "That ends the tutorial. You'll enter the first floor with this body.",
            ],
            Step::Stairs => {
                &["The seals are gone. Walk onto the > and press [>] or [Enter] to go down.", "That ends the tutorial."]
            }
        }
    }

    /// Start the room again as it was when the player came in, healed.
    pub fn tutorial_restart_room(&mut self, why: &str) {
        let Some(mut t) = self.tutorial.take() else { return };
        t.retries += 1;
        let snapshot = std::mem::take(&mut t.snapshot);
        if let Ok(game) = crate::save::decode(&snapshot) {
            *self = game;
            for _ in 0..t.retries {
                self.rng.index(2);
            }
        }
        t.at = STEPS.iter().position(|s| s.1 == t.room()).unwrap_or(0);
        t.door_open = false;
        t.done = 0;
        t.snapshot = snapshot;
        self.tutorial = Some(t);
        self.message(why.to_string());
    }

    /// Remember the game as it is now, for `tutorial_restart_room`.
    fn tutorial_snapshot(&mut self) {
        let bytes = crate::save::encode(self).unwrap_or_default();
        if let Some(t) = &mut self.tutorial {
            t.snapshot = bytes;
        }
    }

    /// After a player action: see whether the step is done and move on.
    pub(super) fn tutorial_tick(&mut self, action: Action, acted: bool) {
        if self.state == RunState::Dead {
            self.tutorial_restart_room("You fall. Let's try that room again.");
            return;
        }
        let Some(t) = &self.tutorial else { return };
        if t.complete {
            return;
        }
        if t.door_open {
            let next = t.room() + 1;
            if self.player().pos.0 >= room_x(next) {
                self.tutorial_enter(next);
            }
            return;
        }
        let step = t.step();
        let counts = match (step, action) {
            (Step::Walk, Action::Move(..)) | (Step::Wait, Action::Wait) | (Step::Slot, Action::GrowSlot { .. }) => true,
            (Step::Aim, Action::Attack { aim, .. }) => aim.is_some(),
            (Step::Graft, Action::Graft { .. } | Action::Replace { .. }) => true,
            (Step::Fill, Action::Graft { .. } | Action::GrowPart { .. }) => true,
            (Step::Evolve, Action::UpgradePart { .. }) => true,
            _ => false,
        };
        if let Some(t) = self.tutorial.as_mut().filter(|_| acted && counts) {
            t.done += 1;
        }
        // One action can finish more than one step (a beetle killed by the
        // first aimed blow).
        while self.tutorial_step_done() {
            self.tutorial_next();
            if self.tutorial.as_ref().is_none_or(|t| t.door_open) {
                break;
            }
        }
        self.tutorial_keep_possible();
    }

    fn tutorial_step_done(&self) -> bool {
        let Some(t) = &self.tutorial else { return false };
        let enemies = self.actors.len() - 1;
        let body = &self.player().body;
        match t.step() {
            // GUESS: three steps are enough to have found the keys.
            Step::Walk => t.done >= 3,
            Step::Wait | Step::Graft | Step::Slot | Step::Fill | Step::Evolve => t.done >= 1,
            Step::Rat => !self.tutorial_has(Species::Rat),
            Step::Aim => t.done >= 1 || enemies == 0,
            Step::Beetle | Step::Guardian => enemies == 0,
            Step::Gather => self.mulch_at(spot(2, 2, 1)) == 0,
            Step::Heal => body.parts.iter().filter(|p| p.category() == Category::Limb).all(|p| p.hp >= p.max_hp()),
            Step::Crab => enemies == 0 || body.parts.iter().any(|p| p.disabled),
            Step::Disabled => enemies == 0,
            Step::Mend => !body.parts.iter().any(|p| p.disabled),
            Step::Stairs => false,
        }
    }

    fn tutorial_has(&self, species: Species) -> bool {
        self.actors.iter().any(|a| a.species == Some(species))
    }

    /// Go on to the next step, or open the door if the room is done.
    fn tutorial_next(&mut self) {
        let Some(t) = &mut self.tutorial else { return };
        let room = t.room();
        if t.at + 1 < STEPS.len() && STEPS[t.at + 1].1 == room {
            t.at += 1;
            t.done = 0;
            if t.step() == Step::Aim {
                self.tutorial_wake();
            }
            return;
        }
        t.door_open = true;
        let (x, y) = door_after(room);
        self.change_known_tile((x, y), Tile::Floor);
        self.tutorial_furnish(room + 1);
        self.update_fov();
        self.message("The door opens.".to_string());
    }

    /// Put a room's things and creatures in it. The creatures don't act
    /// until the player comes in.
    fn tutorial_furnish(&mut self, room: i32) {
        match room {
            1 => {
                self.tutorial_spawn(Species::Rat, spot(room, 4, 3));
                self.tutorial_spawn(Species::GiantBeetle, spot(room, 6, 0));
            }
            2 => {
                self.add_mulch(spot(room, 2, 1), 12);
                self.tutorial_drop(&CRAB_CLAW, spot(room, 4, 5));
            }
            3 => self.tutorial_drop(&APE_ARM, spot(room, 4, 3)),
            4 => {
                let id = self.tutorial_spawn(Species::Crab, spot(room, 5, 3));
                // The claw in room 3 was its other one.
                let Some(i) = self.index_of(id) else { return };
                let body = &mut self.actors[i].body;
                if let Some(claw) = body.parts.iter().find(|p| std::ptr::eq(p.def, &CRAB_CLAW)).map(|p| p.id) {
                    body.sever(claw);
                }
                // GUESS: worn down, so a plain human wins well over half
                // the time.
                for p in &mut body.parts {
                    p.hp = (p.hp / 2).max(1);
                }
            }
            6 => {
                for y in [1, 5] {
                    let id = self.tutorial_spawn(Species::SmallDog, spot(room, 5, y));
                    let seal = Part::new(self.ids.next(), &body::SEAL, LimbPos::Lower);
                    let Some(i) = self.index_of(id) else { return };
                    let body = &mut self.actors[i].body;
                    let torso = body.parts.iter().find(|p| p.category() == Category::Structural).map(|p| p.id);
                    body.add(seal, torso);
                }
                let (x, y) = spot(room, 5, 3);
                self.change_tile((x, y), Tile::Stairs);
                self.stairs = Some((x, y));
            }
            _ => {}
        }
    }

    /// The player comes into a room: they are healed, its creatures wake
    /// up, and this is where the room starts again from.
    fn tutorial_enter(&mut self, room: i32) {
        if let Some(t) = &mut self.tutorial {
            t.at += 1;
            t.done = 0;
            t.door_open = false;
        }
        if self.heal_whole_body() {
            self.message("You feel whole again.".to_string());
        }
        match room {
            3 => {
                if let Some(arm) = self.tutorial_arm() {
                    if let Some(p) = self.actors[0].body.part_mut(arm) {
                        p.hp = 1;
                    }
                    self.message("A stone falls from the ceiling and crushes your arm.".to_string());
                }
            }
            // The beetle waits for its turn: one lesson at a time.
            1 => {
                if let Some(rat) = self.actors.iter_mut().find(|a| a.species == Some(Species::Rat)) {
                    rat.energy = 0;
                }
            }
            _ => self.tutorial_wake(),
        }
        self.tutorial_keep_possible();
        self.tutorial_snapshot();
    }

    fn tutorial_wake(&mut self) {
        for a in self.actors.iter_mut().skip(1) {
            a.energy = a.energy.max(0);
        }
    }

    fn tutorial_spawn(&mut self, species: Species, pos: (i32, i32)) -> u32 {
        let id = self.add_enemy(species, pos);
        if let Some(a) = self.actors.last_mut() {
            a.mind.fixed = Some(Temperament::Aggressive);
            a.energy = ASLEEP;
        }
        id
    }

    fn tutorial_drop(&mut self, def: &'static body::PartDef, pos: (i32, i32)) {
        let part = Part::new(self.ids.next(), def, LimbPos::Upper);
        self.floor.push((pos, part));
    }

    /// The arm the tutorial hurts: a human one if there still is one.
    fn tutorial_arm(&self) -> Option<PartId> {
        let limbs = || self.player().body.parts.iter().filter(|p| p.category() == Category::Limb);
        let upper = limbs().find(|p| std::ptr::eq(p.def, &body::HUMAN_ARM) && p.pos == LimbPos::Upper);
        upper.or_else(|| limbs().find(|p| p.pos == LimbPos::Upper)).or_else(|| limbs().next()).map(|p| p.id)
    }

    /// See to it that the step can be done, whatever the player spent,
    /// mulched or lost on the way.
    fn tutorial_keep_possible(&mut self) {
        let Some(step) = self.tutorial.as_ref().filter(|t| !t.door_open).map(Tutorial::step) else { return };
        let player = self.player();
        let body = &player.body;
        let need = match step {
            Step::Heal | Step::Mend => self.heal_all_cost_now(),
            Step::Slot => {
                let limb = |p: &Part| body.slot_cost(p.id, Category::Limb);
                body.parts.iter().filter(|p| p.category() == Category::Structural).filter_map(limb).min().unwrap_or(0)
            }
            Step::Fill => body
                .rows()
                .into_iter()
                .filter_map(|r| match r {
                    BodyRow::EmptySlot { holder, slot, .. } => body.slot_kind(holder, slot).and_then(body::grow_cost),
                    _ => None,
                })
                .max()
                .unwrap_or(0),
            Step::Evolve => {
                let ready = |p: &&Part| p.category() != Category::Extra && p.evolve_refusal().is_none();
                let price = body.parts.iter().filter(ready).filter_map(Part::upgrade_price).max();
                if price.is_none() {
                    // Nothing has seen enough of a fight yet.
                    let can = |p: &&Part| p.category() == Category::Appendage && p.upgrade_price().is_some();
                    let any = |p: &&Part| p.category() != Category::Extra && p.upgrade_price().is_some();
                    let id = body.parts.iter().find(can).or_else(|| body.parts.iter().find(any)).map(|p| p.id);
                    if let Some(id) = id {
                        let have = body.part(id).map_or(0.0, |p| p.acceptance);
                        self.actors[0].body.add_acceptance(id, body::EVOLVE_MIN_ACCEPTANCE - have);
                        return self.tutorial_keep_possible();
                    }
                }
                price.unwrap_or(0)
            }
            _ => 0,
        };
        if need > self.mulch {
            self.mulch = need + SPARE_MULCH;
            self.message(format!("Some mulch falls from the ceiling. You have {} now.", self.mulch));
        }
        // The crab's first act takes an arm out, so its lesson never
        // depends on the dice.
        if step == Step::Crab && self.actors.iter().skip(1).any(|a| distance(a.pos, self.player().pos) == 1) {
            if let Some(p) = self.tutorial_arm().and_then(|arm| self.actors[0].body.part_mut(arm)) {
                // Halfway to destroyed, so it won't mend by itself during
                // the fight.
                p.hp = -p.max_hp();
                let name = p.name();
                self.message(format!("The crab lunges and crushes your {name}!"));
                self.note_limbs(0);
                self.settle_player();
                self.tutorial_next();
            }
        }
        // The part to graft was mulched or used up some other way.
        let part: Option<(&'static body::PartDef, (i32, i32))> = match step {
            Step::Graft => Some((&CRAB_CLAW, spot(2, 4, 5))),
            Step::Fill => Some((&APE_ARM, spot(3, 4, 3))),
            _ => None,
        };
        if let Some((def, pos)) = part {
            let loose = self.inventory.iter().chain(self.floor.iter().map(|(_, p)| p));
            if !loose.into_iter().any(|p| std::ptr::eq(p.def, def)) {
                self.tutorial_drop(def, pos);
                self.message(format!("Another {} drops from the ceiling.", def.name));
            }
        }
    }
}
