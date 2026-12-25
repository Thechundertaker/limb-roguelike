//! The run's aliens: how they are built, what they live by, and how they
//! stand on a floor (`creatures::alien_builder`, `body::alien_core`,
//! `game::alien_fighters`).

use crate::body::*;
use crate::creatures::alien_builder::*;
use crate::creatures::alien_parts::*;
use crate::game::{Action, Cut, Game, RunState, Species, PLAYER_ID};
use crate::rng::Rng;
use crate::save;
use crate::test_util::*;

const ME: (i32, i32) = (3, 4);
/// A normal boss's points on a floor of the first fight, about.
const BUDGET: f32 = 60.0;

/// The run's alien number `which` next to the player, who stands alone with
/// nothing on.
fn facing(seed: u64, which: usize) -> (Game, usize) {
    let mut g = gearless_arena(seed, ME);
    g.actors.truncate(1);
    let id = g.add_alien(which, BUDGET, (ME.0 + 1, ME.1)).expect("one of five");
    let i = index(&g, id);
    (g, i)
}

fn core(g: &Game, i: usize) -> PartId {
    g.actors[i].body.core.expect("a core")
}

// ---- How they are built ----

#[test]
fn a_run_has_the_same_five_aliens_each_with_another_core() {
    for seed in 0..60 {
        let all = aliens_of_run(seed);
        let look = |a: &Alien| {
            (a.name, a.body(BUDGET).0.parts.iter().map(|p| (p.id, p.def.name, p.max_hp())).collect::<Vec<_>>())
        };
        assert_eq!(all.iter().map(look).collect::<Vec<_>>(), aliens_of_run(seed).iter().map(look).collect::<Vec<_>>());
        let mut kinds: Vec<Category> = Vec::new();
        let mut names = Vec::new();
        for a in &all {
            let body = a.body(BUDGET).0;
            let core = body.part(body.core.unwrap()).unwrap().category();
            assert!(!kinds.contains(&core) && !names.contains(&a.name), "seed {seed}");
            kinds.push(core);
            names.push(a.name);
        }
        assert_eq!(kinds.len(), 5);
    }
    assert_ne!(aliens_of_run(1)[0].name, aliens_of_run(2)[0].name);
}

#[test]
fn every_alien_is_whole_at_every_strength_and_can_fight() {
    par_seeds(0..150, |seed| {
        for a in aliens_of_run(seed) {
            for budget in [1.0, 45.0, 60.0, 500.0] {
                let (body, _) = a.body(budget);
                assert!((8..=14).contains(&body.parts.len()), "{}", body.parts.len());
                let core = body.core.unwrap();
                assert!(body.is_alive() && body.holder_of(core).is_none());
                assert_eq!((body.branch(core).len(), body.intelligence_tier()), (body.parts.len(), 4));
                for p in &body.parts {
                    let plain = without_affixes(p.def);
                    assert!(ALIEN_PARTS.iter().any(|d| std::ptr::eq(*d, plain)) && p.slots_agree());
                    assert!(!std::ptr::eq(plain, p.def), "{} has no affix", p.def.name);
                    assert_ne!(plain.name, GRAFTING_CLAW.name, "aliens never graft");
                }
                assert!(body.attacks().iter().any(|a| a.range.is_none()), "seed {seed}: nothing to strike with");
                assert!(body.speed() > 40, "seed {seed}: speed {}", body.speed());
            }
        }
    });
}

#[test]
fn a_bigger_budget_makes_a_tougher_alien_worth_about_that_much() {
    for a in aliens_of_run(4) {
        let hp = |budget| a.body(budget).0.all_hp().0;
        assert!(hp(300.0) > hp(100.0) && hp(100.0) >= hp(50.0));
        assert!((a.body(300.0).1 - 300.0).abs() < 0.1);
        let (body, _) = a.body(1.0);
        let core = body.part(body.core.unwrap()).unwrap();
        assert_eq!(core.max_hp(), core.def.max_hp * 6);
    }
}

#[test]
fn affixes_come_one_to_three_a_part_and_do_something_on_it() {
    let mut rng = Rng::new(5);
    let mut counts = [0; 4];
    for _ in 0..200 {
        for def in ALIEN_PARTS {
            for on_alien in [true, false] {
                let got: Vec<AlienAffix> = roll_affixes(def, on_alien, &mut rng).into_iter().flatten().collect();
                counts[got.len()] += 1;
                for (i, a) in got.iter().enumerate() {
                    assert!(a.fits(def) && !got[..i].contains(a));
                    assert!(!on_alien || !matches!(a, AlienAffix::Greedy | AlienAffix::Restless));
                }
            }
        }
    }
    assert!(counts[0] == 0 && counts[1..].iter().all(|n| *n > 3000), "{counts:?}");
}

// ---- Fitting parts onto a boss ----

#[test]
fn a_boss_gets_the_alien_parts_it_is_owed_and_keeps_its_own() {
    let mut kinds = Vec::new();
    let mut rng = Rng::new(9);
    for i in 0..2000 {
        let species = Species::ALL[i % Species::ALL.len()];
        let mut ids = IdGen::default();
        let mut body = species.body(&mut ids);
        let own: Vec<PartId> = body.parts.iter().map(|p| p.id).collect();
        let fitted = fit_alien_parts(&mut body, 3, &mut ids, &mut rng);
        assert_eq!((fitted.len(), body.parts.len()), (3, own.len() + 3), "{}", species.name());
        assert!(own.iter().all(|id| body.part(*id).is_some()));
        for id in fitted {
            let p = body.part(id).unwrap();
            assert!(p.is_alien() && body.holder_of(id).is_some() && p.slots_agree());
            kinds.push(p.category());
        }
    }
    let of = |k| kinds.iter().filter(|x| **x == k).count();
    assert!((30..100).contains(&of(Category::Head)), "1 in 100");
    for k in [Category::Structural, Category::Limb, Category::Appendage, Category::Extra] {
        assert!((1300..1700).contains(&of(k)), "{k:?}: {}", of(k));
    }
}

// ---- The core ----

#[test]
fn an_alien_lives_and_thinks_without_a_head_until_its_core_goes() {
    for which in 0..5 {
        let (mut g, i) = facing(3, which);
        let (id, core) = (g.actors[i].id, core(&g, i));
        for p in g.actors[i].body.parts.iter_mut().filter(|p| p.id != core) {
            p.hp = 0;
        }
        g.actors[i].body.refresh_disabled();
        let body = &g.actors[i].body;
        assert!(body.is_alive() && body.intelligence_tier() == 4 && body.vision() > 1);
        assert!(body.head_accuracy() > 0.0);
        g.test_cut(id, core, "you", Cut::Sever);
        assert!(g.actor(id).is_some(), "nothing cuts the core off");
        g.actors[i].body.part_mut(core).unwrap().hp = 0;
        assert!(g.actors[i].body.is_spent(core));
        g.test_cut(id, core, "you", Cut::Destroy);
        assert!(g.actor(id).is_none());
    }
}

#[test]
fn a_dead_alien_leaves_its_gear_and_none_of_itself() {
    let (mut g, i) = facing(3, 0);
    let (id, core) = (g.actors[i].id, core(&g, i));
    let a = &g.actors[i];
    let had = a.mind.pack.len() + a.body.grips.len() + a.body.parts.iter().filter(|p| p.armour.is_some()).count();
    assert!(had >= 2, "{had}");
    g.test_cut(id, core, "you", Cut::Destroy);
    assert!(g.floor.is_empty() && g.mulch_piles.is_empty() && g.floor_gear.len() >= 2);
    assert!(g.log.iter().filter(|l| l.contains("dissolves")).count() == 1, "{:?}", g.log);
    assert!(g.score > 0.0);
}

#[test]
fn a_hit_on_the_core_makes_the_whole_body_shudder() {
    let (mut g, i) = facing(3, 1);
    let core = core(&g, i);
    let other = g.actors[i].body.parts.iter().find(|p| p.id != core && p.def.size > 0).unwrap().id;
    let mut fist = g.player().body.attacks().remove(0);
    fist.damage = (30, 30);
    fist.damage_type = DamageType::Sharp;
    // A torso may throw itself in the way, and a hit may pass through.
    let mut shudders = |part| {
        (0..60).any(|_| {
            g.log.clear();
            let a = g.actors.iter_mut().find(|a| a.body.core == Some(core)).unwrap();
            for p in a.body.parts.iter_mut() {
                p.hp = p.max_hp();
            }
            a.body.refresh_disabled();
            let before = a.body.part(part).unwrap().hp;
            g.test_strike(0, i, &fist, Some(part));
            g.actors[i].body.part(part).unwrap().hp < before && logged(&g, "shudders.")
        })
    };
    assert!(shudders(core));
    assert!(!shudders(other));
}

// ---- On a floor ----

#[test]
fn aliens_and_what_they_shed_side_together_against_the_player() {
    let (mut g, first) = facing(3, 0);
    let second = g.add_alien(1, BUDGET, (ME.0 + 1, ME.1 + 1)).unwrap();
    let id = g.actors[first].id;
    g.test_add_young(first, Species::Spiderling, (ME.0 + 2, ME.1 + 1));
    let young = g.actors.last().unwrap().id;
    toughen(&mut g);
    for _ in 0..40 {
        g.player_act(Action::Wait);
        assert_eq!(g.state, RunState::Playing);
        toughen(&mut g);
        for who in [id, second, young] {
            let a = g.actor(who).expect("still there");
            assert!(a.mind.target.is_none_or(|t| t == PLAYER_ID), "{} hunts its own", a.name());
        }
    }
    assert!(g.actor(second).unwrap().mind.target == Some(PLAYER_ID));
}

#[test]
fn an_alien_comes_for_a_player_it_cannot_see() {
    let mut g = gearless_arena(3, ME);
    g.actors.truncate(1);
    let id = g.add_alien(0, BUDGET, (ME.0 + 8, ME.1)).unwrap();
    graft(&mut g, 0, &CLOAK_SKIN, None);
    graft(&mut g, 0, &BULB_SKULL, None);
    let away = |g: &Game| crate::map::distance(g.actor(id).unwrap().pos, ME);
    for _ in 0..4 {
        g.player_act(Action::Wait);
        toughen(&mut g);
    }
    assert!(away(&g) < 8, "{}", away(&g));
}

#[test]
fn an_alien_with_nothing_left_to_strike_with_does_not_run() {
    let mut g = gearless_arena(3, ME);
    g.actors.truncate(1);
    let id = g.add_alien(0, BUDGET, (ME.0 + 6, ME.1)).unwrap();
    for _ in 0..8 {
        let a = g.actors.iter_mut().find(|a| a.id == id).unwrap();
        let core = a.body.core;
        for p in a.body.parts.iter_mut().filter(|p| Some(p.id) != core) {
            p.hp = 0;
        }
        g.player_act(Action::Wait);
        toughen(&mut g);
    }
    let a = g.actor(id).unwrap();
    assert!(a.body.attacks().is_empty(), "{:?}", a.body.attacks().len());
    assert!(crate::map::distance(a.pos, ME) < 6, "{:?}", a.pos);
}

#[test]
fn an_alien_is_named_in_gibberish_until_the_player_can_read() {
    let (mut g, i) = facing(3, 2);
    let name = aliens_of_run(g.seed)[2].name;
    assert_eq!((g.actors[i].glyph(), g.actors[i].species), ('&', None));
    assert_ne!(g.actors[i].name(), name);
    assert_eq!(g.actors[i].name().len(), name.len());
    graft(&mut g, 0, &BULB_SKULL, None);
    g.read_alien_parts();
    assert_eq!(g.actors[i].name(), name);
}

#[test]
fn a_saved_run_keeps_its_aliens_on_the_floor() {
    let (g, i) = facing(3, 4);
    let back = save::decode(&save::encode(&g).expect("saves")).expect("loads");
    let (old, new) = (&g.actors[i], &back.actors[i]);
    assert_eq!((old.body.core, old.name(), old.rules.alien), (new.body.core, new.name(), new.rules.alien));
    assert_eq!(old.body.all_hp(), new.body.all_hp());
    assert!(new.body.core.is_some());
}

/// Every alien of many runs plays against a player who only waits: nothing
/// breaks, and it finds and hurts them.
#[test]
fn slow_every_alien_fights() {
    par_seeds(0..40, |seed| {
        for which in 0..5 {
            let mut g = bare_arena(seed, ME);
            g.actors.truncate(1);
            g.add_alien(which, BUDGET, (ME.0 + 6, ME.1)).unwrap();
            let whole = g.player().body.all_hp().0;
            let mut hurt = false;
            for _ in 0..60 {
                g.player_act(Action::Wait);
                hurt |= g.state != RunState::Playing || g.player().body.all_hp().0 < whole;
                if hurt {
                    break;
                }
            }
            assert!(hurt, "seed {seed}, alien {which}: {:?}", g.log.iter().rev().take(5).collect::<Vec<_>>());
        }
    });
}

/// An alien can grow more slots for extras than there are extras. That once
/// crashed the game on the way to the fight.
#[test]
fn the_aliens_of_any_run_can_be_built() {
    par_seeds(0..2_000, |seed| assert_eq!(aliens_of_run(seed).len(), 5, "seed {seed}"));
}
