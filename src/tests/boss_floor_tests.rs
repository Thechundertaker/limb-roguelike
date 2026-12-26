//! Boss floors (`game::boss_floor`): what the stairs above offer, who is on
//! the floor, the gate, the fight and what the boss leaves. The menu is
//! tested in `ui/stairs_menu.rs`.

use crate::body::{Body, Category, ExtraEffect, Part, BOSS_INTELLIGENCE, BOSS_MIND};
use crate::creatures::alien_parts::{BULB_SKULL, PHASE_LEG};
use crate::game::alien_sounds::Strange;
use crate::game::boss_floor::{boss_budget, boss_head_hp, bosses_on_offer, is_boss_floor, Phase, BOSS_SCORE_MULT};
use crate::game::cues::Sound;
use crate::game::floors::ROCKS_PER_ROOM;
use crate::game::special_rooms::SpecialKind;
use crate::game::{Action, Cut, Game, Species, Way, DIRECTIONS, PLAYER_ID};
use crate::hints::{Hint, HintWatch, Seen};
use crate::item_roll::{UNIQUES, WORKED_QUALITY};
use crate::map::Tile;
use crate::mapgen::colosseum::{ARENA, ENTRANCE, GRAFT_ROOM, SHRINE, SMALL_ROOM};
use crate::mapgen::walk_distances;
use crate::mutate::{self, Role};
use crate::save::{decode, encode};
use crate::test_util::{graft, index, logged, par_seeds, spawn, sturdy_player};
use crate::theme::Theme;

/// On a boss floor, with nothing done yet.
pub(super) fn on_boss_floor(seed: u64, depth: u32) -> Game {
    let mut g = Game::new(seed);
    g.enter_floor(depth);
    g
}

pub(super) fn boss_id(g: &Game) -> u32 {
    g.boss.as_ref().expect("a boss floor").id
}

pub(super) fn phase(g: &Game) -> Phase {
    g.boss.as_ref().expect("a boss floor").phase
}

pub(super) fn gate(g: &Game) -> Vec<(i32, i32)> {
    g.boss.as_ref().expect("a boss floor").gate.clone()
}

/// Whether every gate tile is a `tile`.
fn gate_is(g: &Game, tile: Tile) -> bool {
    gate(g).iter().all(|t| g.map.tile(t.0, t.1) == tile)
}

/// Stand right outside the gate: where, and the step that goes in.
pub(super) fn at_the_gate(g: &mut Game) -> (i32, i32) {
    let outside = |t: &(i32, i32)| g.map.tile(t.0, t.1) == Tile::Floor && !g.rooms[ARENA].contains(*t);
    let (from, step) = gate(g)
        .into_iter()
        .find_map(|t| {
            let near = DIRECTIONS.iter().map(|d| ((t.0 - d.0, t.1 - d.1), *d));
            near.into_iter().find(|(from, _)| outside(from))
        })
        .expect("a way in");
    g.actors[0].pos = from;
    g.update_fov();
    step
}

/// Walk in, so that the gate shuts.
pub(super) fn walk_in(g: &mut Game) {
    let (dx, dy) = at_the_gate(g);
    assert!(g.player_act(Action::Move(dx, dy)), "{:?}", g.log.last());
}

fn heads(body: &Body) -> Vec<&Part> {
    body.parts.iter().filter(|p| p.category() == Category::Head).collect()
}

fn minds(body: &Body) -> usize {
    body.parts.iter().filter(|p| p.has_extra(ExtraEffect::BossMind)).count()
}

// ---- At the stairs ----

#[test]
fn every_fifth_floor_is_a_boss_floor() {
    let bosses: Vec<u32> = (0..=21).filter(|d| is_boss_floor(*d)).collect();
    assert_eq!(bosses, [5, 10, 15, 20]);
    for depth in 1..12 {
        let g = on_boss_floor(3, depth);
        assert_eq!(g.boss.is_some(), is_boss_floor(depth), "floor {depth}");
        assert_eq!(g.theme == Theme::Colosseum, is_boss_floor(depth), "floor {depth}");
    }
}

#[test]
fn the_stairs_above_offer_two_bosses_and_always_the_same_two() {
    for seed in 0..60 {
        for depth in [5, 10, 25] {
            let two = bosses_on_offer(seed, depth);
            assert_ne!(two[0].kind.species, two[1].kind.species);
            assert_ne!(two[0].given, two[1].given);
            for (a, b) in two.iter().zip(&bosses_on_offer(seed, depth)) {
                assert_eq!((a.type_name, a.given, a.element), (b.type_name, b.given, b.element));
            }
            for b in &two {
                assert!(!crate::creatures::young::is_young(b.kind.species), "{}", b.type_name);
                assert!(b.kind.points <= boss_budget(depth) + 0.01, "{} is worth {}", b.type_name, b.kind.points);
                assert!(!b.kind.proto.attacks().is_empty(), "{} can't fight", b.type_name);
                assert_eq!(b.kind.role, Role::FloorBoss);
            }
        }
    }
}

/// Chig: the boss you pick is the one you meet, by name, species and element.
#[test]
fn the_boss_picked_is_the_boss_met() {
    for seed in 0..30 {
        for which in 0..2 {
            let mut g = Game::new(seed);
            g.enter_floor(4);
            g.actors.truncate(1);
            g.rules.rl3.risers.clear();
            g.actors[0].pos = g.stairs.expect("stairs");
            assert_eq!(g.look_down(), Some([Way::Boss(0), Way::Boss(1)]));
            let mut g = decode(&encode(&g).expect("saves")).expect("loads");
            let picked = g.bosses_below().expect("two bosses")[which].clone();
            assert!(g.player_act(Action::DescendTo(Way::Boss(which))));
            assert_eq!((g.depth, g.theme), (5, Theme::Colosseum));
            let boss = g.actor(boss_id(&g)).expect("the boss");
            assert_eq!(boss.species, Some(picked.kind.species));
            assert_eq!(boss.given.map(|n| n.0), Some(picked.given));
            assert_eq!(boss.type_name(), picked.type_name);
            assert_eq!(boss.body.reissued(&mut Default::default()).main_element().is_some(), picked.element.is_some());
        }
    }
}

#[test]
fn a_forced_theme_has_no_boss_floors_but_its_own() {
    let mut g = Game::new_themed(1, Some(Theme::Caves));
    g.enter_floor(5);
    assert!(g.boss.is_none() && g.theme == Theme::Caves);
    let mut g = Game::new_themed(1, Theme::parse("colosseum"));
    g.enter_floor(3);
    assert!(g.boss.is_some());
}

#[test]
fn bosses_and_gates_get_their_hints() {
    let mut g = Game::new(6);
    g.enter_floor(4);
    g.actors.truncate(1);
    g.actors[0].pos = g.stairs.expect("stairs");
    g.update_fov();
    let due = |g: &Game, want: Hint| {
        let mut seen = Seen::default();
        Hint::ALL.iter().filter(|h| **h != want).for_each(|h| seen.add(*h));
        HintWatch::new(g).next(g, seen) == Some(want)
    };
    assert!(due(&g, Hint::BossChoice) && !due(&g, Hint::StairsChoice) && !due(&g, Hint::Gate));
    let mut g = on_boss_floor(6, 5);
    at_the_gate(&mut g);
    assert!(due(&g, Hint::Gate) && !due(&g, Hint::BossChoice));
}

// ---- The floor ----

#[test]
fn a_boss_floor_has_its_five_rooms_and_nobody_but_the_boss() {
    par_seeds(0..60, |seed| {
        let g = on_boss_floor(seed, 5 + 5 * (seed as u32 % 3));
        assert_eq!(g.rooms.len(), 5);
        assert_eq!((g.arrival_room, g.stairs_room), (Some(ENTRANCE), Some(ARENA)));
        let special: Vec<_> = g.special.iter().map(|s| (s.room, s.kind)).collect();
        assert_eq!(special, [(SHRINE, SpecialKind::Shrine), (GRAFT_ROOM, SpecialKind::GraftRoom)]);
        assert!(g.special[0].gift.is_some() && g.special[1].table_ready);
        // The boss alone, in the arena.
        assert_eq!(g.actors.len(), 2, "seed {seed}");
        assert_eq!(g.actors[1].id, boss_id(&g));
        assert_eq!(g.room_at(g.actors[1].pos), Some(ARENA));
        assert!(g.actors[1].pos != g.stairs.expect("stairs"));
        // Rocks, and what the boss would not hold, but no loot.
        assert!(g.floor_consumables.is_empty() && g.floor.is_empty());
        let loose = g.floor_gear.iter().filter(|(p, _)| *p != g.actors[1].pos);
        assert!(loose.clone().all(|(_, x)| x.is_litter()));
        assert!(loose.count() >= ROCKS_PER_ROOM * 5 - 1);
        // The arena is by far the largest, and its gate the only way in.
        let size = |r: usize| g.rooms[r].tiles().len();
        assert!([SMALL_ROOM, ENTRANCE, SHRINE, GRAFT_ROOM].into_iter().all(|r| size(r) * 4 < size(ARENA)));
        let mut g = g;
        gate(&g).iter().for_each(|t| g.map.set(t.0, t.1, Tile::Door));
        let steps = walk_distances(&g.map, g.arrival);
        let reached = |t: (i32, i32)| g.map.index(t).is_some_and(|i| steps[i].is_some());
        for (r, room) in g.rooms.iter().enumerate() {
            assert_eq!(room.tiles().into_iter().any(reached), r != ARENA, "seed {seed} room {r}");
        }
    });
}

#[test]
fn nobody_sees_past_the_gate() {
    let mut g = on_boss_floor(2, 5);
    at_the_gate(&mut g);
    assert!(g.rooms[ARENA].tiles().into_iter().all(|t| !g.player_sees(t)));
}

#[test]
fn no_creature_comes_later() {
    let mut g = on_boss_floor(4, 5);
    sturdy_player(&mut g);
    g.floor_turns = 98;
    for _ in 0..4 {
        g.player_act(Action::Wait);
    }
    assert!(g.floor_turns > 100);
    assert_eq!(g.actors.len(), 2);
}

// ---- The boss ----

#[test]
fn every_head_of_a_boss_is_raised_to_the_floors_flat_hp_and_thinks() {
    assert_eq!([5, 10, 15].map(boss_head_hp), [80, 130, 180]);
    par_seeds(0..80, |seed| {
        let depth = 5 + 5 * (seed as u32 % 3);
        let g = on_boss_floor(seed, depth);
        let boss = &g.actors[1];
        let heads = heads(&boss.body);
        for h in &heads {
            assert!(h.max_hp() >= boss_head_hp(depth), "{}: {} HP", boss.name(), h.max_hp());
            assert_eq!(h.hp, h.max_hp(), "{}", boss.name());
            let own = h.max_hp() - h.fortified;
            assert!(h.fortified == 0 || own < boss_head_hp(depth));
        }
        assert_eq!(minds(&boss.body), heads.len());
        assert!(boss.body.intelligence() >= BOSS_INTELLIGENCE * heads.len() as f32);
        assert!(boss.body.intelligence_tier() >= 3);
    });
}

/// Chig: a boss's head is an ordinary one once it is yours.
#[test]
fn a_severed_boss_head_has_no_extra_hp_and_no_mind() {
    let mut severed = 0;
    for seed in 0..20 {
        let mut g = on_boss_floor(seed, 5);
        let id = boss_id(&g);
        let Some(head) = heads(&g.actors[1].body).first().map(|h| h.id) else { continue };
        g.mulch_chance = 0;
        g.test_cut(id, head, "you", Cut::Sever);
        for (_, p) in &g.floor {
            assert_eq!(p.fortified, 0);
            assert!(!p.never_drops(), "{} dropped", p.name());
            assert!(p.hp <= p.max_hp());
            severed += usize::from(p.category() == Category::Head);
        }
    }
    assert!(severed > 5);
}

#[test]
fn nobody_can_grow_roll_or_borrow_a_bosss_mind() {
    assert!(!crate::body::ALL_PARTS.iter().any(|d| std::ptr::eq(*d, &BOSS_MIND)));
    let mut g = on_boss_floor(1, 5);
    let mind = Part::new(g.ids().next(), &BOSS_MIND, crate::body::LimbPos::Lower);
    assert!(mind.never_drops());
}

/// Two saves of one boss floor, before and in the fight, are the same game.
#[test]
fn a_boss_fight_survives_a_save() {
    let mut g = on_boss_floor(6, 10);
    for fighting in [false, true] {
        if fighting {
            sturdy_player(&mut g);
            walk_in(&mut g);
        }
        let mut back = decode(&encode(&g).expect("saves")).expect("loads");
        assert_eq!((phase(&back), gate(&back), boss_id(&back)), (phase(&g), gate(&g), boss_id(&g)));
        let hp = |g: &Game| heads(&g.actors[1].body).iter().map(|h| (h.hp, h.max_hp())).collect::<Vec<_>>();
        assert_eq!(hp(&back), hp(&g));
        assert_eq!(minds(&back.actors[1].body), minds(&g.actors[1].body));
        let mut on = decode(&encode(&g).expect("saves")).expect("loads");
        for _ in 0..5 {
            assert_eq!(back.player_act(Action::Wait), on.player_act(Action::Wait));
        }
        assert_eq!(back.rng_state(), on.rng_state());
    }
}

// ---- The gate ----

#[test]
fn the_gate_shuts_behind_you_and_the_stairs_stay_shut() {
    par_seeds(0..40, |seed| {
        let mut g = on_boss_floor(seed, 5);
        sturdy_player(&mut g);
        assert!(gate_is(&g, Tile::Gate));
        walk_in(&mut g);
        assert_eq!(phase(&g), Phase::Fighting);
        assert!(gate_is(&g, Tile::Door));
        assert!(logged(&g, "The gate slams shut behind you"));
        assert_eq!(g.room_at(g.player().pos), Some(ARENA), "seed {seed}");
        assert!(g.boss_lives() && !g.stairs_open());
        g.actors[0].pos = g.stairs.expect("stairs");
        assert_eq!(g.look_down(), None);
        assert!(!g.player_act(Action::Descend));
        assert_eq!(g.log.last().map(String::as_str), Some("The stairs stay shut until the boss is dead."));
        assert_eq!(g.depth, 5);
    });
}

#[test]
fn nobody_steps_through_the_arenas_wall_while_the_gate_is_shut() {
    let mut g = on_boss_floor(4, 5);
    walk_in(&mut g);
    graft(&mut g, 0, &PHASE_LEG, None);
    graft(&mut g, 0, &BULB_SKULL, None);
    g.sync_abilities();
    // A floor tile behind one tile of wall.
    let inside: Vec<_> = g.rooms[ARENA].tiles().into_iter().filter(|t| g.map.tile(t.0, t.1) == Tile::Floor).collect();
    let (from, d) = inside
        .iter()
        .flat_map(|t| DIRECTIONS.iter().map(|d| (*t, *d)))
        .find(|(t, d)| {
            g.map.is_solid((t.0 + d.0, t.1 + d.1)) && !g.rooms[ARENA].contains((t.0 + 2 * d.0, t.1 + 2 * d.1))
        })
        .expect("a tile by the wall");
    g.map.set(from.0 + 2 * d.0, from.1 + 2 * d.1, Tile::Floor);
    g.actors.truncate(1);
    g.actors[0].pos = from;
    let out = Action::WallStep { dx: d.0, dy: d.1 };
    assert!(!g.player_act(out));
    g.boss.as_mut().unwrap().phase = Phase::Over;
    assert!(g.player_act(out), "{:?}", g.log.last());
}

#[test]
fn landing_past_the_gate_shuts_it_too() {
    let mut g = on_boss_floor(3, 5);
    sturdy_player(&mut g);
    let me = g.rooms[ARENA].tiles().into_iter().find(|t| g.actor_at(*t).is_none()).expect("a tile");
    g.actors[0].pos = me;
    g.player_act(Action::Wait);
    assert!(gate_is(&g, Tile::Door));
    assert_eq!(phase(&g), Phase::Fighting);
}

/// Chig: allies next to you come in with you. Those further off stay out.
#[test]
fn allies_next_to_you_come_in_and_nothing_is_left_in_the_gate() {
    for seed in 0..20 {
        let mut g = on_boss_floor(seed, 5);
        sturdy_player(&mut g);
        let (dx, dy) = at_the_gate(&mut g);
        let me = g.player().pos;
        let free = |g: &Game, t: (i32, i32)| {
            g.map.tile(t.0, t.1) == Tile::Floor && g.actor_at(t).is_none() && !g.rooms[ARENA].contains(t)
        };
        // Next to the tile the player steps on, and in another room.
        let step = (me.0 + dx, me.1 + dy);
        let by = DIRECTIONS.iter().map(|d| (step.0 + d.0, step.1 + d.1)).find(|t| free(&g, *t));
        let Some(by) = by else { continue };
        let away = g.rooms[ENTRANCE].center();
        let ids = [by, away].map(|t| {
            let i = spawn(&mut g, Species::Hound, t);
            g.actors[i].rules.b2.parent = Some(PLAYER_ID);
            g.actors[i].id
        });
        let rock = crate::items::Gear::new(g.ids().next(), &crate::items::ROCK);
        g.floor_gear.push((step, rock));
        assert!(g.player_act(Action::Move(dx, dy)));
        let room = |id: u32| g.room_at(g.actors[index(&g, id)].pos);
        if g.actor(ids[0]).is_some() {
            assert_eq!(room(ids[0]), Some(ARENA), "seed {seed}");
        }
        assert_ne!(room(ids[1]), Some(ARENA), "seed {seed}");
        let shut = gate(&g);
        assert!(!g.floor_gear.iter().any(|(t, _)| shut.contains(t)), "the rock lies in the shut gate");
        assert!(g.actors.iter().all(|a| !shut.contains(&a.pos)));
    }
}

/// Chig: tier 3 followers wait, and arrive on the floor after.
#[test]
fn followers_wait_out_a_boss_floor() {
    let mut g = Game::new(6);
    g.enter_floor(4);
    g.actors.truncate(1);
    let (x, y) = g.stairs.expect("stairs");
    g.actors[0].pos = (x, y);
    spawn(&mut g, Species::Lich, (x + 1, y));
    assert!(g.player_act(Action::DescendTo(Way::Boss(1))));
    sturdy_player(&mut g);
    let turns = g.followers[0].turns;
    g.left_arrival = true;
    for _ in 0..turns + 5 {
        g.player_act(Action::Wait);
    }
    assert_eq!((g.followers.len(), g.followers[0].turns), (1, turns));
    g.test_kill(boss_id(&g), "you");
    g.actors.truncate(1);
    g.actors[0].pos = g.stairs.expect("stairs");
    assert!(g.player_act(Action::Descend), "{:?}", g.log.last());
    sturdy_player(&mut g);
    g.left_arrival = true;
    for _ in 0..g.followers[0].turns + 1 {
        g.player_act(Action::Wait);
    }
    assert!(logged(&g, "followed you down"));
}

/// It never avoids the player, nor gives up looking for them.
#[test]
fn a_boss_comes_for_you_and_keeps_to_its_arena() {
    let met = par_seeds(0..40, |seed| {
        let mut g = on_boss_floor(seed, 5);
        sturdy_player(&mut g);
        walk_in(&mut g);
        let id = boss_id(&g);
        for _ in 0..60 {
            let Some(boss) = g.actor(id) else { return true };
            assert_eq!(g.room_at(boss.pos), Some(ARENA), "seed {seed}");
            assert!(!boss.rules.t3.t3ai_weak && !boss.rules.t3.t3ai_retreat);
            if logged(&g, "your") || crate::map::distance(boss.pos, g.player().pos) == 1 {
                return true;
            }
            g.player_act(Action::Wait);
        }
        false
    });
    let shy = met.iter().filter(|m| !**m).count();
    assert!(shy <= 2, "{shy} of 40 bosses never came");
}

// ---- Its death ----

#[test]
fn a_dead_boss_opens_the_gate_and_the_stairs_scores_double_and_leaves_a_unique() {
    par_seeds(0..60, |seed| {
        let mut g = on_boss_floor(seed, 5);
        sturdy_player(&mut g);
        walk_in(&mut g);
        let id = boss_id(&g);
        let points = g.actors[index(&g, id)].points;
        let score = g.score;
        g.test_kill(id, "you");
        assert_eq!(phase(&g), Phase::Over, "seed {seed}");
        assert!(gate_is(&g, Tile::Floor));
        assert!(g.stairs_open() && logged(&g, "The boss is dead: the gate and the stairs are open."));
        assert!(logged(&g, "Far above, something like applause."));
        assert!(g.cues.iter().any(|c| c.sound == Sound::Alien(Strange::FarApplause)), "seed {seed}");
        assert!((g.score - score - BOSS_SCORE_MULT * points).abs() < 0.01, "seed {seed}");
        assert_eq!(g.uniques_found.len(), 1);
        let uniques = g.floor_gear.iter().filter(|(_, x)| x.name().contains(g.uniques_found[0])).count();
        assert_eq!(uniques, 1, "seed {seed}: {}", g.uniques_found[0]);
        g.actors.truncate(1);
        g.rules.rl3.risers.clear();
        g.actors[0].pos = g.stairs.expect("stairs");
        assert!(g.player_act(Action::Descend), "{:?}", g.log.last());
        assert_eq!(g.depth, 6);
        assert!(g.boss.is_none());
    });
}

#[test]
fn a_boss_killed_through_the_open_gate_still_opens_the_stairs() {
    let mut g = on_boss_floor(8, 5);
    g.test_kill(boss_id(&g), "you");
    assert!(gate_is(&g, Tile::Floor) && g.stairs_open());
}

#[test]
fn once_every_unique_is_out_a_boss_leaves_a_masterwork() {
    let mut g = on_boss_floor(5, 10);
    g.uniques_found = UNIQUES.iter().map(|u| u.name).collect();
    let before = g.floor_gear.len();
    let held = g.actors[1].body.grips.len() + g.actors[1].mind.pack.len();
    g.test_kill(boss_id(&g), "you");
    assert!(g.floor_gear.len() > before + held);
    let (_, prize) = g.floor_gear.last().expect("the prize");
    assert_eq!(prize.roll.quality(), WORKED_QUALITY.len() - 1);
}

/// One that rises again is still the boss: no exit before it stays down.
#[test]
fn a_boss_that_rises_keeps_its_heads_and_the_stairs_shut() {
    let budget = boss_budget(5);
    let risers = Species::ALL.into_iter().filter(|s| {
        let k = mutate::Kind::plain(*s, Role::FloorBoss);
        k.points <= budget
            && k.proto
                .parts
                .iter()
                .any(|p| p.extras().any(|e| matches!(e, ExtraEffect::RiseAgain(_) | ExtraEffect::AshHeart)))
    });
    let mut seen = 0;
    for s in risers {
        let mut g = on_boss_floor(1, 5);
        // Another species in the boss's place.
        let at = g.actors[1].pos;
        g.actors.truncate(1);
        let id = g.spawn_kind(&mutate::Kind::plain(s, Role::FloorBoss), at, Some(ARENA));
        g.boss.as_mut().expect("a boss floor").id = id;
        let i = index(&g, id);
        let Some(head) = heads(&g.actors[i].body).first().map(|h| h.id) else { continue };
        if heads(&g.actors[i].body).len() > 1 {
            continue;
        }
        g.test_cut(id, head, "you", Cut::Destroy);
        seen += 1;
        assert!(g.boss_lives(), "{} rises again", s.name());
        assert_eq!(phase(&g), Phase::Waiting);
        let risen = g.actor(id).or(g.rules.rl3.risers.first().map(|r| &r.actor)).expect("lies there or stands");
        assert!(heads(&risen.body).iter().all(|h| h.max_hp() >= boss_head_hp(5)), "{}", s.name());
        // (A hollow one may fight on without a head, and so without a mind.)
        assert_eq!(minds(&risen.body), heads(&risen.body).len(), "{}", s.name());
    }
    assert!(seen > 0);
}
