//! Creature rule state, in one place.
//!
//! Every creature rule that needs to remember something between turns keeps
//! it here: per creature in [`ActorRules`] (`Actor::rules`), per floor or
//! run in [`WorldRules`] (`Game::rules`). Both derive `Default`, so a new
//! rule's state is one field below (its type deriving `Default`) and nothing
//! else: `Actor::blank` and `Game::base` start them with `default()`.
//!
//! Core state that is not one creature rule's (motion, reactive, statuses,
//! the AI's mind, items, allies) stays on `Actor` / `Game` itself.

use super::starfall::Star;
use super::terrain::TerrainState;
use super::undead_rules::{Corpse, UndeadState};
use super::{AlienState, D2State, D3State, GrabState, NatureState, NatureWorld, RiseState, RiseWorld, T3State};

/// One creature's rule state (`actor.rules`).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ActorRules {
    /// Heads regrowing (group D2, `regrowing_heads`).
    pub d2: D2State,
    /// Group D3 state: a crow's loot, a phoenix that has risen.
    pub d3: D3State,
    /// Creature batch 2: who holds or swallowed it (`grab`).
    pub grab: GrabState,
    /// Creature batch 2: burrow, brood, moult and the like (`natural_rules`).
    pub b2: NatureState,
    /// Tier 3 batch: disguise, stitched-by, called shots, rally (`tier3`).
    pub t3: T3State,
    /// Creature batch 3: times it has risen again (`grips_and_rising`).
    pub rl3: RiseState,
    /// Creature batch 3, undead: raised by Raise dead, limbs stolen
    /// (`undead_rules`).
    pub ud3: UndeadState,
    /// Water and chasms: where it last stood (`terrain`).
    pub terrain: TerrainState,
    /// Hive: turns it still comes for the player, called by an alarm
    /// (`hive`).
    pub alarmed: u32,
    /// Core: it is the player's copy, and leaves nothing (`trial::core`).
    pub copy: bool,
    /// Gallery: it only watches, and runs from the player (`trial::gallery`).
    pub watcher: bool,
    /// Workshop: it stands still until something wakes it (`statues`).
    pub statue: bool,
    /// Aerie: it waits over a chasm until it sees someone (`aerie`).
    pub perched: bool,
    /// Webs: the web that holds it (`webs`).
    pub webbed: Option<(i32, i32)>,
    /// Paradise: it leaves everyone alone until its room turns (`paradise`).
    /// Ask `Actor::is_calm`.
    pub calm: bool,
    /// Prison: turns of work left on its chains (`prison`). Ask
    /// `Actor::in_chains`.
    pub chains: u32,
    /// Prison: the player broke its chains, so it is their ally.
    pub freed: bool,
    /// Its own turn count when it last called a star down (`starfall`).
    pub last_star: Option<u64>,
    /// Its own turn count when it last shook a young loose (`strange_flesh`).
    pub last_hatch: Option<u64>,
    /// The floor its second pulse was spent on (`strange_flesh`).
    pub pulse_spent_on: Option<u32>,
    /// Its own turn count when it last stepped through a wall (`wall_step`).
    pub last_wall_step: Option<u64>,
    /// An alien, or something an alien shed (`alien_fighters`).
    pub alien: AlienState,
    /// A conqueror's special parts: what they hold and count
    /// (`conqueror_rules`).
    pub conqueror: super::conqueror_rules::ConquerorState,
    /// What its parts struck with lately while an oath bound it
    /// (`conqueror_rules`).
    pub sworn_strikes: Vec<super::conqueror_rules::SwornStrike>,
}

/// The game's rule state, for the floor or the run (`game.rules`).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct WorldRules {
    /// Creature batch 2 floor state: crawling parts, mimics (`natural_rules`).
    pub b2: NatureWorld,
    /// Creature batch 3 floor state: risers waiting to get up (`grips_and_rising`).
    pub rl3: RiseWorld,
    /// Creature batch 3, undead: where creatures died, for Raise dead
    /// (`undead_rules`).
    pub ud3_corpses: Vec<Corpse>,
    /// Creature batch 4: the player has been told this run that a floor
    /// holds a tier 3 mind (`t3_notice`).
    pub t3_noticed: bool,
    /// Hive: the pairs of rooms with a door between them (`hive`). Empty on
    /// other floors.
    pub hive_doors: Vec<(usize, usize)>,
    /// Paradise: the treasures and the rooms that have turned (`paradise`).
    pub calm: super::paradise::CalmWorld,
    /// Cloudtops: the wind and the clouds (`clouds`).
    pub clouds: super::clouds::CloudWorld,
    /// Bramble Maze: the hunter and its roar (`maze_hunter`).
    pub maze: super::maze_hunter::MazeWorld,
    /// Coils: the ways that close and open (`coils`).
    pub coils: super::coils::CoilWorld,
    /// Stars on their way down (`starfall`).
    pub stars: Vec<Star>,
    /// Jungle: the plants flattened by big bodies (`jungle`).
    pub trails: Vec<super::jungle::Trail>,
    /// Confluence: each room's element, in step with `Game::rooms`
    /// (`confluence`). Empty on other floors.
    pub room_elements: Vec<crate::element::Element>,
    /// The floors under the trial (`trial`).
    pub trial: super::trial::TrialWorld,
    /// Where a conqueror's ship fires next (`bombardment`).
    pub shelling: Option<super::bombardment::Shelling>,
}
