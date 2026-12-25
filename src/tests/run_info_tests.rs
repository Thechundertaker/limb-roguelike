//! The run screen's records (`game::journal`), one letter per floor, the
//! seal's gold corner and the T menu's extra rows. The screen's own text is
//! tested in `ui::run_info`.

use std::collections::HashMap;

use crate::body::{LimbPos, Part, SEAL};
use crate::game::{floors, Action, Actor, Game, Species};
use crate::mutate::{self, Kind, Role};
use crate::rng::Rng;
use crate::test_util::{bare_arena, par_seeds, spawn};
use crate::theme::{Set, Theme};
use crate::ui::world::shows_seal;

// ---- One letter, one species ----

#[test]
fn the_six_main_types_have_letters_of_their_own() {
    for (depth, theme) in (1..=8)
        .flat_map(|d| crate::theme::Theme::ALL.map(|t| (d, t)))
        .filter(|(d, t)| t.set() == Set::Mixed || t.first_floor() <= *d)
    {
        for seed in 0..60 {
            let kinds = floors::roll_kinds(theme, depth, &mut Rng::new(seed * 31 + depth as u64));
            let (main, backfill) = kinds.split_at(6);
            let mut letters: Vec<char> = main.iter().map(|k| k.letter()).collect();
            letters.sort_unstable();
            letters.dedup();
            assert_eq!(
                letters.len(),
                6,
                "{} floor {depth}, seed {seed}: {:?}",
                theme.name(),
                main.iter().map(|k| k.name).collect::<Vec<_>>()
            );
            // The refill creatures keep the letter of the type they come from.
            assert!(main.iter().any(|k| k.species == backfill[0].species));
        }
    }
}

#[test]
fn on_a_real_floor_a_letter_means_one_species() {
    let clashes: usize = par_seeds(0..40, |seed| {
        let mut g = Game::new(seed);
        (1..=6)
            .filter(|d| {
                if *d > 1 {
                    g.enter_floor(*d);
                }
                // A Hive's queen or king may have to share one: there are only
                // three (`a_court_keeps_letters_of_its_own_where_it_can`).
                let court = |a: &Actor| g.theme == Theme::Hive && a.role == Some(Role::Guardian);
                let mut by_letter: HashMap<char, Species> = HashMap::new();
                g.actors.iter().skip(1).filter(|a| a.role.is_some() && !a.disguised() && !court(a)).any(|a| {
                    let species = a.species.unwrap();
                    *by_letter.entry(a.glyph().to_ascii_lowercase()).or_insert(species) != species
                })
            })
            .count()
    })
    .into_iter()
    .sum();
    assert_eq!(clashes, 0);
}

#[test]
fn with_every_letter_taken_a_type_still_comes_out() {
    let all: Vec<char> = ('a'..='z').collect();
    let k = mutate::make_kind_with(Role::Low, 5.0, 1.0, false, &all, crate::theme::Home::Anyone, &mut Rng::new(1));
    assert!(!mutate::is_smart(&k) && k.points <= 5.0 + 0.01);
}

// ---- What is listed ----

#[test]
fn types_are_listed_once_seen_and_kills_are_counted() {
    let mut g = Game::new(5);
    let start = g.journal.seen.len();
    let unseen = |k: &&Kind| g.journal.seen.iter().all(|s| s.name != k.name);
    let kind = g.kinds.iter().find(unseen).expect("nobody sees a whole floor from the start").clone();
    let me = g.player().pos;
    let a = g.spawn_kind(&kind, (me.0 + 1, me.1), None);
    let b = g.spawn_kind(&kind, (me.0 - 1, me.1), None);
    assert_eq!(g.journal.seen.len(), start, "not before it is looked at");
    g.note_sightings();
    g.note_sightings();
    assert_eq!(g.journal.seen.len(), start + 1, "two of a kind are one type");
    let s = g.journal.seen.last().unwrap().clone();
    assert_eq!((s.name, s.floor, s.kills, s.points), (kind.name, 1, 0, kind.points));
    assert_eq!(s.body.parts.len(), kind.proto.parts.len());

    g.test_kill(a, "you");
    g.test_kill(b, "somebody else's pet");
    let killed = g.kills;
    assert_eq!(g.journal.seen.last().unwrap().kills, killed);
    assert_eq!(g.journal.kills_on(1), killed);
    assert_eq!(g.journal.best.as_ref().map(|b| b.points), Some(kind.points));

    // The list survives a save, and later floors keep their own entries.
    let mut g = crate::save::decode(&crate::save::encode(&g).unwrap()).unwrap();
    assert_eq!(g.journal.seen.last().unwrap().name, kind.name);
    g.enter_floor(2);
    assert_eq!((g.journal.kills_on(1), g.journal.kills_on(2)), (killed, 0));
}

#[test]
fn a_hurt_or_armed_creature_is_listed_whole_and_bare() {
    let mut g = bare_arena(1, (3, 4));
    let i = spawn(&mut g, Species::Rat, (6, 4));
    for p in &mut g.actors[i].body.parts {
        p.hp = 1;
    }
    g.note_sightings();
    let s = &g.journal.seen[0];
    assert!(s.body.parts.iter().all(|p| p.hp == p.max_hp()));
    let a = g.sighting_actor(s);
    assert_eq!((a.name(), a.glyph()), ("rat", 'r'));
    assert!(g.actor_speed(&a) > 0);
}

#[test]
fn hidden_creatures_wait_and_a_disguise_holds_until_it_falls() {
    let mut g = bare_arena(1, (3, 4));
    let i = spawn(&mut g, Species::Rat, (8, 4));
    g.actors[i].rules.b2.buried = true;
    g.note_sightings();
    assert!(g.journal.seen.is_empty(), "dug in");
    g.actors.pop();

    // In the bare arena a rakshasa passes for a rat.
    let i = spawn(&mut g, Species::Rakshasa, (8, 4));
    let id = g.actors[i].id;
    assert!(g.actors[i].disguised());
    g.note_sightings();
    let names = |g: &Game| g.journal.seen.iter().map(|s| s.name).collect::<Vec<_>>();
    assert_eq!(names(&g), ["rat"]);
    // A real rat doesn't make a second entry, which would give it away.
    let rat = spawn(&mut g, Species::Rat, (8, 6));
    g.note_sightings();
    assert_eq!(names(&g), ["rat"]);
    // It walks up: the real rat stays listed beside the rakshasa.
    let at = g.actors.iter().position(|a| a.id == id).unwrap();
    g.actors[at].rules.t3.disguise = None;
    g.note_sightings();
    assert_eq!(names(&g), ["rat", "rakshasa"]);
    assert_eq!(g.actors[rat].seen.unwrap().sighting, g.journal.seen[0].id);

    // Without a real rat, the rat it passed for leaves the list.
    let mut g = bare_arena(1, (3, 4));
    let i = spawn(&mut g, Species::Rakshasa, (8, 4));
    g.note_sightings();
    g.actors[i].rules.t3.disguise = None;
    g.note_sightings();
    assert_eq!(names(&g), ["rakshasa"]);
}

// ---- The gold corner ----

#[test]
fn only_a_seal_carrier_out_of_disguise_is_marked() {
    let mut g = bare_arena(1, (3, 4));
    let i = spawn(&mut g, Species::Rakshasa, (8, 4));
    g.actors[i].rules.t3.disguise = None;
    assert!(!shows_seal(&g.actors[i]));
    let seal = Part::new(g.ids().next(), &SEAL, LimbPos::Lower);
    let root = g.actors[i].body.parts[0].id;
    g.actors[i].body.add(seal, Some(root));
    assert!(shows_seal(&g.actors[i]));
    g.put_on_disguise(i);
    assert!(!shows_seal(&g.actors[i]));
}

// ---- Looking changes nothing ----

#[test]
fn a_run_plays_the_same_whether_or_not_anything_was_noted() {
    let play = |forget: bool| {
        let mut g = Game::new(9);
        for i in 0..80 {
            if forget {
                g.journal = Default::default();
                g.actors.iter_mut().for_each(|a| a.seen = None);
            }
            g.player_act(Action::Move([1, 0, -1][i % 3], [0, 1, 1][i % 3]));
        }
        (g.log.clone(), g.actors.iter().map(|a| (a.id, a.pos)).collect::<Vec<_>>())
    };
    assert_eq!(play(false), play(true));
}
