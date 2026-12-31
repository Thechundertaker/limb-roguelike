//! The tutorial, played through with the actions its keys give, and the
//! contextual hints.

use crate::body::{Category, LimbPos, Part, PartId, APE_ARM, CRAB_CLAW, HUMAN_ARM, HUMAN_HAND};
use crate::game::tutorial::{Step, STEPS};
use crate::game::{Action, Game, RunState, Source, Species};
use crate::hints::{Hint, HintWatch, Seen};
use crate::map::{distance, Tile};
use crate::test_util::{bare_arena, extra_with, find, give, graft, loose, spawn, spawn_as};

fn step(g: &Game) -> Step {
    g.tutorial.as_ref().unwrap().step()
}

fn door_open(g: &Game) -> bool {
    g.tutorial_text()[0].starts_with("The door is open")
}

/// Walk to a tile, as clicking it does.
fn walk(g: &mut Game, to: (i32, i32)) {
    for _ in 0..200 {
        let me = g.player().pos;
        if me == to {
            return;
        }
        let next = g.known_path(me, to).unwrap_or_else(|| panic!("no way from {me:?} to {to:?}"))[0];
        g.player_act(Action::Move(next.0 - me.0, next.1 - me.1));
    }
    panic!("never got to {to:?}");
}

/// Go for the nearest creature and bump it until `until` holds.
fn fight(g: &mut Game, until: impl Fn(&Game) -> bool) {
    for _ in 0..300 {
        if until(g) {
            return;
        }
        let me = g.player().pos;
        let foe =
            g.actors.iter().skip(1).filter(|a| a.energy > -100_000).map(|a| a.pos).min_by_key(|p| distance(*p, me));
        let to = foe.and_then(|p| g.path(me, p)).map_or(me, |p| p[0]);
        g.player_act(if to == me { Action::Wait } else { Action::Move(to.0 - me.0, to.1 - me.1) });
    }
    panic!("the fight never ended at {:?}: {:#?}", step(g), &g.log[g.log.len().saturating_sub(10)..]);
}

/// Through the open door into the next room.
fn next_room(g: &mut Game) {
    assert!(door_open(g), "still at {:?}", step(g));
    let (x, y) = g.player().pos;
    let door = (x..g.map.width).find(|x| g.map.is_walkable(*x, 9) && !g.map.is_walkable(*x, 8)).unwrap();
    let _ = y;
    walk(g, (door + 1, 9));
    assert!(!door_open(g));
}

fn floor_part(g: &Game, def: &'static crate::body::PartDef) -> (i32, i32) {
    g.floor.iter().find(|(_, p)| std::ptr::eq(p.def, def)).expect("the part lies there").0
}

fn empty_slot(g: &Game, kind: Category) -> (PartId, usize) {
    let body = &g.player().body;
    let free =
        |p: &Part| p.slots.iter().zip(&p.slot_kinds).position(|(s, k)| s.is_none() && *k == kind).map(|i| (p.id, i));
    body.parts.iter().find_map(free).expect("an empty slot")
}

/// Play up to `stop`, doing what the text says.
fn play_to(g: &mut Game, stop: Step) {
    while step(g) != stop || door_open(g) {
        if door_open(g) {
            next_room(g);
            continue;
        }
        let now = step(g);
        match now {
            Step::Walk => {
                for d in [1, 1, -1] {
                    assert!(g.player_act(Action::Move(d, 0)));
                }
            }
            Step::Wait => {
                g.player_act(Action::Wait);
            }
            Step::Rat => fight(g, |g| step(g) != Step::Rat),
            Step::Aim => {
                for _ in 0..50 {
                    let me = g.player().pos;
                    let near = g.actors.iter().skip(1).find(|a| distance(a.pos, me) == 1);
                    let Some((target, leg)) =
                        near.map(|a| (a.id, a.body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id))
                    else {
                        g.player_act(Action::Wait);
                        continue;
                    };
                    assert!(g.player_act(Action::Attack { target, attack: 0, aim: Some(leg) }));
                    break;
                }
            }
            Step::Beetle => fight(g, |g| step(g) != Step::Beetle || door_open(g)),
            Step::Gather => {
                let pile = g.mulch_piles.iter().map(|m| m.0).max().unwrap();
                walk(g, pile);
            }
            Step::Graft => {
                let at = floor_part(g, &CRAB_CLAW);
                walk(g, at);
                let hand = find(&g.player().body, &HUMAN_HAND);
                assert!(g.player_act(Action::Replace { part: hand, source: Source::Floor(0) }));
            }
            Step::Heal | Step::Mend => {
                let part = g.player().body.parts.iter().min_by_key(|p| p.hp).unwrap().id;
                assert!(g.player_act(Action::HealPart { part }), "{:?}", g.log.last());
            }
            Step::Slot => {
                let torso = find(&g.player().body, &crate::body::HUMAN_TORSO);
                assert!(g.player_act(Action::GrowSlot { part: torso, kind: Category::Limb }), "{:?}", g.log.last());
            }
            Step::Fill => {
                let at = floor_part(g, &APE_ARM);
                walk(g, at);
                let (holder, slot) = empty_slot(g, Category::Limb);
                assert!(g.player_act(Action::Graft { holder, slot, source: Source::Floor(0) }), "{:?}", g.log.last());
            }
            Step::Crab => fight(g, |g| step(g) != Step::Crab),
            Step::Disabled => {
                assert!(g.player().body.parts.iter().any(|p| p.disabled), "an arm is out");
                fight(g, |g| step(g) != Step::Disabled || door_open(g));
            }
            Step::Evolve => {
                let ready = |p: &&Part| {
                    p.evolve_refusal().is_none() && p.category() != Category::Extra && p.upgrade_price().is_some()
                };
                let part = g.player().body.parts.iter().find(ready).expect("a part at 10%").id;
                assert!(g.player_act(Action::UpgradePart { part }), "{:?}", g.log.last());
            }
            Step::Guardian => {
                assert_eq!(g.seals(), 2);
                fight(g, |g| step(g) != Step::Guardian);
            }
            Step::Stairs => {
                let stairs = g.stairs.unwrap();
                walk(g, stairs);
                assert!(g.player_act(Action::Descend));
                return;
            }
        }
    }
}

#[test]
fn the_whole_tutorial_can_be_played() {
    let mut g = Game::new_tutorial();
    let mut last = Step::Walk;
    for (s, _) in STEPS {
        play_to(&mut g, s);
        assert!(s >= last);
        last = s;
        for line in g.tutorial_text() {
            assert!(line.len() <= 80, "too long: {line}");
        }
        assert!((1..=3).contains(&g.tutorial_text().len()));
    }
    assert_eq!(g.map.tile(g.stairs.unwrap().0, g.stairs.unwrap().1), Tile::Stairs);
    let stairs = g.stairs.unwrap();
    walk(&mut g, stairs);
    assert!(g.player_act(Action::Descend));
    assert!(g.tutorial.as_ref().unwrap().complete, "Tutorial complete");
    assert_eq!(
        (g.state, g.score, g.kills, g.depth),
        (RunState::Playing, 0.0, 0, 1),
        "it scores nothing and leads nowhere"
    );
}

#[test]
fn the_first_run_goes_on_to_floor_1_with_the_same_character() {
    let mut g = Game::new_tutorial_run();
    play_to(&mut g, Step::Stairs);
    assert!(g.tutorial_text().iter().any(|l| l.contains("first floor")));
    let stairs = g.stairs.unwrap();
    walk(&mut g, stairs);
    g.mulch = 9;
    assert!(g.player_act(Action::Descend));
    let parts = |g: &Game| g.player().body.parts.iter().map(|p| (p.id, p.name().to_string())).collect::<Vec<_>>();
    let (body, natural) = (parts(&g), g.player().rules.b2.natural.clone());
    let mut run = g.into_run(42);
    assert_eq!(parts(&run), body, "the same parts, the grown and grafted ones too");
    assert_eq!(run.player().rules.b2.natural, natural);
    assert!(run.player().body.damaged_parts().is_empty(), "healed");
    assert_eq!((run.mulch, run.depth, run.score, run.kills, run.player_turns), (9, 1, 0.0, 0, 0));
    assert!(run.tutorial.is_none() && run.from_tutorial && !run.seeded);
    assert_eq!(run.log[0], "You take the stairs down to floor 1. From here on, death is final.");
    // The floor is that of the run's code, and new parts get ids of their own.
    let plain = Game::new(42);
    assert_eq!((run.map.width, run.map.height, run.stairs), (plain.map.width, plain.map.height, plain.stairs));
    let all: Vec<PartId> = run.actors.iter().flat_map(|a| a.body.parts.iter().map(|p| p.id)).collect();
    let next = run.ids().next();
    assert!(all.iter().all(|id| *id < next));
    assert_eq!(all.iter().collect::<std::collections::HashSet<_>>().len(), all.len());
    // It is a run like any other from here: saved, and played on.
    let mut back = crate::save::decode(&crate::save::encode(&run).unwrap()).unwrap();
    assert!(back.from_tutorial);
    assert!(back.player_act(Action::Wait));
}

#[test]
fn a_room_started_again_still_leads_on() {
    let mut g = Game::new_tutorial_run();
    g.tutorial_restart_room("Again.");
    assert!(g.tutorial.is_some_and(|t| t.leads_on));
}

#[test]
fn dying_starts_the_room_again_healed() {
    let mut g = Game::new_tutorial();
    play_to(&mut g, Step::Rat);
    let head = |g: &Game| {
        g.player().body.parts.iter().find(|p| p.category() == Category::Head).map(|p| (p.id, p.hp, p.max_hp()))
    };
    for _ in 0..2 {
        // Any blow to the head kills now.
        for _ in 0..400 {
            let i = g.actors[0].body.parts.iter().position(|p| p.category() == Category::Head).unwrap();
            g.actors[0].body.parts[i].hp = 1;
            let tries = g.log.iter().filter(|l| l.contains("try that room again")).count();
            assert_eq!(tries, 0);
            g.player_act(Action::Wait);
            if g.log.iter().any(|l| l.contains("try that room again")) {
                break;
            }
        }
        assert!(g.log.last().unwrap().contains("try that room again"), "{:?}", g.log.last());
        assert_eq!(g.state, RunState::Playing);
        assert_eq!(step(&g), Step::Rat);
        let (_, hp, max) = head(&g).unwrap();
        assert_eq!(hp, max);
        g.log.clear();
    }
    // And it can still be won.
    play_to(&mut g, Step::Gather);
}

#[test]
fn a_part_that_was_used_up_comes_back() {
    let mut g = Game::new_tutorial();
    play_to(&mut g, Step::Graft);
    let at = floor_part(&g, &CRAB_CLAW);
    walk(&mut g, at);
    assert!(g.player_act(Action::MulchPart { source: Source::Floor(0) }));
    assert_eq!(floor_part(&g, &CRAB_CLAW), at, "another one");
    play_to(&mut g, Step::Slot);
    g.mulch = 0;
    g.player_act(Action::Wait);
    play_to(&mut g, Step::Crab);
}

#[test]
fn the_rooms_stay_shut_until_their_lesson_is_done() {
    let mut g = Game::new_tutorial();
    let doors = |g: &Game| (0..g.map.width).filter(|x| g.map.tile(*x, 9) == Tile::Door).count();
    assert_eq!(doors(&g), 6);
    assert!(!g.map.is_walkable(8, 9));
    play_to(&mut g, Step::Rat);
    assert_eq!(doors(&g), 5);
}

#[test]
fn a_save_never_holds_the_tutorial() {
    let g = Game::new_tutorial();
    let back = crate::save::decode(&crate::save::encode(&g).unwrap()).unwrap();
    assert!(back.tutorial.is_none());
}

// ---- Contextual hints ----

/// Show every hint that is due over the next turns.
fn due(g: &mut Game, watch: &mut HintWatch, seen: &mut Seen) -> Vec<Hint> {
    let mut out = Vec::new();
    for _ in 0..Hint::ALL.len() + 2 {
        if let Some(h) = watch.next(g, *seen) {
            assert!(watch.next(g, Seen::default()).is_none(), "at most one a turn");
            seen.add(h);
            out.push(h);
        }
        g.player_turns += 1;
    }
    out
}

#[test]
fn every_hint_fires_once_when_its_thing_happens() {
    let me = (3, 4);
    type Setup = (Hint, fn(&mut Game));
    let setups: Vec<Setup> = vec![
        (Hint::Enemy, |g| {
            spawn(g, Species::Rat, (6, 4));
        }),
        (Hint::Disabled, |g| {
            let arm = find(&g.player().body, &HUMAN_ARM);
            g.actors[0].body.part_mut(arm).unwrap().hp = 0;
            g.actors[0].body.refresh_disabled();
        }),
        (Hint::Sever, |g| g.message("The rat's leg is severed!".to_string())),
        (Hint::Status, |g| give(g, 0, crate::status::StatusKind::Slow, 1, 3)),
        (Hint::LoosePart, |g| loose(g, &HUMAN_ARM, (5, 4))),
        (Hint::Mulch, |g| g.mulch_piles.push(((5, 4), 3))),
        (Hint::Gear, |g| {
            let gear = crate::items::Gear::new(g.ids().next(), crate::items::ALL_GEAR[0]);
            g.floor_gear.push(((5, 4), gear));
        }),
        (Hint::Consumable, |g| {
            let c = g.random_potion();
            g.floor_consumables.push(((5, 4), c));
        }),
        (Hint::Stairs, |g| g.stairs = Some((5, 4))),
        (Hint::StairsChoice, |g| {
            g.arena = false;
            g.map.set(3, 4, crate::map::Tile::Stairs);
        }),
        (Hint::CunningMind, |g| g.rules.t3_noticed = true),
        (Hint::Evolve, |g| {
            let arm = find(&g.player().body, &HUMAN_ARM);
            g.actors[0].body.part_mut(arm).unwrap().acceptance = 0.1;
        }),
        (Hint::ExtraSlot, |g| {
            let torso = find(&g.player().body, &crate::body::HUMAN_TORSO);
            g.actors[0].body.part_mut(torso).unwrap().accepted_slot = true;
        }),
        (Hint::RunInfo, |g| {
            g.lore.learn_potion(crate::consumables::PotionKind::Mending);
        }),
        (Hint::Water, |g| g.map.set(5, 4, crate::map::Tile::Shallow)),
        (Hint::Chasm, |g| g.map.set(5, 4, crate::map::Tile::Chasm)),
        (Hint::Hive, |g| {
            g.theme = crate::theme::Theme::Hive;
            let i = spawn(g, Species::GiantAnt, (9, 4));
            g.actors[i].mind.room = Some(0);
        }),
        (Hint::Statue, |g| {
            let i = spawn(g, Species::Scarecrow, (9, 4));
            g.actors[i].rules.statue = true;
        }),
        (Hint::Dark, |g| g.theme = crate::theme::Theme::Haunt),
        (Hint::Crossing, |g| {
            graft(g, 0, extra_with(crate::body::ExtraEffect::Swims), None);
        }),
        (Hint::Ability, |g| {
            graft(g, 0, extra_with(crate::body::ExtraEffect::Leap(3, 5)), None);
            g.sync_abilities();
        }),
    ];
    for (hint, set) in setups {
        let mut g = bare_arena(1, me);
        let mut watch = HintWatch::new(&g);
        let mut seen = Seen::default();
        assert_eq!(due(&mut g, &mut watch, &mut seen), [], "nothing has happened yet");
        set(&mut g);
        // Those two are about creatures in sight, which have a hint too.
        if matches!(hint, Hint::Hive | Hint::Statue) {
            seen.add(Hint::Enemy);
        }
        assert_eq!(due(&mut g, &mut watch, &mut seen), [hint]);
        // A new run doesn't bring it back.
        let mut watch = HintWatch::new(&g);
        assert_eq!(due(&mut g, &mut watch, &mut seen), []);
    }
}

#[test]
fn a_guardian_and_a_follower_get_their_hints() {
    let mut g = bare_arena(1, (3, 4));
    let mut watch = HintWatch::new(&g);
    let mut seen = Seen::default();
    let i = spawn_as(&mut g, Species::Rat, (6, 4), crate::game::Temperament::Aggressive);
    let seal = Part::new(g.ids().next(), &crate::body::SEAL, LimbPos::Lower);
    let root = g.actors[i].body.parts[0].id;
    g.actors[i].body.add(seal, Some(root));
    assert_eq!(due(&mut g, &mut watch, &mut seen), [Hint::Enemy, Hint::Seal]);
    let actor = g.actors.remove(i);
    g.followers.push(crate::game::Follower { actor, turns: 5 });
    assert_eq!(due(&mut g, &mut watch, &mut seen), [Hint::Follower]);
}

#[test]
fn hints_are_short_and_remembered_by_name() {
    let mut seen = Seen::default();
    for h in Hint::ALL {
        assert!(h.text().len() <= 95, "{h:?} is {} long", h.text().len());
        assert!(!seen.has(*h));
        seen.add(*h);
    }
    assert_eq!(Seen::parse(&seen.serialize()), seen);
    assert_eq!(Seen::parse("mulch, no-such-hint").serialize(), "mulch");
}
