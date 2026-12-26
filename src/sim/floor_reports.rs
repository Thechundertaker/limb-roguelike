//! Reports and budget searches built on the floor fights.

use super::*;

/// Real generated floors: how many creatures, and how big the groups are.
/// Only meaningful for the budgets in the code.
pub(super) fn real_floor_counts(depth: u32) {
    // Per floor: creatures, rooms, each room's (role, copies), guardian creatures.
    type RealFloor = (usize, usize, Vec<(Role, usize)>, usize);
    let rows: Vec<RealFloor> = par_map(&(0..REPORT_REAL_FLOORS).collect::<Vec<u64>>(), |_, seed| {
        let mut g = Game::new(*seed);
        if depth > 1 {
            g.enter_floor(depth);
        }
        let mut groups: std::collections::BTreeMap<usize, (Role, usize)> = std::collections::BTreeMap::new();
        for a in g.actors.iter().skip(1) {
            if let (Some(role), Some(room)) = (a.role, a.mind.room) {
                groups.entry(room).or_insert((role, 0)).1 += 1;
            }
        }
        let guardian = g.actors.iter().filter(|a| a.role == Some(Role::Guardian)).count();
        (g.actors.len() - 1, g.rooms.len(), groups.into_values().collect(), guardian)
    });
    let mut totals: Vec<usize> = rows.iter().map(|r| r.0).collect();
    totals.sort();
    let group = |role: Role| -> Vec<f64> {
        rows.iter().flat_map(|r| r.2.iter().filter(move |g| g.0 == role).map(|g| g.1 as f64)).collect()
    };
    let (low, medium) = (group(Role::Low), group(Role::Medium));
    println!(
        "- floor {depth}, {} real floors (`Game::new`): {:.1} creatures per floor (10th percentile {}, median {}, 90th {}, most {}) in {:.1} rooms; \
         copies per room: low types {:.2} (largest {:.0}), medium types {:.2} (largest {:.0}); guardian creatures {:.1}",
        rows.len(),
        mean(totals.iter().map(|n| *n as f64)),
        totals[totals.len() / 10],
        totals[totals.len() / 2],
        totals[totals.len() * 9 / 10],
        totals[totals.len() - 1],
        mean(rows.iter().map(|r| r.1 as f64)),
        mean(low.iter().copied()),
        low.iter().copied().fold(0.0, f64::max),
        mean(medium.iter().copied()),
        medium.iter().copied().fold(0.0, f64::max),
        mean(rows.iter().map(|r| r.3 as f64)),
    );
}

/// The floors to run: the comma list in `SIM_FLOORS`, else `default`.
pub(super) fn sim_depths(default: &str) -> Vec<u32> {
    let picked = std::env::var("SIM_FLOORS").unwrap_or_else(|_| default.to_string());
    picked.split(',').filter_map(|d| d.trim().parse().ok()).collect()
}

/// The floor budget report (handoff section 9): the sim player against
/// the types the game generates from `FLOOR_BUDGETS` on floors 1 to 3 (`SIM_FLOORS=2,3`
/// picks some).
#[test]
#[ignore]
pub(super) fn sim_floors() {
    println!(
        "\n## Floor budgets ({REPORT_FLOORS} generated floors of types per floor, {REPORT_SEEDS} fights per type, {MAX_TURNS}-turn cap)"
    );
    let depths = sim_depths("1,2,3");
    for &depth in &depths {
        floor_report(depth, floors::budgets(depth), floors::guardian_budgets(depth), REPORT_FLOORS, REPORT_SEEDS);
    }
    println!("\nReal floors:\n");
    for &depth in &depths {
        real_floor_counts(depth);
    }
}

/// Floors of types per theme and floor in `sim_themes`, and fights per type.
pub(super) const THEME_FLOORS: usize = 300;
pub(super) const THEME_SEEDS: u64 = 20;

/// The sim player's losses on floors 2 and 3 (`SIM_FLOORS`) of each theme
/// at the same budgets, and how often two of a floor's six main types share
/// a letter. `SIM_THEMES=Rifts,Wilds` runs only those, `SIM_ROLLS=60` rolls
/// fewer floors of types, and `SIM_BUDGET=0.9` tries every budget at nine
/// tenths. The fights are in the sim's plain hall:
/// this measures who lives on a themed floor, a Battlefield's second lives and
/// a Charnel House's loose limbs, not water, chasms, tombs, trees or springs.
#[test]
#[ignore]
pub(super) fn sim_themes() {
    let floors_each: usize = std::env::var("SIM_ROLLS").ok().and_then(|s| s.parse().ok()).unwrap_or(THEME_FLOORS);
    println!("\n## Losses by theme, % ({floors_each} floors of types, {THEME_SEEDS} fights per type)\n");
    println!("| floor | theme | low type | medium type | loner | guardian | room, second low type | room, a medium type | floors with a letter shared |");
    println!("|---|---|---|---|---|---|---|---|---|");
    let scale: f32 = std::env::var("SIM_BUDGET").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
    for depth in sim_depths("2,3") {
        let (budgets, guardian) = (floors::budgets(depth), floors::guardian_budgets(depth));
        let budgets = (budgets.0 * scale, budgets.1 * scale, budgets.2 * scale);
        let guardian = (guardian.0 * scale, guardian.1 * scale);
        let only = std::env::var("SIM_THEMES").unwrap_or_default();
        for theme in
            Theme::ALL.into_iter().filter(|t| only.is_empty() || only.split(',').any(|n| Theme::parse(n) == Some(*t)))
        {
            let rolls = roll_floors(budgets, guardian, theme, depth, floors_each);
            let of = |role: Role| rolls.iter().flat_map(move |f| f.kinds.iter().filter(move |k| k.role == role));
            let copies = |k: &Kind| {
                floors::group_size(
                    theme,
                    budgets.0 * floors::room_budget_mult(depth) * floors::group_share(theme),
                    k.points,
                )
            };
            let room = |role: Role, n: usize| {
                rolls.iter().filter_map(move |f| f.kinds.iter().filter(|k| k.role == role).nth(n))
            };
            let blocks: [Vec<Bout>; 6] = [
                of(Role::Low).map(Bout::Duel).collect(),
                of(Role::Medium).map(Bout::Duel).collect(),
                of(Role::Loner).map(Bout::Duel).collect(),
                rolls.iter().map(|f| Bout::Guardian(&f.guardian, Entry::Corridor, false)).collect(),
                room(Role::Low, 1).map(|k| Bout::Room(k, copies(k), Entry::Corridor)).collect(),
                room(Role::Medium, 0).map(|k| Bout::Room(k, copies(k), Entry::Corridor)).collect(),
            ];
            let losses = blocks.map(|b| {
                let t = pooled(&run_bouts_on(&b, theme, depth, THEME_SEEDS).iter().collect::<Vec<_>>());
                format!("{:.1}", t.pct(t.losses))
            });
            let shared = rolls
                .iter()
                .filter(|f| f.kinds[..6].iter().map(Kind::letter).collect::<std::collections::BTreeSet<_>>().len() < 6)
                .count();
            println!(
                "| {depth} | {} | {} | {:.1}% |",
                theme.name(),
                losses.join(" | "),
                100.0 * shared as f64 / rolls.len() as f64
            );
        }
    }
}

/// Real floors a row in `sim_alarm`, and rooms fought on each.
pub(super) const ALARM_FLOORS: u64 = 200;
pub(super) const ALARM_ROOMS: usize = 3;

/// A room together with its neighbours, on real floors: the player stands
/// in a door of a random ordinary room and fights until nobody after them is
/// left, then what is left of that room. In a Hive the alarm brings the next
/// rooms. A fight that empties three rooms counts for three: the last column
/// is what the floor's ordinary rooms cost together, in lost fights
/// (`HIVE_ROOM_SHARE`).
#[test]
#[ignore]
pub(super) fn sim_alarm() {
    println!("| floor | theme | rooms | lost % | kills a fight | points killed a fight | losses per 100 points | turns | points in ordinary rooms | losses a floor | guardian lost % |\n|---|---|---|---|---|---|---|---|---|---|---|");
    for depth in sim_depths("3,5") {
        let only = env_list("SIM_THEMES");
        for theme in [Theme::Halls, Theme::Crypts, Theme::Undergrowth, Theme::Hive]
            .into_iter()
            .filter(|t| only.is_empty() || only.iter().any(|n| Theme::parse(n) == Some(*t)))
        {
            let seeds: Vec<u64> = (0..ALARM_FLOORS).collect();
            let fights: Vec<(bool, u32, f32, u32)> =
                par_map(&seeds, |_, seed| alarm_fights(*seed, theme, depth, false)).into_iter().flatten().collect();
            let n = fights.len() as f64;
            let lost = fights.iter().filter(|f| f.0).count() as f64;
            let points: f64 = fights.iter().map(|f| f.2 as f64).sum();
            let guardians: Vec<(bool, u32, f32, u32)> =
                par_map(&seeds, |_, seed| alarm_fights(*seed, theme, depth, true)).into_iter().flatten().collect();
            let guardian = 100.0 * guardians.iter().filter(|f| f.0).count() as f64 / guardians.len() as f64;
            let floors: Vec<(f64, f64)> = seeds
                .iter()
                .take(100)
                .map(|s| {
                    let mut g = Game::new_themed(*s, Some(theme));
                    g.enter_floor(depth);
                    let ordinary = g.actors.iter().filter(|a| matches!(a.role, Some(Role::Low | Role::Medium)));
                    (g.rooms.len() as f64, ordinary.map(|a| a.points as f64).sum())
                })
                .collect();
            let (rooms, there) = (mean(floors.iter().map(|f| f.0)), mean(floors.iter().map(|f| f.1)));
            println!(
                "| {depth} | {} | {rooms:.1} | {:.1} | {:.2} | {:.1} | {:.2} | {:.0} | {there:.0} | {:.1} | {guardian:.1} |",
                theme.name(),
                100.0 * lost / n,
                fights.iter().map(|f| f.1 as f64).sum::<f64>() / n,
                points / n,
                100.0 * lost / points,
                mean(fights.iter().map(|f| f.3 as f64)),
                lost / points * there
            );
        }
    }
}

/// Fights in a few rooms of one floor, each with the floor as it was: lost,
/// kills, points killed, turns. With `guardian` it is the stairs room instead,
/// until the seals are gone.
pub(super) fn alarm_fights(seed: u64, theme: Theme, depth: u32, guardian: bool) -> Vec<(bool, u32, f32, u32)> {
    let mut floor = Game::new_themed(seed, Some(theme));
    floor.enter_floor(depth);
    let me = floor_player(&mut floor, depth);
    floor.set_player_body(me);
    let ordinary = |r: &usize| {
        let mut here = floor.actors.iter().filter(|a| a.mind.room == Some(*r)).peekable();
        here.peek().is_some()
            && here.all(|a| matches!(a.role, Some(Role::Low | Role::Medium)))
            && !floor.special.iter().any(|s| s.room == *r)
    };
    let mut rooms: Vec<usize> = (0..floor.rooms.len()).filter(ordinary).collect();
    if guardian {
        rooms = floor.stairs_room.into_iter().collect();
    }
    let mut rng = Rng::new(seed ^ 0xA1A6);
    let mut out = Vec::new();
    for _ in 0..ALARM_ROOMS.min(rooms.len()) {
        let room = rooms.remove(rng.index(rooms.len()));
        let mut g = crate::save::decode(&crate::save::encode(&floor).expect("saves")).expect("loads");
        // A tile of a door into it.
        let at: Vec<(i32, i32)> = (0..g.map.width * g.map.height)
            .map(|i| (i % g.map.width, i / g.map.width))
            .filter(|t| {
                g.map.is_walkable(t.0, t.1)
                    && g.room_at(*t).is_none()
                    && g.rooms[room].distance_to(*t) == 1
                    && g.actor_at(*t).is_none()
            })
            .collect();
        if at.is_empty() {
            continue;
        }
        g.actors[0].pos = at[rng.index(at.len())];
        g.update_fov();
        let group: Vec<u32> = g.actors.iter().filter(|a| a.mind.room == Some(room)).map(|a| a.id).collect();
        let worth = |g: &Game| g.actors.iter().skip(1).map(|a| a.points).sum::<f32>();
        let (all, before) = (g.actors.len(), worth(&g));
        let (mut turns, mut quiet) = (0, 0);
        while g.state == RunState::Playing && turns < MAX_TURNS && !(guardian && g.seals() == 0) {
            let after: Vec<u32> =
                g.actors.iter().skip(1).filter(|a| a.mind.target == Some(g.player().id)).map(|a| a.id).collect();
            let near = |g: &Game, ids: &[u32]| {
                let me = g.player().pos;
                ids.iter()
                    .filter_map(|id| g.actor(*id))
                    .map(|a| (distance(me, a.pos), a.body.parts.iter().map(|p| p.hp).sum::<i32>(), a.pos))
                    .min()
            };
            // Whoever is after you first, else the room's own.
            let goal = near(&g, &after).or_else(|| near(&g, &group));
            let Some((gap, _, to)) = goal else { break };
            let shot =
                after.iter().filter_map(|id| g.actor(*id)).any(|f| g.enemy_ranged(f).iter().any(|r| r.can_hit_now));
            let me = g.player().pos;
            let action = if g.player().swallowed() || gap == 1 {
                if g.player().swallowed() {
                    Action::Move(1, 0)
                } else {
                    Action::Move(to.0 - me.0, to.1 - me.1)
                }
            } else if !after.is_empty() && !shot && quiet < CAREFUL_WAITS {
                quiet += 1;
                Action::Wait
            } else {
                quiet = 0;
                g.path(me, to)
                    .and_then(|p| p.first().copied())
                    .map_or(Action::Wait, |s| Action::Move(s.0 - me.0, s.1 - me.1))
            };
            if !g.player_act(action) && !g.player_act(Action::Wait) {
                break;
            }
            turns += 1;
        }
        out.push((
            g.state == RunState::Dead,
            all.saturating_sub(g.actors.len()) as u32,
            (before - worth(&g)).max(0.0),
            turns,
        ));
    }
    out
}

/// Floors of types and guards per floor in `sim_special_rooms`, and fights
/// per type.
pub(super) const SPECIAL_FLOORS: usize = 120;
pub(super) const SPECIAL_GUARDS: usize = 200;
pub(super) const SPECIAL_SEEDS: u64 = 15;

/// The sim player's losses against special rooms, on floors 1 to 4
/// (`SIM_FLOORS`), next to a normal room of a low type, all fought from the
/// corridor (docs/balance/special-rooms.md).
#[test]
#[ignore]
pub(super) fn sim_special_rooms() {
    use crate::game::special_rooms::{guard_budget, NEST_BUDGET_MULT};
    println!(
        "| floor | normal room | nest | mean nest | vault guard | at the loner's budget |\n|---|---|---|---|---|---|"
    );
    for depth in sim_depths("1,2,3,4") {
        // Floor 1 is Halls; below, the themes in turn.
        let rolls: Vec<FloorRoll> = (0..SPECIAL_FLOORS)
            .map(|i| {
                let theme = if depth == 1 { Theme::Halls } else { Theme::ALL[i % Theme::ALL.len()] };
                let mut rng = roll_rng(i, depth as u64);
                let kinds = floors::roll_kinds(theme, depth, &mut rng);
                let guardian = floors::roll_guardian(theme, &kinds, depth, &mut rng);
                FloorRoll { kinds, guardian }
            })
            .collect();
        let lows = || rolls.iter().flat_map(|f| f.kinds.iter().filter(|k| k.role == Role::Low));
        let rooms = |mult: f32| -> Vec<Bout> {
            lows()
                .map(|k| {
                    Bout::Room(k, floors::room_copies(floors::room_budget(depth) * mult, k.points), Entry::Corridor)
                })
                .collect()
        };
        let guards = |budget: f32| -> Vec<Kind> {
            let one = |i| {
                mutate::make_kind_with(
                    Role::Guard,
                    budget,
                    1.0,
                    false,
                    &[],
                    Home::Anyone,
                    &mut roll_rng(i, 77 ^ depth as u64),
                )
            };
            (0..SPECIAL_GUARDS).map(one).collect()
        };
        let loss = |bouts: &[Bout]| {
            let t = pooled(&run_bouts(bouts, depth, SPECIAL_SEEDS).iter().collect::<Vec<_>>());
            format!("{:.1}%", t.pct(t.losses))
        };
        let single =
            |kinds: &[Kind]| loss(&kinds.iter().map(|k| Bout::Room(k, 1, Entry::Corridor)).collect::<Vec<_>>());
        let nest = rooms(NEST_BUDGET_MULT);
        let size = mean(nest.iter().map(|b| if let Bout::Room(_, n, _) = b { *n as f64 } else { 0.0 }));
        let (guard, loner) = (guards(guard_budget(depth)), guards(floors::budgets(depth).2));
        println!(
            "| {depth} | {} | {} | {size:.1} | {} | {} |",
            loss(&rooms(1.0)),
            loss(&nest),
            single(&guard),
            single(&loner)
        );
    }
}

// ---- The budget search ----

/// Types per budget tried, and fights per type, in the search.
pub(super) const SEARCH_TYPES: usize = 200;
pub(super) const SEARCH_SEEDS: u64 = 20;
/// Floors of types per guardian budget tried in the search.
pub(super) const SEARCH_FLOORS: usize = 300;
/// Budgets move in steps of half a point (Chig).
pub(super) const BUDGET_STEP: f32 = 0.5;

/// The sim player's judged win % against single copies of types made by
/// `make_kind` for one role and budget.
pub(super) fn role_win(role: Role, budget: f32, depth: u32) -> f64 {
    judged(&role_tally(role, budget, depth))
}

/// What share of those fights the sim player loses, in %.
pub(super) fn role_loss(role: Role, budget: f32, depth: u32) -> f64 {
    let t = role_tally(role, budget, depth);
    t.pct(t.losses)
}

pub(super) fn role_tally(role: Role, budget: f32, depth: u32) -> Tally {
    let kinds: Vec<Kind> = (0..SEARCH_TYPES)
        .map(|i| {
            let mut rng = roll_rng(i, ((role as u64) << 8) ^ depth as u64);
            let smart = role == Role::Loner && depth >= floors::SMART_LONER_DEPTH;
            mutate::make_kind_with(role, budget, 1.0, smart, &[], Home::Anyone, &mut rng)
        })
        .collect();
    let bouts: Vec<Bout> = kinds.iter().map(Bout::Duel).collect();
    let runs = run_bouts(&bouts, depth, SEARCH_SEEDS);
    pooled(&runs.iter().collect::<Vec<_>>())
}

/// The judged win % against the guardian encounter (from the corridor), all
/// floors, and mutants and swarms apart.
pub(super) fn guardian_win(budgets: (f32, f32, f32), guardian_budget: (f32, f32), depth: u32) -> (f64, f64, f64) {
    let rolls = roll_floors(budgets, guardian_budget, Theme::Halls, depth, SEARCH_FLOORS);
    let bouts: Vec<Bout> = rolls.iter().map(|f| Bout::Guardian(&f.guardian, Entry::Corridor, false)).collect();
    let runs = run_bouts(&bouts, depth, SEARCH_SEEDS);
    let all: Vec<&Run> = runs.iter().collect();
    let win = |swarm: bool| judged(&pooled(&guardian_runs(&all, &rolls, swarm)));
    (judged(&pooled(&all)), win(false), win(true))
}

pub(super) fn steps(from: f32, to: f32) -> Vec<f32> {
    (0..).map(|i| from + i as f32 * BUDGET_STEP).take_while(|b| *b <= to + 0.01).collect()
}

pub(super) fn mid(band: (f64, f64)) -> f64 {
    (band.0 + band.1) / 2.0
}

/// The budget at or above `floor` whose win % is nearest the middle of
/// the band (in the band if any is).
pub(super) fn nearest_mid(curve: &[(f32, f64)], band: (f64, f64), floor: f32) -> (f32, f64) {
    let off = |w: f64| (w - mid(band)).abs();
    *curve.iter().filter(|(b, _)| *b >= floor).min_by(|a, b| off(a.1).total_cmp(&off(b.1))).expect("a budget")
}

/// The search behind `FLOOR_BUDGETS`. For each floor: the win % of every
/// role over a range of budgets (a role's types depend on its budget
/// alone); the low and medium budgets nearest the middle of their bands;
/// then the guardian at 2x every loner budget that keeps the loner in band,
/// to find a loner budget that suits both; and last what other guardian
/// multipliers would do. Floor 2 never goes below floor 1.
#[test]
#[ignore]
pub(super) fn sim_floor_search() {
    println!("\n## Floor budget search ({SEARCH_TYPES} types x {SEARCH_SEEDS} fights per budget; guardian: {SEARCH_FLOORS} floors x {SEARCH_SEEDS} fights)");
    let mut floor_below = (0.0f32, 0.0f32, 0.0f32);
    for depth in [1u32, 2] {
        println!("\n### Floor {depth}: win % (judged) by budget\n");
        let mut picks = Vec::new();
        let mut loner_curve = Vec::new();
        for (role, band, range, floor) in [
            (Role::Low, BAND_LOW, steps(2.0, 10.0), floor_below.0),
            (Role::Medium, BAND_MEDIUM, steps(4.0, 16.0), floor_below.1),
            (Role::Loner, BAND_LONER, steps(6.0, 30.0), floor_below.2),
        ] {
            let curve: Vec<(f32, f64)> = range.iter().map(|b| (*b, role_win(role, *b, depth))).collect();
            let cells: Vec<String> =
                curve.iter().map(|(b, w)| format!("{b}: {w:.1}{}", if in_band(*w, band) { "" } else { "*" })).collect();
            println!("- {role:?} (target {:.0}-{:.0}, * = outside): {}", band.0, band.1, cells.join(", "));
            let pick = nearest_mid(&curve, band, floor);
            println!(
                "  nearest the middle of the band, at or above floor {}'s {floor}: {} ({:.1}%)",
                depth - 1,
                pick.0,
                pick.1
            );
            picks.push(pick.0);
            if role == Role::Loner {
                loner_curve = curve;
            }
        }
        let (low, medium) = (picks[0], picks[1]);
        // The search that found `FLOOR_BUDGETS` tied the guardian to 2x the
        // loner; `sim_guardian_search` sets the guardian budgets now.
        let mult = 2.0f32;
        println!("\nGuardian at {mult}x the loner budget, with low {low} and medium {medium}:\n");
        println!("| loner budget | loner win % | guardian budget | guardian win % | mutant | swarm | both in band |");
        println!("|---|---|---|---|---|---|---|");
        let mut both: Vec<(f32, f64)> = Vec::new();
        let mut tried: Vec<(f32, f64, f64)> = Vec::new();
        for (loner, lw) in loner_curve.iter().filter(|(b, w)| *b >= floor_below.2 && in_band(*w, BAND_LONER)) {
            let (all, mutant, swarm) = guardian_win((low, medium, *loner), (loner * mult, loner * mult), depth);
            let ok = in_band(all, BAND_GUARDIAN);
            println!(
                "| {loner} | {lw:.1} | {} | {all:.1} | {mutant:.1} | {swarm:.1} | {} |",
                loner * mult,
                if ok { "yes" } else { "no" }
            );
            if ok {
                both.push((*loner, *lw));
            }
            tried.push((*loner, *lw, all));
        }
        // A loner budget that suits both, nearest the middle of the
        // loner's band; failing that, the one whose guardian is nearest its
        // own band.
        let loner = if both.is_empty() {
            let off = |w: f64| (w - mid(BAND_GUARDIAN)).abs();
            tried.iter().min_by(|a, b| off(a.2).total_cmp(&off(b.2))).map_or(picks[2], |t| t.0)
        } else {
            nearest_mid(&both, BAND_LONER, 0.0).0
        };
        println!("\nSuggested for floor {depth}: low {low}, medium {medium}, loner {loner}, guardian {}", loner * mult);
        println!("\nOther guardian multipliers at loner {loner}:\n");
        println!("| multiplier | guardian budget | guardian win % | mutant | swarm |");
        println!("|---|---|---|---|---|");
        for mult in [1.0f32, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
            let (all, mutant, swarm) = guardian_win((low, medium, loner), (loner * mult, loner * mult), depth);
            println!("| {mult} | {} | {all:.1} | {mutant:.1} | {swarm:.1} |", loner * mult);
        }
        floor_below = (low, medium, loner);
    }
}

// ---- Floors 2 and 3 easier by a share (Chig, 2026-12-21) ----

/// What the sim player lost, in % of fights, on a floor of 0.4.6, by
/// encounter, and the share of it to aim for (floor 2 25% easier, floor 3
/// 12%): the targets of `sim_easier_search`.
pub(super) struct Easier {
    pub(super) depth: u32,
    pub(super) share: f64,
    pub(super) low: f64,
    pub(super) medium: f64,
    pub(super) loner: f64,
    pub(super) mutant: f64,
    pub(super) swarm: f64,
}

/// From `sim_floors` on 0.4.6 (docs/balance/floor-budgets.md).
pub(super) const EASIER: [Easier; 2] = [
    Easier { depth: 2, share: 0.75, low: 1.3, medium: 10.6, loner: 31.9, mutant: 59.2, swarm: 61.6 },
    Easier { depth: 3, share: 0.88, low: 4.2, medium: 21.1, loner: 51.2, mutant: 77.6, swarm: 69.0 },
];

/// The search behind floors 2 and 3 of `FLOOR_BUDGETS` and `GUARDIAN_BUDGETS`:
/// for each encounter, the loss % by budget and the budget whose losses are
/// nearest its target (`SIM_FLOORS=3` for one floor). Guardians are searched at the picks just found.
#[test]
#[ignore]
pub(super) fn sim_easier_search() {
    let pick = |what: &str, target: f64, curve: Vec<(f32, f64)>| -> f32 {
        let cells: Vec<String> = curve.iter().map(|(b, l)| format!("{b}: {l:.1}")).collect();
        let best = curve.iter().min_by(|a, b| (a.1 - target).abs().total_cmp(&(b.1 - target).abs())).expect("a budget");
        println!("- {what} (target {target:.1}): {}\n  nearest: {} ({:.1})", cells.join(", "), best.0, best.1);
        best.0
    };
    let picked = sim_depths("2,3");
    for e in EASIER.iter().filter(|e| picked.contains(&e.depth)) {
        println!("\n### Floor {}: loss % by budget, aiming at {} x 0.4.6's\n", e.depth, e.share);
        let old = floors::FLOOR_GROWTH_BASE;
        let grow = 1.0 + floors::BUDGET_GROWTH * (e.depth - 2) as f32;
        let role = |what: &str, role: Role, was: f64, old: f32| {
            let top = (old * grow * 2.0).round() / 2.0;
            pick(
                what,
                was * e.share,
                steps(top - 4.0, top + 2.0).into_iter().map(|b| (b, role_loss(role, b, e.depth))).collect(),
            )
        };
        let b = (
            role("low", Role::Low, e.low, old.0),
            role("medium", Role::Medium, e.medium, old.1),
            role("loner", Role::Loner, e.loner, old.2),
        );
        for (what, was, old, step, swarm) in [
            ("mutant", e.mutant, floors::GUARDIAN_GROWTH_BASE.0, 1.0, false),
            ("swarm", e.swarm, floors::GUARDIAN_GROWTH_BASE.1, 3.0, true),
        ] {
            let top = (old * grow).round();
            let curve = (-5..=2)
                .map(|i| top + step * i as f32)
                .map(|x| (x, guardian_kind_loss(b, x, swarm, e.depth)))
                .collect();
            pick(what, was * e.share, curve);
        }
    }
}

// ---- Guardian budgets, mutant and swarm apart ----

/// The judged win % against one kind of guardian on `SEARCH_FLOORS` floors of
/// types: every floor's guardian forced to a mutant (or a swarm) of a main
/// type picked as `roll_guardian` picks it, on `budget`.
pub(super) fn guardian_kind_win(budgets: (f32, f32, f32), budget: f32, swarm: bool, depth: u32) -> (f64, f64) {
    let (t, size) = guardian_kind_tally(budgets, budget, swarm, depth);
    (judged(&t), size)
}

/// What share of those fights the sim player loses, in %.
pub(super) fn guardian_kind_loss(budgets: (f32, f32, f32), budget: f32, swarm: bool, depth: u32) -> f64 {
    let (t, _) = guardian_kind_tally(budgets, budget, swarm, depth);
    t.pct(t.losses)
}

pub(super) fn guardian_kind_tally(budgets: (f32, f32, f32), budget: f32, swarm: bool, depth: u32) -> (Tally, f64) {
    let plans: Vec<GuardianPlan> = (0..SEARCH_FLOORS)
        .map(|i| {
            let mut rng = roll_rng(i, depth as u64);
            let kinds = floors::roll_kinds_with(budgets, Theme::Halls, depth, &mut rng);
            let main: Vec<&Kind> = kinds.iter().filter(|k| k.role.is_main()).collect();
            let base = main[rng.index(main.len())];
            if swarm {
                floors::swarm_guardian(base, budget)
            } else {
                floors::mutant_guardian(base, budget, depth, &mut rng)
            }
        })
        .collect();
    let bouts: Vec<Bout> = plans.iter().map(|p| Bout::Guardian(p, Entry::Corridor, false)).collect();
    let runs = run_bouts(&bouts, depth, SEARCH_SEEDS);
    let size = plans.iter().map(|p| guardian_parts(p).1 as f64).sum::<f64>() / plans.len() as f64;
    (pooled(&runs.iter().collect::<Vec<_>>()), size)
}

/// The search behind `MUTANT_GUARDIAN_MULT` and `SWARM_GUARDIAN_MULT`: on floors
/// 1 and 2 at `FLOOR_BUDGETS`, the win % against mutant guardians and
/// against swarms over a range of multipliers of the loner budget.
#[test]
#[ignore]
pub(super) fn sim_guardian_search() {
    println!(
        "\n## Guardian budget search ({SEARCH_FLOORS} floors x {SEARCH_SEEDS} fights per multiplier, from the corridor)"
    );
    for depth in [1u32, 2] {
        let b = floors::budgets(depth);
        println!("\n### Floor {depth}: low {}, medium {}, loner {}\n", b.0, b.1, b.2);
        println!("Mutant (target: the middle of the guardian band, {:.1}%):\n", mid(BAND_GUARDIAN));
        println!("| multiplier | budget | mutant win % |");
        println!("|---|---|---|");
        for mult in [1.0f32, 1.125, 1.25, 1.375, 1.5, 1.625, 1.75, 2.0] {
            let (m, _) = guardian_kind_win(b, b.2 * mult, false, depth);
            println!("| {mult} | {} | {m:.1} |", b.2 * mult);
        }
        println!("\nSwarm:\n");
        println!("| multiplier | budget | swarm win % | swarm size |");
        println!("|---|---|---|---|");
        for mult in [2.0f32, 2.5, 3.0, 3.25, 3.5, 3.75, 4.0, 4.5] {
            let (s, n) = guardian_kind_win(b, b.2 * mult, true, depth);
            println!("| {mult} | {} | {s:.1} | {n:.1} |", b.2 * mult);
        }
    }
}
