//! Junk (`game::junk`): where it lies, what the player makes of it, how it
//! throws, who leaves it alone, and the chips of dead aliens.

use super::alien_fight_tests::{aliens, at, win, wise};
use crate::body::{Category, PartDef};
use crate::creatures::alien_builder::aliens_of_run;
use crate::creatures::alien_parts::BULB_SKULL;
use crate::game::alien_fights::Stop;
use crate::game::junk::PIECES;
use crate::game::{Action, Game, GearSource, Shot, Species, Thing};
use crate::hints::{Hint, HintWatch, Seen};
use crate::items::{Gear, ROCK};
use crate::map::Tile;
use crate::save::{decode, encode};
use crate::test_util::*;

const ME: (i32, i32) = (5, 5);

/// The junk on the floor.
fn lying(g: &Game) -> Vec<((i32, i32), &Gear)> {
    g.floor_gear.iter().filter(|(_, x)| x.is_junk()).map(|(p, x)| (*p, x)).collect()
}

/// Give the player's first head a mind of tier 1 to 3, and let them look
/// again.
fn think(g: &mut Game, tier: u32) {
    let intelligence = [1.0, 5.0, 13.0][tier as usize - 1];
    g.actors[0].body.parts.retain(|p| !std::ptr::eq(p.def, &BULB_SKULL));
    let mut minds = [intelligence].into_iter().chain(std::iter::repeat(0.0));
    for p in g.actors[0].body.parts.iter_mut().filter(|p| p.category() == Category::Head) {
        let intelligence = minds.next().expect("endless");
        p.def = Box::leak(Box::new(PartDef { intelligence, ..p.def.clone() }));
    }
    g.read_alien_parts();
    assert_eq!(g.player().body.intelligence_tier(), tier);
}

/// A plain human in an empty hall, with this junk in their pack.
fn carrying(name: &str) -> Game {
    let mut g = gearless_arena(3, ME);
    g.actors.truncate(1);
    sturdy_player(&mut g);
    let junk = g.test_junk(name);
    g.gear.push(junk);
    g
}

#[test]
fn about_one_rock_in_forty_is_junk_and_the_floor_is_otherwise_the_same() {
    let counts = par_seeds(0..150, |seed| {
        let g = Game::new(seed);
        assert_eq!(g.junk_placed as usize, lying(&g).len(), "seed {seed}");
        let litter = g.floor_gear.iter().filter(|(_, x)| x.is_litter()).count();
        assert_eq!(litter, 2 * g.rooms.len(), "seed {seed}: it takes a rock's place");
        (lying(&g).len(), litter)
    });
    let (junk, litter) = counts.into_iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    let one_in = litter as f32 / junk as f32;
    assert!((30.0..55.0).contains(&one_in), "one in {one_in}");
}

#[test]
fn a_run_shows_every_kind_before_it_repeats_one() {
    par_seeds(0..8, |seed| {
        let mut g = Game::new(seed);
        let mut names: Vec<&str> = lying(&g).iter().map(|(_, x)| x.def.name).collect();
        for depth in 2..30 {
            g.enter_floor(depth);
            names.extend(lying(&g).iter().map(|(_, x)| x.def.name));
        }
        names.truncate(12);
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 12, "seed {seed}: {names:?}");
    });
}

#[test]
fn what_the_player_makes_of_it_follows_their_mind() {
    let mut g = carrying("round junk");
    let here = g.test_junk("heavy junk");
    g.floor_gear.push((ME, here));
    let read = |g: &Game| [&g.gear[0], &g.floor_gear[0].1].map(|x| (x.name(), x.junk_note().unwrap()));
    assert!(g.player().body.intelligence_tier() < 3);
    for (name, note) in read(&g) {
        assert!(name.ends_with(" junk"), "{name}");
        assert_eq!(note, "Junk. You can throw it.");
    }
    think(&mut g, 3);
    let [carried, lies] = read(&g);
    assert_eq!(carried, ("round junk".into(), "An eye, but a made one. It was meant to watch.".into()));
    assert_eq!(lies, ("heavy junk".into(), "A tool for joining flesh to flesh.".into()));
    wise(&mut g);
    let [carried, lies] = read(&g);
    assert_eq!(carried, ("loose camera".into(), "Number two, reported missing. Still sending.".into()));
    assert_eq!(lies.0, "stapler head");
    // A lesser mind forgets again.
    think(&mut g, 2);
    assert_eq!(read(&g)[0].0, "round junk");
}

#[test]
fn junk_out_of_view_is_read_anew_too() {
    let mut g = find_seed(0..200, |seed| {
        let g = Game::new(seed);
        (!lying(&g).is_empty()).then_some(g)
    });
    let (pos, dull) = lying(&g).first().map(|(p, x)| (*p, x.name())).expect("junk");
    let away = g.player().pos;
    // Next to it, on ground nothing stands on.
    g.actors.truncate(1);
    g.actors[0].pos = pos;
    g.update_fov();
    g.actors[0].pos = away;
    g.update_fov();
    let known = |g: &Game| g.known_gear().into_iter().find(|(p, x)| *p == pos && x.is_junk()).map(|(_, x)| x.name());
    assert_eq!(known(&g), Some(dull.clone()));
    wise(&mut g);
    assert!(known(&g).is_some_and(|name| name != dull));
}

#[test]
fn it_throws_like_a_rock_and_does_nothing_else() {
    for p in &PIECES {
        let (mine, rock) = (&p.def, &ROCK);
        assert_eq!(mine.thrown_damage(), rock.thrown_damage());
        assert_eq!((mine.throw, mine.durability, mine.size), (rock.throw, rock.durability, rock.size));
        assert!(!mine.holdable() && mine.armour.is_none() && mine.ammo.is_none());
    }
    let mut g = carrying("cold junk");
    let ape = sturdy(&mut g, Species::Ape, (ME.0 + 3, ME.1));
    let target = g.actors[ape].id;
    let shot = Shot::Throw(Thing::Gear(GearSource::Inventory(0)));
    assert!(g.player_act(Action::Shoot { shot, target }), "{:?}", g.log);
    assert!(logged(&g, "You throw the cold junk at the ape."), "{:?}", g.log);
    assert!(g.gear.is_empty());
    assert_eq!(lying(&g).len(), 1, "it lands to be picked up again");
}

#[test]
fn it_does_not_stack() {
    let mut g = carrying("cold junk");
    let other = g.test_junk("cold junk");
    assert!(!g.gear[0].stacks_with(&other));
}

#[test]
fn a_thief_leaves_it_where_it_lies() {
    let mut g = carrying("cold junk");
    let junk = g.gear.remove(0);
    let crow = sturdy(&mut g, Species::Crow, (ME.0 + 3, ME.1));
    let at = g.actors[crow].pos;
    g.floor_gear.push((at, junk));
    for _ in 0..5 {
        g.player_act(Action::Wait);
        toughen(&mut g);
    }
    assert_eq!(lying(&g).len(), 1);
    assert!(!logged(&g, "snatches"));
}

#[test]
fn it_says_as_little_about_gear_as_a_rock_does() {
    let mut g = carrying("cold junk");
    let junk = g.gear.remove(0);
    g.floor_gear.push(((ME.0 + 1, ME.1), junk));
    g.update_fov();
    let mut others = Seen::default();
    Hint::ALL.iter().filter(|h| **h != Hint::Gear).for_each(|h| others.add(*h));
    let gear_hint = |g: &Game| HintWatch::new(g).next(g, others) == Some(Hint::Gear);
    assert!(!gear_hint(&g));
    let knife = Gear::new(g.ids().next(), &crate::items::KNIFE);
    g.floor_gear.push(((ME.0 + 1, ME.1), knife));
    assert!(gear_hint(&g));
}

// ---- Chips ----

/// The chips on the floor, as a tier 4 mind reads them.
fn chips(g: &mut Game) -> Vec<((i32, i32), String)> {
    wise(g);
    lying(g)
        .into_iter()
        .filter(|(_, x)| x.name() == "criminal chip")
        .map(|(p, x)| (p, x.junk_note().unwrap()))
        .collect()
}

#[test]
fn every_alien_of_both_fights_leaves_its_own_chip() {
    for (stop, seed, names) in [(Stop::TheProof, 13, 0..2), (Stop::Freedom, 5, 2..5)] {
        let mut g = at(stop, seed);
        assert_eq!(aliens(&g).len(), names.len());
        win(&mut g);
        assert!(logged(&g, "It leaves something behind: thin junk."), "{:?}", g.log);
        let found = chips(&mut g);
        assert_eq!(found.len(), names.len());
        for alien in &aliens_of_run(g.seed)[names] {
            let own = format!("Name: {}. Crimes: ", alien.name);
            assert_eq!(found.iter().filter(|(_, note)| note.starts_with(&own)).count(), 1, "{found:?}");
        }
        assert!(found.iter().all(|(_, note)| note.ends_with(". Punishment: death.")), "{found:?}");
    }
}

#[test]
fn a_chip_only_says_where_it_was_to_a_lesser_mind() {
    let mut g = at(Stop::TheProof, 13);
    win(&mut g);
    think(&mut g, 3);
    let chip = lying(&g)[0].1;
    assert_eq!(
        (chip.name(), chip.junk_note()),
        ("thin junk".into(), Some("A chip. It was under the alien's skin.".into()))
    );
}

#[test]
fn a_chip_over_water_or_a_chasm_ends_up_on_the_ground() {
    for gap in [Tile::Deep, Tile::Chasm] {
        let mut g = gearless_arena(4, ME);
        g.actors.truncate(1);
        sturdy_player(&mut g);
        let over = (ME.0 + 2, ME.1);
        let id = g.add_alien(0, 60.0, over).expect("one of five");
        g.map.set(over.0, over.1, gap);
        g.test_kill(id, "you");
        g.player_act(Action::Wait);
        let found = chips(&mut g);
        assert_eq!(found.len(), 1);
        assert!(!g.map.tile(found[0].0 .0, found[0].0 .1).is_gap(), "{gap:?}");
    }
}

#[test]
fn a_saved_run_keeps_its_junk_and_whose_chip_it_is() {
    let mut g = at(Stop::TheProof, 13);
    win(&mut g);
    let tag = g.test_junk("looped junk");
    g.gear.push(tag);
    let before = chips(&mut g);
    let mut back = decode(&encode(&g).expect("it saves")).expect("it loads");
    assert_eq!(back.junk_placed, g.junk_placed);
    assert_eq!(back.gear.last().map(Gear::name), Some("subject tag".to_string()));
    assert_eq!(back.gear.last().and_then(Gear::junk_note), g.gear.last().and_then(Gear::junk_note));
    assert_eq!((before.len(), chips(&mut back)), (2, before));
}
