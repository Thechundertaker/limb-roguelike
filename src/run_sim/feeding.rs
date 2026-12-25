//! `sim_feeding`: floors 5 to 10 of the whole runs, unfed and fed to each
//! level, for bodies that got to the stairs of floor 4. They feed floor 5
//! and floor 10 to the same level. Someone who can't pay is lent the mulch,
//! so every row plays the same bodies: "can pay" says how many had it.
//! `RUN_STYLES=0,1` picks the players, `FEED_LEVELS=0,1,2,3` the levels,
//! `RUN_N=96` how many games a floor, `FEED_TO=11` the last floor. The bodies
//! come from `BOSS_POOL` (`bosses`).
//!
//! `RUN_N=96 cargo test --release sim_feeding -- --ignored --nocapture`

use super::*;
use crate::game::boss_floor::is_boss_floor;
use crate::game::feeding::{feed_price, MAX_FED};

impl Bot<'_> {
    /// The pick from a dead boss that helps most.
    pub(super) fn pick(&self, g: &Game) -> Option<Action> {
        let picks = g.picks()?;
        let me = &g.player().body;
        let worth = |p: &body::Part| {
            let use_of_it = self.best_graft(me, p, Source::Inventory(0)).map_or(0.0, |b| b.0);
            // An alien part can't be mulched.
            let mulch = if p.is_alien() { 0 } else { body::unelemented(p.def).full_mulch_value() };
            (self.style.strange && p.is_alien(), use_of_it, mulch)
        };
        let left = picks.best.body.parts.iter().filter(|p| !picks.taken.contains(&p.id));
        let best = left.map(|p| (worth(p), p.id)).max_by(|a, b| {
            let (a, b) = (a.0, b.0);
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2))
        })?;
        Some(Action::TakePick { part: best.1 })
    }
}

/// The numbers after a comma-separated list's name.
fn listed(key: &str, default: &str) -> Vec<usize> {
    std::env::var(key).unwrap_or(default.into()).split(',').filter_map(|x| x.parse().ok()).collect()
}

fn feeding_report(style: Style, which: usize, level: u32, n: u64) {
    let mut pool = bosses::got_to(style, which, 4, n);
    let mut reach = 1.0;
    let mut scored = 0.0;
    for depth in 5..=env("FEED_TO", 10) as u32 {
        if pool.is_empty() {
            return;
        }
        let mulch = |save: &Vec<u8>| crate::save::decode(save).expect("loads").mulch;
        let paid = is_boss_floor(depth) && level > 0;
        let rich = pool.iter().filter(|s| mulch(s) >= feed_price(depth, level)).count();
        let can_pay = if paid { format!("{:.0}", 100.0 * rich as f64 / pool.len() as f64) } else { "".into() };
        let out = par_seeds(0..n, |i| {
            play_fed(style, Some(&pool[i as usize % pool.len()]), i * 104_729 + depth as u64 * 1_000_003, i, level)
        });
        let v: Vec<&Visit> = out.iter().map(|o| &o.0).collect();
        let stuck = v.iter().filter(|x| x.stuck).count() as f64;
        let lost = v.iter().filter(|x| x.died).count() as f64 / (v.len() as f64 - stuck).max(1.0);
        let won = || v.iter().filter(|x| !x.died && !x.stuck);
        let score = mean(won().map(|x| x.score as f64));
        reach *= 1.0 - lost;
        scored += score;
        println!(
            "| {} | {level} | {depth} | {can_pay} | {:.1} | {stuck} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {} | {:.1} |",
            style.name.split([' ', ':']).next().unwrap_or_default(),
            100.0 * lost,
            100.0 * reach,
            median(v.iter().map(|x| x.power.0)),
            median(won().map(|x| x.power.1)),
            mean(won().map(|x| x.gained as f64)),
            mean(won().map(|x| x.healed as f64)),
            mean(won().map(|x| x.mulch.1 as f64)),
            score,
            scored,
            aliens::fights_lost(&v),
            mean(won().map(|x| x.alien_parts as f64)),
        );
        pool = out.into_iter().filter_map(|o| o.1).collect();
    }
}

#[test]
#[ignore]
fn sim_feeding() {
    let n = env("RUN_N", 96) as u64;
    println!("| player | level | floor | can pay % | lost % | stuck | of those at floor 5, % past this one | power in | power out | mulch gained | healed | in hand | score | score so far | alien fights lost | alien parts worn |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for which in listed("RUN_STYLES", "0,1") {
        for level in listed("FEED_LEVELS", "0,1,2,3").into_iter().filter(|l| *l <= MAX_FED as usize) {
            feeding_report(STYLES[which], which, level as u32, n);
        }
    }
}
