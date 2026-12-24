//! Consumables, effects agent (handoff/consumables-build-handoff.md,
//! sections 2, 4-7): drinking, throwing and learning potions, organ
//! traits on parts, and the five good statuses.

use crate::body::{Category, IdGen, PartId, HUMAN_ARM, HUMAN_LEG};
use crate::consumables::{Consumable, OrganKind, OrganTrait, PotionKind, HIDE_MAX, MULCH_POTION};
use crate::element::Element;
use crate::game::{Action, ConsumableSource, Cut, Game, Shot, Species, Thing, PLAYER_ID};
use crate::status::{StatusKind, FLOWING_SPEED};
use crate::test_util::{find, give, human_game, logged, organ_with, sturdy, toughen};

fn potion(kind: PotionKind) -> Consumable {
    Consumable::potion(kind, 1)
}

/// A species whose fresh body has main element `Some(_)` / None.
fn species_with_element(want: bool) -> (Species, Option<Element>) {
    Species::ALL
        .iter()
        .map(|s| (*s, s.body(&mut IdGen::default()).base_net_affinity().strongest()))
        .find(|(_, e)| e.is_some() == want)
        .unwrap()
}

/// Use (E) the first pack consumable; organs on `part`.
fn use_first(g: &mut Game, part: Option<PartId>) -> bool {
    g.player_act(Action::Use { source: ConsumableSource::Inventory(0), part })
}

fn arm(g: &Game) -> PartId {
    find(&g.player().body, &HUMAN_ARM)
}

// ---- Drinking and learning ----

#[test]
fn drinking_heals_learns_and_uses_one_from_the_stack() {
    let mut g = human_game(1);
    let arm = arm(&g);
    g.actors[0].body.part_mut(arm).unwrap().hp = 1;
    let mut c = potion(PotionKind::Mending);
    c.count = 2;
    g.consumables.push(c);
    let look = g.lore.name(&potion(PotionKind::Mending));
    assert!(!g.lore.knows_potion(PotionKind::Mending));
    assert!(use_first(&mut g, None));
    let a = g.player().body.part(arm).unwrap();
    assert_eq!(a.hp, a.max_hp());
    assert!(g.lore.knows_potion(PotionKind::Mending));
    assert!(logged(&g, &format!("The {look} was a mending potion.")), "{:?}", g.log);
    assert_eq!(g.consumables[0].count, 1);
    assert_eq!(g.player_turns, 1, "using takes a turn");
}

#[test]
fn drinking_straight_off_the_floor_needs_no_hands() {
    let mut g = human_game(2);
    let pos = g.player().pos;
    g.drop_consumable_at(pos, potion(PotionKind::Mulch));
    let before = g.mulch;
    assert!(g.player_act(Action::Use { source: ConsumableSource::Floor(0), part: None }));
    assert_eq!(g.mulch, before + MULCH_POTION);
    assert!(g.consumables_at(pos).is_empty());
}

#[test]
fn every_potion_kind_drinks_and_shatters_without_panic() {
    for kind in PotionKind::all() {
        let mut g = human_game(3);
        toughen(&mut g);
        let rat = sturdy(&mut g, Species::Rat, (5, 4));
        g.drink(0, Consumable::potion(kind, 2));
        g.drink(rat, Consumable::potion(kind, 2));
        let at = g.actors[rat].pos;
        g.shatter(0, at, Consumable::potion(kind, 2));
        assert!(g.lore.knows_potion(kind), "{kind:?}");
    }
}

#[test]
fn a_seen_throw_teaches_and_an_unseen_or_bare_one_does_not() {
    // Seen: the rat in view takes the venom, the kind is learned.
    let mut g = human_game(4);
    let rat = sturdy(&mut g, Species::Rat, (5, 4));
    g.shatter(0, (5, 4), potion(PotionKind::Venom));
    assert!(g.actors[rat].status.has(StatusKind::Poison));
    assert!(g.lore.knows_potion(PotionKind::Venom));

    // Bare floor in view: nothing affected, nothing learned.
    let mut g = human_game(4);
    g.shatter(0, (5, 4), potion(PotionKind::Venom));
    assert!(!g.lore.knows_potion(PotionKind::Venom));

    // Out of view: it works on the rat, but the player learns nothing.
    let mut g = human_game(4);
    let rat = sturdy(&mut g, Species::Rat, (6, 4));
    give(&mut g, 0, StatusKind::Blinded, 50, 10);
    assert!(!g.player_sees((6, 4)));
    g.shatter(0, (6, 4), potion(PotionKind::Venom));
    assert!(g.actors[rat].status.has(StatusKind::Poison));
    assert!(!g.lore.knows_potion(PotionKind::Venom));
}

#[test]
fn gas_reaches_everyone_within_one_tile_and_heals_hit_whoever_is_hit() {
    let mut g = human_game(5);
    let a = sturdy(&mut g, Species::Rat, (6, 4));
    let b = sturdy(&mut g, Species::Rat, (7, 5));
    let c = sturdy(&mut g, Species::Rat, (8, 4));
    g.shatter(0, (6, 4), potion(PotionKind::Ink));
    assert!(g.actors[a].status.has(StatusKind::Blinded));
    assert!(g.actors[b].status.has(StatusKind::Blinded));
    assert!(!g.actors[c].status.has(StatusKind::Blinded), "two tiles away");
    // A thrown tonic helps its target, enemy or not.
    g.shatter(0, (8, 4), potion(PotionKind::Tonic(Element::Metal)));
    assert!(g.actors[c].status.has(StatusKind::Ironclad));
}

#[test]
fn thrown_mulch_leaves_a_pile_and_organs_land_whole() {
    let mut g = human_game(6);
    g.shatter(0, (5, 4), potion(PotionKind::Mulch));
    assert_eq!(g.mulch_at((5, 4)), MULCH_POTION);
    assert!(g.lore.knows_potion(PotionKind::Mulch), "the splash was seen");
    let organ = Consumable::organ(OrganKind::Heart, Species::Rat, 1);
    g.shatter(0, (5, 5), organ);
    assert_eq!(g.consumables_at((5, 5)).len(), 1);
}

#[test]
fn the_player_can_throw_one_potion_from_a_stack() {
    let mut g = human_game(7);
    let rat = sturdy(&mut g, Species::Rat, (6, 4));
    let id = g.actors[rat].id;
    let mut c = potion(PotionKind::Sleep);
    c.count = 3;
    g.consumables.push(c);
    let shot = Shot::Throw(Thing::Consumable(ConsumableSource::Inventory(0)));
    let opt = g.shot_options().into_iter().find(|o| o.shot == shot).expect("a throw option");
    assert_eq!(opt.attack.size, 1);
    assert!(opt.label.starts_with("throw ") && opt.label.contains("potion"), "{}", opt.label);
    assert!(g.player_act(Action::Shoot { shot, target: id }));
    assert_eq!(g.consumables[0].count, 2);
    assert!(g.floor_consumables.is_empty(), "a potion always shatters");
    assert!(logged(&g, "shatters"), "{:?}", g.log);
}

// ---- Potion effects ----

#[test]
fn clarity_clears_harmful_statuses_only() {
    let mut g = human_game(8);
    give(&mut g, 0, StatusKind::Poison, 1, 5);
    give(&mut g, 0, StatusKind::Slow, 10, 5);
    give(&mut g, 0, StatusKind::Kindled, 1, 5);
    g.drink(0, potion(PotionKind::Clarity));
    let s = &g.player().status;
    assert!(!s.has(StatusKind::Poison) && !s.has(StatusKind::Slow));
    assert!(s.has(StatusKind::Kindled));
}

#[test]
fn binding_and_rejection_stay_within_0_and_100_percent() {
    let mut g = human_game(9);
    g.drink(0, Consumable::potion(PotionKind::Binding, 2));
    assert!(g.player().body.parts.iter().all(|p| (p.acceptance - 0.2).abs() < 1e-4));
    for _ in 0..6 {
        g.drink(0, Consumable::potion(PotionKind::Binding, 2));
    }
    assert!(g.player().body.parts.iter().all(|p| p.acceptance <= 1.0));
    for _ in 0..8 {
        g.drink(0, potion(PotionKind::Rejection));
    }
    assert!(g.player().body.parts.iter().all(|p| p.acceptance == 0.0 && p.hp <= p.max_hp()));
}

#[test]
fn rot_drops_the_most_hurt_limb_loose() {
    let mut g = human_game(10);
    let leg = find(&g.player().body, &HUMAN_LEG);
    g.actors[0].body.part_mut(leg).unwrap().hp = 1;
    g.drink(0, potion(PotionKind::Rot));
    assert!(g.player().body.part(leg).is_none());
    assert!(g.floor.iter().any(|(_, p)| p.id == leg), "loose, can be grafted again");
}

#[test]
fn budding_grows_one_free_slot() {
    let mut g = human_game(11);
    let slots = |g: &Game| g.player().body.parts.iter().map(|p| p.slots.len()).sum::<usize>();
    let before = slots(&g);
    g.drink(0, potion(PotionKind::Budding));
    assert_eq!(slots(&g), before + 1);
    assert!(g.player().body.parts.iter().all(|p| p.bought_slots == 0), "free: the price doesn't rise");
}

#[test]
fn regrowth_regrows_the_next_lost_limb_after_20_turns() {
    let mut g = human_game(12);
    g.drink(0, potion(PotionKind::Regrowth));
    let arms = |g: &Game| g.player().body.parts.iter().filter(|p| std::ptr::eq(p.def, &HUMAN_ARM)).count();
    let arm = arm(&g);
    let before = arms(&g);
    g.test_cut(PLAYER_ID, arm, "test", Cut::Sever);
    assert_eq!(arms(&g), before - 1);
    for _ in 0..19 {
        g.player_act(Action::Wait);
    }
    assert_eq!(arms(&g), before - 1, "not yet");
    g.player_act(Action::Wait);
    assert_eq!(arms(&g), before, "{:?}", g.log);
    assert!(logged(&g, "You regrow your human arm!"));
    // One-shot: the next loss stays lost.
    let arm = find(&g.player().body, &HUMAN_ARM);
    g.test_cut(PLAYER_ID, arm, "test", Cut::Sever);
    for _ in 0..25 {
        g.player_act(Action::Wait);
    }
    assert_eq!(arms(&g), before - 1);
}

// ---- Good statuses ----

#[test]
fn tonics_give_good_statuses_at_potency() {
    let mut g = human_game(13);
    g.drink(0, Consumable::potion(PotionKind::Tonic(Element::Fire), 2));
    assert_eq!(g.player().status.power(StatusKind::Kindled), 2);
    let lines = g.status_lines(g.player());
    assert!(lines.iter().any(|l| l.text.starts_with("Kindled") && !l.harmful));
}

#[test]
fn flourishing_heals_the_most_hurt_part_each_turn() {
    let mut g = human_game(14);
    let arm = arm(&g);
    g.actors[0].body.part_mut(arm).unwrap().hp = 1;
    give(&mut g, 0, StatusKind::Flourishing, 2, 5);
    g.player_act(Action::Wait);
    assert_eq!(g.player().body.part(arm).unwrap().hp, 3);
}

#[test]
fn kindled_and_ironclad_change_hit_damage() {
    let mut g = human_game(15);
    let rat = sturdy(&mut g, Species::Rat, (4, 4));
    let atk = g.player().body.attacks()[0].clone();
    assert_eq!(g.damage_after_statuses(0, rat, &atk, 3), 3);
    give(&mut g, 0, StatusKind::Kindled, 2, 5);
    assert_eq!(g.damage_after_statuses(0, rat, &atk, 3), 5);
    give(&mut g, rat, StatusKind::Ironclad, 10, 5);
    assert_eq!(g.damage_after_statuses(0, rat, &atk, 3), 1, "never below 1");
    assert_eq!(g.damage_after_statuses(0, rat, &atk, 0), 1, "kindled lifts a stopped hit, ironclad keeps 1");
}

#[test]
fn grounded_adds_accuracy_and_flowing_adds_speed() {
    let mut g = human_game(16);
    let speed = g.actor_speed(g.player());
    give(&mut g, 0, StatusKind::Grounded, 2, 5);
    assert_eq!(g.accuracy_penalty(g.player()), -2);
    give(&mut g, 0, StatusKind::Flowing, 2, 5);
    assert_eq!(g.actor_speed(g.player()), speed + 2 * FLOWING_SPEED);
}

#[test]
fn a_tonic_scales_with_the_drinkers_affinity() {
    // Scaled like Burning: a body weak to Fire gets more out of a fire
    // tonic.
    let mut g = human_game(17);
    let e = Element::Fire;
    // Weakness to fire: a Metal-heavy body (fire beats metal) scores
    // below 0, so the multiplier is above 1.
    for p in g.actors[0].body.parts.iter_mut() {
        p.def = crate::body::organ_variant(p.def, Some(Element::Metal), 5);
    }
    let m = g.player().body.net_affinity().status_multiplier(e);
    assert!(m > 1.0, "{m}");
    g.drink(0, Consumable::potion(PotionKind::Tonic(e), 4));
    assert!(g.player().status.power(StatusKind::Kindled) >= 4);
}

// ---- Organs ----

#[test]
fn organs_need_a_part_and_learn_their_kind_even_when_nothing_changes() {
    let mut g = human_game(18);
    let kind = organ_with(&g, OrganTrait::Affinity);
    let (neutral, _) = species_with_element(false);
    g.consumables.push(Consumable::organ(kind, neutral, 1));
    assert!(!use_first(&mut g, None), "organs need a part");
    assert_eq!(g.consumables.len(), 1);
    let arm = arm(&g);
    let before = g.player().body.part(arm).unwrap().def.element;
    assert!(use_first(&mut g, Some(arm)));
    assert!(g.consumables.is_empty(), "used up anyway");
    assert_eq!(g.player().body.part(arm).unwrap().def.element, before);
    assert!(g.lore.knows_organ(kind));
    assert!(logged(&g, "Nothing changes."));
}

#[test]
fn affinity_organ_gives_the_element_then_flips_it_to_neutral() {
    let mut g = human_game(19);
    let kind = organ_with(&g, OrganTrait::Affinity);
    let (species, e) = species_with_element(true);
    let arm = arm(&g);
    let value = g.player().body.part(arm).unwrap().spare_mulch_value();
    g.apply_organ(arm, Consumable::organ(kind, species, 1)).unwrap();
    let a = g.player().body.part(arm).unwrap();
    assert_eq!(a.def.element, e);
    assert_eq!(a.def.name, "human arm");
    assert_eq!(a.spare_mulch_value(), value, "organ changes keep the mulch value");
    assert!(logged(&g, "affinity"));
    g.apply_organ(arm, Consumable::organ(kind, species, 1)).unwrap();
    assert_eq!(g.player().body.part(arm).unwrap().def.element, None, "same element: neutral");
}

#[test]
fn size_organ_steps_toward_the_source_size() {
    let mut g = human_game(20);
    let kind = organ_with(&g, OrganTrait::Size);
    let arm = arm(&g);
    let size = g.player().body.part(arm).unwrap().def.size;
    let big = *Species::ALL.iter().find(|s| s.size_class() >= size + 2).unwrap();
    g.apply_organ(arm, Consumable::organ(kind, big, 1)).unwrap();
    assert_eq!(g.player().body.part(arm).unwrap().def.size, size + 1);
    let small = *Species::ALL.iter().find(|s| s.size_class() < size).unwrap();
    g.apply_organ(arm, Consumable::organ(kind, small, 1)).unwrap();
    g.apply_organ(arm, Consumable::organ(kind, small, 1)).unwrap();
    assert_eq!(g.player().body.part(arm).unwrap().def.size, size - 1);
}

#[test]
fn strongest_extra_organ_lends_the_extra_once() {
    let mut g = human_game(21);
    let kind = organ_with(&g, OrganTrait::StrongestExtra);
    let arm = arm(&g);
    let eva = g.player().body.evasion();
    // A cat's only extra is its whiskers (+2 evasion).
    g.apply_organ(arm, Consumable::organ(kind, Species::Cat, 1)).unwrap();
    assert_eq!(g.player().body.part(arm).unwrap().organ.extras.len(), 1);
    assert!(g.player().body.evasion() > eva);
    g.apply_organ(arm, Consumable::organ(kind, Species::Cat, 1)).unwrap();
    assert_eq!(g.player().body.part(arm).unwrap().organ.extras.len(), 1, "already has it");
}

#[test]
fn toughness_and_kinship_scale_with_tier_and_potency() {
    let mut g = human_game(22);
    let arm = arm(&g);
    let tough = organ_with(&g, OrganTrait::Toughness);
    let max = g.player().body.part(arm).unwrap().max_hp();
    g.apply_organ(arm, Consumable::organ(tough, Species::Hound, 2)).unwrap(); // tier 2 x 2 x P2
    let a = g.player().body.part(arm).unwrap();
    assert_eq!((a.max_hp(), a.hp), (max + 8, max + 8));
    let kin = organ_with(&g, OrganTrait::Kinship);
    g.apply_organ(arm, Consumable::organ(kin, Species::Hound, 1)).unwrap(); // tier 2 x 10%
    assert!((g.player().body.part(arm).unwrap().acceptance - 0.2).abs() < 1e-4);
    for _ in 0..6 {
        g.apply_organ(arm, Consumable::organ(kin, Species::Hound, 1)).unwrap();
    }
    assert_eq!(g.player().body.part(arm).unwrap().acceptance, 1.0, "capped at 100%");
}

#[test]
fn hide_stacks_to_its_cap_and_travels_with_the_part() {
    let mut g = human_game(23);
    let kind = organ_with(&g, OrganTrait::Hide);
    let arm = arm(&g);
    let armour = g.player().body.protection(arm);
    for _ in 0..(HIDE_MAX + 1) {
        g.consumables.push(Consumable::organ(kind, Species::Rat, 1));
        assert!(use_first(&mut g, Some(arm)));
    }
    assert!(g.consumables.is_empty(), "the use past the cap was still spent");
    assert_eq!(g.player().body.protection(arm), armour + HIDE_MAX);
    assert!(logged(&g, "Nothing changes."));
    g.test_cut(PLAYER_ID, arm, "test", Cut::Sever);
    let (_, loose) = g.floor.iter().find(|(_, p)| p.id == arm).unwrap();
    assert_eq!(loose.organ.armour, HIDE_MAX);
}

#[test]
fn a_mind_tier_3_organ_reveals_one_unknown_potion() {
    let mut g = human_game(24);
    let smart = *Species::ALL.iter().find(|s| s.body(&mut IdGen::default()).intelligence_tier() >= 3).unwrap();
    let dumb = Species::Rat;
    let kind = OrganKind::Heart;
    let arm = arm(&g);
    let unknown = g.lore.unknown_potions().len();
    g.apply_organ(arm, Consumable::organ(kind, dumb, 1)).unwrap();
    assert_eq!(g.lore.unknown_potions().len(), unknown);
    g.apply_organ(arm, Consumable::organ(kind, smart, 1)).unwrap();
    assert_eq!(g.lore.unknown_potions().len(), unknown - 1);
    assert!(logged(&g, "memories"), "{:?}", g.log);
}

#[test]
fn every_organ_trait_works_on_every_kind_of_part() {
    let mut g = human_game(25);
    let ids: Vec<PartId> = g.player().body.parts.iter().map(|p| p.id).collect();
    for &kind in OrganKind::ALL.iter() {
        for &id in &ids {
            for s in [Species::Rat, Species::Crab, Species::Ape] {
                g.apply_organ(id, Consumable::organ(kind, s, 3)).unwrap();
            }
        }
    }
    assert!(g.player().body.parts.iter().all(|p| p.hp <= p.max_hp() && p.organ.armour <= HIDE_MAX));
    assert!(g.player().body.parts.iter().any(|p| p.category() == Category::Head));
}
