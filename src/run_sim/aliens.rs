//! `sim_aliens`: how the two alien fights go for bodies of the whole runs
//! that got `ALIEN_FLOORS=5,10` deep, healed and wearing 3 or 6 alien parts,
//! in one bare room. `ALIEN_TIMES=2,3` sets what two and three aliens are
//! worth together, in budgets of the floor's mutant guardian. `RUN_STYLES`,
//! `RUN_N` and `BOSS_POOL` are those of `sim_bosses`.
//!
//! `ALIEN_TRACE=<seed>` plays one of the fights it calls stuck out loud.
//!
//! `RUN_N=96 cargo test --release sim_aliens -- --ignored --nocapture`

use super::bosses::got_to;
use super::*;
use crate::creatures::alien_builder::fit_alien_parts;
use crate::game::floors::guardian_budgets;

/// The room: this many tiles from the middle, with four pillars.
const HALF: (i32, i32) = (11, 7);
const PILLARS: [(i32, i32); 4] = [(-5, -3), (5, -3), (-5, 3), (5, 3)];
/// A fight not over in this many turns counts as stuck.
const FIGHT_TURNS: u64 = 1500;

/// One of the two fights.
struct Fight {
    name: &'static str,
    /// Which of the run's aliens are in it.
    aliens: std::ops::Range<usize>,
    /// Alien parts the player wears by then.
    worn: usize,
}

/// The seed of a report's fight number `i`.
fn seed_of(i: u64) -> u64 {
    i * 104_729 + 7
}

struct Outcome {
    died: bool,
    stuck: bool,
    turns: u64,
    left: f64,
}

/// Clear the floor the player is on down to one room with them in it.
fn bare_room(g: &mut Game) -> (i32, i32) {
    let middle = (g.map.width / 2, g.map.height / 2);
    for y in 0..g.map.height {
        for x in 0..g.map.width {
            let from = (x - middle.0, y - middle.1);
            let open = from.0.abs() <= HALF.0 && from.1.abs() <= HALF.1 && !PILLARS.contains(&from);
            g.map.set(x, y, if open { Tile::Floor } else { Tile::Wall });
        }
    }
    g.actors.truncate(1);
    g.rooms.clear();
    g.special.clear();
    g.floor.clear();
    g.floor_gear.clear();
    g.mulch_piles.clear();
    g.arena = true;
    middle
}

/// A step toward the nearest alien when none is in sight: the bot looks for
/// creatures in rooms, and here there are none. In sight, it waits.
fn look_for(g: &Game, aliens: &[u32]) -> Action {
    let me = g.player().pos;
    let near = aliens.iter().filter_map(|id| g.actor(*id)).map(|a| a.pos).min_by_key(|p| distance(me, *p));
    let Some(to) = near.filter(|to| !g.player_sees(*to)) else { return Action::Wait };
    let open = |d: &&(i32, i32)| g.map.tile(me.0 + d.0, me.1 + d.1) == Tile::Floor;
    let after = |d: &&(i32, i32)| (me.0 + d.0 - to.0).pow(2) + (me.1 + d.1 - to.1).pow(2);
    DIRS.iter().filter(open).min_by_key(after).map_or(Action::Wait, |d| Action::Move(d.0, d.1))
}

fn fight(style: Style, save: &[u8], seed: u64, what: &Fight, times: f32) -> Outcome {
    let mut g = crate::save::decode(save).expect("loads");
    g.reseed(seed);
    let middle = bare_room(&mut g);
    let mut rng = Rng::new(seed ^ 0xA1);
    let mut ids = std::mem::take(g.ids());
    let body = &mut g.actors[0].body;
    fit_alien_parts(body, what.worn, &mut ids, &mut rng);
    for p in body.parts.iter_mut() {
        p.hp = p.max_hp();
    }
    body.refresh_disabled();
    *g.ids() = ids;
    g.actors[0].status = Default::default();
    g.actors[0].pos = (middle.0 - 8, middle.1);
    // Each run has its own five.
    g.seed = seed;
    let n = what.aliens.len();
    let budget = guardian_budgets(g.depth).0 * times / n as f32;
    let ids: Vec<u32> = what
        .aliens
        .clone()
        .enumerate()
        .filter_map(|(i, which)| g.add_alien(which, budget, (middle.0 + 7, middle.1 - 2 + 2 * i as i32)))
        .collect();
    g.update_fov();
    let judge = Judge::new();
    let mut bot = Bot::new(style, &judge, seed);
    let from = g.player_turns;
    let mut fails = 0;
    while g.state == RunState::Playing && ids.iter().any(|id| g.actor(*id).is_some()) {
        if g.player_turns - from > FIGHT_TURNS || fails > 500 {
            break;
        }
        let action = match bot.choose(&mut g) {
            Action::Wait => look_for(&g, &ids),
            action => action,
        };
        if !g.player_act(action) {
            fails += 1;
            g.player_act(Action::Wait);
        }
        if env("ALIEN_TRACE", 99_999) as u64 == seed {
            println!("{action:?} {}", g.log.join(" / "));
            g.log.clear();
        }
    }
    if env("ALIEN_TRACE", 99_999) as u64 == seed {
        for a in &g.actors {
            let b = &a.body;
            let parts: Vec<&str> = b.parts.iter().filter(|p| p.hp > 0 && p.is_alien()).map(|p| p.def.name).collect();
            println!(
                "{} at {:?}, hp {:?}, speed {}, sees {}: {parts:?}",
                a.name(),
                a.pos,
                b.all_hp(),
                b.speed(),
                b.vision()
            );
        }
    }
    let died = g.state == RunState::Dead;
    Outcome {
        died,
        stuck: !died && ids.iter().any(|id| g.actor(*id).is_some()),
        turns: g.player_turns - from,
        left: Bot::health(&g.player().body),
    }
}

#[test]
#[ignore]
fn sim_aliens() {
    let list = |key: &str, default: &str| std::env::var(key).unwrap_or(default.into());
    let times: Vec<f32> = list("ALIEN_TIMES", "2,3").split(',').filter_map(|x| x.parse().ok()).collect();
    let fights = [
        Fight { name: "two aliens, 3 parts worn", aliens: 0..2, worn: 3 },
        Fight { name: "three aliens, 6 parts worn", aliens: 2..5, worn: 6 },
    ];
    let picked = list("RUN_STYLES", "0,1");
    println!("| player | after floor | fight | lost % | stuck % | median turns if won | 9 in 10 under | health left |");
    println!("|---|---|---|---|---|---|---|---|");
    for (which, style) in STYLES.into_iter().enumerate() {
        if !picked.split(',').any(|p| p.parse() == Ok(which)) {
            continue;
        }
        for depth in list("ALIEN_FLOORS", "5,10").split(',').filter_map(|d| d.parse::<u32>().ok()) {
            let n = env("RUN_N", 96) as u64;
            let pool = got_to(style, which, depth, n);
            for (what, times) in fights.iter().zip(&times) {
                let out = par_seeds(0..n, |i| fight(style, &pool[i as usize % pool.len()], seed_of(i), what, *times));
                let share = |f: fn(&Outcome) -> bool| 100.0 * out.iter().filter(|o| f(o)).count() as f64 / n as f64;
                let stuck: Vec<u64> = (0..n).filter(|i| out[*i as usize].stuck).map(seed_of).collect();
                if !stuck.is_empty() {
                    println!("    stuck: {stuck:?}");
                }
                let won: Vec<&Outcome> = out.iter().filter(|o| !o.died && !o.stuck).collect();
                let mut turns: Vec<u64> = won.iter().map(|o| o.turns).collect();
                turns.sort();
                let at = |q: usize| turns.get(turns.len() * q / 100).copied().unwrap_or(0);
                println!(
                    "| {} | {depth} | {} | {:.1} | {:.1} | {} | {} | {:.0}% |",
                    style.name,
                    what.name,
                    share(|o| o.died),
                    share(|o| o.stuck),
                    at(50),
                    at(90),
                    100.0 * mean(won.iter().map(|o| o.left))
                );
            }
        }
    }
}
