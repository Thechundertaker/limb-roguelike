//! The choice between two floors at the stairs (stairs-choice handoff,
//! 2026-12-22). What is on offer is rolled in `theme.rs` and tested there;
//! the menu in `ui/stairs_menu.rs`.

use crate::game::{Action, Game, Species, Way, PLAYER_ID};
use crate::map::Tile;
use crate::save::{decode, encode};
use crate::status::StatusKind;
use crate::test_util::{give, spawn};
use crate::theme::Theme;

/// Stand on the floor's stairs, unsealed, with nobody else about.
fn on_open_stairs(g: &mut Game) {
    g.actors.truncate(1);
    g.rules.rl3.risers.clear();
    g.actors[0].pos = g.stairs.expect("stairs");
    g.update_fov();
}

/// The theme a way down leads to.
fn theme_of(way: Way) -> Theme {
    match way {
        Way::Floor(theme) => theme,
        Way::Boss(_) => Theme::Colosseum,
        Way::Stop(stop) => stop.theme(),
        Way::Trial(floor) => Theme::Trial(floor),
    }
}

/// A new run standing on floor 1's open stairs.
fn ready(seed: u64) -> Game {
    let mut g = Game::new(seed);
    on_open_stairs(&mut g);
    g
}

/// Everything that tells two floors apart: tiles, rooms, types, creatures.
fn floor(g: &Game) -> String {
    let tiles: Vec<Tile> =
        (0..g.map.height).flat_map(|y| (0..g.map.width).map(move |x| (x, y))).map(|(x, y)| g.map.tile(x, y)).collect();
    let kinds: Vec<&str> = g.kinds.iter().map(|k| k.name).collect();
    let special: Vec<_> = g.special.iter().map(|s| (s.room, s.kind)).collect();
    format!("{} {tiles:?} {kinds:?} {special:?} {:?}", g.map.width, g.stairs)
}

#[test]
fn either_floor_can_be_taken_and_they_are_not_the_same() {
    for seed in 0..8 {
        let mut g = ready(seed);
        let two = g.look_down().expect("a choice");
        let turns = g.player_turns;
        let went = two.map(|t| {
            let mut g = ready(seed);
            assert!(g.player_act(Action::DescendTo(t)));
            assert_eq!((g.depth, g.theme, g.player_turns), (2, theme_of(t), turns + 1), "it takes one turn");
            assert_eq!(g.themes_taken, [(1, Theme::Halls), (2, theme_of(t))]);
            floor(&g)
        });
        assert_ne!(went[0], went[1]);
        // Without a choice named, the first one.
        assert!(g.player_act(Action::Descend));
        assert_eq!(floor(&g), went[0]);
    }
}

#[test]
fn the_two_floors_share_no_layout_or_special_rooms() {
    // Halls and Crypts roll their rooms alike but for the sizes, so only
    // the seed keeps such a pair apart: compare where the stairs are.
    let alike = (0..30)
        .filter(|seed| {
            let two = ready(*seed).look_down().unwrap();
            let [a, b] = two.map(|t| {
                let mut g = ready(*seed);
                g.player_act(Action::DescendTo(t));
                (g.map.width, g.map.height, g.stairs)
            });
            a == b
        })
        .count();
    assert_eq!(alike, 0);
}

#[test]
fn the_same_choices_give_the_same_run() {
    // Which option each run takes on its way down, by bits.
    for picks in 0..8usize {
        let run = |wait: usize| {
            let mut g = Game::new(21);
            let mut floors = Vec::new();
            for d in 0..3 {
                for _ in 0..wait {
                    g.actors.truncate(1);
                    g.player_act(Action::Wait);
                }
                on_open_stairs(&mut g);
                g.item_hits.netted.clear();
                let two = g.ways_below().unwrap();
                assert!(two[0] != two[1] && !two.contains(&Way::Floor(g.theme)));
                assert!(g.player_act(Action::DescendTo(two[picks >> d & 1])));
                floors.push((g.theme, g.stairs, g.kinds.iter().map(|k| k.name).collect::<Vec<_>>()));
            }
            floors
        };
        assert_eq!(run(0), run(5));
    }
}

#[test]
fn looking_costs_nothing_and_shows_the_same_two_after_a_save() {
    let mut g = ready(4);
    let turns = g.player_turns;
    let two = g.look_down().unwrap();
    assert_eq!(g.look_down(), Some(two));
    assert_eq!((g.player_turns, g.depth), (turns, 1));
    let mut back = decode(&encode(&g).unwrap()).unwrap();
    assert_eq!(back.look_down(), Some(two));
    assert!(back.player_act(Action::DescendTo(two[1])));
    assert!(g.player_act(Action::DescendTo(two[1])));
    assert_eq!(floor(&back), floor(&g));
    let again = decode(&encode(&g).unwrap()).unwrap();
    assert_eq!((again.themes_taken.clone(), again.ways_below()), (g.themes_taken.clone(), g.ways_below()));
}

#[test]
fn a_floor_that_is_not_on_offer_is_refused() {
    let mut g = ready(4);
    let two = g.look_down().unwrap();
    let turns = g.player_turns;
    let others = Theme::ALL.into_iter().map(Way::Floor).filter(|t| !two.contains(t));
    for t in others.chain([Way::Boss(0), Way::Boss(1)]) {
        assert!(!g.player_act(Action::DescendTo(t)));
        assert_eq!((g.depth, g.player_turns), (1, turns));
    }
}

#[test]
fn nothing_is_shown_when_the_stairs_cannot_be_taken() {
    let mut g = Game::new(2);
    assert_eq!(g.look_down(), None, "off the stairs");
    let stairs = g.stairs.unwrap();
    g.actors.retain(|a| a.id == PLAYER_ID || a.pos != stairs || a.body.has_seal());
    g.actors[0].pos = stairs;
    assert!(g.seals() > 0);
    assert_eq!(g.look_down(), None, "sealed");
    let two = g.ways_below().unwrap();
    assert!(!g.player_act(Action::DescendTo(two[0])));
    assert!(g.log.last().unwrap().starts_with("The stairs are sealed"));

    let mut g = ready(2);
    g.item_hits.netted.push((PLAYER_ID, 3));
    assert_eq!(g.look_down(), None, "netted");
    assert!(!g.player_act(Action::DescendTo(two[0])), "and the game refuses it too");
    for kind in [StatusKind::Pinned, StatusKind::Stun] {
        let mut g = ready(2);
        give(&mut g, 0, kind, 1, 3);
        assert_eq!(g.look_down(), None, "{kind:?}");
        g.player_act(Action::Descend);
        assert_eq!(g.depth, 1, "{kind:?}");
    }
}

#[test]
fn a_forced_theme_and_the_tutorial_have_no_choice() {
    let mut g = Game::new_themed(3, Some(Theme::Rifts));
    on_open_stairs(&mut g);
    assert_eq!(g.look_down(), None);
    assert!(g.player_act(Action::Descend));
    assert_eq!((g.depth, g.theme), (2, Theme::Rifts));

    let mut g = Game::new_tutorial();
    assert_eq!(g.ways_below(), None);
    let (x, y) = g.player().pos;
    g.actors.truncate(1);
    g.map.set(x, y, Tile::Stairs);
    assert_eq!(g.look_down(), None);
    assert!(g.player_act(Action::Descend));
    assert!(g.tutorial.as_ref().unwrap().complete);
}

#[test]
fn followers_and_rot_work_with_either_floor() {
    for i in 0..2 {
        let mut g = ready(6);
        let (x, y) = g.player().pos;
        spawn(&mut g, Species::Lich, (x + 1, y));
        let arm = crate::body::Part::new(g.ids().next(), &crate::body::HUMAN_ARM, crate::body::LimbPos::Lower);
        g.floor.push(((x, y), arm));
        let mulch = g.mulch;
        let two = g.look_down().unwrap();
        assert!(g.player_act(Action::DescendTo(two[i])));
        assert_eq!(g.followers.len(), 1);
        assert!(g.mulch > mulch);
        assert!(g.log.iter().any(|l| l == theme_of(two[i]).arrival()));
    }
}

/// A save from before 0.5.2 has no list of floors: it loads and offers two.
#[test]
fn an_older_save_offers_two_floors() {
    #[derive(serde::Deserialize)]
    struct OnlyList {
        themes_taken: Vec<(u32, Theme)>,
    }
    let g = ready(9);
    let bytes = rmp_serde::to_vec_named(&g).unwrap();
    assert_eq!(rmp_serde::from_slice::<OnlyList>(&bytes).unwrap().themes_taken.len(), 1);
    // The field under a name this version doesn't know is a save without it.
    let name = b"themes_taken";
    let at = bytes.windows(name.len()).position(|w| w == name).unwrap();
    let mut old = bytes.clone();
    old[at..at + name.len()].copy_from_slice(b"themes_token");
    let mut back: Game = rmp_serde::from_slice(&old).unwrap();
    assert!(back.themes_taken.is_empty());
    let two = back.look_down().expect("a choice");
    assert!(back.player_act(Action::DescendTo(two[1])));
    assert_eq!(back.themes_taken, [(2, theme_of(two[1]))]);
}
