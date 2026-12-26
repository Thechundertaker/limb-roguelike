//! Creature batch 3 (elementals, constructs and oddities): Split and Weak
//! spot (src/game/splitting.rs).

use crate::body::{Body, PartId, HUMAN_HAND};
use crate::creatures::alien_parts::SPORE_VENTS;
use crate::creatures::oddities_b3::{self as od3, DANCING_SWORD_BLADE, HEEL_VEIN, QUICKSILVER_BODY};
use crate::game::{Action, Game, Species};
use crate::map::Tile;
use crate::test_util::{all_of, graft, human_game, index, logged, player_attack, toughen};

const ME: (i32, i32) = (3, 4);
const THERE: (i32, i32) = (4, 4);

/// The player's body from `me` at `ME` (too tough to die), and one frozen
/// `species` at `THERE`. Returns the game and the creature's id.
fn vs(seed: u64, species: Species, me: impl FnOnce(&mut Game) -> Option<Body>) -> (Game, u32) {
    let mut g = human_game(seed);
    if let Some(b) = me(&mut g) {
        g.set_player_body(b);
    }
    g.actors[0].pos = ME;
    toughen(&mut g);
    let id = g.place_only_enemy(species, THERE);
    g.actors[1].energy = -1_000_000_000;
    g.log.clear();
    (g, id)
}

#[test]
fn a_knocked_out_alien_part_works_in_the_copy_that_revives_it() {
    let (mut g, ooze) = vs(1, Species::QuicksilverOoze, |g| Some(od3::dancing_sword(g.ids())));
    let vents = graft(&mut g, 1, &SPORE_VENTS, None);
    g.actors[1].body.damage(vents, 500);
    g.note_limbs(1);
    let state = |g: &Game, idx: usize| {
        let p = g.actors[idx].body.parts.iter().find(|p| p.is_alien()).expect("nothing destroys it");
        (p.hp, p.disabled)
    };
    assert_eq!(state(&g, 1), (0, true));
    let body_part = all_of(&g.actors[1].body, &QUICKSILVER_BODY)[0];
    let atk = player_attack(&g, &DANCING_SWORD_BLADE);
    assert!(strike_until_hit(&mut g, ooze, atk, body_part, 200));
    assert_eq!(g.actors.len(), 3, "it split: {:#?}", g.log);
    assert_eq!(state(&g, 1), (0, true), "the original's stays out");
    assert_eq!(state(&g, 2), (1, false), "the copy's has HP, so it works");
}

/// Attacks `target` (aimed at `part`) until a hit lands or `tries` run
/// out; returns whether one landed.
fn strike_until_hit(g: &mut Game, target: u32, atk: usize, part: PartId, tries: usize) -> bool {
    for _ in 0..tries {
        let before = g.log.len();
        g.player_act(Action::Attack { target, attack: atk, aim: Some(part) });
        g.actors[0].energy = 0;
        if g.log[before..].iter().any(|l| l.starts_with("You ") && l.contains(" for ")) {
            return true;
        }
        if g.actors.iter().find(|a| a.id == target).and_then(|a| a.body.part(part)).is_none() {
            return false; // severed, or the target died: nothing left to aim at
        }
    }
    false
}

fn hp(g: &Game, idx: usize) -> (i32, i32) {
    g.actors[idx].body.total_hp()
}

#[test]
fn a_sharp_hit_above_half_splits_the_ooze_in_two() {
    let (mut g, ooze) = vs(1, Species::QuicksilverOoze, |g| Some(od3::dancing_sword(g.ids())));
    let points = g.actors[1].points;
    let body_part = all_of(&g.actors[1].body, &QUICKSILVER_BODY)[0];
    let atk = player_attack(&g, &DANCING_SWORD_BLADE);
    assert!(strike_until_hit(&mut g, ooze, atk, body_part, 200));
    assert!(logged(&g, "The quicksilver ooze splits in two!"), "{:#?}", g.log);
    assert_eq!(g.actors.len(), 3);
    let copy = &g.actors[2];
    assert_eq!(copy.species, Some(Species::QuicksilverOoze));
    assert_ne!(copy.id, ooze);
    assert_ne!(copy.pos, g.actors[1].pos);
    assert!(g.map.is_walkable(copy.pos.0, copy.pos.1));
    // They share the health it had left: each part's HP is split, the
    // original keeping the larger half.
    let (orig, max) = hp(&g, 1);
    let (half, copy_max) = hp(&g, 2);
    assert_eq!(max, copy_max);
    assert!(half <= orig && orig * 2 <= max + g.actors[1].body.parts.len() as i32, "{orig} {half} of {max}");
    for (o, c) in g.actors[1].body.parts.iter().zip(&g.actors[2].body.parts) {
        assert!(o.hp >= c.hp && o.hp - c.hp <= 1 || c.hp == 1, "{} {} {}", o.def.name, o.hp, c.hp);
    }
    // Each half is worth half the points.
    assert_eq!(g.actors[1].points + g.actors[2].points, points);
}

#[test]
fn neither_half_splits_again() {
    let (mut g, ooze) = vs(2, Species::QuicksilverOoze, |g| Some(od3::dancing_sword(g.ids())));
    let body_part = all_of(&g.actors[1].body, &QUICKSILVER_BODY)[0];
    let atk = player_attack(&g, &DANCING_SWORD_BLADE);
    assert!(strike_until_hit(&mut g, ooze, atk, body_part, 200));
    assert_eq!(g.actors.len(), 3);
    // More sharp hits on the original never make a third.
    let body_part = all_of(&g.actors[1].body, &QUICKSILVER_BODY)[0];
    for _ in 0..3 {
        if g.actors.iter().all(|a| a.id != ooze) {
            break;
        }
        strike_until_hit(&mut g, ooze, atk, body_part, 200);
    }
    assert!(g.actors.len() <= 3, "{:#?}", g.log);
    assert_eq!(g.log.iter().filter(|l| l.contains("splits in two")).count(), 1);
}

#[test]
fn at_or_below_half_health_it_does_not_split() {
    // The blade can sever the aimed body outright (a few percent a swing),
    // which is no damaging hit and leaves nothing to aim at: whether the
    // first landing swing severs depends on the seed's draws, so try seeds
    // until one lands a damaging hit, and check that one.
    for seed in 3..40 {
        let (mut g, ooze) = vs(seed, Species::QuicksilverOoze, |g| Some(od3::dancing_sword(g.ids())));
        for p in g.actors[1].body.parts.iter_mut() {
            p.hp = p.def.max_hp / 2;
        }
        let body_part = all_of(&g.actors[1].body, &QUICKSILVER_BODY)[0];
        let atk = player_attack(&g, &DANCING_SWORD_BLADE);
        if !strike_until_hit(&mut g, ooze, atk, body_part, 200) {
            assert!(logged(&g, "sliced clean off"), "seed {seed}: no hit and no sever {:#?}", g.log);
            continue;
        }
        assert_eq!(g.actors.len(), 2);
        assert!(!logged(&g, "splits in two"));
        return;
    }
    panic!("no seed landed a damaging hit");
}

#[test]
fn a_blunt_hit_does_not_split_it() {
    let (mut g, ooze) = vs(4, Species::QuicksilverOoze, |_| None);
    let body_part = all_of(&g.actors[1].body, &QUICKSILVER_BODY)[0];
    let atk = player_attack(&g, &HUMAN_HAND);
    for _ in 0..5 {
        assert!(strike_until_hit(&mut g, ooze, atk, body_part, 200));
    }
    assert_eq!(g.actors.len(), 2);
    assert!(!logged(&g, "splits in two"));
}

#[test]
fn with_no_free_tile_it_does_not_split() {
    let (mut g, ooze) = vs(5, Species::QuicksilverOoze, |g| Some(od3::dancing_sword(g.ids())));
    // Wall in every tile round the ooze but the player's.
    for dx in -1..=1 {
        for dy in -1..=1 {
            let p = (THERE.0 + dx, THERE.1 + dy);
            if p != THERE && p != ME {
                g.map.set(p.0, p.1, Tile::Wall);
            }
        }
    }
    let body_part = all_of(&g.actors[1].body, &QUICKSILVER_BODY)[0];
    let atk = player_attack(&g, &DANCING_SWORD_BLADE);
    assert!(strike_until_hit(&mut g, ooze, atk, body_part, 200));
    assert_eq!(g.actors.len(), 2);
    assert!(!logged(&g, "splits in two"));
}

#[test]
fn the_heel_vein_is_tagged_and_destroying_it_fells_the_talos() {
    let (mut g, talos) = vs(6, Species::Talos, |g| Some(od3::dancing_sword(g.ids())));
    let vein = all_of(&g.actors[1].body, &HEEL_VEIN)[0];
    assert!(g.actors[1].body.part(vein).unwrap().tags().contains(&"weak spot"));
    // Everything else is far from dead: only the vein can kill it.
    for p in g.actors[1].body.parts.iter_mut() {
        if p.id != vein {
            p.hp = 10_000;
        } else {
            p.hp = 1;
        }
    }
    let atk = player_attack(&g, &DANCING_SWORD_BLADE);
    for _ in 0..200 {
        if g.actors.iter().all(|a| a.id != talos) {
            break;
        }
        let idx = index(&g, talos);
        if g.actors[idx].body.part(vein).is_none() {
            break;
        }
        g.player_act(Action::Attack { target: talos, attack: atk, aim: Some(vein) });
        g.actors[0].energy = 0;
    }
    assert!(logged(&g, "The talos's weak spot is gone: it falls!"), "{:#?}", g.log);
    assert!(g.actors.iter().all(|a| a.id != talos || !a.body.is_alive()));
}

#[test]
fn a_hit_elsewhere_does_not_fell_the_talos() {
    let (mut g, talos) = vs(7, Species::Talos, |g| Some(od3::dancing_sword(g.ids())));
    let vein = all_of(&g.actors[1].body, &HEEL_VEIN)[0];
    let arm = all_of(&g.actors[1].body, &od3::TALOS_ARM)[0];
    for p in g.actors[1].body.parts.iter_mut() {
        p.hp = if p.id == arm { 1 } else { 10_000 };
    }
    let atk = player_attack(&g, &DANCING_SWORD_BLADE);
    for _ in 0..200 {
        if g.actors[1].body.part(arm).is_none() {
            break;
        }
        g.player_act(Action::Attack { target: talos, attack: atk, aim: Some(arm) });
        g.actors[0].energy = 0;
    }
    assert!(g.actors[1].body.part(arm).is_none());
    assert!(g.actors[1].body.part(vein).is_some());
    assert!(g.actors[1].body.is_alive());
    assert!(!logged(&g, "weak spot is gone"));
}
