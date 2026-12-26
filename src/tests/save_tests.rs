//! Saving a run (`src/save.rs`, `src/scores.rs`): a loaded run plays on
//! exactly as one that never stopped, and the files behave.

use crate::body::{self, Category, PartDef, PartId, ALL_PARTS, SEAL};
use crate::consumables::{Consumable, OrganKind, PotionKind};
use crate::element::Element;
use crate::game::junk;
use crate::game::{Action, ConsumableSource, Game, GearSource, RunState, Source, Species};
use crate::item_roll::{Affix, AffixRoll, Roll};
use crate::items::{self, Gear};
use crate::map::distance;
use crate::mutate::Role;
use crate::rng::Rng;
use crate::save::{decode, encode, ByName, Store, VERSION};
use crate::scores::{Score, ScoreList, KEPT};
use crate::status::StatusKind;
use crate::test_util::*;

fn reloaded(g: &Game) -> Game {
    decode(&encode(g).expect("saves")).expect("loads")
}

/// The same run, down to the last byte of its save (which holds every
/// field, the random state included).
fn assert_same(a: &Game, b: &Game, what: &str) {
    assert_eq!(a.log.last(), b.log.last(), "{what}: the logs differ");
    assert!(encode(a).unwrap() == encode(b).unwrap(), "{what}: the runs differ");
}

/// A random action: mostly walking at the nearest creature, and every way
/// to change the body, the gear and the pack.
fn random_action(g: &Game, r: &mut Rng) -> Action {
    let me = g.player();
    let ids: Vec<PartId> = me.body.parts.iter().map(|p| p.id).collect();
    let part = ids[r.index(ids.len())];
    let slots = me.body.part(part).map_or(0, |p| p.slots.len());
    let near = g.actors.iter().skip(1).min_by_key(|a| distance(a.pos, me.pos));
    match r.range(0, 24) {
        0 => Action::PickUp,
        1 => Action::Graft { holder: part, slot: r.index(slots), source: Source::Inventory(0) },
        2 => Action::Replace { part, source: Source::Floor(0) },
        3 => Action::GrowSlot { part, kind: Category::Limb },
        4 => Action::GrowPart { holder: part, slot: r.index(slots) },
        5 => Action::UpgradePart { part },
        6 => Action::HealPart { part },
        7 | 8 => Action::Equip { source: GearSource::Floor(r.index(g.gear_at(me.pos).len())), on: part },
        9 => Action::Equip { source: GearSource::Inventory(r.index(g.gear.len())), on: part },
        10 => Action::Use { source: ConsumableSource::Inventory(r.index(g.consumables.len())), part: Some(part) },
        11 | 12 => match (g.shot_options().first(), near) {
            (Some(o), Some(t)) => Action::Shoot { shot: o.shot, target: t.id },
            _ => Action::Wait,
        },
        13 => Action::Leap { dx: r.range(-1, 1), dy: r.range(-1, 1) },
        14 => Action::Wait,
        15 => Action::Move(r.range(-1, 1), r.range(-1, 1)),
        _ => near.map_or(Action::Wait, |a| Action::Move((a.pos.0 - me.pos.0).signum(), (a.pos.1 - me.pos.1).signum())),
    }
}

/// Which hard-to-save states a run was in when it was saved.
fn seen(g: &Game) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mut note = |on: bool, what| {
        if on {
            out.push(what);
        }
    };
    let parts = || g.actors.iter().flat_map(|a| &a.body.parts);
    let gear = || {
        g.gear
            .iter()
            .chain(g.floor_gear.iter().map(|(_, x)| x))
            .chain(g.actors.iter().flat_map(|a| a.body.grips.iter().map(|x| &x.gear)))
    };
    note(parts().any(|p| body::copied_from(p.def).is_some()), "a copied part");
    note(g.player().body.parts.iter().any(|p| p.disabled && p.hp < 0), "a disabled limb");
    note(parts().any(|p| p.is_seal()), "a guardian seal");
    note(parts().any(|p| p.armour.is_some()), "worn armour");
    note(g.actors.iter().any(|a| a.given.is_some()), "a personal name");
    note(g.actors.iter().any(|a| a.label.is_some()), "a mutant's name");
    note(g.actors.iter().any(|a| !a.status.list.is_empty()), "a status");
    note(g.actors.iter().any(|a| !a.status.charges.is_empty()), "a recharge");
    note(g.actors.iter().any(|a| !a.rules.grab.held.is_empty()), "a grab");
    note(g.actors.iter().any(|a| !a.rules.d2.regrow.is_empty()), "a regrowing head");
    note(g.actors.iter().any(|a| a.rules.b2.disguise.is_some()), "a mimic");
    note(!g.rules.rl3.risers.is_empty(), "a riser");
    note(!g.lore.known_potions.is_empty(), "a known potion");
    note(gear().any(|x| !x.roll.affixes.is_empty()), "an affix");
    note(gear().any(|x| x.loaded.is_some()), "a loaded launcher");
    note(!g.floor.is_empty(), "a loose part");
    out
}

/// Play `turns` random turns on a run and on a copy of it that is saved
/// and loaded every few turns; the two must never differ. Returns the
/// states the saves caught.
fn play_both(mut a: Game, seed: u64, turns: u32) -> Vec<&'static str> {
    let mut b = reloaded(&a);
    let mut r = Rng::new(seed ^ 0x5A7E);
    let mut caught = Vec::new();
    for turn in 0..turns {
        if a.state != RunState::Playing {
            break;
        }
        let action = random_action(&a, &mut r);
        for g in [&mut a, &mut b] {
            g.mulch += 5;
            g.player_act(action);
        }
        if a.state == RunState::Playing && turn % 10 == 9 {
            assert_same(&a, &b, &format!("seed {seed}, turn {turn}, {action:?}"));
            caught.extend(seen(&a));
            b = reloaded(&b);
        }
    }
    assert_eq!(a.state, b.state, "seed {seed}");
    assert_same(&a, &b, &format!("seed {seed}, the end"));
    caught
}

#[test]
fn slow_save_and_load_on_floors_changes_nothing() {
    let caught: Vec<&str> = par_seeds(0..48, |seed| {
        let mut g = Game::new(seed);
        g.enter_floor(1 + seed as u32 % 8);
        if seed % 3 != 0 {
            toughen(&mut g);
        }
        let mut ids = Vec::new();
        for kind in PotionKind::all().into_iter().skip(seed as usize % 7).step_by(7) {
            ids.push(Consumable::potion(kind, 1));
        }
        g.consumables = ids;
        play_both(g, seed, 150)
    })
    .into_iter()
    .flatten()
    .collect();
    for what in [
        "a copied part",
        "a guardian seal",
        "worn armour",
        "a personal name",
        "a mutant's name",
        "a status",
        "a recharge",
        "a known potion",
        "an affix",
        "a loose part",
        "a disabled limb",
    ] {
        assert!(caught.contains(&what), "no save held {what}");
    }
}

#[test]
fn slow_save_and_load_mid_fight_against_every_species_changes_nothing() {
    // Each species twice: whole, and so frail that it dies fast
    // (creatures that rise again).
    let n = Species::ALL.len() as u64;
    let caught: Vec<&str> = par_seeds(0..2 * n, |i| {
        let mut g = Game::arena(i);
        let me = g.player().pos;
        g.place_only_enemy(Species::ALL[(i % n) as usize], (me.0 + 2, me.1));
        if i >= n {
            for p in &mut g.actors[1].body.parts {
                p.hp = p.hp.min(2);
            }
        }
        g.add_test_kit();
        toughen(&mut g);
        play_both(g, i, 30)
    })
    .into_iter()
    .flatten()
    .collect();
    let missing: Vec<&str> =
        ["a grab", "a mimic", "a riser", "a loaded launcher"].into_iter().filter(|w| !caught.contains(w)).collect();
    assert!(missing.is_empty(), "no save held {missing:?}");
}

#[test]
fn followers_on_the_stairs_survive_a_save() {
    let (mut g, seed) = find_seed(0..40, |seed| {
        let mut g = Game::new(seed);
        g.enter_floor(3);
        toughen(&mut g);
        // A clever creature beside the player, who then takes the stairs.
        let stairs = g.stairs?;
        g.actors.truncate(1);
        g.actors[0].pos = stairs;
        spawn(&mut g, Species::Lich, (stairs.0 + 1, stairs.1));
        g.player_act(Action::Descend);
        (g.depth == 4 && !g.followers.is_empty()).then_some((g, seed))
    });
    assert_eq!(reloaded(&g).followers.len(), g.followers.len());
    // They still arrive, and at the same moment.
    g.left_arrival = true;
    play_both(g, seed, 80);
}

#[test]
fn disabled_limbs_stay_disabled_and_heal_after_a_save() {
    let mut g = human_game(2);
    let arm = find(&g.player().body, &body::HUMAN_ARM);
    g.actors[0].body.part_mut(arm).unwrap().hp = -1;
    g.actors[0].body.refresh_disabled();
    let mut back = reloaded(&g);
    let state = |g: &Game| g.player().body.part(arm).map(|p| (p.hp, p.disabled));
    assert_eq!(state(&back), Some((-1, true)));
    assert!(back.player().body.limbs_hold, "it still isn't destroyed under 1 HP");
    for _ in 0..30 {
        g.player_act(Action::Wait);
        back.player_act(Action::Wait);
    }
    assert!(state(&back).is_some_and(|(hp, disabled)| hp > 0 && !disabled), "{:?}", state(&back));
    assert_same(&g, &back, "after healing");
}

#[test]
fn heads_still_regrow_after_a_save() {
    use crate::creatures::serpents_d2::{HYDRA_HEAD, REGROWTH_STUMPS};
    let mut g = human_game(2);
    let on = torso(&g, 0);
    graft(&mut g, 0, &REGROWTH_STUMPS, Some(on));
    let head = graft(&mut g, 0, &HYDRA_HEAD, Some(on));
    g.player_act(Action::CutOff { part: head });
    assert!(seen(&g).contains(&"a regrowing head"));
    let mut back = reloaded(&g);
    for _ in 0..8 {
        g.player_act(Action::Wait);
        back.player_act(Action::Wait);
    }
    assert!(heads(&back.player().body).len() > 1, "it grew back");
    assert_same(&g, &back, "after regrowing");
}

#[test]
fn copies_of_parts_come_back_as_the_same_copies() {
    let head = &body::HUMAN_HEAD;
    let big = body::resized(head, 5);
    let fiery = body::elemented(big, Element::Fire);
    let organ = body::organ_variant(fiery, None, 3);
    let defs: [&'static PartDef; 6] = [head, big, fiery, organ, body::elemented(head, Element::Water), &SEAL];
    for def in defs {
        let back = <&'static PartDef>::from_saved(def.to_saved().unwrap()).unwrap();
        assert!(std::ptr::eq(back, def), "{:?} {:?}", def.size, def.element);
    }
    assert_eq!(organ.to_saved().unwrap().1.len(), 3, "every step is saved");
}

#[test]
fn part_and_gear_names_are_unique() {
    let mut names: Vec<&str> = ALL_PARTS.iter().map(|d| d.name).chain([SEAL.name]).collect();
    let all = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), all, "a save names parts, so each needs its own name");
    let mut gear: Vec<&str> = items::ALL_GEAR
        .iter()
        .map(|d| d.name)
        .chain([items::ROCK.name])
        .chain(junk::all_defs().map(|d| d.name))
        .collect();
    let all = gear.len();
    gear.sort_unstable();
    gear.dedup();
    assert_eq!(gear.len(), all);
}

#[test]
fn every_affix_kind_and_organ_survives() {
    let mut g = human_game(3);
    let borrowed = Affix::Borrowed(ALL_PARTS.iter().position(|d| d.category == Category::Extra).unwrap() as u16);
    let affixes =
        [borrowed, Affix::Element(Element::Fire), Affix::Keen].map(|affix| AffixRoll { affix, downside: None });
    let roll = Roll {
        affixes: affixes.to_vec(),
        cursed: true,
        known: true,
        unique: Some("Grafter's Kiss"),
        ..Roll::default()
    };
    let id = g.ids().next();
    g.gear.push(Gear::rolled(id, &items::KNIFE, roll.clone()));
    let extra = ALL_PARTS.iter().copied().find(|d| d.category == Category::Extra);
    g.consumables.push(Consumable::organ_from(OrganKind::Heart, Species::Rat, 2, extra, Some(Element::Wood)));
    let back = reloaded(&g);
    assert_eq!(back.gear.last().unwrap().roll, roll);
    assert_eq!(back.consumables, g.consumables);
    // Names, not numbers, are what the file holds.
    let bytes = encode(&g).unwrap();
    let extra_name = extra.unwrap().name;
    assert!(bytes.windows(extra_name.len()).any(|w| w == extra_name.as_bytes()));
}

#[test]
fn a_save_is_deleted_once_loaded() {
    let (store, _dir) = temp_store("load");
    assert!(store.saved().is_none());
    assert!(store.load().is_err());
    let g = Game::new(9);
    store.save(&g).unwrap();
    let header = store.saved().unwrap().header.unwrap();
    assert_eq!((header.version.as_str(), header.floor, header.turns), (VERSION, 1, 0));
    assert_same(&store.load().unwrap(), &g, "loaded");
    assert!(store.saved().is_none(), "one load per save");
}

#[test]
fn a_damaged_save_gives_an_error_and_stays() {
    let (store, dir) = temp_store("damaged");
    let good = encode(&Game::new(9)).unwrap();
    let path = dir.0.join("save.dat");
    let mut flipped = good.clone();
    *flipped.last_mut().unwrap() ^= 1;
    for bad in [Vec::new(), b"hello".to_vec(), good[..good.len() / 2].to_vec(), good[..40].to_vec(), flipped] {
        std::fs::write(&path, &bad).unwrap();
        assert!(store.saved().is_some(), "it is still offered, to be deleted");
        assert!(store.load().is_err());
        assert!(path.exists());
    }
    store.delete();
    assert!(store.saved().is_none());
}

#[test]
fn a_save_from_another_version_can_still_be_loaded() {
    let (store, dir) = temp_store("version");
    let g = Game::new(9);
    let bytes = encode(&g).unwrap();
    let ours = format!("version={VERSION}\n");
    let at = bytes.windows(ours.len()).position(|w| w == ours.as_bytes()).unwrap();
    let old = [&bytes[..at], b"version=0.0.1\n", &bytes[at + ours.len()..]].concat();
    std::fs::write(dir.0.join("save.dat"), old).unwrap();
    let header = store.saved().unwrap().header.unwrap();
    assert!(!header.is_this_version());
    assert_eq!(header.version, "0.0.1");
    assert_same(&store.load().unwrap(), &g, "loaded anyway");
}

#[test]
fn the_save_falls_back_to_the_second_folder() {
    let (_, dir) = temp_store("fallback");
    // A file where the first folder should be: nothing can be written there.
    let blocked = dir.0.join("blocked");
    std::fs::write(&blocked, "").unwrap();
    let store = Store::in_dirs(vec![blocked, dir.0.join("user")]);
    let g = Game::new(9);
    store.save(&g).unwrap();
    assert!(dir.0.join("user").join("save.dat").exists());
    assert_same(&store.load().unwrap(), &g, "from the second folder");
    // With both writable the first one is used and holds the only copy.
    let store = Store::in_dirs(vec![dir.0.join("a"), dir.0.join("user")]);
    std::fs::write(dir.0.join("user").join("save.dat"), "old").unwrap();
    store.save(&g).unwrap();
    assert!(dir.0.join("a").join("save.dat").exists() && !dir.0.join("user").join("save.dat").exists());
    // And with none, saving says so.
    let nowhere = Store::in_dirs(vec![dir.0.join("blocked")]);
    assert!(nowhere.save(&g).is_err());
}

#[test]
fn high_scores_keep_the_best_ten_in_order() {
    let (store, _dir) = temp_store("scores");
    assert!(store.scores(ScoreList::Drawn).is_empty());
    for (i, score) in [5.0, 1.0, 12.5, 7.0, 3.0, 9.0, 2.0, 8.0, 4.0, 6.0, 11.0, 0.5].into_iter().enumerate() {
        let s = Score {
            score,
            floor: i as u32,
            turns: 10,
            date: "2026-12-21".to_string(),
            version: VERSION.to_string(),
            cause: "Lost your last head to a rat".to_string(),
            won: false,
            code: "K7Q-4MX".to_string(),
        };
        store.add_score(ScoreList::Drawn, &s).unwrap();
    }
    assert!(store.scores(ScoreList::Seeded).is_empty(), "each list has a file of its own");
    let list = store.scores(ScoreList::Drawn);
    assert_eq!(list.len(), KEPT);
    assert_eq!(list.iter().map(|s| s.score).collect::<Vec<_>>(), [12.5, 11.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0]);
    assert_eq!((list[0].floor, list[0].cause.as_str()), (2, "Lost your last head to a rat"));
}

/// Loading a run interns the names in it. "You", as the source of a wound,
/// is still the player afterwards: their kills score.
#[test]
fn kills_still_score_after_loading_a_run_with_a_wound_you_dealt() {
    let mut g = gearless_arena(3, (3, 4));
    let i = spawn(&mut g, Species::Rat, (9, 4));
    let id = g.actors[i].id;
    give(&mut g, i, StatusKind::Bleed, 1, 9);
    g.actors[i].status.list[0].source = "you";
    let mut g = reloaded(&g);
    assert!(crate::mutate::is_interned("you"));
    g.test_kill(id, "you");
    assert_eq!(g.kills, 1);
    assert!(g.score > 0.0);
}

/// Before 0.7.0 the guardian's role was called "Boss".
#[test]
fn an_older_saves_boss_is_a_guardian() {
    let old = rmp_serde::to_vec_named("Boss").unwrap();
    assert_eq!(rmp_serde::from_slice::<Role>(&old).unwrap(), Role::Guardian);
}
