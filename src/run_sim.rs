//! Whole-run simulator: a bot plays real runs, floor by floor, through the
//! public game API: it explores, fights, gathers mulch and gear, grafts,
//! evolves, heals and takes the stairs. Not part of the game: every report
//! here is an ignored test. Results: docs/balance/whole-runs.md.
//!
//! `cargo test --release sim_runs -- --ignored --nocapture`
//!
//! Few bots get deep, so floors are measured by splitting: every floor is
//! played `RUN_N` times by bodies drawn from those that got past the floor
//! above (each on a new seed). "Lost" is then the chance to die on a floor
//! for someone who reached it, and the product of the survivals is the
//! chance of getting that deep in one run.

mod aliens;
mod bosses;
mod building;
mod feeding;
mod travel;
mod trial;

use crate::body::{self, Body, Category, LimbPos, PartId};
use crate::consumables::{Item, PotionKind};
use crate::game::alien_fights::Stop;
use crate::game::feeding::feed_price;
use crate::game::{
    hit_chance, Action, Actor, ConsumableSource, Game, GearSource, RunState, Shot, Source, Species, Thing, Way,
    DIRECTIONS,
};
use crate::map::{distance, Tile};
use crate::mutate::Role;
use crate::rng::Rng;
use crate::test_util::par_seeds;
use std::collections::{HashMap, HashSet, VecDeque};

#[path = "bug_hunt.rs"]
mod bug_hunt;

const DIRS: [(i32, i32); 8] = [(0, -1), (0, 1), (-1, 0), (1, 0), (-1, -1), (1, -1), (-1, 1), (1, 1)];
/// A floor not finished in this many turns counts as stuck.
const FLOOR_TURNS: u64 = 5_000;

/// How a bot plays. Every number is a guess at a player.
#[derive(Clone, Copy, Debug)]
struct Style {
    name: &'static str,
    /// Clears every room before the guardian; otherwise it goes for the stairs
    /// and fights only what is in its way.
    clears: bool,
    /// Turns a floor it will spend standing still to heal.
    rests: u64,
    /// Spends mulch on evolving, slots and new parts, not just on healing.
    grows: bool,
    /// Grafts better parts it finds.
    grafts: bool,
    /// Leaves the loner alone unless it comes.
    shy: bool,
    /// Picks parts by their point value, evolves what is half accepted and
    /// buys limb slots when rich, instead of weighing every change by how it fights.
    simple: bool,
    /// Wears and wields what it finds.
    gear: bool,
    /// Picks and wears every alien part it can, whatever it does for the body:
    /// it is after the alien fights and the ending.
    strange: bool,
}

const CLEARER: Style = Style {
    name: "builder (every change weighed)",
    clears: true,
    rests: 0,
    grows: true,
    grafts: true,
    shy: false,
    simple: false,
    gear: true,
    strange: false,
};
const RESTER: Style = Style { name: "builder, rests to full health", rests: 100_000, ..CLEARER };
const DIVER: Style = Style { name: "builder, straight to the stairs", clears: false, ..CLEARER };
const SHY: Style = Style { name: "builder, avoids the loner", shy: true, ..CLEARER };
const CASUAL: Style = Style { name: "casual (parts by points, spare mulch on limbs)", simple: true, ..CLEARER };
const PLAIN: Style = Style { name: "never changes the body", grows: false, grafts: false, ..CLEARER };
const BUILDER_BARE: Style = Style { name: "builder without gear", gear: false, ..CLEARER };
const PLAIN_BARE: Style = Style { name: "never changes the body, no gear", gear: false, ..PLAIN };
const STRANGE: Style = Style { name: "ending-builder (wears every alien part)", strange: true, ..CLEARER };
const CASUAL_STRANGE: Style = Style { name: "ending-casual (wears every alien part)", strange: true, ..CASUAL };
const STYLES: [Style; 10] =
    [CLEARER, CASUAL, PLAIN, RESTER, DIVER, SHY, BUILDER_BARE, PLAIN_BARE, STRANGE, CASUAL_STRANGE];

/// How strong a body is in a fight, for the bot's choices and the report:
/// damage a turn times how long it lasts, against average animals. 1 is a
/// plain human.
struct Judge {
    /// An empty arena to work the chances out in.
    arena: Game,
    foes: Vec<Actor>,
    human: f64,
}

impl Judge {
    fn new() -> Judge {
        let mut g = Game::arena(1);
        let foes = [Species::Hound, Species::Ape]
            .into_iter()
            .map(|s| {
                let id = g.place_only_enemy(s, (4, 4));
                g.actor(id).expect("placed").clone()
            })
            .collect();
        g.actors.truncate(1);
        let human = body::human(g.ids());
        let mut j = Judge { arena: g, foes, human: 1.0 };
        j.human = j.raw(&human);
        j
    }

    fn power(&self, body: &Body) -> f64 {
        self.raw(body) / self.human
    }

    fn raw(&self, body: &Body) -> f64 {
        let g = &self.arena;
        let mut b = body.clone();
        for p in b.parts.iter_mut() {
            p.hp = p.max_hp();
            p.numbed = false;
        }
        b.refresh_disabled();
        let mut me = g.player().clone();
        me.body = b;
        let speed = me.body.speed().max(10) as f64;
        let total: f64 = me.body.parts.iter().map(|p| p.def.size.max(1) as f64).sum();
        let mut worth = 0.0;
        // The blows of a bump, picked against the first of them.
        let all = me.body.attacks();
        let bump = g.bump_attacks(&me, &self.foes[0]);
        for foe in &self.foes {
            let foe_speed = foe.body.speed() as f64;
            let lead = (speed as i32 - foe_speed as i32) / 10;
            let hits: f64 = bump
                .iter()
                .map(|i| &all[*i])
                .map(|a| {
                    a.average_damage() as f64
                        * hit_chance(a.accuracy, foe.body.evasion() - lead, foe.body.size_class(), a.size) as f64
                        / 100.0
                })
                .sum();
            let hit = hit_chance(5, me.body.evasion() + lead, me.body.size_class(), 2) as f64 / 100.0;
            // Damage thrown at the body until the last head, or the torso,
            // is gone.
            const BLOW: f64 = 5.0;
            let tough = |id: PartId, hp: i32| hp as f64 * BLOW / (BLOW - me.body.protection(id) as f64).max(1.0);
            let heads: Vec<_> = me.body.parts.iter().filter(|p| p.category() == Category::Head).collect();
            let head_hp: f64 = heads.iter().map(|p| tough(p.id, p.hp)).sum();
            let head_share: f64 = heads
                .iter()
                .map(|p| {
                    p.def.size.max(1) as f64 / total
                        * (1.0 - me.body.redirect_for(p.id).map_or(0, |r| r.1) as f64 / 100.0)
                })
                .sum();
            let head_time = head_hp / head_share.max(0.01);
            let torso_time = match me.body.redirect_part().and_then(|(id, r)| me.body.part(id).map(|p| (p, r))) {
                Some((t, r)) => tough(t.id, t.hp) / (t.def.size as f64 / total + r as f64 / 100.0).min(1.0),
                None => head_time * 0.5,
            };
            let lasts = 1.0 / (0.65 / head_time.max(1.0) + 0.35 / torso_time.max(1.0));
            worth += ((hits * speed / 100.0).max(0.05) * lasts / hit * 100.0 / foe_speed).max(1e-6).ln();
        }
        // The square root: twice as strong means twice the blows and twice
        // the health would be 4.
        (worth / self.foes.len() as f64 / 2.0).exp()
    }
}

/// What came of one floor.
#[derive(Clone, Debug, Default)]
struct Visit {
    died: bool,
    stuck: bool,
    /// What the killers were (the most dangerous role after the player), and
    /// whether it was the stairs room's fight.
    by: &'static str,
    turns: u64,
    kills: u32,
    /// Power as the floor began and ended.
    power: (f64, f64),
    /// Body points as the floor began.
    points: f32,
    mulch: (u32, u32),
    healed: u32,
    spent: u32,
    gained: u32,
    grafts: u32,
    evolves: u32,
    slots: u32,
    rested: u64,
    /// Share of the health left when the guardian fight began.
    guardian_health: Option<f64>,
    /// Creatures given up on after 80 blows that did nothing.
    stalemates: u32,
    /// The body as the floor began (`facts`).
    body: [f64; 13],
    /// Turns that began with a limb under 1 HP.
    limb_down: u64,
    /// Limbs brought back from under 1 HP.
    limbs_saved: u32,
    /// Score made on the floor.
    score: f32,
    /// The boss, on a boss floor.
    boss: Option<bosses::BossSeen>,
    /// The alien fight on the way down to the floor. Someone it ends for
    /// never saw the floor.
    stop: Option<Stop>,
    lost_to_aliens: bool,
    /// Alien parts worn as the floor ended.
    alien_parts: usize,
}

struct Bot<'a> {
    style: Style,
    judge: &'a Judge,
    rng: Rng,
    /// Which of a floor's games this is, for `RUN_TRACE`.
    seed: u64,
    waits: u32,
    /// Moves spent chasing each creature without a blow, and until when it
    /// is let go.
    chase: HashMap<u32, (u32, u64)>,
    /// Tiles it is done with, and how much lay there then.
    skip: HashMap<(i32, i32), usize>,
    tried_gear: HashSet<PartId>,
    v: Visit,
    guardian_on: bool,
    /// Where it is walking to: kept until it is there or no longer worth it.
    goal: Option<(i32, i32)>,
    /// The creature it is after and where it saw it last.
    quarry: Option<(u32, (i32, i32))>,
    /// Blows in a row at one creature and its health at the first.
    blows: (u32, u32, i32),
    /// The same for its shots.
    shots: (u32, u32, i32),
    fails: u32,
    kills: u32,
    /// Steps taken into nooks and creatures let go since the last kill.
    nooks: u32,
    /// The guardian and the player can't hurt each other: the run ends here.
    beaten: bool,
    dropped: u32,
    /// Growth was weighed: not again before there is this much mulch, or
    /// this turn has come.
    weighed: Option<(u32, u64)>,
    tried_grafts: building::TriedGrafts,
    /// What it is walking for, for `RUN_TRACE`.
    why: &'static str,
    /// Looks at the game after every action of the bot's (`bug_hunt`).
    watch: Option<fn(&Game)>,
}

impl Bot<'_> {
    fn new(style: Style, judge: &Judge, seed: u64) -> Bot<'_> {
        Bot {
            style,
            judge,
            seed: 99_998,
            rng: Rng::new(seed ^ 0xB07),
            waits: 0,
            chase: HashMap::new(),
            skip: HashMap::new(),
            tried_gear: HashSet::new(),
            v: Visit::default(),
            guardian_on: false,
            goal: None,
            quarry: None,
            blows: (0, 0, 0),
            shots: (0, 0, 0),
            fails: 0,
            kills: 0,
            nooks: 0,
            beaten: false,
            dropped: 0,
            weighed: None,
            tried_grafts: Default::default(),
            why: "",
            watch: None,
        }
    }

    /// Play from the arrival on a floor until the player stands on the open
    /// stairs, is dead or is stuck.
    fn floor(&mut self, g: &mut Game) -> Visit {
        self.v = Visit {
            power: (self.judge.power(&g.player().body), 0.0),
            points: g.player().body.total_points(),
            body: facts(g),
            mulch: (g.mulch, 0),
            ..Visit::default()
        };
        let (from_turn, from_kills, from_score, depth) = (g.player_turns, g.kills, g.score, g.depth);
        self.chase.clear();
        self.skip.clear();
        self.guardian_on = false;
        self.goal = None;
        self.quarry = None;
        self.fails = 0;
        self.weighed = None;
        let mut near: Vec<(Role, bool)> = Vec::new();
        let trace = env("RUN_TRACE", 99_999) as u64 == self.seed && g.depth == env("RUN_FLOORS", 8) as u32;
        let mut steps = 0;
        while g.state == RunState::Playing {
            assert_eq!(g.depth, depth);
            steps += 1;
            if g.on_stairs() && g.stairs_open() && self.hunters(g).is_empty() {
                // Nothing left to do up here, or no wish to.
                if self.tidy(g).is_none() {
                    break;
                }
            }
            if g.player_turns - from_turn > FLOOR_TURNS
                || self.fails > 200
                || self.beaten
                || self.v.stalemates > 8
                || steps > 3 * FLOOR_TURNS
            {
                self.v.stuck = true;
                break;
            }
            let now: Vec<(Role, bool)> = self
                .hunters(g)
                .iter()
                .filter_map(|id| g.actor(*id))
                .filter_map(|a| a.role.map(|r| (r, a.mind.room == g.stairs_room)))
                .collect();
            if !now.is_empty() {
                near = now;
            }
            let down = |g: &Game| g.player().body.parts.iter().filter(|p| p.hp < 1).map(|p| p.id).collect::<Vec<_>>();
            let was = down(g);
            self.v.note_boss(g);
            self.v.limb_down += u64::from(!was.is_empty());
            self.why = "";
            let action = self.choose(g);
            let (mulch, turn) = (g.mulch, g.player_turns);
            let seen = g.log.len();
            let ok = g.player_act(action);
            if let Some(watch) = self.watch {
                watch(g);
            }
            if trace {
                println!(
                    "{} {:?} hp {:.2} mulch {} {action:?} {ok} {} {}",
                    g.player_turns,
                    g.player().pos,
                    Self::health(&g.player().body),
                    g.mulch,
                    self.why,
                    g.log[seen.min(g.log.len())..].join(" / ")
                );
            }
            if ok {
                self.fails = 0;
                self.v.gained += g.mulch.saturating_sub(mulch);
                let paid = mulch.saturating_sub(g.mulch);
                match action {
                    Action::HealAll | Action::HealPart { .. } => self.v.healed += paid,
                    _ => self.v.spent += paid,
                }
                match action {
                    Action::UpgradePart { .. } => self.v.evolves += 1,
                    Action::GrowSlot { .. } => self.v.slots += 1,
                    Action::Graft { .. } | Action::Replace { .. } => self.v.grafts += 1,
                    _ => {}
                }
                if matches!(
                    action,
                    Action::UpgradePart { .. }
                        | Action::Graft { .. }
                        | Action::Replace { .. }
                        | Action::GrowPart { .. }
                        | Action::GrowSlot { .. }
                ) {
                    self.weighed = None;
                }
                if g.state == RunState::Playing {
                    self.v.limbs_saved +=
                        was.iter().filter(|id| g.player().body.part(**id).is_some_and(|p| p.hp > 0)).count() as u32;
                }
            } else {
                self.fails += 1;
                if g.player_turns == turn {
                    // Refused: try elsewhere, let a turn pass.
                    if let Action::Move(..) = action {
                        let d = DIRS[self.rng.index(8)];
                        if !g.player_act(Action::Move(d.0, d.1)) {
                            g.player_act(Action::Wait);
                        }
                    } else {
                        self.skip.insert(g.player().pos, 99);
                        g.player_act(Action::Wait);
                    }
                }
            }
        }
        self.v.died = g.state == RunState::Dead;
        if self.v.died {
            // The most dangerous after the player in the last fight.
            let worst = |r: Role| near.iter().any(|n| n.0 == r);
            self.v.by = if worst(Role::FloorBoss) {
                "boss"
            } else if worst(Role::Guardian) {
                "guardian"
            } else if worst(Role::Loner) {
                "loner"
            } else if worst(Role::Guard) {
                "vault guard"
            } else if worst(Role::Medium) {
                "medium type"
            } else if worst(Role::Low) {
                "low type"
            } else if worst(Role::Backfill) {
                "backfill"
            } else {
                "follower or other"
            };
        }
        self.v.turns = g.player_turns - from_turn;
        self.v.kills = g.kills - from_kills;
        self.v.score = g.score - from_score;
        self.v.mulch.1 = g.mulch;
        self.v.alien_parts = g.player().body.parts.iter().filter(|p| p.is_alien()).count();
        if !self.v.died {
            self.v.power.1 = self.judge.power(&g.player().body);
        }
        self.v.clone()
    }

    /// Creatures in sight that are after the player, or next to them,
    /// nearest first.
    fn hunters(&self, g: &Game) -> Vec<u32> {
        let me = g.player();
        let mut v: Vec<(i32, u32)> = g
            .visible_enemies()
            .into_iter()
            .filter_map(|id| g.actor(id))
            .filter(|a| a.mind.target == Some(me.id) || a.mind.foe == Some(me.id))
            .filter(|a| !self.let_go(g, a.id))
            .map(|a| (distance(me.pos, a.pos), a.id))
            .collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    }

    /// Given up on for now, or one that would only run from it.
    fn let_go(&self, g: &Game, id: u32) -> bool {
        let me = g.player().pos;
        g.actor(id).is_some_and(|a| a.rules.watcher && distance(a.pos, me) > 1)
            || self.chase.get(&id).is_some_and(|c| g.player_turns < c.1)
    }

    fn choose(&mut self, g: &mut Game) -> Action {
        if g.open_ending().is_some() {
            // It plays on: the runs are about the floors.
            return Action::AnswerAliens { accept: false };
        }
        if g.player().swallowed() {
            return self.heal_now(g).unwrap_or(Action::Move(1, 0));
        }
        if let Some(a) = Self::dodge(g) {
            return a;
        }
        let hunters = self.hunters(g);
        if let Some(a) = self.fight(g, &hunters) {
            return a;
        }
        self.waits = 0;
        if let Some(a) = self.tidy(g) {
            return a;
        }
        if hunters.is_empty() && self.should_rest(g) {
            self.v.rested += 1;
            return Action::Wait;
        }
        if let Some(a) = self.travel(g).or_else(|| self.speak_to_the_sergeant(g)) {
            return a;
        }
        // An ally in a cell's doorway shuts it in: swap places with it.
        let allies = g.actors.iter().filter(|a| a.allied()).map(|a| a.pos);
        if let Some((step, _)) = allies.filter_map(|to| self.way(g, to)).min_by_key(|(_, far)| *far) {
            return Action::Move(step.0, step.1);
        }
        Action::Wait
    }

    /// Toward the Sergeant, who keeps the stairs shut until he has had his say.
    fn speak_to_the_sergeant(&self, g: &Game) -> Option<Action> {
        let him = g.actors.iter().find(|a| a.at_ease() && g.stairs.is_none())?;
        let (step, _) = self.way(g, him.pos)?;
        Some(Action::Move(step.0, step.1))
    }

    /// Off the tiles a boss is about to hit, keeping as near to it as can be.
    fn dodge(g: &Game) -> Option<Action> {
        let mut marked = g.blow_marks().map_or_else(|| g.shelled_tiles(), |(_, tiles)| tiles);
        marked.extend(g.trial_marks());
        let me = g.player().pos;
        if !marked.contains(&me) {
            return None;
        }
        let boss = g.boss.as_ref().and_then(|b| g.actor(b.id)).or_else(|| g.actors.get(1)).map_or(me, |a| a.pos);
        let to = |d: &(i32, i32)| (me.0 + d.0, me.1 + d.1);
        let safe = |d: &(i32, i32)| {
            let t = to(d);
            !marked.contains(&t) && g.map.is_walkable(t.0, t.1) && g.actor_at(t).is_none()
        };
        DIRECTIONS.into_iter().filter(safe).min_by_key(|d| distance(to(d), boss)).map(|d| Action::Move(d.0, d.1))
    }

    fn health(body: &Body) -> f64 {
        let (hp, max) = body.parts.iter().fold((0, 0), |(a, b), p| (a + p.hp.max(0), b + p.max_hp()));
        hp as f64 / max.max(1) as f64
    }

    /// The best-off head's and torso's share of health, the lower one.
    fn core_health(body: &Body) -> f64 {
        let share = |p: &body::Part| p.hp as f64 / p.max_hp().max(1) as f64;
        let head = body.parts.iter().filter(|p| p.category() == Category::Head).map(share).fold(0.0, f64::max);
        let torso = body.parts.iter().filter(|p| p.category() == Category::Structural).map(share).fold(0.0, f64::max);
        if body.parts.iter().any(|p| p.category() == Category::Structural) {
            head.min(torso)
        } else {
            head
        }
    }

    fn known_potion(&self, g: &Game, want: impl Fn(PotionKind) -> bool) -> Option<usize> {
        g.consumables.iter().position(|c| matches!(c.item, Item::Potion(k) if g.lore.knows_potion(k) && want(k)))
    }

    /// Mid-fight healing, when it is needed.
    fn heal_now(&self, g: &Game) -> Option<Action> {
        let body = &g.player().body;
        // With mulch to spare it doesn't wait for the last moment.
        let rich = g.mulch >= 2 * g.heal_all_cost_now();
        let (core, all) = if rich { (0.65, 0.55) } else { (0.4, 0.45) };
        if Self::core_health(body) > core && Self::health(body) > all {
            return None;
        }
        if let Some(i) = self.known_potion(g, |k| k == PotionKind::Mending) {
            return Some(Action::Use { source: ConsumableSource::Inventory(i), part: None });
        }
        self.mulch_heal(g)
    }

    /// Heal everything if there is mulch for it, else the worst of the
    /// head and torso, else the worst part.
    fn mulch_heal(&self, g: &Game) -> Option<Action> {
        let cost = g.heal_all_cost_now();
        if cost == 0 && g.heal_all_parts().is_empty() {
            return None;
        }
        if cost <= g.mulch {
            return Some(Action::HealAll);
        }
        let core = |p: &&body::Part| matches!(p.category(), Category::Head | Category::Structural);
        let share = |p: &&body::Part| (100.0 * p.hp as f32 / p.max_hp().max(1) as f32) as i32;
        let hurt = || {
            g.player().body.parts.iter().filter(|p| {
                p.hp < p.max_hp() && p.heal_cost() <= g.mulch && p.heal_cost() > 0 && !g.rot_blocks_mulch(0, p.id)
            })
        };
        let worst =
            hurt().filter(core).filter(|p| share(p) < 80).min_by_key(share).or_else(|| hurt().min_by_key(share))?;
        Some(Action::HealPart { part: worst.id })
    }

    /// The first step to `to`, and how far it is.
    fn way(&self, g: &Game, to: (i32, i32)) -> Option<((i32, i32), usize)> {
        let me = g.player().pos;
        let moves = g.player().body.moves();
        let round = g.path_by(moves.wary(), me, to).or_else(|| g.path_by(moves.bold(), me, to));
        // Last, a way that swaps places with allies.
        let p = round.or_else(|| g.known_path(me, to))?;
        let s = p.first()?;
        Some(((s.0 - me.0, s.1 - me.1), p.len()))
    }

    fn fight(&mut self, g: &mut Game, hunters: &[u32]) -> Option<Action> {
        let me = g.player().pos;
        // Whoever stands next to the player and is worth a blow.
        let near = |id: &u32| g.actor(*id).is_some_and(|a| distance(me, a.pos) == 1);
        let next: Vec<u32> = hunters.iter().copied().filter(|id| near(id)).collect();
        if hunters.is_empty() {
            return None;
        }
        if let Some(a) = self.heal_now(g) {
            return Some(a);
        }
        if !next.is_empty() {
            self.waits = 0;
            for id in &next {
                self.chase.remove(id);
            }
            let hp = |id: &u32| Self::hp_of(g, *id);
            let foe = *next.iter().min_by_key(|id| hp(id))?;
            // Neither can hurt the other: walk away after a while.
            if self.blows.0 != foe || hp(&foe) < self.blows.2 {
                self.blows = (foe, 0, hp(&foe));
            }
            self.blows.1 += 1;
            if self.blows.1 > 80 {
                self.chase.insert(foe, (0, g.player_turns + 300));
                self.v.stalemates += 1;
                self.beaten |= g.actor(foe).is_some_and(|a| a.body.has_seal());
            }
            let to = g.actor(foe)?.pos;
            return Some(Action::Move(to.0 - me.0, to.1 - me.1));
        }
        // Something to throw or shoot.
        let target = hunters[0];
        if let Some(a) = self.shot(g, target).filter(|_| self.shots_do_harm(g, target)) {
            return Some(a);
        }
        let shooters =
            hunters.iter().filter_map(|id| g.actor(*id)).any(|a| g.enemy_ranged(a).iter().any(|r| r.can_hit_now));
        if hunters.len() > 1 && !shooters && self.waits == 0 && self.nooks < 8 {
            if let Some(a) = self.nook(g, hunters) {
                self.nooks += 1;
                return Some(a);
            }
        }
        if !shooters && self.waits < 4 {
            self.waits += 1;
            return Some(Action::Wait);
        }
        // Go to them, but not for ever.
        for id in hunters {
            let (n, until) = self.chase.get(id).copied().unwrap_or((0, 0));
            if g.player_turns < until {
                continue;
            }
            let Some((step, _)) = g.actor(*id).and_then(|a| self.way(g, a.pos)) else { continue };
            let n = n + 1;
            self.dropped += u32::from(n > 30);
            self.chase.insert(*id, if n > 30 { (0, g.player_turns + 150 * self.dropped as u64) } else { (n, 0) });
            return Some(Action::Move(step.0, step.1));
        }
        None
    }

    fn hp_of(g: &Game, id: u32) -> i32 {
        g.actor(id).map_or(0, |a| a.body.parts.iter().map(|p| p.hp).sum())
    }

    /// Count a shot at `target`: false once ten in a row did nothing, and it is
    /// better to go there.
    fn shots_do_harm(&mut self, g: &Game, target: u32) -> bool {
        let hp = Self::hp_of(g, target);
        if self.shots.0 != target || hp < self.shots.2 {
            self.shots = (target, 0, hp);
        }
        self.shots.1 += 1;
        self.shots.1 <= 10
    }

    /// The best shot or throw at `target`, if it is worth a turn. Held
    /// things, parts and good potions are not thrown.
    fn shot(&self, g: &Game, target: u32) -> Option<Action> {
        if g.player().body.grips.iter().any(|x| x.gear.reloading) {
            return Some(Action::Reload);
        }
        let foe = g.actor(target)?;
        let bad = |i: usize| matches!(g.consumables.get(i).map(|c| c.item), Some(Item::Potion(k)) if g.lore.knows_potion(k) && !k.good());
        let far = distance(g.player().pos, foe.pos) > 2;
        g.shot_options()
            .into_iter()
            .filter_map(|o| {
                let chance = g.shot_chance(&o.attack, target).ok()? as f32;
                let worth = match o.shot {
                    Shot::Fire(_) | Shot::Natural(_) | Shot::Throw(Thing::Gear(_)) => {
                        g.damage_vs(g.player(), foe, &o.attack) * chance
                    }
                    Shot::Throw(Thing::Consumable(ConsumableSource::Inventory(i))) if bad(i) && far => 5.0 * chance,
                    _ => return None,
                };
                (worth >= 60.0).then_some((worth, o.shot))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, shot)| Action::Shoot { shot, target })
    }

    /// A step to a nearby tile where fewer can stand next to the player.
    fn nook(&self, g: &Game, hunters: &[u32]) -> Option<Action> {
        let me = g.player().pos;
        let moves = g.player().body.moves().wary();
        let open = |t: (i32, i32)| DIRS.iter().filter(|d| g.map.holds((t.0 + d.0, t.1 + d.1), moves)).count();
        let foes: Vec<(i32, i32)> = hunters.iter().filter_map(|id| g.actor(*id)).map(|a| a.pos).collect();
        let gap = |t: (i32, i32)| foes.iter().map(|f| distance(*f, t)).min().unwrap_or(9);
        let (mut best, mut to) = (open(me), None);
        for dy in -4..=4 {
            for dx in -4..=4 {
                let t = (me.0 + dx, me.1 + dy);
                if t == me
                    || !g.map.holds(t, moves)
                    || !g.has_explored(t)
                    || gap(t) <= distance(me, t)
                    || g.actor_at(t).is_some()
                {
                    continue;
                }
                if open(t) + 1 < best {
                    (best, to) = (open(t), Some(t));
                }
            }
        }
        let (step, n) = self.way(g, to?)?;
        (n <= 5).then_some(Action::Move(step.0, step.1))
    }

    fn whole(body: &Body) -> bool {
        body.parts.iter().all(|p| p.hp >= p.max_hp())
    }

    /// Out of danger: use, wear, graft, mulch, heal and grow. One action.
    fn tidy(&mut self, g: &mut Game) -> Option<Action> {
        if !self.hunters(g).is_empty() {
            return None;
        }
        if let Some(a) = self.pick(g) {
            return Some(a);
        }
        let at = g.player().pos;
        // Mulch heals what is left of a fight before anything else.
        let body = &g.player().body;
        let hurt = Self::health(body) < 0.75 || Self::core_health(body) < 0.7 || body.parts.iter().any(|p| p.hp < 1);
        if hurt {
            if let Some(a) = self.mulch_heal(g) {
                return Some(a);
            }
        }
        if let Some(a) = self.consumables(g) {
            return Some(a);
        }
        if let Some(a) = self.style.strange.then(|| self.wear_alien(g)).flatten() {
            return Some(a);
        }
        if self.style.grafts {
            if let Some(a) = self.graft(g) {
                return Some(a);
            }
        }
        if let Some(a) = self.style.gear.then(|| self.equip(g)).flatten() {
            return Some(a);
        }
        if let Some(i) = g.items_at(at).iter().position(|p| !p.left_alone()) {
            return Some(Action::MulchPart { source: Source::Floor(i) });
        }
        if let Some(i) = g.inventory.iter().position(|p| !p.left_alone()) {
            return Some(Action::MulchPart { source: Source::Inventory(i) });
        }
        // Rocks and gear to throw, potions that did not get used.
        if !self.skip.contains_key(&at) && g.player().body.can_carry() && g.carried() < g.capacity() {
            let light = g.gear_at(at).iter().any(|x| self.wants_to_throw(g, x));
            if light || g.consumables_at(at).iter().any(|c| c.is_potion()) {
                self.skip.insert(at, 99);
                return Some(Action::PickUp);
            }
        }
        if self.style.grows && self.weighed.is_none_or(|(mulch, turn)| g.mulch >= mulch || g.player_turns >= turn) {
            return self.grow(g);
        }
        None
    }

    fn wants_to_throw(&self, g: &Game, x: &crate::items::Gear) -> bool {
        let have = g.gear.iter().filter(|y| y.stacks_with(x)).map(|y| y.count).sum::<u32>();
        x.armour().is_none() && x.def.launcher.is_none() && x.thrown_damage().0 .1 >= 3 && have < 4 && g.gear.len() < 4
    }

    fn should_rest(&self, g: &Game) -> bool {
        self.v.rested < self.style.rests && !Self::whole(&g.player().body) && Self::health(&g.player().body) < 0.97
    }

    fn is_guardian_room(g: &Game, t: (i32, i32)) -> bool {
        if g.under_the_trial().is_some() {
            // Under the trial that is the machine's.
            let r = g.rooms.iter().find(|r| r.contains(t));
            return r.is_some_and(|r| g.map.tiles_of(Tile::MainMachine).iter().any(|m| r.distance_to(*m) <= 1));
        }
        g.stairs_room.is_some_and(|r| g.rooms[r].contains(t))
    }
}

/// How many things lie on a tile.
fn lying(g: &Game, t: (i32, i32)) -> usize {
    g.items_at(t).len() + g.gear_at(t).len() + g.consumables_at(t).len() + usize::from(g.mulch_at(t) > 0)
}

// ---- Reports ----

const FACTS: [&str; 13] = [
    "parts",
    "heads",
    "limbs",
    "extras",
    "speed",
    "evasion",
    "health",
    "blows a bump",
    "damage a bump if all hit",
    "armour (mean)",
    "accuracy of the floor's types",
    "damage a blow of theirs",
    "health of theirs",
];

/// A body in numbers (`FACTS`).
fn facts(g: &Game) -> [f64; 13] {
    let b = &g.player().body;
    let count = |c: Category| b.parts.iter().filter(|p| p.category() == c).count() as f64;
    let judge = Judge::new();
    let me = Actor { body: b.clone(), ..judge.arena.player().clone() };
    let all = b.attacks();
    let bump = judge.arena.bump_attacks(&me, &judge.foes[0]);
    let foes = || g.kinds.iter().filter(|k| k.role != Role::Backfill).flat_map(|k| k.proto.attacks());
    [
        b.parts.len() as f64,
        count(Category::Head),
        count(Category::Limb),
        count(Category::Extra),
        b.speed() as f64,
        b.evasion() as f64,
        b.parts.iter().map(|p| p.max_hp()).sum::<i32>() as f64,
        bump.len() as f64,
        bump.iter().map(|i| all[*i].average_damage() as f64).sum(),
        b.parts.iter().map(|p| (b.protection(p.id) * p.def.size) as f64).sum::<f64>()
            / b.parts.iter().map(|p| p.def.size).sum::<i32>().max(1) as f64,
        mean(foes().map(|a| a.accuracy as f64)),
        mean(foes().map(|a| a.average_damage() as f64)),
        mean(
            g.kinds
                .iter()
                .filter(|k| k.role != Role::Backfill)
                .map(|k| k.proto.parts.iter().map(|p| p.max_hp()).sum::<i32>() as f64),
        ),
    ]
}

/// Bodies a floor is played with.
const RUN_N: usize = 400;

fn env(key: &str, default: usize) -> usize {
    std::env::var(key).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

/// Play one floor: from a fresh run, or from a save on the stairs above.
/// Gives the visit and a save on its stairs if it was survived.
fn play(style: Style, from: Option<&[u8]>, seed: u64, which: u64) -> (Visit, Option<Vec<u8>>, u32) {
    play_fed(style, from, seed, which, 0)
}

/// The same, feeding a boss floor to `level`: whoever lacks the mulch is lent it.
fn play_fed(style: Style, from: Option<&[u8]>, seed: u64, which: u64, level: u32) -> (Visit, Option<Vec<u8>>, u32) {
    let down = |g: &mut Game| match g.ways_below().expect("a choice")[(seed % 2) as usize] {
        Way::Boss(boss) if level > 0 => {
            g.mulch = g.mulch.max(feed_price(g.depth + 1, level));
            Action::DescendFed { boss, level }
        }
        way => Action::DescendTo(way),
    };
    play_down(style, from, seed, which, down)
}

/// The same, but `pick` says how it goes down. An alien fight that is due
/// comes first, as part of the same visit.
fn play_down(
    style: Style,
    from: Option<&[u8]>,
    seed: u64,
    which: u64,
    pick: impl Fn(&mut Game) -> Action,
) -> (Visit, Option<Vec<u8>>, u32) {
    let mut g = match from {
        None => Game::new(seed),
        Some(save) => crate::save::decode(save).expect("loads"),
    };
    let judge = Judge::new();
    let mut before = Visit::default();
    if from.is_some() {
        g.reseed(seed);
        if let Some(stop) = g.next_stop() {
            go_down(&mut g, Action::DescendTo(Way::Stop(stop)));
            before = Bot::new(style, &judge, seed).floor(&mut g);
            before.stop = Some(stop);
            before.lost_to_aliens = before.died;
            if before.died || before.stuck {
                before.by = "aliens";
                return (before, None, g.depth);
            }
        }
        let down = pick(&mut g);
        go_down(&mut g, down);
    }
    g.log.clear();
    let mut bot = Bot::new(style, &judge, seed);
    bot.seed = which;
    let mut v = bot.floor(&mut g);
    v.stop = before.stop;
    v.score += before.score;
    let save = (!v.died && !v.stuck).then(|| {
        g.log.clear();
        crate::save::encode(&g).expect("saves")
    });
    (v, save, g.depth)
}

/// Take the stairs, a turn later if something is in the way.
fn go_down(g: &mut Game, down: Action) {
    if !g.player_act(down) {
        g.player_act(Action::Wait);
        assert!(g.player_act(down), "{:?}", g.log.last());
    }
}

fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let v: Vec<f64> = v.collect();
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

fn median(v: impl Iterator<Item = f64>) -> f64 {
    let mut v: Vec<f64> = v.collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

/// Floor by floor for one style of play.
fn run_report(style: Style, floors: u32, n: usize) {
    println!("\n### {}\n", style.name);
    println!("| floor | played | lost % | stuck | reach it % | killed by: guardian or boss, loner, medium, low, aliens, other % | alien fights lost | power in | power out | points in | kills | turns | mulch gained | healed | grown | in hand | grafts | evolves | slots | rested | health at guardian | limb down % of turns | limbs saved |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    let mut pool: Vec<Vec<u8>> = Vec::new();
    let mut reach = 100.0;
    for floor in 1..=floors {
        if floor > 1 && pool.is_empty() {
            break;
        }
        let one = env("RUN_TRACE", 99_999) as u64;
        let picked = if one < 99_999 && floor == floors { one..one + 1 } else { 0..n as u64 };
        let out = par_seeds(picked, |i| {
            let seed =
                i.wrapping_mul(0x9E37_79B9).wrapping_add(floor as u64 * 1_000_003 + env("RUN_SEED", 0) as u64 * 77_777);
            let from = (floor > 1).then(|| pool[i as usize % pool.len()].as_slice());
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(style, from, seed, i)));
            r.map_err(|_| println!("PANIC floor {floor} seed {seed}")).ok()
        });
        let (v, saves): (Vec<Visit>, Vec<Option<Vec<u8>>>) = out.into_iter().flatten().map(|(v, s, _)| (v, s)).unzip();
        if std::env::var("RUN_STUCK").is_ok() {
            let which: Vec<String> = v
                .iter()
                .enumerate()
                .filter(|(_, x)| x.stuck)
                .map(|(i, x)| format!("{i} ({} turns)", x.turns))
                .collect();
            println!("stuck: {}", which.join(", "));
        }
        let count = v.len() as f64;
        let died = v.iter().filter(|x| x.died).count() as f64;
        let stuck = v.iter().filter(|x| x.stuck).count() as f64;
        let by = |names: &[&str]| {
            format!("{:.0}", 100.0 * v.iter().filter(|x| x.died && names.contains(&x.by)).count() as f64 / count)
        };
        let killers = [
            by(&["guardian", "boss"]),
            by(&["loner"]),
            by(&["medium type"]),
            by(&["low type"]),
            by(&["aliens"]),
            by(&["vault guard", "backfill", "follower or other"]),
        ]
        .join(", ");
        let alive = || v.iter().filter(|x| !x.died);
        let m = |f: &dyn Fn(&Visit) -> f64| mean(v.iter().map(f));
        let lost = died / (count - stuck).max(1.0);
        println!(
            "| {floor} | {count} | {:.1} | {stuck} | {reach:.2} | {killers} | {} | {:.2} | {:.2} | {:.1} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.1} | {:.1} | {:.1} | {:.0} | {:.2} | {:.1} | {:.2} |",
            100.0 * lost,
            aliens::fights_lost(&v.iter().collect::<Vec<_>>()),
            median(v.iter().map(|x| x.power.0)),
            median(alive().map(|x| x.power.1)),
            m(&|x| x.points as f64),
            m(&|x| x.kills as f64),
            m(&|x| x.turns as f64),
            m(&|x| x.gained as f64),
            m(&|x| x.healed as f64),
            m(&|x| x.spent as f64),
            mean(alive().map(|x| x.mulch.1 as f64)),
            m(&|x| x.grafts as f64),
            m(&|x| x.evolves as f64),
            m(&|x| x.slots as f64),
            m(&|x| x.rested as f64),
            mean(v.iter().filter_map(|x| x.guardian_health)),
            100.0 * v.iter().map(|x| x.limb_down).sum::<u64>() as f64 / v.iter().map(|x| x.turns).sum::<u64>().max(1) as f64,
            m(&|x| x.limbs_saved as f64),
        );
        let body: Vec<String> = FACTS
            .iter()
            .enumerate()
            .map(|(i, name)| format!("{name} {:.1}", median(v.iter().map(|x| x.body[i]))))
            .collect();
        println!("    the body going in (medians): {}", body.join(", "));
        let mut ranked: Vec<&Visit> = v.iter().filter(|x| !x.stuck).collect();
        ranked.sort_by(|a, b| a.power.0.total_cmp(&b.power.0));
        let quarter = (ranked.len() / 4).max(1);
        let lost_by: Vec<String> = ranked
            .chunks(quarter)
            .take(4)
            .map(|c| format!("{:.0}", 100.0 * c.iter().filter(|x| x.died).count() as f64 / c.len() as f64))
            .collect();
        println!("    lost %, from the weakest quarter of bodies to the strongest: {}", lost_by.join(", "));
        reach *= 1.0 - lost;
        pool = saves.into_iter().flatten().collect();
    }
}

/// `RUN_STYLES=0,2` picks styles, `RUN_FLOORS=6` how deep, `RUN_N=100` how
/// many bodies a floor.
#[test]
#[ignore]
fn sim_runs() {
    let picked = std::env::var("RUN_STYLES").unwrap_or_default();
    for (i, style) in STYLES.into_iter().enumerate() {
        if picked.is_empty() || picked.split(',').any(|p| p.parse() == Ok(i)) {
            run_report(style, env("RUN_FLOORS", 8) as u32, env("RUN_N", RUN_N));
        }
    }
}
