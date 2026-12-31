//! Boss floors (boss floors handoff, 2026-12-25): every fifth floor is one
//! generated boss in an arena (`mapgen::colosseum`). The stairs above offer
//! two bosses instead of two themes. A gate shuts behind the player and opens
//! again, with the stairs, once the boss is dead. Numbers marked GUESS are
//! proposals Chig has not confirmed.

use super::alien_fights::Stop;
use super::boss_picks::Picks;
use super::floors::guardian_budgets;
use super::*;
use crate::body::BOSS_MIND;
use crate::element::Element;
use crate::mapgen;
use crate::mapgen::colosseum::{ARENA, GRAFT_ROOM, SHRINE};
use crate::mutate::{self, Kind, Role};
use crate::names::{self, Name};
use crate::theme::TrialFloor;
use special_rooms::{SpecialKind, SpecialRoom};

/// Every floor whose number this divides is a boss floor (Chig).
pub const BOSS_FLOOR_EVERY: u32 = 5;
/// A boss is worth this many times the floor's mutant guardian budget (Chig).
pub const BOSS_BUDGET_MULT: f32 = 2.0;
/// Every head of a boss has at least `BOSS_HEAD_HP` max HP, and
/// `BOSS_HEAD_HP_PER_FLOOR` more a floor. Flat (Chig), so that a boss made
/// from a weak creature doesn't lose its head to one blow. GUESS, from the
/// damage of the whole-run sim's bots.
pub const BOSS_HEAD_HP: i32 = 30;
pub const BOSS_HEAD_HP_PER_FLOOR: i32 = 10;
/// Killing a boss scores this many times its points (Chig).
pub const BOSS_SCORE_MULT: f32 = 2.0;
/// Quality steps above the floor's rolls for what a boss leaves once every
/// unique is found: always the best there is, a masterwork. GUESS.
const MASTERWORK_STEPS: usize = item_roll::WORKED_QUALITY.len() - 1;

/// Where the stairs can lead: one of the two on offer (`Game::ways_below`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A floor that looks like this.
    Floor(Theme),
    /// A boss floor, with the first or the second boss on offer.
    Boss(usize),
    /// No floor: a stop on the way to the next one. Then it is the only way.
    Stop(Stop),
    /// A floor under the trial (`trial`), which has one way down only.
    Trial(TrialFloor),
}

impl Way {
    /// The way down when `--theme=` picks it: with that of the boss floors,
    /// every floor is one, with the first boss on offer.
    pub fn to(theme: Theme) -> Way {
        match (Stop::of(theme), theme) {
            (Some(stop), _) => Way::Stop(stop),
            (None, Theme::Colosseum) => Way::Boss(0),
            (None, Theme::Trial(floor)) => Way::Trial(floor),
            (None, _) => Way::Floor(theme),
        }
    }
}

/// A boss on offer at the stairs.
#[derive(Clone, Debug)]
pub struct Boss {
    pub kind: Kind,
    /// What it is ("fire golem", "two-headed rat").
    pub type_name: Name,
    /// Its own name ("Grishak").
    pub given: Name,
    pub element: Option<Element>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Phase {
    /// The player hasn't come in yet.
    Waiting,
    /// The gate is shut.
    Fighting,
    /// The boss is dead: the gate and the stairs are open.
    Over,
}

/// The boss of the floor the player is on, and the arena's gate.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct BossFight {
    pub id: u32,
    pub gate: Vec<(i32, i32)>,
    pub phase: Phase,
    /// Turns since the gate shut.
    #[serde(default)]
    pub turns: u32,
    #[serde(default)]
    pub gimmick: boss_gimmicks::Gimmick,
    /// The blow that falls next turn.
    #[serde(default)]
    pub mark: Option<boss_gimmicks::marks::Mark>,
    /// What a fed boss gives from its body.
    #[serde(default)]
    pub picks: Option<Picks>,
}

pub fn is_boss_floor(depth: u32) -> bool {
    depth > 0 && depth.is_multiple_of(BOSS_FLOOR_EVERY)
}

/// What a floor's boss is generated up to, in points.
pub fn boss_budget(depth: u32) -> f32 {
    BOSS_BUDGET_MULT * guardian_budgets(depth).0
}

/// The max HP every head of a floor's boss has at least.
pub fn boss_head_hp(depth: u32) -> i32 {
    BOSS_HEAD_HP + BOSS_HEAD_HP_PER_FLOOR * depth as i32
}

/// The two ways the stairs offer down to floor `depth`, below a floor that
/// looks like `above`: two bosses, or two themes (`theme::on_offer`).
pub fn ways_on_offer(seed: u64, depth: u32, above: Theme, taken: &[(u32, Theme)]) -> [Way; 2] {
    if is_boss_floor(depth) {
        [Way::Boss(0), Way::Boss(1)]
    } else {
        crate::theme::on_offer(seed, depth, above, taken).map(Way::Floor)
    }
}

/// The two bosses the stairs offer for boss floor `depth`: two species, from
/// the seed and the floor only, on a random stream of their own, so looking
/// again shows the same two.
pub fn bosses_on_offer(seed: u64, depth: u32) -> [Boss; 2] {
    let mut rng = Rng::new(seed.wrapping_mul(0x9FB2_1C65_1E98_DF25).wrapping_add(depth as u64 * 0x4000_0007));
    // `Rng`'s first roll follows its seed closely (see `theme::on_offer`).
    for _ in 0..8 {
        rng.next_u64();
    }
    let first = roll_boss(depth, None, &mut rng);
    let second = roll_boss(depth, Some(first.species), &mut rng);
    let a = named(first, seed, depth * 2, &[]);
    let b = named(second, seed, depth * 2 + 1, &[a.given]);
    [a, b]
}

/// Any species worth no more than the budget (Chig: any creature; GUESS:
/// however little it is worth, but no brood young), mutated with the rest.
/// Never `other`'s species, and rolled again if it has nothing to fight with.
fn roll_boss(depth: u32, other: Option<Species>, rng: &mut Rng) -> Kind {
    let budget = boss_budget(depth);
    let open: Vec<Species> = Species::ALL
        .into_iter()
        .filter(|s| Some(*s) != other && !creatures::young::is_young(*s) && mutate::species_points(*s) <= budget)
        .collect();
    let mut roll = || mutate::generate(open[rng.index(open.len())], Role::FloorBoss, budget, rng);
    let mut kind = roll();
    for _ in 0..mutate::REROLLS {
        if !kind.proto.attacks().is_empty() {
            break;
        }
        kind = roll();
    }
    mutate::settle_element(&mut kind, rng);
    kind
}

/// A boss with its name, and what it is once its element is on it.
fn named(kind: Kind, seed: u64, slot: u32, taken: &[&str]) -> Boss {
    // With its element already settled this rolls nothing.
    let made = mutate::random_element_kind(kind.species, &kind.proto, &kind.history, &mut Rng::new(0));
    let (element, type_name) = match &made {
        Some((body, name, _)) => (body.main_element(), *name),
        None => (kind.proto.main_element(), kind.name),
    };
    // A boss thinks at tier 4, so it sounds clever.
    let given = mutate::intern(&names::unique(names::voice(kind.species, true), seed, slot, taken));
    Boss { kind, type_name, given, element }
}

impl Game {
    // ---- At the stairs ----

    /// Where these stairs lead, whether or not they are open: two bosses
    /// above a boss floor, else two themes. None where there is nothing to
    /// choose: under `--theme=`, in the arena, in the tutorial, where the
    /// aliens wait below (`next_stop`) and under the trial.
    pub fn ways_below(&self) -> Option<[Way; 2]> {
        let one_way = self.next_stop().is_some() || self.under_the_trial().is_some();
        let choice = self.only_theme.is_none() && !self.arena && self.tutorial.is_none() && !one_way;
        choice.then(|| ways_on_offer(self.seed, self.depth + 1, self.numbered_theme(), &self.themes_taken))
    }

    /// The bosses to choose from, above a boss floor.
    pub fn bosses_below(&self) -> Option<[Boss; 2]> {
        let boss = self.ways_below().is_some_and(|two| matches!(two[0], Way::Boss(_)));
        boss.then(|| bosses_on_offer(self.seed, self.depth + 1))
    }

    // ---- Making the floor ----

    /// The rooms of boss floor `depth`, with the arena its boss calls for.
    pub(super) fn dig_boss_floor(&mut self, depth: u32, which: usize) -> mapgen::Layout {
        let species = bosses_on_offer(self.seed, depth)[which.min(1)].kind.species;
        mapgen::colosseum::generate(mapgen::arenas::Arena::of(species.group()), &mut self.rng)
    }

    /// Put the boss, the shrine and the graft room on a boss floor, and
    /// nothing else but rocks (Chig: no other creatures; GUESS: no loot).
    pub(super) fn fill_boss_floor(&mut self, which: usize) {
        let [first, second] = bosses_on_offer(self.seed, self.depth);
        let boss = if which == 0 { first } else { second };
        self.special = vec![
            SpecialRoom::empty(SHRINE, SpecialKind::Shrine),
            SpecialRoom::empty(GRAFT_ROOM, SpecialKind::GraftRoom),
        ];
        self.rules.hive_doors.clear();
        let gate = self.map.tiles_of(Tile::Gate);
        let middle = self.rooms[ARENA].center();
        let at = self.nearest_in_arena(middle).unwrap_or(middle);
        // Before it spawns: what it wears may be made of the floor's creatures.
        self.kinds = vec![boss.kind.clone()];
        let id = self.spawn_kind(&boss.kind, at, Some(ARENA));
        if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
            let full = mutate::intern(&format!("{} {}", a.type_name(), boss.given));
            a.given = Some((boss.given, full));
        }
        let picks = self.plan_picks(id);
        let gimmick = Default::default();
        self.boss = Some(BossFight { id, gate, phase: Phase::Waiting, turns: 0, gimmick, mark: None, picks });
        self.start_gimmick(boss.kind.species);
        self.scatter_rocks();
        let own_stream = Rng::new(self.rng.next_u64());
        self.fill_special_rooms(own_stream);
    }

    /// Raise every head of a boss's body to the floor's flat max HP, one that
    /// has more keeping its own, and put a boss's mind on it (Chig).
    pub(super) fn fortify_heads(&mut self, body: &mut Body) {
        let least = boss_head_hp(self.depth);
        let heads: Vec<PartId> = body.parts.iter().filter(|p| p.category() == Category::Head).map(|p| p.id).collect();
        for id in heads {
            if let Some(p) = body.part_mut(id) {
                p.fortified = (least - p.max_hp()).max(0);
                p.hp += p.fortified;
            }
            let mind = Part::new(self.ids.next(), &BOSS_MIND, LimbPos::Lower);
            body.add(mind, Some(id));
        }
        // With its mind on, its alien parts work whole.
        body.refresh_alien_parts();
    }

    /// `fortify_heads` for a boss that rises again in a new body.
    pub(super) fn fortify_if_boss(&mut self, id: u32, body: &mut Body) {
        if self.is_floor_boss(id) {
            self.fortify_heads(body);
        }
    }

    // ---- The fight ----

    /// Whether this is the id of the floor's boss.
    pub fn is_floor_boss(&self, id: u32) -> bool {
        self.boss.as_ref().is_some_and(|b| b.id == id)
    }

    /// Whether the creature at `idx` is the boss and its gate has shut.
    pub(super) fn is_boss_in_fight(&self, idx: usize) -> bool {
        self.boss.as_ref().is_some_and(|b| b.id == self.actors[idx].id && b.phase == Phase::Fighting)
    }

    /// Whether the floor's boss still has to die before the stairs open.
    pub fn boss_lives(&self) -> bool {
        self.boss.as_ref().is_some_and(|b| b.phase != Phase::Over)
    }

    /// Where the floor's boss is, lying dead for now or not.
    pub(super) fn boss_pos(&self) -> Option<(i32, i32)> {
        let id = self.boss.as_ref()?.id;
        let riser = || self.rules.rl3.risers.iter().find(|r| r.actor.id == id).map(|r| r.pos);
        self.actors.iter().find(|a| a.id == id).map(|a| a.pos).or_else(riser)
    }

    /// The free tile of the arena nearest `pos`.
    fn nearest_in_arena(&self, pos: (i32, i32)) -> Option<(i32, i32)> {
        let far = |t: &(i32, i32)| (distance(*t, pos), (t.0 - pos.0).pow(2) + (t.1 - pos.1).pow(2), t.1, t.0);
        self.floor_tiles(ARENA).filter(|t| !self.occupied(*t)).min_by_key(far)
    }

    /// Shut the gate once the player is through it: they and whoever of
    /// theirs is next to them (Chig) stand in the arena, and nobody leaves.
    pub(super) fn boss_gate_step(&mut self) {
        let Some(boss) = self.boss.as_ref().filter(|b| b.phase == Phase::Waiting) else { return };
        let me = self.player().pos;
        let gate = boss.gate.clone();
        let through = gate.contains(&me) || self.rooms.get(ARENA).is_some_and(|r| r.contains(me));
        if !through {
            return;
        }
        // The player first, for the tile nearest the gate.
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let along = a.allied() && distance(a.pos, me) <= 1 && a.rules.grab.held.is_empty();
            if a.swallowed() || !(gate.contains(&a.pos) || along) || self.room_at(a.pos) == Some(ARENA) {
                continue;
            }
            if let Some(to) = self.nearest_in_arena(a.pos) {
                self.actors[i].pos = to;
                self.actors[i].motion = Motion::default();
            }
        }
        self.set_gate(Tile::Door);
        self.sweep_tiles(|_, p| gate.contains(&p));
        if let Some(boss) = &mut self.boss {
            boss.phase = Phase::Fighting;
        }
        let id = self.boss.as_ref().map(|b| b.id);
        // It doesn't hide from a fight: out of the ground, or its disguise as gear.
        if let Some(a) = self.actors.iter_mut().find(|a| Some(a.id) == id) {
            a.rules.b2.buried = false;
            a.rules.b2.disguise = None;
            let name = a.name();
            let strange = a.body.parts.iter().any(Part::is_alien);
            self.message(format!("The gate slams shut behind you. It opens again when the {name} is dead."));
            if strange {
                self.message("Something grows on it that was never its own.".to_string());
            }
        }
        self.tell_gimmick();
        self.cue_own(Sound::Place(Place::GateShuts));
        self.gather_mulch();
    }

    /// Whether the shut gate bars this way in or out of the arena, also to
    /// whoever goes through walls.
    pub(super) fn gate_bars(&self, from: (i32, i32), to: (i32, i32)) -> bool {
        let shut = self.boss.as_ref().is_some_and(|b| b.phase == Phase::Fighting);
        let inside = |p| self.rooms.get(ARENA).is_some_and(|r| r.contains(p));
        shut && inside(from) != inside(to)
    }

    /// The log always says when the gate shuts or opens.
    fn set_gate(&mut self, tile: Tile) {
        let gate = self.boss.as_ref().map(|b| b.gate.clone()).unwrap_or_default();
        for t in gate {
            self.change_known_tile(t, tile);
        }
    }

    /// If the boss is gone for good: open the gate and the stairs, and leave
    /// its one unique item where it was last seen (Chig).
    pub(super) fn check_boss_dead(&mut self, last_at: Option<(i32, i32)>) {
        if !self.boss_lives() || self.boss_pos().is_some() || self.state != RunState::Playing {
            return;
        }
        if let Some(boss) = &mut self.boss {
            boss.phase = Phase::Over;
        }
        self.set_gate(Tile::Floor);
        let prize = self.boss_prize();
        let name = prize.name();
        let at = last_at.unwrap_or_else(|| self.player().pos);
        self.floor_gear.push((at, prize));
        // The player is always told, as for a floor's last seal.
        let was = std::mem::replace(&mut self.mute, false);
        self.message(format!("It leaves something behind: {name}."));
        self.message("The boss is dead: the gate and the stairs are open.".to_string());
        self.message("Far above, something like applause.".to_string());
        self.count_fed_boss();
        match self.picks_left() {
            0 => {}
            1 => self.message("Take a part of its body, as it was at its best. Enter shows it again.".to_string()),
            n => self.message(format!("Take {n} parts of its body, as it was at its best. Enter shows it again.")),
        }
        self.cue_own(Sound::Place(Place::StairsOpen));
        self.cue_own(Sound::Alien(alien_sounds::Strange::FarApplause));
        self.mute = was;
    }

    /// A unique the run hasn't had yet, or a masterwork once all are out.
    fn boss_prize(&mut self) -> Gear {
        self.take_unique().unwrap_or_else(|| {
            let bases = special_rooms::prize_bases();
            let base = self.pick(&bases);
            self.roll_better_gear(base, MASTERWORK_STEPS)
        })
    }

    /// What killing a creature scores: more for a boss, and on a fed floor.
    pub(super) fn kill_score(&self, dead: &Actor) -> f32 {
        let boss = if self.is_floor_boss(dead.id) { BOSS_SCORE_MULT } else { 1.0 };
        dead.points * boss * feeding::fed_score(self.fed)
    }

    /// An alien in its fight, and with the gate shut a boss, always goes for the player, seen or not
    /// (GUESS: it never avoids you), unless it can't reach or notice them.
    pub(super) fn boss_plan(&self, idx: usize, plan: ai_act::Plan) -> ai_act::Plan {
        use ai_act::Plan;
        let id = self.actors[idx].id;
        let fighting = self.boss.as_ref().is_some_and(|b| b.phase == Phase::Fighting && b.id == id)
            || self.hunts_for_the_ritual(id);
        let elsewhere = matches!(plan, Plan::Fight(_) | Plan::Flee(_));
        if !fighting || elsewhere || self.actors[0].swallowed() || (self.overlooks(idx, 0) && !self.copy_is(id)) {
            return plan;
        }
        Plan::Fight(0)
    }
}
