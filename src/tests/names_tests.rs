//! Creature names (Chig 2026-12-20): an element swap replaces the element
//! word already in a species name, and each floor's loner and mutant guardian
//! get a personal name after their type.

use crate::element::Element;
use crate::game::{Game, Species};
use crate::mutate::{finish_handmade_kind, History, Role};

fn elemented_name(species: Species, e: Element) -> &'static str {
    let body = species.body(&mut crate::body::IdGen::default());
    let history = History { element: Some(e), ..History::default() };
    finish_handmade_kind(species, body, history).name
}

#[test]
fn an_element_swap_replaces_the_element_word() {
    assert_eq!(elemented_name(Species::GiantFireAnt, Element::Water), "giant water ant");
    assert_eq!(elemented_name(Species::GiantFireAnt, Element::Lightning), "giant lightning ant");
    assert_eq!(elemented_name(Species::StoneGolem, Element::Fire), "fire golem");
    assert_eq!(elemented_name(Species::RockKraken, Element::Metal), "metal kraken");
    assert_eq!(elemented_name(Species::GiantWaterBug, Element::Wood), "giant wood bug");
}

#[test]
fn the_same_element_keeps_the_species_name() {
    assert_eq!(elemented_name(Species::GiantFireAnt, Element::Fire), "giant fire ant");
    // Creature batch 3: the stone golem is now the element-less "golem",
    // named for the element it picks (earth reads "stone golem").
    assert_eq!(elemented_name(Species::StoneGolem, Element::Earth), "stone golem");
}

#[test]
fn a_name_without_an_element_word_still_takes_the_element_in_front() {
    assert_eq!(elemented_name(Species::Rat, Element::Fire), "fire rat");
    assert_eq!(elemented_name(Species::GiantAnt, Element::Water), "water giant ant");
}

/// Floors 1 to 3 of a few runs: the loner and a lone mutant guardian are
/// named, everything else is not, and the name follows the type.
#[test]
fn loners_and_mutant_guardians_get_personal_names() {
    let (mut loners, mut guardians) = (0, 0);
    for seed in 0..12u64 {
        let mut g = Game::new(seed);
        for depth in 1..=3 {
            if depth > 1 {
                g.actors.retain(|a| !a.body.has_seal());
                let stairs = g.stairs.expect("stairs");
                let p = g.actors.iter_mut().find(|a| a.is_player()).expect("player");
                p.pos = stairs;
                assert!(g.player_act(crate::game::Action::Descend));
            }
            // A Hive's queen or king is one of a kind among her workers.
            let ruler = |a: &crate::game::Actor| {
                g.theme == crate::theme::Theme::Hive
                    && a.species.unwrap().name().contains(" queen") | a.species.unwrap().name().contains(" king")
            };
            let guardian_copies = g.actors.iter().filter(|a| a.role == Some(Role::Guardian)).count();
            let mut given = Vec::new();
            for a in g.actors.iter().filter(|a| !a.is_player()) {
                let named = match a.role {
                    Some(Role::Loner) => true,
                    Some(Role::Guardian) => guardian_copies == 1 || ruler(a),
                    _ => false,
                };
                assert_eq!(a.given.is_some(), named, "seed {seed} floor {depth}: {} ({:?})", a.name(), a.role);
                if let Some((name, full)) = a.given {
                    assert_eq!(full, format!("{} {name}", a.type_name()));
                    assert!(name.chars().next().unwrap().is_ascii_uppercase());
                    assert!(!given.contains(&name), "two creatures called {name}");
                    given.push(name);
                    match a.role {
                        Some(Role::Loner) => loners += 1,
                        _ => guardians += 1,
                    }
                }
            }
        }
    }
    assert!(loners >= 30 && guardians >= 6, "{loners} loners, {guardians} guardians named");
}

#[test]
fn the_same_seed_names_the_same_way() {
    let names = |seed| Game::new(seed).actors.iter().filter_map(|a| a.given.map(|g| g.1)).collect::<Vec<_>>();
    assert_eq!(names(5), names(5));
}

/// Every copy of a swarm guardian belongs to one named pack; nobody else does.
#[test]
fn a_swarm_guardian_shares_a_pack_name() {
    let mut packs = 0;
    for seed in 0..12u64 {
        let g = Game::new(seed);
        let guardian: Vec<_> = g.actors.iter().filter(|a| a.role == Some(Role::Guardian)).collect();
        assert!(g.actors.iter().all(|a| a.pack.is_none() || a.role == Some(Role::Guardian)));
        if guardian.len() < 2 {
            assert!(guardian.iter().all(|a| a.pack.is_none()), "seed {seed}: one creature is no pack");
            continue;
        }
        let pack = guardian[0].pack.expect("a pack name");
        assert!(guardian.iter().all(|a| a.pack == Some(pack)), "seed {seed}");
        assert!(guardian.iter().all(|a| a.name() == a.type_name()), "seed {seed}: the log keeps the plain name");
        packs += 1;
    }
    assert!(packs >= 2, "{packs} packs");
}
