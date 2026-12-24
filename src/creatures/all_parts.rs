//! `ALL_PARTS`, the catalogue of every part template (re-exported as
//! `body::ALL_PARTS`). Each group lists its own parts in
//! `creatures/<group folder>/<group folder>_list.rs`; this file joins
//! them in a fixed order. Order matters: `part_index` and random growth
//! depend on it, so append a new part at the end of its group's list.

use crate::body::*;
use crate::creatures;

/// The end of the chain below: every group's parts, as `ALL_PARTS`.
macro_rules! parts_end {
    ([] $($parts:tt)*) => {
        /// Every part template in the game, for the part catalogue (growing
        /// and upgrading parts with mulch) and point-value checks.
        pub static ALL_PARTS: &[&PartDef] = &[$($parts)*];
    };
}

use super::arthropods::arthropods_list::arthropods_parts;
use super::celestials::celestials_list::celestials_parts;
use super::dinosaurs::dinosaurs_list::dinosaurs_parts;
use super::humanoids::humanoids_list::humanoids_parts;
use super::mundane_animals::mundane_animals_list::mundane_animals_parts;
use super::mythic_beasts::mythic_beasts_list::mythic_beasts_parts;
use super::oddities::oddities_list::oddities_parts;
use super::serpents::serpents_list::serpents_parts;
use super::shared::shared_list::shared_parts;
use super::undead::undead_list::undead_parts;

// Each group's macro adds its parts and hands everything to the next one:
// shared parts (the human first), then the groups in `Group` order.
shared_parts! {
    [arthropods_parts mundane_animals_parts dinosaurs_parts mythic_beasts_parts humanoids_parts oddities_parts
     serpents_parts undead_parts celestials_parts parts_end]
}
