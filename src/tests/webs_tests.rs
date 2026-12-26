//! The Webs floor (Chig, 2026-12-26): what a web holds, what gets out of it,
//! and how creatures go round. Who lives there and that the floor is whole
//! on foot is in `single_type_tests.rs` and `terrain_tests.rs`.

use crate::body::ExtraEffect;
use crate::creatures::bugs::ANT_LEG;
use crate::creatures::roster::Group;
use crate::creatures::FEATHERED_WINGS;
use crate::game::webs::{self, WEB_BREAK_CHANCE};
use crate::game::{Action, Game, Species, PLAYER_ID};
use crate::map::{distance, Tile};
use crate::mapgen::generate;
use crate::rng::Rng;
use crate::status::StatusKind;
use crate::test_util::{
    bare_arena, extra_with, give, graft, index, logged, par_seeds, spawn, sturdy, sturdy_player, toughen,
};
use crate::theme::Theme;

/// The bare hall, the player at (3, 4) and a web on each of `webs`.
fn webbed(seed: u64, webs: &[(i32, i32)]) -> Game {
    let mut g = bare_arena(seed, (3, 4));
    for t in webs {
        g.map.set(t.0, t.1, Tile::Web);
    }
    g
}

/// The player steps into a web at (4, 4).
fn caught(seed: u64) -> Game {
    let mut g = webbed(seed, &[(4, 4)]);
    assert!(g.player_act(Action::Move(1, 0)));
    assert_eq!(g.player().rules.webbed, Some((4, 4)), "never free in the turn they came");
    g
}

#[test]
fn a_web_holds_until_it_tears_at_40_percent_a_turn() {
    assert_eq!(WEB_BREAK_CHANCE, 40);
    let turns = par_seeds(0..400, |seed| {
        let mut g = caught(seed);
        let mut turns = 0;
        while g.player().rules.webbed.is_some() {
            assert!(!g.player_act(Action::Move(1, 0)), "no step");
            assert!(logged(&g, "You are caught in a web!"));
            assert!(g.player_act(Action::Wait));
            turns += 1;
        }
        assert!(logged(&g, "You tear free of the web."));
        assert_eq!(g.map.tile(4, 4), Tile::Floor, "the web is gone");
        assert!(g.player_act(Action::Move(1, 0)));
        turns
    });
    let mean = turns.iter().sum::<i32>() as f64 / turns.len() as f64;
    assert!((2.2..2.8).contains(&mean), "{mean} turns on average, 2.5 at 40%");
}

#[test]
fn whoever_is_held_can_still_fight() {
    let mut g = caught(1);
    sturdy_player(&mut g);
    let i = sturdy(&mut g, Species::Rat, (5, 4));
    let (id, hp) = (g.actors[i].id, |g: &Game, id| g.actor(id).unwrap().body.parts.iter().map(|p| p.hp).sum::<i32>());
    let before = hp(&g, id);
    for _ in 0..12 {
        g.actors[0].rules.webbed = Some((4, 4));
        g.map.set(4, 4, Tile::Web);
        assert!(g.player_act(Action::Move(1, 0)), "a bump works");
    }
    assert!(hp(&g, id) < before);
}

#[test]
fn a_leap_does_not_get_out_and_fliers_are_held_too() {
    let mut g = webbed(1, &[(4, 4)]);
    graft(&mut g, 0, extra_with(ExtraEffect::Leap(3, 1)), None);
    graft(&mut g, 0, &FEATHERED_WINGS, None);
    assert!(g.player_act(Action::Move(1, 0)));
    assert!(g.player().rules.webbed.is_some());
    assert!(!g.player_act(Action::Leap { dx: 1, dy: 0 }));
    assert_eq!(g.player().pos, (4, 4));
}

#[test]
fn two_working_arthropod_legs_walk_over_webs() {
    let mut g = webbed(1, &[(4, 4), (5, 4)]);
    let legs = [graft(&mut g, 0, &ANT_LEG, None), graft(&mut g, 0, &ANT_LEG, None)];
    assert!(!webs::holds(&g.player().body));
    assert!(g.player_act(Action::Move(1, 0)) && g.player_act(Action::Move(1, 0)));
    assert_eq!(g.map.tile(4, 4), Tile::Web, "and leave them whole");
    // One leg lost on the web: it holds after all.
    g.actors[0].body.sever(legs[0]);
    assert!(webs::holds(&g.player().body));
    assert!(g.player_act(Action::Wait));
    assert!(logged(&g, "You are caught in a web!"));
}

#[test]
fn fire_burns_a_web_and_whoever_burns_is_not_held() {
    let mut g = webbed(1, &[(4, 4)]);
    give(&mut g, 0, StatusKind::Burning, 1, 9);
    assert!(g.player_act(Action::Move(1, 0)));
    assert!(g.player().rules.webbed.is_none() && g.map.tile(4, 4) == Tile::Floor);
    assert!(logged(&g, "You burn through the web."));
    // Set on fire while held.
    let mut g = caught(1);
    give(&mut g, 0, StatusKind::Burning, 1, 9);
    assert!(g.player_act(Action::Wait));
    assert!(g.player().rules.webbed.is_none() && g.map.tile(4, 4) == Tile::Floor);
}

#[test]
fn a_shove_into_a_web_is_caught_and_a_shove_out_tears_it() {
    let mut g = webbed(1, &[(5, 4)]);
    let i = sturdy(&mut g, Species::Rat, (4, 4));
    let id = g.actors[i].id;
    g.test_knock_back(PLAYER_ID, id, 1);
    g.settle_webs();
    assert_eq!(g.actor(id).unwrap().rules.webbed, Some((5, 4)));
    g.actors[0].pos = (4, 4);
    g.test_knock_back(PLAYER_ID, id, 1);
    g.settle_webs();
    let a = g.actor(id).unwrap();
    assert!(a.pos == (6, 4) && a.rules.webbed.is_none() && g.map.tile(5, 4) == Tile::Floor);
}

/// A wall of webs with a way round at its far end.
#[test]
fn creatures_a_web_would_hold_go_round_and_spiders_go_across() {
    let wall: Vec<(i32, i32)> = (1..9).map(|y| (6, y)).collect();
    for (species, across) in [(Species::Wolf, false), (Species::GiantSpider, true)] {
        let mut g = webbed(2, &wall);
        assert!(g.map.is_walkable(6, 9), "the way round");
        sturdy_player(&mut g);
        let i = spawn(&mut g, species, (9, 4));
        g.actors[i].body.parts.iter_mut().for_each(|p| p.hp = p.max_hp());
        let id = g.actors[i].id;
        let mut on_web = false;
        for _ in 0..30 {
            toughen(&mut g);
            g.player_act(Action::Wait);
            let a = g.actor(id).unwrap();
            assert!(a.rules.webbed.is_none(), "{} is never caught", species.name());
            on_web |= g.map.tile(a.pos.0, a.pos.1) == Tile::Web;
            if distance(a.pos, g.player().pos) == 1 {
                break;
            }
        }
        let a = &g.actors[index(&g, id)];
        assert_eq!(distance(a.pos, g.player().pos), 1, "{} got here", species.name());
        assert_eq!(on_web, across, "{}", species.name());
    }
}

#[test]
fn webs_hang_between_pillars_and_most_arthropods_cross_them() {
    let per_floor = par_seeds(0..200, |seed| {
        let lay = generate(Theme::Webs, &mut Rng::new(seed));
        let webs = lay.map.tiles_of(Tile::Web);
        for t in &webs {
            // Along the web both ways: more web, then a pillar.
            let ends = |d: (i32, i32)| {
                let mut at = *t;
                while lay.map.tile(at.0, at.1) == Tile::Web {
                    at = (at.0 + d.0, at.1 + d.1);
                }
                lay.map.tile(at.0, at.1) == Tile::Wall
            };
            assert!(ends((1, 0)) && ends((-1, 0)) || ends((0, 1)) && ends((0, -1)), "seed {seed}: {t:?} hangs loose");
        }
        webs.len()
    });
    let mean = per_floor.iter().sum::<usize>() / per_floor.len();
    println!("{mean} tiles of web a floor");
    assert!(mean >= 40);
    let mut ids = crate::body::IdGen::default();
    let held: Vec<&str> = Species::ALL
        .iter()
        .filter(|s| s.group() == Group::Arthropod && webs::holds(&s.body(&mut ids)))
        .map(|s| s.name())
        .collect();
    println!("held by webs: {held:?}");
    assert!(held.len() <= 8, "{held:?}");
    for s in Species::ALL.iter().filter(|s| s.group() != Group::Arthropod) {
        let b = s.body(&mut ids);
        if !webs::holds(&b) {
            println!("{} ({}) isn't held", s.name(), s.group().name());
        }
    }
    assert!(webs::holds(&crate::body::human(&mut ids)));
}
