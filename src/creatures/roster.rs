//! The species roster: one row per species with every per-species fact
//! that is plain data (tier, name, `--arena=` key, diet, group, families,
//! body builder). The rows live with their group, in
//! `creatures/<group folder>/<group folder>_list.rs`; this file joins the
//! groups' lists in a fixed order and the `roster!` macro turns them into
//! `Species`, `Species::ALL` and the per-species methods. Adding a
//! creature is one new row at the end of its group's list (plus its body
//! builder). Facts worked out from these (size class, glyph, bold) stay
//! as code in `game.rs`.
//!
//! ORDER MATTERS: `Species::ALL` holds the groups in `Group` order (young
//! last), each group's rows in the order they are written; spawns and
//! sims depend on it. Append rows at the end of a group's list.

use super::{
    arthropods_b2, arthropods_b3, arthropods_ranged, beasts_b1, beasts_b2, beasts_b3, beasts_ranged, bugs,
    celestials_tier1, celestials_tier2, celestials_tier3, celestials_tier4, celestials_tier5, dinos_a, dinos_b,
    dinos_b3, humanoids_b1, humanoids_b2, humanoids_b3, humanoids_t3, mundane, mundane_b2, mundane_b3, mundane_ranged,
    oddities_b1, oddities_b2, oddities_b3, serpents_b1, serpents_b2, serpents_b3, undead_b1, undead_b2, undead_b3,
    undead_t3, young,
};
use crate::body::{self, Body, IdGen};
use crate::item_roll::CreatureFamily;

/// What kind of animal a species is, for its temperament weights.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diet {
    Prey,
    Neutral,
    Predator,
}

/// The creature groups. Chig 2026-12-20: every group but `Young` holds the
/// same number of species.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Arthropod,
    Mundane,
    Dinosaur,
    MythicBeast,
    Humanoid,
    /// Elementals, constructs and oddities.
    Oddity,
    /// Dragons and serpents.
    Serpent,
    Undead,
    /// Angels and other dwellers of the sky and the stars.
    Celestial,
    /// Young a brood spawns (spiderling, hatchling, young locust); not counted.
    Young,
}

impl Group {
    #[cfg_attr(not(test), allow(dead_code))]
    pub const COUNTED: [Group; 9] = [
        Group::Arthropod,
        Group::Mundane,
        Group::Dinosaur,
        Group::MythicBeast,
        Group::Humanoid,
        Group::Oddity,
        Group::Serpent,
        Group::Undead,
        Group::Celestial,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Group::Arthropod => "arthropods",
            Group::Mundane => "mundane animals",
            Group::Dinosaur => "dinosaurs and prehistoric",
            Group::MythicBeast => "mythic beasts",
            Group::Humanoid => "humanoids",
            Group::Oddity => "elementals, constructs and oddities",
            Group::Serpent => "dragons and serpents",
            Group::Undead => "undead",
            Group::Celestial => "celestials",
            Group::Young => "young",
        }
    }
}

/// Defines `Species` and `Species::ALL` from one list, so the two cannot
/// drift apart: `ALL` holds every species in the order written here. Each
/// row also gives the species' per-species facts, which become the
/// methods below. `key` is optional and defaults to `name`. The length
/// of `ALL` is counted from the rows.
macro_rules! roster {
    ($(
        $sp:ident => {
            tier: $tier:expr,
            name: $name:expr,
            $(key: $key:expr,)?
            diet: $diet:ident,
            group: $group:ident,
            family: [$($family:ident),* $(,)?],
            body: $body:path $(,)?
        },
    )*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[derive(serde::Serialize, serde::Deserialize)]
        pub enum Species {
            $($sp,)*
        }

        impl Species {
            pub const ALL: [Species; [$(roster!(@unit $sp)),*].len()] = [$(Species::$sp,)*];

            /// How dangerous it is: tier 1 animals are the first-floor ones, and
            /// higher tiers only appear once the threat level reaches them.
            pub fn tier(self) -> u32 {
                match self {
                    $(Species::$sp => $tier,)*
                }
            }

            /// Name for the `--arena=` flag.
            pub fn key(self) -> &'static str {
                match self {
                    $(Species::$sp => roster!(@key $name $(, $key)?),)*
                }
            }

            pub fn name(self) -> &'static str {
                match self {
                    $(Species::$sp => $name,)*
                }
            }

            /// Prey, neutral or predator. GUESS per species: plant eaters and
            /// small things that mostly get eaten are prey; omnivores, scavengers
            /// and big or armoured grazers that stand their ground are neutral;
            /// hunters are predators. Exhaustive on purpose: a new species must be
            /// classed in its roster row.
            pub fn diet(self) -> Diet {
                match self {
                    $(Species::$sp => Diet::$diet,)*
                }
            }

            /// Which creature group the species belongs to (code layout and
            /// the per-group counts; the groups are kept the same size).
            pub fn group(self) -> Group {
                match self {
                    $(Species::$sp => Group::$group,)*
                }
            }

            /// Its creature family tags, for bane affixes
            /// (`creatures::families`). Every row names them, so a new
            /// species is given its families in its row.
            pub fn families(self) -> &'static [CreatureFamily] {
                match self {
                    $(Species::$sp => &[$(CreatureFamily::$family),*],)*
                }
            }

            pub fn body(self, ids: &mut IdGen) -> Body {
                match self {
                    $(Species::$sp => $body(ids),)*
                }
            }

            /// The module its body builder is written in (`beasts_b3` for
            /// `beasts_b3::tanuki`), so tests can pick a batch by file
            /// instead of by position in `ALL`.
            #[cfg(test)]
            pub fn builder_module(self) -> &'static str {
                match self {
                    $(Species::$sp => {
                        let path = stringify!($body);
                        let mut segs = path.rsplit("::").map(str::trim);
                        segs.next();
                        segs.next().unwrap_or(path)
                    })*
                }
            }
        }
    };
    (@unit $sp:ident) => { () };
    (@key $name:expr) => { $name };
    (@key $name:expr, $key:expr) => { $key };
}

/// The end of the chain below: every group's rows, handed to `roster!`.
macro_rules! roster_end {
    ([] $($rows:tt)*) => {
        roster! { $($rows)* }
    };
}

use super::arthropods::arthropods_list::arthropods_species;
use super::celestials::celestials_list::celestials_species;
use super::dinosaurs::dinosaurs_list::dinosaurs_species;
use super::humanoids::humanoids_list::humanoids_species;
use super::mundane_animals::mundane_animals_list::mundane_animals_species;
use super::mythic_beasts::mythic_beasts_list::mythic_beasts_species;
use super::oddities::oddities_list::oddities_species;
use super::serpents::serpents_list::serpents_species;
use super::shared::shared_list::shared_species;
use super::undead::undead_list::undead_species;

// Each group's macro adds its rows and hands everything to the next one,
// in `Group` order, young (`shared`) last.
arthropods_species! {
    [mundane_animals_species dinosaurs_species mythic_beasts_species humanoids_species oddities_species
     serpents_species undead_species celestials_species shared_species roster_end]
}
