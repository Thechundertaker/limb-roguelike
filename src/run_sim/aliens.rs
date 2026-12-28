//! `sim_aliens`: how the alien fights go for bodies of the whole runs
//! that got `ALIEN_FLOORS=5,10` deep, healed and wearing 3 or 6 alien parts,
//! in the places the game has them in. The Sergeant is made to fight in the
//! prisoner's place, for his strength; use `ALIEN_FLOORS=20` for those two, and
//! `ALIEN_FOES=prisoner,Sergeant` for them alone. `RUN_STYLES`, `RUN_N` and
//! `BOSS_POOL` are those of `sim_bosses`.
//!
//! `ALIEN_TRACE=<seed>` plays one of the fights it calls stuck out loud.
//!
//! `RUN_N=96 cargo test --release sim_aliens -- --ignored --nocapture`

use super::bosses::got_to;
use super::*;
use crate::creatures::alien_builder::fit_alien_parts;
use crate::game::alien_fights::Stop;

/// How the alien fights on the way to a floor went: "lost of fought".
pub(super) fn fights_lost(v: &[&Visit]) -> String {
    let fought = v.iter().filter(|x| x.stop.is_some()).count();
    let lost = v.iter().filter(|x| x.lost_to_aliens).count();
    format!("{lost} of {fought}")
}

/// A fight not over in this many turns counts as stuck.
const FIGHT_TURNS: u64 = 1500;

/// The seed of a report's fight number `i`.
fn seed_of(i: u64) -> u64 {
    i * 104_729 + 7
}

/// Who is fought.
#[derive(Clone, Copy, PartialEq)]
enum Foe {
    At(Stop),
    Sergeant,
}

impl Foe {
    const ALL: [Foe; 4] = [Foe::At(Stop::TheProof), Foe::At(Stop::Freedom), Foe::At(Stop::FinalOffer), Foe::Sergeant];

    fn stop(self) -> Stop {
        match self {
            Foe::At(stop) => stop,
            Foe::Sergeant => Stop::FinalOffer,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Foe::At(Stop::FinalOffer) => "the prisoner",
            Foe::At(stop) => stop.theme().name(),
            Foe::Sergeant => "the Sergeant",
        }
    }
}

/// Let the Sergeant, who only waits, fight like the prisoner.
fn rouse_the_sergeant(g: &mut Game) {
    let him = g.actors.iter_mut().find(|a| a.at_ease()).expect("on a return he is there");
    him.rules.alien.at_ease = false;
    let id = him.id;
    let fight = g.alien_fights.now.as_mut().expect("at a stop");
    (fight.aliens, fight.over) = (vec![id], false);
}

struct Outcome {
    died: bool,
    stuck: bool,
    turns: u64,
    left: f64,
}

/// A step toward the nearest alien when none is in sight: the bot looks for
/// creatures in rooms, and here there are none. In sight, it waits.
fn look_for(g: &Game, aliens: &[u32]) -> Action {
    let me = g.player().pos;
    let near = aliens.iter().filter_map(|id| g.actor(*id)).map(|a| a.pos).min_by_key(|p| distance(me, *p));
    let Some(to) = near.filter(|to| !g.player_sees(*to)) else { return Action::Wait };
    let open = |d: &&(i32, i32)| g.map.is_walkable(me.0 + d.0, me.1 + d.1);
    let after = |d: &&(i32, i32)| (me.0 + d.0 - to.0).pow(2) + (me.1 + d.1 - to.1).pow(2);
    DIRS.iter().filter(open).min_by_key(after).map_or(Action::Wait, |d| Action::Move(d.0, d.1))
}

/// Heal the player, and give them `parts` alien parts.
pub(super) fn fit_for_the_aliens(g: &mut Game, parts: usize, seed: u64) {
    let mut rng = Rng::new(seed ^ 0xA1);
    let mut ids = std::mem::take(g.ids());
    let body = &mut g.actors[0].body;
    fit_alien_parts(body, parts, &mut ids, &mut rng);
    for p in body.parts.iter_mut() {
        p.hp = p.max_hp();
    }
    body.refresh_disabled();
    *g.ids() = ids;
    g.actors[0].status = Default::default();
}

fn fight(style: Style, save: &[u8], seed: u64, foe: Foe) -> Outcome {
    let stop = foe.stop();
    let mut g = crate::save::decode(save).expect("loads");
    g.reseed(seed);
    fit_for_the_aliens(&mut g, stop.parts_needed(), seed);
    // Each run has its own five.
    g.seed = seed;
    g.alien_fights.last.prisoner_dead = foe == Foe::Sergeant;
    g.enter_floor_as(g.depth, Way::Stop(stop));
    if foe == Foe::Sergeant {
        rouse_the_sergeant(&mut g);
    }
    let living = |g: &Game| g.alien_fights.now.as_ref().map_or(Vec::new(), |f| f.aliens.clone());
    let judge = Judge::new();
    let mut bot = Bot::new(style, &judge, seed);
    let from = g.player_turns;
    let (mut fails, mut left) = (0, 1.0);
    while g.state == RunState::Playing && g.aliens_live() {
        if g.player_turns - from > FIGHT_TURNS || fails > 500 {
            break;
        }
        let action = match bot.choose(&mut g) {
            Action::Wait => look_for(&g, &living(&g)),
            action => action,
        };
        // Winning heals, so what is left counts from before the last blow.
        left = Bot::health(&g.player().body);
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
    Outcome { died, stuck: !died && g.aliens_live(), turns: g.player_turns - from, left }
}

#[test]
#[ignore]
fn sim_aliens() {
    let list = |key: &str, default: &str| std::env::var(key).unwrap_or(default.into());
    let picked = list("RUN_STYLES", "0,1");
    let foes = list("ALIEN_FOES", "The proof,Freedom,prisoner,Sergeant");
    println!("| player | after floor | fight | lost % | stuck % | median turns if won | 9 in 10 under | health left |");
    println!("|---|---|---|---|---|---|---|---|");
    for (which, style) in STYLES.into_iter().enumerate() {
        if !picked.split(',').any(|p| p.parse() == Ok(which)) {
            continue;
        }
        for depth in list("ALIEN_FLOORS", "5,10").split(',').filter_map(|d| d.parse::<u32>().ok()) {
            let n = env("RUN_N", 96) as u64;
            let pool = got_to(style, which, depth, n);
            for foe in Foe::ALL {
                if !foes.split(',').any(|f| foe.name().contains(f)) {
                    continue;
                }
                let out = par_seeds(0..n, |i| fight(style, &pool[i as usize % pool.len()], seed_of(i), foe));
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
                    foe.name(),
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
