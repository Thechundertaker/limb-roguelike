//! The bug hunt: plays every floor theme and special room and looks at the
//! whole game after every turn (`problems`). Not part of the game: every
//! test here is ignored. It sits inside `run_sim` to use its bot.
//!
//! - `hunt_floors`: makes floors and checks that everything on them can be
//!   got to. `HUNT_N` seeds a theme and depth.
//! - `hunt_bots`: the whole-run bot on every theme. `HUNT_N` games each.
//! - `hunt_monkeys`: a player that hardly ever dies does random things with random
//!   parts, items and potions. `HUNT_N` games a theme, `HUNT_STEPS` long.
//!
//! - `hunt_old_saves`: loads the saves in the folder `HUNT_OLD`, which an older
//!   build wrote with `HUNT_SAVES`, and plays each on for three floors.
//!
//! `HUNT_THEMES=Hive,Aerie` picks themes, `HUNT_SEED=n` starts at another
//! seed, and `HUNT_SAVES=<folder>` keeps each monkey's last save, to open in
//! the real window. To catch arithmetic that wraps around, build with
//! `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true` and a target folder of its own:
//!
//! `cargo test --release hunt_ -- --ignored --nocapture`

use super::*;
use crate::body::{Part, Share};
use crate::creatures::alien_parts::ALIEN_PARTS;
use crate::game::alien_fights::Stop;
use crate::game::{
    boss_floor::{Phase, BOSS_FLOOR_EVERY},
    feeding::MAX_FED,
    special_rooms::{SpecialKind, SpecialRoom},
    Operation, Thing,
};
use crate::map::Moves;
use crate::mapgen::{walk_distances, walk_distances_by};
use crate::theme::{Theme, TrialFloor};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// The themes to hunt on.
fn themes() -> Vec<Theme> {
    match std::env::var("HUNT_THEMES") {
        Ok(names) => names.split(',').map(|n| Theme::parse(n).unwrap_or_else(|| panic!("no theme {n}"))).collect(),
        Err(_) => Theme::ALL.into_iter().chain(Theme::NEVER_ROLLED).collect(),
    }
}

/// What is wrong with a body.
fn body_problem(b: &Body) -> Option<String> {
    let ids: HashSet<PartId> = b.parts.iter().map(|p| p.id).collect();
    if ids.len() != b.parts.len() {
        return Some("two parts with one id".into());
    }
    let mut held: HashMap<PartId, usize> = HashMap::new();
    for p in &b.parts {
        if p.slots.len() != p.slot_kinds.len() || p.slots.len() != p.slot_origins.len() {
            return Some(format!("{}: slot lists differ", p.name()));
        }
        for (i, c) in p.slots.iter().enumerate() {
            let Some(c) = c else { continue };
            let Some(child) = b.part(*c) else {
                return Some(format!("{}: slot {i} holds a part that is gone", p.name()));
            };
            if child.category() != p.slot_kinds[i] {
                return Some(format!("{} sits in a {:?} slot", child.name(), p.slot_kinds[i]));
            }
            *held.entry(*c).or_default() += 1;
        }
        if !p.acceptance.is_finite() || p.acceptance > 1.0001 {
            return Some(format!("{}: acceptance {}", p.name(), p.acceptance));
        }
        if let Some(share) = p.def.alien {
            // A limb can also be out with the ordinary one it hangs from.
            let trunk = matches!(p.category(), Category::Head | Category::Structural);
            let fits = if p.hp > 0 { !(trunk && p.disabled) } else { p.hp == 0 && p.disabled };
            if share != Share::of_tier(b.intelligence_tier()) || !fits {
                return Some(format!("{}: {share:?} at {} HP, disabled: {}", p.def.name, p.hp, p.disabled));
            }
        }
        if p.max_hp() < 1 {
            return Some(format!("{}: max HP {}", p.name(), p.max_hp()));
        }
    }
    if let Some(p) = b.parts.iter().find(|p| held.get(&p.id).is_some_and(|n| *n > 1)) {
        return Some(format!("{} sits in two slots", p.name()));
    }
    // Only the root hangs from nothing. It need not be the first part.
    if !b.parts.is_empty() && b.parts.len() - held.len() != 1 {
        return Some(format!("{} parts hang from nothing", b.parts.len() - held.len()));
    }
    for x in &b.grips {
        if x.hands.iter().any(|h| b.part(*h).is_none()) {
            return Some(format!("{} is held by a hand that is gone", x.gear.label()));
        }
    }
    None
}

/// What is wrong with a boss floor's gate, boss and stairs.
fn gate_problem(g: &Game) -> Option<String> {
    let boss = g.boss.as_ref()?;
    let there = g.actor(boss.id).is_some() || g.rules.rl3.risers.iter().any(|r| r.actor.id == boss.id);
    let arena = &g.rooms[crate::mapgen::colosseum::ARENA];
    let inside = arena.contains(g.player().pos);
    if let Some(at) = g.actor(boss.id).map(|a| a.pos).filter(|at| !arena.contains(*at)) {
        return Some(format!("the boss is out of its arena at {at:?} while {:?}", boss.phase));
    }
    let tile = match boss.phase {
        Phase::Waiting => Tile::Gate,
        Phase::Fighting => Tile::Door,
        Phase::Over => Tile::Floor,
    };
    if boss.gate.is_empty() || boss.gate.iter().any(|t| g.map.tile(t.0, t.1) != tile) {
        return Some(format!("a gate that is not a {} while {:?}", tile.name(), boss.phase));
    }
    if g.state != RunState::Playing || g.player().swallowed() {
        return None;
    }
    match boss.phase {
        Phase::Waiting if inside => Some("the player is in the arena and the gate is open".into()),
        Phase::Fighting if !inside => Some("the player got out of the arena".into()),
        Phase::Waiting | Phase::Fighting if !there => Some("the boss is gone and the stairs are shut".into()),
        Phase::Over if there => Some("the boss lives and the stairs are open".into()),
        _ => None,
    }
}

/// What is wrong with a fight with the aliens and the stairs there.
fn alien_problem(g: &Game) -> Option<String> {
    if let Some(waits) = g.actors.iter().find(|a| a.at_ease()) {
        if waits.body.parts.iter().any(|p| p.hp < p.max_hp()) || !waits.status.list.is_empty() {
            return Some("something got at the Sergeant while he waits".into());
        }
    }
    let there = g.actors.iter().any(|a| a.rules.alien.is_alien() && !a.at_ease());
    let Some(fight) = &g.alien_fights.now else {
        return there.then(|| "an alien on a numbered floor".into());
    };
    if g.state != RunState::Playing {
        return None;
    }
    match (fight.over, g.stairs) {
        (true, None) if g.open_ending().is_some() => None,
        // He wants to be spoken to first.
        (true, None) if fight.stop == Stop::FinalOffer && !g.alien_fights.last.refused => None,
        (true, None) => Some("the aliens are dead and there are no stairs".into()),
        (false, Some(_)) => Some("stairs before the aliens are dead".into()),
        (over, _) if over == there => Some(format!("a fight that is over: {over}, with aliens alive: {there}")),
        _ => None,
    }
}

/// What is wrong with how a floor is fed and with the picks from its boss.
fn feeding_problem(g: &Game) -> Option<String> {
    if g.fed > MAX_FED || g.fed > 0 && g.depth < BOSS_FLOOR_EVERY {
        return Some(format!("floor {} is fed to level {}", g.depth, g.fed));
    }
    let boss = g.boss.as_ref()?;
    let picks = boss.picks.as_ref().map_or(0, |p| p.left + p.taken.len() as u32);
    let best = boss.picks.as_ref().map(|p| &p.best.body.parts);
    let alien = best.map_or(0, |parts| parts.iter().filter(|p| p.is_alien()).count() as u32);
    ((picks, alien) != (g.fed, g.fed))
        .then(|| format!("{picks} picks, {alien} of them alien, on a floor fed to level {}", g.fed))
}

/// One of the ways down, and a boss floor fed to any level.
fn way_down(g: &mut Game, rng: &mut Rng) -> Action {
    let Some(two) = g.ways_below() else { return Action::Descend };
    if g.summons_works_here() && rng.percent(20) {
        return Action::DescendTo(Way::Stop(Stop::FinalOffer));
    }
    if let Some(under) = g.compass_way().filter(|_| rng.percent(50)) {
        return Action::DescendTo(under);
    }
    match (two[rng.index(2)], rng.index(MAX_FED as usize + 1) as u32) {
        (Way::Boss(boss), level) if level > 0 => {
            g.mulch = g.mulch.max(feed_price(g.depth + 1, level));
            Action::DescendFed { boss, level }
        }
        (way, _) => Action::DescendTo(way),
    }
}

/// What is wrong with a game that is under way.
fn problems(g: &Game) -> Vec<String> {
    let mut bad = Vec::new();
    let size = (g.map.width * g.map.height) as usize;
    if [g.visible.len(), g.own_view.len(), g.explored.len()] != [size; 3] {
        bad.push("a view list has the wrong length".to_string());
    }
    let mut ids = HashSet::new();
    let mut tiles = HashSet::new();
    for (i, a) in g.actors.iter().enumerate() {
        let who = a.name();
        if (i == 0) != a.is_player() {
            bad.push(format!("{who} at place {i}"));
        }
        if !ids.insert(a.id) {
            bad.push(format!("two creatures with id {}", a.id));
        }
        if !a.swallowed() && !tiles.insert(a.pos) {
            bad.push(format!("{who} shares its tile {:?}", a.pos));
        }
        if g.map.is_solid(a.pos) {
            bad.push(format!("{who} is inside a {}", g.map.tile(a.pos.0, a.pos.1).name()));
        }
        if let Some(why) = body_problem(&a.body) {
            bad.push(format!("{who}: {why}"));
        }
        if !a.is_player() && !a.body.is_alive() {
            bad.push(format!("{who} is dead and still there"));
        }
        if a.mind.room.is_some_and(|r| r >= g.rooms.len()) {
            bad.push(format!("{who}: no such room"));
        }
        if a.mind.bound && !a.swallowed() && a.mind.room.is_some_and(|r| !g.rooms[r].contains(a.pos)) {
            bad.push(format!("{who} keeps to its room and is outside it"));
        }
        if a.role == Some(Role::Guardian) && !g.map.is_mainland(a.pos) && !a.swallowed() {
            bad.push(format!("{who}, a guardian, is on a {} nobody can walk to", g.map.tile(a.pos.0, a.pos.1).name()));
        }
        let mind = a.body.parts.iter().any(|p| p.never_drops() && !p.is_seal());
        if mind && !g.is_floor_boss(a.id) {
            bad.push(format!("{who} has a boss's mind and is no boss"));
        }
        if a.body.has_seal() && a.role != Some(Role::Guardian) && !a.is_player() {
            bad.push(format!("{who} has a seal and is no guardian"));
        }
    }
    if g.state == RunState::Playing && !g.player().body.is_alive() {
        bad.push("the player is dead and plays on".to_string());
    }
    let mut parts = HashSet::new();
    let all = g
        .actors
        .iter()
        .flat_map(|a| &a.body.parts)
        .chain(g.floor.iter().map(|f| &f.1))
        .chain(&g.inventory)
        .chain(g.followers.iter().flat_map(|f| &f.actor.body.parts));
    for p in all {
        if !parts.insert(p.id) {
            bad.push(format!("two parts with id {:?}: {}", p.id, p.name()));
        }
    }
    let mut lies = |what: &str, at: (i32, i32)| {
        if !g.map.is_walkable(at.0, at.1) {
            bad.push(format!("{what} lies on a {}", g.map.tile(at.0, at.1).name()));
        }
    };
    g.floor.iter().for_each(|x| lies("a part", x.0));
    g.floor_gear.iter().for_each(|x| lies("gear", x.0));
    g.floor_consumables.iter().for_each(|x| lies("a consumable", x.0));
    g.mulch_piles.iter().for_each(|x| lies("mulch", x.0));
    if g.floor.iter().map(|f| &f.1).chain(&g.inventory).any(|p| p.never_drops()) {
        bad.push("a seal or a boss's mind lies loose".to_string());
    }
    if g.carried() > g.capacity() && g.player().body.can_carry() && g.state == RunState::Playing {
        bad.push(format!("the pack holds {} of {}", g.carried(), g.capacity()));
    }
    bad.extend(gate_problem(g));
    bad.extend(alien_problem(g));
    bad.extend(feeding_problem(g));
    if g.state == RunState::Playing {
        let own = crate::fov::field_of_view(&g.map, g.player().pos, g.actor_vision(g.player()));
        if own != g.own_view {
            bad.push("the player's view is stale".to_string());
        }
    }
    bad
}

fn watch(g: &Game) {
    let bad = problems(g);
    assert!(
        bad.is_empty(),
        "{} | log: {}",
        bad.join("; "),
        g.log.iter().rev().take(6).rev().cloned().collect::<Vec<_>>().join(" / ")
    );
}

/// The same game after a trip through the save file, and that nothing it
/// needs was lost: both play the same few turns the same way.
fn check_save(g: &Game) -> Result<(), String> {
    let bytes = crate::save::encode(g)?;
    let (mut a, mut b) = (crate::save::decode(&bytes)?, crate::save::decode(&bytes)?);
    if crate::save::encode(&a)?.len() != bytes.len() {
        return Err("a save changes when it is loaded and saved again".into());
    }
    for i in 0..6 {
        let d = DIRS[i % 8];
        for x in [&mut a, &mut b] {
            x.player_act(if i % 2 == 0 { Action::Wait } else { Action::Move(d.0, d.1) });
        }
    }
    if a.rng_state() != b.rng_state() || a.log != b.log {
        return Err("one save played twice goes two ways".into());
    }
    Ok(())
}

/// What is wrong with a floor nobody has moved on yet.
fn floor_problems(g: &Game) -> Vec<String> {
    let mut bad = problems(g);
    let start = g.player().pos;
    let walk = walk_distances(&g.map, start);
    let wary = walk_distances_by(&g.map, Moves::ON_FOOT.wary(), start);
    let at = |d: &[Option<i32>], p| g.map.index(p).and_then(|i| d[i]);
    let fight = g.alien_fights.now.is_some();
    // Where aliens wait there are none yet.
    let Some(stairs) = g.stairs.or(fight.then(|| g.rooms[0].center())) else {
        bad.push("no stairs".into());
        return bad;
    };
    if at(&walk, stairs).is_none() {
        bad.push("the stairs can't be reached".into());
    }
    if at(&wary, stairs).is_none() {
        bad.push("the stairs can only be reached over embers".into());
    }
    if !fight && g.map.tile(stairs.0, stairs.1) != Tile::Stairs {
        bad.push("no stairs where they should be".into());
    }
    if g.stairs_open() {
        bad.push("nothing keeps the stairs shut".into());
    }
    for (i, r) in g.rooms.iter().enumerate() {
        let tiles = r.tiles();
        if !tiles.iter().any(|t| at(&wary, *t).is_some()) {
            bad.push(format!("room {i} can't be reached"));
        }
        for t in tiles {
            if g.map.is_walkable(t.0, t.1) && at(&walk, t).is_none() && !g.map.islets.contains(&t) {
                bad.push(format!("floor at {t:?} can't be reached"));
            }
        }
        let someone = g.actors.iter().skip(1).any(|a| a.mind.room == Some(i));
        let quiet =
            g.special.iter().any(|s| s.room == i && matches!(s.kind, SpecialKind::Shrine | SpecialKind::GraftRoom));
        // Some of its creatures come later.
        let quiet = quiet
            || matches!(
                g.under_the_trial(),
                Some(TrialFloor::Receiving | TrialFloor::ColdStores | TrialFloor::OddsRoom)
            );
        if !someone && !quiet && g.boss.is_none() && Some(i) != g.arrival_room {
            bad.push(format!("nobody lives in room {i}"));
        }
    }
    for a in g.actors.iter().skip(1) {
        if !fight && g.room_at(a.pos) == g.arrival_room {
            bad.push(format!("{} starts in the arrival room", a.name()));
        }
        if !g.map.holds(a.pos, a.body.moves()) {
            bad.push(format!("{} can't be where it starts", a.name()));
        }
        if a.pos == stairs {
            bad.push(format!("{} starts on the stairs", a.name()));
        }
    }
    for s in &g.special {
        let gone = |p: (i32, i32)| at(&wary, p).is_none();
        match s.kind {
            SpecialKind::Vault => {
                if s.prizes.len() != 3 {
                    bad.push(format!("a vault with {} prizes", s.prizes.len()));
                }
                if s.prizes.iter().any(|p| gone(p.0)) {
                    bad.push("a prize can't be reached".into());
                }
                if !g.actors.iter().any(|a| a.role == Some(Role::Guard) && a.mind.room == Some(s.room)) {
                    bad.push("a vault without a guard".into());
                }
            }
            SpecialKind::Nest => {
                let organs =
                    g.floor_consumables.iter().filter(|c| !c.1.is_potion() && g.rooms[s.room].contains(c.0)).count();
                if organs < 2 {
                    bad.push(format!("a nest with {organs} organs"));
                }
            }
            SpecialKind::Shrine => {
                let altar = g.rooms[s.room].tiles().into_iter().find(|t| g.map.tile(t.0, t.1) == Tile::Altar);
                if s.gift.is_none() || altar.is_none_or(gone) {
                    bad.push("a shrine without a gift or an altar".into());
                }
            }
            SpecialKind::GraftRoom => {
                let table = g.rooms[s.room].tiles().into_iter().find(|t| g.table_at(*t) == Some(true));
                if table.is_none_or(gone) {
                    bad.push("a graft room without a working table".into());
                }
            }
        }
    }
    let loot = g
        .floor_gear
        .iter()
        .map(|x| x.0)
        .chain(g.floor_consumables.iter().map(|x| x.0))
        .chain(g.mulch_piles.iter().map(|x| x.0));
    for p in loot {
        if at(&walk, p).is_none() && !g.map.islets.contains(&p) {
            bad.push(format!("loot at {p:?} can't be reached"));
        }
        if p == stairs {
            bad.push("loot on the stairs".into());
        }
    }
    bad
}

/// Problems by kind (digits left out), with how often and one example.
#[derive(Default)]
struct Tally(BTreeMap<String, (usize, String)>);

impl Tally {
    fn add(&mut self, what: &str, example: &str) {
        let key: String = what
            .split(" | log")
            .next()
            .unwrap_or("")
            .split(": \"")
            .next()
            .unwrap_or("")
            .chars()
            .filter(|c| !c.is_ascii_digit())
            .take(160)
            .collect();
        self.0.entry(key).or_insert_with(|| (0, format!("{example}: {what}"))).0 += 1;
    }

    fn done(self) {
        println!("{} kinds of problem", self.0.len());
        for (n, example) in self.0.values() {
            println!("{n:5}x {example}");
        }
    }
}

/// What a panic said.
fn said(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or("a panic".into())
}

/// A run on `theme`, put on floor `depth`.
fn on(theme: Theme, depth: u32, seed: u64) -> Game {
    let mut g = Game::new_themed(seed, Some(theme));
    if depth > 1 {
        g.enter_floor(depth);
    }
    g
}

#[test]
#[ignore]
fn hunt_floors() {
    let mut tally = Tally::default();
    let mut rooms = HashMap::new();
    let t = std::time::Instant::now();
    let mut n = 0;
    for theme in themes() {
        let first = theme.first_floor();
        for depth in [first, first + 1, first + 3, first + 7, first + 15, first + 40] {
            let from = env("HUNT_SEED", 0) as u64;
            let out = par_seeds(from..from + env("HUNT_N", 40) as u64, |seed| {
                let r = catch_unwind(AssertUnwindSafe(|| {
                    let t = std::time::Instant::now();
                    let g = on(theme, depth, seed);
                    let ms = t.elapsed().as_millis();
                    let mut bad = floor_problems(&g);
                    if ms > 1000 {
                        bad.push(format!("making it took {ms} ms"));
                    }
                    if seed % 8 == 0 {
                        bad.extend(check_save(&g).err());
                    }
                    (bad, g.special.iter().map(|s| s.kind.name()).collect::<Vec<_>>())
                }));
                r.unwrap_or_else(|e| (vec![said(e)], Vec::new()))
            });
            for (i, (bad, special)) in out.into_iter().enumerate() {
                n += 1;
                *rooms.entry(format!("{} {}", theme.name(), special.len())).or_insert(0) += 1;
                for b in bad {
                    tally.add(&b, &format!("{} floor {depth} seed {}", theme.name(), from + i as u64));
                }
            }
        }
    }
    let mut rooms: Vec<_> = rooms.into_iter().filter(|r| r.0.ends_with(" 0")).collect();
    rooms.sort();
    println!("{n} floors in {:?}. Without a special room: {rooms:?}", t.elapsed());
    tally.done();
}

/// Saves of bots on the stairs, by the floor they are on, for `hunt_bots`.
/// They are kept in `HUNT_POOL` (a folder) between runs.
fn survivors(depth: u32) -> Vec<Vec<u8>> {
    let dir = std::path::PathBuf::from(std::env::var("HUNT_POOL").unwrap_or("/tmp/hunt_pool".into()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let mut pool: Vec<Vec<u8>> = Vec::new();
    for floor in 1..=depth {
        let file = |i: usize| dir.join(format!("{floor}_{i}"));
        let kept: Vec<Vec<u8>> = (0..).map_while(|i| std::fs::read(file(i)).ok()).collect();
        if !kept.is_empty() {
            pool = kept;
            continue;
        }
        let out = par_seeds(0..48, |i| {
            let from = (floor > 1).then(|| pool[i as usize % pool.len()].as_slice());
            let style = [CLEARER, CASUAL, CASUAL, PLAIN][i as usize % 4];
            catch_unwind(AssertUnwindSafe(|| play(style, from, i * 7919 + floor as u64, i))).ok().and_then(|r| r.1)
        });
        pool = out.into_iter().flatten().collect();
        for (i, s) in pool.iter().enumerate() {
            std::fs::write(file(i), s).expect("writes");
        }
    }
    pool
}

#[test]
#[ignore]
fn hunt_bots() {
    let deep = env("HUNT_DEPTHS", 9) as u32;
    let pools: Vec<Vec<Vec<u8>>> = (1..=deep).map(survivors).collect();
    let mut tally = Tally::default();
    let from = env("HUNT_SEED", 0) as u64;
    for theme in themes() {
        let (mut died, mut stuck, mut turns, mut most) = (0, 0, 0, 0);
        let n = env("HUNT_N", 40) as u64;
        let judge = Judge::new();
        let out = par_seeds(from..from + n, |seed| {
            let depth = theme.first_floor() + (seed % 5) as u32;
            // The body of someone who got that deep, or as deep as there are.
            let pool = &pools[(depth as usize - 1).min(pools.len()) - 1];
            let r = catch_unwind(AssertUnwindSafe(|| {
                let mut g = crate::save::decode(&pool[seed as usize % pool.len()]).expect("loads");
                g.reseed(seed ^ 0x5EED);
                g.only_theme = Some(theme);
                g.depth = depth - 1;
                // Fed to any level, by the boss's stairs or from before.
                let level = (seed / 4 % (MAX_FED as u64 + 1)) as u32;
                let boss = theme == Theme::Colosseum;
                if boss {
                    g.mulch = g.mulch.max(feed_price(depth, level));
                } else if depth > BOSS_FLOOR_EVERY {
                    g.fed = level;
                }
                let down = if boss { Action::DescendFed { boss: 0, level } } else { Action::Descend };
                if !g.player_act(down) {
                    g.player_act(Action::Wait);
                    g.player_act(down);
                }
                assert_eq!(g.depth, depth, "the way down is shut: {:?}", g.log.last());
                g.log.clear();
                let mut bot = Bot::new([CLEARER, CASUAL, SHY, PLAIN][seed as usize % 4], &judge, seed);
                bot.watch = Some(watch);
                bot.seed = seed;
                let t = std::time::Instant::now();
                let v = bot.floor(&mut g);
                if v.stuck {
                    let guardian: Vec<String> = g
                        .actors
                        .iter()
                        .filter(|a| a.body.has_seal())
                        .map(|a| format!("{} {:?}", a.name(), a.pos))
                        .collect();
                    println!(
                        "STUCK {} floor {depth} seed {seed}: {} turns, stalemates {}, seals {} ({}), boss {:?}, at {:?}: {}",
                        theme.name(),
                        v.turns,
                        v.stalemates,
                        g.seals(),
                        guardian.join(", "),
                        g.boss.as_ref().and_then(|b| g.actor(b.id)).map(|a| (a.name(), a.pos)),
                        g.player().pos,
                        g.log.iter().rev().take(3).cloned().collect::<Vec<_>>().join(" / ")
                    );
                    let p = g.player().pos;
                    for y in p.1 - 6..=p.1 + 6 {
                        println!(
                            "  {}",
                            (p.0 - 12..=p.0 + 12)
                                .map(|x| g.actor_at((x, y)).map_or(g.map.tile(x, y).glyph(), |a| if a.is_player() {
                                    '@'
                                } else {
                                    'E'
                                }))
                                .collect::<String>()
                        );
                    }
                    for a in g.actors.iter().skip(1).filter(|a| distance(a.pos, g.player().pos) < 9) {
                        println!("  near: {} {} {:?} {:?} on {}, speed {}, energy {}, turns {}, mind {:?}, parts {:?}, status {:?}", a.id, a.name(), a.role, a.pos, g.map.tile(a.pos.0, a.pos.1).name(), g.actor_speed(a), a.energy, a.turns, a.mind, a.body.parts.iter().map(|p| format!("{} {}/{}", p.name(), p.hp, p.max_hp())).collect::<Vec<_>>(), a.status);
                    }
                }
                let ms = t.elapsed().as_millis() as u64;
                let bad = (g.state == RunState::Playing).then(|| check_save(&g).err()).flatten();
                (v, ms, bad)
            }));
            (depth, r.map_err(said))
        });
        for (i, (depth, r)) in out.into_iter().enumerate() {
            let name = format!("{} floor {depth} seed {}", theme.name(), from + i as u64);
            match r {
                Ok((v, ms, bad)) => {
                    died += u32::from(v.died);
                    stuck += u32::from(v.stuck);
                    turns += v.turns;
                    most = most.max(ms * 1000 / v.turns.max(1));
                    if let Some(b) = bad {
                        tally.add(&b, &name);
                    }
                }
                Err(e) => tally.add(&e, &name),
            }
        }
        println!(
            "{}: {n} games, {died} died, {stuck} stuck, {} turns each, slowest {most} us a turn",
            theme.name(),
            turns / n
        );
    }
    tally.done();
}

/// Anything a player might press.
fn anything(g: &Game, rng: &mut Rng) -> Action {
    if g.open_ending().is_some() {
        // Mostly back to the dungeon, for there is more to press there.
        return Action::AnswerAliens { accept: rng.percent(20) };
    }
    let me = g.player();
    if let Some(picks) = g.picks().filter(|_| rng.percent(10)) {
        let of = &picks.best.body.parts;
        return Action::TakePick { part: of[rng.index(of.len())].id };
    }
    let parts: Vec<PartId> = me.body.parts.iter().map(|p| p.id).collect();
    let part = parts[rng.index(parts.len())];
    let other = parts[rng.index(parts.len())];
    let source = match (g.inventory.len(), g.items_at(me.pos).len()) {
        (n, m) if m == 0 || n > 0 && rng.percent(50) => Source::Inventory(rng.index(n + 1)),
        (_, m) => Source::Floor(rng.index(m)),
    };
    let gear = match (g.gear.len(), g.gear_at(me.pos).len()) {
        (n, m) if m == 0 || n > 0 && rng.percent(50) => GearSource::Inventory(rng.index(n + 1)),
        (_, m) => GearSource::Floor(rng.index(m)),
    };
    let use_from = match (g.consumables.len(), g.consumables_at(me.pos).len()) {
        (n, m) if m == 0 || n > 0 && rng.percent(50) => ConsumableSource::Inventory(rng.index(n + 1)),
        (_, m) => ConsumableSource::Floor(rng.index(m)),
    };
    let worn: Vec<_> = me
        .body
        .parts
        .iter()
        .filter_map(|p| p.armour.as_ref())
        .chain(me.body.grips.iter().map(|x| &x.gear))
        .map(|x| x.id)
        .collect();
    let kinds = [Category::Limb, Category::Appendage, Category::Head, Category::Structural, Category::Extra];
    let near: Vec<u32> = g.visible_enemies();
    let d = DIRS[rng.index(8)];
    if g.table_here() && rng.percent(70) {
        return Action::Operate(random_operation(g, rng, part, source));
    }
    match rng.index(60) {
        0 | 1 => Action::PickUp,
        2 | 3 => Action::Graft { holder: part, slot: rng.index(5), source },
        4 => Action::Replace { part, source },
        5 => Action::MulchPart { source },
        6 => Action::HealAll,
        7 => Action::HealPart { part },
        8 | 9 => Action::Equip { source: gear, on: part },
        10 if !worn.is_empty() => Action::Unequip { gear: worn[rng.index(worn.len())] },
        11 => Action::GrowSlot { part, kind: kinds[rng.index(5)] },
        12 => Action::GrowPart { holder: part, slot: rng.index(5) },
        13 => Action::UpgradePart { part },
        14 => Action::SetLimbPos { part, pos: if rng.percent(50) { LimbPos::Lower } else { LimbPos::Upper } },
        15 => {
            let thing = match rng.index(4) {
                0 => Thing::Part(source),
                1 => Thing::Gear(gear),
                2 if !worn.is_empty() => Thing::Equipped(worn[rng.index(worn.len())]),
                _ => Thing::Consumable(use_from),
            };
            Action::Drop { thing }
        }
        16..=18 => Action::Use { source: use_from, part: rng.percent(80).then_some(part) },
        19..=24 => match (g.shot_options(), near.is_empty()) {
            (o, false) if !o.is_empty() => {
                Action::Shoot { shot: o[rng.index(o.len())].shot, target: near[rng.index(near.len())] }
            }
            _ => Action::Reload,
        },
        25 => Action::Leap { dx: d.0, dy: d.1 },
        26 if g.star_offer().is_some() => {
            Action::CallStar { at: near.first().and_then(|id| g.actor(*id)).map_or(g.player().pos, |a| a.pos) }
        }
        26 => Action::WallStep { dx: d.0, dy: d.1 },
        27..=30 => {
            let rows = g.ability_rows();
            if rows.is_empty() {
                Action::Wait
            } else {
                let r = &rows[rng.index(rows.len())];
                Action::Ability { part: r.part_name, kind: r.kind }
            }
        }
        31 if rng.percent(20) => Action::CutOff { part },
        31 if rng.percent(25) => Action::Detach { part },
        32 => Action::Offer { give: part, to: other },
        37 => Action::Operate(random_operation(g, rng, part, source)),
        33 if !worn.is_empty() => Action::MakeAmmo { launcher: worn[rng.index(worn.len())] },
        34 if !near.is_empty() => {
            Action::Attack { target: near[rng.index(near.len())], attack: rng.index(6), aim: None }
        }
        35 | 36 => Action::Wait,
        _ => {
            // Toward someone, some loot, the stairs or an altar, or anywhere.
            let mut goals: Vec<(i32, i32)> = near.iter().filter_map(|id| g.actor(*id)).map(|a| a.pos).collect();
            goals.extend(g.stairs);
            goals.extend(g.special.iter().map(|s| g.rooms[s.room].center()));
            goals.extend(g.floor_gear.iter().take(3).map(|x| x.0));
            let machines = [Tile::Console, Tile::MainMachine].into_iter().flat_map(|t| g.map.tiles_of(t));
            goals.extend(machines.map(|t| (t.0, t.1 + 1)));
            let to = goals.get((g.player_turns / 25) as usize % goals.len().max(1)).copied().unwrap_or(me.pos);
            match g.path_by(me.body.moves(), me.pos, to).and_then(|p| p.first().copied()) {
                Some(s) if rng.percent(80) => Action::Move(s.0 - me.pos.0, s.1 - me.pos.1),
                _ => Action::Move(d.0, d.1),
            }
        }
    }
}

/// Any of a table's operations, mostly on something it can work on.
fn random_operation(g: &Game, rng: &mut Rng, part: PartId, source: Source) -> Operation {
    let kinds = [Category::Limb, Category::Appendage, Category::Head, Category::Structural, Category::Extra];
    match rng.index(4) {
        0 => Operation::CarefulGraft { part, source },
        1 => {
            let options = g.player().body.part(part).map(|p| p.def.upgrade_options()).unwrap_or_default();
            let into = if options.is_empty() { "human arm" } else { options[rng.index(options.len())].name };
            Operation::GuidedEvolve { part, into }
        }
        2 => {
            let alien = g.player().body.parts.iter().find(|p| p.is_alien());
            Operation::TakeOff { part: alien.map_or(part, |p| p.id) }
        }
        _ => Operation::Reshape { holder: part, slot: rng.index(5), kind: kinds[rng.index(5)] },
    }
}

/// A new part under the player: wings, tails, odd heads, alien parts.
fn odd_part(g: &mut Game, rng: &mut Rng) {
    let from = if rng.percent(25) { ALIEN_PARTS } else { body::ALL_PARTS };
    let def = from[rng.index(from.len())];
    let part = Part::grown(g.ids().next(), def);
    let at = g.player().pos;
    if g.map.is_walkable(at.0, at.1) {
        g.floor.push((at, part));
    }
}

/// A working operating table where the player stands, if that is plain floor:
/// they would seldom find one.
fn table_underfoot(g: &mut Game) {
    let at = g.player().pos;
    let Some(room) = g.room_at(at).filter(|_| matches!(g.map.tile(at.0, at.1), Tile::Floor | Tile::Table)) else {
        return;
    };
    if g.special.iter().any(|s| s.room == room && s.kind != SpecialKind::GraftRoom) {
        return;
    }
    g.special.retain(|s| s.room != room);
    g.special.push(SpecialRoom { table_ready: true, ..SpecialRoom::empty(room, SpecialKind::GraftRoom) });
    g.map.set(at.0, at.1, Tile::Table);
}

/// What a monkey got done.
#[derive(Default)]
struct Life {
    depth: u32,
    turns: u64,
    kills: u32,
    /// Actions of each kind that were carried out.
    done: BTreeMap<String, u32>,
    log: HashSet<String>,
}

/// A line of the log that reads wrong.
fn odd_line(l: &str) -> bool {
    let words: Vec<&str> = l.split(' ').collect();
    let vowel = |w: &str| w.starts_with(['a', 'e', 'i', 'o']);
    l.trim().is_empty()
        || l.contains("  ")
        || l.contains(" .")
        || words.windows(2).any(|w| {
            let a = w[0].to_lowercase();
            a == "a" && vowel(w[1]) && !w[1].starts_with("eu")
                || a == "an" && !vowel(w[1]) && !w[1].starts_with(['u', 'h'])
                || a == w[1] && a != "badger" && a.chars().all(char::is_alphabetic)
                || a == "the" && ["your", "you", "a"].contains(&w[1])
        })
}

/// One monkey's game: what went wrong, and how deep it got.
fn monkey(theme: Theme, seed: u64, steps: usize) -> (Life, Vec<String>) {
    let mut life = Life::default();
    let mut rng = Rng::new(seed ^ 0xB0B0);
    let mut g = on(theme, theme.first_floor() + (seed % 6) as u32, seed);
    if seed % 2 == 1 {
        // The way down offers what it does in a real run.
        g.only_theme = None;
    }
    if seed % 4 == 3 {
        // The run is over but for its hidden ways on.
        let last = &mut g.alien_fights.last;
        (last.been_to, last.prisoner_dead, last.refused) = (true, true, true);
        (last.sergeant_dead, last.summons, last.compass) = (true, true, seed % 8 == 7);
        if theme == Theme::FinalOffer {
            g.enter_floor_as(g.depth, Way::Stop(Stop::FinalOffer));
        }
    }
    let mut slowest = (0, String::new());
    // A save, and what was done since, to do again from the save.
    let mut saved: Option<(Vec<u8>, Vec<Action>)> = None;
    let safe = |g: &mut Game| {
        if !seed.is_multiple_of(3) {
            // Heads and extras (weak spots) it has or may put on are safe:
            // the rest may go.
            let loose = g.inventory.iter_mut().chain(g.floor.iter_mut().map(|x| &mut x.1));
            for p in g.actors[0]
                .body
                .parts
                .iter_mut()
                .chain(loose)
                // Alien ones can't be destroyed: let them be knocked out.
                .filter(|p| matches!(p.category(), Category::Head | Category::Extra) && !p.is_alien())
            {
                p.organ.hp = p.organ.hp.max(100_000);
                p.hp = p.max_hp();
            }
        }
        g.actors[0].body.refresh_disabled();
        g.update_fov();
    };
    let mut bad = Vec::new();
    let mut last = String::new();
    for step in 0..steps {
        if g.state != RunState::Playing {
            break;
        }
        let mut what = String::new();
        let r = catch_unwind(AssertUnwindSafe(|| {
            if step % 20 == 0 {
                g.mulch = g.mulch.max(3000);
                odd_part(&mut g, &mut rng);
                table_underfoot(&mut g);
                let c = g.random_floor_consumable();
                let at = g.player().pos;
                if g.map.is_walkable(at.0, at.1) {
                    g.drop_consumable_at(at, c);
                }
                for p in g.actors[0].body.parts.iter_mut() {
                    p.hp = p.max_hp();
                    p.acceptance = p.acceptance.max(0.5);
                }
            }
            safe(&mut g);
            if step % 400 == 399 {
                let keeps = |a: &&Actor| a.body.has_seal() || g.is_floor_boss(a.id) || a.rules.alien.is_alien();
                let keepers = g.actors.iter().filter(keeps);
                let keepers: Vec<u32> = keepers.filter(|a| !a.is_player()).map(|a| a.id).collect();
                keepers.into_iter().for_each(|id| g.test_kill(id, "you"));
                if g.aliens_live() {
                    // The turn that ends the fight.
                    g.player_act(Action::Wait);
                }
                let Some(stairs) = g.stairs else { return };
                if g.stairs_open() && g.actor_at(stairs).is_none() && !g.player().swallowed() {
                    g.actors[0].pos = stairs;
                    g.update_fov();
                }
                let to = way_down(&mut g, &mut rng);
                what = format!("{to:?}");
                g.player_act(to);
            } else if step % 400 == 100 && g.boss_lives() && !g.player().swallowed() {
                // In through the gate, which it would hardly find.
                let arena = g.rooms[crate::mapgen::colosseum::ARENA].tiles();
                if let Some(t) =
                    arena.into_iter().find(|t| g.map.tile(t.0, t.1) == Tile::Floor && g.actor_at(*t).is_none())
                {
                    g.actors[0].pos = t;
                    g.player_act(Action::Wait);
                }
            } else {
                let a = anything(&g, &mut rng);
                what = format!("{a:?}");
                if step % 20 == 5 {
                    g.log.clear();
                    let bytes = crate::save::encode(&g).expect("saves");
                    // `HUNT_SAVES` keeps each game's last save in a folder,
                    // to open in the real window.
                    if let Ok(dir) = std::env::var("HUNT_SAVES") {
                        std::fs::write(format!("{dir}/{theme:?}_{seed}"), &bytes).expect("writes");
                    }
                    saved = Some((bytes, Vec::new()));
                }
                if let Some((_, done)) = &mut saved {
                    done.push(a);
                }
                let t = std::time::Instant::now();
                if g.player_act(a) {
                    *life
                        .done
                        .entry(format!("{a:?}").chars().take_while(|c| c.is_alphabetic()).collect())
                        .or_default() += 1;
                }
                let ms = t.elapsed().as_millis();
                if ms > slowest.0 {
                    slowest = (ms, what.clone());
                }
            }
            watch(&g);
            life.log.extend(g.log.iter().rev().take(12).filter(|l| odd_line(l)).cloned());
            if step % 20 == 17 {
                let Some((bytes, done)) = saved.take() else { return };
                let mut again = crate::save::decode(&bytes).expect("loads");
                for (i, a) in done.iter().enumerate() {
                    if i > 0 {
                        safe(&mut again);
                    }
                    again.player_act(*a);
                }
                if let Some(i) = (0..g.log.len().max(again.log.len())).find(|i| g.log.get(*i) != again.log.get(*i)) {
                    panic!(
                        "after loading a save it goes another way: {:?} instead of {:?}",
                        again.log.get(i),
                        g.log.get(i)
                    );
                }
                assert!(g.rng_state() == again.rng_state(), "after loading a save the dice fall another way");
            }
        }));
        last = what.clone();
        if let Err(e) = r {
            bad.push(format!("{} (step {step}, {what})", said(e)));
            break;
        }
    }
    if g.state == RunState::Dead {
        *life
            .done
            .entry(format!(
                "DIED in {last}: {}",
                g.log.iter().rev().take(3).rev().cloned().collect::<Vec<_>>().join("/")
            ))
            .or_default() += 1;
    }
    if slowest.0 > 400 {
        bad.push(format!("a turn took {} ms: {}", slowest.0, slowest.1));
    }
    (life.depth, life.turns, life.kills) = (g.depth, g.player_turns, g.kills);
    (life, bad)
}

#[test]
#[ignore]
fn hunt_monkeys() {
    let mut tally = Tally::default();
    let (from, n) = (env("HUNT_SEED", 0) as u64, env("HUNT_N", 12) as u64);
    let all = themes();
    let out = par_seeds(from * all.len() as u64..(from + n) * all.len() as u64, |i| {
        monkey(all[i as usize % all.len()], i / all.len() as u64, env("HUNT_STEPS", 1500))
    });
    let mut done: BTreeMap<String, u32> = BTreeMap::new();
    let (mut turns, mut kills) = (0, 0);
    let mut lines = HashSet::new();
    for (i, (life, bad)) in out.into_iter().enumerate() {
        turns += life.turns;
        kills += life.kills;
        lines.extend(life.log);
        if i < env("HUNT_SHOW", 0) {
            println!("{} turns: {:?}", life.turns, life.done);
        }
        life.done.into_iter().for_each(|(k, n)| *done.entry(k).or_default() += n);
        let depth = life.depth;
        for b in bad {
            tally.add(
                &b,
                &format!("{} seed {} at floor {depth}", all[i % all.len()].name(), from + (i / all.len()) as u64),
            );
        }
    }
    println!("{} games", n * all.len() as u64);
    println!("{turns} turns, {kills} kills, done: {done:?}");
    let mut lines: Vec<String> = lines.into_iter().collect();
    lines.sort();
    lines.iter().take(150).for_each(|l| println!("odd line: {l}"));
    tally.done();
}

#[test]
#[ignore]
fn hunt_old_saves() {
    let Ok(dir) = std::env::var("HUNT_OLD") else { return println!("HUNT_OLD names no folder") };
    let mut files: Vec<_> = std::fs::read_dir(dir).expect("a folder").flatten().map(|f| f.path()).collect();
    files.sort();
    let judge = Judge::new();
    let out = par_seeds(0..files.len() as u64, |i| {
        let played = catch_unwind(AssertUnwindSafe(|| {
            let mut g = crate::save::decode(&std::fs::read(&files[i as usize]).expect("reads")).expect("loads");
            watch(&g);
            let from = g.depth;
            for floor in 0..3 {
                let mut bot = Bot::new(CLEARER, &judge, i + floor);
                bot.watch = Some(watch);
                let v = bot.floor(&mut g);
                if v.died || v.stuck {
                    break;
                }
                let down = way_down(&mut g, &mut Rng::new(i + floor));
                go_down(&mut g, down);
            }
            (from, g.depth)
        }));
        played.map_err(said)
    });
    let mut tally = Tally::default();
    for (file, played) in files.iter().zip(&out) {
        if let Err(why) = played {
            tally.add(why, &file.display().to_string());
        }
    }
    let floors: u32 = out.iter().flatten().map(|(from, to)| to - from).sum();
    println!("{} saves played on, {floors} floors further", files.len());
    tally.done();
}
