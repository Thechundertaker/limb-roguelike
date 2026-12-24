//! Independent review 4 (creature batch 2 + tier 3 batch): failing tests
//! as proof of bugs the builders' own tests missed. Each test names what
//! the spec (handoff/creature-batch2-handoff.md,
//! handoff/tier3-creatures-behaviours-handoff.md) or the code's own
//! contract says, and what happens instead.

use crate::body::{Body, Category, IdGen, LimbPos, Part, RAT_HEAD, RAT_LEG, RAT_TORSO};
use crate::creatures::rules_b2::swallow_segments;
use crate::game::{Action, Game, GearSource, Grip, Shot, Species, Thing, PLAYER_ID};
use crate::items::{Gear, KNIFE};
use crate::test_util::{bare_arena, index, logged, loose, spawn};

/// A tile in the arena's small west room: nothing in the big room sees it.
const HIDDEN: (i32, i32) = (2, 2);

/// The arena with a human player at `me` and nothing else.
fn arena(me: (i32, i32)) -> Game {
    bare_arena(1, me)
}

/// Can't die, never gets a turn.
fn statue(g: &mut Game, species: Species, pos: (i32, i32)) -> u32 {
    let i = spawn(g, species, pos);
    for p in g.actors[i].body.parts.iter_mut() {
        p.hp = 100_000;
    }
    g.actors[i].energy = -1_000_000_000;
    g.actors[i].id
}

/// Put the actor at `idx` inside the sandworm at `worm` (its gullet's
/// segment), as `grab_after_hit` does.
fn swallow(g: &mut Game, idx: usize, worm: usize) {
    let (seg, damage, _) = swallow_segments(&g.actors[worm].body)[0];
    let grip = Grip {
        by: g.actors[worm].id,
        part: seg,
        damage,
        who: "sandworm",
        part_name: "sandworm segment",
        by_player: false,
    };
    g.actors[idx].pos = g.actors[worm].pos;
    g.actors[idx].rules.grab.swallowed = Some(grip);
}

// ---- Roster ----

/// The modules that build the species from before the batch 2 handoffs.
/// Every species built anywhere else is "new".
const FIRST_BATCH_MODULES: &[&str] = &[
    "body",
    "bugs",
    "mundane",
    "beasts_b1",
    "humanoids_b1",
    "oddities_b1",
    "undead_b1",
    "serpents_b1",
    "mundane_ranged",
    "arthropods_ranged",
    "beasts_ranged",
];

/// Roster rule (both handoffs): every creature has >= 1 extra. The
/// pteranodon (src/creatures/dinos_a.rs `pteranodon`) has no part of
/// category Extra: its leap is on its wings (limbs), its +2 on its head.
#[test]
fn every_new_species_has_an_extra() {
    let mut ids = IdGen::default();
    let missing: Vec<Species> = Species::ALL
        .iter()
        .copied()
        .filter(|s| !FIRST_BATCH_MODULES.contains(&s.builder_module()))
        .filter(|s| !s.body(&mut ids).parts.iter().any(|p| p.category() == Category::Extra))
        .collect();
    assert!(missing.is_empty(), "no extra: {missing:?}");
}

// ---- Pick its fights (B9) and the lich's horrors (A2) ----

/// Spec A2: a stitched horror is "allied to the lich (does not attack it
/// ...)". Instead a lich that picks its fights (too weak for the player)
/// hunts "other monsters" by species only (`t3ai_plan`), and a horror has
/// no species, so the lich goes for its own horror.
#[test]
fn a_weak_lich_does_not_hunt_its_own_stitched_horror() {
    let mut g = arena(HIDDEN);
    let lich = spawn(&mut g, Species::Lich, (20, 7));
    loose(&mut g, &RAT_HEAD, (22, 7));
    loose(&mut g, &RAT_TORSO, (23, 7));
    loose(&mut g, &RAT_LEG, (23, 7));
    let horror = g.make_horror(lich, (22, 7)).expect("a horror");
    let lich = g.actors.iter().position(|a| a.species == Some(Species::Lich)).unwrap();
    g.actors[lich].rules.t3.t3ai_weak = true;
    g.actors[lich].rules.t3.t3ai_recheck = 5;
    assert_ne!(g.test_b2_fight_target(lich), Some(horror), "the lich turns on its own horror");
}

/// Batch 2 Burrow: a dug-in creature is hidden, "not a target for the
/// player or the AI" (`is_hidden`). A weak tier 3 hunting other monsters
/// (`t3ai_plan`) skips that check and goes for a buried antlion.
#[test]
fn a_weak_tier_3_does_not_hunt_a_buried_creature() {
    let mut g = arena(HIDDEN);
    let lich = spawn(&mut g, Species::Lich, (20, 7));
    let antlion = spawn(&mut g, Species::GiantAntlion, (24, 7));
    g.actors[antlion].rules.b2.buried = true;
    let antlion_id = g.actors[antlion].id;
    g.actors[lich].rules.t3.t3ai_weak = true;
    g.actors[lich].rules.t3.t3ai_recheck = 5;
    assert_ne!(g.test_b2_fight_target(lich), Some(antlion_id), "it hunts something it can't know is there");
}

// ---- Swallowed ----

/// grab.rs contract: "`plan` ... skip a swallowed actor". A rallied
/// creature (`t3ai_plan`) is sent at index 0 whatever state the player is
/// in, so it targets the player while the player is inside a sandworm.
#[test]
fn a_rallied_creature_does_not_target_a_swallowed_player() {
    let mut g = arena((20, 7));
    let worm = spawn(&mut g, Species::Sandworm, (21, 7));
    swallow(&mut g, 0, worm);
    let wolf = spawn(&mut g, Species::Wolf, (25, 7));
    g.actors[wolf].rules.t3.t3ai_rallied = 10;
    assert_ne!(g.test_b2_fight_target(wolf), Some(PLAYER_ID), "it goes for the player inside the worm");
}

/// Batch 2 Swallow: a swallowed creature is "released when the segment is
/// cut off or the worm dies". A tier 3 creature inside a worm still
/// follows the player down the stairs (`descend` takes every tier 3
/// actor, swallowed or not), out of the worm and onto the next floor.
#[test]
fn a_swallowed_tier_3_does_not_follow_the_player_downstairs() {
    let mut g = Game::new(1);
    g.actors.truncate(1);
    g.enemy_gear_chance = 0;
    let stairs = g.stairs.unwrap();
    g.actors[0].pos = stairs;
    g.update_fov();
    // Somewhere walkable away from the stairs, for the worm.
    let spot = (0..g.map.width)
        .flat_map(|x| (0..g.map.height).map(move |y| (x, y)))
        .find(|p| g.map.is_walkable(p.0, p.1) && crate::map::distance(*p, stairs) > 8)
        .unwrap();
    let worm = spawn(&mut g, Species::Sandworm, spot);
    let lich = spawn(&mut g, Species::Lich, spot);
    swallow(&mut g, lich, worm);
    let lich_id = g.actors[lich].id;
    assert!(g.player_act(Action::Descend), "{:?}", g.log.last());
    assert_eq!(g.depth, 2);
    assert!(!g.followers.iter().any(|f| f.actor.id == lich_id), "the lich left the worm's gut to follow you down");
}

// ---- Hidden creatures and line of fire ----

/// Batch 2 Burrow: buried means hidden, "not drawn, not hoverable". A
/// shot's line of fire (`blockers`) still counts a buried sandworm, so
/// an invisible creature takes the player's thrown knife ("The sandworm
/// is in the way!").
#[test]
fn a_buried_creature_does_not_take_a_shot_in_the_line_of_fire() {
    let mut g = arena((20, 7));
    let wolf = statue(&mut g, Species::Wolf, (26, 7));
    let worm = statue(&mut g, Species::Sandworm, (23, 7));
    let w = index(&g, worm);
    g.actors[w].rules.b2.buried = true;
    let mut blocked = 0;
    for _ in 0..40 {
        g.floor_gear.clear();
        g.gear.clear();
        let knife = Gear::new(g.ids().next(), &KNIFE);
        g.gear.push(knife);
        let n = g.log.len();
        let shot = Shot::Throw(Thing::Gear(GearSource::Inventory(0)));
        assert!(g.player_act(Action::Shoot { shot, target: wolf }));
        blocked += g.log[n..].iter().any(|l| l.contains("sandworm is in the way")) as u32;
        let w = index(&g, worm);
        g.actors[w].rules.b2.buried = true;
    }
    assert_eq!(blocked, 0, "a hidden sandworm took {blocked} of 40 knives");
}

// ---- Rakshasa disguise ----

/// Spec A4: a disguised rakshasa shows the fake species' name, glyph and
/// mind. Its hover status lines (`t3ai_statuses`, via
/// `reactive_statuses`) still say "picks its fights", which only a tier 3
/// mind does: the rat's disguise is given away.
#[test]
fn a_disguised_rakshasa_hover_does_not_show_tier_3_behaviour() {
    let mut g = arena((20, 7));
    let r = spawn(&mut g, Species::Rakshasa, (30, 7));
    assert!(g.actors[r].disguised());
    g.actors[r].rules.t3.t3ai_weak = true;
    let lines = g.actors[r].reactive_statuses();
    assert!(!lines.iter().any(|l| l.contains("picks its fights")), "{} shows: {lines:?}", g.actors[r].name());
}

/// Spec A4: it "reveals when it ... is hit. Log: 'The rat was a
/// rakshasa!'". `strike_with` reveals only after the hit, so one that dies
/// of that hit is never revealed: the log says the rat died.
#[test]
fn a_disguised_rakshasa_killed_in_one_hit_is_still_revealed() {
    let mut g = arena((20, 7));
    let r = spawn(&mut g, Species::Rakshasa, (21, 7));
    assert!(g.actors[r].disguised());
    let id = g.actors[r].id;
    // One frail head left: any hit kills it.
    let mut b = Body::default();
    let mut head = Part::new(g.ids().next(), &RAT_HEAD, LimbPos::Lower);
    head.hp = 1;
    b.add(head, None);
    g.actors[r].body = b;
    g.log.clear();
    g.test_b2_strike(0, r);
    assert!(g.actor(id).is_none(), "it died: {:?}", g.log);
    assert!(logged(&g, "was a rakshasa"), "never revealed: {:?}", g.log);
}

// ---- Item 12: tier 3 only as the loner ----

/// Tier 3 handoff item 12: "`mutate.rs` keeps non-loner types under tier 3"
/// and the tier 3 species' rules belong to those species. Mutation's extra
/// pool (`Work::add`, all of `body::ALL_PARTS`) hands the dullahan's neck
/// stump (head-taking: it grafts every loose head it finds, so it climbs
/// to tier 3), the lich's stitching kit and the rakshasa's skin to plain
/// low, medium and backfill types ("two-headed baryonyx", "five-headed
/// stone golem").
#[test]
fn tier_3_species_rule_extras_never_go_on_a_non_loner_type() {
    use crate::body::ExtraEffect as E;
    use crate::mutate::{make_kind, Role};
    let mut found = Vec::new();
    for seed in 0..100 {
        let mut rng = crate::rng::Rng::new(seed);
        for budget in [15.0, 25.0, 40.0] {
            for role in [Role::Low, Role::Medium, Role::Backfill] {
                let k = make_kind(role, budget, &mut rng);
                let rule = k
                    .proto
                    .parts
                    .iter()
                    .flat_map(|p| p.def.extra.iter())
                    .find(|e| matches!(e, E::StitchingKit | E::HeadTaker | E::Shapeshifter));
                if let Some(e) = rule {
                    found.push(format!("{e:?} on {} ({role:?})", k.name));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "{} non-loner types carry a tier 3 rule, e.g. {:?}",
        found.len(),
        &found[..found.len().min(5)]
    );
}

// ---- Brood ----

/// Batch 2 Brood: young come "the first time it drops under a share of its
/// HP (... dinos 30% total)". `brood_threshold_hp` measures only the parts still
/// on the body, so a maiasaura that lost its legs and arms and is down to
/// well under 30% of its HP never broods: losing parts lowers the max too.
#[test]
fn a_dino_that_lost_its_limbs_broods_below_30_percent_of_its_hp() {
    let mut g = arena(HIDDEN);
    let m = spawn(&mut g, Species::Maiasaura, (20, 7));
    let original: i32 = g.actors[m].body.parts.iter().map(|p| p.max_hp()).sum();
    let limbs: Vec<_> =
        g.actors[m].body.parts.iter().filter(|p| p.category() == Category::Limb).map(|p| p.id).collect();
    for id in limbs {
        if g.actors[m].body.part(id).is_some() {
            g.actors[m].body.sever(id);
        }
    }
    let left_max: i32 = g.actors[m].body.parts.iter().map(|p| p.max_hp()).sum();
    // Every part at 35% of its own max: 35% of what is left, far under
    // 30% of what it had.
    for p in g.actors[m].body.parts.iter_mut() {
        p.hp = (p.max_hp() * 35 / 100).max(1);
    }
    let hp: i32 = g.actors[m].body.parts.iter().map(|p| p.hp).sum();
    assert!(
        hp * 100 >= 30 * left_max && hp * 100 < 30 * original,
        "set-up: {hp} of {left_max} left, {original} at first"
    );
    let before = g.actors.len();
    g.tick_natural_rules(m);
    assert!(g.actors.len() > before, "{hp} HP of {original} ({}%) and no brood", hp * 100 / original);
}
