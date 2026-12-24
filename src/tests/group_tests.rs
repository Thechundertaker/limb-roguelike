//! Creature groups (Chig 2026-12-20): every counted group has the same
//! size. The size itself is a census (`[species.group_size]` in
//! `snapshots.txt`; creature batch 4 took them all to 75).

use crate::creatures::roster::Group;
use crate::game::Species;

fn count(g: Group) -> usize {
    Species::ALL.iter().filter(|s| s.group() == g).count()
}

#[test]
fn every_counted_group_has_the_same_size() {
    let size = count(Group::COUNTED[0]);
    assert!(size > 0);
    for g in Group::COUNTED {
        assert_eq!(count(g), size, "{} has {} species, {} has {size}", g.name(), count(g), Group::COUNTED[0].name());
    }
    crate::tests::snapshot::snapshot("species.group_size", &size.to_string());
}

#[test]
fn young_are_the_only_uncounted_group() {
    for s in Species::ALL {
        if s.group() == Group::Young {
            assert!(
                matches!(s, Species::Spiderling | Species::Hatchling | Species::YoungLocust),
                "{} is young",
                s.name()
            );
        }
    }
}

/// A save names its parts, and loading looks them up in the list.
#[test]
fn every_part_of_every_species_is_in_the_parts_list() {
    let listed: std::collections::HashSet<&str> = crate::body::ALL_PARTS.iter().map(|d| d.name).collect();
    for s in Species::ALL {
        for p in &s.body(&mut crate::body::IdGen::default()).parts {
            assert!(listed.contains(p.def.name), "{} of the {}", p.def.name, s.name());
        }
    }
}
