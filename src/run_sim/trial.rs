//! `sim_trial`: how far bodies of the whole runs that got `TRIAL_FROM=25`
//! deep, healed and wearing six alien parts, get on the floors under the trial
//! (`game::trial`), one after the other as in play. The line for a floor
//! counts those who set foot on it. `RUN_STYLES`, `RUN_N` and `BOSS_POOL` are
//! those of `sim_bosses`; the first run fills the pool, which takes long.
//! `TRIAL_SHOW=1` tells of each floor as it ends, `RUN_TRACE=<run>` plays only
//! that run and `RUN_FLOORS=<depth>` tells every step of it there, and
//! `TRIAL_FIRST=9` starts at the last floor (0 is the first).
//!
//! `RUN_N=96 cargo test --release sim_trial -- --ignored --nocapture`

use super::aliens::fit_for_the_aliens;
use super::bosses::got_to;
use super::*;
use crate::game::alien_fights::Stop;
use crate::theme::TrialFloor;

fn how(v: &Visit) -> &'static str {
    match (v.died, v.stuck) {
        (true, _) => "died",
        (_, true) => "stuck",
        _ => "through",
    }
}

/// What a bot that ran out of time left undone.
fn tell_why(g: &Game, v: &Visit) {
    println!(
        "  {} stalemates, runs: {:?}, at {:?}: {:?}",
        v.stalemates,
        g.running_machine(),
        g.player().pos,
        g.log.last()
    );
    for a in g.actors.iter().skip(1) {
        println!("  {} {:?} at {:?}, hp {:?}, {:.0} points", a.name(), a.role, a.pos, a.body.all_hp(), a.points);
    }
}

/// How a run went on each of the ten floors it reached.
fn go_under(style: Style, save: &[u8], which: u64) -> Vec<Visit> {
    let seed = which * 104_729 + 7;
    let mut g = crate::save::decode(save).expect("loads");
    g.reseed(seed);
    fit_for_the_aliens(&mut g, Stop::FinalOffer.parts_needed(), seed);
    // Where they went on from is behind them.
    g.fed = 0;
    let first = TrialFloor::ALL[env("TRIAL_FIRST", 0)];
    g.enter_floor_as(g.depth + 1, Way::Trial(first));
    let judge = Judge::new();
    let mut visits = Vec::new();
    loop {
        g.log.clear();
        let mut bot = Bot::new(style, &judge, seed);
        bot.seed = which;
        let v = bot.floor(&mut g);
        let on = !v.died && !v.stuck && g.state == RunState::Playing;
        if env("TRIAL_SHOW", 0) > 0 {
            println!("run {which}, {}: {} turns, {}", g.theme.name(), v.turns, how(&v));
        }
        if v.stuck && env("TRIAL_SHOW", 0) > 0 {
            tell_why(&g, &v);
        }
        visits.push(v);
        if !on {
            return visits;
        }
        go_down(&mut g, Action::Descend);
    }
}

#[test]
#[ignore]
fn sim_trial() {
    let picked = std::env::var("RUN_STYLES").unwrap_or("0,1".into());
    let one = env("RUN_TRACE", 99_999) as u64;
    let (from, n) = (env("TRIAL_FROM", 25) as u32, env("RUN_N", 96) as u64);
    for (which, style) in STYLES.into_iter().enumerate() {
        if !picked.split(',').any(|p| p.parse() == Ok(which)) {
            continue;
        }
        let pool = got_to(style, which, from, n);
        let picked = if one < 99_999 { one..one + 1 } else { 0..n };
        let runs = par_seeds(picked, |i| go_under(style, &pool[i as usize % pool.len()], i));
        println!("\n{}, from floor {from}\n", style.name);
        println!("| floor | reached % | lost % | stuck % | mean turns | power leaving |");
        println!("|---|---|---|---|---|---|");
        for (i, floor) in TrialFloor::ALL.into_iter().skip(env("TRIAL_FIRST", 0)).enumerate() {
            let here: Vec<&Visit> = runs.iter().filter_map(|r| r.get(i)).collect();
            if here.is_empty() {
                break;
            }
            let share = |f: fn(&&&Visit) -> bool| 100.0 * here.iter().filter(f).count() as f64 / here.len() as f64;
            println!(
                "| {} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} |",
                floor.name(),
                100.0 * here.len() as f64 / n as f64,
                share(|v| v.died),
                share(|v| v.stuck),
                mean(here.iter().map(|v| v.turns as f64)),
                mean(here.iter().filter(|v| !v.died).map(|v| v.power.1)),
            );
        }
        let through = runs.iter().filter(|r| r.last().is_some_and(|v| !v.died && !v.stuck)).count();
        println!("Got to the end: {:.0}%", 100.0 * through as f64 / n as f64);
    }
}
