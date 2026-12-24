//! Third independent review: room-cluster floors, stairs vision, rocks
//! per room and regrown-head slots (the diff 2cbba68..c6ccb6e).
#![allow(unused_imports, dead_code)]

use std::collections::{HashMap, HashSet};

use crate::body::{
    self, random_start, Body, Category, IdGen, Part, PartDef, PartId, SlotOrigin, Step, ALL_PARTS, BUYABLE_SLOTS,
};
use crate::creatures::serpents_d2::{HYDRA_HEAD, REGROWTH_STUMPS};
use crate::game::{Action, Cut, Game, RunState, Source, DIRECTIONS, PLAYER_ID};
use crate::map::{distance, Room, Tile};
use crate::mapgen::{self, Shape};
use crate::mutate::Role;
use crate::rng::Rng;

/// Sound: 2000 floors generate quickly (no runaway retry loop), no door
/// tile touches a third room, every door lane meets its room straight on,
/// and pillars are wall. Slow in a debug build, so ignored.
#[test]
#[ignore = "2000 floors: run with -- --ignored --nocapture"]
fn explore_mapgen() {
    let t = std::time::Instant::now();
    let mut slowest = 0u128;
    let (mut third, mut merge, mut diag, mut n) = (0, 0, 0, 0);
    let (mut minw, mut maxw, mut minh, mut maxh) = (999, 0, 999, 0);
    for seed in 0..2000u64 {
        let t1 = std::time::Instant::now();
        let lay = mapgen::generate(crate::theme::Theme::Halls, &mut Rng::new(seed));
        slowest = slowest.max(t1.elapsed().as_micros());
        n += 1;
        minw = minw.min(lay.map.width);
        maxw = maxw.max(lay.map.width);
        minh = minh.min(lay.map.height);
        maxh = maxh.max(lay.map.height);
        for (k, d) in lay.doors.iter().enumerate() {
            for t in &d.tiles {
                for (i, r) in lay.rooms.iter().enumerate() {
                    if i != d.a && i != d.b && r.distance_to(*t) <= 1 {
                        third += 1;
                        println!("seed {seed}: door {}-{} tile {t:?} touches room {i}", d.a, d.b);
                    }
                }
                for (k2, d2) in lay.doors.iter().enumerate() {
                    if k2 > k && d2.tiles.iter().any(|u| distance(*u, *t) <= 1) {
                        merge += 1;
                    }
                }
            }
            // Every lane of the door meets both rooms straight on, not
            // only corner to corner.
            let (a, b) = (&lay.rooms[d.a], &lay.rooms[d.b]);
            let orth = |r: &Room| {
                d.tiles
                    .iter()
                    .filter(|t| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|o| r.contains((t.0 + o.0, t.1 + o.1))))
                    .count()
            };
            if orth(a) < d.width || orth(b) < d.width {
                diag += 1;
                println!(
                    "seed {seed}: door {}-{} width {} meets its rooms on {} and {} tiles",
                    d.a,
                    d.b,
                    d.width,
                    orth(a),
                    orth(b)
                );
            }
        }
        // stairs/start
        assert_ne!(lay.start, lay.stairs);
        // every room/door tile walkable and pillars
        for (r, s) in lay.rooms.iter().zip(&lay.shapes) {
            for t in r.tiles() {
                assert!(lay.map.is_walkable(t.0, t.1));
            }
            let whole = mapgen::shaped_room(*s, r.x, r.y, r.w, r.h);
            for t in whole.tiles() {
                if !r.contains(t) {
                    assert!(!lay.map.is_walkable(t.0, t.1), "seed {seed} pillar walkable {t:?}");
                }
            }
        }
    }
    println!("{n} floors in {:?}, slowest {slowest} us; third {third} merge {merge} diag {diag}; w {minw}..{maxw} h {minh}..{maxh}", t.elapsed());
    assert_eq!((third, diag), (0, 0));
}

fn game_check(g: &Game, what: &str) -> Result<(), String> {
    let size = (g.map.width * g.map.height) as usize;
    if g.visible.len() != size || g.own_view.len() != size || g.explored.len() != size {
        return Err(format!(
            "{what}: view vectors {} {} {} vs map {size}",
            g.visible.len(),
            g.own_view.len(),
            g.explored.len()
        ));
    }
    for i in 0..size {
        if g.own_view[i] && !g.visible[i] {
            return Err(format!("{what}: own_view not in visible"));
        }
        if g.visible[i] && !g.explored[i] {
            return Err(format!("{what}: visible not explored"));
        }
    }
    let mut seen = HashSet::new();
    for a in &g.actors {
        if g.map.is_solid(a.pos) {
            return Err(format!("{what}: {} on a wall at {:?}", a.name(), a.pos));
        }
        // A swallowed actor rides inside its swallower, on its tile.
        if !a.swallowed() && !seen.insert(a.pos) {
            return Err(format!("{what}: two on {:?}", a.pos));
        }
        if a.mind.bound {
            if let Some(r) = a.mind.room {
                if !g.rooms[r].contains(a.pos) {
                    return Err(format!("{what}: bound {} outside its room at {:?}", a.name(), a.pos));
                }
            }
        }
        if let Some(r) = a.mind.room {
            if r >= g.rooms.len() {
                return Err(format!("{what}: room index {r}"));
            }
        }
    }
    for (p, _) in &g.floor_gear {
        if !g.map.is_walkable(p.0, p.1) {
            return Err(format!("{what}: gear in a wall"));
        }
    }
    if g.state == RunState::Playing {
        // Blindness shortens the player's sight (`actor_vision`).
        let own = crate::fov::field_of_view(&g.map, g.player().pos, g.actor_vision(g.player()));
        if own != g.own_view {
            return Err(format!("{what}: own_view is stale"));
        }
        let st = crate::fov::field_of_view(&g.map, g.stairs.unwrap(), crate::game::floors::STAIRS_VISION);
        for i in 0..size {
            if g.visible[i] != (own[i] || st[i]) {
                return Err(format!("{what}: visible is not own + stairs"));
            }
        }
    }
    Ok(())
}

fn soak(seed: u64, steps: usize) -> Result<(), String> {
    let mut g = Game::new(seed);
    let mut rng = Rng::new(seed ^ 0x5EED);
    g.mulch = 300;
    for _ in 0..40 {
        g.spawn_backfill();
    }
    for step in 0..steps {
        let what = format!("seed {seed} step {step} floor {}", g.depth);
        if g.state != RunState::Playing {
            break;
        }
        if seed % 2 == 1 {
            for p in g.actors[0].body.parts.iter_mut() {
                p.hp = 1_000_000;
            }
        }
        if step > 0 && step % 130 == 0 && g.depth < 3 {
            let d = g.depth + 1;
            g.enter_floor(d);
            for _ in 0..40 {
                g.spawn_backfill();
            }
        } else {
            let me = g.player().pos;
            let a = match rng.range(0, 9) {
                0 => Action::Wait,
                1 => Action::PickUp,
                2 => Action::Descend,
                _ => {
                    let target = g
                        .visible_enemies()
                        .into_iter()
                        .filter_map(|id| g.actor(id))
                        .map(|a| a.pos)
                        .min_by_key(|p| distance(me, *p));
                    let d = match target.and_then(|t| g.path(me, t)).and_then(|p| p.first().copied()) {
                        Some(next) if rng.percent(40) => (next.0 - me.0, next.1 - me.1),
                        _ => {
                            // head for the stairs half the time, to cross the floor
                            match g.stairs.and_then(|s| g.path(me, s)).and_then(|p| p.first().copied()) {
                                Some(next) if rng.percent(60) => (next.0 - me.0, next.1 - me.1),
                                _ => DIRECTIONS[rng.range(0, 7) as usize],
                            }
                        }
                    };
                    Action::Move(d.0, d.1)
                }
            };
            g.player_act(a);
        }
        game_check(&g, &what)?;
    }
    Ok(())
}

/// Sound: 40 seeds of 400 player actions across floors 1 to 3 with every
/// room backfilled keep the world's invariants (`game_check`).
#[test]
#[ignore = "about 30 s in a debug build: run with -- --ignored"]
fn explore_soak() {
    soak_seeds(0..40, 400);
}

/// A short soak that runs with the suite.
#[test]
fn slow_a_short_soak_across_three_floors_keeps_the_world_sound() {
    soak_seeds(0..4, 300);
}

fn soak_seeds(seeds: std::ops::Range<u64>, steps: usize) {
    let mut bad = Vec::new();
    for seed in seeds {
        match std::panic::catch_unwind(|| soak(seed, steps)) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => bad.push(e),
            Err(_) => bad.push(format!("seed {seed}: PANIC")),
        }
    }
    for b in &bad {
        println!("{b}");
    }
    assert!(bad.is_empty());
}

/// Invariants of a player body with regrown slots.
fn body_ok(b: &Body, what: &str) -> Result<(), String> {
    let mem = b.memory.as_ref().unwrap();
    let pos = b.positions();
    for (at, slots) in mem {
        for r in slots {
            if matches!(r.step, Step::Down(SlotOrigin::Regrown, _)) {
                return Err(format!("{what}: a regrown slot is remembered at {at:?}"));
            }
        }
    }
    for p in &b.parts {
        let n = p.slots.len();
        if p.slot_kinds.len() != n || p.slot_origins.len() != n {
            return Err(format!("{what}: slot vectors differ on {}", p.name()));
        }
        let mut steps: Vec<String> = (0..n).map(|i| format!("{:?}", p.slot_step(i))).collect();
        steps.sort();
        steps.dedup();
        if steps.len() != n {
            return Err(format!("{what}: {} has duplicate steps", p.name()));
        }
        for i in 0..n {
            let _ = b.slot_bought(p.id, i);
            match (p.slot_origins[i], p.slot_step(i)) {
                (o, Step::Down(s, _)) if o == s => {}
                (o, s) => return Err(format!("{what}: {} slot origin {o:?} step {s:?}", p.name())),
            }
            if p.slot_origins[i] == SlotOrigin::Regrown {
                let Some(c) = p.slots[i].and_then(|c| b.part(c)) else {
                    return Err(format!("{what}: {} has an empty regrown slot", p.name()));
                };
                if c.category() != Category::Head || p.slot_kinds[i] != Category::Head {
                    return Err(format!("{what}: regrown slot holds {}", c.name()));
                }
                if b.slot_bought(p.id, i) {
                    return Err(format!("{what}: regrown slot bought"));
                }
            }
            if let Some(c) = p.slots[i] {
                if b.part(c).is_none() {
                    return Err(format!("{what}: dangling slot on {}", p.name()));
                }
            }
        }
        if !pos.contains_key(&p.id) {
            return Err(format!("{what}: {} has no position", p.name()));
        }
    }
    for at in mem.keys() {
        if let Some(k) = at.iter().rposition(|s| matches!(s, Step::Down(SlotOrigin::Regrown, _))) {
            if !pos.values().any(|q| q[..] == at[..=k]) {
                return Err(format!("{what}: stale memory at {at:?}"));
            }
        }
    }
    Ok(())
}

fn body_fuzz(seed: u64) -> Result<(), String> {
    let mut ids = IdGen::default();
    let mut rng = Rng::new(seed);
    let mut b = if seed.is_multiple_of(2) { body::human(&mut ids) } else { random_start(&mut ids, &mut rng) };
    b.remember_slots();
    let mut log = Vec::new();
    for step in 0..250 {
        let parts: Vec<PartId> = b.parts.iter().map(|p| p.id).collect();
        let id = parts[rng.index(parts.len())];
        let p = b.part(id).unwrap().clone();
        let n_parts = b.parts.len();
        let op = rng.range(0, 9);
        let mut gone: Vec<Part> = Vec::new();
        let mut came = 0;
        match op {
            0 => {
                let k = BUYABLE_SLOTS[rng.range(0, 3) as usize];
                let _ = b.grow_slot(id, k);
                log.push(format!("grow {} {:?}", p.name(), k));
            }
            1 => {
                let opts = p.def.upgrade_options();
                if !opts.is_empty() {
                    let to = opts[rng.index(opts.len())];
                    log.push(format!("upgrade {} -> {}", p.name(), to.name));
                    if let Ok(l) = b.upgrade(id, to) {
                        gone = l;
                    }
                }
            }
            2 => {
                let cands: Vec<&&PartDef> = ALL_PARTS.iter().filter(|d| d.category == p.category()).collect();
                let d = cands[rng.index(cands.len())];
                log.push(format!("swap {} -> {}", p.name(), d.name));
                let new = ids.next();
                if let Ok(l) = b.swap(id, Part::grown(new, d)) {
                    came = 1;
                    let back = l.iter().filter(|q| q.id == new).count();
                    let on = b.part(new).is_some() as usize;
                    if back + on != 1 {
                        return Err(format!(
                            "seed {seed} step {step}: swapped-in part on body {on} times, returned {back} times"
                        ));
                    }
                    gone = l;
                }
            }
            3 => {
                if let Some(i) = (0..p.slots.len()).find(|&i| p.slots[i].is_none()) {
                    let k = p.slot_kinds[i];
                    let cands: Vec<&&PartDef> = ALL_PARTS.iter().filter(|d| d.category == k).collect();
                    let d = cands[rng.index(cands.len())];
                    log.push(format!("attach {} on {}", d.name, p.name()));
                    if b.attach(id, i, Part::grown(ids.next(), d)).is_ok() {
                        came = 1;
                    }
                }
            }
            4 | 5 => {
                let mut t = b.clone();
                let l = if op == 4 { t.sever(id) } else { t.destroy(id) };
                if t.is_alive() {
                    log.push(format!("{} {}", if op == 4 { "sever" } else { "destroy" }, p.name()));
                    gone = l;
                    if op == 5 {
                        came = 1;
                    } // the destroyed part itself is not returned
                    b = t;
                    if op == 5 {
                        came = 0;
                        gone.push(Part::grown(p.id, p.def));
                    }
                }
            }
            6 | 7 => {
                if let Some(t) = b.parts.iter().find(|q| q.category() == Category::Structural).map(|q| q.id) {
                    log.push("regrow".to_string());
                    b.add_regrown(Part::grown(ids.next(), &HYDRA_HEAD), t);
                    came = 1;
                }
            }
            _ => {
                b.record_event(id);
            }
        }
        let what = format!("seed {seed} step {step} op {op}");
        let tail =
            |e: String| format!("{e}\n{}", log.iter().rev().take(8).rev().cloned().collect::<Vec<_>>().join("\n"));
        if n_parts + came != b.parts.len() + gone.len() {
            return Err(tail(format!("{what}: parts {n_parts} + {came} != {} + {}", b.parts.len(), gone.len())));
        }
        for q in &gone {
            if q.slot_origins.iter().any(|o| *o != SlotOrigin::Own) {
                return Err(tail(format!("{what}: loose {} carries a non-own slot", q.name())));
            }
        }
        body_ok(&b, &what).map_err(tail)?;
    }
    Ok(())
}

/// Random grafts, swaps, evolutions, bought slots, cuts and regrown heads
/// on a player body: no regrown slot is ever empty, bought or remembered,
/// nothing stays remembered under a regrown slot that is gone, slot
/// vectors stay in step, and no part is lost or doubled. (Failed on 1 seed
/// in 3 before the fix in `drop_regrown_slots`.)
#[test]
fn slow_fuzz_regrown_slots_leave_nothing_behind() {
    let mut errs = Vec::new();
    for seed in 0..200 {
        match std::panic::catch_unwind(|| body_fuzz(seed)) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => errs.push(e),
            Err(_) => errs.push(format!("seed {seed}: PANIC")),
        }
    }
    for e in errs.iter().take(8) {
        println!("{e}\n---");
    }
    assert!(errs.is_empty(), "{} failing seeds", errs.len());
}

/// BUG (fixed): `Body::drop_regrown_slots` only went through the layout
/// memory when it had just removed a regrown slot from a part still on
/// the body. When the part the regrown slot is ON left instead (the torso
/// swapped, cut off or destroyed, taking its regrown slots with it), what
/// was remembered under the regrown head (a slot bought on it) stayed in
/// the memory at `[Core, Down(Regrown, 0)]`. The next head regrown on the
/// new torso gets a regrown slot with the same step, so it was handed the
/// old head's bought slot for free, still counted as bought. Chig: the
/// regrown slot "is not remembered by the layout memory".
#[test]
fn finding_a_regrown_heads_memory_outlives_its_torso_and_lands_on_the_next_regrown_head() {
    let mut ids = IdGen::default();
    let mut b = body::human(&mut ids);
    b.remember_slots();
    let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let first = b.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    // A regrown head in a slot the torso grew for it, with a bought slot.
    let regrown = b.add_regrown(Part::grown(ids.next(), &HYDRA_HEAD), torso);
    let t = b.part(torso).unwrap();
    let slot = t.slots.iter().position(|s| *s == Some(regrown)).unwrap();
    assert_eq!(t.slot_origins[slot], SlotOrigin::Regrown);
    let own = b.part(regrown).unwrap().slots.len();
    b.grow_slot(regrown, Category::Limb).unwrap();
    assert_eq!(b.part(regrown).unwrap().bought_slots, 1);
    // The torso is swapped for another: one head stays on the new torso's
    // head slot, the other falls off, and the regrown slot is gone with
    // the old torso.
    let new_torso = ids.next();
    let loose = b.swap(torso, Part::grown(new_torso, &body::HUMAN_TORSO)).unwrap();
    assert!(b.part(new_torso).is_some());
    assert!(b.part(new_torso).unwrap().slot_origins.iter().all(|o| *o != SlotOrigin::Regrown));
    // The regrown head is the one that fell off.
    assert!(b.part(first).is_some() && loose.iter().any(|p| p.id == regrown));
    // A head regrows on the new torso, in a new regrown slot.
    let again = b.add_regrown(Part::grown(ids.next(), &HYDRA_HEAD), new_torso);
    b.grow_slot(new_torso, Category::Limb).unwrap(); // any action that syncs the memory
    let p = b.part(again).unwrap();
    assert_eq!(p.slots.len(), own, "the new regrown head was handed the old one's bought slot: {:?}", p.slot_kinds);
    assert_eq!(p.bought_slots, 0);
    body_ok(&b, "after the torso swap").unwrap();
}

use crate::game::{Species, Temperament};
use crate::mutate::Kind;

/// A bound aggressive creature at `from` in `room` chases the player
/// standing at `to` in the same room: how many of its turns until it is
/// next to the player (None: never within `limit`).
fn bound_chase(g: &mut Game, room: usize, from: (i32, i32), to: (i32, i32), limit: usize) -> Option<usize> {
    g.actors.truncate(1);
    g.actors[0].pos = to;
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = 1_000_000;
    }
    g.update_fov();
    let id = g.spawn_kind(&Kind::plain(Species::Wolf, Role::Backfill), from, Some(room));
    let idx = g.actors.iter().position(|a| a.id == id).unwrap();
    g.actors[idx].mind.fixed = Some(Temperament::Aggressive);
    for p in g.actors[idx].body.parts.iter_mut() {
        p.hp = 1_000_000;
    }
    assert!(g.actors[idx].mind.bound);
    if distance(from, to) > g.actors[idx].body.vision() {
        g.actors.truncate(1);
        return Some(0);
    }
    for n in 0..limit {
        if distance(g.actors[idx].pos, to) <= 1 {
            return Some(n);
        }
        g.enemy_act(idx);
        assert!(g.rooms[room].contains(g.actors[idx].pos), "bound creature left its room");
    }
    None
}

/// Sound: a bound creature gets to a player it sees anywhere in its own
/// round, three-cornered or pillared room (it can dither a few turns
/// beside a pillar before going round).
#[test]
#[ignore = "exploration: run with -- --ignored --nocapture"]
fn explore_bound_chase() {
    let (mut stuck, mut n, mut slow) = (0, 0, 0);
    for seed in 0..40u64 {
        let mut g = Game::new(seed);
        g.enemy_gear_chance = 0;
        let mut rng = Rng::new(seed);
        for room in 0..g.rooms.len() {
            let r = g.rooms[room];
            let tiles: Vec<(i32, i32)> =
                r.tiles().into_iter().filter(|t| g.map.tile(t.0, t.1) == Tile::Floor).collect();
            let shaped = r.area() != r.w * r.h;
            if !shaped {
                continue;
            }
            for _ in 0..25 {
                let a = tiles[rng.index(tiles.len())];
                let b = tiles[rng.index(tiles.len())];
                if distance(a, b) < 2 || !g.map.line_of_sight(a, b) {
                    continue;
                }
                n += 1;
                let walk = g.path(a, b).map_or(99, |p| p.len());
                match bound_chase(&mut g, room, a, b, 400) {
                    None => {
                        stuck += 1;
                        if stuck < 15 {
                            println!("seed {seed} room {room} {r:?}: stuck going {a:?} -> {b:?} (walk {walk})");
                        }
                    }
                    Some(t) if t > walk + 3 => slow += 1,
                    _ => {}
                }
            }
        }
    }
    println!("{n} chases, {stuck} stuck, {slow} slow");
    assert_eq!(stuck, 0);
}

/// Numbers for the report: room counts, shape shares, side lengths.
#[test]
#[ignore = "exploration: run with -- --ignored --nocapture"]
fn explore_stats() {
    let mut count = [0usize; 21];
    let (mut rect, mut circ, mut tri) = (0, 0, 0);
    let mut side = [0usize; 21];
    let mut pill = [0usize; 6];
    let (mut on_start_rock, mut floors) = (0, 0);
    for seed in 0..1000u64 {
        let lay = mapgen::generate(crate::theme::Theme::Halls, &mut Rng::new(seed));
        count[lay.rooms.len()] += 1;
        for (r, s) in lay.rooms.iter().zip(&lay.shapes) {
            match s {
                Shape::Rect => rect += 1,
                Shape::Circle => circ += 1,
                Shape::Triangle(_) => tri += 1,
                Shape::Rough(_) | Shape::Bend { .. } => panic!("only in Caves"),
            }
            side[r.w as usize] += 1;
            side[r.h as usize] += 1;
            let whole = mapgen::shaped_room(*s, r.x, r.y, r.w, r.h);
            if whole.area() >= mapgen::PILLAR_ROOM_AREA {
                let missing = whole.area() - r.area();
                pill[(missing.min(5)) as usize] += 1;
            }
        }
    }
    for seed in 0..60u64 {
        let g = Game::new(seed);
        floors += 1;
        if g.floor_gear.iter().any(|(p, _)| *p == g.player().pos) {
            on_start_rock += 1;
        }
    }
    println!("rooms {count:?}");
    println!("rect {rect} circle {circ} tri {tri}: shaped {:.3}", (circ + tri) as f32 / (rect + circ + tri) as f32);
    println!("sides {side:?}");
    println!("pillar tiles missing in large rooms (0..5+) {pill:?}; gear/rock under the player at start {on_start_rock}/{floors}");
}

/// BUG (fixed): rocks go "on free floor tiles" (Chig), but the tile the
/// player arrives on counted as free: `populate` only left out the stairs
/// and the room's gear, so now and then the player started
/// standing on one of the start room's two rocks (1 seed in 100 of the
/// first 400).
#[test]
fn slow_finding_a_rock_can_lie_under_the_arriving_player() {
    let mut under = Vec::new();
    for seed in 0..400u64 {
        let g = Game::new(seed);
        let me = g.player().pos;
        assert_eq!(me, g.arrival);
        if g.floor_gear.iter().any(|(p, gear)| *p == me && std::ptr::eq(gear.def, &crate::items::ROCK)) {
            under.push(seed);
        }
        // Still two rocks in the start room.
        let room = g.rooms[g.arrival_room.unwrap()];
        let rocks = g
            .floor_gear
            .iter()
            .filter(|(p, gear)| room.contains(*p) && std::ptr::eq(gear.def, &crate::items::ROCK))
            .count();
        assert_eq!(rocks, crate::game::floors::ROCKS_PER_ROOM, "seed {seed}");
    }
    assert!(under.is_empty(), "the player starts on a rock on seeds {under:?}");
}
