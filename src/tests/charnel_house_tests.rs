//! The Charnel House (Chig, 2026-12-26): its loose limbs, who stitches them on
//! and when, and what drops again.

use crate::body::{Category, HUMAN_ARM};
use crate::creatures::roster::Group;
use crate::game::cues::{Place, Sound};
use crate::game::loose_limbs::LOOSE_LIMBS;
use crate::game::{Action, Game, Species};
use crate::map::distance;
use crate::test_util::{bare_arena, index, logged, loose, spawn, sturdy_player};
use crate::theme::Theme;

/// The bare hall as a Charnel House: the player at (3, 4), and a skeleton
/// without its arms at (8, 4).
fn armless(theme: Theme, species: Species) -> (Game, u32) {
    let mut g = bare_arena(1, (3, 4));
    g.theme = theme;
    sturdy_player(&mut g);
    let i = spawn(&mut g, species, (8, 4));
    let arms = |g: &Game, i: usize| {
        let limb = |p: &&crate::body::Part| p.category() == Category::Limb && p.def.name.contains("arm");
        g.actors[i].body.parts.iter().filter(limb).map(|p| p.id).collect::<Vec<_>>()
    };
    for arm in arms(&g, i) {
        g.actors[i].body.destroy(arm);
    }
    assert!(g.actors[i].body.parts.iter().any(|p| p.free_slot(Category::Limb).is_some()));
    let id = g.actors[i].id;
    (g, id)
}

fn wears_arm(g: &Game, id: u32) -> bool {
    g.actor(id).is_some_and(|a| a.body.parts.iter().any(|p| std::ptr::eq(p.def, &HUMAN_ARM)))
}

#[test]
fn ten_loose_limbs_of_undead_lie_about() {
    for seed in 0..30 {
        let mut g = Game::new_themed(seed, Some(Theme::CharnelHouse));
        g.enter_floor(3 + seed as u32 % 8);
        assert_eq!(g.floor.len(), LOOSE_LIMBS, "seed {seed}");
        for (at, p) in &g.floor {
            assert!(matches!(p.category(), Category::Limb | Category::Appendage | Category::Extra));
            let of_undead = |s: &Species| {
                s.group() == Group::Undead
                    && s.body(&mut Default::default()).parts.iter().any(|q| std::ptr::eq(q.def, p.def))
            };
            assert!(Species::ALL.iter().any(of_undead), "seed {seed}: {}", p.name());
            let room = g.room_at(*at);
            assert!(room.is_some() && room != g.arrival_room && room != g.stairs_room, "seed {seed}");
        }
    }
    let g = Game::new_themed(1, Some(Theme::Battlefield));
    assert!(g.floor.is_empty(), "nowhere else");
}

#[test]
fn an_undead_that_lost_an_arm_stitches_on_the_next_one() {
    let (mut g, id) = armless(Theme::CharnelHouse, Species::Skeleton);
    loose(&mut g, &HUMAN_ARM, (10, 4));
    for _ in 0..12 {
        if !wears_arm(&g, id) {
            g.player_act(Action::Wait);
        }
    }
    assert!(wears_arm(&g, id), "{:?}", g.log);
    assert!(g.floor.is_empty());
    assert!(logged(&g, "stitches the human arm onto itself"));
    assert!(g.cues.iter().any(|c| c.sound == Sound::Place(Place::Stitch)));
    // And it drops whole.
    g.test_kill(id, "you");
    assert!(g.floor.iter().any(|(_, p)| std::ptr::eq(p.def, &HUMAN_ARM)));
}

#[test]
fn only_undead_and_only_there() {
    for (theme, species) in [(Theme::Battlefield, Species::Skeleton), (Theme::CharnelHouse, Species::Goblin)] {
        let (mut g, id) = armless(theme, species);
        let at = g.actor(id).expect("there").pos;
        loose(&mut g, &HUMAN_ARM, at);
        for _ in 0..12 {
            g.player_act(Action::Wait);
        }
        assert!(!wears_arm(&g, id), "{species:?} in {theme:?}");
    }
}

#[test]
fn not_while_somebody_it_fights_is_next_to_it() {
    let (mut g, id) = armless(Theme::CharnelHouse, Species::Skeleton);
    let at = g.actor(id).expect("there").pos;
    g.actors[0].pos = (at.0 - 1, at.1);
    loose(&mut g, &HUMAN_ARM, at);
    for _ in 0..5 {
        g.player_act(Action::Wait);
        let near = distance(g.player().pos, g.actors[index(&g, id)].pos) <= 1;
        assert!(!near || !wears_arm(&g, id));
    }
}
