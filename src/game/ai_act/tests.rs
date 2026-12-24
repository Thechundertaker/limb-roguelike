use super::*;
use crate::body::{Part, APE_HEAD};
use crate::items::Gear;
use crate::items::{ARROWS, CLUB, KNIFE, SHORTBOW, SLING, STONES};
use crate::map::{Map, Tile};
use crate::mutate::{Kind, Role};
use crate::status::{Status, StatusKind};
use crate::test_util::{logged, spawn_as as spawn, tough as toughen};

/// The player's id, for `mind.foe` and `mind.target`.
const YOU: Option<u32> = Some(PLAYER_ID);
/// A tile in the small west room: nothing in the big room can see it.
const HIDDEN: (i32, i32) = (2, 2);

/// A game with a human player at `me` and nothing else: no enemies,
/// no floor gear, no enemy gear. Rows 6 to 8 of the big room (x 12 to
/// 42) are open floor.
fn arena(me: (i32, i32)) -> Game {
    let mut g = Game::arena(1);
    let b = body::human(g.ids());
    g.set_player_body(b);
    g.actors.truncate(1);
    g.enemy_gear_chance = 0;
    g.floor_gear.clear();
    g.actors[0].pos = me;
    g
}

fn hurt(g: &Game, idx: usize) -> bool {
    g.actors[idx].body.parts.iter().any(|p| p.hp < 100_000)
}

/// A sure hit from the actor at `att` on the one at `def` with its
/// first melee attack.
fn hit(g: &mut Game, att: usize, def: usize) {
    let atk = g.actors[att].body.attacks().remove(0);
    assert!(g.strike(att, def, &atk, None, 100).is_some());
}

/// Put a new piece of gear in the first hand of the actor at `idx`
/// that can take it, returning its id.
fn arm(g: &mut Game, idx: usize, def: &'static items::GearDef) -> GearId {
    let gear = Gear::new(g.ids().next(), def);
    let id = gear.id;
    let body = &mut g.actors[idx].body;
    let hand = body.hands().into_iter().find(|h| body.grip_of(*h).is_none()).expect("a free hand");
    assert!(body.hold(hand, gear).is_ok());
    id
}

/// Put a stack of `n` pieces of ammo in the pack of the actor at `idx`.
fn pack_ammo(g: &mut Game, idx: usize, def: &'static items::GearDef, n: u32) {
    let mut ammo = Gear::new(g.ids().next(), def);
    ammo.count = n;
    g.actors[idx].mind.pack.push(ammo);
}

fn holds(g: &Game, idx: usize, def: &'static items::GearDef) -> bool {
    g.actors[idx].body.grips.iter().any(|x| std::ptr::eq(x.gear.def, def))
}

/// Slow the player to a crawl, so anything is at least as fast.
fn slow_player(g: &mut Game) {
    g.actors[0].status.add(Status {
        kind: StatusKind::Slow,
        power: 80,
        turns: 1000,
        source: "test",
        part: None,
        fresh: false,
        uses: 0,
    });
}

/// An aggressive ape with three heads (intelligence 12): a tier 3
/// creature with hands.
fn mastermind(g: &mut Game, pos: (i32, i32)) -> usize {
    let idx = spawn(g, Species::Ape, pos, Temperament::Aggressive);
    let torso = g.actors[idx].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    for _ in 0..2 {
        let head = Part::new(g.ids().next(), &APE_HEAD, LimbPos::Lower);
        g.actors[idx].body.add(head, Some(torso));
    }
    assert_eq!(g.tier_of(&g.actors[idx]), 3);
    idx
}

/// A loose limb from the species whose limb has the highest (`best`)
/// or lowest effectiveness of all.
fn loose_limb(g: &mut Game, best: bool) -> Part {
    let mut found: Option<Part> = None;
    for s in Species::ALL {
        let mut donor = s.body(g.ids());
        let Some(id) = donor.parts.iter().find(|p| p.category() == Category::Limb).map(|p| p.id) else { continue };
        let Some(limb) = donor.sever(id).into_iter().find(|p| p.id == id) else { continue };
        let better = found.as_ref().is_none_or(|f| {
            if best {
                limb.effectiveness() > f.effectiveness()
            } else {
                limb.effectiveness() < f.effectiveness()
            }
        });
        if better {
            found = Some(limb);
        }
    }
    found.unwrap()
}

// ---- Temperament: skittish ----

#[test]
fn skittish_runs_from_the_player() {
    let mut g = arena((20, 7));
    let r = spawn(&mut g, Species::Rabbit, (23, 7), Temperament::Skittish);
    assert_eq!(g.plan(r), Plan::Flee(vec![(20, 7)]));
    g.enemy_act(r);
    assert_eq!(distance(g.actors[r].pos, (20, 7)), 4);
    assert_eq!(g.actors[r].mind.target, None);
    assert_eq!(g.actors[0].body.parts.iter().filter(|p| p.hp < p.max_hp()).count(), 0);
}

#[test]
fn skittish_runs_from_aggressive_creatures_but_not_passive_ones() {
    let mut g = arena(HIDDEN);
    let r = spawn(&mut g, Species::Rabbit, (30, 7), Temperament::Skittish);
    let w = spawn(&mut g, Species::Wolf, (32, 7), Temperament::Aggressive);
    assert_eq!(g.plan(r), Plan::Flee(vec![(32, 7)]));
    g.enemy_act(r);
    assert_eq!(distance(g.actors[r].pos, (32, 7)), 3);
    for calm in [Temperament::Roaming, Temperament::Territorial, Temperament::Skittish] {
        g.actors[w].mind.fixed = Some(calm);
        assert_eq!(g.plan(r), Plan::Idle, "a {calm:?} wolf is no threat");
    }
}

#[test]
fn skittish_does_not_run_from_its_own_species() {
    let mut g = arena(HIDDEN);
    let r = spawn(&mut g, Species::Rabbit, (30, 7), Temperament::Skittish);
    spawn(&mut g, Species::Rabbit, (31, 7), Temperament::Aggressive);
    assert_eq!(g.plan(r), Plan::Idle);
}

#[test]
fn skittish_fights_back_when_hit_until_3_turns_pass_unhit() {
    let mut g = arena((20, 7));
    let r = spawn(&mut g, Species::Rabbit, (21, 7), Temperament::Skittish);
    toughen(&mut g, r);
    hit(&mut g, 0, r);
    assert_eq!(g.actors[r].mind.foe, YOU);
    for turns in 0..SKITTISH_FIGHT_TURNS {
        g.actors[r].mind.since_hit = turns;
        assert_eq!(g.plan(r), Plan::Fight(0), "{turns} turns after the hit");
    }
    g.actors[r].mind.since_hit = SKITTISH_FIGHT_TURNS;
    assert!(matches!(g.plan(r), Plan::Flee(_)));
    assert_eq!(g.actors[r].mind.foe, None, "it has calmed down");
    // Another hit starts the count again.
    hit(&mut g, 0, r);
    assert_eq!(g.actors[r].mind.since_hit, 0);
    assert_eq!(g.plan(r), Plan::Fight(0));
}

#[test]
fn a_hit_skittish_creature_takes_three_turns_at_you_then_runs() {
    let mut g = arena((20, 7));
    let r = spawn(&mut g, Species::Rabbit, (21, 7), Temperament::Skittish);
    toughen(&mut g, r);
    toughen(&mut g, 0);
    hit(&mut g, 0, r);
    let id = g.actors[r].id;
    // Its own turns, as the scheduler counts them.
    let mut fought = 0;
    for _ in 0..8 {
        g.actors[r].pos = (21, 7);
        g.enemy_act(r);
        g.mute = false;
        if g.actors[r].mind.target == YOU {
            fought += 1;
        } else {
            assert!(distance(g.actors[r].pos, (20, 7)) > 1, "it runs");
        }
        g.actors[r].mind.since_hit += 1;
        g.end_turn_effects(id);
    }
    assert_eq!(fought, SKITTISH_FIGHT_TURNS);
}

#[test]
fn skittish_fights_when_cornered() {
    let mut g = arena((2, 2));
    let r = spawn(&mut g, Species::Rabbit, (1, 1), Temperament::Skittish);
    assert_eq!(g.plan(r), Plan::Fight(0));
    // With a way out it runs instead.
    g.actors[0].pos = (3, 3);
    g.actors[r].pos = (2, 2);
    assert!(matches!(g.plan(r), Plan::Flee(_)));
}

#[test]
fn a_cornered_skittish_creature_waits_while_the_threat_is_not_next_to_it() {
    let mut g = arena((3, 3));
    let r = spawn(&mut g, Species::Rabbit, (1, 1), Temperament::Skittish);
    assert_eq!(g.plan(r), Plan::Idle);
}

// ---- Temperament: roaming ----

#[test]
fn roaming_ignores_the_player_beyond_3_tiles_and_engages_within_3() {
    let mut g = arena((20, 7));
    let d = spawn(&mut g, Species::Deer, (24, 7), Temperament::Roaming);
    assert_eq!(g.plan(d), Plan::Roam);
    g.actors[d].pos = (23, 7);
    assert_eq!(g.plan(d), Plan::Fight(0));
    g.enemy_act(d);
    assert_eq!(g.actors[d].mind.target, YOU);
    assert_eq!(distance(g.actors[d].pos, (20, 7)), 2, "it closes in");
}

#[test]
fn roaming_keeps_after_whoever_it_was_fighting() {
    let mut g = arena((20, 7));
    let d = spawn(&mut g, Species::Deer, (26, 7), Temperament::Roaming);
    g.actors[d].mind.target = YOU;
    assert_eq!(g.plan(d), Plan::Fight(0));
}

#[test]
fn roaming_engages_only_aggressive_creatures_of_another_species() {
    let mut g = arena(HIDDEN);
    let d = spawn(&mut g, Species::Deer, (30, 7), Temperament::Roaming);
    let w = spawn(&mut g, Species::Wolf, (32, 7), Temperament::Roaming);
    assert_eq!(g.plan(d), Plan::Roam);
    g.actors[w].mind.fixed = Some(Temperament::Aggressive);
    assert_eq!(g.plan(d), Plan::Fight(w));
    g.actors[w].pos = (34, 7);
    assert_eq!(g.plan(d), Plan::Roam, "4 tiles is too far");
    // An aggressive deer is its own kind.
    let other = spawn(&mut g, Species::Deer, (31, 7), Temperament::Aggressive);
    assert_eq!(g.plan(d), Plan::Roam);
    assert_eq!(g.plan(other), Plan::Fight(w), "which hunts the wolf, not the deer");
}

#[test]
fn roaming_walks_to_random_spots_across_the_map() {
    let mut g = arena(HIDDEN);
    let d = spawn(&mut g, Species::Deer, (30, 7), Temperament::Roaming);
    let mut at = (30, 7);
    let mut steps = 0;
    let mut goals = Vec::new();
    for _ in 0..200 {
        g.actors[0].pos = if distance(g.actors[d].pos, HIDDEN) > 20 { HIDDEN } else { (57, 22) };
        g.enemy_act(d);
        g.mute = false;
        let now = g.actors[d].pos;
        assert!(distance(at, now) <= 1);
        steps += (now != at) as u32;
        at = now;
        if let Some(goal) = g.actors[d].mind.goal {
            if !goals.contains(&goal) {
                goals.push(goal);
            }
        }
    }
    assert!(steps > 150, "it keeps walking ({steps} steps)");
    assert!(goals.len() > 2, "to one spot after another ({goals:?})");
    assert!(g.log.iter().all(|l| !l.contains("deer")));
}

// ---- Temperament: territorial ----

#[test]
fn territorial_engages_within_6_tiles() {
    let mut g = arena((32, 7));
    let h = spawn(&mut g, Species::Hound, (25, 7), Temperament::Territorial);
    assert_eq!(g.plan(h), Plan::Idle, "7 tiles off");
    g.actors[0].pos = (31, 7);
    assert_eq!(g.plan(h), Plan::Fight(0));
}

#[test]
fn territorial_engages_any_other_species_but_not_its_own() {
    let mut g = arena(HIDDEN);
    let h = spawn(&mut g, Species::Hound, (25, 7), Temperament::Territorial);
    let other = spawn(&mut g, Species::Hound, (27, 7), Temperament::Aggressive);
    assert_eq!(g.plan(h), Plan::Idle);
    g.actors[other].pos = (40, 7);
    let r = spawn(&mut g, Species::Rabbit, (28, 7), Temperament::Skittish);
    assert_eq!(g.plan(h), Plan::Fight(r), "even a harmless one");
}

#[test]
fn territorial_stops_chasing_past_its_leash_and_walks_home() {
    let mut g = arena((36, 7));
    let h = spawn(&mut g, Species::Hound, (25, 7), Temperament::Territorial);
    // 8 tiles from home it still fights.
    g.actors[h].pos = (33, 7);
    g.actors[h].mind.target = YOU;
    assert_eq!(g.plan(h), Plan::Fight(0));
    // 9 tiles out it gives up, though the player is 2 tiles away.
    g.actors[h].pos = (34, 7);
    assert_eq!(g.plan(h), Plan::Home);
    g.enemy_act(h);
    assert_eq!(distance(g.actors[h].pos, (25, 7)), 8, "a step back towards home");
    assert_eq!(g.actors[h].mind.target, None);
    // Back inside its leash it keeps walking home instead of turning
    // on the player again at the boundary.
    assert_eq!(g.plan(h), Plan::Home);
    g.actors[h].pos = (27, 7);
    g.actors[0].pos = (29, 7);
    assert_eq!(g.plan(h), Plan::Fight(0), "home again, it guards its ground");
}

#[test]
fn tier_2_does_not_count_a_launcher_as_a_weapon_to_fall_back_on() {
    let mut g = arena((20, 7));
    let a = spawn(&mut g, Species::Ape, (24, 7), Temperament::Aggressive);
    arm(&mut g, a, &KNIFE);
    arm(&mut g, a, &items::SHORTBOW);
    assert!(!g.will_throw(&g.actors[a], &g.actors[a].body.grips[0].gear.clone()), "the knife is its only melee weapon");
}

#[test]
fn territorial_goes_home_when_nothing_is_near() {
    let mut g = arena(HIDDEN);
    let h = spawn(&mut g, Species::Hound, (25, 7), Temperament::Territorial);
    g.actors[h].pos = (25 + HOME_RADIUS + 1, 7);
    assert_eq!(g.plan(h), Plan::Home);
    g.enemy_act(h);
    assert_eq!(distance(g.actors[h].pos, (25, 7)), HOME_RADIUS);
    assert_eq!(g.plan(h), Plan::Idle);
}

#[test]
fn territorial_hit_from_afar_fights_back_even_past_its_leash() {
    let mut g = arena((40, 7));
    let h = spawn(&mut g, Species::Hound, (25, 7), Temperament::Territorial);
    toughen(&mut g, h);
    g.actors[h].pos = (35, 7);
    hit(&mut g, 0, h);
    assert_eq!(g.plan(h), Plan::Fight(0));
    g.actors[h].mind.since_hit = SKITTISH_FIGHT_TURNS;
    assert_eq!(g.plan(h), Plan::Home);
}

// ---- Temperament: aggressive ----

#[test]
fn aggressive_attacks_another_species() {
    let mut g = arena(HIDDEN);
    let w = spawn(&mut g, Species::Wolf, (30, 7), Temperament::Aggressive);
    let r = spawn(&mut g, Species::Rabbit, (33, 7), Temperament::Skittish);
    assert_eq!(g.plan(w), Plan::Fight(r));
    g.enemy_act(w);
    assert_eq!(g.actors[w].mind.target, Some(g.actors[r].id));
    assert_eq!(distance(g.actors[w].pos, (33, 7)), 2);
    assert!(g.hostile(&g.actors[w], &g.actors[r]) && g.hostile(&g.actors[r], &g.actors[w]));
}

#[test]
fn aggressive_never_attacks_its_own_species() {
    let mut g = arena(HIDDEN);
    let a = spawn(&mut g, Species::Wolf, (30, 7), Temperament::Aggressive);
    let b = spawn(&mut g, Species::Wolf, (31, 7), Temperament::Aggressive);
    assert_eq!(g.plan(a), Plan::Prowl);
    assert_eq!(g.plan(b), Plan::Prowl);
    assert!(!g.hostile(&g.actors[a], &g.actors[b]));
    for _ in 0..20 {
        g.enemy_act(a);
        g.enemy_act(b);
        g.mute = false;
    }
    for i in [a, b] {
        assert!(g.actors[i].body.parts.iter().all(|p| p.hp == p.max_hp()));
    }
}

#[test]
fn aggressive_picks_the_nearest_and_the_player_wins_ties() {
    let mut g = arena(HIDDEN);
    let w = spawn(&mut g, Species::Wolf, (30, 7), Temperament::Aggressive);
    let far = spawn(&mut g, Species::Rabbit, (34, 7), Temperament::Skittish);
    let near = spawn(&mut g, Species::Deer, (32, 7), Temperament::Roaming);
    assert_eq!(g.plan(w), Plan::Fight(near));
    g.actors[near].pos = (36, 7);
    assert_eq!(g.plan(w), Plan::Fight(far));
    g.actors[0].pos = (26, 7);
    assert_eq!(g.plan(w), Plan::Fight(0), "the player at the same 4 tiles");
    g.actors[0].pos = (25, 7);
    assert_eq!(g.plan(w), Plan::Fight(far));
}

#[test]
fn aggressive_prowls_when_it_sees_nobody() {
    let mut g = arena(HIDDEN);
    let w = spawn(&mut g, Species::Wolf, (30, 7), Temperament::Aggressive);
    assert_eq!(g.plan(w), Plan::Prowl);
}

// ---- Being hit ----

#[test]
fn any_creature_that_is_hit_fights_whoever_hit_it() {
    for temper in Temperament::ALL {
        let mut g = arena(HIDDEN);
        let d = spawn(&mut g, Species::Deer, (30, 7), temper);
        // The rabbit is no threat by itself, and too far for a deer
        // guarding its ground.
        let r = spawn(&mut g, Species::Rabbit, (37, 7), Temperament::Skittish);
        // (Only an aggressive deer would go for it unprovoked.)
        assert_eq!(g.plan(d) == Plan::Fight(r), temper == Temperament::Aggressive, "{temper:?}");
        toughen(&mut g, d);
        hit(&mut g, r, d);
        assert_eq!(g.actors[d].mind.foe, Some(g.actors[r].id));
        assert_eq!(g.plan(d), Plan::Fight(r), "{temper:?}");
        assert!(g.hostile(&g.actors[d], &g.actors[r]));
    }
}

#[test]
fn a_creature_hit_by_the_player_turns_on_the_player() {
    let mut g = arena((36, 7));
    let d = spawn(&mut g, Species::Deer, (30, 7), Temperament::Roaming);
    let r = spawn(&mut g, Species::Rabbit, (31, 7), Temperament::Skittish);
    toughen(&mut g, d);
    hit(&mut g, r, d);
    assert_eq!(g.plan(d), Plan::Fight(r));
    hit(&mut g, 0, d);
    assert_eq!(g.plan(d), Plan::Fight(0));
}

#[test]
fn a_creature_fighting_the_player_still_fights_back_when_bitten() {
    let mut g = arena((36, 7));
    let d = spawn(&mut g, Species::Deer, (30, 7), Temperament::Roaming);
    let w = spawn(&mut g, Species::Wolf, (31, 7), Temperament::Roaming);
    toughen(&mut g, d);
    g.actors[d].mind.target = YOU;
    hit(&mut g, w, d);
    assert_eq!(g.actors[d].mind.foe, Some(g.actors[w].id));
    assert_eq!(g.plan(d), Plan::Fight(w));
}

#[test]
fn a_creature_gives_up_on_a_foe_it_has_not_seen_for_a_while() {
    let mut g = arena(HIDDEN);
    let w = spawn(&mut g, Species::Wolf, (30, 7), Temperament::Roaming);
    g.actors[w].mind.foe = YOU;
    g.actors[w].mind.since_hit = FORGET_TURNS - 1;
    assert_eq!(g.plan(w), Plan::Fight(0));
    g.actors[w].mind.since_hit = FORGET_TURNS;
    assert_eq!(g.plan(w), Plan::Roam);
    assert_eq!(g.actors[w].mind.foe, None);
}

#[test]
fn a_dead_foe_is_forgotten() {
    let mut g = arena(HIDDEN);
    let w = spawn(&mut g, Species::Wolf, (30, 7), Temperament::Roaming);
    g.actors[w].mind.foe = Some(9_999);
    assert_eq!(g.plan(w), Plan::Roam);
    assert_eq!(g.actors[w].mind.foe, None);
}

// ---- Monster against monster ----

/// A wolf next to a rabbit with the player watching from 5 tiles off;
/// the wolf acts until the rabbit is dead. Returns the game and where
/// the rabbit stood.
fn wolf_kills_rabbit(mulch_chance: i32) -> (Game, (i32, i32)) {
    let mut g = arena((25, 2));
    g.mulch_chance = mulch_chance;
    let w = spawn(&mut g, Species::Wolf, (25, 7), Temperament::Aggressive);
    let r = spawn(&mut g, Species::Rabbit, (26, 7), Temperament::Skittish);
    let rabbit = g.actors[r].id;
    for _ in 0..500 {
        if g.index_of(rabbit).is_none() {
            break;
        }
        assert_eq!(g.plan(w), Plan::Fight(r), "the rabbit is nearer than the player");
        g.enemy_act(w);
        g.mute = false;
    }
    assert!(g.index_of(rabbit).is_none(), "the wolf killed the rabbit");
    (g, (26, 7))
}

#[test]
fn a_monster_killing_a_monster_gives_no_score_and_no_kill() {
    let (g, _) = wolf_kills_rabbit(50);
    assert_eq!(g.score, 0.0);
    assert_eq!(g.kills, 0);
    assert!(logged(&g, "The rabbit is killed by the wolf."));
    assert!(!logged(&g, "points"));
    assert_eq!(g.state, RunState::Playing);
}

#[test]
fn a_monster_kill_drops_parts_or_mulch_as_usual() {
    let (g, at) = wolf_kills_rabbit(100);
    // A clean sever drops its parts whole whatever the mulch roll, so
    // a fight that ends on one can leave nothing to rot.
    if !logged(&g, "is severed") {
        assert!(g.mulch_at(at) > 0, "everything rotted into one pile");
    }
    let (g, at) = wolf_kills_rabbit(0);
    assert_eq!(g.mulch_at(at), 0);
    assert!(g.items_at(at).iter().any(|p| p.name().starts_with("rabbit")), "parts drop intact");
}

#[test]
fn nothing_respawns_after_a_monster_kill() {
    let (g, _) = wolf_kills_rabbit(50);
    assert_eq!(g.actors.len(), 2);
}

#[test]
fn monster_fights_read_correctly_in_the_log() {
    let mut g = arena((25, 2));
    let w = spawn(&mut g, Species::Wolf, (25, 7), Temperament::Aggressive);
    let r = spawn(&mut g, Species::Rabbit, (26, 7), Temperament::Roaming);
    toughen(&mut g, r);
    toughen(&mut g, w);
    for _ in 0..40 {
        g.enemy_act(w);
        g.enemy_act(r);
        g.mute = false;
    }
    assert!(g.log.iter().any(|l| l.starts_with("The wolf bites the rabbit's ")), "{:?}", g.log);
    assert!(g.log.iter().any(|l| l.starts_with("The rabbit bites the wolf's ")), "it bites back: {:?}", g.log);
    assert!(
        g.log.iter().any(|l| l.starts_with("The wolf bites at the rabbit with its wolf head and misses")),
        "{:?}",
        g.log
    );
    let n = g.log.iter().position(|l| l.starts_with("The wolf")).unwrap();
    assert!(
        g.log[n..].iter().all(|l| !l.contains("you") && !l.contains("You")),
        "the player is not in it: {:?}",
        &g.log[n..]
    );
}

#[test]
fn nothing_is_logged_for_fights_the_player_cannot_see() {
    let mut g = arena(HIDDEN);
    let w = spawn(&mut g, Species::Wolf, (30, 7), Temperament::Aggressive);
    let r = spawn(&mut g, Species::Rabbit, (31, 7), Temperament::Roaming);
    toughen(&mut g, r);
    toughen(&mut g, w);
    let n = g.log.len();
    for _ in 0..30 {
        assert!(g.player_act(Action::Wait));
    }
    assert!(hurt(&g, r) && hurt(&g, w), "they fought");
    assert_eq!(g.log[n..], [] as [String; 0]);
}

#[test]
fn a_fight_is_logged_when_the_player_sees_either_side() {
    // The player sees the rabbit at (12, 6) through the door of the
    // west room, but not the wolf beside the wall.
    let mut g = arena((8, 6));
    let w = spawn(&mut g, Species::Wolf, (12, 5), Temperament::Aggressive);
    let r = spawn(&mut g, Species::Rabbit, (12, 6), Temperament::Skittish);
    toughen(&mut g, r);
    assert!(!g.sees(0, (12, 5)) && g.sees(0, (12, 6)));
    // The wolf can't see the player either, so it goes for the rabbit.
    assert_eq!(g.plan(w), Plan::Fight(r));
    for _ in 0..10 {
        g.enemy_act(w);
        g.mute = false;
    }
    assert!(logged(&g, "The wolf bites"));
}

/// A tile that sees (30, 7) and (31, 7) from 5 tiles away.
const WATCHING: (i32, i32) = (27, 2);

/// The player out of sight in the west room; an aggressive `a` next
/// to a roaming `b` in the big room, both with HP to spare. Returns
/// their indices.
fn unseen_pair(a: Species, b: Species) -> (Game, usize, usize) {
    let mut g = arena(HIDDEN);
    let a = spawn(&mut g, a, (30, 7), Temperament::Aggressive);
    let b = spawn(&mut g, b, (31, 7), Temperament::Roaming);
    for i in [a, b] {
        g.actors[i].body.parts.iter_mut().for_each(|p| p.hp += 500);
    }
    (g, a, b)
}

#[test]
fn poison_from_an_unseen_fight_makes_no_noise() {
    let (mut g, _, r) = unseen_pair(Species::Snake, Species::Rabbit);
    let n = g.log.len();
    let mut poisoned = false;
    for _ in 0..40 {
        assert!(g.player_act(Action::Wait));
        poisoned |= g.actors[r].status.has(StatusKind::Poison);
    }
    assert!(poisoned, "the snake's bite poisoned the rabbit");
    assert_eq!(g.log[n..], [] as [String; 0]);
}

#[test]
fn bursts_and_stuns_in_an_unseen_fight_make_no_noise() {
    for (a, b) in [
        (Species::Harpy, Species::Deer),
        (Species::Mandrake, Species::Wolf),
        (Species::GiantSpider, Species::Wolf),
        (Species::Basilisk, Species::Wolf),
    ] {
        let (mut g, _, _) = unseen_pair(a, b);
        let n = g.log.len();
        for _ in 0..40 {
            assert!(g.player_act(Action::Wait));
        }
        assert_eq!(g.log[n..], [] as [String; 0], "{a:?} against {b:?}");
    }
}

#[test]
fn the_same_fights_are_logged_in_sight() {
    for (a, b, line) in [
        (Species::Snake, Species::Rabbit, "Poison eats at the rabbit's "),
        (Species::Harpy, Species::Deer, "The harpy lets out a shriek!"),
    ] {
        let (mut g, _, _) = unseen_pair(a, b);
        g.actors[0].pos = WATCHING;
        assert!(g.sees(0, (30, 7)) && g.sees(0, (31, 7)));
        toughen(&mut g, 0);
        for _ in 0..40 {
            g.actors[0].energy = 0;
            g.run_ticks();
        }
        assert!(logged(&g, line), "{a:?} against {b:?}");
    }
}

#[test]
fn the_players_own_poison_is_reported_out_of_sight() {
    let mut g = arena(HIDDEN);
    let r = spawn(&mut g, Species::Rabbit, (30, 7), Temperament::Roaming);
    let head = g.actors[r].body.parts[0].id;
    // Poison spreads over random parts (elemental damage, section 6) and
    // spares a part at 1 HP, so enough of it to be sure some lands.
    g.actors[r].status.add(Status {
        kind: StatusKind::Poison,
        power: 20,
        turns: 3,
        source: "you",
        part: Some(head),
        fresh: false,
        uses: 0,
    });
    assert!(g.player_act(Action::Wait));
    assert!(logged(&g, "Poison eats at the rabbit's "), "{:?}", g.log);
    // And it scores when it kills. Poison can't kill any more (it
    // leaves every part 1 HP), so the player's bleeding does it.
    let r = g.actors.iter().position(|a| a.species == Some(Species::Rabbit)).unwrap();
    g.actors[r].status.add(Status {
        kind: StatusKind::Bleed,
        power: 1000,
        turns: 3,
        source: "you",
        part: Some(head),
        fresh: false,
        uses: 0,
    });
    for _ in 0..3 {
        g.player_act(Action::Wait);
    }
    assert_eq!(g.kills, 1);
    assert!(logged(&g, "The rabbit dies. +"));
}

#[test]
fn a_creature_killed_by_another_creatures_bleeding_gives_no_score() {
    let mut g = arena(WATCHING);
    let r = spawn(&mut g, Species::Rabbit, (30, 7), Temperament::Skittish);
    let head = g.actors[r].body.parts[0].id;
    // Bleeding, not poison: poison never takes a part below 1 HP now.
    g.actors[r].status.add(Status {
        kind: StatusKind::Bleed,
        power: 1000,
        turns: 3,
        source: "snake",
        part: Some(head),
        fresh: false,
        uses: 0,
    });
    let id = g.actors[r].id;
    g.end_turn_effects(id);
    assert!(g.index_of(id).is_none());
    assert_eq!((g.kills, g.score), (0, 0.0));
    assert!(logged(&g, "The rabbit is killed by the snake."));
}

#[test]
fn no_line_of_a_monster_fight_speaks_of_the_player() {
    let pairs = [
        (Species::Snake, Species::Rabbit),
        (Species::Harpy, Species::Deer),
        (Species::Wolf, Species::Porcupine),
        (Species::GiantSpider, Species::Wolf),
        (Species::Mandrake, Species::Wolf),
        (Species::GiantRhinocerosBeetle, Species::Fox),
        (Species::Unicorn, Species::Salamander),
        (Species::Pixie, Species::Bear),
        (Species::Skunk, Species::Lion),
        (Species::Chupacabra, Species::Yeti),
        (Species::Manticore, Species::GiantTarantula),
        (Species::Ghoul, Species::GiantMoth),
    ];
    for (a, b) in pairs {
        // A fight in full view that leaves the player alone (no roar or
        // cloud of dust reaches them) and says enough to judge.
        let lines = crate::test_util::find_seed(1..60, |seed| {
            let (mut g, _, _) = unseen_pair(a, b);
            g.rng = Rng::new(seed);
            g.actors[0].pos = WATCHING;
            assert!(g.sees(0, (30, 7)) && g.sees(0, (31, 7)));
            toughen(&mut g, 0);
            let n = g.log.len();
            for _ in 0..30 {
                g.actors[0].energy = 0;
                g.run_ticks();
                if hurt(&g, 0) || !g.actors[0].status.list.is_empty() {
                    return None;
                }
            }
            let lines = g.log.split_off(n);
            (lines.len() >= 5).then_some(lines)
        });
        for l in &lines {
            assert!(!l.to_lowercase().contains("you"), "{a:?} against {b:?}: {l}");
        }
    }
}

// ---- Gear, tier 1 ----

#[test]
fn tier_1_throws_a_held_knife_at_range_then_fights_on() {
    let mut g = arena((20, 7));
    toughen(&mut g, 0);
    let gh = spawn(&mut g, Species::Ghoul, (24, 7), Temperament::Aggressive);
    assert_eq!(g.tier_of(&g.actors[gh]), 1);
    arm(&mut g, gh, &KNIFE);
    g.enemy_act(gh);
    assert!(logged(&g, "The ghoul throws its knife at you."));
    assert!(g.actors[gh].body.grips.is_empty());
    assert_eq!(g.actors[gh].pos, (24, 7), "the throw was its turn");
    assert_eq!(g.floor_gear.len(), 1);
    assert!(distance(g.floor_gear[0].0, (20, 7)) <= 1, "the knife lies by the player");
    // Then it closes in and bumps.
    g.enemy_act(gh);
    assert_eq!(distance(g.actors[gh].pos, (20, 7)), 3);
    g.actors[gh].pos = (21, 7);
    let n = g.log.len();
    g.enemy_act(gh);
    assert!(g.log[n..].iter().any(|l| l.starts_with("The ghoul ")), "{:?}", &g.log[n..]);
}

#[test]
fn tier_1_keeps_a_weapon_that_is_not_for_throwing() {
    let mut g = arena((20, 7));
    let gh = spawn(&mut g, Species::Ghoul, (24, 7), Temperament::Aggressive);
    arm(&mut g, gh, &CLUB);
    g.enemy_act(gh);
    assert!(holds(&g, gh, &CLUB));
    assert_eq!(distance(g.actors[gh].pos, (20, 7)), 3);
}

#[test]
fn tier_1_holding_a_launcher_throws_the_launcher_and_never_loads() {
    let mut g = arena((20, 7));
    toughen(&mut g, 0);
    let gh = spawn(&mut g, Species::Ghoul, (24, 7), Temperament::Aggressive);
    arm(&mut g, gh, &SHORTBOW);
    pack_ammo(&mut g, gh, &ARROWS, 8);
    g.enemy_act(gh);
    assert!(logged(&g, "The ghoul throws its shortbow at you."));
    assert!(!logged(&g, "loads"));
    assert!(g.actors[gh].body.grips.is_empty());
    assert_eq!(g.actors[gh].mind.pack.len(), 1, "it still carries the arrows");
    assert_eq!(g.actors[gh].mind.pack[0].count, 8);
    let bow = g.floor_gear.iter().find(|(_, x)| std::ptr::eq(x.def, &SHORTBOW)).expect("the bow lies on the floor");
    assert!(bow.1.loaded.is_none());
}

#[test]
fn tier_1_out_of_throwing_range_walks_up_without_loading() {
    let mut g = arena((20, 7));
    let gh = spawn(&mut g, Species::Ghoul, (28, 7), Temperament::Aggressive);
    arm(&mut g, gh, &SHORTBOW);
    pack_ammo(&mut g, gh, &ARROWS, 8);
    g.enemy_act(gh);
    assert_eq!(distance(g.actors[gh].pos, (20, 7)), 7);
    assert!(g.actors[gh].body.grips[0].gear.loaded.is_none());
    assert!(
        g.enemy_ranged(&g.actors[gh]).iter().all(|r| r.label == "throw shortbow"),
        "{:?}",
        g.enemy_ranged(&g.actors[gh])
    );
}

#[test]
fn a_tier_1_drops_its_ammo_when_it_dies() {
    let mut g = arena((20, 7));
    let gh = spawn(&mut g, Species::Ghoul, (24, 7), Temperament::Aggressive);
    arm(&mut g, gh, &SHORTBOW);
    pack_ammo(&mut g, gh, &ARROWS, 8);
    let head = g.actors[gh].body.parts[0].id;
    g.cut(gh, head, "you", Cut::Destroy);
    assert_eq!(g.kills, 1);
    let here: Vec<String> = g.gear_at((24, 7)).iter().map(|x| x.label()).collect();
    assert!(here.contains(&"8 arrows".to_string()), "{here:?}");
    assert!(here.contains(&"shortbow (empty)".to_string()), "{here:?}");
}

#[test]
fn spawned_launchers_come_with_ammo_by_tier() {
    let mut g = arena(HIDDEN);
    g.enemy_gear_chance = 100;
    let (mut t1, mut t2) = (0, 0);
    for i in 0..400 {
        let species = if i % 2 == 0 { Species::Ghoul } else { Species::Ape };
        let id = g.add_test_enemy(species, (30, 7));
        let a = g.actor(id).unwrap();
        let Some(l) = a.body.grips.iter().find_map(|x| x.gear.launcher()) else {
            // Item generation: or a thing made only to be thrown.
            assert!(
                a.mind.pack.iter().all(super::item_ranged::thrown_only),
                "only launchers and throwables come with a pack"
            );
            assert!(a.mind.pack.len() <= 1);
            g.actors.truncate(1);
            continue;
        };
        assert_eq!(a.mind.pack.len(), 1);
        let ammo = &a.mind.pack[0];
        assert_eq!(ammo.def.ammo.map(|x| x.kind), Some(l.ammo), "ammo that fits");
        if species == Species::Ghoul {
            t1 += 1;
            assert_eq!(ammo.count, items::AMMO_STACK);
        } else {
            t2 += 1;
            assert!((ENEMY_AMMO.0..=ENEMY_AMMO.1).contains(&(ammo.count as i32)), "{}", ammo.count);
        }
        g.actors.truncate(1);
    }
    assert!(t1 > 5 && t2 > 5, "launchers seen: {t1} tier 1, {t2} tier 2");
}

// ---- Gear, tier 2 ----

/// An aggressive ape (tier 2) with a shortbow and `arrows` in its
/// pack, `d` tiles east of the player.
fn archer(d: i32, arrows: u32) -> (Game, usize) {
    let mut g = arena((20, 7));
    toughen(&mut g, 0);
    let a = spawn(&mut g, Species::Ape, (20 + d, 7), Temperament::Aggressive);
    assert_eq!(g.tier_of(&g.actors[a]), 2);
    arm(&mut g, a, &SHORTBOW);
    if arrows > 0 {
        pack_ammo(&mut g, a, &ARROWS, arrows);
    }
    (g, a)
}

#[test]
fn tier_2_loads_for_a_turn_then_fires() {
    let (mut g, a) = archer(6, 5);
    g.enemy_act(a);
    assert!(logged(&g, "The ape loads its shortbow (5 arrows)."));
    assert!(g.actors[a].mind.pack.is_empty());
    assert_eq!(g.actors[a].body.grips[0].gear.loaded.as_ref().map(|x| x.count), Some(5));
    assert_eq!(g.actors[a].pos, (26, 7), "loading was its whole turn");
    assert!(!logged(&g, "shoots"));
    g.enemy_act(a);
    assert!(logged(&g, "The ape shoots its shortbow at you."));
    assert_eq!(g.actors[a].body.grips[0].gear.loaded.as_ref().map(|x| x.count), Some(4));
    assert_eq!(g.actors[a].pos, (26, 7));
    // The arrow is somewhere by the player, unless it broke.
    assert!(g
        .floor_gear
        .iter()
        .all(|(p, x)| std::ptr::eq(x.def, &ARROWS) && x.count == 1 && distance(*p, (20, 7)) <= 1));
    assert!(g.floor_gear.len() == 1 || logged(&g, "The arrow breaks."));
}

#[test]
fn tier_2_fires_until_its_ammo_is_gone() {
    let (mut g, a) = archer(6, 3);
    for _ in 0..4 {
        g.enemy_act(a);
    }
    assert_eq!(g.log.iter().filter(|l| l.contains("shoots its shortbow at you")).count(), 3);
    assert!(g.actors[a].body.grips[0].gear.loaded.is_none());
}

#[test]
fn tier_2_out_of_ammo_throws_the_launcher_then_fights_hand_to_hand() {
    let (mut g, a) = archer(4, 0);
    assert!(g.enemy_ranged(&g.actors[a]).iter().any(|r| r.label == "throw shortbow"));
    g.enemy_act(a);
    assert!(logged(&g, "The ape throws its shortbow at you."));
    assert!(g.actors[a].body.grips.is_empty());
    assert_eq!(g.actors[a].pos, (24, 7));
    g.enemy_act(a);
    assert_eq!(distance(g.actors[a].pos, (20, 7)), 3, "then it closes in");
    g.actors[a].pos = (21, 7);
    let n = g.log.len();
    g.enemy_act(a);
    assert!(
        g.log[n..].iter().any(|l| l.starts_with("The ape punches") || l.starts_with("The ape bites")),
        "{:?}",
        &g.log[n..]
    );
}

#[test]
fn tier_2_steps_back_when_the_target_closes_in_if_it_is_as_fast() {
    let (mut g, a) = archer(1, 5);
    slow_player(&mut g);
    g.enemy_act(a);
    assert_eq!(distance(g.actors[a].pos, (20, 7)), 2, "it backs off");
    g.enemy_act(a);
    assert!(logged(&g, "The ape loads its shortbow"));
    g.enemy_act(a);
    assert!(logged(&g, "The ape shoots its shortbow at you."));
}

#[test]
fn tier_2_slower_than_its_target_stands_and_fights() {
    let (mut g, a) = archer(1, 5);
    assert!(g.actor_speed(&g.actors[a]) < g.actor_speed(g.player()));
    g.enemy_act(a);
    assert_eq!(g.actors[a].pos, (21, 7));
    assert!(g.log.iter().any(|l| l.starts_with("The ape ")), "it attacks: {:?}", g.log);
}

#[test]
fn tier_2_with_no_room_to_step_back_fights() {
    // The ape stands in the corner of the west room.
    let mut g = arena((2, 2));
    toughen(&mut g, 0);
    slow_player(&mut g);
    let a = spawn(&mut g, Species::Ape, (1, 1), Temperament::Aggressive);
    arm(&mut g, a, &SHORTBOW);
    pack_ammo(&mut g, a, &ARROWS, 5);
    g.enemy_act(a);
    assert_eq!(g.actors[a].pos, (1, 1));
    assert!(g.log.iter().any(|l| l.starts_with("The ape ")), "it attacks: {:?}", g.log);
}

/// A kitsune (tier 2, burns at 1 to 3 tiles, faster than a human)
/// `d` tiles east of the player, its fire just used.
fn spent_kitsune(d: i32) -> (Game, usize) {
    let mut g = arena((20, 7));
    toughen(&mut g, 0);
    let k = spawn(&mut g, Species::Kitsune, (20 + d, 7), Temperament::Aggressive);
    let (part, r) = g.actors[k].body.parts.iter().find_map(|p| p.def.ranged.as_ref().map(|r| (p.id, r))).unwrap();
    assert_eq!(r.range.max, 3);
    g.actors[k].status.use_charge(part, r.charges, r.recharge);
    (g, k)
}

#[test]
fn tier_2_holds_at_its_longest_range_while_it_recharges() {
    let (mut g, k) = spent_kitsune(3);
    g.enemy_act(k);
    assert_eq!(g.actors[k].pos, (23, 7));
}

#[test]
fn tier_2_backs_off_to_its_longest_range_while_it_recharges() {
    let (mut g, k) = spent_kitsune(2);
    g.enemy_act(k);
    assert_eq!(distance(g.actors[k].pos, (20, 7)), 3);
}

#[test]
fn tier_2_beyond_its_range_closes_in() {
    let (mut g, k) = spent_kitsune(6);
    g.actors[k].motion.last_leap = None;
    g.enemy_act(k);
    assert!(distance(g.actors[k].pos, (20, 7)) < 6);
}

#[test]
fn tier_2_fires_its_natural_shot_when_ready() {
    let (mut g, k) = spent_kitsune(3);
    g.actors[k].status = Default::default();
    g.enemy_act(k);
    assert!(g.log.iter().any(|l| l.starts_with("The kitsune burns")), "{:?}", g.log);
}

#[test]
fn tier_1_does_not_kite() {
    // A drake (tier 1) scorches at 1 to 3 tiles; recharging, it
    // charges in instead of keeping its distance.
    let mut g = arena((20, 7));
    slow_player(&mut g);
    let d = spawn(&mut g, Species::Drake, (22, 7), Temperament::Aggressive);
    let (part, r) = g.actors[d].body.parts.iter().find_map(|p| p.def.ranged.as_ref().map(|r| (p.id, r))).unwrap();
    g.actors[d].status.use_charge(part, r.charges, r.recharge);
    g.enemy_act(d);
    assert_eq!(distance(g.actors[d].pos, (20, 7)), 1);
}

#[test]
fn tier_2_throws_a_throwing_weapon_only_with_another_weapon_in_hand() {
    let mut g = arena((20, 7));
    toughen(&mut g, 0);
    let a = spawn(&mut g, Species::Ape, (24, 7), Temperament::Aggressive);
    arm(&mut g, a, &KNIFE);
    g.enemy_act(a);
    assert!(holds(&g, a, &KNIFE), "its only weapon stays in hand");
    assert_eq!(distance(g.actors[a].pos, (20, 7)), 3);
    assert!(g.enemy_ranged(&g.actors[a]).is_empty());
    arm(&mut g, a, &CLUB);
    assert!(g.enemy_ranged(&g.actors[a]).iter().any(|r| r.label == "throw knife"));
    g.enemy_act(a);
    assert!(logged(&g, "The ape throws its knife at you."));
    assert!(holds(&g, a, &CLUB) && !holds(&g, a, &KNIFE));
    g.enemy_act(a);
    assert!(holds(&g, a, &CLUB), "a club is not for throwing");
    assert_eq!(distance(g.actors[a].pos, (20, 7)), 2);
}

#[test]
fn tier_2_with_two_throwing_weapons_keeps_the_last() {
    let mut g = arena((20, 7));
    toughen(&mut g, 0);
    let a = spawn(&mut g, Species::Ape, (24, 7), Temperament::Aggressive);
    arm(&mut g, a, &KNIFE);
    arm(&mut g, a, &KNIFE);
    g.enemy_act(a);
    g.enemy_act(a);
    assert_eq!(g.actors[a].body.grips.len(), 1);
}

#[test]
fn tier_2_never_picks_up_floor_gear() {
    let mut g = arena(HIDDEN);
    let a = spawn(&mut g, Species::Ape, (30, 7), Temperament::Aggressive);
    for def in [&KNIFE, &SHORTBOW, &ARROWS] {
        let gear = Gear::new(g.ids().next(), def);
        g.floor_gear.push(((30, 7), gear));
    }
    g.mulch_piles.push(((30, 7), 50));
    for _ in 0..30 {
        g.actors[a].pos = (30, 7);
        g.enemy_act(a);
        g.mute = false;
    }
    assert_eq!(g.floor_gear.len(), 3);
    assert_eq!(g.mulch_at((30, 7)), 50);
    let ape = &g.actors[a];
    assert!(ape.mind.pack.is_empty() && ape.body.grips.is_empty() && ape.mind.mulch == 0);
}

#[test]
fn a_sling_works_like_a_bow_for_tier_2() {
    let mut g = arena((20, 7));
    toughen(&mut g, 0);
    let a = spawn(&mut g, Species::Ape, (25, 7), Temperament::Aggressive);
    arm(&mut g, a, &SLING);
    pack_ammo(&mut g, a, &STONES, 4);
    assert_eq!(g.enemy_ranged(&g.actors[a])[0].label, "sling (4 shots)");
    assert_eq!(g.enemy_ranged(&g.actors[a])[0].ready_in, 1);
    g.enemy_act(a);
    assert_eq!(g.enemy_ranged(&g.actors[a])[0].ready_in, 0);
    assert!(g.enemy_ranged(&g.actors[a])[0].can_hit_now);
    g.enemy_act(a);
    assert!(logged(&g, "The ape slings its sling at you."));
    assert_eq!(g.enemy_ranged(&g.actors[a])[0].label, "sling (3 shots)");
}

// ---- Tier 3 ----

/// Tier 3 still counts as aggressive whatever its species rolled
/// (tier 3 handoff B9: it hunts, but picks its fights). This
/// mastermind measures up to a human player (0.8x or more), so it
/// hunts; a weaker one avoids the player (src/tests/t3_ai_tests.rs).
#[test]
fn tier_3_is_aggressive_whatever_its_species_rolled() {
    let mut g = arena((20, 7));
    let m = mastermind(&mut g, (30, 7));
    assert!(
        g.actors[m].body.total_effectiveness()
            >= crate::game::tier3_ai::T3AI_WEAK_RATIO * g.actors[0].body.total_effectiveness()
    );
    for t in Temperament::ALL {
        g.actors[m].mind.fixed = Some(t);
        assert_eq!(g.temperament_of(&g.actors[m]), Temperament::Aggressive);
    }
    g.actors[m].mind.fixed = None;
    assert_eq!(g.temperament_of(&g.actors[m]), Temperament::Aggressive);
    assert_eq!(g.plan(m), Plan::Fight(0));
}

#[test]
fn tier_3_picks_up_gear_then_equips_it() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let knife = Gear::new(g.ids().next(), &KNIFE);
    g.floor_gear.push(((30, 7), knife));
    g.enemy_act(m);
    assert!(g.floor_gear.is_empty());
    assert_eq!(g.actors[m].mind.pack.len(), 1);
    assert_eq!(g.actors[m].pos, (30, 7), "picking up took its turn");
    g.enemy_act(m);
    assert!(holds(&g, m, &KNIFE));
    assert!(g.actors[m].mind.pack.is_empty());
    assert_eq!(g.actors[m].pos, (30, 7), "equipping took its turn");
    assert_eq!(g.actors[m].mind.extra_cost, 0);
}

#[test]
fn tier_3_walks_to_loot_it_can_see() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let club = Gear::new(g.ids().next(), &CLUB);
    g.floor_gear.push(((34, 7), club));
    for _ in 0..6 {
        g.enemy_act(m);
        g.mute = false;
    }
    assert!(holds(&g, m, &CLUB));
}

#[test]
fn tier_3_swaps_a_weaker_weapon_for_a_better_one() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    arm(&mut g, m, &CLUB);
    arm(&mut g, m, &CLUB);
    let sword = Gear::new(g.ids().next(), &items::SHORT_SWORD);
    g.actors[m].mind.pack.push(sword);
    g.enemy_act(m);
    assert!(holds(&g, m, &items::SHORT_SWORD) && holds(&g, m, &CLUB));
    assert_eq!(g.actors[m].mind.pack.len(), 1, "the club it let go of is a spare now");
    assert!(std::ptr::eq(g.actors[m].mind.pack[0].def, &CLUB));
    // Nothing better left: it keeps what it holds.
    g.enemy_act(m);
    assert!(holds(&g, m, &items::SHORT_SWORD) && holds(&g, m, &CLUB));
}

#[test]
fn tier_3_takes_a_launcher_with_its_ammo_and_fires_it() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    for def in [&ARROWS, &SHORTBOW] {
        let gear = Gear::new(g.ids().next(), def);
        g.floor_gear.push(((30, 7), gear));
    }
    for _ in 0..3 {
        g.enemy_act(m);
        g.mute = false;
    }
    assert!(holds(&g, m, &SHORTBOW), "pack {:?}", g.actors[m].mind.pack);
    // The player shows up 6 tiles away.
    g.actors[0].pos = (24, 7);
    toughen(&mut g, 0);
    g.enemy_act(m);
    g.enemy_act(m);
    assert!(logged(&g, "loads its shortbow") && logged(&g, "The ape shoots its shortbow at you."), "{:?}", g.log);
}

#[test]
fn tier_3_wears_armour_it_finds() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let helmet = Gear::new(g.ids().next(), &items::HELMET);
    g.floor_gear.push(((30, 7), helmet));
    g.enemy_act(m);
    g.enemy_act(m);
    assert!(g.actors[m]
        .body
        .parts
        .iter()
        .any(|p| p.armour.as_ref().is_some_and(|a| std::ptr::eq(a.def, &items::HELMET))));
}

#[test]
fn tier_3_carries_no_more_than_its_hands_allow() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let room = g.actors[m].body.carry_capacity();
    assert!(room > 0);
    // More cuirasses than it can carry (it wears the first).
    for _ in 0..room + 6 {
        let gear = Gear::new(g.ids().next(), &items::CUIRASS);
        g.floor_gear.push(((30, 7), gear));
    }
    for _ in 0..3 * room + 20 {
        g.actors[m].pos = (30, 7);
        g.enemy_act(m);
        g.mute = false;
    }
    assert_eq!(g.actors[m].mind.pack.len(), room);
    assert!(!g.floor_gear.is_empty());
}

#[test]
fn tier_3_grafts_a_part_into_an_empty_slot_in_one_turn() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let arm_id = g.actors[m].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
    g.actors[m].body.sever(arm_id);
    let before = g.actors[m].body.parts.len();
    let limb = loose_limb(&mut g, false);
    let id = limb.id;
    g.floor.push(((30, 7), limb));
    g.enemy_act(m);
    assert!(g.actors[m].body.part(id).is_some(), "even the worst limb beats none");
    assert_eq!(g.actors[m].body.parts.len(), before + 1);
    assert!(g.floor.is_empty());
    assert_eq!(g.actors[m].mind.extra_cost, 0, "1 turn");
}

#[test]
fn tier_3_swaps_in_a_better_part_for_5_turns() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let limb = loose_limb(&mut g, true);
    let id = limb.id;
    let weakest = g.actors[m]
        .body
        .parts
        .iter()
        .filter(|p| p.category() == Category::Limb)
        .map(|p| p.effectiveness())
        .fold(f32::MAX, f32::min);
    assert!(limb.effectiveness() > weakest);
    let before = g.actors[m].body.total_effectiveness();
    g.floor.push(((30, 7), limb));
    g.enemy_act(m);
    assert!(g.actors[m].body.part(id).is_some());
    assert!(g.actors[m].body.total_effectiveness() > before);
    assert_eq!(g.actors[m].mind.extra_cost, SWAP_COST - TURN, "5 turns in all");
    assert!(g.floor.iter().all(|(p, _)| *p == (30, 7)), "the old limb lies where it stood");
    assert!(!g.floor.is_empty());
}

#[test]
fn slow_tier_3_never_swaps_in_a_part_that_leaves_its_body_weaker() {
    // Every limb in the game, one at a time: whatever it takes, it
    // ends up stronger and keeps the weapon in its hand.
    let (mut swapped, mut left) = (0, 0);
    for s in Species::ALL {
        let mut g = arena(HIDDEN);
        let mut donor = s.body(g.ids());
        let Some(id) = donor.parts.iter().find(|p| p.category() == Category::Limb).map(|p| p.id) else { continue };
        let limb = donor.sever(id).into_iter().find(|p| p.id == id).unwrap();
        let m = mastermind(&mut g, (30, 7));
        arm(&mut g, m, &CLUB);
        arm(&mut g, m, &CLUB);
        let before = g.actors[m].body.total_effectiveness();
        let (id, name) = (limb.id, limb.name());
        g.floor.push(((30, 7), limb));
        g.enemy_act(m);
        if g.actors[m].body.part(id).is_some() {
            swapped += 1;
            assert!(g.actors[m].body.total_effectiveness() > before, "worse off with the {name}");
        } else {
            left += 1;
            assert_eq!(g.actors[m].body.total_effectiveness(), before);
        }
        g.actors[m].body.check_grips();
        assert_eq!(g.actors[m].body.grips.len(), 2, "lost a weapon to take the {name}");
    }
    assert!(swapped > 0 && left > 0, "{swapped} swapped, {left} left");
}

#[test]
fn a_swap_keeps_a_tier_3_creature_busy_for_5_turns() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let limb = loose_limb(&mut g, true);
    g.floor.push(((30, 7), limb));
    g.actors[m].energy = ACT_THRESHOLD;
    g.actors[0].energy = 0;
    g.run_ticks();
    let speed = g.actor_speed(&g.actors[m]);
    let e = g.actors[m].energy;
    // It paid 5 turns, then gained energy until the player's turn: at
    // most one tick per player tick, at its speed after the swap (the
    // best limb is a fast leg now, so it can be over 100).
    let p_speed = g.actor_speed(&g.actors[0]).max(1);
    let ticks = (TURN + p_speed - 1) / p_speed;
    let paid = ACT_THRESHOLD - SWAP_COST;
    assert!((paid..=paid + ticks * speed).contains(&e) && e < -2 * TURN, "energy {e} (speed {speed})");
    assert_eq!(g.actors[m].mind.extra_cost, 0);
}

#[test]
fn tier_3_leaves_a_worse_part_on_the_floor() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let limb = loose_limb(&mut g, false);
    let weakest = g.actors[m]
        .body
        .parts
        .iter()
        .filter(|p| p.category() == Category::Limb)
        .map(|p| p.effectiveness())
        .fold(f32::MAX, f32::min);
    assert!(limb.effectiveness() < weakest);
    g.floor.push(((30, 7), limb));
    let parts: Vec<PartId> = g.actors[m].body.parts.iter().map(|p| p.id).collect();
    for _ in 0..5 {
        g.actors[m].pos = (30, 7);
        g.enemy_act(m);
        g.mute = false;
    }
    assert_eq!(g.floor.len(), 1);
    assert_eq!(g.actors[m].body.parts.iter().map(|p| p.id).collect::<Vec<_>>(), parts);
}

#[test]
fn tier_3_never_swaps_its_heads() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let mut donor = Species::Dragon.body(g.ids());
    let head = donor.parts[0].id;
    let head = donor.sever(head).into_iter().find(|p| p.id == head).unwrap();
    g.floor.push(((30, 7), head));
    g.enemy_act(m);
    assert_eq!(g.floor.len(), 1);
}

#[test]
fn tier_3_heals_with_mulch() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    let torso = g.actors[m].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    g.actors[m].body.damage(torso, 6);
    let cost = g.actors[m].body.part(torso).unwrap().heal_cost();
    assert!(cost > 0);
    // Too poor: nothing happens.
    g.actors[m].mind.mulch = cost - 1;
    g.enemy_act(m);
    assert!(g.actors[m].body.part(torso).is_some_and(|p| p.hp == p.max_hp() - 6));
    g.actors[m].pos = (30, 7);
    g.actors[m].mind.mulch = cost + 3;
    g.enemy_act(m);
    assert!(g.actors[m].body.part(torso).is_some_and(|p| p.hp == p.max_hp()));
    assert_eq!(g.actors[m].mind.mulch, 3);
    assert_eq!(g.actors[m].pos, (30, 7), "healing took its turn");
}

#[test]
fn tier_3_heals_in_a_fight_while_its_target_is_not_next_to_it() {
    let mut g = arena((20, 7));
    let m = mastermind(&mut g, (24, 7));
    let torso = g.actors[m].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    g.actors[m].body.damage(torso, 6);
    g.actors[m].mind.mulch = 1000;
    g.enemy_act(m);
    assert!(logged(&g, "mulch and heals its ape torso."), "{:?}", g.log);
    assert_eq!(g.actors[m].pos, (24, 7));
    // Next to its target it fights instead.
    g.actors[m].body.damage(torso, 6);
    g.actors[m].pos = (21, 7);
    g.enemy_act(m);
    assert!(g.actors[m].body.part(torso).is_some_and(|p| p.hp < p.max_hp()));
}

#[test]
fn tier_3_gathers_mulch_it_walks_over() {
    let mut g = arena(HIDDEN);
    let m = mastermind(&mut g, (30, 7));
    g.mulch_piles.push(((32, 7), 9));
    g.enemy_act(m);
    g.enemy_act(m);
    assert_eq!(g.actors[m].pos, (32, 7));
    assert_eq!(g.actors[m].mind.mulch, 9);
    assert_eq!(g.mulch_at((32, 7)), 0);
}

#[test]
fn a_tier_3_drops_what_it_carried_when_it_dies() {
    let mut g = arena((20, 7));
    let m = mastermind(&mut g, (24, 7));
    arm(&mut g, m, &CLUB);
    let knife = Gear::new(g.ids().next(), &KNIFE);
    g.actors[m].mind.pack.push(knife);
    g.actors[m].mind.mulch = 7;
    g.mulch_chance = 0;
    let heads: Vec<PartId> =
        g.actors[m].body.parts.iter().filter(|p| p.category() == Category::Head).map(|p| p.id).collect();
    let id = g.actors[m].id;
    for h in heads {
        if let Some(i) = g.index_of(id) {
            g.cut(i, h, "you", Cut::Destroy);
        }
    }
    assert!(g.index_of(id).is_none());
    let here: Vec<String> = g.gear_at((24, 7)).iter().map(|x| x.label()).collect();
    assert!(here.contains(&"club".to_string()) && here.contains(&"knife".to_string()), "{here:?}");
    assert_eq!(g.mulch_at((24, 7)), 7);
}

/// A dragon (tier 3, roasts at 1 to 4 tiles) 4 tiles west of the
/// player with a creature of `species` between them. Returns the
/// dragon's and the blocker's index.
fn dragon_with_blocker(species: Species) -> (Game, usize, usize) {
    let mut g = arena((24, 7));
    toughen(&mut g, 0);
    let d = spawn(&mut g, Species::Dragon, (20, 7), Temperament::Aggressive);
    assert_eq!(g.tier_of(&g.actors[d]), 3);
    let b = spawn(&mut g, species, (22, 7), Temperament::Roaming);
    toughen(&mut g, b);
    (g, d, b)
}

fn roast_ready(g: &Game, d: usize) -> bool {
    let a = &g.actors[d];
    a.body.ranged_attacks().iter().all(|atk| g.natural_unready(a, atk).is_none())
}

#[test]
fn tier_3_wont_fire_through_a_strong_creature_in_the_way() {
    // A gorilla: near a dragon's strength (a bear fell under half of
    // it at the 2026-12-20 re-price).
    let (mut g, d, b) = dragon_with_blocker(Species::Gorilla);
    let (mine, theirs) = (g.actors[d].body.total_effectiveness(), g.actors[b].body.total_effectiveness());
    assert!(theirs >= T3_IGNORE_RATIO * mine);
    assert!(!g.clear_shot(d, 0));
    g.fight(d, 0);
    assert!(roast_ready(&g, d), "it held its fire");
    assert!(!hurt(&g, b));
    assert_ne!(g.actors[d].pos, (20, 7), "and moved instead");
}

#[test]
fn tier_3_fires_through_a_much_weaker_creature() {
    let (mut g, d, b) = dragon_with_blocker(Species::Rat);
    let (mine, theirs) = (g.actors[d].body.total_effectiveness(), g.actors[b].body.total_effectiveness());
    assert!(theirs < T3_IGNORE_RATIO * mine);
    assert!(g.clear_shot(d, 0));
    g.fight(d, 0);
    assert!(!roast_ready(&g, d), "it roasted");
    assert!(g.log.iter().any(|l| l.starts_with("The dragon roasts")), "{:?}", g.log);
}

#[test]
fn tier_3_fires_when_nothing_is_in_the_way() {
    let (mut g, d, b) = dragon_with_blocker(Species::Bear);
    g.actors[b].pos = (22, 8);
    assert!(g.clear_shot(d, 0));
    g.fight(d, 0);
    assert!(!roast_ready(&g, d));
}

#[test]
fn tiers_1_and_2_fire_whoever_is_in_the_way() {
    for species in [Species::Drake, Species::Kitsune] {
        let mut g = arena((23, 7));
        toughen(&mut g, 0);
        let s = spawn(&mut g, species, (20, 7), Temperament::Aggressive);
        assert!(g.tier_of(&g.actors[s]) < 3);
        let b = spawn(&mut g, Species::Bear, (21, 7), Temperament::Roaming);
        toughen(&mut g, b);
        g.fight(s, 0);
        assert!(!roast_ready(&g, s), "the {species:?} fired");
    }
}

// ---- Line of fire ----

/// A drake 3 tiles west of the player (in scorching range) with a
/// tough elephant right in front of it. Returns their indices.
fn drake_elephant() -> (Game, usize, usize) {
    let mut g = arena((23, 7));
    toughen(&mut g, 0);
    let d = spawn(&mut g, Species::Drake, (20, 7), Temperament::Aggressive);
    let e = spawn(&mut g, Species::Elephant, (21, 7), Temperament::Roaming);
    toughen(&mut g, e);
    (g, d, e)
}

/// Have the actor at `s` fire its natural shot at the player until a
/// blocker takes one. Returns the log from that shot on.
fn fire_until_blocked(g: &mut Game, s: usize) -> Vec<String> {
    let part = g.actors[s].body.parts.iter().find(|p| p.def.ranged.is_some()).unwrap().id;
    for _ in 0..200 {
        g.actors[s].status = Default::default();
        let n = g.log.len();
        g.fire_natural(s, 0, part).unwrap();
        if g.log[n..].iter().any(|l| l.contains("is in the way!")) {
            return g.log[n..].to_vec();
        }
    }
    panic!("no shot was blocked in 200 tries");
}

#[test]
fn a_blocker_that_takes_the_shot_is_hit_instead_of_the_target() {
    let (mut g, d, e) = drake_elephant();
    let atk = g.actors[d].body.ranged_attacks().remove(0);
    assert_eq!(g.blockers(d, 0), vec![e]);
    assert_eq!(g.blocker_chance(d, 0, e, &atk), 100, "an elephant in front of a drake can't be missed");
    let lines = fire_until_blocked(&mut g, d);
    assert_eq!(lines[0], "The elephant is in the way!");
    assert!(lines[1].starts_with("The drake scorches the elephant's "), "{lines:?}");
    assert!(lines.iter().all(|l| !l.contains("your")), "{lines:?}");
    assert!(hurt(&g, e));
    assert!(!hurt(&g, 0), "the player was never rolled for");
}

#[test]
fn a_blocker_hit_by_a_shot_turns_on_the_shooter() {
    let (mut g, d, e) = drake_elephant();
    // A skittish elephant minds only the player, until the shot.
    g.actors[e].mind.fixed = Some(Temperament::Skittish);
    g.actors[d].mind.fixed = Some(Temperament::Roaming);
    assert!(matches!(g.plan(e), Plan::Flee(_)));
    fire_until_blocked(&mut g, d);
    assert_eq!(g.actors[e].mind.foe, Some(g.actors[d].id));
    assert_eq!(g.plan(e), Plan::Fight(d));
}

#[test]
fn a_blocker_already_fighting_the_player_stays_on_the_player() {
    let (mut g, d, e) = drake_elephant();
    g.actors[e].mind.target = YOU;
    fire_until_blocked(&mut g, d);
    assert_eq!(g.actors[e].mind.foe, None);
    assert_eq!(g.plan(e), Plan::Fight(0));
}

#[test]
fn a_shot_nobody_blocks_goes_on_to_the_target() {
    let mut g = arena((23, 7));
    toughen(&mut g, 0);
    let d = spawn(&mut g, Species::Drake, (20, 7), Temperament::Aggressive);
    // A rat in front of a horse-sized... a rat rarely takes a shot
    // meant for a human from a drake.
    let r = spawn(&mut g, Species::Rat, (21, 7), Temperament::Roaming);
    toughen(&mut g, r);
    let part = g.actors[d].body.parts.iter().find(|p| p.def.ranged.is_some()).unwrap().id;
    let atk = g.actors[d].body.ranged_attacks().remove(0);
    let chance = g.blocker_chance(d, 0, r, &atk);
    assert!(chance < 100);
    for _ in 0..300 {
        g.actors[d].status = Default::default();
        g.fire_natural(d, 0, part).unwrap();
    }
    assert!(hurt(&g, 0), "some shots got past the rat ({chance}% to block)");
    assert_eq!(hurt(&g, r), chance > 0);
}

#[test]
fn a_status_only_shot_lands_on_the_blocker_that_takes_it() {
    let mut g = arena((24, 7));
    let s = spawn(&mut g, Species::GiantSpider, (20, 7), Temperament::Aggressive);
    let e = spawn(&mut g, Species::Elephant, (22, 7), Temperament::Roaming);
    let lines = fire_until_blocked(&mut g, s);
    assert_eq!(lines[0], "The elephant is in the way!");
    assert!(lines[1].starts_with("The giant spider shoots at the elephant with its "), "{lines:?}");
    assert!(g.actors[e].status.has(StatusKind::Slow), "{lines:?}");
    assert!(!g.actors[0].status.has(StatusKind::Slow));
    assert_eq!(g.actors[e].mind.foe, Some(g.actors[s].id));
}

#[test]
fn a_thrown_weapon_that_hits_a_blocker_lands_on_its_tile() {
    let mut g = arena((24, 7));
    toughen(&mut g, 0);
    let gh = spawn(&mut g, Species::Ghoul, (20, 7), Temperament::Aggressive);
    let e = spawn(&mut g, Species::Elephant, (22, 7), Temperament::Roaming);
    toughen(&mut g, e);
    let mut blocked = 0;
    for _ in 0..40 {
        g.floor_gear.clear();
        arm(&mut g, gh, &CLUB);
        let club = g.actors[gh].body.grips[0].gear.id;
        let n = g.log.len();
        g.enemy_throw(gh, 0, club);
        if g.log[n..].iter().any(|l| l == "The elephant is in the way!") {
            blocked += 1;
            assert_eq!(g.floor_gear.len(), 1);
            assert_eq!(g.floor_gear[0].0, (22, 7), "where the elephant stands");
        }
    }
    assert!(blocked > 0);
}

#[test]
fn the_player_in_the_way_is_told_even_when_the_fight_is_out_of_sight() {
    // A mole's head sees 3 tiles; the archer and its target are 4
    // tiles to either side.
    let mut g = arena((24, 7));
    let mole = Species::Mole.body(g.ids());
    g.set_player_body(mole);
    toughen(&mut g, 0);
    assert!(g.player().body.vision() < 4);
    let a = spawn(&mut g, Species::Ape, (20, 7), Temperament::Aggressive);
    let b = spawn(&mut g, Species::Bear, (28, 7), Temperament::Roaming);
    toughen(&mut g, b);
    let bear = g.actors[b].id;
    g.actors[a].mind.foe = Some(bear);
    g.actors[0].body.parts.iter_mut().for_each(|p| p.hp = 100_000);
    let mut hits = 0;
    for _ in 0..60 {
        g.actors[a].body.grips.clear();
        g.actors[a].mind.pack.clear();
        let bow = arm(&mut g, a, &SHORTBOW);
        let mut arrow = Gear::new(g.ids().next(), &ARROWS);
        arrow.count = 1;
        g.actors[a].body.grips.iter_mut().find(|x| x.gear.id == bow).unwrap().gear.loaded = Some(Box::new(arrow));
        let n = g.log.len();
        assert_eq!(g.plan(a), Plan::Fight(b));
        g.enemy_act(a);
        let said = g.log[n..].iter().any(|l| l == "You are in the way!");
        g.mute = false;
        if hurt(&g, 0) {
            hits += 1;
            assert!(said, "hit without a word: {:?}", &g.log[n..]);
            assert!(g.log[n..].iter().any(|l| l.starts_with("The ape shoots your ")), "{:?}", &g.log[n..]);
            g.actors[0].body.parts.iter_mut().for_each(|p| p.hp = 100_000);
        }
    }
    assert!(hits > 0, "the player took a shot");
}

// ---- Tier changes ----

#[test]
fn a_hydra_that_loses_heads_drops_to_tier_1_and_acts_like_it() {
    let mut g = arena((20, 7));
    let h = spawn(&mut g, Species::Hydra, (23, 7), Temperament::Skittish);
    assert_eq!(g.tier_of(&g.actors[h]), 2);
    assert_eq!(g.temperament_of(&g.actors[h]), Temperament::Roaming, "tier 2 is never skittish");
    let heads: Vec<PartId> =
        g.actors[h].body.parts.iter().filter(|p| p.category() == Category::Head).map(|p| p.id).collect();
    assert_eq!(heads.len(), 5);
    for id in &heads[3..] {
        g.actors[h].body.destroy(*id);
    }
    assert_eq!(g.tier_of(&g.actors[h]), 1);
    assert_eq!(g.temperament_of(&g.actors[h]), Temperament::Skittish);
    assert!(matches!(g.plan(h), Plan::Flee(_)));
}

#[test]
fn a_creature_whose_tier_rises_treats_skittish_as_roaming() {
    let mut g = arena((20, 7));
    let r = spawn(&mut g, Species::Rabbit, (23, 7), Temperament::Skittish);
    let torso = g.actors[r].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    for _ in 0..3 {
        let head = Part::new(g.ids().next(), &body::RAT_HEAD, LimbPos::Lower);
        g.actors[r].body.add(head, Some(torso));
    }
    assert_eq!(g.tier_of(&g.actors[r]), 2, "four animal heads");
    assert_eq!(g.temperament_of(&g.actors[r]), Temperament::Roaming);
    assert_eq!(g.plan(r), Plan::Fight(0), "within 3 tiles it engages");
}

#[test]
fn creatures_of_one_species_share_its_rolled_temperament() {
    let mut g = arena(HIDDEN);
    for s in [Species::Wolf, Species::Rabbit, Species::Deer, Species::Bear] {
        let a = g.add_test_enemy(s, (30, 7));
        let b = g.add_test_enemy(s, (35, 7));
        let rolled = g.species_temperament(s);
        assert_eq!(g.temperament_of(g.actor(a).unwrap()), rolled);
        assert_eq!(g.temperament_of(g.actor(b).unwrap()), rolled);
    }
}

// ---- Generated floors: rooms (floors handoff, sections 5.4 and 7) ----

/// A generated floor with a human player who can't die and nothing
/// else on it: no creatures, no gear.
fn floor(seed: u64) -> Game {
    let mut g = Game::new(seed);
    let b = body::human(g.ids());
    g.set_player_body(b);
    g.actors.truncate(1);
    g.enemy_gear_chance = 0;
    g.floor_gear.clear();
    toughen(&mut g, 0);
    g
}

/// A room with a dead-end passage dug out of it, for tests that need
/// someone standing a known distance outside a room in plain sight.
/// Floors have no corridors and doors are at most 5 deep, so the
/// test digs its own: 8 tiles straight out into solid rock.
struct Lane {
    room: usize,
    /// The room tile at the mouth of the passage.
    edge: (i32, i32),
    /// Passage tiles in a straight line from the room: `out[k]` is
    /// `k + 1` tiles from the room.
    out: Vec<(i32, i32)>,
}

/// A floor that has a room with a passage 8 tiles deep and one wide
/// leaving it in a straight line, with nobody on it but the player.
fn lane() -> (Game, Lane) {
    lane_from(|_| true)
}

/// `lane`, with the passage leaving a room that `fits` the test.
fn lane_from(fits: impl Fn(&crate::map::Room) -> bool) -> (Game, Lane) {
    for seed in 1..200 {
        let mut g = floor(seed);
        for (room, r) in g.rooms.clone().iter().enumerate().filter(|(_, r)| fits(r)) {
            for edge in r.tiles() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let out: Vec<(i32, i32)> = (1..=8).map(|k| (edge.0 + dx * k, edge.1 + dy * k)).collect();
                    // Solid rock all round, but for the room it leaves.
                    let rock = out.iter().enumerate().all(|(k, t)| {
                        t.0 > 0
                            && t.1 > 0
                            && t.0 < g.map.width - 1
                            && t.1 < g.map.height - 1
                            && r.distance_to(*t) == k as i32 + 1
                            && DIRECTIONS.iter().all(|d| {
                                let n = (t.0 + d.0, t.1 + d.1);
                                !g.map.is_walkable(n.0, n.1) || (k == 0 && r.contains(n))
                            })
                            && !g.map.is_walkable(t.0, t.1)
                    });
                    if rock {
                        for t in &out {
                            g.map.set(t.0, t.1, Tile::Floor);
                        }
                        g.update_fov();
                        return (g, Lane { room, edge, out });
                    }
                }
            }
        }
    }
    panic!("no floor with room for a passage 8 tiles deep");
}

/// Wall up the lane's door but for the lane itself, so that it is
/// one tile wide and ends at `out[7]`: a place where only one fits.
fn narrow(g: &mut Game, lane: &Lane) {
    let mut door = vec![lane.out[0]];
    let mut k = 0;
    while k < door.len() {
        for (dx, dy) in DIRECTIONS {
            let t = (door[k].0 + dx, door[k].1 + dy);
            if g.map.is_walkable(t.0, t.1) && g.room_at(t).is_none() && !door.contains(&t) {
                door.push(t);
            }
        }
        k += 1;
    }
    for t in door.into_iter().filter(|t| !lane.out.contains(t)) {
        g.map.set(t.0, t.1, Tile::Wall);
    }
}

/// Put one creature of a species in a room (or with no room), with a
/// fixed temperament. Returns its index.
fn spawn_in(
    g: &mut Game,
    species: Species,
    role: Role,
    pos: (i32, i32),
    room: Option<usize>,
    temper: Temperament,
) -> usize {
    let id = g.spawn_kind(&Kind::plain(species, role), pos, room);
    let idx = g.index_of(id).unwrap();
    g.actors[idx].mind.fixed = Some(temper);
    idx
}

/// Whether the creature at `idx` stands in the room it belongs to.
fn in_its_room(g: &Game, idx: usize) -> bool {
    g.actors[idx].mind.room.is_some_and(|r| g.rooms[r].contains(g.actors[idx].pos))
}

#[test]
fn territorial_with_a_room_guards_the_room_not_a_circle() {
    let (mut g, lane) = lane();
    let h = spawn_in(&mut g, Species::Hound, Role::Low, lane.edge, Some(lane.room), Temperament::Territorial);
    // In the doorway, 1 tile outside the room: engaged.
    g.actors[0].pos = lane.out[ROOM_AGGRO as usize - 1];
    assert!(g.sees(h, g.actors[0].pos));
    assert_eq!(g.plan(h), Plan::Fight(0));
    // A tile further out, in plain sight and well inside the old 6
    // tile circle: left alone.
    g.actors[h].mind.target = None;
    g.actors[0].pos = lane.out[ROOM_AGGRO as usize];
    assert!(g.sees(h, g.actors[0].pos));
    assert_eq!(g.plan(h), Plan::Idle);
    // Anywhere inside the room: engaged, however far from the guard.
    let room = g.rooms[lane.room];
    let far = room.tiles().into_iter().filter(|t| g.sees(h, *t)).max_by_key(|t| distance(*t, lane.edge)).unwrap();
    g.actors[0].pos = far;
    assert_eq!(g.plan(h), Plan::Fight(0));
}

#[test]
fn territorial_with_a_room_chases_to_its_leash_then_walks_back_in() {
    let (mut g, lane) = lane();
    let room = g.rooms[lane.room];
    let h = spawn_in(&mut g, Species::Hound, Role::Low, lane.edge, Some(lane.room), Temperament::Territorial);
    toughen(&mut g, h);
    // It fights the player in the doorway, then the player backs off
    // through the door, staying in sight.
    g.actors[0].pos = lane.out[0];
    g.enemy_act(h);
    assert_eq!(g.actors[h].mind.target, YOU);
    g.actors[0].pos = lane.out[7];
    let mut furthest = 0;
    for _ in 0..30 {
        g.enemy_act(h);
        furthest = furthest.max(room.distance_to(g.actors[h].pos));
    }
    assert!(furthest > 1, "it gave chase ({furthest} tiles out)");
    assert!(furthest <= ROOM_LEASH + 1, "but only to its leash ({furthest} tiles out)");
    assert!(room.contains(g.actors[h].pos), "and walked back into its room");
    g.actors[h].pos = lane.edge;
    assert!(g.sees(h, g.actors[0].pos));
    assert_eq!(g.plan(h), Plan::Idle, "the player is still in sight, but off its ground");
}

#[test]
fn territorial_with_a_room_fights_back_when_hit_from_beyond_its_leash() {
    let (mut g, lane) = lane();
    let room = g.rooms[lane.room];
    let h = spawn_in(&mut g, Species::Hound, Role::Low, lane.edge, Some(lane.room), Temperament::Territorial);
    toughen(&mut g, h);
    g.actors[0].pos = lane.out[7];
    assert_eq!(g.plan(h), Plan::Idle);
    let id = g.actors[h].id;
    // Shot at every turn, it comes all the way out.
    for _ in 0..6 {
        g.provoke(id, PLAYER_ID, true);
        assert_eq!(g.plan(h), Plan::Fight(0));
        g.enemy_act(h);
    }
    assert!(room.distance_to(g.actors[h].pos) > ROOM_LEASH, "past its leash");
    // Left alone, it gives up and goes home.
    g.actors[h].mind.since_hit = SKITTISH_FIGHT_TURNS;
    assert_eq!(g.plan(h), Plan::Home);
    for _ in 0..30 {
        g.actors[h].mind.since_hit = SKITTISH_FIGHT_TURNS;
        g.enemy_act(h);
    }
    assert!(room.contains(g.actors[h].pos));
}

#[test]
fn territorial_without_a_room_keeps_its_circle_on_a_generated_floor() {
    // A follower that came down the stairs has no room: the old
    // radius rules apply wherever it stands.
    let (mut g, lane) = lane();
    let h = spawn_in(&mut g, Species::Hound, Role::Low, lane.edge, None, Temperament::Territorial);
    toughen(&mut g, h);
    g.actors[0].pos = lane.out[TERRITORY_AGGRO as usize];
    assert!(g.sees(h, g.actors[0].pos));
    assert_eq!(g.plan(h), Plan::Idle, "7 tiles off");
    g.actors[0].pos = lane.out[TERRITORY_AGGRO as usize - 1];
    assert_eq!(g.plan(h), Plan::Fight(0), "6 tiles off, though well outside the room");
    // It walks back to within `HOME_RADIUS` of its spawn tile.
    g.actors[h].mind.target = None;
    // With the player nowhere near (the arrival can be next door).
    g.actors[0].pos = g.rooms.iter().map(|r| r.center()).max_by_key(|c| distance(*c, lane.edge)).unwrap();
    g.actors[h].pos = lane.out[5];
    assert!(!g.sees(h, g.actors[0].pos));
    assert_eq!(g.plan(h), Plan::Home);
    // There it shuffles about: a step may take it one tile too far, and
    // it turns back at once.
    let mut was = distance(g.actors[h].pos, lane.edge);
    for _ in 0..20 {
        g.enemy_act(h);
        let now = distance(g.actors[h].pos, lane.edge);
        assert!(if was > HOME_RADIUS { now < was } else { now <= HOME_RADIUS + 1 }, "from {was} to {now} tiles off");
        was = now;
    }
}

#[test]
fn a_resting_guard_stays_in_its_room() {
    let (mut g, lane) = lane();
    g.actors[0].pos = lane.out[7];
    let h = spawn_in(&mut g, Species::Hound, Role::Low, lane.edge, Some(lane.room), Temperament::Territorial);
    let mut moved = false;
    for _ in 0..300 {
        g.enemy_act(h);
        moved |= g.actors[h].pos != lane.edge;
        assert!(in_its_room(&g, h));
    }
    assert!(moved, "it shuffles about");
}

#[test]
fn a_bound_creature_stops_at_the_edge_of_its_room() {
    let (mut g, lane) = lane();
    let room = g.rooms[lane.room];
    let inside = room.center();
    for temper in Temperament::ALL {
        g.actors.truncate(1);
        g.actors[0].pos = lane.out[2];
        let r = spawn_in(&mut g, Species::Rat, Role::Backfill, inside, Some(lane.room), temper);
        assert!(g.actors[r].mind.bound);
        toughen(&mut g, r);
        let id = g.actors[r].id;
        // Hit from outside every turn, it comes for the player but
        // never past the room's edge.
        for _ in 0..40 {
            g.provoke(id, PLAYER_ID, true);
            g.enemy_act(r);
            assert!(in_its_room(&g, r), "{temper:?}");
        }
        assert_eq!(g.actors[r].pos, lane.edge, "{temper:?}: as near as its room lets it");
        // The player steps into the doorway: now it can bite.
        g.actors[0].pos = lane.out[0];
        for _ in 0..30 {
            g.provoke(id, PLAYER_ID, false);
            g.enemy_act(r);
        }
        assert!(hurt(&g, 0), "{temper:?}");
        assert_eq!(g.actors[r].pos, lane.edge);
    }
}

#[test]
fn a_bound_skittish_creature_flees_inside_its_room_and_fights_when_cornered() {
    let (mut g, lane) = lane();
    let room = g.rooms[lane.room];
    // The player walks in at the door; the rabbit starts beside
    // the doorway and can only run deeper into the room.
    let r = spawn_in(&mut g, Species::Rabbit, Role::Backfill, lane.edge, Some(lane.room), Temperament::Skittish);
    toughen(&mut g, r);
    g.actors[0].pos = lane.out[0];
    let mut fled = 0;
    for _ in 0..20 {
        let before = g.actors[r].pos;
        g.enemy_act(r);
        fled += (g.actors[r].pos != before) as i32;
        assert!(in_its_room(&g, r));
    }
    assert!(fled >= 2 && distance(g.actors[r].pos, g.actors[0].pos) > 2, "it ran ({fled} steps)");
    // Cornered against the room's edge with the door ahead of it:
    // it may not run out, so it fights.
    g.actors[r].pos = lane.edge;
    let behind = (2 * lane.edge.0 - lane.out[0].0, 2 * lane.edge.1 - lane.out[0].1);
    assert!(room.contains(behind));
    g.actors[0].pos = behind;
    // Fence it in on both sides as well, or it would slip past.
    let side = (lane.out[0].1 - lane.edge.1, lane.out[0].0 - lane.edge.0);
    for from in [lane.edge, behind] {
        for k in [-1, 1] {
            let p = (from.0 + side.0 * k, from.1 + side.1 * k);
            if g.map.is_walkable(p.0, p.1) {
                spawn_in(&mut g, Species::Rabbit, Role::Low, p, None, Temperament::Skittish);
            }
        }
    }
    assert_eq!(g.step_away(r, &[behind]), None, "the doorway is free, but it is bound to the room");
    assert_eq!(g.plan(r), Plan::Fight(0));
}

#[test]
fn slow_bound_creatures_of_every_kind_never_leave_their_room() {
    // Every species in turn (leapers, shooters, thieves, chargers),
    // with every temperament, hit from outside the room, chased into
    // it and fought by an aggressive creature that is free to roam.
    let mut next = 0;
    for seed in 0..20u64 {
        let (mut g, lane) = lane();
        g.rng = Rng::new(seed);
        let room = g.rooms[lane.room];
        let tiles = room.tiles();
        let mut bound = Vec::new();
        for k in 0..5 {
            let species = Species::ALL[next % Species::ALL.len()];
            let temper = Temperament::ALL[(next / 3 + k) % 4];
            next += 1;
            let pos = tiles[(k * 7 + seed as usize * 3) % tiles.len()];
            if g.occupied(pos) {
                continue;
            }
            let i = spawn_in(&mut g, species, Role::Backfill, pos, Some(lane.room), temper);
            toughen(&mut g, i);
            bound.push(g.actors[i].id);
        }
        // Something for a thief to want, out in the doorway.
        let knife = Gear::new(g.ids.next(), &KNIFE);
        g.floor_gear.push((lane.out[1], knife));
        let hunter = spawn_in(&mut g, Species::Wolf, Role::Loner, lane.out[5], None, Temperament::Aggressive);
        toughen(&mut g, hunter);
        g.actors[0].pos = lane.out[0];
        for turn in 0..200 {
            // The player wanders in and out of the room, bumping
            // whatever is in the way, and now and then hits one of
            // them from wherever they stand.
            let (dx, dy) = DIRECTIONS[g.rng.range(0, 7) as usize];
            let act = if turn % 3 == 0 { Action::Wait } else { Action::Move(dx, dy) };
            g.player_act(act);
            if turn % 5 == 0 {
                let id = bound[g.rng.index(bound.len())];
                g.provoke(id, PLAYER_ID, true);
            }
            toughen(&mut g, 0);
            assert_eq!(g.state, RunState::Playing);
            for id in &bound {
                let Some(i) = g.index_of(*id) else { continue };
                assert!(in_its_room(&g, i), "seed {seed}, turn {turn}: the {} left its room", g.actors[i].name());
            }
        }
    }
}

#[test]
fn knockback_does_not_push_a_bound_creature_out_of_its_room() {
    let (mut g, lane) = lane();
    let behind = (2 * lane.edge.0 - lane.out[0].0, 2 * lane.edge.1 - lane.out[0].1);
    let r = spawn_in(&mut g, Species::Rat, Role::Backfill, lane.edge, Some(lane.room), Temperament::Aggressive);
    g.actors[0].pos = behind;
    let id = g.actors[r].id;
    g.knock_back(PLAYER_ID, id, 2);
    assert_eq!(g.actors[r].pos, lane.edge);
    // One that is not bound goes flying out through the door.
    g.actors[r].mind.bound = false;
    g.knock_back(PLAYER_ID, id, 2);
    assert_eq!(g.actors[r].pos, lane.out[1]);
}

#[test]
fn roaming_leaves_its_room_and_travels_the_floor() {
    for seed in [1, 2, 3, 4, 5] {
        let mut g = floor(seed);
        // The first room that is not the player's.
        let room = (0..g.rooms.len()).find(|r| Some(*r) != g.arrival_room).unwrap();
        let start = g.rooms[room].center();
        let d = spawn_in(&mut g, Species::Deer, Role::Low, start, Some(room), Temperament::Roaming);
        toughen(&mut g, d);
        let mut visited = vec![room];
        let (mut steps, mut still, mut longest_wait) = (0, 0, 0);
        for _ in 0..600 {
            let before = g.actors[d].pos;
            // Wandering only: forget any brush with the player.
            g.actors[d].mind.target = None;
            g.actors[d].mind.foe = None;
            g.actors[0].pos = if distance(before, g.arrival) > 12 { g.arrival } else { g.stairs.unwrap() };
            g.roam(d);
            let now = g.actors[d].pos;
            assert!(distance(before, now) <= 1 && g.map.is_walkable(now.0, now.1));
            if now == before {
                still += 1;
                longest_wait = longest_wait.max(still);
            } else {
                steps += 1;
                still = 0;
            }
            if let Some(r) = g.room_at(now) {
                if !visited.contains(&r) {
                    visited.push(r);
                }
            }
            if let Some(goal) = g.actors[d].mind.goal {
                assert!(g.room_at(goal).is_some(), "it heads for rooms, never a door tile");
            }
        }
        assert!(steps > 550, "seed {seed}: it keeps walking ({steps} steps)");
        assert!(longest_wait <= 2, "seed {seed}: it never dawdles ({longest_wait} turns)");
        assert!(visited.len() >= 4, "seed {seed}: it gets about ({} rooms)", visited.len());
    }
}

#[test]
fn roamers_that_meet_in_a_door_one_tile_wide_do_not_wait_for_ever() {
    let (mut g, lane) = lane();
    g.actors[0].pos = g.arrival;
    // Doors are 2 to 4 wide, and two roamers pass each other there;
    // but others may stand in the rest of the door. Here the door is
    // walled up to one tile wide. One roamer heads out of the room
    // through it, the other comes up it into the room: they meet
    // head on where only one fits.
    narrow(&mut g, &lane);
    let room = g.rooms[lane.room];
    let a = spawn_in(&mut g, Species::Deer, Role::Low, lane.out[3], Some(lane.room), Temperament::Roaming);
    let b = spawn_in(&mut g, Species::Deer, Role::Low, lane.out[4], Some(lane.room), Temperament::Roaming);
    g.actors[a].mind.goal = Some(lane.out[7]);
    g.actors[b].mind.goal = Some(room.center());
    let mut moved = [0, 0];
    for _ in 0..60 {
        for (k, i) in [a, b].into_iter().enumerate() {
            let before = g.actors[i].pos;
            g.roam(i);
            moved[k] += (g.actors[i].pos != before) as i32;
        }
    }
    assert!(moved[0] > 30 && moved[1] > 30, "both got going again ({moved:?})");
}

#[test]
fn a_roamer_walks_round_someone_standing_in_a_room() {
    // A room's longest row of floor with no pillar in it and floor
    // on both sides of it (the corner of the room's box can be rock,
    // and so can any tile of a round or three-cornered room's box).
    // Some rooms have none.
    let clear_row = |room: &crate::map::Room| -> Option<Vec<(i32, i32)>> {
        (room.y + 1..room.y + room.h - 1)
            .map(|y| (room.x..room.x + room.w).map(|x| (x, y)).filter(|t| room.contains(*t)).collect::<Vec<_>>())
            .filter(|row| row.len() >= 5 && row[row.len() - 1].0 - row[0].0 == row.len() as i32 - 1)
            .filter(|row| row[1..3].iter().all(|t| room.contains((t.0, t.1 - 1)) && room.contains((t.0, t.1 + 1))))
            .max_by_key(|row| row.len())
    };
    let (mut g, lane) = lane_from(|r| clear_row(r).is_some());
    g.actors[0].pos = lane.out[7];
    let row = clear_row(&g.rooms[lane.room]).unwrap();
    let (from, beside, goal) = (row[0], row[1], row[row.len() - 1]);
    let d = spawn_in(&mut g, Species::Deer, Role::Low, from, Some(lane.room), Temperament::Roaming);
    let block = spawn_in(&mut g, Species::Deer, Role::Low, beside, Some(lane.room), Temperament::Roaming);
    g.actors[d].mind.goal = Some(goal);
    for _ in 0..row.len() + 1 {
        if g.actors[d].pos != goal {
            g.roam(d);
        }
    }
    assert_eq!(g.actors[d].pos, goal, "one step lost at most");
    assert_eq!(g.actors[block].pos, beside);
}

// ---- Fleeing through corridors ----

/// An empty hall of solid wall with an L-shaped corridor dug into
/// it: along row 1 from x = 1 to 6, then down column 6 to y = 6.
fn bend() -> Game {
    let mut g = arena((1, 1));
    g.map = Map::solid(9, 9);
    for k in 1..=6 {
        g.map.set(k, 1, Tile::Floor);
        g.map.set(6, k, Tile::Floor);
    }
    g
}

#[test]
fn skittish_runs_on_round_a_bend() {
    let mut g = bend();
    g.actors[0].pos = (4, 1);
    // At the corner no tile is further away as the crow flies, but
    // the corridor goes on.
    let r = spawn(&mut g, Species::Rabbit, (6, 1), Temperament::Skittish);
    assert_eq!(g.plan(r), Plan::Flee(vec![(4, 1)]));
    g.enemy_act(r);
    assert_eq!(g.actors[r].pos, (6, 2));
}

#[test]
fn skittish_at_a_dead_end_is_cornered_and_fights() {
    let mut g = bend();
    let r = spawn(&mut g, Species::Rabbit, (6, 6), Temperament::Skittish);
    g.actors[0].pos = (6, 4);
    assert_eq!(g.plan(r), Plan::Idle, "nowhere to go, nobody in reach");
    g.actors[0].pos = (6, 5);
    assert_eq!(g.plan(r), Plan::Fight(0));
}

#[test]
fn hunters_and_the_hunted_cross_a_floor_through_its_doors() {
    let (mut g, lane) = lane();
    // An aggressive creature in the room sees the player out through
    // the door and comes out after them.
    let w = spawn_in(&mut g, Species::Wolf, Role::Loner, lane.edge, Some(lane.room), Temperament::Aggressive);
    g.actors[0].pos = lane.out[6];
    assert_eq!(g.plan(w), Plan::Fight(0));
    for _ in 0..5 {
        g.enemy_act(w);
    }
    assert_eq!(g.actors[w].pos, lane.out[4]);
    // A skittish one in the doorway between them runs from the
    // wolf's side... the player is the threat: it runs into the room.
    g.actors.truncate(1);
    let room = g.rooms[lane.room];
    let r = spawn_in(&mut g, Species::Rabbit, Role::Low, lane.out[2], Some(lane.room), Temperament::Skittish);
    g.actors[0].pos = lane.out[4];
    // (It may run on out of the room's far side.)
    let mut entered = false;
    for _ in 0..6 {
        g.enemy_act(r);
        entered |= room.contains(g.actors[r].pos);
    }
    assert!(entered, "back through the door and into the room");
    assert!(!lane.out.contains(&g.actors[r].pos));
}
