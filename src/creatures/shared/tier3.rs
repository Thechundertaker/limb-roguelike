//! Tier 3 batch (handoff/tier3-creatures-behaviours-handoff.md, part A):
//! the five species born at intelligence tier 3, split by creature group.
//! This file keeps the batch's body test (its part helpers are now the
//! shared ones in `creatures::parts`); the creatures are in
//! `humanoids_t3` (rakshasa, ogre, sphinx) and `undead_t3` (lich,
//! dullahan). Their own rules (lich stitching, dullahan head-taking,
//! rakshasa disguise, ogre tier drop) are in src/game/tier3.rs. Every stat
//! is a GUESS, tuned in the sim.

#[cfg(test)]
mod tests {
    use crate::body::*;
    use crate::creatures::bugs::tests::{check_body, print_stats};
    use crate::creatures::humanoids_t3::*;
    use crate::creatures::undead_t3::*;

    #[test]
    fn tier3_bodies_are_well_formed() {
        let mut ids = IdGen::default();
        for (name, b, size) in [
            ("sphinx", sphinx(&mut ids), 4),
            ("lich", lich(&mut ids), 2),
            ("dullahan", dullahan(&mut ids), 3),
            ("rakshasa", rakshasa(&mut ids), 3),
            ("three-headed ogre", three_headed_ogre(&mut ids), 4),
        ] {
            check_body(name, &b, size);
            print_stats(name, &b);
            assert_eq!(b.intelligence_tier(), 3, "{name}");
        }
        // Its neck is empty.
        let d = dullahan(&mut ids);
        let torso = d.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
        assert!(torso.free_slot(Category::Head).is_some());
        let ogre = three_headed_ogre(&mut ids);
        assert_eq!(ogre.intelligence(), 12.0);
        assert_eq!(ogre.parts.iter().filter(|p| p.category() == Category::Head).count(), 3);
    }
}
