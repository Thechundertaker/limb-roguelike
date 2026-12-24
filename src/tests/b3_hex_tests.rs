//! Creature batch 3, humanoids (src/game/hex_and_swell.rs): Hex (the witch),
//! Swell (the spriggan) and the weapons humanoids spawn holding.

use crate::body::{Category, PartId};
use crate::creatures::humanoids_b3::{SPRIGGAN_SWELL, WITCH_HEX};
use crate::game::hex_and_swell::{has_swollen, swell_damage_bonus, HEX_CURSES, SWELL_HEAL};
use crate::game::{Game, Species};
use crate::mutate;
use crate::test_util::{find, graft, human_game, logged, spawn, sturdy, toughen};

/// The witch's hex part on the actor at `idx`.
fn hex(g: &Game, idx: usize) -> PartId {
    find(&g.actors[idx].body, &WITCH_HEX)
}

/// Fire a witch's hex at the player from 3 tiles on seeds until it hits.
/// Returns the game after the first hit.
fn hexed(from: u64) -> Game {
    for seed in from..from + 200 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let w = sturdy(&mut g, Species::Witch, (6, 4));
        g.log.clear();
        let part = hex(&g, w);
        g.fire_natural(w, 0, part).expect("the hex is ready");
        if logged(&g, "curses you") {
            return g;
        }
    }
    panic!("the hex never hit in 200 seeds");
}

#[test]
fn a_hex_that_hits_names_its_curse_and_puts_it_on() {
    let g = hexed(0);
    let line = g.log.iter().find(|l| l.contains("curses you")).unwrap();
    assert!(line.starts_with("The witch's hex curses you: "), "{line}");
    let named: Vec<_> = HEX_CURSES.iter().filter(|(k, _, _)| line.contains(k.adjective())).collect();
    assert_eq!(named.len(), 1, "{line}");
    let kind = named[0].0;
    // It took, unless the player shook it off (logged either way).
    assert!(g.actors[0].status.has(kind) || logged(&g, "can't take hold") || logged(&g, "shake"), "{:?}", g.log);
}

#[test]
fn hexes_pick_different_curses() {
    let mut seen = Vec::new();
    let mut from = 0;
    // Ten hexes usually show four curses; keep hexing (up to 100) so the
    // dice can't leave it at three.
    while seen.len() < 4 && from < 20_000 {
        let g = hexed(from);
        for (k, _, _) in HEX_CURSES {
            if logged(&g, &format!("curses you: {}.", k.adjective())) && !seen.contains(&k) {
                seen.push(k);
            }
        }
        from += 200;
    }
    assert!(seen.len() >= 4, "only {seen:?}");
}

#[test]
fn only_a_hex_part_curses() {
    // The aswang's tongue is a shot too, with no hex.
    for seed in 0..100 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let a = sturdy(&mut g, Species::Aswang, (6, 4));
        let part = find(&g.actors[a].body, &crate::creatures::humanoids_b3::ASWANG_TONGUE);
        g.log.clear();
        g.fire_natural(a, 0, part).expect("ready");
        assert!(!logged(&g, "curses"), "{:?}", g.log);
    }
}

#[test]
fn a_witch_hexes_from_range() {
    let mut cursed = false;
    for seed in 0..100 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let w = spawn(&mut g, Species::Witch, (7, 4));
        g.log.clear();
        g.enemy_act(w);
        if logged(&g, "curses you") {
            cursed = true;
            break;
        }
    }
    assert!(cursed, "a witch 4 tiles away hexes");
}

/// A spriggan with its torso at `hp`.
fn spriggan_at(g: &mut Game, hp: i32) -> usize {
    let s = spawn(g, Species::Spriggan, (5, 4));
    let t = g.actors[s].body.parts.iter_mut().find(|p| p.category() == Category::Structural).unwrap();
    t.hp = hp;
    s
}

fn torso_of(g: &Game, idx: usize) -> (i32, i32, i32) {
    let t = g.actors[idx].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
    (t.hp, t.max_hp(), t.def.size)
}

#[test]
fn a_spriggan_swells_once_below_half_health() {
    let mut g = human_game(1);
    let s = spriggan_at(&mut g, 1_000);
    let (_, max, size) = torso_of(&g, s);
    let class = g.actors[s].body.size_class();
    // At half or more: nothing.
    g.actors[s].body.parts.iter_mut().find(|p| p.category() == Category::Structural).unwrap().hp = max / 2;
    g.tick_swell(s);
    assert!(!has_swollen(&g.actors[s].body));
    // Under half: it swells.
    let low = max / 2 - 3;
    g.actors[s].body.parts.iter_mut().find(|p| p.category() == Category::Structural).unwrap().hp = low;
    g.log.clear();
    g.tick_swell(s);
    assert!(logged(&g, "The spriggan swells to a larger size!"), "{:?}", g.log);
    assert!(has_swollen(&g.actors[s].body));
    let (hp, max2, size2) = torso_of(&g, s);
    assert_eq!((hp, max2, size2), (low + SWELL_HEAL, max, size + 1));
    assert_eq!(g.actors[s].body.size_class(), class + 1);
    assert_eq!(swell_damage_bonus(&g.actors[s].body), 1);
    // Only once.
    g.actors[s].body.parts.iter_mut().find(|p| p.category() == Category::Structural).unwrap().hp = 1;
    g.log.clear();
    g.tick_swell(s);
    assert!(!logged(&g, "swells"));
    assert_eq!(torso_of(&g, s).2, size + 1);
}

#[test]
fn a_swollen_body_hits_one_harder() {
    let mut g = human_game(2);
    let s = spriggan_at(&mut g, 1);
    let atk = g.actors[s].body.attacks().into_iter().find(|a| a.damage.1 > 0).unwrap();
    assert_eq!(g.damage_after_statuses(s, 0, &atk, 3), 3, "not yet swollen");
    g.tick_swell(s);
    assert_eq!(g.damage_after_statuses(s, 0, &atk, 3), 4);
}

#[test]
fn a_hurting_strike_makes_it_swell() {
    // A strike that leaves the torso under half: the strike hook swells it.
    for seed in 0..200 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let s = spriggan_at(&mut g, 1_000);
        let max = torso_of(&g, s).1;
        g.actors[s].body.parts.iter_mut().find(|p| p.category() == Category::Structural).unwrap().hp = max / 2;
        g.actors[0].pos = (4, 4);
        g.log.clear();
        g.player_act(crate::game::Action::Move(1, 0));
        // A seed whose strike put the torso under half and left the giant
        // blood (the Swell extra) on: a strike that destroys it can't swell.
        let can_swell = g.actors[s].body.parts.iter().any(|p| std::ptr::eq(p.def, &SPRIGGAN_SWELL));
        if torso_of(&g, s).0 < max / 2 && can_swell || has_swollen(&g.actors[s].body) {
            assert!(has_swollen(&g.actors[s].body), "{:?}", g.log);
            return;
        }
    }
    panic!("no strike hurt the torso");
}

#[test]
fn a_player_with_a_grafted_swell_swells_too() {
    let mut g = human_game(3);
    graft(&mut g, 0, &SPRIGGAN_SWELL, None);
    let t = g.actors[0].body.parts.iter_mut().find(|p| p.category() == Category::Structural).unwrap();
    t.hp = 1;
    g.log.clear();
    g.tick_swell(0);
    assert!(logged(&g, "You swell to a larger size!"), "{:?}", g.log);
    assert!(has_swollen(&g.actors[0].body));
}

#[test]
fn weapon_holders_spawn_holding_their_weapon() {
    let mut g = human_game(4);
    let gob = spawn(&mut g, Species::Goblin, (6, 4));
    let a = &g.actors[gob];
    assert_eq!(a.body.grips.len(), 1);
    assert_eq!(a.body.grips[0].gear.def.name, "knife");
    assert_eq!(a.body.given_gear, Some(a.body.grips[0].gear.id));
    let ettin = spawn(&mut g, Species::Ettin, (7, 6));
    let clubs = g.actors[ettin].body.grips.iter().filter(|g| g.gear.def.name == "club").count();
    assert_eq!(clubs, 2, "an ettin holds two clubs");
    let brownie = spawn(&mut g, Species::Brownie, (8, 4));
    assert!(g.actors[brownie].body.given_gear.is_none());
}

#[test]
fn hex_and_swell_roll_at_the_rare_weight() {
    let (normal, rare) = mutate::extra_pools();
    for d in [&WITCH_HEX, &SPRIGGAN_SWELL] {
        assert!(rare.iter().any(|(r, _)| std::ptr::eq(*r, d)), "{} is rare", d.name);
        assert!(!normal.iter().any(|(n, _)| std::ptr::eq(*n, d)), "{} is not in the normal pool", d.name);
    }
}
