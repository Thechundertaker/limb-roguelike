//! Independent review tests for the floors + mutation patch.
#![allow(unused_imports, dead_code)]

use std::collections::HashSet;

use crate::body::{self, human, Body, Category, IdGen, LimbPos, Part, PartId};
use crate::game::floors::{budgets, guardian_budgets};
use crate::game::{Action, Cut, Game, RunState, Species, Temperament, DIRECTIONS, PLAYER_ID};
use crate::map::{distance, Tile};
use crate::mapgen;
use crate::mutate::{self, Kind, Role};
use crate::rng::Rng;
use crate::status::{Status, StatusKind};
use crate::test_util::{find_seed, par_seeds, toughen};

fn sound(b: &Body, what: &str) -> Result<(), String> {
    if !b.is_alive() {
        return Err(format!("{what}: dead"));
    }
    if b.parts[0].category() != Category::Head {
        return Err(format!("{what}: root not head"));
    }
    let ids: HashSet<PartId> = b.parts.iter().map(|p| p.id).collect();
    if ids.len() != b.parts.len() {
        return Err(format!("{what}: dup ids"));
    }
    for p in &b.parts {
        if p.slots.len() != p.slot_kinds.len() || p.slots.len() != p.slot_origins.len() {
            return Err(format!("{what}: slot arrays differ on {}", p.name()));
        }
        if p.hp != p.max_hp() {
            return Err(format!("{what}: {} hp {} max {}", p.name(), p.hp, p.max_hp()));
        }
        if p.acceptance > 1.0 {
            return Err(format!("{what}: acceptance {}", p.acceptance));
        }
        for c in p.slots.iter().flatten() {
            if !ids.contains(c) {
                return Err(format!("{what}: dangling slot on {}", p.name()));
            }
        }
        let holders: Vec<(&Part, usize)> = b
            .parts
            .iter()
            .flat_map(|h| h.slots.iter().enumerate().filter(|(_, s)| **s == Some(p.id)).map(move |(i, _)| (h, i)))
            .collect();
        if p.id == b.parts[0].id {
            if !holders.is_empty() {
                return Err(format!("{what}: root held"));
            }
        } else {
            if holders.len() != 1 {
                return Err(format!("{what}: {} held {} times", p.name(), holders.len()));
            }
            let (h, i) = holders[0];
            if h.slot_kinds[i] != p.category() {
                return Err(format!("{what}: {} in a {:?} slot of {}", p.name(), h.slot_kinds[i], h.name()));
            }
        }
    }
    if b.branch(b.parts[0].id).len() != b.parts.len() {
        return Err(format!("{what}: disconnected"));
    }
    Ok(())
}

#[test]
#[ignore = "exploratory fuzz: run with --release -- --ignored --nocapture"]
fn explore_all_species_generate() {
    let mut bad: Vec<String> = Vec::new();
    let mut n = 0;
    for (si, s) in Species::ALL.iter().enumerate() {
        let base = mutate::species_points(*s);
        let root_def = s.body(&mut IdGen::default()).parts[0].def;
        for seed in 0..40u64 {
            let mut rng = Rng::new(seed * 131 + si as u64);
            for mult in [1.0f32, 1.1, 1.5, 2.0, 3.4, 6.0, 15.0] {
                let budget = (base * mult * 2.0).round() / 2.0;
                let k = mutate::generate(*s, Role::Loner, budget, &mut rng);
                n += 1;
                let what = format!("{} budget {budget} seed {seed} => {}", s.name(), k.name);
                if let Err(e) = sound(&k.proto, &what) {
                    bad.push(e);
                }
                let r = k.proto.parts[0].def;
                if r.name != root_def.name || r.vision != root_def.vision {
                    bad.push(format!("{what}: root head is {}", r.name));
                }
                if k.points != k.proto.total_points() {
                    bad.push(format!("{what}: points"));
                }
                if mutate::budget_spent(&k.proto) > budget + 1e-3 && budget >= base {
                    bad.push(format!("{what}: spent {} of {budget}", mutate::budget_spent(&k.proto)));
                }
                let b2 = mutate::mutate_further(&k, budget * 2.0, &mut rng);
                let what2 = format!("{what} => guardian {}", b2.name);
                if let Err(e) = sound(&b2.proto, &what2) {
                    bad.push(e);
                }
                if mutate::budget_spent(&b2.proto) > budget * 2.0 + 1e-3 {
                    bad.push(format!("{what2}: spent {} of {}", mutate::budget_spent(&b2.proto), budget * 2.0));
                }
                if b2.proto.parts[0].def.name != root_def.name {
                    bad.push(format!("{what2}: root head"));
                }
                if b2.points + 1e-3 < k.points && k.history.donor.is_some() == b2.history.donor.is_some() {
                    bad.push(format!("{what2}: guardian worth less {} < {}", b2.points, k.points));
                }
                let mut ids = IdGen::default();
                let c = k.body(&mut ids);
                if let Err(e) = sound(&c, &format!("{what} copy")) {
                    bad.push(e);
                }
                if c.total_points() != k.points {
                    bad.push(format!("{what}: copy points"));
                }
            }
        }
    }
    bad.sort();
    bad.dedup();
    println!("{n} kinds, {} problems", bad.len());
    for b in bad.iter().take(60) {
        println!("{b}");
    }
    assert!(bad.is_empty());
}

fn all_part_ids(g: &Game) -> Vec<PartId> {
    let mut v: Vec<PartId> = Vec::new();
    for a in &g.actors {
        v.extend(a.body.parts.iter().map(|p| p.id));
    }
    for f in &g.followers {
        v.extend(f.actor.body.parts.iter().map(|p| p.id));
    }
    v.extend(g.floor.iter().map(|(_, p)| p.id));
    v.extend(g.inventory.iter().map(|p| p.id));
    v
}

fn check(g: &Game, what: &str) -> Result<(), String> {
    let ids = all_part_ids(g);
    let set: HashSet<PartId> = ids.iter().copied().collect();
    if set.len() != ids.len() {
        return Err(format!("{what}: duplicate part ids"));
    }
    let mut aid: Vec<u32> = g.actors.iter().map(|a| a.id).chain(g.followers.iter().map(|f| f.actor.id)).collect();
    let n = aid.len();
    aid.sort();
    aid.dedup();
    if aid.len() != n {
        return Err(format!("{what}: duplicate actor ids"));
    }
    let mut at = Vec::new();
    for a in &g.actors {
        if g.map.is_solid(a.pos) {
            return Err(format!("{what}: {} in wall", a.name()));
        }
        at.push(a.pos);
        if a.mind.bound {
            if let Some(r) = a.mind.room {
                if !g.rooms[r].contains(a.pos) {
                    return Err(format!("{what}: bound {} outside its room", a.name()));
                }
            }
        }
        for p in &a.body.parts {
            if !a.is_player() && p.hp > p.max_hp() {
                return Err(format!("{what}: {} {} hp over max", a.name(), p.name()));
            }
        }
    }
    at.sort();
    at.dedup();
    if at.len() != g.actors.len() {
        return Err(format!("{what}: shared tile"));
    }
    if g.floor.iter().any(|(_, p)| p.is_seal()) {
        return Err(format!("{what}: seal on the floor"));
    }
    if g.inventory.iter().any(|p| p.is_seal()) {
        return Err(format!("{what}: seal in pack"));
    }
    Ok(())
}

fn check_new_floor(g: &Game, what: &str) -> Result<(), String> {
    let stairs = g.stairs.ok_or("no stairs")?;
    let d = mapgen::walk_distances(&g.map, g.player().pos);
    if d[g.map.index(stairs).unwrap()].is_none() {
        return Err(format!("{what}: stairs unreachable"));
    }
    if g.seals() == 0 {
        return Err(format!("{what}: no seals"));
    }
    for a in g.actors.iter().skip(1) {
        if d[g.map.index(a.pos).unwrap()].is_none() {
            return Err(format!("{what}: {} unreachable", a.name()));
        }
        if a.pos == stairs {
            return Err(format!("{what}: creature on stairs"));
        }
        if g.room_at(a.pos) == g.arrival_room {
            return Err(format!("{what}: creature in start room"));
        }
        if a.label.is_some_and(|l| l.is_empty()) {
            return Err(format!("{what}: empty name"));
        }
    }
    if g.floor_gear.iter().any(|(p, _)| *p == stairs) {
        return Err(format!("{what}: gear on stairs"));
    }
    if g.actor_at(g.player().pos).map(|a| a.id) != Some(PLAYER_ID) {
        return Err(format!("{what}: player shares tile"));
    }
    check(g, what)
}

#[test]
#[ignore = "exploratory fuzz: run with --release -- --ignored --nocapture"]
fn explore_floor_generation_many_seeds() {
    let mut bad = Vec::new();
    let t = std::time::Instant::now();
    let mut worst = 0u128;
    let mut most = 0;
    for seed in 0..400u64 {
        let t0 = std::time::Instant::now();
        let mut g = Game::new(seed);
        if let Err(e) = check_new_floor(&g, &format!("seed {seed} floor 1")) {
            bad.push(e);
        }
        for depth in 2..=12 {
            let t1 = std::time::Instant::now();
            g.enter_floor(depth);
            worst = worst.max(t1.elapsed().as_millis());
            most = most.max(g.actors.len());
            if let Err(e) = check_new_floor(&g, &format!("seed {seed} floor {depth}")) {
                bad.push(e);
            }
        }
        let _ = t0;
    }
    println!("total {:?}, worst floor gen {worst} ms, most actors {most}", t.elapsed());
    for b in bad.iter().take(40) {
        println!("{b}");
    }
    assert!(bad.is_empty(), "{} problems", bad.len());
}

#[test]
#[ignore = "exploratory fuzz: run with --release -- --ignored --nocapture"]
fn explore_sight_asymmetry() {
    let (mut los_not_fov, mut fov_not_los, mut both) = (0u64, 0u64, 0u64);
    let mut example = None;
    for seed in 0..40u64 {
        let g = Game::new(seed);
        let range = 8;
        for y in 0..g.map.height {
            for x in 0..g.map.width {
                if !g.map.is_walkable(x, y) {
                    continue;
                }
                let seen = crate::fov::field_of_view(&g.map, (x, y), range);
                for yy in (y - range).max(0)..=(y + range).min(g.map.height - 1) {
                    for xx in (x - range).max(0)..=(x + range).min(g.map.width - 1) {
                        if !g.map.is_walkable(xx, yy) || (xx, yy) == (x, y) {
                            continue;
                        }
                        let f = seen[g.map.index((xx, yy)).unwrap()];
                        // enemy at (xx,yy) looking at player at (x,y)
                        let l = g.map.line_of_sight((xx, yy), (x, y));
                        // player shooting: los from player
                        let l2 = g.map.line_of_sight((x, y), (xx, yy));
                        if l && !f {
                            los_not_fov += 1;
                            if example.is_none() {
                                example = Some((seed, (x, y), (xx, yy)));
                            }
                        }
                        if f && !l2 {
                            fov_not_los += 1;
                        }
                        if f && l {
                            both += 1;
                        }
                    }
                }
            }
        }
    }
    println!("enemy LOS but not in player FOV: {los_not_fov}; in FOV but player has no LOS (shot refused): {fov_not_los}; both: {both}; example {example:?}");
}

/// A tier 3 guardian creature that loots: can it lose its seal without the seal crumbling?
#[test]
#[ignore = "exploratory fuzz: run with --release -- --ignored --nocapture"]
fn explore_tier3_guardian_swaps_its_seal_away() {
    let mut hits = Vec::new();
    for species in [Species::Dragon] {
        for (pi, def) in body::ALL_PARTS.iter().enumerate() {
            if !matches!(def.category, Category::Extra | Category::Structural) {
                continue;
            }
            let mut g = Game::new(3);
            g.actors.truncate(1);
            g.floor_gear.clear();
            g.enemy_gear_chance = 0;
            toughen(&mut g);
            let room = g.stairs_room.unwrap();
            let tiles: Vec<(i32, i32)> =
                g.rooms[room].tiles().into_iter().filter(|t| g.map.tile(t.0, t.1) == Tile::Floor).collect();
            let pos = tiles[0];
            let id = g.spawn_kind(&Kind::plain(species, Role::Guardian), pos, Some(room));
            assert_eq!(g.seals(), 1);
            for k in 0..3 {
                let part = Part::grown(g.ids().next(), def);
                g.floor.push((tiles[1 + k], part));
            }
            for _ in 0..40 {
                g.player_act(Action::Wait);
                toughen(&mut g);
                if g.actor(id).is_none() {
                    break;
                }
                if g.floor.iter().any(|(_, p)| p.is_seal()) || g.seals() == 0 {
                    hits.push(format!(
                        "{} + {} (#{pi}): seals {} seal on floor {} log {:?}",
                        species.name(),
                        def.name,
                        g.seals(),
                        g.floor.iter().any(|(_, p)| p.is_seal()),
                        g.log.iter().rev().take(2).collect::<Vec<_>>()
                    ));
                    break;
                }
            }
        }
    }
    println!("{} cases", hits.len());
    for h in hits.iter().take(12) {
        println!("{h}");
    }
}

use crate::game::{GearSource, Shot, Source, Thing};

fn random_action(g: &Game, rng: &mut Rng) -> Action {
    let me = g.player().pos;
    let parts: Vec<PartId> = g.player().body.parts.iter().map(|p| p.id).collect();
    let part = parts[rng.index(parts.len())];
    match rng.range(0, 24) {
        0 => Action::Wait,
        1 => Action::PickUp,
        2 => Action::Descend,
        3 => Action::Graft {
            holder: part,
            slot: rng.range(0, 4) as usize,
            source: if rng.percent(50) { Source::Floor(0) } else { Source::Inventory(0) },
        },
        4 => Action::Replace { part, source: if rng.percent(50) { Source::Floor(0) } else { Source::Inventory(0) } },
        5 => Action::MulchPart { source: Source::Inventory(0) },
        6 => Action::Drop { thing: Thing::Part(Source::Inventory(0)) },
        7 => Action::GrowSlot { part, kind: Category::Limb },
        8 => Action::HealAll,
        9 => Action::Equip {
            source: if rng.percent(50) { GearSource::Floor(0) } else { GearSource::Inventory(0) },
            on: part,
        },
        10 => Action::GrowPart { holder: part, slot: rng.range(0, 4) as usize },
        11 => Action::UpgradePart { part },
        12 => {
            let vis = g.visible_enemies();
            match (g.shot_options().first(), vis.first()) {
                (Some(o), Some(t)) => Action::Shoot { shot: o.shot, target: *t },
                _ => Action::Wait,
            }
        }
        13 => {
            let d = DIRECTIONS[rng.range(0, 7) as usize];
            Action::Leap { dx: d.0, dy: d.1 }
        }
        _ => {
            let target = g
                .visible_enemies()
                .into_iter()
                .filter_map(|id| g.actor(id))
                .map(|a| a.pos)
                .min_by_key(|p| distance(me, *p));
            let d = match target.and_then(|t| g.path(me, t)).and_then(|p| p.first().copied()) {
                Some(next) if rng.percent(75) => (next.0 - me.0, next.1 - me.1),
                _ => DIRECTIONS[rng.range(0, 7) as usize],
            };
            Action::Move(d.0, d.1)
        }
    }
}

fn fuzz_seed(seed: u64, steps: usize, tough: bool) -> Result<(u32, u128), String> {
    let mut g = Game::new(seed);
    let mut rng = Rng::new(seed ^ 0xBEEF);
    let mut slow = 0u128;
    g.mulch = 500;
    for step in 0..steps {
        let what = format!("seed {seed} step {step} floor {}", g.depth);
        if g.state != RunState::Playing {
            break;
        }
        if tough {
            toughen(&mut g);
        }
        if step % 150 == 149 {
            // walk to the guardian room honestly? No: kill carriers, go to the stairs.
            let carriers: Vec<u32> =
                g.actors.iter().filter(|a| !a.is_player() && a.body.has_seal()).map(|a| a.id).collect();
            for id in carriers {
                g.test_kill(id, "you");
            }
            let stairs = g.stairs.unwrap();
            if g.actor_at(stairs).is_none() && g.seals() == 0 {
                g.actors[0].pos = stairs;
                g.update_fov();
                let depth = g.depth;
                if !g.player_act(Action::Descend) {
                    return Err(format!("{what}: descend refused: {:?}", g.log.last()));
                }
                if g.depth != depth + 1 {
                    return Err(format!("{what}: depth"));
                }
                g.mulch += 300;
                check_new_floor_lite(&g, &what)?;
            }
        } else {
            let a = random_action(&g, &mut rng);
            let t = std::time::Instant::now();
            g.player_act(a);
            slow = slow.max(t.elapsed().as_micros());
        }
        check(&g, &what)?;
    }
    Ok((g.depth, slow))
}

fn check_new_floor_lite(g: &Game, what: &str) -> Result<(), String> {
    let stairs = g.stairs.ok_or("no stairs")?;
    let d = mapgen::walk_distances(&g.map, g.player().pos);
    if d[g.map.index(stairs).unwrap()].is_none() {
        return Err(format!("{what}: stairs unreachable"));
    }
    Ok(())
}

#[test]
#[ignore = "exploratory fuzz: run with --release -- --ignored --nocapture"]
fn explore_fuzz_many_actions() {
    let mut bad = Vec::new();
    let mut slowest = 0;
    let mut deepest = 0;
    for seed in 0..120u64 {
        let r = std::panic::catch_unwind(|| fuzz_seed(seed, 1500, seed % 3 != 0));
        match r {
            Ok(Ok((d, s))) => {
                slowest = slowest.max(s);
                deepest = deepest.max(d);
            }
            Ok(Err(e)) => bad.push(e),
            Err(_) => bad.push(format!("seed {seed}: PANIC")),
        }
    }
    println!("deepest {deepest}, slowest player_act {slowest} us; {} problems", bad.len());
    for b in bad.iter().take(40) {
        println!("{b}");
    }
    assert!(bad.is_empty());
}

#[test]
#[ignore = "exploratory fuzz: run with --release -- --ignored --nocapture"]
fn explore_guardian_tiers() {
    let (mut t3, mut n, mut thief, mut zero) = (0, 0, 0, 0);
    for seed in 0..300u64 {
        let mut g = Game::new(seed);
        for depth in 1..=6 {
            if depth > 1 {
                g.enter_floor(depth);
            }
            n += 1;
            let guardian: Vec<_> = g.actors.iter().filter(|a| a.body.has_seal()).collect();
            if guardian.is_empty() {
                zero += 1;
            }
            if guardian.iter().any(|a| g.tier_of(a) >= 3) {
                t3 += 1;
            }
            if guardian.iter().any(|a| a.body.has_thieving_crop()) {
                thief += 1;
            }
        }
    }
    println!("floors {n}: tier-3 guardian {t3}, thieving guardian {thief}, no guardian {zero}");
}

// ======================= Proofs of findings =======================

/// FINDING: a tier 3 guardian creature (3% of floors) loots like any tier 3.
/// `graft_plan` swaps out its weakest extra, which is the seal, and
/// `Body::swap` hands the seal back as an ordinary loose part: it lies on
/// the floor intact (spec 6.3: "never drops intact and can't be grafted"),
/// the stairs open without the "last seal" line, and the player can graft
/// the seal and lock the stairs on themselves.
#[test]
fn finding_a_tier_3_guardian_that_grafts_never_leaves_its_seal_lying_intact() {
    let mut g = Game::new(3);
    g.actors.truncate(1);
    g.floor_gear.clear();
    g.enemy_gear_chance = 0;
    toughen(&mut g);
    let room = g.stairs_room.unwrap();
    let r = g.rooms[room];
    // The room's first floor tiles (the corner of its box can be rock).
    let tiles: Vec<(i32, i32)> = r.tiles().into_iter().filter(|t| g.map.tile(t.0, t.1) == Tile::Floor).collect();
    let id = g.spawn_kind(&Kind::plain(Species::Dragon, Role::Guardian), tiles[0], Some(room));
    assert_eq!(g.seals(), 1);
    let horns = body::ALL_PARTS.iter().copied().find(|d| d.name == "bull horns").unwrap();
    for k in 0..3 {
        let part = Part::grown(g.ids().next(), horns);
        g.floor.push((tiles[1 + k], part));
    }
    for _ in 0..40 {
        g.player_act(Action::Wait);
        toughen(&mut g);
    }
    assert!(g.actor(id).is_some(), "the guardian is alive and was never touched");
    assert!(!g.floor.iter().any(|(_, p)| p.is_seal()), "an intact seal lies on the floor");
    assert!(g.seals() == 1 || g.log.iter().any(|l| l.contains("stairs are open")), "the stairs opened without a word");
}

/// FINDING: `is_creature_name` knows the names on this floor and of
/// followers alive or on their way. A follower with a generated name
/// that poisons something and then dies is in none of those lists, so
/// the kill its poison finishes is scored to the player. (Checked with
/// bleeding now: poison can no longer kill.)
#[test]
fn finding_a_kill_by_a_dead_followers_poison_is_not_scored_to_the_player() {
    let mut g = Game::new(16);
    for a in g.actors.iter_mut().skip(1) {
        a.energy = -1_000_000_000;
    }
    // A name from the floor above: no type on this floor has it.
    let name = mutate::intern("nine-headed review toad");
    assert!(!g.kinds.iter().any(|k| k.name == name));
    // Bleeding stands in for the poison: since elemental damage, poison
    // never takes a part below 1 HP, so it can't finish a kill. Same rule
    // for who a status kill is scored to.
    let victim = g
        .actors
        .iter()
        .skip(1)
        .find(|a| !a.body.has_seal() && !crate::creatures::rules_b2::is_bleed_proof(&a.body))
        .unwrap()
        .id;
    let a = g.actors.iter_mut().find(|a| a.id == victim).unwrap();
    a.status.add(Status {
        kind: StatusKind::Bleed,
        power: 1000,
        turns: 50,
        source: name,
        part: None,
        fresh: false,
        uses: 0,
    });
    let a = g.actors.iter_mut().find(|a| a.id == victim).unwrap();
    a.energy = 0;
    a.status.add(Status {
        kind: StatusKind::Stun,
        power: 0,
        turns: 100_000,
        source: name,
        part: None,
        fresh: false,
        uses: 0,
    });
    for _ in 0..300 {
        if g.actor(victim).is_none() {
            break;
        }
        g.player_act(Action::Wait);
        toughen(&mut g);
    }
    assert!(g.actor(victim).is_none(), "the bleeding killed it");
    assert_eq!((g.kills, g.score), (0, 0.0), "a creature's poison did it, not the player");
}

/// FINDING: the target list is the shadowcast view (`visible_enemies`),
/// but `shot_chance` still asks `Map::line_of_sight` (Bresenham). About
/// 3.7% of the tiles in view within 8 have no Bresenham line: a creature
/// drawn on the map and offered as a target answers "Not in sight."
#[test]
fn slow_finding_everything_in_view_can_be_shot_at() {
    let mut refused = 0;
    let mut total = 0;
    for seed in 0..10u64 {
        let g = Game::new(seed);
        let range = g.player().body.vision();
        for y in 0..g.map.height {
            for x in 0..g.map.width {
                if !g.map.is_walkable(x, y) {
                    continue;
                }
                let seen = crate::fov::field_of_view(&g.map, (x, y), range);
                for (i, _) in seen.iter().enumerate().filter(|(_, s)| **s) {
                    let t = (i as i32 % g.map.width, i as i32 / g.map.width);
                    if !g.map.is_walkable(t.0, t.1) || t == (x, y) {
                        continue;
                    }
                    total += 1;
                    if !g.map.line_of_sight((x, y), t) {
                        refused += 1;
                    }
                }
            }
        }
    }
    assert_eq!(refused, 0, "{refused} of {total} (viewer, visible tile) pairs can't be shot at");
}

/// FINDING (the reverse): enemies see along Bresenham lines; some of
/// those tiles are outside the player's shadowcast view, so a creature
/// can shoot the player from a tile the player can neither see nor target.
#[test]
fn slow_finding_nothing_sees_the_player_from_a_tile_the_player_cannot_see() {
    let mut unseen = 0;
    for seed in 0..10u64 {
        let g = Game::new(seed);
        let range = g.player().body.vision();
        for y in 0..g.map.height {
            for x in 0..g.map.width {
                if !g.map.is_walkable(x, y) {
                    continue;
                }
                let seen = crate::fov::field_of_view(&g.map, (x, y), range);
                for yy in (y - range).max(0)..=(y + range).min(g.map.height - 1) {
                    for xx in (x - range).max(0)..=(x + range).min(g.map.width - 1) {
                        if !g.map.is_walkable(xx, yy) || (xx, yy) == (x, y) {
                            continue;
                        }
                        if g.map.line_of_sight((xx, yy), (x, y)) && !seen[g.map.index((xx, yy)).unwrap()] {
                            unseen += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        unseen, 0,
        "{unseen} (player tile, enemy tile) pairs where the enemy has a line and the player has no view"
    );
}

/// A generated type with an ash heart (a mutated phoenix, or a "phoenix
/// rat") rises as itself, mutations and all, not as its plain template.
#[test]
fn a_mutated_phoenix_rises_as_its_own_type() {
    let mut rng = Rng::new(1);
    let kind = (0..2000)
        .map(|_| mutate::generate(Species::Phoenix, Role::Loner, 40.0, &mut rng))
        // One head only (creature batch 2, dinos_b): with an extra head on
        // the root head, destroying the root keeps the other head's piece
        // and the heart falls off with the torso, so it never rises.
        .find(|k| {
            k.history.donor.is_none()
                && k.proto.ash_heart().is_some()
                && k.proto.parts.len() > Species::Phoenix.body(&mut IdGen::default()).parts.len() + 2
                && k.proto.parts.iter().filter(|p| p.category() == Category::Head).count() == 1
        })
        .expect("a mutated phoenix");
    let mut g = Game::new(3);
    g.actors.truncate(1);
    toughen(&mut g);
    let me = g.player().pos;
    // A floor tile beside the player (the next tile east can be a pillar).
    let next = DIRECTIONS
        .iter()
        .map(|d| (me.0 + d.0, me.1 + d.1))
        .find(|t| g.map.tile(t.0, t.1) == Tile::Floor)
        .expect("floor beside the player");
    let id = g.spawn_kind(&kind, next, None);
    let before = g.actor(id).unwrap().body.parts.len();
    for _ in 0..50 {
        let Some(a) = g.actor(id) else { break };
        if a.rules.d3.risen {
            break;
        }
        let head = a.body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
        g.test_cut(id, head, "you", Cut::Destroy);
    }
    let a = g.actor(id).expect("it rose from its ashes");
    assert_eq!(a.name(), kind.name);
    // It lost only the heart.
    assert_eq!(
        a.body.parts.len(),
        before - 1,
        "the {} rose as a plain phoenix ({} parts, was {before})",
        kind.name,
        a.body.parts.len()
    );
}

#[test]
#[ignore = "exploratory fuzz: run with --release -- --ignored --nocapture"]
fn explore_log_leaks_while_waiting_in_the_start_room() {
    let mut shapes: std::collections::BTreeMap<String, (usize, String)> = Default::default();
    for seed in 0..150u64 {
        let mut g = Game::new(seed);
        for depth in 1..=3 {
            if depth > 1 {
                g.enter_floor(depth);
            }
            let start = g.log.len();
            for _ in 0..250 {
                toughen(&mut g);
                let before = g.log.len();
                let seen_before: Vec<u32> = g.visible_enemies();
                g.player_act(Action::Wait);
                if seen_before.is_empty() && g.visible_enemies().is_empty() {
                    for l in &g.log[before..] {
                        let shape: String = l
                            .split_whitespace()
                            .filter(|w| w.chars().all(|c| c.is_ascii_lowercase() || c == '.' || c == '!' || c == ':'))
                            .take(6)
                            .collect::<Vec<_>>()
                            .join(" ");
                        let e = shapes.entry(shape).or_insert((0, format!("seed {seed} floor {depth}: {l}")));
                        e.0 += 1;
                    }
                }
            }
            let _ = start;
        }
    }
    for (k, (n, ex)) in &shapes {
        println!("{n:5}  [{k}]  e.g. {ex}");
    }
}

/// FINDING: lines about things the player cannot see. The thief's turn
/// (`thief_act`) runs before `enemy_act` sets `mute`, and enemy
/// regeneration in `run_ticks` logs after `mute` is cleared, so both
/// report creatures rooms away.
#[test]
fn slow_finding_nothing_is_logged_about_creatures_out_of_view() {
    // 30 pairs of floors, not the 60 of the corridor floors: a room-cluster
    // floor holds about half as many creatures again and costs about
    // twice the time a turn, so this is as many creature turns as before.
    let leaks: Vec<String> = par_seeds(0..30, |seed| {
        let mut leaks = Vec::new();
        let mut g = Game::new(seed);
        for depth in 1..=2 {
            if depth > 1 {
                g.enter_floor(depth);
            }
            for _ in 0..250 {
                toughen(&mut g);
                let before = g.log.len();
                let unseen = g.visible_enemies().is_empty();
                g.player_act(Action::Wait);
                if unseen && g.visible_enemies().is_empty() {
                    leaks.extend(
                        g.log[before..]
                            .iter()
                            .filter(|l| {
                                l.contains("snatches up") || l.contains(" heals 1 HP (") || l.contains(" drops the ")
                            })
                            .map(|l| format!("seed {seed} floor {depth}: {l}")),
                    );
                }
            }
        }
        leaks
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(leaks.is_empty(), "{} lines, e.g. {:?}", leaks.len(), &leaks[..leaks.len().min(4)]);
}

/// FINDING (follows from the seal lying intact): nothing stops the
/// player grafting a seal, and `Game::seals` counts the player's body.
#[test]
fn finding_the_player_cannot_graft_a_seal() {
    // A start body with a torso to hang the extra on (the start body is
    // random).
    let has_torso = |g: &Game| g.player().body.parts.iter().any(|p| p.category() == Category::Structural);
    let mut g = find_seed(3..103, |seed| Some(Game::new(seed)).filter(has_torso));
    g.actors.truncate(1);
    toughen(&mut g);
    g.mulch = 10_000;
    assert_eq!(g.seals(), 0);
    let me = g.player().pos;
    let seal = Part::grown(g.ids().next(), &body::SEAL);
    g.floor.push((me, seal));
    // The player has some extra on their torso, and swaps it for the seal.
    let tail = Part::grown(g.ids().next(), &body::RAT_TAIL);
    let torso = g.player().body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let tail = g.actors[0].body.add(tail, Some(torso));
    let i = g.items_at(me).iter().position(|x| x.is_seal()).unwrap();
    g.player_act(Action::Replace { part: tail, source: Source::Floor(i) });
    assert_eq!(g.seals(), 0, "the player wears a seal and has sealed the stairs: {:?}", g.log.last());
}
