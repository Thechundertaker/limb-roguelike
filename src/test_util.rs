//! Setup helpers shared by the `src/tests/*_tests.rs` files and the inline
//! test modules. Each one was copied word for word between several of them; anything that differs
//! from file to file (seeds, positions, what counts as "sturdy") stays in
//! the file that needs it.

use crate::body::{human, Body, Category, ExtraEffect, IdGen, LimbPos, Part, PartDef, PartId, ALL_PARTS, BLANK};
use crate::consumables::{OrganKind, OrganTrait};
use crate::element::Element;
use crate::game::{AbilityKind, AbilityMode, Game, Species, Temperament};
use crate::status::{Status, StatusKind};

/// The first part of `body` made from `def`.
pub fn find(body: &Body, def: &'static PartDef) -> PartId {
    body.parts.iter().find(|p| std::ptr::eq(p.def, def)).expect("part of that kind").id
}

/// Every part of `body` made from `def`.
pub fn all_of(body: &Body, def: &'static PartDef) -> Vec<PartId> {
    body.parts.iter().filter(|p| std::ptr::eq(p.def, def)).map(|p| p.id).collect()
}

pub fn heads(body: &Body) -> Vec<PartId> {
    body.parts.iter().filter(|p| p.category() == Category::Head).map(|p| p.id).collect()
}

/// Whether any log line contains `needle`.
pub fn logged(g: &Game, needle: &str) -> bool {
    g.log.iter().any(|l| l.contains(needle))
}

/// Where the actor with this id sits in `g.actors`.
pub fn index(g: &Game, id: u32) -> usize {
    g.actors.iter().position(|a| a.id == id).unwrap()
}

/// The arena with a human player alone in it, where the arena put them,
/// and no gear on anything that spawns later.
pub fn human_base(seed: u64) -> Game {
    let mut g = Game::arena(seed);
    let b = human(g.ids());
    g.set_player_body(b);
    g.actors.truncate(1);
    g.enemy_gear_chance = 0;
    g
}

/// `human_base` with the player moved to (3, 4).
pub fn human_game(seed: u64) -> Game {
    let mut g = human_base(seed);
    g.actors[0].pos = (3, 4);
    g
}

/// `human_base` with the player at `me` and no gear on the floor. Loose
/// parts stay, and the view is not worked out again.
pub fn gearless_arena(seed: u64, me: (i32, i32)) -> Game {
    let mut g = human_base(seed);
    g.floor_gear.clear();
    g.actors[0].pos = me;
    g
}

/// A human player at `me` and nothing else on the map: no enemies, no
/// loose parts, no gear. The view is worked out from `me`.
pub fn bare_arena(seed: u64, me: (i32, i32)) -> Game {
    let mut g = human_base(seed);
    g.floor_gear.clear();
    g.floor.clear();
    g.actors[0].pos = me;
    g.update_fov();
    g
}

/// One more creature at `pos`, always aggressive. Returns its index.
pub fn spawn(g: &mut Game, species: Species, pos: (i32, i32)) -> usize {
    spawn_as(g, species, pos, Temperament::Aggressive)
}

/// One more creature at `pos` with a fixed temperament. Returns its index.
pub fn spawn_as(g: &mut Game, species: Species, pos: (i32, i32), temper: Temperament) -> usize {
    let id = g.add_test_enemy(species, pos);
    let idx = index(g, id);
    g.actors[idx].mind.fixed = Some(temper);
    idx
}

/// With the player of `human_game` at (3, 4): the only enemy, `dx` tiles
/// east, that can't die and won't act unless asked. Returns its id.
pub fn sturdy_east(g: &mut Game, species: Species, dx: i32) -> u32 {
    let id = g.place_only_enemy(species, (3 + dx, 4));
    tough(g, 1);
    g.actors[1].energy = -1_000_000;
    id
}

/// Make the actor at `idx` too tough to die.
pub fn tough(g: &mut Game, idx: usize) {
    for p in g.actors[idx].body.parts.iter_mut() {
        p.hp = 100_000;
    }
}

/// One more creature at `pos` that can't die and never gets a turn.
/// Returns its index.
pub fn sturdy(g: &mut Game, species: Species, pos: (i32, i32)) -> usize {
    let id = g.add_test_enemy(species, pos);
    let i = index(g, id);
    for p in g.actors[i].body.parts.iter_mut() {
        p.hp = 100_000;
    }
    g.actors[i].energy = -1_000_000;
    i
}

pub fn sturdy_player(g: &mut Game) {
    tough(g, 0);
}

/// The player can't die (a million hp on every part).
pub fn toughen(g: &mut Game) {
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = 1_000_000;
    }
}

/// The torso (first structural part) of the actor at `idx`.
pub fn torso(g: &Game, idx: usize) -> PartId {
    g.actors[idx].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id
}

/// Where the attack of the player's first part made from `def` sits in
/// their attack list.
pub fn player_attack(g: &Game, def: &'static PartDef) -> usize {
    let src = all_of(&g.player().body, def)[0];
    g.player().body.attacks().iter().position(|a| a.source == src).unwrap()
}

/// How many more turns the part of `def` on the actor at `idx` stays shut
/// down by its bane (`Part::fire_doused`).
pub fn doused(g: &Game, idx: usize, def: &'static PartDef) -> u32 {
    let b = &g.actors[idx].body;
    b.part(find(b, def)).unwrap().fire_doused
}

/// A made-up extra, "test gland", with the one effect.
pub fn extra_with(effect: ExtraEffect) -> &'static PartDef {
    let effects: &'static [ExtraEffect] = Box::leak(vec![effect].into_boxed_slice());
    Box::leak(Box::new(PartDef { name: "test gland", category: Category::Extra, extra: effects, ..BLANK }))
}

/// A copy of `def` of element `e` and size `size`.
pub fn elemented(def: &'static PartDef, e: Element, size: i32) -> &'static PartDef {
    Box::leak(Box::new(PartDef { element: Some(e), size, ..def.clone() }))
}

/// Every part definition in the game, once each: `ALL_PARTS` and every
/// part of every species' body.
pub fn every_part() -> Vec<&'static PartDef> {
    let mut all: Vec<&'static PartDef> = ALL_PARTS.to_vec();
    for s in Species::ALL {
        all.extend(s.body(&mut IdGen::default()).parts.iter().map(|p| p.def));
    }
    let mut seen: Vec<*const PartDef> = Vec::new();
    all.retain(|d| {
        let p: *const PartDef = *d;
        !seen.contains(&p) && {
            seen.push(p);
            true
        }
    });
    all
}

/// The organ kind that has trait `t` in this run.
pub fn organ_with(g: &Game, t: OrganTrait) -> OrganKind {
    *OrganKind::ALL.iter().find(|k| g.lore.organ_trait(**k) == t).unwrap()
}

/// `bare_arena(seed, me)` with a tough player wearing a part of `def`,
/// its ability `kind` set to `mode`.
pub fn with_part(seed: u64, me: (i32, i32), def: &'static PartDef, kind: AbilityKind, mode: AbilityMode) -> Game {
    let mut g = bare_arena(seed, me);
    toughen(&mut g);
    graft(&mut g, 0, def, None);
    g.sync_abilities();
    assert!(g.set_ability_mode(def.name, kind, mode));
    g
}

/// Put a new part of `def` on the actor at `idx`: on `on`, or on its torso.
pub fn graft(g: &mut Game, idx: usize, def: &'static PartDef, on: Option<PartId>) -> PartId {
    let holder = on
        .unwrap_or_else(|| g.actors[idx].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id);
    let part = Part::new(g.ids().next(), def, LimbPos::Lower);
    g.actors[idx].body.add(part, Some(holder))
}

pub fn give(g: &mut Game, idx: usize, kind: StatusKind, power: i32, turns: i32) {
    g.actors[idx].status.add(Status { kind, power, turns, source: "test", part: None, fresh: false, uses: 0 });
}

/// A loose part of `def` lying at `pos`.
pub fn loose(g: &mut Game, def: &'static PartDef, pos: (i32, i32)) {
    let p = Part::new(g.ids().next(), def, LimbPos::Lower);
    g.floor.push((pos, p));
}

/// `run(seed)` for every seed, on as many threads as the machine has
/// cores, with the results in seed order. For the long soak and fuzz
/// tests: each seed is a game of its own, so the seeds can play side by
/// side. A panic on any seed fails the test with that seed's message.
pub fn par_seeds<T: Send>(seeds: std::ops::Range<u64>, run: impl Fn(u64) -> T + Sync) -> Vec<T> {
    use std::sync::atomic::{AtomicU64, Ordering};
    let next = AtomicU64::new(seeds.start);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(seeds.clone().count().max(1));
    let mut done: Vec<(u64, T)> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let seed = next.fetch_add(1, Ordering::Relaxed);
                        if seed >= seeds.end {
                            return mine;
                        }
                        mine.push((seed, run(seed)));
                    }
                })
            })
            .collect();
        let mut all = Vec::new();
        let mut failed = None;
        for h in hands {
            match h.join() {
                Ok(mine) => all.extend(mine),
                Err(why) => failed = failed.or(Some(why)),
            }
        }
        if let Some(why) = failed {
            std::panic::resume_unwind(why);
        }
        all
    });
    done.sort_by_key(|(seed, _)| *seed);
    done.into_iter().map(|(_, out)| out).collect()
}

/// The first seed in `seeds` for which `pick` gives `Some`, with what it
/// gave. For a test whose setup needs something a seed happens to roll
/// (the start body, a floor's types, a strike that did or didn't proc a
/// status): the test states that precondition in `pick` and searches for a
/// seed that meets it instead of pinning one, so new creatures or parts
/// that shift the dice don't break it. Start the range at the seed the
/// test used to pin, so today it still plays that seed.
pub fn find_seed<T>(seeds: std::ops::Range<u64>, pick: impl FnMut(u64) -> Option<T>) -> T {
    let tried = seeds.clone();
    seeds.into_iter().find_map(pick).unwrap_or_else(|| panic!("no seed in {tried:?} meets the test's precondition"))
}

/// A `Store` in an empty folder of its own, deleted when the guard drops.
pub fn temp_store(name: &str) -> (crate::save::Store, TempDir) {
    let dir = std::env::temp_dir().join(format!("roguelike-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a temp folder");
    (crate::save::Store::in_dirs(vec![dir.clone()]), TempDir(dir))
}

/// Deletes its folder when dropped.
pub struct TempDir(pub std::path::PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
