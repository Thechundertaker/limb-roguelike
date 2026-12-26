//! Floor budgets, floors 1 and 2 (floors handoff, section 9).
//!
//! `sim_floors` reports how the sim player does against the creature types
//! the game generates from `FLOOR_BUDGETS`; `sim_floor_search` is the
//! search that found those numbers. Both make their types with the game's
//! own functions (`roll_kinds_with`, `roll_guardian_with`, `make_kind`,
//! `spawn_kind`, `spawn_group`), so a change to mutation or spawning shows
//! up here without touching the sim.

use super::*;
use crate::element::Element;

/// The sim player for a floor: a basic human on floor 1; from floor 2 a
/// human whose every part is half accepted, at its new full HP.
pub(super) fn floor_player(game: &mut Game, depth: u32) -> Body {
    let mut b = body::human(game.ids());
    if depth >= 2 {
        for p in b.parts.iter_mut() {
            p.acceptance = FLOOR2_ACCEPTANCE;
            p.hp = p.max_hp();
        }
    }
    b
}

/// An arena with the floor's sim player and nobody else. Of `theme` only
/// the rules that need no terrain apply: a Battlefield's second lives, and in
/// `kind_group` a Charnel House's loose limbs and a Prison's freed prisoners.
/// A Confluence's room has an element, its corridor none, like a door.
pub(super) fn floor_arena(seed: u64, theme: Theme, depth: u32) -> Game {
    let mut game = Game::arena(seed);
    game.theme = theme;
    let body = floor_player(&mut game, depth);
    game.set_player_body(body);
    game.actors.truncate(1);
    game
}

/// One copy of a type against the floor's sim player, set up exactly as
/// `sim_ranged`'s judged column: 5 tiles apart on the arena's open row,
/// the type's real temperament (the loner's is fixed by `spawn_kind`),
/// the game's gear chance, a careful player.
pub(super) fn kind_duel(seed: u64, kind: &Kind, theme: Theme, depth: u32) -> Outcome {
    let mut game = floor_arena(seed, theme, depth);
    game.actors[0].pos = (FAR_PLAYER_X, FAR_ROW);
    if theme == Theme::Confluence {
        game.rooms = vec![Room::rect(0, 0, game.map.width, game.map.height)];
        charge_room(&mut game, theme, seed);
    }
    let enemy = game.spawn_kind(kind, (FAR_PLAYER_X + FAR_TILES, FAR_ROW), None);
    fight(game, enemy, Style::Careful)
}

/// The one room of a sim fight in a Confluence has each element in turn.
fn charge_room(game: &mut Game, theme: Theme, seed: u64) {
    if theme == Theme::Confluence {
        let e = Element::ALL[(seed % Element::ALL.len() as u64) as usize];
        game.rules.room_elements = vec![e; game.rooms.len()];
    }
}

/// Loose limbs in a Charnel House's room (`SIM_LIMBS`): a floor has about one
/// for each of its rooms.
const SIM_LIMBS: usize = 1;

/// The room group fights happen in: 10 by 7, close to the mean generated
/// room (9.5 by 7). One corridor, one tile wide, runs in from the west.
pub(super) const HALL_ROOM: Room = Room::rect(16, 2, 10, 7);
pub(super) const HALL_ROW: i32 = 5;

pub(super) fn hall() -> Map {
    let mut m = Map::solid(HALL_ROOM.x + HALL_ROOM.w + 2, HALL_ROOM.y + HALL_ROOM.h + 2);
    for (x, y) in HALL_ROOM.tiles() {
        m.set(x, y, Tile::Floor);
    }
    for x in 2..HALL_ROOM.x {
        m.set(x, HALL_ROW, Tile::Floor);
    }
    m
}

/// Where the player starts a group fight.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Entry {
    /// 5 tiles down the corridor from the room. A group that comes out
    /// reaches the player one at a time; a group that guards its room
    /// meets the player at the door, where three can reach.
    Corridor,
    /// On the room's first tile inside the door, the group anywhere in
    /// the room: a player who walked in and can be surrounded.
    Inside,
}

/// A whole encounter in the hall: `copies` of a type placed as the game
/// places a room's group (random free tiles of the room, the room as
/// their ground), against the floor's sim player.
pub(super) fn kind_group(
    seed: u64,
    kind: &Kind,
    copies: usize,
    theme: Theme,
    depth: u32,
    entry: Entry,
) -> (Game, Vec<u32>) {
    let mut game = floor_arena(seed, theme, depth);
    // The arena's own gear and its map go: the hall is all there is.
    game.floor_gear.clear();
    game.floor.clear();
    game.mulch_piles.clear();
    game.map = hall();
    game.rooms = vec![HALL_ROOM];
    charge_room(&mut game, theme, seed);
    game.actors[0].pos = match entry {
        Entry::Corridor => (HALL_ROOM.x - FAR_TILES, HALL_ROW),
        Entry::Inside => (HALL_ROOM.x, HALL_ROW),
    };
    let ids = game.spawn_group(kind, 0, copies);
    // Paradise: the room has turned already.
    game.turn_room(0);
    if theme == Theme::CharnelHouse {
        let limbs = std::env::var("SIM_LIMBS").ok().and_then(|s| s.parse().ok()).unwrap_or(SIM_LIMBS);
        for _ in 0..limbs {
            let n = game.actors.len() + seed as usize + game.floor.len();
            game.lay_loose_limb(0, n);
        }
    }
    if theme == Theme::Prison {
        free_prisoners(&mut game, depth, seed);
    }
    game.update_fov();
    (game, ids)
}

/// Prisoners the player freed in a Prison before this fight, as many as
/// `SIM_PRISONERS` says, next to them. The corridor is three wide then, like a
/// door, or an ally could do nothing but stand behind them: compare with
/// `SIM_PRISONERS=0`, not with the runs that leave it out.
fn free_prisoners(game: &mut Game, depth: u32, seed: u64) {
    let Some(freed) = std::env::var("SIM_PRISONERS").ok().and_then(|s| s.parse::<usize>().ok()) else { return };
    let me = game.player().pos;
    for side in [-1, 1] {
        for x in 2..HALL_ROOM.x {
            game.map.set(x, HALL_ROW + side, Tile::Floor);
        }
    }
    for (n, side) in [-1, 1].into_iter().enumerate().take(freed) {
        let kind = crate::game::prison::prisoner_kind(depth, &[], &mut roll_rng(n, 991 ^ seed ^ depth as u64));
        let id = game.spawn_prisoner(&kind, (me.0, me.1 + side));
        if let Some(idx) = game.actors.iter().position(|a| a.id == id) {
            game.free_prisoner(idx);
        }
    }
}

/// `fight` with `Style::Careful`, against a group. The player deals with
/// the nearest creature: waits while the group is coming and nothing can
/// shoot, otherwise walks up; next to several, hits the one with the
/// least HP left. With `seals` the fight is won as soon as no seal is
/// left (the game opens the stairs then), otherwise when the whole group
/// is dead. Also returns how many of the group were still alive.
pub(super) fn fight_group(mut game: Game, group: &[u32], seals: bool) -> (Outcome, usize) {
    let start_parts = game.player().body.parts.len();
    let mut turns = 0;
    let mut last_gap: Option<i32> = None;
    let mut waits = 0;
    let gap_to = |game: &Game, id: u32| distance(game.player().pos, game.actor(id).expect("alive").pos);
    let result = loop {
        if game.state == RunState::Dead {
            break Result::Loss;
        }
        let mut alive: Vec<u32> = group.iter().copied().filter(|id| game.actor(*id).is_some()).collect();
        if alive.is_empty() && will_rise(&game, group) && game.player_act(Action::Wait) {
            turns += 1;
            continue;
        }
        if alive.is_empty() || (seals && game.seals() == 0) {
            break Result::Win;
        }
        if turns >= MAX_TURNS {
            break Result::Draw;
        }
        alive.sort_by_key(|id| gap_to(&game, *id));
        let me = game.player().pos;
        let gap = gap_to(&game, alive[0]);
        let foes = || alive.iter().map(|id| game.actor(*id).expect("alive"));
        let hunting = foes().any(|f| f.mind.target == Some(game.player().id));
        let closed_in = last_gap.is_none_or(|g| gap < g);
        let coming = closed_in || hunting || foes().all(|f| f.turns == 0);
        last_gap = Some(gap);
        if closed_in {
            waits = 0;
        }
        let shot_ready = foes().any(|f| game.enemy_ranged(f).iter().any(|r| r.can_hit_now));
        // Swallowed (creature batch 2): any move attacks the worm's segment.
        let action = if game.player().swallowed() {
            Action::Move(1, 0)
        } else if gap > 1 && coming && waits < CAREFUL_WAITS && !shot_ready {
            waits += 1;
            Action::Wait
        } else if gap > 1 {
            waits = 0;
            // The nearest one it can walk to; boxed in, it waits.
            let step = alive.iter().find_map(|id| game.path(me, game.actor(*id)?.pos)?.first().copied());
            step.map_or(Action::Wait, |s| Action::Move(s.0 - me.0, s.1 - me.1))
        } else {
            let hp = |id: &&u32| game.actor(**id).map_or(0, |a| a.body.parts.iter().map(|p| p.hp).sum::<i32>());
            let weakest = alive.iter().filter(|id| gap_to(&game, **id) <= 1).min_by_key(hp).expect("one is adjacent");
            let there = game.actor(*weakest).expect("alive").pos;
            Action::Move(there.0 - me.0, there.1 - me.1)
        };
        if !game.player_act(action) {
            break Result::Draw;
        }
        turns += 1;
    };
    let left = group.iter().filter(|id| game.actor(**id).is_some()).count();
    (outcome(&game, result, turns, start_parts), left)
}

/// `f` over every item, on all cores, results in order.
pub(super) fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(item) = items.get(i) else { break };
                let r = f(i, item);
                out.lock().unwrap().push((i, r));
            });
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|(i, _)| *i);
    v.into_iter().map(|(_, r)| r).collect()
}

/// The random stream of the `i`th roll of a search or report.
pub(super) fn roll_rng(i: usize, salt: u64) -> Rng {
    Rng::new((i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt)
}

/// One generated floor's worth of types: the seven kinds and the guardian.
pub(super) struct FloorRoll {
    pub(super) kinds: Vec<Kind>,
    pub(super) guardian: GuardianPlan,
}

/// `n` floors' types for a (low, medium, loner) triple and a guardian
/// budget, rolled as `enter_floor` rolls them. The same `n` and `depth`
/// always use the same random streams, so two budgets are compared on
/// the same luck.
pub(super) fn roll_floors(
    budgets: (f32, f32, f32),
    guardian_budget: (f32, f32),
    theme: Theme,
    depth: u32,
    n: usize,
) -> Vec<FloorRoll> {
    (0..n)
        .map(|i| {
            let mut rng = roll_rng(i, depth as u64);
            let kinds = floors::roll_kinds_with(budgets, theme, depth, &mut rng);
            let guardian = floors::roll_guardian_with(theme, &kinds, guardian_budget, depth, &mut rng);
            FloorRoll { kinds, guardian }
        })
        .collect()
}

/// What one job fights.
pub(super) enum Bout<'a> {
    /// One copy, `sim_ranged` style.
    Duel(&'a Kind),
    /// A room's group in the hall.
    Room(&'a Kind, usize, Entry),
    /// The guardian encounter in the hall. `true`: fought until every guardian
    /// creature is dead, not just until the seals are gone.
    Guardian(&'a GuardianPlan, Entry, bool),
}

/// One type (or encounter) and its fights.
pub(super) struct Run {
    pub(super) name: &'static str,
    pub(super) points: f32,
    pub(super) copies: usize,
    pub(super) tally: Tally,
    /// Guardian fights won with a guardian creature still alive (its seal cut off).
    pub(super) seal_only: u32,
}

/// The guardian's type and how many of it; a Hive's workers come on top
/// (`guardian_workers`).
pub(super) fn guardian_parts(plan: &GuardianPlan) -> (&Kind, usize) {
    match plan {
        GuardianPlan::Mutant(k) | GuardianPlan::Court(k, _, _) => (k, 1),
        GuardianPlan::Swarm(k, n) => (k, *n),
    }
}

pub(super) fn guardian_workers(plan: &GuardianPlan) -> Option<(&Kind, usize)> {
    if let GuardianPlan::Court(_, worker, n) = plan {
        Some((worker, *n))
    } else {
        None
    }
}

/// Fight a bout `seeds` times. `salt` keeps different bouts on different
/// game seeds (a game seed also rolls every species' temperament).
pub(super) fn run_bout(bout: &Bout, theme: Theme, depth: u32, salt: usize, seeds: u64) -> Run {
    let (kind, copies) = match bout {
        Bout::Duel(k) => (*k, 1),
        Bout::Room(k, n, _) => (*k, *n),
        Bout::Guardian(plan, _, _) => guardian_parts(plan),
    };
    let mut run = Run { name: kind.name, points: kind.points, copies, tally: Tally::default(), seal_only: 0 };
    for s in 0..seeds {
        let seed = salt as u64 * 1009 + s;
        let o = match bout {
            Bout::Duel(k) => kind_duel(seed, k, theme, depth),
            Bout::Room(_, _, entry) | Bout::Guardian(_, entry, _) => {
                let seals = matches!(bout, Bout::Guardian(_, _, false));
                let (mut game, mut ids) = kind_group(seed, kind, copies, theme, depth, *entry);
                if let Bout::Guardian(plan, _, _) = bout {
                    if let Some((worker, n)) = guardian_workers(plan) {
                        ids.extend(game.spawn_group(worker, 0, n));
                    }
                }
                let (o, left) = fight_group(game, &ids, seals);
                run.seal_only += (o.result == Result::Win && left > 0) as u32;
                o
            }
        };
        run.tally.add(&o);
    }
    run
}

pub(super) fn run_bouts(bouts: &[Bout], depth: u32, seeds: u64) -> Vec<Run> {
    run_bouts_on(bouts, Theme::Halls, depth, seeds)
}

/// `run_bouts` under a theme's rules (see `floor_arena`).
pub(super) fn run_bouts_on(bouts: &[Bout], theme: Theme, depth: u32, seeds: u64) -> Vec<Run> {
    par_map(bouts, |i, b| run_bout(b, theme, depth, i, seeds))
}

/// Of one guardian run per floor, those whose guardian is a swarm (or a mutant).
pub(super) fn guardian_runs<'a>(runs: &[&'a Run], rolls: &[FloorRoll], swarm: bool) -> Vec<&'a Run> {
    runs.iter()
        .zip(rolls)
        .filter(|(_, f)| matches!(f.guardian, GuardianPlan::Swarm(..)) == swarm)
        .map(|(r, _)| *r)
        .collect()
}

pub(super) fn pooled(runs: &[&Run]) -> Tally {
    let mut t = Tally::default();
    for r in runs {
        t.merge(&r.tally);
    }
    t
}

/// The 10th, 50th and 90th percentile of the per-type judged win %
/// (types whose every fight was a draw have none and are left out).
pub(super) fn spread(runs: &[&Run]) -> (f64, f64, f64) {
    let mut v: Vec<f64> = runs.iter().filter(|r| r.tally.wins + r.tally.losses > 0).map(|r| judged(&r.tally)).collect();
    if v.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    v.sort_by(f64::total_cmp);
    let q = |f: f64| v[((v.len() - 1) as f64 * f).round() as usize];
    (q(0.1), q(0.5), q(0.9))
}

pub(super) fn in_band(win: f64, band: (f64, f64)) -> bool {
    win >= band.0 && win <= band.1
}

pub(super) fn band_word(win: f64, band: (f64, f64)) -> &'static str {
    if win < band.0 {
        "too hard"
    } else if win > band.1 {
        "too easy"
    } else {
        "ok"
    }
}

pub(super) const FLOOR_HEADER: &str = "| role | budget | types | fights | win % (judged) | target | p10 | p50 | p90 | raw win | loss | draw | turns | status |\n\
                            |---|---|---|---|---|---|---|---|---|---|---|---|---|---|";

pub(super) fn floor_row(label: &str, budget: &str, runs: &[&Run], band: Option<(f64, f64)>) -> String {
    let t = pooled(runs);
    let (a, b, c) = spread(runs);
    let (target, status) = match band {
        Some(band) => (format!("{:.0}-{:.0}", band.0, band.1), band_word(judged(&t), band)),
        None => ("-".to_string(), "-"),
    };
    format!(
        "| {label} | {budget} | {} | {} | {:.1} | {target} | {a:.0} | {b:.0} | {c:.0} | {:.1} | {:.1} | {:.1} | {:.0} | {status} |",
        runs.len(),
        t.n,
        judged(&t),
        t.pct(t.wins),
        t.pct(t.losses),
        t.pct(t.draws),
        t.turns as f64 / t.n.max(1) as f64,
    )
}

/// The types the player does worst against, same-named types merged.
pub(super) fn worst(runs: &[&Run], n: usize) -> String {
    let mut by: std::collections::BTreeMap<&str, (Tally, u32, f32)> = std::collections::BTreeMap::new();
    for r in runs {
        let e = by.entry(r.name).or_default();
        e.0.merge(&r.tally);
        e.1 += 1;
        e.2 += r.points * r.copies as f32;
    }
    let mut v: Vec<_> = by.into_iter().filter(|(_, (t, _, _))| t.wins + t.losses > 0).collect();
    v.sort_by(|a, b| judged(&a.1 .0).total_cmp(&judged(&b.1 .0)));
    let items: Vec<String> = v
        .iter()
        .take(n)
        .map(|(name, (t, k, pts))| format!("{name} ({:.1} pts, {:.0}%, {} fights)", pts / *k as f32, judged(t), t.n))
        .collect();
    items.join("; ")
}

pub(super) fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let v: Vec<f64> = v.collect();
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// Floors of types per floor depth in the report, and fights per type.
pub(super) const REPORT_FLOORS: usize = 300;
pub(super) const REPORT_SEEDS: u64 = 40;
/// Real floors generated for the creature counts.
pub(super) const REPORT_REAL_FLOORS: u64 = 200;

/// The floor budget report for one floor depth and one set of budgets.
pub(super) fn floor_report(depth: u32, budgets: (f32, f32, f32), guardian_budget: (f32, f32), n: usize, seeds: u64) {
    let rolls = roll_floors(budgets, guardian_budget, Theme::Halls, depth, n);
    let role_kinds = |role: Role| -> Vec<&Kind> {
        rolls.iter().flat_map(|f| f.kinds.iter().filter(move |k| k.role == role)).collect()
    };
    let copies = |k: &Kind| floors::room_copies(budgets.0 * floors::room_budget_mult(depth), k.points);
    // Bouts in blocks; `cuts` remembers where each block ends.
    let mut bouts: Vec<Bout> = Vec::new();
    let mut cuts: Vec<usize> = Vec::new();
    for role in [Role::Low, Role::Medium, Role::Loner] {
        bouts.extend(role_kinds(role).into_iter().map(Bout::Duel));
        cuts.push(bouts.len());
    }
    for entry in [Entry::Corridor, Entry::Inside] {
        bouts.extend(rolls.iter().map(|f| Bout::Guardian(&f.guardian, entry, false)));
        cuts.push(bouts.len());
    }
    // Whole rooms: each of the three low types and the first medium type
    // of each floor, as many copies as the room budget buys.
    fn nth(f: &FloorRoll, role: Role, n: usize) -> &Kind {
        f.kinds.iter().filter(|k| k.role == role).nth(n).expect("the role")
    }
    for (role, n) in [(Role::Low, 0), (Role::Low, 1), (Role::Low, 2), (Role::Medium, 0)] {
        for entry in [Entry::Corridor, Entry::Inside] {
            bouts.extend(rolls.iter().map(|f| {
                let k = nth(f, role, n);
                Bout::Room(k, copies(k), entry)
            }));
            cuts.push(bouts.len());
        }
    }
    // The guardian again, fought until every guardian creature is dead.
    bouts.extend(rolls.iter().map(|f| Bout::Guardian(&f.guardian, Entry::Corridor, true)));
    cuts.push(bouts.len());
    let runs = run_bouts(&bouts, depth, seeds);
    let block = |i: usize| -> Vec<&Run> { runs[if i == 0 { 0 } else { cuts[i - 1] }..cuts[i]].iter().collect() };
    let (low, medium, loner) = budgets;

    println!(
        "\n### Floor {depth}: low {low}, medium {medium}, loner {loner}, guardian {} (mutant) / {} (swarm)\n",
        guardian_budget.0, guardian_budget.1
    );
    println!("{FLOOR_HEADER}");
    println!("{}", floor_row("low", &format!("{low}"), &block(0), Some(BAND_LOW)));
    println!("{}", floor_row("medium", &format!("{medium}"), &block(1), Some(BAND_MEDIUM)));
    println!("{}", floor_row("loner", &format!("{loner}"), &block(2), Some(BAND_LONER)));
    let guardian = block(3);
    println!(
        "{}",
        floor_row(
            "guardian",
            &format!("{} / {}", guardian_budget.0, guardian_budget.1),
            &guardian,
            Some(BAND_GUARDIAN)
        )
    );
    let part = guardian_runs;
    println!("{}", floor_row("guardian: mutant", "", &part(&guardian, &rolls, false), None));
    println!("{}", floor_row("guardian: swarm", "", &part(&guardian, &rolls, true), None));
    let inside = block(4);
    println!("{}", floor_row("guardian, player inside", "", &inside, None));
    println!("{}", floor_row("guardian: mutant, inside", "", &part(&inside, &rolls, false), None));
    println!("{}", floor_row("guardian: swarm, inside", "", &part(&inside, &rolls, true), None));
    let dead = block(13);
    println!("{}", floor_row("guardian, all killed", "", &dead, None));
    println!("{}", floor_row("guardian: mutant, all killed", "", &part(&dead, &rolls, false), None));
    println!("{}", floor_row("guardian: swarm, all killed", "", &part(&dead, &rolls, true), None));

    println!("\nWorst types for the player (same-named types merged):\n");
    for (i, label) in ["low", "medium", "loner", "guardian"].iter().enumerate() {
        println!("- {label}: {}", worst(&block(i), 5));
    }

    println!(
        "\nWhole rooms (every room's budget is {}x the low budget, {}; the low types spend {:?} of their mutation budget):\n",
        floors::room_budget_mult(depth),
        low * floors::room_budget_mult(depth),
        floors::LOW_MUTATION_SHARES
    );
    println!("| room | rooms | copies (mean) | win % (judged), from the corridor | loss | draw | win % (judged), player inside | loss | draw |");
    println!("|---|---|---|---|---|---|---|---|---|");
    let shares = floors::LOW_MUTATION_SHARES;
    let rooms = [
        format!("first low type ({:.0}% mutation)", 100.0 * shares[0]),
        format!("second low type ({:.0}% mutation)", 100.0 * shares[1]),
        format!("third low type ({:.0}% mutation)", 100.0 * shares[2]),
        format!("a medium type ({medium} pts)"),
    ];
    for (i, label) in rooms.iter().enumerate() {
        let (door, ins) = (block(5 + 2 * i), block(6 + 2 * i));
        let (td, ti) = (pooled(&door), pooled(&ins));
        println!(
            "| {label} | {} | {:.2} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
            door.len(),
            mean(door.iter().map(|r| r.copies as f64)),
            judged(&td),
            td.pct(td.losses),
            td.pct(td.draws),
            judged(&ti),
            ti.pct(ti.losses),
            ti.pct(ti.draws),
        );
    }

    println!("\nOther facts:\n");
    for role in [Role::Low, Role::Medium, Role::Loner] {
        let kinds = role_kinds(role);
        let plain = kinds.iter().filter(|k| k.history.is_empty()).count();
        let bare =
            kinds.iter().filter(|k| k.history.is_empty() && k.proto.parts.iter().all(|p| p.acceptance == 0.0)).count();
        println!(
            "- {role:?} types: {:.0}% have no changed or added part ({:.0}% not even starting acceptance); mean points {:.1}; {} different names in {}",
            100.0 * plain as f64 / kinds.len() as f64,
            100.0 * bare as f64 / kinds.len() as f64,
            mean(kinds.iter().map(|k| k.points as f64)),
            kinds.iter().map(|k| k.name).collect::<std::collections::BTreeSet<_>>().len(),
            kinds.len(),
        );
    }
    let swarms: Vec<usize> =
        rolls.iter().filter_map(|f| if let GuardianPlan::Swarm(_, n) = f.guardian { Some(n) } else { None }).collect();
    let mut sizes = swarms.clone();
    sizes.sort();
    println!(
        "- guardian: a swarm on {:.0}% of floors; swarm size mean {:.1}, median {}, largest {}; a \"swarm\" of one on {:.0}% of swarm floors",
        100.0 * swarms.len() as f64 / rolls.len() as f64,
        mean(swarms.iter().map(|n| *n as f64)),
        sizes.get(sizes.len() / 2).copied().unwrap_or(0),
        sizes.last().copied().unwrap_or(0),
        100.0 * swarms.iter().filter(|n| **n == 1).count() as f64 / swarms.len().max(1) as f64,
    );
    let tb = pooled(&guardian);
    println!(
        "- guardian fights won with a guardian creature still alive (its seal cut off or destroyed): {:.1}% of wins",
        100.0 * guardian.iter().map(|r| r.seal_only).sum::<u32>() as f64 / tb.wins.max(1) as f64
    );
}
