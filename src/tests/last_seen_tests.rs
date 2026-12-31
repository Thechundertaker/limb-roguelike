//! Remembered tiles show what the player last saw there, not what is
//! there now (`src/game/last_seen.rs`).

use crate::body::LimbPos;
use crate::body::{Part, HUMAN_ARM};
use crate::consumables::{Consumable, PotionKind};
use crate::game::{Action, Game, Species};
use crate::items::{Gear, CLUB, KNIFE};
use crate::map::Tile;

/// A floor with nobody and nothing on it but the player, and a tile the
/// player sees from `near` but not from `far`.
struct Setup {
    g: Game,
    near: (i32, i32),
    far: (i32, i32),
    tile: (i32, i32),
}

fn setup() -> Setup {
    let mut g = Game::new(3);
    g.actors.truncate(1);
    g.floor.clear();
    g.floor_gear.clear();
    g.floor_consumables.clear();
    g.mulch_piles.clear();
    let near = g.player().pos;
    let tile = (near.0 + 1, near.1);
    let tile = [tile, (near.0 - 1, near.1), (near.0, near.1 + 1)]
        .into_iter()
        .find(|t| g.map.tile(t.0, t.1) == Tile::Floor)
        .unwrap();
    let far = g.rooms.iter().map(|r| r.center()).max_by_key(|c| crate::map::distance(*c, near)).unwrap();
    let mut s = Setup { g, near, far, tile };
    s.go(s.near);
    s
}

impl Setup {
    fn go(&mut self, to: (i32, i32)) {
        self.g.actors[0].pos = to;
        self.g.update_fov();
        assert_eq!(self.g.in_view(self.tile), to == self.near);
    }

    /// What the player knows of on the tile: parts, gear, consumables, mulch.
    fn known(&self) -> (Vec<&'static str>, Vec<&'static str>, usize, u32) {
        let at = |p: &(i32, i32)| *p == self.tile;
        (
            self.g.known_parts().iter().filter(|(p, _)| at(p)).map(|(_, x)| x.def.name).collect(),
            self.g.known_gear().iter().filter(|(p, _)| at(p)).map(|(_, x)| x.def.name).collect(),
            self.g.known_consumables().iter().filter(|(p, _)| at(p)).count(),
            self.g.known_mulch().iter().filter(|(p, _)| at(p)).map(|(_, n)| n).sum(),
        )
    }

    fn put(&mut self, def: &'static crate::items::GearDef) {
        let gear = Gear::new(self.g.ids().next(), def);
        self.g.floor_gear.push((self.tile, gear));
    }

    fn fill(&mut self) {
        self.put(&KNIFE);
        let arm = Part::new(self.g.ids().next(), &HUMAN_ARM, LimbPos::Upper);
        self.g.floor.push((self.tile, arm));
        self.g.floor_consumables.push((self.tile, Consumable::potion(PotionKind::all()[0], 1)));
        self.g.mulch_piles.push((self.tile, 7));
    }

    fn clear(&mut self) {
        self.g.floor.clear();
        self.g.floor_gear.clear();
        self.g.floor_consumables.clear();
        self.g.mulch_piles.clear();
    }
}

#[test]
fn a_thing_dropped_out_of_sight_shows_only_once_seen() {
    let mut s = setup();
    s.go(s.far);
    s.fill();
    s.g.update_fov();
    assert_eq!(s.known(), (vec![], vec![], 0, 0));
    s.go(s.near);
    assert_eq!(s.known(), (vec!["human arm"], vec!["knife"], 1, 7));
}

#[test]
fn a_thing_taken_out_of_sight_stays_on_the_map_until_you_look() {
    let mut s = setup();
    s.fill();
    // In view, what is there now.
    assert_eq!(s.known(), (vec!["human arm"], vec!["knife"], 1, 7));
    s.go(s.far);
    s.clear();
    s.put(&CLUB);
    s.g.update_fov();
    assert_eq!(s.known(), (vec!["human arm"], vec!["knife"], 1, 7), "as last seen");
    s.go(s.near);
    assert_eq!(s.known(), (vec![], vec!["club"], 0, 0));
}

#[test]
fn the_memory_is_saved_and_an_older_save_starts_from_what_is_there() {
    let mut s = setup();
    s.fill();
    s.go(s.far);
    s.clear();
    s.g = crate::save::decode(&crate::save::encode(&s.g).unwrap()).unwrap();
    assert_eq!(s.known().1, vec!["knife"]);
    // A save from before the memory was kept.
    s.put(&CLUB);
    s.g.last_seen = None;
    assert_eq!(s.known().1, vec!["club"]);
    s.g.update_fov();
    assert_eq!(s.known().1, vec!["club"]);
    s.clear();
    s.g.update_fov();
    assert_eq!(s.known().1, vec!["club"], "remembered from then on");
}

#[test]
fn a_new_floor_starts_with_nothing_remembered() {
    let mut s = setup();
    s.fill();
    s.go(s.near);
    s.g.enter_floor(2);
    let g = &s.g;
    assert!(g.known_parts().iter().all(|(p, _)| g.in_view(*p)));
    assert!(g.known_gear().iter().all(|(p, _)| g.in_view(*p)));
}

#[test]
fn what_you_drop_and_walk_away_from_is_remembered() {
    let mut s = setup();
    s.put(&KNIFE);
    // A whole turn in view, then out of it.
    s.g.player_act(Action::Wait);
    s.go(s.far);
    assert_eq!(s.known().1, vec!["knife"]);
}

#[test]
fn a_mimic_stays_on_the_map_as_gear_when_out_of_view() {
    let mut s = setup();
    // Two steps off, so it isn't found out.
    let (dx, dy) = (s.tile.0 - s.near.0, s.tile.1 - s.near.1);
    s.tile = (s.near.0 + 3 * dx, s.near.1 + 3 * dy);
    assert_eq!(s.g.map.tile(s.tile.0, s.tile.1), Tile::Floor);
    crate::test_util::spawn(&mut s.g, Species::Mimic, s.tile);
    s.go(s.near);
    let fake = s.g.fake_gear_at(s.tile).expect("shows as gear in view");
    s.go(s.far);
    assert_eq!(s.g.fake_gear_at(s.tile), Some(fake.clone()), "and once out of view");
    s.g = crate::save::decode(&crate::save::encode(&s.g).unwrap()).unwrap();
    assert_eq!(s.g.fake_gear_at(s.tile), Some(fake.clone()), "and in a loaded run");
    // It dies or moves off unseen: the player can't know.
    s.g.actors.truncate(1);
    s.g.update_fov();
    assert_eq!(s.g.fake_gear_at(s.tile), Some(fake));
    s.go(s.near);
    assert_eq!(s.g.fake_gear_at(s.tile), None, "gone once you look");
}

#[test]
fn a_web_torn_out_of_sight_stays_on_the_map_until_you_look() {
    let mut s = setup();
    s.g.map.set(s.tile.0, s.tile.1, Tile::Web);
    s.go(s.near);
    let rat = crate::test_util::spawn(&mut s.g, Species::Rat, s.tile);
    s.go(s.far);
    s.g.settle_webs();
    assert_eq!(s.g.actors[rat].rules.webbed, Some(s.tile));
    // Something drags it out.
    s.g.actors[rat].pos = (s.tile.0 + 1, s.tile.1);
    s.g.settle_webs();
    assert_eq!(s.g.map.tile(s.tile.0, s.tile.1), Tile::Floor);
    assert_eq!(s.g.known_tile(s.tile), Tile::Web, "nobody told them");
    s.g.actors.truncate(1);
    s.go(s.near);
    assert_eq!(s.g.known_tile(s.tile), Tile::Floor);
}

#[test]
fn a_spring_drunk_dry_out_of_sight_stays_on_the_map_until_you_look() {
    let mut s = setup();
    s.g.map.set(s.tile.0, s.tile.1, Tile::Spring);
    s.go(s.near);
    s.go(s.far);
    let rat = crate::test_util::spawn(&mut s.g, Species::Rat, s.tile);
    s.g.actors[rat].body.parts[0].hp = 1;
    s.g.spring_heals(rat);
    assert_eq!(s.g.map.tile(s.tile.0, s.tile.1), Tile::Shallow);
    assert_eq!(s.g.known_tile(s.tile), Tile::Spring);
    s.g.actors.truncate(1);
    s.go(s.near);
    assert_eq!(s.g.known_tile(s.tile), Tile::Shallow);
}

#[test]
fn a_change_you_are_told_of_is_known_at_once() {
    use crate::tests::boss_floor_tests::{at_the_gate, boss_id, gate, on_boss_floor, walk_in};
    let mut g = on_boss_floor(1, 5);
    at_the_gate(&mut g);
    walk_in(&mut g);
    let shut = gate(&g)[0];
    assert_eq!(g.known_tile(shut), Tile::Door);
    let far = g.rooms.iter().map(|r| r.center()).max_by_key(|c| crate::map::distance(*c, shut)).unwrap();
    g.actors[0].pos = far;
    g.update_fov();
    assert!(!g.in_view(shut));
    // "The boss is dead: the gate and the stairs are open."
    g.test_kill(boss_id(&g), "you");
    assert_eq!(g.known_tile(shut), Tile::Floor);
}
