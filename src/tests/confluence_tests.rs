//! The Confluence: each room's element, and what it does to the blows struck
//! there (`game::confluence`).

use crate::body::{Attack, Body, HUMAN_HAND};
use crate::element::Element;
use crate::game::confluence::roll_elements;
use crate::game::{attack_element_of, Action, Game, GearSource, Species, Way};
use crate::items::{Gear, KNIFE};
use crate::map::{Room, Tile};
use crate::mapgen::generate;
use crate::rng::Rng;
use crate::save::{decode, encode};
use crate::status::StatusKind;
use crate::test_util::{bare_arena, find, par_seeds, spawn, sturdy, sturdy_player};
use crate::theme::Theme;

/// An arena whose left half is a room of `left` and whose right half one of
/// `right`, with a column between them that belongs to neither. The player
/// stands at (4, 4).
fn two_rooms(seed: u64, left: Element, right: Element) -> Game {
    let mut g = bare_arena(seed, (4, 4));
    g.theme = Theme::Confluence;
    g.rooms = vec![Room::rect(1, 1, 5, 8), Room::rect(7, 1, 5, 8)];
    g.rules.room_elements = vec![left, right];
    g
}

fn plain_attack(body: &Body) -> Attack {
    let plain = |a: &Attack| attack_element_of(body, a).is_none() && a.damage.1 > 0;
    body.attacks().into_iter().find(plain).expect("a plain attack")
}

#[test]
fn every_room_has_an_element_neighbours_differ_and_all_six_appear() {
    par_seeds(0..60, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::Confluence));
        g.enter_floor(3);
        assert_eq!(g.rules.room_elements.len(), g.rooms.len(), "seed {seed}");
        for e in Element::ALL {
            assert!(g.rules.room_elements.contains(&e), "seed {seed}: no {} room", e.name());
        }
        for door in g.map.tiles_of(Tile::Door) {
            assert_eq!(g.room_element(door), None, "seed {seed}: a doorway has none");
        }

        let mut rng = Rng::new(seed);
        let lay = generate(Theme::Confluence, &mut rng);
        let doors: Vec<(usize, usize)> = lay.doors.iter().map(|d| (d.a, d.b)).collect();
        let elements = roll_elements(lay.rooms.len(), &doors, &mut rng);
        let ways = |r: usize| doors.iter().filter(|(a, b)| *a == r || *b == r).count();
        for (a, b) in &doors {
            let crowded = ways(*a) >= Element::ALL.len() || ways(*b) >= Element::ALL.len();
            assert!(elements[*a] != elements[*b] || crowded, "seed {seed}: rooms {a} and {b} are alike");
        }
    });
}

#[test]
fn the_elements_go_when_you_leave_and_other_floors_have_none() {
    let mut g = Game::new_themed(1, Some(Theme::Confluence));
    g.enter_floor(3);
    assert!(g.room_element(g.player().pos).is_some());
    g.enter_floor_as(4, Way::Floor(Theme::Halls));
    assert_eq!(g.room_element(g.player().pos), None);
    assert!(g.room_element_note().is_none());
}

#[test]
fn a_plain_blow_takes_the_element_of_the_attackers_room() {
    let mut g = two_rooms(1, Element::Fire, Element::Water);
    let fist = plain_attack(&g.player().body);
    assert_eq!(g.strike_element(g.player(), &fist), Some(Element::Fire));
    // Across the doorway it is the attacker's room that counts, not the target's.
    let rat = spawn(&mut g, Species::Rat, (7, 4));
    let rat = &g.actors[rat];
    assert_eq!(g.strike_element(rat, &plain_attack(&rat.body)), Some(Element::Water));
    g.actors[0].pos = (6, 4);
    assert_eq!(g.strike_element(g.player(), &fist), None, "between two rooms there is none");
}

#[test]
fn an_attack_with_an_element_of_its_own_keeps_it() {
    let g = two_rooms(1, Element::Fire, Element::Water);
    let fist = plain_attack(&g.player().body);
    let own = Attack { element: Some(Element::Metal), ..fist };
    assert_eq!(g.strike_element(g.player(), &own), Some(Element::Metal));
}

#[test]
fn a_plain_weapon_takes_it_too() {
    let mut g = two_rooms(1, Element::Wood, Element::Water);
    let knife = Gear::new(g.ids().next(), &KNIFE);
    g.floor_gear.push(((4, 4), knife));
    let on = find(&g.player().body, &HUMAN_HAND);
    assert!(g.player_act(Action::Equip { source: GearSource::Floor(0), on }));
    let me = g.player();
    let stab = me.body.attacks().into_iter().find(|a| a.weapon.is_some()).expect("a knife");
    assert_eq!(g.strike_element(me, &stab), Some(Element::Wood));
}

#[test]
fn the_room_counts_for_damage_and_for_what_the_ai_expects() {
    // Water beats fire, which wood only feeds.
    let expect = |e: Element| {
        let mut g = two_rooms(1, e, e);
        let id = spawn(&mut g, Species::Salamander, (5, 4));
        let foe = &g.actors[id];
        g.damage_vs(g.player(), foe, &plain_attack(&g.player().body))
    };
    let (water, wood) = (expect(Element::Water), expect(Element::Wood));
    assert!(water > wood, "{water} in a water room, {wood} in one of wood");
}

#[test]
fn a_blow_in_a_fire_room_can_set_its_target_burning() {
    let burnt = (0..60).any(|seed| {
        let mut g = two_rooms(seed, Element::Fire, Element::Fire);
        let foe = sturdy(&mut g, Species::Rat, (5, 4));
        sturdy_player(&mut g);
        for _ in 0..10 {
            g.player_act(Action::Move(1, 0));
            if g.actors[foe].status.has(StatusKind::Burning) {
                return true;
            }
        }
        false
    });
    assert!(burnt);
}

#[test]
fn the_player_is_told_what_the_room_does() {
    let mut g = two_rooms(1, Element::Lightning, Element::Water);
    let (e, text) = g.room_element_note().expect("a note");
    assert_eq!(e, Element::Lightning);
    assert!(text.starts_with("Lightning room"), "{text}");
    g.actors[0].pos = (6, 4);
    assert!(g.room_element_note().is_none());
}

#[test]
fn a_saved_floor_keeps_its_elements() {
    let mut g = Game::new_themed(2, Some(Theme::Confluence));
    g.enter_floor(3);
    let back = decode(&encode(&g).expect("saves")).expect("loads");
    assert_eq!(back.rules.room_elements, g.rules.room_elements);
}
