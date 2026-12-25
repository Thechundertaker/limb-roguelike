//! Tests for the enemy AI handoff (2026-12-15) through the public API:
//! intelligence tiers from head sums, head acceptance by mirroring,
//! temperament rolls, line of fire for the player's shots, throwing an
//! unloaded launcher, and a fuzz run of mixed creatures. What a creature
//! does on its turn is tested beside the code, in `game::ai_act`.

use crate::body::{
    self, human, Body, Category, IdGen, LimbPos, Part, PartId, HUMAN_ARM, HUMAN_HAND, HUMAN_HEAD, HUMAN_TORSO,
};
use crate::game::{ranged_chance, Action, Game, GearSource, RunState, Shot, Species, Temperament, Thing, PLAYER_ID};
use crate::items::{Gear, GearDef, ARROWS, KNIFE, SHORTBOW};
use crate::mutate::Role;
use crate::rng::Rng;
use crate::test_util::{find, gearless_arena, heads, index, par_seeds};
use crate::theme::Theme;

fn fresh(species: Species) -> Body {
    species.body(&mut IdGen::default())
}

/// A human player at (20, 7), in the open south of the big room, and
/// nothing else in the game.
fn human_game() -> Game {
    gearless_arena(1, (20, 7))
}

/// Add a creature that can't die and never gets a turn. Returns its id.
fn statue(g: &mut Game, species: Species, pos: (i32, i32)) -> u32 {
    let id = g.add_test_enemy(species, pos);
    let a = g.actors.iter_mut().find(|a| a.id == id).unwrap();
    for p in a.body.parts.iter_mut() {
        p.hp = 100_000;
    }
    a.energy = -1_000_000_000;
    id
}

fn hurt(g: &Game, id: u32) -> bool {
    g.actor(id).unwrap().body.parts.iter().any(|p| p.hp < 100_000)
}

fn carry(g: &mut Game, def: &'static GearDef) {
    let gear = Gear::new(g.ids().next(), def);
    g.gear.push(gear);
}

// ---- Intelligence tiers ----

#[test]
fn one_animal_head_is_tier_1() {
    for s in [Species::Rat, Species::Wolf, Species::Elephant, Species::Ghoul, Species::Phoenix] {
        let b = fresh(s);
        assert_eq!(b.intelligence(), 1.0, "{s:?}");
        assert_eq!(b.intelligence_tier(), 1, "{s:?}");
    }
}

#[test]
fn three_animal_heads_are_still_tier_1() {
    for s in [Species::Cerberus, Species::Chimera] {
        let b = fresh(s);
        assert_eq!(heads(&b).len(), 3);
        assert_eq!(b.intelligence(), 3.0);
        assert_eq!(b.intelligence_tier(), 1, "{s:?}");
    }
}

#[test]
fn a_hydras_five_heads_make_tier_2() {
    let b = fresh(Species::Hydra);
    assert_eq!(heads(&b).len(), 5);
    assert_eq!(b.intelligence(), 5.0);
    assert_eq!(b.intelligence_tier(), 2);
}

#[test]
fn one_smart_head_is_tier_2() {
    assert_eq!(human(&mut IdGen::default()).intelligence_tier(), 2);
    let smart = [
        Species::Ape,
        Species::Monkey,
        Species::Crow,
        Species::Centaur,
        Species::Naga,
        Species::Kitsune,
        Species::Imp,
        Species::Minotaur,
        Species::Harpy,
        Species::Kappa,
        Species::Troll,
        Species::Werewolf,
        Species::Yeti,
    ];
    for s in smart {
        let b = fresh(s);
        assert_eq!(b.intelligence(), 4.0, "{s:?}");
        assert_eq!(b.intelligence_tier(), 2, "{s:?}");
    }
}

#[test]
fn the_dragon_is_the_only_natural_tier_3() {
    for s in Species::ALL {
        // The dragon and the tier 3 minds are born at tier 3: exactly the
        // natural tier 3 species (`[species.natural_tier3]` in snapshots.txt).
        assert_eq!(fresh(s).intelligence_tier() >= 3, crate::mutate::natural_tier3(s), "{s:?}");
    }
    assert_eq!(fresh(Species::Dragon).intelligence(), 12.0);
}

#[test]
fn every_other_species_with_one_plain_head_is_tier_1() {
    for s in Species::ALL {
        let b = fresh(s);
        let plain = b.parts.iter().filter(|p| p.category() == Category::Head).all(|p| p.def.intel() == 1.0);
        if plain && heads(&b).len() < 4 {
            assert_eq!(b.intelligence_tier(), 1, "{s:?}");
        }
    }
}

#[test]
fn tier_bounds_are_4_12_and_30() {
    for (total, tier) in
        [(0.0, 1), (1.0, 1), (3.0, 1), (3.9, 1), (4.0, 2), (11.0, 2), (11.9, 2), (12.0, 3), (29.9, 3), (30.0, 4)]
    {
        assert_eq!(body::intelligence_tier(total), tier, "{total}");
    }
}

#[test]
fn tier_drops_when_heads_are_lost() {
    let mut b = fresh(Species::Hydra);
    let hs = heads(&b);
    // The last head listed hangs off the body, not the other way round.
    b.destroy(*hs.last().unwrap());
    assert_eq!(b.intelligence(), 4.0);
    assert_eq!(b.intelligence_tier(), 2, "four heads are still enough");
    b.destroy(hs[hs.len() - 2]);
    assert_eq!(b.intelligence(), 3.0);
    assert_eq!(b.intelligence_tier(), 1);
}

#[test]
fn a_head_at_0_hp_counts_for_nothing() {
    let mut b = fresh(Species::Hydra);
    let hs = heads(&b);
    b.part_mut(hs[4]).unwrap().hp = 0;
    b.part_mut(hs[3]).unwrap().hp = 0;
    assert_eq!(b.intelligence_tier(), 1);
}

#[test]
fn twelve_animal_heads_make_tier_3() {
    let mut ids = IdGen::default();
    let mut b = Species::Hydra.body(&mut ids);
    let def = b.part(heads(&b)[1]).unwrap().def;
    let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    for n in 6..=12 {
        assert_eq!(b.intelligence_tier(), 2, "{} heads", n - 1);
        b.add(Part::new(ids.next(), def, LimbPos::Lower), Some(torso));
    }
    assert_eq!(heads(&b).len(), 12);
    assert_eq!(b.intelligence_tier(), 3);
}

#[test]
fn three_smart_heads_make_tier_3() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(torso));
    assert_eq!(b.intelligence(), 8.0);
    assert_eq!(b.intelligence_tier(), 2);
    b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(torso));
    assert_eq!(b.intelligence_tier(), 3);
}

#[test]
fn only_heads_have_intelligence() {
    for def in body::ALL_PARTS {
        assert_eq!(def.intel() > 0.0, def.category == Category::Head, "{}", def.name);
    }
}

#[test]
fn head_acceptance_raises_intelligence() {
    let mut b = human(&mut IdGen::default());
    let head = find(&b, &HUMAN_HEAD);
    b.part_mut(head).unwrap().acceptance = 1.0;
    assert!(b.intelligence() > 4.0);
}

// ---- Acceptance for the player ----

/// Acceptance of a part.
fn acc(b: &Body, id: PartId) -> f32 {
    b.part(id).unwrap().acceptance
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn each_intelligence_point_adds_2_percent_to_a_non_head_gain() {
    // One animal head: +2%.
    let mut b = fresh(Species::Hound);
    let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let base = 1.0 / b.events_to_accept(torso);
    b.record_event(torso);
    assert!(close(acc(&b, torso), base * 1.02), "{} vs {}", acc(&b, torso), base * 1.02);
    // A human head (4): +8%.
    let mut b = human(&mut IdGen::default());
    let torso = find(&b, &HUMAN_TORSO);
    let base = 1.0 / b.events_to_accept(torso);
    b.record_event(torso);
    assert!(close(acc(&b, torso), base * 1.08));
    // Two human heads: +16%.
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let torso = find(&b, &HUMAN_TORSO);
    b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(torso));
    let base = 1.0 / b.events_to_accept(torso);
    b.record_event(torso);
    assert!(close(acc(&b, torso), base * 1.16));
}

#[test]
fn heads_gain_nothing_from_their_own_combat_events() {
    let mut b = human(&mut IdGen::default());
    let head = find(&b, &HUMAN_HEAD);
    for _ in 0..50 {
        assert!(b.record_event(head).is_empty());
    }
    assert_eq!(acc(&b, head), 0.0);
    assert!(b.parts.iter().all(|p| p.acceptance == 0.0));
}

#[test]
fn a_head_gains_exactly_the_extra_it_granted() {
    let mut b = human(&mut IdGen::default());
    let (head, torso) = (find(&b, &HUMAN_HEAD), find(&b, &HUMAN_TORSO));
    let base = 1.0 / b.events_to_accept(torso);
    b.record_event(torso);
    assert!(close(acc(&b, head), base * 0.08));
    assert!(close(acc(&b, torso) - base, acc(&b, head)), "the torso's extra is the head's gain");
}

#[test]
fn each_head_mirrors_its_own_share() {
    let mut ids = IdGen::default();
    let mut b = Species::Hound.body(&mut ids);
    let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let animal = heads(&b)[0];
    let smart = b.add(Part::new(ids.next(), &HUMAN_HEAD, LimbPos::Lower), Some(torso));
    let base = 1.0 / b.events_to_accept(torso);
    b.record_event(torso);
    assert!(close(acc(&b, animal), base * 0.02));
    assert!(close(acc(&b, smart), base * 0.08));
    assert!(close(acc(&b, torso), base * 1.10));
}

#[test]
fn a_head_mirrors_the_whole_extra_of_an_appendage_that_shares_its_gain() {
    let mut b = human(&mut IdGen::default());
    let (head, arm) = (find(&b, &HUMAN_HEAD), find(&b, &HUMAN_ARM));
    let hand = b.children(arm)[0];
    assert!(std::ptr::eq(b.part(hand).unwrap().def, &HUMAN_HAND));
    let base = 1.0 / b.events_to_accept(hand);
    b.record_event(hand);
    // Half of the gain each to the hand and the arm it sits on.
    let extra = (acc(&b, hand) + acc(&b, arm)) - base;
    assert!(close(extra, base * 0.08));
    assert!(close(acc(&b, head), extra));
}

#[test]
fn a_full_part_gains_nothing_and_mirrors_nothing() {
    let mut b = human(&mut IdGen::default());
    let (head, torso) = (find(&b, &HUMAN_HEAD), find(&b, &HUMAN_TORSO));
    b.part_mut(torso).unwrap().acceptance = 1.0;
    b.record_event(torso);
    assert_eq!(acc(&b, head), 0.0);
}

#[test]
fn a_head_fills_only_through_what_the_rest_of_the_body_earns() {
    // Enough events on the torso and limbs fill them; the head trails far
    // behind at 8% of each base gain (growing a little as its own
    // acceptance raises its intelligence).
    let mut b = human(&mut IdGen::default());
    let head = find(&b, &HUMAN_HEAD);
    let others: Vec<PartId> = b.parts.iter().filter(|p| p.category() != Category::Head).map(|p| p.id).collect();
    let mut last = 0.0;
    for _ in 0..80 {
        for id in &others {
            b.record_event(*id);
        }
        assert!(acc(&b, head) >= last);
        last = acc(&b, head);
    }
    assert!(others.iter().all(|id| acc(&b, *id) == 1.0));
    assert!(last > 0.0 && last < 1.0, "head at {last}");
    // With everything else full, nothing more reaches the head.
    for id in &others {
        b.record_event(*id);
    }
    assert_eq!(acc(&b, head), last);
}

#[test]
fn the_players_head_gains_from_hits_on_other_parts_only() {
    let mut g = human_game();
    let wolf = statue(&mut g, Species::Wolf, (21, 7));
    let head = find(&g.player().body, &HUMAN_HEAD);
    for _ in 0..40 {
        let i = g.player().body.attacks().iter().position(|a| a.source != head).unwrap();
        assert!(g.player_act(Action::Attack { target: wolf, attack: i, aim: None }));
    }
    let body = &g.player().body;
    let earned: f32 = body.parts.iter().filter(|p| p.category() != Category::Head).map(|p| p.acceptance).sum();
    assert!(earned > 0.0, "some blows landed");
    let h = acc(body, head);
    assert!(h > 0.0 && h < earned * 0.09, "head {h}, the rest {earned}");
}

// ---- Temperament rolls ----

#[test]
fn the_same_seed_rolls_the_same_temperaments() {
    for seed in [1, 2, 3, 99, 12345] {
        let (a, b) = (Game::arena(seed), Game::arena(seed));
        assert_eq!(a.temperaments.len(), Species::ALL.len());
        assert_eq!(a.temperaments, b.temperaments, "seed {seed}");
    }
}

#[test]
fn temperaments_differ_between_runs() {
    let rolls: Vec<Vec<Temperament>> = (1..=8).map(|seed| Game::arena(seed).temperaments).collect();
    assert!(rolls.iter().any(|r| *r != rolls[0]));
    // Each species gets different ones over enough runs.
    let wolf = |g: &Game| g.species_temperament(Species::Wolf);
    let seen: Vec<Temperament> = (1..=40).map(|seed| wolf(&Game::arena(seed))).collect();
    assert!(seen.iter().any(|t| *t != seen[0]), "{seen:?}");
}

#[test]
fn every_temperament_gets_rolled() {
    let g = Game::arena(1);
    for t in Temperament::ALL {
        assert!(g.temperaments.contains(&t), "no species rolled {t:?}");
    }
}

/// Tier 3 species roll nothing and count as aggressive: they hunt and
/// pick their fights (tier 3 handoff B9, `game::tier3_ai`).
#[test]
fn tier_2_species_never_roll_skittish_and_the_dragon_is_aggressive() {
    for seed in 1..=40 {
        let g = Game::arena(seed);
        for s in Species::ALL {
            match fresh(s).intelligence_tier() {
                3 => assert_eq!(g.species_temperament(s), Temperament::Aggressive, "{s:?}, seed {seed}"),
                2 => assert_ne!(g.species_temperament(s), Temperament::Skittish, "{s:?}, seed {seed}"),
                _ => {}
            }
        }
        assert_eq!(g.species_temperament(Species::Dragon), Temperament::Aggressive);
    }
}

#[test]
fn rolling_temperaments_leaves_the_rest_of_the_seed_alone() {
    // The roll has its own random stream: the creatures a seed spawns
    // don't depend on it.
    let (a, b) = (Game::arena(7), Game::arena(7));
    let spawned = |g: &Game| g.actors.iter().map(|x| (x.species, x.pos)).collect::<Vec<_>>();
    assert_eq!(spawned(&a), spawned(&b));
}

#[test]
fn a_spawned_creature_uses_its_species_roll_and_remembers_its_home() {
    let mut g = human_game();
    let id = g.add_test_enemy(Species::Wolf, (30, 7));
    let wolf = g.actor(id).unwrap();
    assert_eq!(wolf.mind.fixed, None);
    assert_eq!(wolf.mind.home, (30, 7));
    assert_eq!(g.temperament_of(wolf), g.species_temperament(Species::Wolf));
    // Arena and test creatures are aggressive whatever was rolled.
    let id = g.place_only_enemy(Species::Rabbit, (30, 7));
    assert_eq!(g.temperament_of(g.actor(id).unwrap()), Temperament::Aggressive);
}

#[test]
fn the_player_and_any_creature_are_always_hostile() {
    let mut g = human_game();
    let a = statue(&mut g, Species::Wolf, (30, 7));
    let b = statue(&mut g, Species::Rabbit, (31, 7));
    let (a, b) = (g.actor(a).unwrap(), g.actor(b).unwrap());
    assert!(g.hostile(g.player(), a) && g.hostile(b, g.player()));
    assert!(!g.hostile(a, b), "two creatures only once one fights the other");
    assert!(!g.hostile(a, a));
}

// ---- Line of fire ----

/// The player's thrown-knife attack.
fn knife_throw(g: &Game) -> crate::body::Attack {
    g.shot_options().into_iter().find(|o| o.label == "throw knife").expect("a knife to throw").attack
}

#[test]
fn in_the_way_names_the_creatures_on_the_line_nearest_first() {
    let mut g = human_game();
    let wolf = statue(&mut g, Species::Wolf, (26, 7));
    assert!(g.in_the_way(wolf).is_empty());
    statue(&mut g, Species::Deer, (24, 7));
    statue(&mut g, Species::Rat, (22, 7));
    statue(&mut g, Species::Bear, (23, 8));
    statue(&mut g, Species::Hound, (27, 7));
    assert_eq!(g.in_the_way(wolf), vec!["rat", "deer"]);
    assert!(g.in_the_way(9_999).is_empty());
    assert!(g.in_the_way(PLAYER_ID).is_empty());
}

#[test]
fn in_the_way_follows_a_slanted_line() {
    let mut g = human_game();
    let wolf = statue(&mut g, Species::Wolf, (24, 8));
    let rat = statue(&mut g, Species::Rat, (22, 7));
    let on_line = crate::map::line_between((20, 7), (24, 8));
    assert_eq!(g.in_the_way(wolf).is_empty(), !on_line.contains(&(22, 7)));
    for tile in on_line {
        let i = index(&g, rat);
        g.actors[i].pos = tile;
        assert_eq!(g.in_the_way(wolf), vec!["rat"], "{tile:?}");
    }
}

#[test]
fn a_blockers_chance_adds_10_per_size_step_over_target_and_shooter() {
    // Shooter: a human (size 3). Target: a wolf (size 2).
    let sizes =
        [(Species::Rat, 1), (Species::Wolf, 2), (Species::Deer, 3), (Species::Horse, 4), (Species::Elephant, 5)];
    let mut unclamped = 0;
    for (species, size) in sizes {
        let mut g = human_game();
        carry(&mut g, &KNIFE);
        let atk = knife_throw(&g);
        let wolf = statue(&mut g, Species::Wolf, (26, 7));
        let b = statue(&mut g, species, (23, 7));
        let (wolf, b) = (index(&g, wolf), index(&g, b));
        assert_eq!(g.actors[b].body.size_class(), size, "{species:?}");
        assert_eq!((g.player().body.size_class(), g.actors[wolf].body.size_class()), (3, 2));
        let falloff = atk.range.unwrap().falloff;
        let base = ranged_chance(g.chance(g.player(), &atk, &g.actors[b], None), falloff, 3);
        let steps = (size - 2) + (size - 3);
        let want = base + 10 * steps;
        assert_eq!(g.blocker_chance(0, wolf, b, &atk), want.clamp(0, 100), "{species:?}: base {base}, {steps} steps");
        unclamped += (0..=100).contains(&want) as u32;
    }
    assert!(unclamped >= 2, "the size term shows in {unclamped} cases");
}

#[test]
fn a_blockers_chance_uses_the_falloff_at_its_own_distance() {
    let mut g = human_game();
    carry(&mut g, &KNIFE);
    let atk = knife_throw(&g);
    let wolf = statue(&mut g, Species::Wolf, (26, 7));
    let deer = statue(&mut g, Species::Deer, (21, 7));
    let (wolf, deer) = (index(&g, wolf), index(&g, deer));
    let near = g.blocker_chance(0, wolf, deer, &atk);
    g.actors[deer].pos = (25, 7);
    let far = g.blocker_chance(0, wolf, deer, &atk);
    assert_eq!(near - far, (atk.range.unwrap().falloff * 4.0).round() as i32, "near {near}, far {far}");
}

/// Throw knives at a wolf 6 tiles east with an elephant halfway, until
/// the elephant takes one. Returns the game, the ids of wolf and
/// elephant, and the log of that throw.
fn knife_into_elephant() -> (Game, u32, u32, Vec<String>) {
    let mut g = human_game();
    let wolf = statue(&mut g, Species::Wolf, (26, 7));
    let elephant = statue(&mut g, Species::Elephant, (23, 7));
    for _ in 0..50 {
        g.floor_gear.clear();
        g.gear.clear();
        carry(&mut g, &KNIFE);
        let n = g.log.len();
        let shot = Shot::Throw(Thing::Gear(GearSource::Inventory(0)));
        assert!(g.player_act(Action::Shoot { shot, target: wolf }));
        if g.log[n..].iter().any(|l| l == "The elephant is in the way!") {
            let lines = g.log[n..].to_vec();
            return (g, wolf, elephant, lines);
        }
    }
    panic!("the elephant never took a knife");
}

#[test]
fn the_players_shot_can_hit_a_creature_in_the_way_instead() {
    let (g, wolf, elephant, lines) = knife_into_elephant();
    assert_eq!(lines[0], "You throw the knife at the wolf.");
    assert_eq!(lines[1], "The elephant is in the way!");
    assert!(lines[2].starts_with("You strike the elephant's "), "{lines:?}");
    assert!(hurt(&g, elephant) || lines[2].contains(" for 0 "));
    assert!(!hurt(&g, wolf));
}

#[test]
fn a_projectile_lands_where_the_blocker_stands() {
    let (g, _, _, lines) = knife_into_elephant();
    if !lines.iter().any(|l| l == "The knife breaks.") {
        assert_eq!(g.gear_at((23, 7)).len(), 1);
        assert_eq!(g.floor_gear.len(), 1);
    }
}

#[test]
fn a_blocker_the_player_hits_turns_on_the_player() {
    let (g, wolf, elephant, _) = knife_into_elephant();
    assert_eq!(g.actor(elephant).unwrap().mind.foe, Some(PLAYER_ID));
    assert_eq!(g.actor(wolf).unwrap().mind.foe, None);
}

#[test]
fn a_fired_arrow_goes_through_line_of_fire_too() {
    let mut g = human_game();
    let wolf = statue(&mut g, Species::Wolf, (28, 7));
    let elephant = statue(&mut g, Species::Elephant, (24, 7));
    let hand = g.player().body.hands()[0];
    let mut bow = Gear::new(g.ids().next(), &SHORTBOW);
    let mut arrows = Gear::new(g.ids().next(), &ARROWS);
    arrows.count = 60;
    bow.loaded = Some(Box::new(arrows));
    let id = bow.id;
    assert!(g.actors[0].body.hold(hand, bow).is_ok());
    let mut blocked = 0;
    for _ in 0..30 {
        let n = g.log.len();
        assert!(g.player_act(Action::Shoot { shot: Shot::Fire(id), target: wolf }));
        blocked += g.log[n..].iter().any(|l| l == "The elephant is in the way!") as u32;
    }
    assert!(blocked > 0);
    assert!(hurt(&g, elephant));
}

#[test]
fn a_shot_with_nothing_in_the_way_is_rolled_against_the_target_only() {
    let mut g = human_game();
    let wolf = statue(&mut g, Species::Wolf, (24, 7));
    let elephant = statue(&mut g, Species::Elephant, (24, 8));
    for _ in 0..30 {
        g.gear.clear();
        carry(&mut g, &KNIFE);
        let shot = Shot::Throw(Thing::Gear(GearSource::Inventory(0)));
        assert!(g.player_act(Action::Shoot { shot, target: wolf }));
    }
    assert!(hurt(&g, wolf));
    assert!(!hurt(&g, elephant));
    assert!(g.log.iter().all(|l| !l.contains("in the way")));
}

// ---- Throwing a launcher ----

#[test]
fn the_player_can_throw_a_held_launcher_with_no_ammo_loaded() {
    let mut g = human_game();
    let wolf = statue(&mut g, Species::Wolf, (23, 7));
    let hand = g.player().body.hands()[0];
    let bow = Gear::new(g.ids().next(), &SHORTBOW);
    let id = bow.id;
    assert!(g.actors[0].body.hold(hand, bow).is_ok());
    let options = g.shot_options();
    let throw = Shot::Throw(Thing::Equipped(id));
    let opt = options.iter().find(|o| o.shot == throw).expect("the bow can be thrown");
    assert_eq!(opt.label, "throw your held shortbow");
    assert!(options.iter().all(|o| !matches!(o.shot, Shot::Fire(_))), "nothing loaded, nothing to fire");
    assert!(g.shot_chance(&opt.attack, wolf).is_ok());
    assert!(g.player_act(Action::Shoot { shot: throw, target: wolf }));
    assert!(g.log.iter().any(|l| l == "You throw the shortbow (empty) at the wolf."), "{:?}", g.log);
    assert!(g.player().body.grips.is_empty());
    let landed =
        g.floor_gear.iter().any(|(p, x)| std::ptr::eq(x.def, &SHORTBOW) && crate::map::distance(*p, (23, 7)) <= 1);
    assert!(landed || g.log.iter().any(|l| l == "The shortbow breaks."));
}

#[test]
fn a_loaded_launcher_can_be_thrown_or_fired() {
    let mut g = human_game();
    let hand = g.player().body.hands()[0];
    let mut bow = Gear::new(g.ids().next(), &SHORTBOW);
    bow.loaded = Some(Box::new(Gear::new(g.ids().next(), &ARROWS)));
    let id = bow.id;
    assert!(g.actors[0].body.hold(hand, bow).is_ok());
    let shots: Vec<Shot> = g.shot_options().into_iter().map(|o| o.shot).collect();
    assert!(shots.contains(&Shot::Fire(id)) && shots.contains(&Shot::Throw(Thing::Equipped(id))));
}

// ---- Fuzz ----

/// The things that must hold whatever happens.
fn check_invariants(g: &Game, when: &str) {
    assert!(g.actors[0].is_player(), "{when}: the player is not first");
    assert_eq!(g.actors.iter().filter(|a| a.is_player()).count(), 1, "{when}");
    for (i, a) in g.actors.iter().enumerate() {
        assert!(!g.map.is_solid(a.pos), "{when}: {} in a wall at {:?}", a.name(), a.pos);
        assert!(
            a.body.is_alive() || (i == 0 && g.state == RunState::Dead),
            "{when}: a dead {} is still about",
            a.name()
        );
        for b in &g.actors[i + 1..] {
            assert_ne!(a.pos, b.pos, "{when}: {} and {} share a tile", a.name(), b.name());
            assert_ne!(a.id, b.id, "{when}: two actors with one id");
        }
        if let Some(t) = a.mind.target {
            assert_ne!(t, a.id, "{when}: {} targets itself", a.name());
        }
        assert_ne!(a.mind.foe, Some(a.id), "{when}: {} is its own foe", a.name());
    }
    for (pos, _) in &g.floor_gear {
        assert!(g.map.is_walkable(pos.0, pos.1), "{when}: gear in a wall at {pos:?}");
    }
    for (pos, _) in &g.floor {
        assert!(g.map.is_walkable(pos.0, pos.1), "{when}: a part in a wall at {pos:?}");
    }
    for (pos, n) in &g.mulch_piles {
        assert!(g.map.is_walkable(pos.0, pos.1) && *n > 0, "{when}: bad mulch pile at {pos:?}");
    }
}

/// A crowd of mixed creatures around the player's start, all armed
/// where they can be, fighting each other and the player.
fn crowd(seed: u64, tough_player: bool) -> Game {
    const MIX: [Species; 24] = [
        Species::Wolf,
        Species::Rabbit,
        Species::Ape,
        Species::Ghoul,
        Species::Dragon,
        Species::Hydra,
        Species::Kitsune,
        Species::GiantSpider,
        Species::Crow,
        Species::Harpy,
        Species::Cerberus,
        Species::Phoenix,
        Species::Monkey,
        Species::Mandrake,
        Species::Drake,
        Species::Manticore,
        Species::Elephant,
        Species::Skunk,
        Species::GiantBombardierBeetle,
        Species::Bull,
        Species::Raccoon,
        Species::Naga,
        Species::Porcupine,
        Species::Basilisk,
    ];
    let mut g = Game::arena(seed);
    g.enemy_gear_chance = 100;
    let mut rng = Rng::new(seed ^ 0xF00D);
    let me = g.player().pos;
    let mut free: Vec<(i32, i32)> = (1..=10)
        .flat_map(|x| (1..=8).map(move |y| (x, y)))
        .filter(|p| *p != me && g.map.is_walkable(p.0, p.1) && g.actor_at(*p).is_none())
        .collect();
    for i in 0..9 {
        let species = MIX[(seed as usize * 5 + i * 7 + rng.range(0, 2) as usize) % MIX.len()];
        let pos = free.remove(rng.index(free.len()));
        g.add_test_enemy(species, pos);
    }
    if tough_player {
        for p in g.actors[0].body.parts.iter_mut() {
            p.hp = 100_000;
        }
    }
    g
}

fn fuzz(seed: u64, tough_player: bool, turns: usize) -> Game {
    let mut g = crowd(seed, tough_player);
    let mut rng = Rng::new(seed);
    check_invariants(&g, "at the start");
    for turn in 0..turns {
        if g.state != RunState::Playing {
            break;
        }
        let action = match rng.range(0, 9) {
            0..=3 => Action::Wait,
            4 => Action::PickUp,
            _ => {
                let (dx, dy) = crate::game::DIRECTIONS[rng.range(0, 7) as usize];
                Action::Move(dx, dy)
            }
        };
        g.player_act(action);
        check_invariants(&g, &format!("seed {seed}, turn {turn}, after {action:?}"));
    }
    g
}

#[test]
fn slow_fuzz_a_crowd_of_mixed_creatures_keeps_the_world_sound() {
    let mut fights = 0;
    for seed in 1..=12 {
        let g = fuzz(seed, true, 300);
        // Damage can't kill a player that tough, but a lucky slice can still
        // take the head off (severing has a small chance at any hp).
        if g.state == RunState::Dead {
            let beheaded =
                g.log.iter().any(|l| l.contains("Your") && l.contains("head") && l.contains("is sliced clean off"));
            assert!(
                beheaded,
                "seed {seed}: a player that tough only dies by losing the head, not {:?}",
                g.cause_of_death
            );
        }
        fights += g.log.iter().filter(|l| l.contains("is killed by the")).count();
    }
    assert!(fights > 0, "creatures killed each other somewhere");
}

#[test]
fn fuzz_a_crowd_against_a_mortal_player() {
    for seed in 20..=31 {
        let g = fuzz(seed, false, 300);
        if g.state == RunState::Dead {
            assert!(g.cause_of_death.is_some());
        }
    }
}

#[test]
fn fuzz_is_deterministic() {
    let (a, b) = (fuzz(5, true, 120), fuzz(5, true, 120));
    assert_eq!(a.log, b.log);
    assert_eq!(a.score, b.score);
}

#[test]
fn slow_only_the_players_kills_score_in_a_crowd() {
    for seed in 1..=6 {
        let g = fuzz(seed, true, 300);
        let mine = g.log.iter().filter(|l| l.contains(" dies. +")).count() as u32;
        assert_eq!(g.kills, mine, "seed {seed}");
    }
}

// ---- Generated floors (floors handoff, sections 5.4 and 7) ----

/// Time 300 waited turns on generated floors and print it: each floor
/// as generated, then crowded up to 45 creatures with roaming deer (the
/// costliest kind: always on the move, right across the floor). Run with
/// `cargo test --release floor_turn_timing -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn floor_turn_timing() {
    use crate::mutate::Kind;
    for crowded in [false, true] {
        for seed in [1u64, 2, 3, 7, 11, 42] {
            let mut g = Game::new(seed);
            let deer = Kind::plain(Species::Deer, Role::Low);
            let mut r = 0;
            while crowded && g.actors.len() < 46 {
                r = (r + 1) % g.rooms.len();
                if let Some(pos) = g.rooms[r].tiles().into_iter().find(|t| g.actor_at(*t).is_none()) {
                    let id = g.spawn_kind(&deer, pos, Some(r));
                    g.actors.iter_mut().find(|a| a.id == id).unwrap().mind.fixed = Some(Temperament::Roaming);
                }
            }
            let creatures = g.actors.len() - 1;
            let start = std::time::Instant::now();
            let mut worst = std::time::Duration::ZERO;
            let mut turns = 0;
            for _ in 0..300 {
                // The player can't die: the timing is of 300 full turns.
                for p in g.actors[0].body.parts.iter_mut() {
                    p.hp = 1_000_000;
                }
                let t = std::time::Instant::now();
                if !g.player_act(Action::Wait) {
                    break;
                }
                worst = worst.max(t.elapsed());
                turns += 1;
            }
            let total = start.elapsed();
            println!(
                "seed {seed}: {creatures} creatures at the start, {} at the end, {turns} turns, {:.3} ms a turn, worst {:.3} ms",
                g.actors.len() - 1,
                total.as_secs_f64() * 1000.0 / turns.max(1) as f64,
                worst.as_secs_f64() * 1000.0
            );
        }
    }
}

/// Whether every living creature bound to a room stands inside it. One
/// swallowed by a creature that then walks off goes where its swallower
/// goes (batch 4: the new species moved seed 15's floor onto this).
fn bound_creatures_are_home(g: &Game) -> Result<(), String> {
    for a in g.actors.iter().filter(|a| a.mind.bound && !a.swallowed()) {
        let room = a.mind.room.expect("a bound creature has a room");
        if !g.rooms[room].contains(a.pos) {
            return Err(format!("the {} is at {:?}, outside room {room}", a.name(), a.pos));
        }
    }
    Ok(())
}

#[test]
fn slow_bound_creatures_stay_in_their_rooms_on_real_floors() {
    // 20 real floors, 300 waited turns each, with a backfill creature
    // added to every room from the start (they are rare otherwise: one
    // every 100 turns, in cleared rooms only), so they share their rooms
    // with the floor's own creatures and whatever wanders in.
    let bound_seen: usize = par_seeds(0..20, |seed| {
        let mut g = Game::new(seed);
        let kind = g.kinds.iter().find(|k| k.role == Role::Backfill).cloned().expect("a backfill type");
        for r in 0..g.rooms.len() {
            let free = g.rooms[r].tiles().into_iter().find(|t| g.actor_at(*t).is_none());
            if let Some(pos) = free {
                g.spawn_kind(&kind, pos, Some(r));
            }
        }
        for turn in 0..300 {
            // The player can't die: all 300 turns are played.
            for p in g.actors[0].body.parts.iter_mut() {
                p.hp = 1_000_000;
            }
            assert!(g.player_act(Action::Wait), "seed {seed}, turn {turn}");
            assert_eq!(g.state, RunState::Playing);
            if let Err(why) = bound_creatures_are_home(&g) {
                panic!("seed {seed}, turn {turn}: {why}");
            }
            for a in &g.actors {
                assert!(g.map.is_walkable(a.pos.0, a.pos.1), "seed {seed}, turn {turn}: the {} is in a wall", a.name());
            }
        }
        g.actors.iter().filter(|a| a.mind.bound).count()
    })
    .into_iter()
    .sum();
    assert!(bound_seen > 50, "the bound creatures were there to be checked ({bound_seen})");
}

// ---- Round, three-cornered and pillared rooms (room clusters) ----

use crate::game::DIRECTIONS;
use crate::map::{distance, Room};
use crate::mutate::Kind;

/// What sets a room apart from a plain rectangle, if anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Odd {
    /// A circle or an ellipse: all four corners of its box are rock.
    Round,
    /// A right-angled triangle: the corner across from the right angle
    /// is rock.
    ThreeCornered,
    /// A rectangle with pillars standing in it.
    Pillared,
}

/// `Game` keeps the rooms but not their outlines, so a room's kind is
/// read off its floor: a rectangle has floor in all four corners of its
/// box (pillars keep 2 tiles clear of the edge), a triangle in three,
/// a circle in none.
fn odd(r: &Room) -> Option<Odd> {
    let corners = [(r.x, r.y), (r.x + r.w - 1, r.y), (r.x, r.y + r.h - 1), (r.x + r.w - 1, r.y + r.h - 1)];
    match corners.iter().filter(|c| r.contains(**c)).count() {
        4 if r.area() < r.w * r.h => Some(Odd::Pillared),
        4 => None,
        3 => Some(Odd::ThreeCornered),
        _ => Some(Odd::Round),
    }
}

/// A generated floor with a human player and nothing else on it, and
/// nothing to come: no backfill type, so none spawns as the turns pass.
fn bare_floor(seed: u64) -> Game {
    let mut g = Game::new(seed);
    let b = human(g.ids());
    g.set_player_body(b);
    g.actors.truncate(1);
    g.enemy_gear_chance = 0;
    g.floor_gear.clear();
    g.kinds.retain(|k| k.role != Role::Backfill);
    g
}

const TOUGH: i32 = 1_000_000;

/// Nobody can die: every part of everybody is topped up.
fn toughen_all(g: &mut Game) {
    for a in g.actors.iter_mut() {
        for p in a.body.parts.iter_mut() {
            p.hp = TOUGH;
        }
    }
}

fn player_was_hit(g: &Game) -> bool {
    g.actors[0].body.parts.iter().any(|p| p.hp < TOUGH)
}

/// Put the player on a tile and work out the view from there.
fn stand(g: &mut Game, pos: (i32, i32)) {
    g.actors[0].pos = pos;
    g.update_fov();
}

/// One rat in a room with a fixed temperament: bound to the room (a
/// backfill creature) or free to leave it. Returns its id.
fn rat(g: &mut Game, pos: (i32, i32), room: usize, temper: Temperament, bound: bool) -> u32 {
    let role = if bound { Role::Backfill } else { Role::Low };
    let id = g.spawn_kind(&Kind::plain(Species::Rat, role), pos, Some(room));
    let a = g.actors.iter_mut().find(|a| a.id == id).unwrap();
    a.mind.fixed = Some(temper);
    assert_eq!(a.mind.bound, bound);
    id
}

/// The door tiles right outside a room: walkable, in no room, one step
/// from the room's floor.
fn doorway(g: &Game, room: usize) -> Vec<(i32, i32)> {
    let r = g.rooms[room];
    (r.y - 1..=r.y + r.h)
        .flat_map(|y| (r.x - 1..=r.x + r.w).map(move |x| (x, y)))
        .filter(|t| g.map.is_walkable(t.0, t.1) && g.room_at(*t).is_none() && r.distance_to(*t) == 1)
        .collect()
}

#[test]
fn bound_creatures_never_leave_round_three_cornered_or_pillared_rooms() {
    // Three rooms of each kind, each with four bound rats, one of every
    // temperament. The player stands in the doorway, walks in, backs out
    // and goes away; whatever the rats do about it, they stay on their
    // room's own floor: never a door tile, never beyond.
    let mut checked: Vec<Odd> = Vec::new();
    let count = |checked: &[Odd], kind: Odd| checked.iter().filter(|k| **k == kind).count();
    let mut seed = 0;
    while [Odd::Round, Odd::ThreeCornered, Odd::Pillared].iter().any(|k| count(&checked, *k) < 3) {
        seed += 1;
        assert!(seed < 80, "not enough odd rooms in 80 floors: {checked:?}");
        let mut g = bare_floor(seed);
        for r in 0..g.rooms.len() {
            let room = g.rooms[r];
            let Some(kind) = odd(&room) else { continue };
            if count(&checked, kind) >= 3 {
                continue;
            }
            let door = doorway(&g, r)[0];
            let inside = *room.tiles().iter().find(|t| distance(**t, door) == 1).expect("a door touches the room");
            g.actors.truncate(1);
            stand(&mut g, door);
            // Spread over the part of the room that is in a rat's sight
            // of the doorway (its sight is short and a pillar may hide
            // the door, and none of them goes for what it can't see).
            let sight = Species::Rat.body(&mut IdGen::default()).vision();
            let tiles: Vec<(i32, i32)> = room
                .tiles()
                .into_iter()
                .filter(|t| (3..=sight).contains(&distance(*t, door)) && g.map.line_of_sight(*t, door))
                .collect();
            let rats: Vec<u32> = Temperament::ALL
                .iter()
                .enumerate()
                .map(|(k, t)| rat(&mut g, tiles[k * (tiles.len() - 1) / 3], r, *t, true))
                .collect();
            let far = if g.arrival_room == Some(r) { g.stairs.unwrap() } else { g.arrival };
            let mut bitten_in_the_doorway = false;
            let mut moved = vec![false; rats.len()];
            for turn in 0..110 {
                match turn {
                    40 => stand(&mut g, inside),
                    60 => stand(&mut g, door),
                    80 => stand(&mut g, far),
                    _ => {}
                }
                toughen_all(&mut g);
                let before: Vec<(i32, i32)> = rats.iter().map(|id| g.actor(*id).unwrap().pos).collect();
                assert!(g.player_act(Action::Wait));
                assert_eq!(g.state, RunState::Playing);
                bitten_in_the_doorway |= turn < 40 && player_was_hit(&g);
                for (k, id) in rats.iter().enumerate() {
                    let a = g.actor(*id).expect("nobody dies here");
                    moved[k] |= a.pos != before[k];
                    assert!(
                        room.contains(a.pos),
                        "seed {seed}, room {r} ({kind:?}), turn {turn}: the {:?} rat is at {:?}, off its room's floor",
                        g.temperament_of(a),
                        a.pos
                    );
                    assert!(g.map.is_walkable(a.pos.0, a.pos.1));
                }
                // The player was not shoved about (rats can't).
                let me = g.player().pos;
                assert!(me == door || me == inside || me == far);
            }
            assert!(
                bitten_in_the_doorway,
                "seed {seed}, room {r} ({kind:?}): a rat came to the room's edge and bit the player in the doorway"
            );
            assert!(moved.iter().all(|m| *m), "seed {seed}, room {r} ({kind:?}): every rat got about ({moved:?})");
            checked.push(kind);
        }
    }
}

#[test]
fn a_hunter_comes_round_a_pillar_whether_bound_to_the_room_or_free() {
    // The player stands on one side of a pillar and a rat that is after
    // them on the other, the pillar square between them. A free creature
    // finds its way with a path search; a bound one takes the step in
    // its room that gets nearest, which a pillar must not trap.
    let mut cases = 0;
    for seed in 1..40 {
        let mut g = bare_floor(seed);
        for r in 0..g.rooms.len() {
            let room = g.rooms[r];
            if odd(&room) != Some(Odd::Pillared) || g.stairs_room == Some(r) {
                continue;
            }
            let pillars: Vec<(i32, i32)> = (room.y..room.y + room.h)
                .flat_map(|y| (room.x..room.x + room.w).map(move |x| (x, y)))
                .filter(|t| !room.contains(*t))
                .collect();
            for p in &pillars {
                assert!(!g.map.is_walkable(p.0, p.1), "seed {seed}: a pillar is rock");
                for (dx, dy) in DIRECTIONS {
                    // Two tiles clear of the pillar on either side (past
                    // the rest of a 2x2 block).
                    let reach = |sign: i32| {
                        let first =
                            (1..=2).map(|k| (p.0 + sign * dx * k, p.1 + sign * dy * k)).find(|t| room.contains(*t))?;
                        let second = (first.0 + sign * dx, first.1 + sign * dy);
                        room.contains(second).then_some(second)
                    };
                    let (Some(me), Some(it)) = (reach(1), reach(-1)) else { continue };
                    assert!(!g.map.line_of_sight(me, it), "seed {seed}: the pillar at {p:?} hides {it:?} from {me:?}");
                    for bound in [true, false] {
                        g.actors.truncate(1);
                        stand(&mut g, me);
                        let id = rat(&mut g, it, r, Temperament::Aggressive, bound);
                        let mut turns = 0;
                        while distance(g.actor(id).unwrap().pos, me) > 1 {
                            // It is after the player, seen or not (as
                            // when the player has just hit it).
                            let a = g.actors.iter_mut().find(|a| a.id == id).unwrap();
                            a.mind.foe = Some(PLAYER_ID);
                            a.mind.since_hit = 0;
                            toughen_all(&mut g);
                            assert!(g.player_act(Action::Wait));
                            turns += 1;
                            let at = g.actor(id).unwrap().pos;
                            assert!(g.map.is_walkable(at.0, at.1));
                            assert!(
                                !bound || room.contains(at),
                                "seed {seed}: bound, it stays on the room's floor ({at:?})"
                            );
                            assert!(turns <= 12, "seed {seed}, room {r}: a {} rat is stuck behind the pillar at {p:?} (at {at:?}, the player at {me:?})", if bound { "bound" } else { "free" });
                        }
                        cases += 1;
                    }
                }
            }
        }
        if cases >= 200 {
            break;
        }
    }
    assert!(cases >= 200, "only {cases} pillar cases found");
}

/// Rough outlines, lumps and broken walls hold up nobody: from anywhere in a
/// room of Caves or Ruins, a creature bound to the room gets to the player.
#[test]
fn bound_hunters_get_round_the_bays_of_caves_and_the_broken_walls_of_ruins() {
    let cases: usize = par_seeds(0..24, |seed| {
        let theme = if seed % 2 == 0 { Theme::Caves } else { Theme::Ruins };
        let mut g = Game::new_themed(seed, Some(theme));
        g.enter_floor(2);
        let b = human(g.ids());
        g.set_player_body(b);
        g.enemy_gear_chance = 0;
        g.kinds.retain(|k| k.role != Role::Backfill);
        let mut cases = 0;
        for r in 0..g.rooms.len() {
            if g.stairs_room == Some(r) {
                continue;
            }
            // Pairs of tiles that don't see each other, spread over the room.
            let tiles = g.rooms[r].tiles();
            let hidden: Vec<_> = tiles
                .iter()
                .flat_map(|a| tiles.iter().map(move |b| (*a, *b)))
                .filter(|(a, b)| !g.map.line_of_sight(*a, *b))
                .collect();
            for (me, it) in hidden.iter().step_by(hidden.len() / 6 + 1).copied() {
                g.actors.truncate(1);
                stand(&mut g, me);
                let id = rat(&mut g, it, r, Temperament::Aggressive, true);
                let mut turns = 0;
                while distance(g.actor(id).unwrap().pos, me) > 1 {
                    let a = g.actors.iter_mut().find(|a| a.id == id).unwrap();
                    a.mind.foe = Some(PLAYER_ID);
                    a.mind.since_hit = 0;
                    toughen_all(&mut g);
                    assert!(g.player_act(Action::Wait));
                    turns += 1;
                    let at = g.actor(id).unwrap().pos;
                    assert!(g.rooms[r].contains(at), "seed {seed}: it stays in its room ({at:?})");
                    assert!(
                        turns <= 40,
                        "seed {seed} {} room {r}: stuck at {at:?}, the player at {me:?}",
                        theme.name()
                    );
                }
                cases += 1;
            }
        }
        cases
    })
    .into_iter()
    .sum();
    assert!(cases > 300, "only {cases} cases");
}

#[test]
fn a_roamer_leaves_a_round_or_three_cornered_room_through_its_doors_and_gets_about() {
    let mut started = Vec::new();
    for seed in 1..40 {
        if started.len() >= 4 {
            break;
        }
        let mut g = bare_floor(seed);
        // It starts in a round or three-cornered room the player is not in.
        let wanted = if started.len() % 2 == 0 { Odd::Round } else { Odd::ThreeCornered };
        let Some(home) = (0..g.rooms.len())
            .find(|r| odd(&g.rooms[*r]) == Some(wanted) && g.arrival_room != Some(*r) && g.stairs_room != Some(*r))
        else {
            continue;
        };
        started.push(wanted);
        let centre = g.rooms[home].center();
        let id = rat(&mut g, centre, home, Temperament::Roaming, false);
        let (mut visited, mut doors, mut steps, mut last_room) = (vec![home], 0, 0, Some(home));
        let mut odd_rooms_entered = 0;
        for _ in 0..500 {
            let before = g.actor(id).unwrap().pos;
            // Wandering only: the player keeps well away from it.
            let away = if distance(before, g.arrival) > 14 { g.arrival } else { g.stairs.unwrap() };
            stand(&mut g, away);
            toughen_all(&mut g);
            let a = g.actors.iter_mut().find(|a| a.id == id).unwrap();
            a.mind.foe = None;
            a.mind.target = None;
            assert!(g.player_act(Action::Wait));
            let a = g.actor(id).unwrap();
            assert!(g.map.is_walkable(a.pos.0, a.pos.1), "seed {seed}: it walked into rock at {:?}", a.pos);
            steps += (a.pos != before) as i32;
            if let Some(goal) = a.mind.goal {
                let room = g
                    .room_at(goal)
                    .unwrap_or_else(|| panic!("seed {seed}: it heads for {goal:?}, which is no room's floor"));
                assert!(g.rooms[room].contains(goal) && g.map.is_walkable(goal.0, goal.1), "seed {seed}");
            }
            match g.room_at(a.pos) {
                None => doors += (last_room.is_some()) as i32,
                Some(r) => {
                    if last_room != Some(r) && !visited.contains(&r) {
                        visited.push(r);
                        odd_rooms_entered += odd(&g.rooms[r]).is_some() as i32;
                    }
                }
            }
            last_room = g.room_at(a.pos);
        }
        assert!(steps > 400, "seed {seed}: it keeps walking ({steps} steps in 500 turns)");
        assert!(doors >= 4, "seed {seed}: it goes through doors ({doors} times)");
        assert!(visited.len() >= 4, "seed {seed}: it gets about ({} rooms)", visited.len());
        assert!(
            odd_rooms_entered >= 1,
            "seed {seed}: it went into another odd room (of {} rooms visited)",
            visited.len()
        );
    }
    assert_eq!(started.len(), 4, "floors with a round and a three-cornered room: {started:?}");
}

#[test]
fn a_guard_of_a_round_or_three_cornered_room_guards_its_floor_and_walks_back_onto_it() {
    // A territorial creature's ground is its room's floor, not the box
    // round it: a door dug to the slanted side of such a room has tiles
    // inside the box, or right beside it, that are 2 steps and more from
    // the floor. Someone standing there, in plain sight, is left alone;
    // one step from the floor they are attacked.
    let mut kinds = Vec::new();
    for seed in 1..120 {
        let mut g = bare_floor(seed);
        for r in 0..g.rooms.len() {
            let room = g.rooms[r];
            let Some(kind) = odd(&room).filter(|k| *k != Odd::Pillared) else { continue };
            if kinds.iter().filter(|k| **k == kind).count() >= 2 {
                continue;
            }
            // A door tile 2 steps out, with a door tile 1 step out
            // beside it, and the room tile at the mouth of the door.
            let near = doorway(&g, r);
            let spot = near.iter().find_map(|n| {
                let post = room.tiles().into_iter().find(|t| distance(*t, *n) == 1)?;
                let out = DIRECTIONS.iter().map(|d| (n.0 + d.0, n.1 + d.1)).find(|t| {
                    g.map.is_walkable(t.0, t.1)
                        && g.room_at(*t).is_none()
                        && room.distance_to(*t) == 2
                        && g.map.line_of_sight(post, *t)
                })?;
                Some((*n, out, post))
            });
            let Some((near, out, post)) = spot else { continue };
            kinds.push(kind);
            let what = format!("seed {seed}, room {r} ({kind:?})");
            g.actors.truncate(1);
            let id = rat(&mut g, post, r, Temperament::Territorial, false);
            // Two steps off its floor, in plain sight: left alone, and
            // it stays in its room.
            stand(&mut g, out);
            for _ in 0..40 {
                toughen_all(&mut g);
                assert!(g.player_act(Action::Wait));
                assert!(!player_was_hit(&g), "{what}: the player at {out:?} is off its ground");
                assert!(room.contains(g.actor(id).unwrap().pos), "{what}: a resting guard stays on its floor");
            }
            // One step off its floor (in the doorway): attacked.
            stand(&mut g, near);
            let mut hit = false;
            for _ in 0..40 {
                toughen_all(&mut g);
                assert!(g.player_act(Action::Wait));
                hit |= player_was_hit(&g);
            }
            assert!(hit, "{what}: the player in its doorway at {near:?} is attacked");
            // Left outside its room with the player gone, and with
            // someone standing on the tile it came from, it still walks
            // back onto its room's floor (it makes for the room's centre
            // tile, which in a three-cornered room is not the middle of
            // the box: that is rock).
            let far = if g.arrival_room == Some(r) { g.stairs.unwrap() } else { g.arrival };
            stand(&mut g, far);
            let home = g.actor(id).unwrap().mind.home;
            assert_eq!(home, post);
            let a = g.actors.iter_mut().find(|a| a.id == id).unwrap();
            a.pos = out;
            a.mind.foe = None;
            a.mind.target = None;
            let block = statue(&mut g, Species::Rat, home);
            let mut back = None;
            for turn in 0..30 {
                toughen_all(&mut g);
                g.actors.iter_mut().find(|a| a.id == block).unwrap().energy = -1_000_000_000;
                assert!(g.player_act(Action::Wait));
                if room.contains(g.actor(id).unwrap().pos) {
                    back = Some(turn);
                    break;
                }
            }
            assert!(
                back.is_some(),
                "{what}: it never came back in from {out:?} (it is at {:?})",
                g.actor(id).unwrap().pos
            );
            let centre = room.center();
            assert!(
                room.contains(centre) && g.map.is_walkable(centre.0, centre.1),
                "{what}: the room's centre tile is floor"
            );
        }
        if kinds.len() >= 4 {
            break;
        }
    }
    assert_eq!(kinds.len(), 4, "two round and two three-cornered rooms with a deep door: {kinds:?}");
}
