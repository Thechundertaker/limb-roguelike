//! Creature family tags (Chig 29, item generation): bane affixes deal
//! extra damage to a body whose species carries the family. A species can
//! carry more than one (a griffin is a beast and a bird, a zombie dog is
//! undead and a beast). Tag meanings: the "Creature families" table in
//! handoff/item-generation-build-handoff.md. Which family each species
//! gets is a GUESS (the family-tags thread, 2026-12-21).
//!
//! Exhaustive on purpose, like `diet`: every roster row names its
//! families (`family: [..]` in its group's `_list.rs`).

use crate::game::Species;
use crate::item_roll::CreatureFamily as F;

/// The families of `species`, from its roster row.
pub fn families(species: Species) -> &'static [F] {
    species.families()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::roster::Group;

    #[test]
    fn every_family_is_carried() {
        for f in F::ALL {
            assert!(Species::ALL.iter().any(|s| families(*s).contains(&f)), "no species is a {}", f.name());
        }
    }

    #[test]
    fn tags_are_unique_and_only_oozes_go_without() {
        let untagged = [Species::Ooze, Species::GreenSlime, Species::AcidJelly, Species::DevouringBlob];
        for s in Species::ALL {
            let fs = families(s);
            assert_eq!(fs.is_empty(), untagged.contains(&s), "{}", s.name());
            for (i, f) in fs.iter().enumerate() {
                assert!(!fs[i + 1..].contains(f), "{} repeats {}", s.name(), f.name());
            }
        }
    }

    #[test]
    fn groups_carry_their_family() {
        for s in Species::ALL {
            let want = match s.group() {
                Group::Arthropod => Some(F::Bug),
                Group::Dinosaur => Some(F::Dinosaur),
                Group::Undead => Some(F::Undead),
                Group::Celestial => Some(F::Celestial),
                _ => None,
            };
            if let Some(f) = want {
                assert!(families(s).contains(&f), "{} lacks {}", s.name(), f.name());
            }
        }
    }
}
