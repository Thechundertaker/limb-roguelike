//! Creature batch 2 rules (src/game/natural_rules.rs): burrow, brood, bone
//! knit, hungry stitches, mimicry, moult, poison-proof. The real creatures
//! are built in parallel, so each test puts the new extra on a rat (or the
//! player) with a test part.

use crate::body::{self, Category, ExtraEffect, LimbPos, Part, PartDef, PartId, BLANK, HUMAN_ARM, RAT_HEAD, RAT_LEG};
use crate::creatures::rules_b2::misspell;
use crate::game::{Action, Cut, Game, Species, Temperament};
use crate::items;
use crate::map::distance;
use crate::rng::Rng;
use crate::status::StatusKind;
use crate::test_util::{bare_arena, index as idx_of, logged, torso};

const fn extra(name: &'static str, effects: &'static [ExtraEffect]) -> PartDef {
    PartDef { name, category: Category::Extra, max_hp: 1, size: 1, extra: effects, ..BLANK }
}

static DIGGER: PartDef = extra("test digging claws", &[ExtraEffect::Burrow]);
static BROODER: PartDef =
    extra("test brood pouch", &[ExtraEffect::Brood { pct: 50, torso: true, young: Species::Hatchling }]);
static KNITTER: PartDef = extra("test bone glue", &[ExtraEffect::BoneKnit { turns: 5, heads_only: false }]);
static HEAD_KNITTER: PartDef = extra("test head glue", &[ExtraEffect::BoneKnit { turns: 5, heads_only: true }]);
static STITCHER: PartDef = extra("test stitches", &[ExtraEffect::HungryStitches]);
static MIMIC: PartDef = extra("test lid", &[ExtraEffect::Mimicry]);
static MOULTER: PartDef = extra("test moulting tail", &[ExtraEffect::Moult(30)]);
static POISON_PROOF: PartDef = extra("test venom-proof blood", &[ExtraEffect::PoisonProof]);
static BLEED_PROOF: PartDef = extra("test dry bones", &[ExtraEffect::PoisonProof, ExtraEffect::BleedProof]);

/// A spot in the small west room: the big room (x 12 to 42, rows 6 to 8
/// open) can't be seen from it.
const WEST: (i32, i32) = (2, 2);

/// A human player at `me`, nothing else on the map.
fn arena(me: (i32, i32)) -> Game {
    bare_arena(7, me)
}

/// Add one more aggressive creature with the given extras on its torso
/// (then spawn hooks run again, as for a creature born with them).
/// Returns its index.
fn spawn(g: &mut Game, species: Species, pos: (i32, i32), extras: &[&'static PartDef]) -> usize {
    let id = g.add_test_enemy(species, pos);
    let idx = idx_of(g, id);
    g.actors[idx].mind.fixed = Some(Temperament::Aggressive);
    let t = torso(g, idx);
    for def in extras {
        let p = Part::new(g.ids().next(), def, LimbPos::Lower);
        g.actors[idx].body.add(p, Some(t));
    }
    g.mimic_on_spawn(idx);
    idx
}

fn legs(g: &Game, idx: usize) -> Vec<PartId> {
    g.actors[idx].body.parts.iter().filter(|p| std::ptr::eq(p.def, &RAT_LEG)).map(|p| p.id).collect()
}

/// A loose rat leg, and its id.
fn loose_leg(g: &mut Game) -> (Part, PartId) {
    let mut donor = body::rat(g.ids());
    let id = donor.parts.iter().find(|p| std::ptr::eq(p.def, &RAT_LEG)).unwrap().id;
    (donor.sever(id).remove(0), id)
}

// ---- Burrow ----

#[test]
fn a_burrower_out_of_sight_digs_in_and_stays_hidden_until_something_is_next_to_it() {
    let mut g = arena(WEST);
    let pos = (30, 7);
    assert!(!g.player_sees(pos));
    let b = spawn(&mut g, Species::Rat, pos, &[&DIGGER]);
    let id = g.actors[b].id;
    g.test_b2_enemy_act(b);
    assert!(g.actors[b].rules.b2.buried, "out of sight, it digs in");
    assert_eq!(g.actors[b].pos, pos, "digging in takes its turn");
    // In plain view but not next to it: still hidden, not hoverable, not
    // a target, and it waits.
    g.actors[0].pos = (pos.0 - 2, pos.1);
    g.update_fov();
    assert!(g.player_sees(pos));
    assert!(g.player_act(Action::Wait));
    let b = idx_of(&g, id);
    assert!(g.is_hidden(&g.actors[b]));
    assert!(g.seen_actor_at(pos).is_none());
    assert!(g.visible_enemies().is_empty());
    let attack = g.actors[0].body.attacks().remove(0);
    assert!(g.shot_chance(&attack, id).is_err());
    assert_eq!(g.actors[b].pos, pos, "a buried creature waits");
    // Step next to it: it bursts out.
    assert!(g.player_act(Action::Move(1, 0)));
    let b = idx_of(&g, id);
    assert!(!g.is_hidden(&g.actors[b]));
    assert!(logged(&g, "A rat bursts from the ground!"), "{:?}", g.log);
    assert!(g.seen_actor_at(g.actors[b].pos).is_some());
}

#[test]
fn the_first_strike_out_of_a_burrow_gets_two_accuracy() {
    let mut g = arena((20, 7));
    let b = spawn(&mut g, Species::Rat, (24, 7), &[&DIGGER]);
    g.actors[b].rules.b2.buried = true;
    let atk = g.actors[b].body.attacks().remove(0);
    let before = g.chance(&g.actors[b], &atk, g.player(), None);
    g.actors[0].pos = (23, 7);
    g.reveal_hidden_near();
    assert!(g.actors[b].rules.b2.surfaced);
    let after = g.chance(&g.actors[b], &atk, g.player(), None);
    assert!(after > before, "{before} -> {after}");
    // The bonus is spent on the first strike.
    g.test_b2_strike(b, 0);
    assert!(!g.actors[b].rules.b2.surfaced);
    assert_eq!(g.chance(&g.actors[b], &atk, g.player(), None), before);
}

#[test]
fn a_burrower_in_sight_of_the_player_does_not_dig_in() {
    let mut g = arena((20, 7));
    let b = spawn(&mut g, Species::Rat, (25, 7), &[&DIGGER]);
    g.test_b2_enemy_act(b);
    assert!(!g.actors[b].rules.b2.buried);
}

#[test]
fn other_creatures_do_not_see_a_buried_creature() {
    let mut g = arena(WEST);
    let b = spawn(&mut g, Species::Rat, (30, 7), &[&DIGGER]);
    let w = spawn(&mut g, Species::Wolf, (34, 7), &[]);
    let rat_id = g.actors[b].id;
    assert_eq!(g.test_b2_fight_target(w), Some(rat_id), "an aggressive wolf hunts the rat in plain view");
    g.actors[b].rules.b2.buried = true;
    assert_eq!(g.test_b2_fight_target(w), None);
}

// ---- Brood ----

#[test]
fn a_brood_scatters_three_young_once_below_its_threshold() {
    let mut g = arena(WEST);
    let s = spawn(&mut g, Species::GiantSpider, (30, 7), &[&BROODER]);
    g.actors[0].pos = (26, 7);
    g.update_fov();
    let t = torso(&g, s);
    let max = g.actors[s].body.part(t).unwrap().max_hp();
    // At half it does nothing yet.
    g.actors[s].body.part_mut(t).unwrap().hp = (max + 1) / 2;
    g.tick_natural_rules(s);
    assert_eq!(g.actors.len(), 2);
    g.actors[s].body.part_mut(t).unwrap().hp = max / 2 - 1;
    g.tick_natural_rules(s);
    let parent = g.actors[s].id;
    let young: Vec<usize> = (0..g.actors.len()).filter(|i| g.actors[*i].species == Some(Species::Hatchling)).collect();
    // The young are the part's own, not the spider's (consistency audit, finding 21).
    assert_eq!(young.len(), 3);
    for y in &young {
        let a = &g.actors[*y];
        assert_eq!(distance(a.pos, (30, 7)), 1);
        assert_eq!(a.rules.b2.parent, Some(parent));
        assert_eq!(g.temperament_of(a), Temperament::Aggressive, "same temperament as the parent");
        assert!(a.points < g.actors[s].points);
    }
    assert!(logged(&g, "Hatchlings scatter from the giant spider!"), "{:?}", g.log);
    // Never again.
    g.actors[s].body.part_mut(t).unwrap().hp = 1;
    g.tick_natural_rules(s);
    assert_eq!(g.actors.len(), 5);
    // The young go for the player, not their parent.
    assert_eq!(g.test_b2_fight_target(young[0]), Some(0));
}

#[test]
fn a_strike_that_takes_it_under_the_threshold_broods_too_and_others_get_hatchlings() {
    let mut g = arena((20, 7));
    let r = spawn(&mut g, Species::Rat, (21, 7), &[&BROODER]);
    let t = torso(&g, r);
    g.actors[r].body.part_mut(t).unwrap().hp = 1;
    // Any strike checks the brood of both sides (here its own hit on the
    // player; thorns could have hurt it).
    g.test_b2_strike(r, 0);
    assert_eq!(g.actors.iter().filter(|a| a.species == Some(Species::Hatchling)).count(), 3);
    assert!(logged(&g, "Hatchlings scatter from the rat!"));
}

#[test]
fn young_are_small_weak_and_never_floor_templates_or_arena_spawns() {
    let mut rng = Rng::new(3);
    for budget in [1.0, 2.0, 3.0, 5.0, 8.0] {
        for _ in 0..200 {
            let s = crate::mutate::pick_template(budget, crate::theme::Home::Anyone, &mut rng);
            assert!(!crate::creatures::young::is_young(s), "{s:?}");
        }
    }
    for seed in 0..40 {
        let g = Game::arena(seed);
        assert!(g.actors.iter().all(|a| a.species.is_none_or(|s| !crate::creatures::young::is_young(s))));
    }
    for s in [Species::Spiderling, Species::Hatchling] {
        let b = s.body(&mut body::IdGen::default());
        assert_eq!(b.size_class(), 1);
        assert_eq!(b.intelligence_tier(), 1);
        assert_eq!(s.tier(), 1);
        assert!(b.parts.iter().any(|p| !p.def.extra.is_empty()), "{s:?} has a tiny extra");
        assert!(
            b.total_points() <= crate::mutate::species_points(Species::Rat) * 1.5,
            "{s:?} is worth little: {}",
            b.total_points()
        );
    }
}

// ---- Bone knit ----

#[test]
fn a_cut_part_crawls_back_and_reattaches_after_five_turns() {
    let mut g = arena((20, 7));
    let k = spawn(&mut g, Species::Rat, (26, 7), &[&KNITTER]);
    let id = g.actors[k].id;
    let leg = legs(&g, k)[0];
    let (holder, slot) = g.actors[k].body.holder_of(leg).unwrap();
    g.test_cut(id, leg, "test", Cut::Sever);
    assert_eq!(legs(&g, k).len(), 3);
    assert_eq!(g.rules.b2.crawling.len(), 1);
    // Out on the floor it crawls back, shown on hover.
    g.actors[k].pos = (28, 7);
    g.tick_natural_rules(k);
    let at = g.floor.iter().find(|(_, p)| p.id == leg).unwrap().0;
    assert_eq!(at, (27, 7), "one tile closer");
    assert_eq!(g.crawling_part_notes(at), vec!["rat leg: crawling back to the rat (4 turns)".to_string()]);
    for _ in 0..3 {
        g.tick_natural_rules(k);
        assert_eq!(legs(&g, k).len(), 3);
    }
    g.tick_natural_rules(k);
    assert_eq!(legs(&g, k).len(), 4);
    assert_eq!(g.actors[k].body.holder_of(leg), Some((holder, slot)), "back in its old slot");
    assert!(g.floor.is_empty() && g.rules.b2.crawling.is_empty());
    assert!(logged(&g, "The rat's rat leg crawls back and knits on again!"), "{:?}", g.log);
}

#[test]
fn a_crawling_part_picked_up_stays_with_the_player() {
    let mut g = arena((20, 7));
    let k = spawn(&mut g, Species::Rat, (26, 7), &[&KNITTER]);
    let id = g.actors[k].id;
    let leg = legs(&g, k)[0];
    g.test_cut(id, leg, "test", Cut::Sever);
    g.actors[k].pos = (40, 7);
    g.actors[0].pos = (26, 7);
    assert!(g.player_act(Action::PickUp));
    assert!(g.inventory.iter().any(|p| p.id == leg));
    let k = idx_of(&g, id);
    for _ in 0..6 {
        g.tick_natural_rules(k);
    }
    assert_eq!(legs(&g, k).len(), 3);
    assert!(g.rules.b2.crawling.is_empty());
}

#[test]
fn a_crawling_part_mulched_is_gone() {
    let mut g = arena((20, 7));
    let k = spawn(&mut g, Species::Rat, (26, 7), &[&KNITTER]);
    let id = g.actors[k].id;
    let leg = legs(&g, k)[0];
    g.test_cut(id, leg, "test", Cut::Sever);
    g.actors[k].pos = (40, 7);
    g.actors[0].pos = (26, 7);
    assert!(g.player_act(Action::MulchPart { source: crate::game::Source::Floor(0) }));
    let k = idx_of(&g, id);
    for _ in 0..6 {
        g.tick_natural_rules(k);
    }
    assert_eq!(legs(&g, k).len(), 3);
}

#[test]
fn head_only_bone_knit_leaves_cut_limbs_alone() {
    let mut g = arena((20, 7));
    let k = spawn(&mut g, Species::Rat, (26, 7), &[&HEAD_KNITTER]);
    let id = g.actors[k].id;
    let leg = legs(&g, k)[0];
    g.test_cut(id, leg, "test", Cut::Sever);
    assert!(g.rules.b2.crawling.is_empty());
    // A second head cut off crawls back.
    let t = torso(&g, k);
    let head = Part::new(g.ids().next(), &RAT_HEAD, LimbPos::Lower);
    let hid = head.id;
    g.actors[k].body.add(head, Some(t));
    g.test_cut(id, hid, "test", Cut::Sever);
    assert_eq!(g.rules.b2.crawling.len(), 1);
    for _ in 0..5 {
        g.tick_natural_rules(k);
    }
    assert!(g.actors[k].body.part(hid).is_some());
}

// ---- Hungry stitches ----

#[test]
fn a_zombie_walks_to_a_loose_limb_and_stitches_it_on_but_not_a_head() {
    let mut g = arena(WEST);
    let z = spawn(&mut g, Species::Rat, (30, 7), &[&STITCHER]);
    let id = g.actors[z].id;
    let leg = legs(&g, z)[0];
    g.test_cut(id, leg, "test", Cut::Destroy);
    assert_eq!(legs(&g, z).len(), 3);
    // A loose rat leg and a loose head two tiles off.
    let (loose, dleg) = loose_leg(&mut g);
    let head = Part::new(g.ids().next(), &RAT_HEAD, LimbPos::Lower);
    g.floor.push(((32, 7), loose));
    g.floor.push(((32, 7), head));
    g.test_b2_enemy_act(z);
    g.test_b2_enemy_act(z);
    assert_eq!(g.actors[z].pos, (32, 7));
    g.test_b2_enemy_act(z);
    assert_eq!(legs(&g, z).len(), 4);
    assert!(g.actors[z].body.part(dleg).is_some());
    assert_eq!(g.floor.len(), 1, "the head stays on the floor");
    assert_eq!(g.floor[0].1.category(), Category::Head);
}

#[test]
fn a_zombie_in_view_is_logged_stitching() {
    let mut g = arena((20, 7));
    let z = spawn(&mut g, Species::Rat, (26, 7), &[&STITCHER]);
    let id = g.actors[z].id;
    let leg = legs(&g, z)[0];
    g.test_cut(id, leg, "test", Cut::Destroy);
    let (loose, _) = loose_leg(&mut g);
    g.floor.push(((26, 7), loose));
    g.test_b2_enemy_act(z);
    assert!(logged(&g, "The rat stitches the rat leg onto itself."), "{:?}", g.log);
}

// ---- Mimicry ----

#[test]
fn a_mimic_shows_as_gear_with_a_wrong_name_and_reveals_when_you_come_near() {
    let mut g = arena((20, 7));
    let m = spawn(&mut g, Species::Rat, (25, 7), &[&MIMIC]);
    let id = g.actors[m].id;
    let real = g.actors[m].rules.b2.disguise.as_ref().unwrap().def.name;
    let (fake, _) = g.fake_gear_at((25, 7)).expect("shows as gear");
    assert_ne!(fake, real);
    assert!(fake.len() == real.len() || fake.len() == real.len() + 1, "{fake} vs {real}");
    assert!(g.seen_actor_at((25, 7)).is_none());
    assert!(g.visible_enemies().is_empty());
    // It doesn't act while hidden, and nobody hunts it.
    g.test_b2_enemy_act(m);
    assert_eq!(g.actors[m].pos, (25, 7));
    let w = spawn(&mut g, Species::Wolf, (28, 7), &[]);
    assert_eq!(g.test_b2_fight_target(w), Some(0));
    g.actors.truncate(2);
    // Walk up to it.
    g.actors[0].pos = (23, 7);
    assert!(g.player_act(Action::Move(1, 0)));
    let m = idx_of(&g, id);
    assert!(g.actors[m].rules.b2.disguise.is_none());
    assert!(logged(&g, &format!("The {real} was a mimic!")), "{:?}", g.log);
    assert!(g.fake_gear_at(g.actors[m].pos).is_none());
    assert!(g.seen_actor_at(g.actors[m].pos).is_some());
}

#[test]
fn a_mimics_disguise_is_the_same_for_the_same_seed() {
    let mut a = arena((20, 7));
    let m = spawn(&mut a, Species::Rat, (25, 7), &[&MIMIC]);
    let mut b = arena((20, 7));
    let n = spawn(&mut b, Species::Rat, (25, 7), &[&MIMIC]);
    assert_eq!(
        a.actors[m].rules.b2.disguise.as_ref().unwrap().fake,
        b.actors[n].rules.b2.disguise.as_ref().unwrap().fake
    );
}

#[test]
fn misspelled_names_are_always_wrong() {
    let mut rng = Rng::new(9);
    for def in items::ALL_GEAR {
        for _ in 0..20 {
            assert_ne!(misspell(def.name, &mut rng), def.name);
        }
    }
}

// ---- Moult ----

#[test]
fn moult_regrows_a_lost_limb_every_thirty_turns() {
    let mut g = arena(WEST);
    let l = spawn(&mut g, Species::Rat, (30, 7), &[&MOULTER]);
    let id = g.actors[l].id;
    let leg = legs(&g, l)[0];
    let (holder, slot) = g.actors[l].body.holder_of(leg).unwrap();
    g.test_cut(id, leg, "test", Cut::Destroy);
    assert_eq!(legs(&g, l).len(), 3);
    g.actors[l].turns = 29;
    g.tick_natural_rules(l);
    assert_eq!(legs(&g, l).len(), 3);
    g.actors[l].turns = 30;
    g.tick_natural_rules(l);
    assert_eq!(legs(&g, l).len(), 4);
    let new = g.actors[l].body.part(holder).unwrap().slots[slot].expect("the old slot is filled");
    let p = g.actors[l].body.part(new).unwrap();
    assert!(std::ptr::eq(p.def, &RAT_LEG));
    assert_eq!(p.hp, p.max_hp());
    assert!(g.actors[l].rules.b2.lost.is_empty());
}

#[test]
fn a_grafted_moult_part_regrows_the_players_natural_limbs_not_grafts() {
    let mut g = arena((20, 7));
    let t = torso(&g, 0);
    let moult = Part::new(g.ids().next(), &MOULTER, LimbPos::Lower);
    g.actors[0].body.add(moult, Some(t));
    // Lose a natural arm, graft a rat leg in its place, then lose that.
    let arm = g.player().body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_ARM)).unwrap().id;
    let (holder, slot) = g.player().body.holder_of(arm).unwrap();
    g.test_cut(0, arm, "test", Cut::Destroy);
    let rat_leg = Part::new(g.ids().next(), &RAT_LEG, LimbPos::Upper);
    let rid = rat_leg.id;
    g.actors[0].body.attach(holder, slot, rat_leg).unwrap();
    g.test_cut(0, rid, "test", Cut::Destroy);
    assert_eq!(g.player().rules.b2.lost.len(), 1, "only the natural arm counts");
    let arms = |g: &Game| g.player().body.parts.iter().filter(|p| std::ptr::eq(p.def, &HUMAN_ARM)).count();
    assert_eq!(arms(&g), 1);
    g.player_turns = 29;
    assert!(g.player_act(Action::Wait));
    assert_eq!(arms(&g), 2);
    let new = g.player().body.part(holder).unwrap().slots[slot].unwrap();
    let p = g.player().body.part(new).unwrap();
    assert!(std::ptr::eq(p.def, &HUMAN_ARM));
    assert_eq!(p.hp, p.max_hp());
    assert!(logged(&g, "You moult and regrow your human arm!"), "{:?}", g.log);
    assert!(g.player().rules.b2.lost.is_empty());
}

// ---- Poison-proof ----

#[test]
fn poison_proof_shrugs_off_poison_but_still_bleeds() {
    let mut g = arena((20, 7));
    let m = spawn(&mut g, Species::Rat, (24, 7), &[&POISON_PROOF]);
    assert!(!g.test_b2_inflict(m, StatusKind::Poison));
    assert!(g.actors[m].status.get(StatusKind::Poison).is_none());
    assert!(logged(&g, "The rat shrugs off the poison."), "{:?}", g.log);
    assert!(g.test_b2_inflict(m, StatusKind::Bleed));
    let s = spawn(&mut g, Species::Rat, (25, 8), &[&BLEED_PROOF]);
    assert!(!g.test_b2_inflict(s, StatusKind::Bleed));
    assert!(!g.test_b2_inflict(s, StatusKind::Poison));
    assert!(logged(&g, "The rat shrugs off the bleeding."));
}
