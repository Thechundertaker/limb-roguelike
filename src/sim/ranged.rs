//! Fights that start at a distance.

use super::*;

/// Where the enemy starts.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Start {
    /// Next to the player, as in the old sim.
    Adjacent,
    /// This many tiles away on an open row.
    Tiles(i32),
    /// At the longest range of anything it can shoot or throw (after its
    /// gear is handed out); next to the player if it has nothing.
    Preferred,
}

/// One kind of ranged-start fight.
#[derive(Clone, Copy)]
pub(super) struct Far {
    pub(super) start: Start,
    /// The species' rolled temperament for the seed (and its tier's
    /// changes), instead of always aggressive.
    pub(super) real_mind: bool,
    /// Percent chance the enemy spawns with gear; the game uses
    /// `ENEMY_GEAR_CHANCE`.
    pub(super) gear: i32,
    /// How the player plays (`Careful` waits for a creature to walk in).
    pub(super) style: Style,
}

/// The player and one enemy, set up as `far` says. The player is a basic
/// human. Returns the game and the enemy's id.
pub(super) fn setup_far(seed: u64, species: Species, far: Far) -> (Game, u32) {
    let mut game = Game::arena(seed);
    let body = body::human(game.ids());
    game.set_player_body(body);
    game.enemy_gear_chance = far.gear;
    let (me, them) = match far.start {
        Start::Adjacent => (PLAYER_POS, ENEMY_POS),
        Start::Tiles(n) => ((FAR_PLAYER_X, FAR_ROW), (FAR_PLAYER_X + n, FAR_ROW)),
        Start::Preferred => ((FAR_PLAYER_X, FAR_ROW), (FAR_PLAYER_X + FAR_TILES, FAR_ROW)),
    };
    game.actors[0].pos = me;
    let enemy = game.place_only_enemy(species, them);
    let idx = game.actors.len() - 1;
    if far.real_mind {
        game.actors[idx].mind.fixed = None;
    }
    if far.start == Start::Preferred {
        let range = game.enemy_ranged(&game.actors[idx]).iter().map(|r| r.max).max().unwrap_or(1).max(1);
        let pos = (FAR_PLAYER_X + range, FAR_ROW);
        game.actors[idx].pos = pos;
        game.actors[idx].mind.home = pos;
    }
    (game, enemy)
}

/// Whether the species can attack from range without gear.
pub(super) fn natural_ranged(species: Species) -> bool {
    plain_body(species).parts.iter().any(|p| p.def.ranged.is_some())
}

pub(super) fn intel_tier(species: Species) -> u32 {
    plain_body(species).intelligence_tier()
}

pub(super) fn has_hands(species: Species) -> bool {
    !plain_body(species).hands().is_empty()
}

/// Species given a ranged attack by the enemy AI and ranged handoff (PR 13).
pub(super) const PR13_RANGED: [Species; 8] = [
    Species::Llama,
    Species::SpittingCobra,
    Species::GiantBolasSpider,
    Species::GiantPistolShrimp,
    Species::Thunderbird,
    Species::GiantTarantula,
    Species::Porcupine,
    Species::Kappa,
];

/// A basic human's win-rate target for each tier (design doc).
pub(super) fn target(tier: u32) -> (f64, f64) {
    match tier {
        1 => (95.0, 100.0),
        2 => (75.0, 92.0),
        3 => (70.0, 90.0),
        4 => (45.0, 70.0),
        _ => (20.0, 45.0),
    }
}

/// The scenarios of the ranged report, in column order.
pub(super) const FAR_ADJ_OLD: Far =
    Far { start: Start::Adjacent, real_mind: false, gear: crate::game::ENEMY_GEAR_CHANCE, style: Style::Bump };
pub(super) const FAR_MAIN: Far = Far {
    start: Start::Tiles(FAR_TILES),
    real_mind: true,
    gear: crate::game::ENEMY_GEAR_CHANCE,
    style: Style::Careful,
};
pub(super) const FAR_NO_GEAR: Far =
    Far { start: Start::Tiles(FAR_TILES), real_mind: true, gear: 0, style: Style::Careful };
pub(super) const FAR_AGGRO: Far = Far {
    start: Start::Tiles(FAR_TILES),
    real_mind: false,
    gear: crate::game::ENEMY_GEAR_CHANCE,
    style: Style::Careful,
};
pub(super) const FAR_PREF: Far =
    Far { start: Start::Preferred, real_mind: true, gear: crate::game::ENEMY_GEAR_CHANCE, style: Style::Careful };
pub(super) const FAR_ALL_GEAR: Far =
    Far { start: Start::Tiles(FAR_TILES), real_mind: true, gear: 100, style: Style::Careful };
pub(super) const FAR_WALK_IN: Far = Far { style: Style::Bump, ..FAR_MAIN };
pub(super) const FAR_COLUMNS: [(&str, Far); 7] = [
    ("adjacent, aggressive", FAR_ADJ_OLD),
    ("5 tiles, real AI", FAR_MAIN),
    ("5 tiles, no gear", FAR_NO_GEAR),
    ("5 tiles, aggressive", FAR_AGGRO),
    ("preferred range", FAR_PREF),
    ("5 tiles, always gear", FAR_ALL_GEAR),
    ("5 tiles, walk straight in", FAR_WALK_IN),
];

/// The two columns a creature's target is judged on (Chig, 2026-12-15).
pub(super) const FAR_JUDGED: [usize; 2] = [1, 4];

/// Fights a cell: `SIM_SEEDS`, else `SEEDS`.
pub(super) fn far_seeds() -> u64 {
    std::env::var("SIM_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(SEEDS)
}

pub(super) fn far_scenario(species: Species, far: Far) -> Tally {
    let mut t = Tally::default();
    for seed in 0..far_seeds() {
        let (game, enemy) = setup_far(seed, species, far);
        t.add(&fight(game, enemy, far.style));
    }
    t
}

/// Every column for every species in `list`, run on all cores.
pub(super) fn far_rows(list: &[Species]) -> Vec<(Species, Vec<Tally>)> {
    par_map(list, |_, sp| (*sp, FAR_COLUMNS.iter().map(|(_, f)| far_scenario(*sp, *f)).collect()))
}

/// The win % a creature's target is judged on: wins among fights that
/// ended in a win or a loss. A draw is a creature that got away (a crow
/// flying off with your gear) or a stand-off, not a loss.
pub(super) fn judged(t: &Tally) -> f64 {
    100.0 * t.wins as f64 / (t.wins + t.losses).max(1) as f64
}

pub(super) fn win_cell(t: &Tally) -> String {
    if t.pct(t.draws) >= 0.5 {
        format!("{:.1} ({:.0} draw)", t.pct(t.wins), t.pct(t.draws))
    } else {
        format!("{:.1}", t.pct(t.wins))
    }
}

pub(super) fn print_far_table(title: &str, rows: &[&(Species, Vec<Tally>)]) {
    println!("\n### {title}\n");
    let head: Vec<&str> = FAR_COLUMNS.iter().map(|(l, _)| *l).collect();
    println!("| creature | tier | mind | target | {} | status |", head.join(" | "));
    println!("|---|---|---|---|{}---|", "---|".repeat(head.len()));
    for (s, cols) in rows {
        let (lo, hi) = target(s.tier());
        let status = FAR_JUDGED.map(|c| band_word(judged(&cols[c]), (lo, hi))).join(", ");
        let cells: Vec<String> = cols.iter().map(win_cell).collect();
        println!(
            "| {} | {} | t{} | {lo:.0}-{hi:.0} | {} | {status} |",
            s.name(),
            s.tier(),
            intel_tier(*s),
            cells.join(" | ")
        );
    }
}

/// The judged columns next to the old adjacent start, for the species outside
/// their band on either, then the averages over `list`.
pub(super) fn print_judged(list: &[Species]) {
    const COLS: [usize; 3] = [0, FAR_JUDGED[0], FAR_JUDGED[1]];
    let rows = par_map(list, |_, s| COLS.map(|c| far_scenario(*s, FAR_COLUMNS[c].1)));
    println!("\n| creature | key | tier | target | {} | draws % |", COLS.map(|c| FAR_COLUMNS[c].0).join(" | "));
    println!("|---|---|---|---|---|---|---|---|");
    let mut out = 0;
    for (s, cells) in list.iter().zip(&rows) {
        let band = target(s.tier());
        if cells[1..].iter().all(|t| in_band(judged(t), band)) {
            continue;
        }
        out += 1;
        let wins =
            [0, 1, 2].map(|i| format!("{:.1} {}", judged(&cells[i]), band_word(judged(&cells[i]), band))).join(" | ");
        let draws = [0, 1, 2].map(|i| format!("{:.0}", cells[i].pct(cells[i].draws))).join(", ");
        println!("| {} | {} | {} | {:.0}-{:.0} | {wins} | {draws} |", s.name(), s.key(), s.tier(), band.0, band.1);
    }
    println!("\n{out} of {} outside their band. Mean win %:", list.len());
    for tier in 1..=5 {
        let of: Vec<&[Tally; 3]> = list.iter().zip(&rows).filter(|(s, _)| s.tier() == tier).map(|(_, c)| c).collect();
        if !of.is_empty() {
            let means =
                [0, 1, 2].map(|i| format!("{} {:.1}", FAR_COLUMNS[COLS[i]].0, mean(of.iter().map(|c| judged(&c[i])))));
            println!("  tier {tier} ({} species): {}", of.len(), means.join("; "));
        }
    }
}

/// The ranged balance report: a basic human against every species,
/// starting at a distance, with the enemy's real mind and gear. Win % of
/// the human; a creature has to be in its band on both "5 tiles, real AI"
/// and "preferred range". `SIM_ONLY=key,key` limits it to some species.
/// `SIM_JUDGED=shooters` plays only the judged columns and the adjacent start,
/// for species with a ranged part of their own, and prints only those outside
/// (about 5 minutes); `SIM_JUDGED=others` does the rest of the roster.
/// `SIM_SEEDS=150` is enough for the averages.
#[test]
#[ignore]
pub(super) fn sim_ranged() {
    let keys = env_list("SIM_ONLY");
    let judged_only = std::env::var("SIM_JUDGED").ok();
    let list: Vec<Species> = Species::ALL
        .iter()
        .copied()
        .filter(|s| keys.is_empty() || keys.iter().any(|k| k == s.key()))
        .filter(|s| judged_only.as_deref().is_none_or(|j| natural_ranged(*s) == (j == "shooters")))
        .collect();
    println!("\n## Ranged starts and real enemy minds ({} seeds per cell, {MAX_TURNS}-turn cap)", far_seeds());
    if judged_only.is_some() {
        return print_judged(&list);
    }
    let rows = far_rows(&list);
    let all: Vec<&(Species, Vec<Tally>)> = rows.iter().collect();
    let pick =
        |f: &dyn Fn(Species) -> bool| -> Vec<&(Species, Vec<Tally>)> { rows.iter().filter(|(s, _)| f(*s)).collect() };
    print_far_table("Natural ranged parts", &pick(&natural_ranged));
    print_far_table("Given a ranged attack in PR 13", &pick(&|s| PR13_RANGED.contains(&s)));
    print_far_table("Intelligent (tier 2 and 3 minds)", &pick(&|s| intel_tier(s) >= 2));
    print_far_table("With hands (can carry gear)", &pick(&has_hands));
    print_far_table("Every species", &all);
    for col in FAR_JUDGED {
        let out: Vec<&str> =
            rows.iter().filter(|(s, c)| !in_band(judged(&c[col]), target(s.tier()))).map(|(s, _)| s.key()).collect();
        println!("\noutside target on \"{}\": {} ({})", FAR_COLUMNS[col].0, out.len(), out.join(","));
    }
}
