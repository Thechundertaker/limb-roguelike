//! Headless balance simulator. Not part of the game: every function here is
//! an ignored test that plays many 1v1 fights through the public game API and
//! prints a report.
//!
//! Run with: `cargo test --release sim -- --ignored --nocapture`

mod ranged;
use ranged::*;
mod floor_fights;
use floor_fights::*;
mod floor_reports;
mod extras_fit;
use extras_fit::*;
mod friends;

use crate::body::{self, Body, Category, LimbPos, PartId, CRAB_CLAW, HUMAN_HAND};
use crate::game::floors::{self, GuardianPlan};
use crate::game::{Action, Game, RunState, Species};
use crate::map::distance;
use crate::map::{Map, Room, Tile};
use crate::mutate::{self, Kind, Role};
use crate::rng::Rng;
use crate::theme::{Home, Theme};

mod items;

const SEEDS: u64 = 500;
const MAX_TURNS: u32 = 500;
const PLAYER_POS: (i32, i32) = (3, 4);
const ENEMY_POS: (i32, i32) = (4, 4);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Result {
    Win,
    Loss,
    /// Hit the turn limit, or neither side could act any more.
    Draw,
}

struct Outcome {
    result: Result,
    turns: u32,
    parts_lost: usize,
    /// Mulch lying in piles when the fight ended (the kill's pile on a win).
    mulch: u32,
}

#[derive(Clone, Copy)]
enum Style {
    /// Bump-attack with the best attack at a random part.
    Bump,
    /// Aim the best attack at the enemy's claws, then its head.
    AimClawsThenHead,
    /// Bump like `Bump`, but out of reach let a creature that is coming
    /// for you and has no shot ready walk into you, so you strike first;
    /// close in after `CAREFUL_WAITS` waits in a row that it did not use
    /// to get closer.
    Careful,
}

const CAREFUL_WAITS: u32 = 3;

/// What kind of player body a scenario uses.
#[derive(Clone, Copy)]
enum Build {
    Human,
    RandomStart,
    ClawHuman,
}

fn player_body(game: &mut Game, build: Build, seed: u64) -> Body {
    match build {
        Build::Human => body::human(game.ids()),
        Build::RandomStart => {
            let mut rng = Rng::new(seed.wrapping_mul(0x9E37_79B9) ^ 0xB0D1);
            body::random_start(game.ids(), &mut rng)
        }
        Build::ClawHuman => {
            let mut me = body::human(game.ids());
            let mut crab = body::crab(game.ids());
            let claw_id = find(&crab, &CRAB_CLAW).expect("crab has a claw");
            let claw = crab.sever(claw_id).remove(0);
            let hand = find(&me, &HUMAN_HAND).expect("human has a hand");
            me.swap(hand, claw).expect("hand swap keeps the head");
            me
        }
    }
}

/// A comma-separated list from the environment (empty if unset).
fn env_list(key: &str) -> Vec<String> {
    std::env::var(key).unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect()
}

/// The species with this key. Panics on an unknown key.
fn species_by_key(key: &str) -> Species {
    *Species::ALL.iter().find(|s| s.key() == key).unwrap_or_else(|| panic!("no species {key}"))
}

/// A species' unmutated body.
fn plain_body(species: Species) -> Body {
    species.body(&mut body::IdGen::default())
}

fn find(body: &Body, def: &'static body::PartDef) -> Option<PartId> {
    body.parts.iter().find(|p| std::ptr::eq(p.def, def)).map(|p| p.id)
}

/// Set up one fight: the player at (3,4) with the given body, one enemy
/// adjacent at (4,4).
fn setup(seed: u64, build: Build, species: Species) -> (Game, u32, Body) {
    let mut game = Game::arena(seed);
    let body = player_body(&mut game, build, seed);
    game.set_player_body(body.clone());
    game.actors[0].pos = PLAYER_POS;
    let enemy = game.place_only_enemy(species, ENEMY_POS);
    (game, enemy, body)
}

/// On a Battlefield, whether one of `ids` is down but about to get up: the
/// fight isn't over yet.
fn will_rise(game: &Game, ids: &[u32]) -> bool {
    game.theme == Theme::Battlefield && game.rules.rl3.risers.iter().any(|r| ids.contains(&r.actor.id))
}

fn fight(game: Game, enemy: u32, style: Style) -> Outcome {
    fight_from(game, enemy, style, None)
}

/// The fight itself. With `trace` (how much of the log was already seen)
/// every turn's positions and new log lines are printed.
fn fight_from(mut game: Game, enemy: u32, style: Style, mut trace: Option<usize>) -> Outcome {
    let start_parts = game.player().body.parts.len();
    let mut turns = 0;
    let mut last_gap: Option<i32> = None;
    let mut waits = 0;
    let result = loop {
        if game.state == RunState::Dead {
            break Result::Loss;
        }
        // The enemy's id disappears when it dies (a replacement spawns far away).
        let Some(foe) = game.actor(enemy) else {
            if will_rise(&game, &[enemy]) && game.player_act(Action::Wait) {
                turns += 1;
                continue;
            }
            break Result::Win;
        };
        if turns >= MAX_TURNS {
            break Result::Draw;
        }
        let me = game.player().pos;
        let there = foe.pos;
        // Swallowed (creature batch 2): any move attacks the worm's segment.
        let inside = game.player().swallowed();
        let gap = distance(me, there);
        let adjacent = inside || gap == 1;
        // It is coming for you: it has just closed in, or it is hunting
        // you (or it has not moved yet).
        let hunting = foe.mind.target == Some(game.player().id);
        let closed_in = last_gap.is_none_or(|g| gap < g);
        let coming = closed_in || hunting || foe.turns == 0;
        last_gap = Some(gap);
        if closed_in {
            waits = 0;
        }
        let shot_ready = || game.enemy_ranged(foe).iter().any(|r| r.can_hit_now);
        let action = if !adjacent && matches!(style, Style::Careful) && coming && waits < CAREFUL_WAITS && !shot_ready()
        {
            waits += 1;
            Action::Wait
        } else if !adjacent && foe.swallowed() {
            // You swallowed it: let the gullet work.
            Action::Wait
        } else if !adjacent {
            waits = 0;
            // An enemy with no attacks left backs away: chase it.
            match game.path(me, there).and_then(|p| p.first().copied()) {
                Some(step) => Action::Move(step.0 - me.0, step.1 - me.1),
                None => break Result::Draw,
            }
        } else {
            match style {
                Style::Bump | Style::Careful if inside => Action::Move(1, 0),
                Style::Bump | Style::Careful => Action::Move(there.0 - me.0, there.1 - me.1),
                Style::AimClawsThenHead => {
                    let Some(attack) = game.best_attack(game.player(), foe) else { break Result::Draw };
                    let claws = foe.body.parts.iter().find(|p| std::ptr::eq(p.def, &CRAB_CLAW));
                    let head = foe.body.parts.iter().find(|p| p.category() == Category::Head);
                    let aim = claws.or(head).map(|p| p.id);
                    Action::Attack { target: enemy, attack, aim }
                }
            }
        };
        if trace.is_some() {
            println!("-- me {:?} it {:?} gap {gap}", me, there);
        }
        let ok = game.player_act(action);
        if let Some(seen) = &mut trace {
            for l in &game.log[*seen..] {
                println!("{l}");
            }
            *seen = game.log.len();
        }
        if !ok {
            // Nothing to attack with, or nowhere to go.
            break Result::Draw;
        }
        turns += 1;
    };
    outcome(&game, result, turns, start_parts)
}

/// How a fight ended for the player, who began it with `start_parts` parts.
fn outcome(game: &Game, result: Result, turns: u32, start_parts: usize) -> Outcome {
    let end_parts = if result == Result::Loss { 0 } else { game.player().body.parts.len() };
    let mulch = game.mulch_piles.iter().map(|(_, n)| *n).sum();
    Outcome { result, turns, parts_lost: start_parts.saturating_sub(end_parts), mulch }
}

#[derive(Default, Clone)]
struct Tally {
    n: u32,
    wins: u32,
    losses: u32,
    draws: u32,
    turns: u64,
    parts_lost: u64,
    mulch: u64,
}

impl Tally {
    fn add(&mut self, o: &Outcome) {
        self.n += 1;
        match o.result {
            Result::Win => self.wins += 1,
            Result::Loss => self.losses += 1,
            Result::Draw => self.draws += 1,
        }
        self.turns += o.turns as u64;
        self.parts_lost += o.parts_lost as u64;
        self.mulch += o.mulch as u64;
    }

    fn merge(&mut self, o: &Tally) {
        self.n += o.n;
        self.wins += o.wins;
        self.losses += o.losses;
        self.draws += o.draws;
        self.turns += o.turns;
        self.parts_lost += o.parts_lost;
        self.mulch += o.mulch;
    }

    fn pct(&self, x: u32) -> f64 {
        if self.n == 0 {
            0.0
        } else {
            100.0 * x as f64 / self.n as f64
        }
    }

    fn row(&self, label: &str) -> String {
        let n = self.n.max(1) as f64;
        format!(
            "| {label:<22} | {:>4} | {:>5.1}% | {:>5.1}% | {:>5.1}% | {:>6.1} | {:>5.2} | {:>6.1} |",
            self.n,
            self.pct(self.wins),
            self.pct(self.losses),
            self.pct(self.draws),
            self.turns as f64 / n,
            self.parts_lost as f64 / n,
            self.mulch as f64 / self.wins.max(1) as f64,
        )
    }
}

const HEADER: &str = "| scenario               |    n |    win |   loss |   draw |  turns |  lost |  mulch |\n\
                      |------------------------|------|--------|--------|--------|--------|-------|--------|";

fn scenario(build: Build, species: Species, style: Style) -> Tally {
    let mut t = Tally::default();
    for seed in 0..SEEDS {
        let (game, enemy, _) = setup(seed, build, species);
        t.add(&fight(game, enemy, style));
    }
    t
}

fn print_vs_all(title: &str, build: Build, style: Style) {
    println!("\n### {title}\n\n{HEADER}");
    for s in Species::ALL {
        println!("{}", scenario(build, s, style).row(&format!("vs {}", s.name())));
    }
}

fn describe(body: &Body) -> String {
    let atk = body.attacks();
    let best = atk.iter().map(|a| format!("{} {}-{} acc{}", a.verb, a.damage.0, a.damage.1, a.accuracy));
    format!(
        "size {} speed {} evasion {} hp {} attacks [{}]",
        body.size_class(),
        body.speed(),
        body.evasion(),
        body.parts.iter().map(|p| p.hp).sum::<i32>(),
        best.collect::<Vec<_>>().join(", ")
    )
}

#[test]
#[ignore]
fn sim_report() {
    println!("\n## Balance simulation ({SEEDS} seeds per row, {MAX_TURNS}-turn cap)");
    println!("\nwin/loss/draw as % of fights; turns = mean player turns; lost = mean player parts lost (all parts on a loss); mulch = mean mulch in the kill pile per win");

    let mut ids = body::IdGen::default();
    println!("\nReference bodies:");
    println!("- human: {}", describe(&body::human(&mut ids)));
    for s in Species::ALL {
        println!("- {}: {}", s.name(), describe(&s.body(&mut ids)));
    }
    let mut g = Game::arena(0);
    println!("- claw human: {}", describe(&player_body(&mut g, Build::ClawHuman, 0)));

    print_vs_all("(a) Human, bump attacks", Build::Human, Style::Bump);
    print_vs_all("(b) Random start, bump attacks", Build::RandomStart, Style::Bump);
    print_vs_all("(c) Human with a crab claw for one hand, bump attacks", Build::ClawHuman, Style::Bump);

    println!("\n### (d) Aimed play vs crab (claws first, then head)\n\n{HEADER}");
    for (label, build) in [("human aimed", Build::Human), ("claw human aimed", Build::ClawHuman)] {
        println!("{}", scenario(build, Species::Crab, Style::AimClawsThenHead).row(label));
    }

    random_start_breakdown();
}

/// Distribution of random-start stats, and win rates split by body shape.
fn random_start_breakdown() {
    println!("\n### Random starts in detail");
    let mut speeds: Vec<i32> = Vec::new();
    let mut attack_counts = [0u32; 12];
    // [has torso][has lower limbs]
    let mut split: [[Tally; 2]; 2] = Default::default();
    let mut hopeless = 0u32;
    let mut legged = 0u32;
    let mut hopeless_legged = 0u32;
    let mut by_species: Vec<Vec<bool>> = vec![Vec::new(); Species::ALL.len()];
    for seed in 0..SEEDS {
        let mut wins = 0;
        let mut has_legs = false;
        for (si, s) in Species::ALL.iter().enumerate() {
            let (game, enemy, body) = setup(seed, Build::RandomStart, *s);
            if si == 0 {
                speeds.push(body.speed());
                attack_counts[body.attacks().len().min(11)] += 1;
            }
            let torso = body.parts.iter().any(|p| p.category() == Category::Structural);
            let legs = body.parts.iter().any(|p| p.category() == Category::Limb && p.pos == LimbPos::Lower);
            has_legs = legs;
            let o = fight(game, enemy, Style::Bump);
            split[torso as usize][legs as usize].add(&o);
            let won = o.result == Result::Win;
            by_species[si].push(won);
            wins += won as u32;
        }
        if wins == 0 {
            hopeless += 1;
        }
        if has_legs {
            legged += 1;
            if wins == 0 {
                hopeless_legged += 1;
            }
        }
    }
    speeds.sort();
    let q = |f: f64| speeds[((speeds.len() - 1) as f64 * f) as usize];
    println!(
        "\nspeed: min {} p10 {} p25 {} median {} p75 {} p90 {} max {} (human is {})",
        q(0.0),
        q(0.1),
        q(0.25),
        q(0.5),
        q(0.75),
        q(0.9),
        q(1.0),
        body::human(&mut body::IdGen::default()).speed()
    );
    let mut buckets = std::collections::BTreeMap::new();
    for s in &speeds {
        *buckets.entry(s / 10 * 10).or_insert(0) += 1;
    }
    let hist: Vec<String> = buckets.iter().map(|(k, v)| format!("{k}-{}: {v}", k + 9)).collect();
    println!("speed histogram: {}", hist.join(", "));
    let counts: Vec<String> =
        attack_counts.iter().enumerate().filter(|(_, c)| **c > 0).map(|(i, c)| format!("{i}: {c}")).collect();
    println!("attack count (human has 5): {}", counts.join(", "));

    println!("\nwin rate vs all three species, split by body shape:\n\n{HEADER}");
    for torso in [true, false] {
        for legs in [true, false] {
            let label = format!("{} torso, {} legs", if torso { "has" } else { "no" }, if legs { "has" } else { "no" });
            println!("{}", split[torso as usize][legs as usize].row(&label));
        }
    }
    println!(
        "\nhopeless starts (lose or draw against all three species): {hopeless} of {SEEDS} ({:.1}%)",
        100.0 * hopeless as f64 / SEEDS as f64
    );
    println!(
        "hopeless among starts with a lower limb: {hopeless_legged} of {legged} ({:.1}%)",
        100.0 * hopeless_legged as f64 / legged.max(1) as f64
    );
    let at_least_one_of =
        |k: usize| (0..SEEDS as usize).filter(|i| by_species.iter().filter(|v| v[*i]).count() >= k).count();
    println!(
        "starts that beat at least 2 of 3: {} ({:.1}%)",
        at_least_one_of(2),
        100.0 * at_least_one_of(2) as f64 / SEEDS as f64
    );
}

/// Smaller sanity check that the harness works; also ignored so normal test
/// runs stay fast.
#[test]
#[ignore]
fn sim_smoke() {
    let (game, enemy, _) = setup(1, Build::Human, Species::Hound);
    let o = fight(game, enemy, Style::Bump);
    assert!(o.turns > 0);
}

#[test]
#[ignore]
fn sim_only() {
    let keys = env_list("SIM_ONLY");
    println!("\n{HEADER}");
    let mut ids = body::IdGen::default();
    for s in Species::ALL {
        if !keys.iter().any(|k| k == s.key()) {
            continue;
        }
        let b = s.body(&mut ids);
        println!(
            "{} | t{} pts {} | {}",
            scenario(Build::Human, s, Style::Bump).row(&format!("vs {}", s.name())),
            s.tier(),
            b.total_points(),
            describe(&b)
        );
    }
}

/// Basic-human win % band per tier (bump attacks, `SEEDS` seeds), from the
/// creature batch 3 build brief. A new species is tuned until it sits in
/// its tier's band.
const TIER_BANDS: [(u32, f64, f64); 5] =
    [(1, 95.0, 100.0), (2, 75.0, 92.0), (3, 70.0, 90.0), (4, 45.0, 70.0), (5, 20.0, 45.0)];

/// The band for a tier (tiers past the table use the last band).
fn tier_band(tier: u32) -> (f64, f64) {
    let (_, lo, hi) = TIER_BANDS.iter().rev().find(|b| b.0 <= tier).copied().unwrap_or(TIER_BANDS[0]);
    (lo, hi)
}

/// Whether `s` is picked by `SIM_GROUP` (group name, e.g. `Undead` or
/// `MythicBeast`), `SIM_FILE` (its body builder's file, e.g. `undead_b4`)
/// and `SIM_ONLY` (keys). Each is a comma list; unset means no limit.
fn band_pick(s: Species, groups: &[String], files: &[String], keys: &[String]) -> bool {
    let group = format!("{:?}", s.group());
    (groups.is_empty() || groups.iter().any(|g| g.eq_ignore_ascii_case(&group)))
        && (files.is_empty() || files.iter().any(|f| f == s.builder_module()))
        && (keys.is_empty() || keys.iter().any(|k| k == s.key()))
}

/// Band report: plays the basic human against every picked species and
/// prints only the ones outside their tier's band, and by how much.
///
/// `SIM_GROUP=Undead cargo test --release sim_bands -- --ignored --nocapture`
/// (or `SIM_FILE=undead_b4`, `SIM_ONLY=key,key`; with none set it checks
/// every species, which takes a few minutes).
#[test]
#[ignore]
fn sim_bands() {
    let (groups, files, keys) = (env_list("SIM_GROUP"), env_list("SIM_FILE"), env_list("SIM_ONLY"));
    let picked: Vec<Species> = Species::ALL.into_iter().filter(|s| band_pick(*s, &groups, &files, &keys)).collect();
    assert!(!picked.is_empty(), "no species matches SIM_GROUP / SIM_FILE / SIM_ONLY");
    // A fight that panics is reported, not fatal, so one bug doesn't hide
    // the rest of the report.
    let wins = crate::test_util::par_seeds(0..picked.len() as u64, |i| {
        std::panic::catch_unwind(|| {
            let t = scenario(Build::Human, picked[i as usize], Style::Bump);
            t.pct(t.wins)
        })
        .ok()
    });
    let mut out = 0;
    println!("\nBand check, basic human bump win % ({SEEDS} seeds), {} species:", picked.len());
    for (s, win) in picked.iter().zip(wins) {
        let Some(win) = win else {
            out += 1;
            println!("  {:<28} t{} PANICKED (run SIM_ONLY={} sim_only to see it)", s.name(), s.tier(), s.key());
            continue;
        };
        let (lo, hi) = tier_band(s.tier());
        let off = if win < lo {
            win - lo
        } else if win > hi {
            win - hi
        } else {
            continue;
        };
        out += 1;
        println!("  {:<28} t{} {:>5.1}%  band {lo:.0}-{hi:.0}  off by {off:+.1}", s.name(), s.tier(), win);
    }
    println!("{out} outside their band, {} inside.", picked.len() - out);
}

/// Ranged-start fights use the long open row of the second room, so even
/// the longest shot (10 tiles) has a clear line of sight.
const FAR_ROW: i32 = 7;
const FAR_PLAYER_X: i32 = 13;
/// The distance the handoff asked for.
const FAR_TILES: i32 = 5;

#[test]
#[ignore]
fn sim_trace() {
    let key = std::env::var("SIM_KEY").unwrap_or("ape".into());
    let seed: u64 = std::env::var("SIM_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let s = species_by_key(&key);
    let dist: i32 = std::env::var("SIM_DIST").ok().and_then(|s| s.parse().ok()).unwrap_or(5);
    let style = if std::env::var("SIM_BUMP").is_ok() { Style::Bump } else { Style::Careful };
    let (game, enemy) = setup_far(seed, s, Far { start: Start::Tiles(dist), real_mind: false, gear: 0, style });
    let start = game.log.len();
    let o = fight_from(game, enemy, style, Some(start));
    println!("result {:?} turns {}", o.result == Result::Win, o.turns);
}

#[test]
#[ignore]
fn sim_sweep() {
    let keys = env_list("SIM_ONLY");
    for s in Species::ALL.iter().filter(|s| keys.iter().any(|k| k == s.key())) {
        let mut line = format!("{:<12}", s.key());
        for (label, start) in [
            ("adj", Start::Adjacent),
            ("1", Start::Tiles(1)),
            ("2", Start::Tiles(2)),
            ("3", Start::Tiles(3)),
            ("5", Start::Tiles(5)),
        ] {
            for style in [Style::Bump, Style::Careful] {
                let t = far_scenario(*s, Far { start, real_mind: false, gear: 0, style });
                line +=
                    &format!(" {label}{}:{:5.1}", if matches!(style, Style::Bump) { "b" } else { "c" }, t.pct(t.wins));
            }
        }
        println!("{line}");
    }
}

/// Acceptance of every part of the floor 2 sim player. GUESS (handoff 9.2).
const FLOOR2_ACCEPTANCE: f32 = 0.5;
/// Win % bands for the sim player, by role. GUESS (handoff 9.3).
const BAND_LOW: (f64, f64) = (95.0, 100.0);
const BAND_MEDIUM: (f64, f64) = (75.0, 92.0);
const BAND_LONER: (f64, f64) = (45.0, 70.0);
const BAND_GUARDIAN: (f64, f64) = (20.0, 45.0);
