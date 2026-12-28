//! The conquerors' ship after the Sergeant, and the compass that lies there
//! (`game::ship`).

use super::final_offer_tests::{after_freedom, beat_boss};
use super::open_war_tests::{at_the_console, with_mind};
use crate::body::Category;
use crate::game::alien_fights::Stop;
use crate::game::ship::Keepsake;
use crate::game::{Action, Game, GearSource, Way};
use crate::map::Tile;
use crate::mapgen::ship::Cabin;
use crate::save::{decode, encode};
use crate::test_util::logged;
use crate::theme::{Theme, TrialFloor};

const UNDER: Way = Way::Trial(TrialFloor::Receiving);
const DOORS: &str = "doors slide open";

/// On the bridge, the Sergeant dead.
fn on_the_ship(seed: u64) -> Game {
    at_the_console(seed).0
}

/// Where the compass lies.
fn compass_at(g: &Game) -> Option<(i32, i32)> {
    g.floor_gear.iter().find(|(_, g)| g.is_compass()).map(|(at, _)| *at)
}

fn step_onto(g: &mut Game, at: (i32, i32)) {
    g.actors[0].pos = at;
    g.update_fov();
}

/// Carrying the compass, on the stairs of floor 25 with its boss dead.
fn above_the_way(seed: u64) -> Game {
    let mut g = after_freedom(seed, 6);
    g.alien_fights.last.been_to = true;
    g.alien_fights.last.compass = true;
    beat_boss(&mut g, 25, 3);
    let stairs = g.stairs.expect("open");
    step_onto(&mut g, stairs);
    g
}

#[test]
fn his_death_opens_six_rooms_with_junk_and_one_compass() {
    let mut rooms = std::collections::HashSet::new();
    for seed in 0..12 {
        let g = on_the_ship(seed);
        assert!(logged(&g, DOORS) && !logged(&g, "compass"), "{:?}", g.log);
        assert_eq!((g.rooms.len(), g.actors.len()), (7, 1));
        for r in 1..7 {
            assert!(g.floor_gear.iter().filter(|(at, _)| g.room_at(*at) == Some(r)).count() >= 1);
        }
        assert!(g.floor_gear.iter().filter(|(at, _)| g.room_at(*at) > Some(0)).all(|(_, g)| g.is_junk()));
        rooms.insert(g.room_at(compass_at(&g).expect("there")));
    }
    assert!(rooms.len() >= 4 && !rooms.contains(&Some(0)), "{rooms:?}");
}

#[test]
fn no_mind_can_tell_it_from_junk() {
    let mut g = on_the_ship(3);
    for tier in 1..=4 {
        with_mind(&mut g, tier);
        g.player_act(Action::Wait);
        let it = g.floor_gear.iter().map(|(_, g)| g).find(|g| g.is_compass()).expect("there");
        let said = format!("{} {}", it.name(), it.junk_note().expect("junk"));
        assert!(!said.contains("ompass") && !said.contains("eedle"), "tier {tier}: {said}");
    }
}

#[test]
fn picked_up_it_says_what_it_is_and_takes_no_room() {
    let mut g = on_the_ship(4);
    let at = compass_at(&g).expect("there");
    step_onto(&mut g, at);
    let carried = g.carried();
    assert!(g.player_act(Action::PickUp));
    assert!(logged(&g, Keepsake::Compass.text()));
    assert_eq!((g.carried(), compass_at(&g)), (carried, None));
    assert!(g.keepsakes().contains(&Keepsake::Compass));
    let g = decode(&encode(&g).expect("saves")).expect("loads");
    assert!(g.keepsakes().contains(&Keepsake::Compass));
}

#[test]
fn it_waits_in_the_same_room_until_it_is_found() {
    let mut g = on_the_ship(5);
    let room = g.room_at(compass_at(&g).expect("there"));
    let back = |g: &mut Game| {
        g.alien_fights.last.summons = true;
        g.enter_floor_as(g.depth + 1, Way::Floor(Theme::Halls));
        let stairs = g.stairs.expect("a floor has stairs");
        step_onto(g, stairs);
        g.actors.truncate(1);
        g.player_act(Action::DescendTo(Way::Stop(Stop::FinalOffer)));
        assert_eq!((g.theme, g.rooms.len()), (Theme::FinalOffer, 7), "{:?}", g.log);
    };
    back(&mut g);
    assert_eq!(g.room_at(compass_at(&g).expect("still there")), room);
    g.alien_fights.last.compass = true;
    back(&mut g);
    assert_eq!(compass_at(&g), None, "there is only one");
}

#[test]
fn each_room_is_described_once() {
    let mut g = on_the_ship(6);
    for r in 1..7 {
        let at = g.rooms[r].center();
        step_onto(&mut g, at);
        g.log.clear();
        g.player_act(Action::Wait);
        assert_eq!(g.log.len(), 1, "{:?} {:?}", Cabin::ALL[r - 1], g.log);
        g.player_act(Action::Wait);
        assert_eq!(g.log.len(), 1);
    }
}

#[test]
fn before_he_dies_nothing_shows_there_is_more_ship() {
    let (g, _) = super::final_offer_tests::met_him(7);
    assert_eq!(g.rooms.len(), 1);
    assert!(!logged(&g, "door"));
    let floor = g.map.tiles_of(Tile::Floor).len();
    let glued = g.rooms[0].tiles().len();
    assert!(floor <= glued + 1);
}

#[test]
fn it_leads_down_only_from_a_beaten_bosss_stairs() {
    let mut g = above_the_way(8);
    assert_eq!(g.compass_way(), Some(UNDER));
    // An ordinary floor's stairs, and those of the ship, do nothing.
    g.enter_floor_as(26, Way::Floor(Theme::Halls));
    assert_eq!(g.compass_way(), None);
    let stairs = g.stairs.expect("a floor has stairs");
    step_onto(&mut g, stairs);
    g.actors.truncate(1);
    assert!(!g.player_act(Action::DescendTo(UNDER)));
    let mut ship = on_the_ship(8);
    ship.alien_fights.last.compass = true;
    assert_eq!(ship.compass_way(), None);
    // Nor does a boss floor without it, or with its boss alive.
    let mut g = above_the_way(8);
    g.alien_fights.last.compass = false;
    assert_eq!(g.compass_way(), None);
    assert!(!g.player_act(Action::DescendTo(UNDER)));
    g.alien_fights.last.compass = true;
    g.enter_floor_as(30, Way::Boss(0));
    assert_eq!(g.compass_way(), None);
}

#[test]
fn the_ten_floors_follow_each_other_unfed_and_end_at_the_core() {
    let mut g = above_the_way(9);
    let body: Vec<&str> = g.player().body.parts.iter().map(|p| p.def.name).collect();
    assert!(g.player_act(Action::DescendTo(UNDER)), "{:?}", g.log);
    for (i, floor) in TrialFloor::ALL.into_iter().enumerate() {
        assert_eq!((g.theme, g.depth, g.fed), (Theme::Trial(floor), 26 + i as u32, 0));
        assert!(g.boss.is_none() && g.followers.is_empty() && !g.summons_works_here());
        if floor.is_core() {
            break;
        }
        g.actors.truncate(1);
        for at in g.map.tiles_of(Tile::MainMachine) {
            g.map.set(at.0, at.1, Tile::StoppedMachine);
        }
        let stairs = g.stairs.expect("a way on");
        step_onto(&mut g, stairs);
        assert!(g.look_down().is_none(), "nothing to choose");
        assert!(g.player_act(Action::Descend), "{:?}: {:?}", floor, g.log);
    }
    let copy = &g.actors[1].body;
    assert_eq!(copy.parts.iter().map(|p| p.def.name).collect::<Vec<_>>(), body);
}

#[test]
fn it_cannot_be_worn_or_wielded_unseen() {
    let mut g = on_the_ship(10);
    let at = compass_at(&g).expect("there");
    step_onto(&mut g, at);
    let hand = g.player().body.parts.iter().find(|p| p.category() == Category::Appendage).map(|p| p.id);
    g.player_act(Action::Equip { source: GearSource::Floor(0), on: hand.unwrap_or(0) });
    assert_eq!(compass_at(&g), Some(at));
}
