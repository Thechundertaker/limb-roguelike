//! What the bug hunt (`src/bug_hunt.rs`) turned up, one test a fix.

use crate::creatures::undead_b3::PLAGUE_BLOAT;
use crate::game::floors::with_article;
use crate::game::{Action, Game, Species};
use crate::test_util::{bare_arena, logged, par_seeds, spawn, tough, toughen};
use crate::theme::Theme;

#[test]
fn a_or_an_goes_by_sound() {
    for (name, with) in [
        ("rat", "a rat"),
        ("ettin", "an ettin"),
        ("upper", "an upper"),
        ("uktena", "an uktena"),
        ("Ape", "an Ape"),
        ("unicorn head", "a unicorn head"),
        ("uraeus", "a uraeus"),
        ("utahraptor", "a utahraptor"),
        ("euoplocephalus", "a euoplocephalus"),
    ] {
        assert_eq!(with_article(name), with);
    }
}

/// An organ can give any part a burst: the message names what the burst is,
/// not the part ("lets out a torso").
#[test]
fn a_burst_from_an_organ_names_the_extra() {
    let mut g = bare_arena(1, (10, 7));
    toughen(&mut g);
    let foe = spawn(&mut g, Species::Rat, (11, 7));
    tough(&mut g, foe);
    let torso = crate::test_util::torso(&g, foe);
    g.actors[foe].body.part_mut(torso).expect("a torso").organ.extras.push(&PLAGUE_BLOAT);
    for _ in 0..20 {
        g.player_act(Action::Wait);
    }
    assert!(logged(&g, "lets out a cloud of plague!"), "{:?}", g.log);
    assert!(!logged(&g, "lets out a torso"));
}

/// A creature placed over a chasm may let go of its weapon as it is placed:
/// the weapon is on the ground by the time the player arrives.
#[test]
fn nothing_lies_over_a_gap_on_a_new_floor() {
    let left = par_seeds(0..24, |seed| {
        let mut g = Game::new_themed(seed, Some(Theme::Aerie));
        let mut over = 0;
        for depth in [3, 7, 10] {
            g.enter_floor(depth);
            let spots = g
                .floor
                .iter()
                .map(|x| x.0)
                .chain(g.floor_gear.iter().map(|x| x.0))
                .chain(g.floor_consumables.iter().map(|x| x.0))
                .chain(g.mulch_piles.iter().map(|x| x.0));
            over += spots.filter(|p| g.map.tile(p.0, p.1).is_gap()).count();
        }
        over
    });
    assert_eq!(left.iter().sum::<usize>(), 0, "{left:?}");
}

/// A verb of several words changes only its first, and gets no second "at":
/// the bone giant once "hurl a bone ats at" its target.
#[test]
fn verbs_of_several_words_read_right() {
    let mut read = 0;
    for (species, says) in [(Species::BoneGiant, "hurls a bone at you"), (Species::CharnelHeap, "claws at you")] {
        let logs = par_seeds(0..40, |seed| {
            let mut g = bare_arena(seed, (10, 7));
            toughen(&mut g);
            let foe = spawn(&mut g, species, (14, 7));
            tough(&mut g, foe);
            for _ in 0..12 {
                g.player_act(Action::Wait);
            }
            g.log
        });
        let lines: Vec<&String> = logs.iter().flatten().collect();
        read += lines.iter().filter(|l| l.contains(says)).count().min(1);
        assert!(!lines.iter().any(|l| l.contains("ats ") || l.contains("at at ")), "{species:?}");
    }
    assert_eq!(read, 2);
}
