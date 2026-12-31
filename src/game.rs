//! Game rules with no rendering: actors with bodies, the energy turn queue,
//! combat with targeted hits and severing, items on the floor, and grafting.
//! Everything here is deterministic for a given seed, so it can be unit
//! tested without opening a window.
//!
//! Numbers marked GUESS are placeholders to tune once the game is playable.

mod weapon_worth;
pub(crate) use weapon_worth::*;
mod actor;
pub use actor::*;
mod action;
pub use action::*;
mod pack;
mod throwing;
mod attack_choice;
mod player_turn;
mod item_actions;
mod body_actions;
mod strike;
mod cutting;
mod spawning;

use std::collections::VecDeque;

use crate::body::ExtraEffect;
use crate::body::{self, Attack, Body, Category, DamageType, IdGen, LimbPos, Part, PartId};
use crate::creatures;
use crate::element::Element;
use crate::item_roll;
use crate::items::{self, Gear, GearId, RangeDef};
use crate::map::{distance, Map, Moves, Room, Tile, MAP_ASCII};
use crate::mutate::{Kind, Role};
use crate::rng::Rng;
use crate::status::StatusSet;
use crate::theme::Theme;

// group C: statuses, auras, on-hit effects, natural ranged attacks.
mod status_fx;
// Consumables (handoff/consumables-build-handoff.md): potions and organs.
mod consume;
// Item generation: identification, curses, Cut off, Blessed potion.
mod item_curse;
pub use item_curse::CUT_OFF_COST;
mod detach;

// group A: extras that attack and move.
mod strike_move;
pub(crate) use status_fx::{capitalised, turns_text};
pub use strike_move::Motion;
mod reactive;
mod venom;
mod regrowing_heads;
pub use reactive::Reactive;
pub use regrowing_heads::D2State;
mod one_off_extras;
pub use one_off_extras::D3State;
// Extras pass (handoff/extras-pass-handoff.md): charge statuses, the fire
// tag, fire-bane, conspicuous, fragile, on-use statuses.
mod extras_pass;
mod element_fx;
#[cfg(test)]
pub(crate) use element_fx::inflict_with_element as el_test_inflict;
pub use element_fx::ELEMENT_STATUS_CHANCE;
#[cfg(test)]
pub use extras_pass::is_fire_source;
pub use extras_pass::{attack_element_of, counts_as_downside};
// Creature batch 2: grab, swallow, sweep, bone-crusher (strike path).
pub mod aerie; // subtype floors: the three special rules
pub mod hive;
pub mod loose_limbs;
pub mod jungle;
pub mod paradise;
pub mod prison;
pub mod confluence;
mod clouds;
mod maze_hunter;
mod coils;
pub mod hunting_packs;
pub mod second_life;
pub mod garrison;
pub mod hits; // what the map shows of the last blows
mod pens;
mod springs;
pub mod statues;
mod terrain;
pub mod webs;
mod grab;
pub use grab::GrabState;
#[cfg(test)]
pub use grab::Grip;
// Creature batch 2: burrow, brood, bone knit, hungry stitches, mimicry,
// moult, poison-proof.
mod natural_rules;
pub use natural_rules::{NatureState, NatureWorld};
// Tier 3 batch: tier 3 species rules (stitching, head-taking, disguise).
pub(crate) mod tier3;
#[cfg(test)]
pub use tier3::stitched_allies as tier3_allied;
pub use tier3::T3State;
// Tier 3 batch: behaviours of every tier 3 creature (retreat-heal, called
// shots, rally, pick fights).
mod tier3_ai;
// Enemy AI handoff (2026-12-15): minds, temperaments, species types.
// Player use of creature rules: abilities on Disabled / Automatic / keys 1-9.
mod abilities;
mod player_combat;
mod allies;
mod player_stealth;
mod player_shots;
// Item generation: what weapons' rules, affixes and downsides do on a hit.
mod item_hits;
pub use item_hits::ItemHits;
// Item generation, ranged items: launchers, ammo, ranged affixes.
pub(crate) mod item_ranged;
pub use abilities::{part_abilities, Abilities, AbilityKind, AbilityMode, AbilityRow};
pub use allies::BROOD_MULCH;
// Creature batch 3, mundane animals: tongue pull, fear-proof.
mod tongue_pull;
mod ai;
mod ai_act;
mod item_defence;
mod diet;
pub mod floors;
// What the screens may know about a floor (field of view, stairs).
pub mod floor_ui;
// what remembered tiles show
pub mod alien_language;
pub mod alien_parts;
pub mod last_seen;
// Creature batch 3 (arthropods): the corroding bite.
mod corrosion;
// Creature batch 3, shared rules: sticky hide, snatch, telekinesis, rise
// again, element-fed, hollow, random-element species.
pub mod grips_and_rising;
pub use grips_and_rising::{RiseState, RiseWorld};
pub(crate) mod hex_and_swell; // creature batch 3, humanoids: hex, swell, given weapons
                              // creature batch 3 oddities: split, weak spot
mod splitting;
// The celestials' rules.
mod halo;
mod choir_and_mending;
mod starfall;
mod eye_for_an_eye;
// The rules of the alien parts.
mod strange_flesh;
mod strange_senses;
mod strange_strikes;
mod alien_fighters;
pub mod alien_fights;
pub mod endings;
pub mod alien_sounds;
mod alien_speech;
pub mod final_offer;
pub mod ship;
pub mod open_war;
pub mod trial;
pub use alien_fighters::AlienState;
mod affix_rules;
// The rules of the conquerors' special parts.
mod conqueror_rules;
mod claimed_limbs;
pub mod bombardment;
pub use affix_rules::swap_cost;
mod wall_step;
// Creature batch 3, undead: incorporeal, raise dead, limb thief.
mod undead_rules;
mod rule_state;
pub use rule_state::{ActorRules, WorldRules};
mod rule_hooks;
// The tutorial's seven rooms.
pub mod tutorial;
pub mod journal;
// Vaults, nests and shrines.
pub mod special_rooms;
pub mod graft_room;
pub mod boss_floor;
pub mod boss_picks;
pub mod feeding;
pub mod boss_gimmicks;
pub mod drawn_out;
pub mod cues;
pub mod junk;
mod t3_notice; // creature batch 4: the first tier 3 mind of a run
#[cfg(test)]
pub use ai::temperament_weights;
pub use ai::{Mind, RangedInfo, Temperament};
pub use boss_floor::Way;
use cues::{Change, Handling, Moment, Place, Sound};
pub use floors::Follower;
pub use hits::{Hit, HitKind};
pub use t3_notice::T3_NOTICE;

/// Energy an actor needs before it can act.
pub const ACT_THRESHOLD: i32 = 1000;
/// One turn's worth of energy. A step or an attack costs one turn. GUESS:
/// later, limbs set these costs.
pub const TURN: i32 = 1000;
/// Attaching a part to an empty slot takes 1 turn (design doc).
pub const ATTACH_COST: i32 = TURN;
/// Swapping out a part you already have takes 5 turns (design doc).
pub const SWAP_COST: i32 = 5 * TURN;
/// Picking things up takes 1 turn. GUESS.
pub const PICKUP_COST: i32 = TURN;
/// GUESS: 1 turn to equip, like grafting into an empty slot (items pass 1).
pub const EQUIP_COST: i32 = TURN;
/// GUESS: 1 turn to take gear off or out of your hands.
pub const UNEQUIP_COST: i32 = TURN;
/// GUESS: 1 turn to drop something.
pub const DROP_COST: i32 = TURN;
/// GUESS: a throw or shot takes a turn, like a melee attack.
pub const SHOOT_COST: i32 = TURN;
/// GUESS: gear lying around the map at the start of a run.
pub const FLOOR_GEAR_COUNT: usize = 6;
/// GUESS: chance an animal spawns with gear (Chig has a later plan).
pub const ENEMY_GEAR_CHANCE: i32 = 25;
/// The player heals 1 HP on their most hurt part every this many turns. GUESS.
pub const REGEN_TURNS: u64 = 6;
/// Creatures the test hall (`Game::arena`) starts with.
pub const ARENA_ENEMIES: usize = 2;
/// New enemies spawn at least this far from the player. GUESS.
const SPAWN_MIN_DISTANCE: i32 = 12;
/// Percent chance that each part still attached to a creature when it dies
/// turns into mulch instead of dropping intact. GUESS.
pub const MULCH_CHANCE: i32 = 70;
/// Healing a part to full with mulch takes 1 turn, like grafting. GUESS.
pub const HEAL_COST: i32 = TURN;
/// Growing a new slot with mulch takes 1 turn. GUESS.
pub const GROW_SLOT_COST: i32 = TURN;
/// Healing every part at once takes 1 turn. GUESS (design changes 5).
pub const HEAL_ALL_COST: i32 = TURN;
/// Growing a basic part into an empty slot takes 1 turn. GUESS.
pub const GROW_PART_COST: i32 = TURN;
/// Upgrading a part takes 1 turn. GUESS.
pub const UPGRADE_PART_COST: i32 = TURN;
/// Threat colours: a creature with this share of the player's total
/// effectiveness or less is full green, equal is yellow, and the inverse
/// (2x) or more is full red. GUESS (creature roster rules).
pub const THREAT_GREEN_RATIO: f32 = 0.5;

/// Where a creature sits on the green (0.0) to yellow (0.5) to red (1.0)
/// threat scale, from its total effectiveness over the player's. Even
/// steps on a log scale: 0.5x = 0, 1x = 0.5, 2x = 1.
pub fn threat_level(ratio: f32) -> f32 {
    if ratio <= 0.0 {
        return 0.0;
    }
    let span = (1.0 / THREAT_GREEN_RATIO).ln();
    (0.5 + 0.5 * ratio.ln() / span).clamp(0.0, 1.0)
}
/// Mulching a spare part from the inventory or the floor takes 1 turn,
/// like healing. GUESS.
pub const MULCH_PART_COST: i32 = TURN;
/// A blunt hit also deals this share of its damage (rounded up) to the part
/// the target hangs from (design doc).
pub const BLUNT_SPILLOVER: f32 = 0.10;
/// A sharp hit severs outright with this share of the target's missing HP
/// percent as its chance (design doc: 60% missing gives 6%).
pub const SEVER_FACTOR: f32 = 0.10;

/// "bites", "scratches", "claws at": the verb for "the hound ___ your arm".
/// Only its first word changes.
fn third_person(verb: &str) -> String {
    let (first, rest) = verb.split_at(verb.find(' ').unwrap_or(verb.len()));
    let ending = if ["ch", "sh", "s", "x", "z"].iter().any(|end| first.ends_with(end)) { "es" } else { "s" };
    format!("{first}{ending}{rest}")
}

/// "bites at", "claws at", "latches onto": a blow that is on its way. Some
/// verbs already end in the word that leads to the target.
fn toward(verb: &str) -> String {
    let leads = [" at", " onto"].iter().any(|end| verb.ends_with(end));
    if leads {
        verb.to_string()
    } else {
        format!("{verb} at")
    }
}

/// The verb for thrown attacks in the combat log ("You strike the rat's
/// head with your knife").
const THROW_VERB: &str = "strike";

/// A thrown or fired thing in flight. Short-lived, one at a time: the
/// size gap (a part now carries a ring too) costs nothing.
#[allow(clippy::large_enum_variant)]
enum Projectile {
    Part(Part),
    Gear(Gear),
    /// One potion (shatters wherever it ends up) or organ (lands).
    Consumable(crate::consumables::Consumable),
}

/// A ranged hit chance: the normal hit chance minus `falloff` percent per
/// tile beyond the first, rounded, never below 5% (GUESS: same floor as
/// the hit formula).
pub fn ranged_chance(base: i32, falloff: f32, distance: i32) -> i32 {
    let drop = (falloff * (distance - 1).max(0) as f32).round() as i32;
    (base - drop).max(5)
}

/// Chance in percent (0 to 10) that a sharp hit severs a part outright,
/// from the part's HP before the hit: 10% of its missing HP percent.
pub fn sever_chance(hp: i32, max_hp: i32) -> f32 {
    if max_hp <= 0 {
        return 0.0;
    }
    let missing = (max_hp - hp).clamp(0, max_hp) as f32 / max_hp as f32 * 100.0;
    missing * SEVER_FACTOR
}

/// Extra damage a blunt hit deals to the part the target hangs from: 10% of
/// the hit, rounded up, so any hit that does damage spills at least 1.
pub fn blunt_spillover(damage: i32) -> i32 {
    if damage <= 0 {
        0
    } else {
        (damage as f32 * BLUNT_SPILLOVER).ceil() as i32
    }
}

/// Points for display: "10" when whole, "2.5" otherwise.
pub fn fmt_points(points: f32) -> String {
    let tenths = (points * 10.0).round() / 10.0;
    if tenths.fract() == 0.0 {
        format!("{}", tenths as i64)
    } else {
        format!("{tenths:.1}")
    }
}

/// The 8 compass directions as (dx, dy).
pub const DIRECTIONS: [(i32, i32); 8] = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];

/// Index in `list` of the `i`th entry lying on the tile `pos`.
fn nth_at<T>(list: &[((i32, i32), T)], pos: (i32, i32), i: usize) -> Option<usize> {
    list.iter().enumerate().filter(|(_, (p, _))| *p == pos).nth(i).map(|(idx, _)| idx)
}

fn target_fallback(body: &Body) -> PartId {
    body.parts.first().map_or(0, |p| p.id)
}

/// The approved hit formula from the design doc:
/// `min(100, max(5, 60 + 5(Acc - Eva) + 8(Sdef - Satt)))` percent.
pub fn hit_chance(accuracy: i32, evasion: i32, defender_size: i32, attack_size: i32) -> i32 {
    (60 + 5 * (accuracy - evasion) + 8 * (defender_size - attack_size)).clamp(5, 100)
}

/// The species roster (`Species`, `Species::ALL`, and per-species data
/// such as tier, name and body) is one table in `creatures::roster`.
pub use crate::creatures::roster::Species;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub seed: u64,
    /// The seed was asked for, by its code or `--seed=`: the run goes on the
    /// high scores for those (Chig).
    #[serde(default)]
    pub seeded: bool,
    pub map: Map,
    /// Index 0 is always the player.
    pub actors: Vec<Actor>,
    /// Loose parts lying on the floor.
    pub floor: Vec<((i32, i32), Part)>,
    pub inventory: Vec<Part>,
    /// Carried gear. Shares the inventory capacity with `inventory`.
    pub gear: Vec<Gear>,
    /// Gear lying on the floor.
    pub floor_gear: Vec<((i32, i32), Gear)>,
    /// Carried potion and organ stacks (one carry slot each).
    pub consumables: Vec<crate::consumables::Consumable>,
    /// Potions and organs lying on the floor.
    pub floor_consumables: Vec<((i32, i32), crate::consumables::Consumable)>,
    /// The run's potion looks, organ traits and what the player knows.
    pub lore: crate::consumables::Lore,
    /// Mulch lying on the floor, at most one pile per tile.
    pub mulch_piles: Vec<((i32, i32), u32)>,
    /// The player's mulch, spent on healing parts and growing slots.
    pub mulch: u32,
    /// Percent chance each attached part of a killed creature becomes mulch.
    /// `MULCH_CHANCE` in play; tests may set it to 0 or 100.
    pub mulch_chance: i32,
    /// Percent chance a new animal spawns with gear. `ENEMY_GEAR_CHANCE`
    /// in play; tests may set it to 0 or 100.
    pub enemy_gear_chance: i32,
    pub log: Vec<String>,
    /// The turn each line of `log` belongs to (`Game::log_turn`).
    #[serde(default)]
    pub log_turns: Vec<u64>,
    /// The turn the player's action under way will be, 0 between actions.
    #[serde(skip)]
    turn_under_way: u64,
    /// Goes up with everything the player does to the run, free actions and
    /// settings included, so that `autosave` sees what took no turn.
    #[serde(skip)]
    pub changes: u64,
    /// What the last action did to whoever the player can see, for the map
    /// to show. The UI takes them; nothing in the rules reads them.
    #[serde(skip)]
    pub hits: Vec<Hit>,
    /// What the last action sounded like, for `audio` to play. The window
    /// code takes them; nothing in the rules reads them.
    #[serde(skip)]
    pub cues: Vec<cues::Cue>,
    pub score: f32,
    pub kills: u32,
    pub player_turns: u64,
    pub state: RunState,
    /// How the run ended, a victory too.
    pub cause_of_death: Option<String>,
    /// The player's total effectiveness when the floor (for now, the map)
    /// was made: threat colours compare against it for the whole floor.
    pub floor_effectiveness: f32,
    /// The temperament each species rolled for this run, parallel to
    /// `Species::ALL` (`Game::species_temperament`).
    #[serde(with = "crate::save::temperaments")]
    pub temperaments: Vec<Temperament>,
    /// Set while a creature out of the player's sight acts against
    /// another creature: nothing is logged.
    mute: bool,
    /// The id of the actor whose turn is under way, from the start of the
    /// turn to the end of its `end_turn_effects` (None between turns). A
    /// status put on that actor meanwhile is fresh (`Status::fresh`).
    acting: Option<u32>,
    /// The floor number, from 1. It drives every budget (Chig).
    pub depth: u32,
    /// The floor's look and what lives there (`theme`).
    #[serde(default)]
    pub theme: Theme,
    /// The floors entered so far and what each looked like. A save from
    /// before 0.5.2 has none of its earlier ones.
    #[serde(default)]
    pub themes_taken: Vec<(u32, Theme)>,
    /// The `--theme=` flag: every floor has this theme.
    #[serde(default)]
    pub only_theme: Option<Theme>,
    /// The floor's rooms (empty in the arena).
    pub rooms: Vec<Room>,
    /// The stairs down, if the map has any.
    pub stairs: Option<(i32, i32)>,
    /// Index into `rooms` of the stairs room.
    pub stairs_room: Option<usize>,
    /// Where the player arrived on this floor, and that room.
    pub arrival: (i32, i32),
    pub arrival_room: Option<usize>,
    /// Tiles shown as in view right now, row by row (`Map::index`): what
    /// the player sees with their own eyes plus what the stairs show
    /// (`floors::STAIRS_VISION`). `Game::in_view` reads it.
    pub visible: Vec<bool>,
    /// Tiles the player sees with their own eyes right now: the part of
    /// `visible` that counts for aiming, shooting, the log and whatever
    /// else needs the player's own line of sight (`Game::player_sees`).
    pub own_view: Vec<bool>,
    /// Tiles the player has seen on this floor.
    pub explored: Vec<bool>,
    /// What the player last saw lying on this floor's tiles, which is what
    /// the remembered ones show (`last_seen`). None in the arena, and in a
    /// save from before 0.5.9 until the first turn.
    #[serde(default)]
    pub last_seen: Option<last_seen::LastSeen>,
    /// The floor's creature types: 3 low, 2 medium, the loner, then the
    /// backfill type, then the guardian form if the guardian is a mutant, then a
    /// vault's guard if there is one.
    pub kinds: Vec<Kind>,
    /// The floor's vault, nest and shrine (at most two of them).
    #[serde(default)]
    pub special: Vec<special_rooms::SpecialRoom>,
    /// The boss of a boss floor and its arena's gate.
    #[serde(default)]
    pub boss: Option<boss_floor::BossFight>,
    /// How far the run is with the aliens, and the fight under way.
    #[serde(default)]
    pub alien_fights: alien_fights::AlienFights,
    /// How long the fight in a boss's arena or with the aliens has gone on.
    #[serde(default)]
    pub drawn_out: Option<drawn_out::DrawnOut>,
    /// How far this floor is fed, 0 to `feeding::MAX_FED`.
    #[serde(default)]
    pub fed: u32,
    /// The packs that roam a Hunting Grounds floor.
    #[serde(default)]
    pub hunting_packs: Vec<hunting_packs::HuntingPack>,
    /// Tier 3 creatures on their way down after the player.
    pub followers: Vec<Follower>,
    /// The player has been in another room since arriving: followers'
    /// countdowns run.
    pub left_arrival: bool,
    /// Player turns spent on this floor (backfill timer).
    pub floor_turns: u64,
    /// The fixed test hall (`Game::arena`): no floors, rooms or field of
    /// view, for the `--arena` flag, tests and the balance sim.
    pub arena: bool,
    /// The player's dig in and disguise (`player_stealth`).
    pub stealth: player_stealth::Stealth,
    rng: Rng,
    ids: IdGen,
    next_actor_id: u32,
    /// Creature rule state for the floor or run: b2, rl3, ud3_corpses,
    /// t3_noticed (`rule_state`).
    pub rules: WorldRules,
    /// The player's ability settings (`abilities`).
    pub abilities: Abilities,
    /// The player's allies: brood uses, who to fight (`allies`).
    pub allies: allies::AllyState,
    /// Pieces of junk that lay on the run's floors so far (`junk`).
    #[serde(default)]
    pub junk_placed: u32,
    /// Uniques already made this run (one of each at most).
    #[serde(with = "crate::save::by_name")]
    pub uniques_found: Vec<&'static str>,
    /// Item generation, scope B: moulting armour per actor.
    pub item_def: item_defence::ItemDefState,
    /// Item generation, weapon hit side (`item_hits`).
    pub item_hits: ItemHits,
    /// The creatures seen and killed this run, for the run screen (`journal`).
    #[serde(default)]
    pub journal: journal::Journal,
    /// The run began in the tutorial, so its first body isn't the one of its
    /// subject code (`crate::first_run`).
    #[serde(default)]
    pub from_tutorial: bool,
    /// Set in the tutorial, which is never saved.
    #[serde(skip)]
    pub tutorial: Option<tutorial::Tutorial>,
}

/// The first line of every run (Chig).
const OPENING: &str =
    "You awake, your form feeling vaguely different from what you were before. The feeling passes quickly.";

impl Game {
    /// A new run: floor 1 of generated floors.
    #[cfg(test)]
    pub fn new(seed: u64) -> Game {
        Game::new_themed(seed, None)
    }

    /// A new run whose every floor has the theme given (`--theme=`, for
    /// testing), if one is.
    pub fn new_themed(seed: u64, only: Option<Theme>) -> Game {
        let mut game = Game::base(seed, Map::solid(3, 3), (1, 1));
        game.only_theme = only;
        game.enter_floor(1);
        game.message(OPENING.to_string());
        game.message("Tab opens your body. Sever limbs, take them, and graft them on.".to_string());
        game.note_special_rooms();
        game.check_t3_notice();
        game
    }

    /// The fixed test hall: one hand-made map, two tier 1 creatures and
    /// some gear, everything in plain sight. Used by the `--arena` flag,
    /// the tests and the balance sim.
    pub fn arena(seed: u64) -> Game {
        let (map, start) = Map::from_ascii(MAP_ASCII);
        let mut game = Game::base(seed, map, start.expect("map has an @ start"));
        game.arena = true;
        for _ in 0..ARENA_ENEMIES {
            game.spawn_arena_enemy();
        }
        game.scatter_gear(FLOOR_GEAR_COUNT);
        game.update_fov();
        let parts = game.player().body.parts.len();
        game.message(format!("You wake in a stone maze, a body of {parts} parts. Things are hunting you."));
        game.message("Tab opens your body. Sever limbs, take them, and graft them on.".to_string());
        game
    }

    /// The player and an otherwise empty game on `map`.
    fn base(seed: u64, map: Map, start: (i32, i32)) -> Game {
        let mut rng = Rng::new(seed);
        let mut ids = IdGen::default();
        let mut body = body::random_start(&mut ids, &mut rng);
        // Only the player's body remembers its bought slot layout.
        body.remember_slots();
        body.limbs_hold = true;
        let player = Actor { energy: ACT_THRESHOLD, ..Actor::blank(PLAYER_ID, None, start, body) };
        let mut game = Game {
            seed,
            seeded: false,
            map,
            actors: vec![player],
            floor: Vec::new(),
            inventory: Vec::new(),
            gear: Vec::new(),
            floor_gear: Vec::new(),
            consumables: Vec::new(),
            floor_consumables: Vec::new(),
            lore: crate::consumables::Lore::new(seed),
            mulch_piles: Vec::new(),
            mulch: 0,
            mulch_chance: MULCH_CHANCE,
            enemy_gear_chance: ENEMY_GEAR_CHANCE,
            log: Vec::new(),
            log_turns: Vec::new(),
            turn_under_way: 0,
            changes: 0,
            hits: Vec::new(),
            cues: Vec::new(),
            score: 0.0,
            kills: 0,
            player_turns: 0,
            state: RunState::Playing,
            cause_of_death: None,
            floor_effectiveness: 0.0,
            temperaments: Vec::new(),
            mute: false,
            acting: None,
            depth: 1,
            theme: Theme::Halls,
            themes_taken: Vec::new(),
            only_theme: None,
            rooms: Vec::new(),
            stairs: None,
            rules: WorldRules::default(),
            abilities: Abilities::default(),
            allies: allies::AllyState::default(),
            stairs_room: None,
            arrival: start,
            arrival_room: None,
            visible: Vec::new(),
            own_view: Vec::new(),
            explored: Vec::new(),
            last_seen: None,
            kinds: Vec::new(),
            special: Vec::new(),
            boss: None,
            alien_fights: Default::default(),
            drawn_out: None,
            fed: 0,
            hunting_packs: Vec::new(),
            followers: Vec::new(),
            left_arrival: false,
            floor_turns: 0,
            arena: false,
            stealth: Default::default(),
            rng,
            ids,
            next_actor_id: 1,
            junk_placed: 0,
            uniques_found: Vec::new(),
            item_def: item_defence::ItemDefState::default(),
            item_hits: ItemHits::default(),
            journal: Default::default(),
            from_tutorial: false,
            tutorial: None,
        };
        game.roll_temperaments();
        game.mark_natural_parts(); // creature batch 2: moult regrows natural limbs only
        game.give_starting_head_gear();
        game.learn_equipped();
        game.floor_effectiveness = game.player().body.total_effectiveness();
        game.sync_abilities();
        game
    }

    /// A random entry of `from`, with one roll of the game RNG.
    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.rng.index(from.len())]
    }

    pub fn player(&self) -> &Actor {
        &self.actors[0]
    }

    pub fn message(&mut self, text: String) {
        // A fight between creatures the player can't see makes no noise.
        if self.mute {
            return;
        }
        // A save from before the turns were kept, or a log a test cleared.
        self.log_turns.resize(self.log.len(), 0);
        self.log_turns.push(self.player_turns.max(self.turn_under_way));
        self.log.push(text);
    }

    /// The turn line `i` of the log belongs to; 0 before the first, and
    /// for lines from before the game kept this.
    pub fn log_turn(&self, i: usize) -> u64 {
        self.log_turns.get(i).copied().unwrap_or(0)
    }

    /// Note a blow for the map to show, if the player can see whom it lands
    /// on and hears of it in the log.
    fn note_hit(&mut self, idx: usize, part: Option<PartId>, kind: HitKind) {
        let a = &self.actors[idx];
        if self.mute || !(a.is_player() || self.in_view(a.pos) && !self.out_of_sight(a)) {
            return;
        }
        let part = part.and_then(|id| a.shown_body().part(id)).map_or("", |p| p.name());
        let species = a.species.map_or("human", |s| s.name());
        let part = part.strip_prefix(species).map_or(part, str::trim_start).to_string();
        let hit = Hit { actor: a.id, pos: a.pos, part, kind };
        self.hits.push(hit);
    }

    pub fn actor(&self, id: u32) -> Option<&Actor> {
        self.actors.iter().find(|a| a.id == id)
    }

    pub fn actor_at(&self, pos: (i32, i32)) -> Option<&Actor> {
        // A swallowed actor (creature batch 2) is not on the map.
        self.actors.iter().find(|a| a.pos == pos && !a.swallowed())
    }

    fn index_of(&self, id: u32) -> Option<usize> {
        self.actors.iter().position(|a| a.id == id)
    }

    fn occupied(&self, pos: (i32, i32)) -> bool {
        self.actors.iter().any(|a| a.pos == pos)
    }

    /// Mulch lying on a tile (0 if none).
    pub fn mulch_at(&self, pos: (i32, i32)) -> u32 {
        self.mulch_piles.iter().find(|(p, _)| *p == pos).map_or(0, |(_, n)| *n)
    }

    /// Add mulch to the pile on a tile, starting one if needed.
    fn add_mulch(&mut self, pos: (i32, i32), amount: u32) {
        if amount == 0 {
            return;
        }
        match self.mulch_piles.iter_mut().find(|(p, _)| *p == pos) {
            Some((_, n)) => *n += amount,
            None => self.mulch_piles.push((pos, amount)),
        }
    }

    /// Pick up the mulch pile on the player's tile, if any.
    fn gather_mulch(&mut self) {
        let pos = self.player().pos;
        if let Some(i) = self.mulch_piles.iter().position(|(p, _)| *p == pos) {
            let (_, n) = self.mulch_piles.remove(i);
            self.mulch += n;
            self.message(format!("You gather {n} mulch."));
            self.cue_own(Sound::Handling(Handling::Mulch));
        }
    }

    /// Ids of enemies the player can currently see with their own eyes
    /// (the ones that can be aimed at). Creatures shown only by the
    /// stairs' view are not among them.
    pub fn visible_enemies(&self) -> Vec<u32> {
        self.actors
            .iter()
            .filter(|a| !a.is_player() && !a.allied() && !a.swallowed())
            .filter(|a| self.player_sees(a.pos) && !self.out_of_sight(a))
            .map(|a| a.id)
            .collect()
    }

    /// The energy scheduler: tick the world until the player can act again.
    /// Each tick every actor gains `speed` energy (at least 1), and any
    /// enemy at the threshold acts, possibly several times if it is fast.
    fn run_until_player_ready(&mut self) {
        loop {
            self.run_ticks();
            // A cocoon comes first, as for creatures (review 3): a player
            // in one (or spinning one now) neither loses the turn to a stun
            // nor panics; `player_act` passes the cocoon's turns.
            if self.state == RunState::Playing && self.actors[0].energy >= ACT_THRESHOLD && self.cocoon_skips(0) {
                break;
            }
            // A stunned or sleeping player's turn passes by itself.
            if !self.player_lost_turn() && !self.player_panics() {
                break;
            }
        }
    }

    fn run_ticks(&mut self) {
        while self.state == RunState::Playing && self.actors[0].energy < ACT_THRESHOLD {
            for i in 0..self.actors.len() {
                // The Sergeant takes no turns while he waits.
                if !self.actors[i].at_ease() {
                    self.actors[i].energy += self.actor_speed(&self.actors[i]).max(1);
                }
            }
            let ids: Vec<u32> = self.actors.iter().skip(1).map(|a| a.id).collect();
            for id in ids {
                while let Some(idx) = self.index_of(id) {
                    if self.state != RunState::Playing || self.actors[idx].energy < ACT_THRESHOLD {
                        break;
                    }
                    let before = self.actors[idx].pos;
                    self.acting = Some(id);
                    if !self.cocoon_skips(idx) && !self.loses_turn(idx) {
                        // A turn of its own: it may be frozen solid again.
                        self.actors[idx].status.recovering = false;
                        if !self.take_frightened_turn(idx) {
                            self.enemy_act(idx);
                        }
                    }
                    self.mute = false;
                    self.settle_terrain();
                    self.reveal_hidden_near(); // creature batch 2: burrowers and mimics
                    self.strike_leavers(id, before);
                    if self.state != RunState::Playing {
                        break;
                    }
                    if let Some(idx) = self.index_of(id) {
                        self.track_motion(idx, before);
                        let a = &mut self.actors[idx];
                        a.energy -= TURN + std::mem::take(&mut a.mind.extra_cost);
                        a.mind.since_hit = a.mind.since_hit.saturating_add(1);
                        // Enemies don't regenerate on their own, only
                        // through extras (a hound's nose), on the player's
                        // schedule: every `REGEN_TURNS` of their own turns.
                        a.turns += 1;
                        if a.turns.is_multiple_of(REGEN_TURNS) {
                            let bonus = a.body.regen_bonus();
                            a.body.regenerate(bonus);
                        }
                        self.rules_tick(idx); // creature rules: reactive, heads, brood, swell
                    }
                    self.end_turn_effects(id);
                }
            }
        }
    }

    /// `path_by` on foot.
    #[cfg(test)]
    pub fn path(&self, from: (i32, i32), to: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        self.path_by(Moves::ON_FOOT, from, to)
    }

    /// Shortest 8-directional path over the tiles a body that moves like
    /// `moves` can be on, excluding `from` and including `to`. A path never
    /// passes through a creature, but may end on one. A `wary` body's path
    /// goes round embers, but may end on them.
    pub fn path_by(&self, moves: Moves, from: (i32, i32), to: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        if from == to || !self.map.holds(to, moves.bold()) {
            return None;
        }
        let w = self.map.width;
        let idx = |p: (i32, i32)| (p.1 * w + p.0) as usize;
        let mut came_from: Vec<Option<(i32, i32)>> = vec![None; (w * self.map.height) as usize];
        // Where everyone stands, marked once: asking every actor about
        // every tile made a search across a big floor slow.
        let mut taken = vec![false; came_from.len()];
        for a in &self.actors {
            if self.map.in_bounds(a.pos.0, a.pos.1) {
                taken[idx(a.pos)] = true;
            }
        }
        let mut queue = VecDeque::from([from]);
        came_from[idx(from)] = Some(from);
        while let Some(cur) = queue.pop_front() {
            if cur == to {
                let mut path = vec![to];
                let mut step = to;
                while let Some(prev) = came_from[idx(step)] {
                    if prev == from {
                        break;
                    }
                    path.push(prev);
                    step = prev;
                }
                path.reverse();
                return Some(path);
            }
            for (dx, dy) in DIRECTIONS {
                let next = (cur.0 + dx, cur.1 + dy);
                if next != to && !self.map.holds(next, moves) || came_from[idx(next)].is_some() {
                    continue;
                }
                if next != to && taken[idx(next)] {
                    continue;
                }
                came_from[idx(next)] = Some(cur);
                queue.push_back(next);
            }
        }
        None
    }

    // ---- Helpers for the tutorial, tests and simulations ----

    pub fn set_player_body(&mut self, mut body: Body) {
        body.limbs_hold = true;
        self.actors[0].body = body;
        self.mark_natural_parts(); // creature batch 2: moult
    }

    pub fn ids(&mut self) -> &mut IdGen {
        &mut self.ids
    }

    /// The game's random number state, so tests can check that an action
    /// used no randomness.
    #[cfg(test)]
    pub fn rng_state(&self) -> String {
        format!("{:?}", self.rng)
    }

    /// Go on with another seed: other dice, and other floors from the next
    /// one on (the whole-run sim).
    #[cfg(test)]
    pub fn reseed(&mut self, seed: u64) {
        self.seed = seed;
        self.rng = Rng::new(seed);
    }

    /// One of every item on the player's tile (the `--gear` run flag).
    pub fn add_test_kit(&mut self) {
        let pos = self.player().pos;
        for def in items::ALL_GEAR.iter().copied().chain([&items::ROCK]).chain(junk::PIECES.iter().map(|p| &p.def)) {
            let g = Gear::new(self.ids.next(), def);
            self.floor_gear.push((pos, g));
        }
        self.message("Test kit: one of every item lies at your feet.".to_string());
    }
}

#[cfg(test)]
mod tests;
