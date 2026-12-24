//! Creature batch 3, undead: Incorporeal, Raise dead and Limb thief
//! (src/game/undead_rules.rs, parts in src/creatures/undead_b3.rs).

use crate::body::{Category, LimbPos};
use crate::creatures::undead_b3::{GHOSTLY_FORM, GRAVE_CALL, THIEFS_STITCHES};
use crate::element::Element;
use crate::game::Species;
use crate::mutate;
use crate::status::StatusKind;
use crate::test_util::{graft, human_game, index, logged, sturdy};

/// Sure hits from `att` on `def` (its first attack): how many of `n`
/// passed through.
fn passes(g: &mut crate::game::Game, att: usize, def: usize, n: usize) -> usize {
    let mut passed = 0;
    for _ in 0..n {
        let before = g.log.len();
        g.test_ud3_strike(att, def, 0);
        passed += g.log[before..].iter().any(|l| l.contains("but it passes through")) as usize;
    }
    passed
}

#[test]
fn plain_hits_pass_through_an_incorporeal_body_half_the_time() {
    let mut g = human_game(1);
    let ghost = sturdy(&mut g, Species::Ghost, (4, 4));
    let zombie = sturdy(&mut g, Species::Zombie, (4, 5));
    let n = passes(&mut g, zombie, ghost, 400);
    assert!((140..=260).contains(&n), "{n} of 400 passed through");
    // A body that is not incorporeal is never passed through.
    let wolf = sturdy(&mut g, Species::Wolf, (2, 4));
    assert_eq!(passes(&mut g, zombie, wolf, 100), 0);
}

#[test]
fn an_element_the_ghost_does_not_resist_always_lands() {
    let mut g = human_game(2);
    let ghost = sturdy(&mut g, Species::Ghost, (4, 4));
    let candle = sturdy(&mut g, Species::CorpseCandle, (4, 5));
    // The candle's touch is Fire; the ghost has no affinity: multiplier 1.
    assert_eq!(g.actors[ghost].body.net_affinity().damage_multiplier(Element::Fire), 1.0);
    assert_eq!(passes(&mut g, candle, ghost, 100), 0);
}

#[test]
fn an_element_the_ghost_resists_passes_through_like_a_plain_hit() {
    let mut g = human_game(3);
    let ghost = sturdy(&mut g, Species::Ghost, (4, 4));
    // Water beats Fire: a Water part makes the ghost resist fire.
    graft(&mut g, ghost, &crate::creatures::FROST_FUR, None);
    for p in g.actors[ghost].body.parts.iter_mut() {
        p.hp = 100_000;
    }
    assert!(g.actors[ghost].body.net_affinity().damage_multiplier(Element::Fire) < 1.0);
    let candle = sturdy(&mut g, Species::CorpseCandle, (4, 5));
    let n = passes(&mut g, candle, ghost, 300);
    assert!((90..=210).contains(&n), "{n} of 300 passed through");
}

#[test]
fn an_incorporeal_body_cannot_be_grabbed() {
    let mut g = human_game(4);
    let shade = sturdy(&mut g, Species::Shade, (4, 4));
    let bear = sturdy(&mut g, Species::ZombieBear, (4, 5));
    for _ in 0..60 {
        g.test_ud3_strike(bear, shade, 0);
    }
    assert!(g.actors[shade].rules.grab.held.is_empty());
    assert!(g.actors[shade].rules.grab.swallowed.is_none());
    // The same bite holds a wolf.
    let wolf = sturdy(&mut g, Species::Wolf, (5, 5));
    for _ in 0..60 {
        g.test_ud3_strike(bear, wolf, 0);
        if !g.actors[wolf].rules.grab.held.is_empty() {
            break;
        }
    }
    assert!(!g.actors[wolf].rules.grab.held.is_empty(), "{:#?}", g.log);
}

#[test]
fn raise_dead_stands_a_corpse_up_as_a_slow_bloodless_zombie() {
    let mut g = human_game(5);
    g.actors[0].pos = (1, 1);
    let king = sturdy(&mut g, Species::BarrowKing, (6, 4));
    let king_id = g.actors[king].id;
    // Nothing has died: nothing to raise.
    assert!(!g.test_ud3_act(king));
    let wolf_id = g.add_test_enemy(Species::Wolf, (8, 4));
    g.test_kill(wolf_id, "test");
    assert_eq!(g.rules.ud3_corpses.len(), 1);
    let before = g.actors.len();
    let king = index(&g, king_id);
    assert!(g.test_ud3_act(king));
    assert_eq!(g.actors.len(), before + 1);
    assert!(g.rules.ud3_corpses.is_empty(), "each corpse rises once");
    let z = g.actors.len() - 1;
    let fresh = Species::Wolf.body(g.ids());
    {
        let a = &g.actors[z];
        assert_eq!(a.species, Some(Species::Wolf));
        assert_eq!(a.pos, (8, 4));
        assert_eq!(a.name(), "zombie wolf");
        assert!(a.rules.ud3.raised);
        let hp = |b: &crate::body::Body| b.parts.iter().map(|p| p.hp).sum::<i32>();
        assert!(hp(&a.body) * 2 <= hp(&fresh) + a.body.parts.len() as i32, "half health");
        assert!(g.actor_speed(a) < fresh.speed());
    }
    assert!(logged(&g, "raises the dead: the wolf's corpse stands up as a zombie wolf!"), "{:#?}", g.log);
    // Bloodless.
    assert!(!g.test_ud3_inflict(z, StatusKind::Poison));
    assert!(!g.test_ud3_inflict(z, StatusKind::Bleed));
    // Not again until 10 of its own turns have passed.
    let wolf2 = g.add_test_enemy(Species::Wolf, (7, 5));
    g.test_kill(wolf2, "test");
    let king = index(&g, king_id);
    assert!(!g.test_ud3_act(king));
    g.actors[king].turns += 10;
    assert!(g.test_ud3_act(king));
    // A raised zombie leaves no corpse.
    let zid = g.actors.last().unwrap().id;
    g.test_kill(zid, "test");
    assert!(g.rules.ud3_corpses.is_empty());
}

#[test]
fn raise_dead_reaches_only_3_tiles() {
    let mut g = human_game(6);
    g.actors[0].pos = (1, 1);
    let king = sturdy(&mut g, Species::Koschei, (4, 4));
    let wolf = g.add_test_enemy(Species::Wolf, (8, 4));
    g.test_kill(wolf, "test");
    assert!(!g.test_ud3_act(king));
    assert_eq!(g.rules.ud3_corpses.len(), 1);
}

#[test]
fn a_limb_thief_stitches_on_what_it_cuts_off_and_drops_it_when_killed() {
    let mut g = human_game(7);
    g.mulch_chance = 100;
    let thief = sturdy(&mut g, Species::Jikininki, (4, 4));
    let thief_id = g.actors[thief].id;
    let ape = sturdy(&mut g, Species::Ape, (5, 4));
    let arm =
        g.actors[ape].body.parts.iter().find(|p| p.category() == Category::Limb && p.pos == LimbPos::Upper).unwrap().id;
    let hand = g.actors[ape].body.branch(arm)[1];
    let parts_before = g.actors[thief].body.parts.len();
    g.test_ud3_sever(thief, ape, arm);
    let t = &g.actors[index(&g, thief_id)];
    assert!(t.body.part(arm).is_some(), "the arm is on the thief: {:#?}", g.log);
    assert!(t.body.part(hand).is_some(), "and the hand on it");
    assert_eq!(t.body.parts.len(), parts_before + 2);
    assert!(!g.floor.iter().any(|(_, p)| p.id == arm || p.id == hand));
    assert!(logged(&g, "The jikininki stitches the ape arm and the ape hand onto itself!"), "{:#?}", g.log);
    // Killed (every other part rots: mulch chance 100), it gives them back.
    g.test_kill(thief_id, "test");
    assert!(g.floor.iter().any(|(_, p)| p.id == arm));
    assert!(g.floor.iter().any(|(_, p)| p.id == hand));
}

#[test]
fn a_creature_without_limb_thief_leaves_the_part_on_the_floor() {
    let mut g = human_game(8);
    let wolf = sturdy(&mut g, Species::Wolf, (4, 4));
    let ape = sturdy(&mut g, Species::Ape, (5, 4));
    let arm =
        g.actors[ape].body.parts.iter().find(|p| p.category() == Category::Limb && p.pos == LimbPos::Upper).unwrap().id;
    g.test_ud3_sever(wolf, ape, arm);
    assert!(g.floor.iter().any(|(_, p)| p.id == arm));
}

#[test]
fn only_incorporeal_joins_the_rare_mutation_pool() {
    assert!(mutate::is_rare_rule_extra(&GHOSTLY_FORM));
    assert!(!mutate::is_rare_rule_extra(&GRAVE_CALL));
    assert!(!mutate::is_rare_rule_extra(&THIEFS_STITCHES));
}

#[test]
fn the_new_rules_read_in_plain_words() {
    use crate::body::ExtraEffect;
    assert!(ExtraEffect::Incorporeal.describe().starts_with("incorporeal:"));
    assert!(ExtraEffect::RaiseDead.describe().starts_with("raise dead:"));
    assert!(ExtraEffect::LimbThief.describe().starts_with("limb thief:"));
}
