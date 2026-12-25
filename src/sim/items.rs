//! Potions, items and organs in the balance sim: what carrying, wearing or
//! using one is worth to the sim player in a floor's harder fights.
//!
//! Every arm plays the same fights: the medium and loner types of rolled
//! floors 1 to 3 (`Pool`), one at a time, 5 tiles off, with the creature's
//! real mind. An arm changes one thing, and is reported as win % against
//! the bare arm on the same seeds, with twice the standard error of that
//! difference, and as plain points: how many 1 point extras on the player
//! shift the odds as much (`Yard`).
//!
//! Run with: `cargo test --release sim_potions -- --ignored --nocapture`
//! (or another `sim_*` below).
//! `SIM_KINDS` sets the types per floor and role, `SIM_SEEDS` the fights
//! against each, `SIM_ROWS` the potions, items, affixes or organs measured.

use super::*;
use crate::consumables::{potency, Consumable, OrganTrait, PotionKind};
use crate::element::Element;
use crate::game::{ConsumableSource, Shot, Thing};
use crate::item_roll::{self, Affix, AffixRoll, Make, Material, Roll};
use crate::items::{self, Gear, GearDef};
use crate::test_util::organ_with;

/// The floors whose types are fought.
const DEPTHS: [u32; 3] = [1, 2, 3];
/// Mending is drunk once a part is missing at least half its HP and this
/// many points.
const MEND_AT: i32 = 4;
/// Turns a potion's status is given to wear off when nothing is near.
const QUIET_TURNS: usize = 40;

struct Pool {
    /// (depth, type), the same number of each floor and role.
    kinds: Vec<(u32, Kind)>,
    seeds: u64,
}

impl Pool {
    fn new() -> Pool {
        Pool::of(pt_env("SIM_KINDS", 100), pt_env("SIM_SEEDS", 8))
    }

    fn of(per_role: usize, seeds: u64) -> Pool {
        let mut kinds = Vec::new();
        for depth in DEPTHS {
            let rolls =
                roll_floors(floors::budgets(depth), floors::guardian_budgets(depth), Theme::Halls, depth, per_role);
            for role in [Role::Medium, Role::Loner] {
                kinds.extend(
                    rolls.iter().filter_map(|f| f.kinds.iter().find(|k| k.role == role)).map(|k| (depth, k.clone())),
                );
            }
        }
        Pool { kinds, seeds }
    }

    /// Every fight's score (1 win, 0.5 draw, 0 loss), in a fixed order.
    fn play(&self, arm: &Arm) -> Vec<f64> {
        self.outcomes(arm, |o, _| match o.result {
            Result::Win => 1.0,
            Result::Draw => 0.5,
            Result::Loss => 0.0,
        })
    }

    fn outcomes<T: Send>(&self, arm: &Arm, look: impl Fn(&Outcome, &Game) -> T + Sync) -> Vec<T> {
        par_map(&self.kinds, |i, (depth, kind)| {
            (0..self.seeds)
                .map(|s| {
                    let seed = i as u64 * 1009 + s;
                    let mut game = floor_arena(seed, Theme::Halls, *depth);
                    game.depth = *depth;
                    game.enemy_gear_chance = 0;
                    game.actors[0].pos = (FAR_PLAYER_X, FAR_ROW);
                    game.floor_gear.clear();
                    let enemy = game.spawn_kind(kind, (FAR_PLAYER_X + FAR_TILES, FAR_ROW), None);
                    let plan = arm(&mut Setup { game: &mut game, enemy, seed, kinds: &self.kinds });
                    let (o, game) = play(game, enemy, plan);
                    look(&o, &game)
                })
                .collect::<Vec<T>>()
        })
        .into_iter()
        .flatten()
        .collect()
    }
}

/// A fight about to start, for an arm to change.
struct Setup<'a> {
    game: &'a mut Game,
    enemy: u32,
    seed: u64,
    kinds: &'a [(u32, Kind)],
}

impl Setup<'_> {
    /// A random stream of its own, so the game's dice stay as they were.
    fn rng(&self) -> Rng {
        Rng::new(self.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x17E5)
    }

    fn torso(&self) -> PartId {
        self.game.player().body.parts.iter().find(|p| p.category() == Category::Structural).expect("a human torso").id
    }

    /// Grow `k` plain 1 point extras on the actor at `idx`.
    fn basket(&mut self, idx: usize, k: usize) {
        for def in pt_basket_pick(self.seed, k) {
            let id = self.game.ids().next();
            let b = &mut self.game.actors[idx].body;
            let holder =
                b.parts.iter().find(|p| p.category() == Category::Structural).or(b.parts.first()).map(|p| p.id);
            b.add(body::Part::new(id, def, LimbPos::Lower), holder);
        }
    }

    /// Hold, wear or pack a piece of gear, wherever it first fits.
    /// A launcher comes loaded. False if the player can't use it.
    fn equip(&mut self, def: &'static GearDef, roll: Roll) -> bool {
        let id = self.game.ids().next();
        let mut g = Gear::rolled(id, def, roll);
        if let Some(l) = g.launcher() {
            let ammo = items::ALL_GEAR.iter().find(|d| d.ammo.is_some_and(|a| a.kind == l.ammo)).expect("ammo for it");
            g.loaded = Some(Box::new(Gear::new(self.game.ids().next(), ammo)));
        }
        let b = &mut self.game.actors[0].body;
        if g.def.holdable() {
            let Some(hand) = b.hands().into_iter().find(|h| b.hands_for(*h, g.size()).is_ok()) else { return false };
            return b.hold(hand, g).is_ok();
        }
        if g.armour().is_some() {
            let Some(part) = b.parts.iter().map(|p| p.id).find(|p| b.can_wear_free(*p, &g)) else { return false };
            return b.wear(part, g).is_ok();
        }
        self.game.gear.push(g);
        true
    }
}

/// When the player uses what they carry.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Potions {
    /// They know every kind: good ones drunk when they help, bad ones thrown.
    Known,
    /// Unknown, drunk before the fight.
    Drink,
    /// Unknown, thrown as soon as it can hit.
    Throw,
    /// Unknown, kept until the head or torso is under half HP, then drunk.
    LastResort,
}

type Arm<'a> = dyn Fn(&mut Setup) -> Potions + Sync + 'a;

fn hurt(game: &Game, vital: bool) -> bool {
    let vitals = |p: &body::Part| !vital || matches!(p.category(), Category::Head | Category::Structural);
    game.player().body.parts.iter().any(|p| vitals(p) && p.hp * 2 <= p.max_hp() && p.max_hp() - p.hp >= MEND_AT)
}

/// Whether the player drinks the potion now.
fn wants(game: &Game, kind: PotionKind, plan: Potions) -> bool {
    match plan {
        Potions::Drink => true,
        Potions::Throw => false,
        Potions::LastResort => hurt(game, true),
        Potions::Known => match kind {
            PotionKind::Mending => hurt(game, false),
            PotionKind::Clarity => game.player().status.list.iter().any(|s| s.kind.harmful()),
            k => k.good(),
        },
    }
}

/// What the player does before thinking about melee: drink, throw a
/// potion, shoot or throw a weapon meant for it, reload.
fn use_kit(game: &Game, enemy: u32, plan: Potions) -> Option<Action> {
    let gap = distance(game.player().pos, game.actor(enemy)?.pos);
    let potion = |c: &Consumable| match c.item {
        crate::consumables::Item::Potion(k) => Some(k),
        _ => None,
    };
    if let Some(i) = game.consumables.iter().position(|c| potion(c).is_some_and(|k| wants(game, k, plan))) {
        return Some(Action::Use { source: ConsumableSource::Inventory(i), part: None });
    }
    let mut best: Option<(f64, Action)> = None;
    for o in game.shot_options() {
        let bottle = match o.shot {
            Shot::Throw(Thing::Consumable(ConsumableSource::Inventory(i))) => {
                let Some(k) = potion(&game.consumables[i]) else { continue };
                let throw = match plan {
                    Potions::Known => !k.good() && (gap > crate::consumables::GAS_RADIUS || !k.gas()),
                    p => p == Potions::Throw,
                };
                if !throw {
                    continue;
                }
                true
            }
            Shot::Throw(Thing::Gear(_)) | Shot::Fire(_) if gap > 1 => false,
            _ => continue,
        };
        let Ok(chance) = game.shot_chance(&o.attack, enemy) else { continue };
        let worth = chance as f64 * if bottle { 100.0 } else { 1.0 + (o.attack.damage.0 + o.attack.damage.1) as f64 };
        if chance > 0 && best.as_ref().is_none_or(|b| worth > b.0) {
            best = Some((worth, Action::Shoot { shot: o.shot, target: enemy }));
        }
    }
    if best.is_none() && gap > 1 && game.reload_names().is_some() {
        return Some(Action::Reload);
    }
    best.map(|b| b.1)
}

/// `fight` with `Style::Careful`, by a player who uses their kit first.
fn play(mut game: Game, enemy: u32, plan: Potions) -> (Outcome, Game) {
    let start_parts = game.player().body.parts.len();
    let (mut turns, mut waits) = (0, 0);
    let mut last_gap = i32::MAX;
    let result = loop {
        if game.state == RunState::Dead {
            break Result::Loss;
        }
        let Some(foe) = game.actor(enemy) else { break Result::Win };
        if turns >= MAX_TURNS {
            break Result::Draw;
        }
        let (me, there) = (game.player().pos, foe.pos);
        let inside = game.player().swallowed();
        let gap = distance(me, there);
        let coming = gap < last_gap || foe.mind.target == Some(game.player().id) || foe.turns == 0;
        if gap < last_gap {
            waits = 0;
        }
        last_gap = gap;
        if !inside {
            if let Some(a) = use_kit(&game, enemy, plan) {
                if game.player_act(a) {
                    turns += 1;
                    continue;
                }
            }
        }
        let Some(foe) = game.actor(enemy) else { break Result::Win };
        let shot_ready = || game.enemy_ranged(foe).iter().any(|r| r.can_hit_now);
        let action = if inside {
            Action::Move(1, 0)
        } else if gap == 1 {
            Action::Move(there.0 - me.0, there.1 - me.1)
        } else if foe.swallowed() || (coming && waits < CAREFUL_WAITS && !shot_ready()) {
            waits += 1;
            Action::Wait
        } else {
            waits = 0;
            match game.path(me, there).and_then(|p| p.first().copied()) {
                Some(step) => Action::Move(step.0 - me.0, step.1 - me.1),
                None => break Result::Draw,
            }
        };
        if !game.player_act(action) {
            break Result::Draw;
        }
        turns += 1;
    };
    (outcome(&game, result, turns, start_parts), game)
}

fn pct(scores: &[f64]) -> f64 {
    100.0 * mean(scores.iter().copied())
}

/// The bare arm, and what a plain point on the player is worth against it.
struct Yard {
    bare: Vec<f64>,
    slope: f64,
}

impl Yard {
    /// Up to 4 plain points on the player.
    fn new(pool: &Pool) -> Yard {
        let levels: Vec<Vec<f64>> = (0..=4)
            .map(|k| {
                pool.play(&move |s: &mut Setup| {
                    s.basket(0, k);
                    Potions::Known
                })
            })
            .collect();
        let wins: Vec<f64> = levels.iter().map(|l| pct(l)).collect();
        // The player gains from each point, so the slope is upward.
        let slope = -PtYardstick::new(&wins).slope();
        println!("\n{} fights an arm. Win % with 0 to 4 plain points on the player: {wins:.1?}; {slope:.3} log-odds a point.", levels[0].len());
        Yard { bare: levels.into_iter().next().expect("level 0"), slope }
    }

    fn header(&self) {
        println!("\n| arm | win % | change | +/- | points | priced |\n|---|---|---|---|---|---|");
    }

    fn row(&self, name: &str, scores: &[f64], priced: Option<f64>) {
        println!("{}", self.line(name, scores, priced));
    }

    fn line(&self, name: &str, scores: &[f64], priced: Option<f64>) -> String {
        let (change, err) = shift(&self.bare, scores);
        let points = (pt_logit(pct(scores)) - pt_logit(pct(&self.bare))) / self.slope;
        let priced = priced.map_or(String::new(), |p| format!("{p:.1}"));
        format!("| {name} | {:.1} | {change:+.1} | {err:.1} | {points:+.1} | {priced} |", pct(scores))
    }
}

/// The mean change in win % from `bare` to `arm` on the same fights, and
/// twice its standard error.
fn shift(bare: &[f64], arm: &[f64]) -> (f64, f64) {
    let d: Vec<f64> = bare.iter().zip(arm).map(|(b, a)| 100.0 * (a - b)).collect();
    let m = mean(d.iter().copied());
    let var = mean(d.iter().map(|x| (x - m).powi(2)));
    (m, 2.0 * (var / d.len() as f64).sqrt())
}

fn carry(s: &mut Setup, kinds: &[PotionKind], p: i32) {
    s.game.consumables = kinds.iter().map(|k| Consumable::potion(*k, p)).collect();
}

/// Two random potions, as the floor rolls them, then every kind alone.
#[test]
#[ignore]
fn sim_potions() {
    let pool = Pool::new();
    let yard = Yard::new(&pool);
    let all = PotionKind::all();
    yard.header();
    for (name, plan) in [
        ("2 random, known", Potions::Known),
        ("2 random, unknown, drunk first", Potions::Drink),
        ("2 random, unknown, thrown", Potions::Throw),
        ("2 random, unknown, drunk when dying", Potions::LastResort),
    ] {
        let scores = pool.play(&|s: &mut Setup| {
            let mut rng = s.rng();
            let two = [all[rng.index(all.len())], all[rng.index(all.len())]];
            carry(s, &two, potency(s.game.depth));
            plan
        });
        yard.row(name, &scores, None);
    }
    for p in [1, 2] {
        for kind in all.iter().filter(|k| wanted(&k.name())) {
            let scores = pool.play(&|s: &mut Setup| {
                carry(s, &[*kind], p);
                Potions::Known
            });
            yard.row(&format!("{} P{p}", kind.name()), &scores, None);
        }
    }
}

/// Unknown potions drunk to learn them with nothing near, and floors that
/// roll good kinds more often than bad ones.
#[test]
#[ignore]
fn sim_potion_luck() {
    let pool = Pool::new();
    let yard = Yard::new(&pool);
    let all = PotionKind::all();
    yard.header();
    for good in [1, 2, 3] {
        let bag: Vec<PotionKind> = all.iter().flat_map(|k| vec![*k; if k.good() { good } else { 1 }]).collect();
        let two = |s: &mut Setup| {
            let mut rng = s.rng();
            let two = [bag[rng.index(bag.len())], bag[rng.index(bag.len())]];
            carry(s, &two, potency(s.game.depth));
        };
        for (name, plan) in
            [("known", Potions::Known), ("unknown, drunk first", Potions::Drink), ("unknown, thrown", Potions::Throw)]
        {
            let scores = pool.play(&|s: &mut Setup| {
                two(s);
                plan
            });
            yard.row(&format!("2 random, good kinds x{good}, {name}"), &scores, None);
        }
    }
    // One alone, drunk before anything is near, slept off and healed with
    // mulch, as a player would: only what lasts counts.
    for kind in std::iter::once(None).chain(all.iter().copied().filter(|k| wanted(&k.name())).map(Some)) {
        let bill = std::sync::Mutex::new(Vec::new());
        let scores = pool.play(&|s: &mut Setup| {
            let foe = s.game.actors.remove(1);
            if let Some(kind) = kind {
                s.game.drink(0, Consumable::potion(kind, potency(s.game.depth)));
            }
            for _ in 0..QUIET_TURNS {
                s.game.player_act(Action::Wait);
                // The arena sends in someone new; nobody comes here.
                s.game.actors.truncate(1);
            }
            bill.lock().expect("no panic").push(s.game.heal_all_cost_now() as f64);
            for p in s.game.actors[0].body.parts.iter_mut() {
                p.hp = p.max_hp();
            }
            s.game.actors[0].pos = (FAR_PLAYER_X, FAR_ROW);
            s.game.actors.push(foe);
            Potions::Known
        });
        let bill = mean(bill.lock().expect("no panic").iter().copied());
        yard.row(
            &format!(
                "{}, drunk with nothing near, healed for {bill:.0} mulch",
                kind.map_or("nothing".into(), PotionKind::name)
            ),
            &scores,
            None,
        );
    }
}

/// The good statuses by the drinker's affinity: a human, and one
/// whose parts are all of the tonic's element.
#[test]
#[ignore]
fn sim_tonics() {
    let pool = Pool::new();
    println!("\n| tonic | body | bare win % | with it | change | +/- |\n|---|---|---|---|---|---|");
    for e in Element::ALL {
        for (label, of) in [("neutral", None), ("own element", Some(e))] {
            let dress = |s: &mut Setup, drink: bool| {
                if let Some(of) = of {
                    for p in s.game.actors[0].body.parts.iter_mut() {
                        p.def = body::elemented(p.def, of);
                    }
                }
                if drink {
                    carry(s, &[PotionKind::Tonic(e)], 1);
                }
                Potions::Known
            };
            let bare = pool.play(&|s: &mut Setup| dress(s, false));
            let with = pool.play(&|s: &mut Setup| dress(s, true));
            let (d, err) = shift(&bare, &with);
            println!("| {} | {label} | {:.1} | {:.1} | {d:+.1} | {err:.1} |", e.name(), pct(&bare), pct(&with));
        }
    }
}

fn plain_points(def: &'static GearDef, roll: &Roll) -> f64 {
    Gear::rolled(1, def, roll.clone()).points() as f64
}

/// Every base with no material or affix, in the player's hands or on them.
#[test]
#[ignore]
fn sim_gear() {
    let pool = Pool::new();
    let yard = Yard::new(&pool);
    yard.header();
    for def in items::ALL_GEAR.iter().filter(|d| d.rolled && wanted(d.name)) {
        let mut human = floor_arena(1, Theme::Halls, 1);
        if !(Setup { game: &mut human, enemy: 0, seed: 1, kinds: &[] }).equip(def, Roll::default()) {
            println!("| {} | a human can't use it | | | | {:.1} |", def.name, plain_points(def, &Roll::default()));
            continue;
        }
        let scores = pool.play(&|s: &mut Setup| {
            s.equip(def, Roll::default());
            Potions::Known
        });
        yard.row(def.name, &scores, Some(plain_points(def, &Roll::default())));
    }
}

/// Whether the row `name` is measured: `SIM_ROWS` (names, by comma) limits
/// the potion, gear, affix and organ sims to rows it names. Empty means all.
fn wanted(name: &str) -> bool {
    let rows = env_list("SIM_ROWS");
    rows.is_empty() || rows.iter().any(|r| r == name)
}

/// Materials and affixes, each against the same plain item. Floor `SIM_P`
/// (default 1) sets their power.
#[test]
#[ignore]
fn sim_affixes() {
    let pool = Pool::new();
    let floor: u32 = pt_env("SIM_P", 1);
    let yard = Yard::new(&pool);
    let hosts: [&'static GearDef; 4] = [&items::SHORT_SWORD, &items::CUIRASS, &items::SHORTBOW, &items::JAVELIN];
    let picked = env_list("SIM_HOST");
    for host in hosts.into_iter().filter(|h| picked.is_empty() || picked.iter().any(|p| p == h.name)) {
        let arm = |roll: &Roll| {
            pool.play(&|s: &mut Setup| {
                s.equip(host, roll.clone());
                Potions::Known
            })
        };
        let bare = Yard { bare: arm(&Roll::default()), slope: yard.slope };
        println!("\n### {} at floor {floor}, against a plain one ({:.1}%)", host.name, pct(&bare.bare));
        bare.header();
        let base = plain_points(host, &Roll::default());
        for m in Material::WORKED.iter().chain(host.creature_materials).filter(|m| wanted(m.name())) {
            let make = if m.is_worked() { Make::Worked } else { Make::Creature };
            let roll = Roll { material: Some(*m), make, floor, ..Roll::default() };
            bare.row(m.name(), &arm(&roll), Some(plain_points(host, &roll) - base));
        }
        let mut affixes: Vec<Affix> = Affix::pool().into_iter().filter(|a| a.fits(host)).collect();
        affixes.extend(item_roll::present_families().into_iter().map(Affix::Bane).filter(|a| a.fits(host)));
        for a in affixes.into_iter().filter(|a| wanted(&format!("{a:?}"))) {
            let roll = Roll { floor, affixes: vec![AffixRoll { affix: a, downside: None }], ..Roll::default() };
            bare.row(&format!("{a:?}"), &arm(&roll), Some(plain_points(host, &roll) - base));
        }
    }
}

/// Gear as it is found: one random usable item of each quality off floors
/// 1, 4 and 7 (P 1 to 3) on the player; then every creature armed as a
/// spawn may be against none armed, with the points its gear adds.
#[test]
#[ignore]
fn sim_found_gear() {
    let pool = Pool::new();
    let yard = Yard::new(&pool);
    yard.header();
    for floor in [1, 4, 7] {
        for quality in 0..4usize {
            let scores = pool.play(&|s: &mut Setup| {
                let mut rng = s.rng();
                for _ in 0..50 {
                    let def = item_roll::random_base(&mut rng);
                    if !def.rolled {
                        continue;
                    }
                    let ctx = item_roll::RollCtx {
                        floor,
                        make: Make::Worked,
                        source: None,
                        families: item_roll::present_families(),
                        better: 3,
                    };
                    let mut roll = item_roll::roll_item(&mut rng, def, &ctx);
                    roll.affixes.truncate(quality);
                    if s.equip(def, roll) {
                        break;
                    }
                }
                Potions::Known
            });
            yard.row(&format!("floor {floor}, {}", item_roll::WORKED_QUALITY[quality]), &scores, None);
        }
    }
    println!("\nEnemies: gear on every creature that can use what it rolls.");
    for k in 0..=3 {
        let scores = pool.play(&|s: &mut Setup| {
            s.basket(1, k);
            Potions::Known
        });
        println!("{k} plain points on the creature: {:.1}%", pct(&scores));
    }
    println!("\n| depth of the items | armed | human win %, bare | with gear | change | +/- | mean gear points |\n|---|---|---|---|---|---|---|");
    for depth in [1, 4, 7] {
        let arm = |s: &mut Setup| {
            let (was, room) = (s.game.actors[1].pos, s.game.actors[1].mind.room);
            let kind = s
                .kinds
                .iter()
                .map(|k| &k.1)
                .find(|k| s.game.actors[1].species == Some(k.species) && s.game.actors[1].points == k.points);
            if let Some(kind) = kind {
                s.game.actors.truncate(1);
                s.game.enemy_gear_chance = 100;
                s.game.depth = depth;
                s.game.kinds = s.kinds.iter().skip((s.seed % 90) as usize).step_by(100).map(|k| k.1.clone()).collect();
                s.enemy = s.game.spawn_kind(kind, was, room);
            }
        };
        // A respawned creature has a new id, so these fights are set up here.
        let rows: Vec<Vec<(f64, f64)>> = par_map(&pool.kinds, |i, (d, kind)| {
            (0..pool.seeds)
                .map(|n| {
                    let seed = i as u64 * 1009 + n;
                    let mut game = floor_arena(seed, Theme::Halls, *d);
                    game.enemy_gear_chance = 0;
                    game.actors[0].pos = (FAR_PLAYER_X, FAR_ROW);
                    game.floor_gear.clear();
                    let first = game.spawn_kind(kind, (FAR_PLAYER_X + FAR_TILES, FAR_ROW), None);
                    let mut s = Setup { game: &mut game, enemy: first, seed, kinds: &pool.kinds };
                    arm(&mut s);
                    let enemy = s.enemy;
                    let pts = game.actors[1].body.gear_points() as f64
                        + game.actors[1].mind.pack.iter().map(|g| g.points() as f64).sum::<f64>();
                    let (o, _) = play(game, enemy, Potions::Known);
                    (
                        if o.result == Result::Win {
                            1.0
                        } else if o.result == Result::Draw {
                            0.5
                        } else {
                            0.0
                        },
                        pts,
                    )
                })
                .collect()
        });
        let rows: Vec<(f64, f64)> = rows.into_iter().flatten().collect();
        let armed: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].1 > 0.0).collect();
        let bare: Vec<f64> = armed.iter().map(|i| yard.bare[*i]).collect();
        let with: Vec<f64> = armed.iter().map(|i| rows[*i].0).collect();
        let (c, err) = shift(&bare, &with);
        println!(
            "| {depth} | {} of {} | {:.1} | {:.1} | {c:+.1} | {err:.1} | {:.1} |",
            armed.len(),
            rows.len(),
            pct(&bare),
            pct(&with),
            mean(armed.iter().map(|i| rows[*i].1))
        );
    }
}

/// Organs: what each trait is worth on the torso, and how many organs and
/// how much mulch a floor's kills leave.
#[test]
#[ignore]
fn sim_organs() {
    let pool = Pool::new();
    let yard = Yard::new(&pool);
    yard.header();
    for t in OrganTrait::ALL {
        for (place, where_) in
            [("torso", Category::Structural), ("head", Category::Head), ("hand", Category::Appendage)]
        {
            let name = format!("{t:?} on the {place}");
            if !wanted(&name) {
                continue;
            }
            let scores = pool.play(&|s: &mut Setup| {
                let mut rng = s.rng();
                let depth = s.game.depth;
                let same: Vec<Species> = s.kinds.iter().filter(|k| k.0 == depth).map(|k| k.1.species).collect();
                let organ = organ_with(s.game, t);
                let c = Consumable::organ(organ, same[rng.index(same.len())], potency(depth));
                let part =
                    s.game.player().body.parts.iter().find(|p| p.category() == where_).expect("a human has one").id;
                s.game.apply_organ(part, c).expect("an organ goes on any part");
                Potions::Known
            });
            yard.row(&name, &scores, None);
        }
    }
    // What mulch buys: a bought arm with a hand.
    let arm_and_hand = pool.play(&|s: &mut Setup| {
        let torso = s.torso();
        let (arm, hand) = (s.game.ids().next(), s.game.ids().next());
        let b = &mut s.game.actors[0].body;
        let arm = b.add(body::Part::new(arm, &body::HUMAN_ARM, LimbPos::Upper), Some(torso));
        b.add(body::Part::new(hand, &HUMAN_HAND, LimbPos::Upper), Some(arm));
        Potions::Known
    });
    yard.row("a third arm and hand, bought with mulch", &arm_and_hand, Some(2.0));

    println!("\nWhat a kill leaves, by role (won fights), and what a floor's creatures would.\n");
    println!("| floor | role | kills | mulch a kill | organs a kill | creatures a floor | mulch a floor | organs a floor |\n|---|---|---|---|---|---|---|---|");
    for depth in DEPTHS {
        let rolls = roll_floors(floors::budgets(depth), floors::guardian_budgets(depth), Theme::Halls, depth, 100);
        let counts: Vec<Vec<Option<Role>>> = crate::test_util::par_seeds(0..100, |seed| {
            let mut g = Game::new(seed);
            if depth > 1 {
                g.enter_floor(depth);
            }
            g.actors.iter().skip(1).map(|a| a.role).collect()
        });
        let (mut mulch, mut organs) = (0.0, 0.0);
        for role in [Role::Low, Role::Medium, Role::Loner, Role::Guardian] {
            let kinds: Vec<(u32, Kind)> = if role == Role::Guardian {
                rolls.iter().map(|f| (depth, guardian_parts(&f.guardian).0.clone())).collect()
            } else {
                rolls
                    .iter()
                    .flat_map(|f| f.kinds.iter().filter(|k| k.role == role))
                    .map(|k| (depth, k.clone()))
                    .collect()
            };
            let pool = Pool { kinds, seeds: 10 };
            let left: Vec<(f64, f64)> = pool
                .outcomes(&|_: &mut Setup| Potions::Known, |o, g| {
                    let organs: u32 = g.floor_consumables.iter().map(|c| c.1.count).sum();
                    (o.result == Result::Win).then_some((o.mulch as f64, organs as f64))
                })
                .into_iter()
                .flatten()
                .collect();
            let (m, o) = (mean(left.iter().map(|l| l.0)), mean(left.iter().map(|l| l.1)));
            let n = mean(counts.iter().map(|c| c.iter().filter(|r| **r == Some(role)).count() as f64));
            mulch += m * n;
            organs += o * n;
            println!(
                "| {depth} | {role:?} | {} | {m:.0} | {o:.3} | {n:.1} | {:.0} | {:.2} |",
                left.len(),
                m * n,
                o * n
            );
        }
        println!("| {depth} | all | | | | | {mulch:.0} | {organs:.2} |");
        let lying: Vec<(f64, f64)> = crate::test_util::par_seeds(0..200, |seed| {
            let mut g = Game::new(seed);
            if depth > 1 {
                g.enter_floor(depth);
            }
            let potions = g.floor_consumables.iter().filter(|c| c.1.is_potion()).count();
            (potions as f64, (g.floor_consumables.len() - potions) as f64)
        });
        println!(
            "| {depth} | lying about | {:.1} potions | | | | | {:.2} |",
            mean(lying.iter().map(|l| l.0)),
            mean(lying.iter().map(|l| l.1))
        );
    }
}

/// Creatures of mind tier 3 carrying a random potion against the same ones
/// carrying none, at each potency.
#[test]
#[ignore]
fn sim_carriers() {
    let smart: Vec<Species> = Species::ALL.into_iter().filter(|s| intel_tier(*s) == 3).collect();
    let all = PotionKind::all();
    let kinds: Vec<(u32, Kind)> = smart.iter().map(|s| (1, Kind::plain(*s, Role::Loner))).collect();
    let pool = Pool { kinds, seeds: pt_env("SIM_SEEDS", 60) };
    let bare = pool.play(&|_: &mut Setup| Potions::Known);
    println!("\n{} species of mind tier 3; the human wins {:.1}% with no potion about.", smart.len(), pct(&bare));
    for p in [1, 2, 3] {
        let with = pool.play(&|s: &mut Setup| {
            let mut rng = s.rng();
            let c = Consumable::potion(all[rng.index(all.len())], p);
            let i = s.game.actors.iter().position(|a| a.id == s.enemy).expect("the enemy");
            s.game.actors[i].potion = Some(c);
            Potions::Known
        });
        let (c, err) = shift(&bare, &with);
        println!("every one carries a random potion of potency {p}: {:.1}% ({c:+.1} +/- {err:.1}); at the game's {}%: {:+.1}", pct(&with), crate::consumables::CARRIER_CHANCE, c * crate::consumables::CARRIER_CHANCE as f64 / 100.0);
    }
}
