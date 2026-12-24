//! Creature batch 3 (arthropods): the corroding bite
//! (`ExtraEffect::Corrode`, src/game/corrosion.rs).

use crate::body::{self, Body, PartId, CRAB_CARAPACE, CRAB_CLAW};
use crate::creatures::arthropods_b3::{self as ar3, CORROSIVE_SALIVA, RUST_MITE_HEAD};
use crate::game::{Action, Game, Species};
use crate::items::{self, Gear};
use crate::test_util::{all_of, logged, player_attack};

const ME: (i32, i32) = (3, 4);
const THERE: (i32, i32) = (4, 4);

/// An arena with the player's body `me` at `ME` and a frozen crab at
/// `THERE` (index 1).
fn vs_crab(seed: u64, me: impl FnOnce(&mut Game) -> Body) -> Game {
    let mut g = Game::arena(seed);
    let b = me(&mut g);
    g.set_player_body(b);
    g.actors[0].pos = ME;
    g.place_only_enemy(Species::Crab, THERE);
    g.actors[1].energy = -1_000_000_000;
    for p in g.actors[1].body.parts.iter_mut() {
        p.hp += 200;
    }
    g.log.clear();
    g
}

/// Bites (aimed at `part`) until `n` land; returns how many landed.
fn bite_until(g: &mut Game, atk: usize, part: PartId, n: usize) -> usize {
    let crab = g.actors[1].id;
    let mut landed = 0;
    for _ in 0..200 {
        let before = g.log.len();
        g.player_act(Action::Attack { target: crab, attack: atk, aim: Some(part) });
        g.actors[0].energy = 0;
        let hit = g.log[before..].iter().any(|l| l.starts_with("You bite the crab's") && !l.contains("and miss"));
        landed += hit as usize;
        if landed >= n {
            break;
        }
    }
    landed
}

#[test]
fn each_landed_bite_strips_one_armour_down_to_zero() {
    let mut g = vs_crab(1, |g| ar3::giant_rust_mite(g.ids()));
    let carapace = all_of(&g.actors[1].body, &CRAB_CARAPACE)[0];
    assert_eq!(g.actors[1].body.protection(carapace), 2);
    let atk = player_attack(&g, &RUST_MITE_HEAD);
    assert_eq!(bite_until(&mut g, atk, carapace, 1), 1);
    // The redirect may move the hit elsewhere; only the struck part loses it.
    let hit_carapace = logged(&g, "The crab's crab carapace corrodes (protection 2 to 1).");
    if hit_carapace {
        assert_eq!(g.actors[1].body.protection(carapace), 1);
        assert_eq!(g.actors[1].body.part(carapace).unwrap().corroded, 1);
        assert!(g.actors[1].body.part(carapace).unwrap().tags().contains(&"corroded"));
    }
    // Enough bites take it to 0, and it stays there with no more lines.
    bite_until(&mut g, atk, carapace, 12);
    assert_eq!(g.actors[1].body.protection(carapace), 0, "{:#?}", g.log);
    assert_eq!(g.actors[1].body.raw_protection(carapace), 2);
    assert!(logged(&g, "corrodes (protection 1 to 0)."));
    let n = g.log.iter().filter(|l| l.contains("crab carapace corrodes")).count();
    assert_eq!(n, 2, "two lines for two points of armour: {:#?}", g.log);
}

#[test]
fn a_bite_that_armour_stops_still_corrodes() {
    // The crab's claw has 1 armour; a rust mite bite of 2-4 that lands on
    // it always corrodes, whatever it deals.
    let mut g = vs_crab(3, |g| ar3::giant_rust_mite(g.ids()));
    let claw = all_of(&g.actors[1].body, &CRAB_CLAW)[0];
    assert_eq!(g.actors[1].body.protection(claw), 1);
    let atk = player_attack(&g, &RUST_MITE_HEAD);
    for _ in 0..100 {
        bite_until(&mut g, atk, claw, 1);
        if g.actors[1].body.part(claw).is_some_and(|p| p.corroded > 0) {
            break;
        }
    }
    assert_eq!(g.actors[1].body.protection(claw), 0, "{:#?}", g.log);
}

#[test]
fn claws_and_fists_do_not_corrode() {
    // A human's fists on the crab: no corrosion, protection stays 2.
    let mut g = vs_crab(5, |g| body::human(g.ids()));
    let carapace = all_of(&g.actors[1].body, &CRAB_CARAPACE)[0];
    let crab = g.actors[1].id;
    let b = &g.player().body;
    let fist = b
        .attacks()
        .iter()
        .position(|a| b.part(a.source).is_some_and(|p| p.category() != body::Category::Head))
        .unwrap();
    for _ in 0..20 {
        g.player_act(Action::Attack { target: crab, attack: fist, aim: Some(carapace) });
        g.actors[0].energy = 0;
    }
    assert!(g.log.iter().any(|l| l.contains("crab's crab carapace with") && !l.contains("and miss")), "{:#?}", g.log);
    assert!(!logged(&g, "corrodes"));
    assert_eq!(g.actors[1].body.protection(carapace), 2);
}

#[test]
fn a_rust_mite_corrodes_the_players_helmet() {
    let mut corroded = false;
    for seed in 0..20 {
        let mut g = Game::arena(seed);
        let mut me = body::human(g.ids());
        let head = me.parts.iter().find(|p| p.category() == body::Category::Head).unwrap().id;
        let helmet = Gear::new(g.ids().next(), &items::HELMET);
        assert!(me.wear(head, helmet).is_ok());
        g.set_player_body(me);
        g.actors[0].pos = ME;
        g.place_only_enemy(Species::GiantRustMite, THERE);
        for p in g.actors[0].body.parts.iter_mut() {
            p.hp += 200;
        }
        for _ in 0..30 {
            g.player_act(Action::Wait);
        }
        if logged(&g, "Your human head corrodes (protection 2 to 1).") {
            assert!(g.player().body.protection(head) < 2);
            corroded = true;
            break;
        }
    }
    assert!(corroded, "the mite never bit the helmeted head");
}

#[test]
fn corrosive_fangs_are_a_rare_mutation_extra() {
    let (normal, rare) = crate::mutate::extra_pools();
    assert!(rare.iter().any(|(d, _)| std::ptr::eq(*d, &CORROSIVE_SALIVA)));
    assert!(!normal.iter().any(|(d, _)| std::ptr::eq(*d, &CORROSIVE_SALIVA)));
    // Its holder's bites corrode: a jumping spider with the fangs in place
    // of its eyes bites like a mite.
    let mut g = vs_crab(7, |g| {
        let mut b = ar3::giant_jumping_spider(g.ids());
        let eyes = all_of(&b, &ar3::EIGHT_EYES)[0];
        b.part_mut(eyes).unwrap().def = &CORROSIVE_SALIVA;
        b
    });
    let carapace = all_of(&g.actors[1].body, &CRAB_CARAPACE)[0];
    let atk = player_attack(&g, &ar3::JUMPING_SPIDER_HEAD);
    bite_until(&mut g, atk, carapace, 12);
    assert_eq!(g.actors[1].body.protection(carapace), 0, "{:#?}", g.log);
}

#[test]
fn the_corroding_bite_reads_in_the_ui() {
    let text = body::ExtraEffect::Corrode(1).describe();
    assert_eq!(text, "corroding bite (each bite strips 1 armour from the part it hits)");
    let found = crate::ui::keywords::find_keywords(&text);
    assert!(!found.is_empty(), "the keyword is highlighted");
}
