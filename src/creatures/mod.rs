//! All creature data: one folder per creature group, plus `shared`.
//!
//! - `roster.rs`: joins every folder's species rows into `Species` and
//!   `Species::ALL`.
//! - `all_parts.rs`: joins every folder's parts into `ALL_PARTS`, every
//!   part that can be grown or grafted.
//! - Each folder's `<folder>_list.rs`: its species rows and its parts.
//! - One folder per counted group (`Group::COUNTED`), each holding that
//!   group's parts and body builders, one file per batch: `arthropods`,
//!   `mundane_animals`, `dinosaurs`, `mythic_beasts`, `humanoids`,
//!   `oddities` (elementals, constructs and oddities), `serpents` (dragons
//!   and serpents), `undead`, `celestials`.
//! - `aliens`: the alien parts, which are in no list above.
//! - `shared`: extras and effect parts used across groups, point formulas,
//!   the human, builders and parts that several groups share, and the
//!   brood young.
//!
//! Every file module is re-exported here by name, so paths such as
//! `creatures::undead_b3::X` or `super::fantastic::Y` do not name the
//! folder. File names are unique across folders for that reason.
//! All stats are GUESS until the balance sim has run over them.

pub mod aliens;
pub mod arthropods;
pub mod celestials;
pub mod dinosaurs;
pub mod humanoids;
pub mod mundane_animals;
pub mod mythic_beasts;
pub mod oddities;
pub mod serpents;
pub mod shared;
pub mod undead;

// One row per species: `Species`, `Species::ALL` and their per-species data.
pub mod roster;
// `ALL_PARTS`: append only, order matters.
pub mod all_parts;
pub mod families;
// No species: the machines of the floors under the trial.
pub mod trial_machines;

pub use aliens::{alien_builder, alien_parts, conqueror_builder, conqueror_parts};
pub use arthropods::{arthropods_b2, arthropods_b3, arthropods_b4, arthropods_first, arthropods_ranged, bugs};
pub use celestials::{
    celestials_shared, celestials_tier1, celestials_tier2, celestials_tier3, celestials_tier4, celestials_tier5,
};
pub use dinosaurs::{dinos_a, dinos_b, dinos_b3, dinos_b4};
pub use humanoids::{humanoids_b1, humanoids_b2, humanoids_b3, humanoids_b4, humanoids_t3};
pub use mundane_animals::{mundane, mundane_b2, mundane_b3, mundane_b4, mundane_d2, mundane_first, mundane_ranged};
pub use mythic_beasts::{beasts_b1, beasts_b2, beasts_b3, beasts_b4, beasts_d2, beasts_ranged};
pub use oddities::{oddities_b1, oddities_b2, oddities_b3, oddities_b4};
pub use serpents::{serpents_b1, serpents_b2, serpents_b3, serpents_b4, serpents_d2};
pub use shared::{
    effects_a, effects_d1, fantastic, fantastic_b2, first_animals, mutation_extras, parts, points, points_el, ranged_e,
    rules_b2, young,
};
pub use undead::{undead_b1, undead_b2, undead_b3, undead_b4, undead_t3};

pub use effects_b::below;
pub use effects_d2::slither_stats;
pub use effects_d3::*;
pub use extras::*;
pub use extras_c::*;
use shared::{effects_b, effects_d2, effects_d3, extras, extras_c};
