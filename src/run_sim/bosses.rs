//! `sim_bosses`: how the boss fights of the whole runs go, for bodies that
//! got that far. `BOSS_FLOORS=5,10` picks the floors, `RUN_STYLES=0,1` the
//! players and `RUN_N=100` how many bodies a floor. The bodies are kept in
//! `BOSS_POOL` (a folder) between runs, so empty it after changing the game.
//!
//! With `BOSS_TYPES=all` it plays `RUN_N` fights with each type of creature, with
//! `BOSS_TYPES=Mundane,Undead` only with those.
//!
//! `BOSS_FED=3` feeds the floor to that level first (not with `BOSS_TYPES`).
//!
//! `RUN_N=96 cargo test --release sim_bosses -- --ignored --nocapture`

use super::*;
use crate::creatures::roster::Group;
use crate::game::boss_floor::{bosses_on_offer, is_boss_floor, Phase};

/// A boss and how long the fight with it took.
#[derive(Clone, Debug)]
pub(super) struct BossSeen {
    name: String,
    heads: usize,
    points: f32,
    /// Turns with the gate shut.
    turns: u64,
}

impl Visit {
    /// Called every turn of a floor.
    pub(super) fn note_boss(&mut self, g: &Game) {
        let Some(fight) = &g.boss else { return };
        if self.boss.is_none() {
            self.boss = g.actor(fight.id).map(|a| BossSeen {
                name: a.name().to_string(),
                heads: a.body.parts.iter().filter(|p| p.category() == Category::Head).count(),
                points: a.points,
                turns: 0,
            });
        }
        if let Some(seen) = self.boss.as_mut().filter(|_| fight.phase == Phase::Fighting) {
            seen.turns += 1;
        }
    }
}

/// Saves of `style` on the stairs of floor `depth`.
pub(super) fn got_to(style: Style, which: usize, depth: u32, n: u64) -> Vec<Vec<u8>> {
    let dir = std::path::PathBuf::from(std::env::var("BOSS_POOL").unwrap_or("/tmp/boss_pool".into()));
    let dir = dir.join(which.to_string());
    std::fs::create_dir_all(&dir).expect("a folder");
    let mut pool: Vec<Vec<u8>> = Vec::new();
    for floor in 1..=depth {
        let file = |i: usize| dir.join(format!("{floor}_{i}"));
        let kept: Vec<Vec<u8>> = (0..).map_while(|i| std::fs::read(file(i)).ok()).collect();
        if !kept.is_empty() {
            pool = kept;
            continue;
        }
        let out = par_seeds(0..n, |i| {
            let from = (floor > 1).then(|| pool[i as usize % pool.len()].as_slice());
            play(style, from, i * 7919 + floor as u64, i).1
        });
        pool = out.into_iter().flatten().collect();
        for (i, save) in pool.iter().enumerate() {
            std::fs::write(file(i), save).expect("writes");
        }
    }
    pool
}

/// The longest fights (`BOSS_SHOW` of them).
fn show_longest(visits: &[Visit]) {
    let mut longest: Vec<(usize, &Visit)> = visits.iter().enumerate().collect();
    longest.sort_by_key(|(_, v)| std::cmp::Reverse(v.boss.as_ref().map(|b| b.turns)));
    for (i, v) in longest.into_iter().take(env("BOSS_SHOW", 5)) {
        let Some(b) = &v.boss else { continue };
        let end = if v.died {
            "lost"
        } else if v.stuck {
            "stuck"
        } else {
            "won"
        };
        println!("    game {i}, {} turns, {end}: {} ({} heads, {:.0} points)", b.turns, b.name, b.heads, b.points);
    }
}

fn header(style: Style, depth: u32) {
    println!("\n{}, floor {depth}\n", style.name);
    println!("| bosses | fights | lost % | stuck % | turns if won: median | 9 in 10 under | longest |");
    println!("|---|---|---|---|---|---|---|");
}

fn row(what: &str, fights: &[(&Visit, &BossSeen)]) {
    if fights.is_empty() {
        return;
    }
    let share =
        |f: &dyn Fn(&Visit) -> bool| 100.0 * fights.iter().filter(|(v, _)| f(v)).count() as f64 / fights.len() as f64;
    let mut turns: Vec<u64> = fights.iter().filter(|(v, _)| !v.died && !v.stuck).map(|(_, b)| b.turns).collect();
    turns.sort();
    let at = |q: usize| turns.get(turns.len() * q / 100).copied().unwrap_or(0);
    println!(
        "| {what} | {} | {:.1} | {:.1} | {} | {} | {} |",
        fights.len(),
        share(&|v| v.died),
        share(&|v| v.stuck),
        at(50),
        at(90),
        turns.last().unwrap_or(&0)
    );
}

/// The floor under this body's, with a boss of `group` on it: another seed
/// has other bosses on offer.
fn down_to(group: Group, g: &mut Game, depth: u32) -> Way {
    loop {
        if let Some(i) = bosses_on_offer(g.seed, depth).iter().position(|b| b.kind.species.group() == group) {
            return Way::Boss(i);
        }
        g.seed = g.seed.wrapping_add(1);
    }
}

/// `n` fights with each of these types of creature, or with `all`.
fn by_type(style: Style, depth: u32, pool: &[Vec<u8>], n: u64, types: &str) {
    header(style, depth);
    let picked = |g: &Group| types == "all" || types.split(',').any(|t| t == format!("{g:?}"));
    for group in Group::COUNTED.into_iter().filter(picked) {
        let visits = par_seeds(0..n, |i| {
            let save = &pool[i as usize % pool.len()];
            play_down(style, Some(save), i * 104_729 + 7, i, |g| Action::DescendTo(down_to(group, g, depth))).0
        });
        let fights: Vec<(&Visit, &BossSeen)> = visits.iter().filter_map(|v| Some((v, v.boss.as_ref()?))).collect();
        row(&format!("{group:?}"), &fights);
        if std::env::var("BOSS_SHOW").is_ok() {
            show_longest(&visits);
        }
    }
}

#[test]
#[ignore]
fn sim_bosses() {
    let picked = std::env::var("RUN_STYLES").unwrap_or_default();
    let floors = std::env::var("BOSS_FLOORS").unwrap_or("5".into());
    for depth in floors.split(',').filter_map(|d| d.parse().ok()).filter(|d| is_boss_floor(*d)) {
        for (which, style) in STYLES.into_iter().enumerate() {
            if !picked.is_empty() && !picked.split(',').any(|p| p.parse() == Ok(which)) {
                continue;
            }
            let n = env("RUN_N", 96) as u64;
            let fed = env("BOSS_FED", 0) as u32;
            let pool = got_to(style, which, depth - 1, n);
            if let Ok(types) = std::env::var("BOSS_TYPES") {
                by_type(style, depth, &pool, n, &types);
                continue;
            }
            let visits =
                par_seeds(0..n, |i| play_fed(style, Some(&pool[i as usize % pool.len()]), i * 104_729 + 7, i, fed).0);
            let fights: Vec<(&Visit, &BossSeen)> = visits.iter().filter_map(|v| Some((v, v.boss.as_ref()?))).collect();
            header(style, depth);
            row("all", &fights);
            for (what, heads) in
                [("no head", 0..1), ("one head", 1..2), ("two or three", 2..4), ("four or more", 4..99)]
            {
                let some: Vec<_> = fights.iter().filter(|(_, b)| heads.contains(&b.heads)).copied().collect();
                row(what, &some);
            }
            // `RUN_TRACE=<number> RUN_FLOORS=<floor>` plays one of these out loud.
            show_longest(&visits);
        }
    }
}
