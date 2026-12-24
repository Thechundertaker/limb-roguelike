//! Tests for items pass 1: inventory capacity, holding weapons, armour,
//! equipping, throwing and firing.

use crate::body::{
    self, ape, human, Category, DamageType, LimbPos, Part, PartId, APE_HAND, HUMAN_ARM, HUMAN_HAND, HUMAN_HEAD,
};
use crate::game::{ranged_chance, Action, Game, GearSource, Shot, Source, Species, Thing};
use crate::items::{self, Gear, GearDef, ARROWS, CLUB, GREATSWORD, HELMET, KNIFE, MAUL, SHORTBOW, SHORT_SWORD};
use crate::test_util::{all_of as all, find, gearless_arena};

/// The player at (3, 4) of the arena, no gear about.
fn human_game(seed: u64) -> Game {
    gearless_arena(seed, (3, 4))
}

fn gear(g: &mut Game, def: &'static GearDef) -> Gear {
    Gear::new(g.ids().next(), def)
}

fn on_floor(g: &mut Game, def: &'static GearDef) {
    let item = gear(g, def);
    let pos = g.player().pos;
    g.floor_gear.push((pos, item));
}

fn equip_floor(g: &mut Game, def: &'static GearDef, on: PartId) -> bool {
    on_floor(g, def);
    let i = g.gear_at(g.player().pos).len() - 1;
    g.player_act(Action::Equip { source: GearSource::Floor(i), on })
}

/// An enemy that can't die or move off, standing `dx` tiles east.
fn sturdy(g: &mut Game, species: Species, dx: i32) -> u32 {
    let me = g.player().pos;
    let id = g.place_only_enemy(species, (me.0 + dx, me.1));
    for p in g.actors[1].body.parts.iter_mut() {
        p.hp = 100_000;
    }
    g.actors[1].energy = -1_000_000;
    id
}

// ---- Capacity ----

#[test]
fn a_human_with_two_hands_carries_eight() {
    let g = human_game(1);
    assert_eq!(g.capacity(), 8);
}

#[test]
fn capacity_counts_appendages_by_where_they_sit() {
    let mut g = human_game(1);
    // A hand moved to a lower slot is a grasping appendage not on an arm: 2.
    let hand = find(&g.player().body, &HUMAN_HAND);
    let arm = g.player().body.holder_of(hand).unwrap().0;
    assert!(g.player_act(Action::SetLimbPos { part: arm, pos: LimbPos::Lower }));
    assert_eq!(g.capacity(), 4 + 2);
    // Both hands gone: feet on legs carry nothing.
    for h in all(&g.player().body, &HUMAN_HAND) {
        g.actors[0].body.sever(h);
    }
    assert_eq!(g.capacity(), 0);
    assert!(!g.player().body.can_carry());
}

#[test]
fn losing_a_hand_drops_what_no_longer_fits() {
    let mut g = human_game(2);
    for _ in 0..8 {
        let p = Part::new(g.ids().next(), &HUMAN_HAND, LimbPos::Upper);
        g.inventory.push(p);
    }
    let hand = find(&g.player().body, &HUMAN_HAND);
    let arm = g.player().body.holder_of(hand).unwrap().0;
    assert!(g.player_act(Action::SetLimbPos { part: arm, pos: LimbPos::Lower }));
    assert_eq!(g.capacity(), 6);
    assert_eq!(g.carried(), 6);
    assert_eq!(g.items_at(g.player().pos).len(), 2);
}

// ---- Holding weapons ----

#[test]
fn hands_needed_follow_size_minus_grip() {
    let mut ids = body::IdGen::default();
    let b = human(&mut ids);
    let hand = find(&b, &HUMAN_HAND);
    assert_eq!(b.hands_for(hand, SHORT_SWORD.size).unwrap().len(), 1);
    assert_eq!(b.hands_for(hand, GREATSWORD.size).unwrap().len(), 2);
    assert!(b.hands_for(hand, MAUL.size).is_err(), "a size 4 maul needs 3 human hands");
    // Mixed sizes: an ape hand (grip 3) plus a human hand holds a size 4 maul.
    let mut b = b;
    let other = all(&b, &HUMAN_HAND)[1];
    let ape_hand = Part::new(ids.next(), &APE_HAND, LimbPos::Upper);
    b.swap(other, ape_hand).unwrap();
    assert_eq!(b.hands_for(hand, MAUL.size).unwrap().len(), 2);
}

#[test]
fn a_held_weapon_replaces_the_hands_attack() {
    let mut g = human_game(3);
    let hand = find(&g.player().body, &HUMAN_HAND);
    assert!(equip_floor(&mut g, &SHORT_SWORD, hand));
    let atk = g.player().body.attacks().into_iter().find(|a| a.source == hand).unwrap();
    assert_eq!(atk.verb, "slash");
    assert_eq!(atk.damage_type, DamageType::Sharp);
    assert_eq!(atk.source_name, "short sword");
    assert!(atk.weapon.is_some());
    // The other hand still punches.
    assert_eq!(g.player().body.attacks().iter().filter(|a| a.verb == "punch").count(), 1);
}

#[test]
fn a_two_handed_weapon_takes_both_hands_and_both_gain_acceptance() {
    let mut g = human_game(4);
    let hands = all(&g.player().body, &HUMAN_HAND);
    assert!(equip_floor(&mut g, &GREATSWORD, hands[0]));
    let body = &g.player().body;
    assert_eq!(body.grips.len(), 1);
    assert_eq!(body.grips[0].hands, hands);
    let atks = body.attacks();
    assert_eq!(atks.iter().filter(|a| a.verb == "cleave").count(), 1);
    assert_eq!(atks.iter().filter(|a| a.verb == "punch").count(), 0, "the helper hand doesn't punch");
    let id = sturdy(&mut g, Species::Hound, 1);
    let i = g.player().body.attacks().iter().position(|a| a.verb == "cleave").unwrap();
    for _ in 0..30 {
        g.player_act(Action::Attack { target: id, attack: i, aim: None });
    }
    let body = &g.player().body;
    assert!(body.part(hands[0]).unwrap().acceptance > 0.0);
    assert!(body.part(hands[1]).unwrap().acceptance > 0.0, "the helping hand gains acceptance too");
}

#[test]
fn equipping_from_the_floor_needs_no_free_slot_and_takes_a_turn() {
    let mut g = human_game(5);
    for _ in 0..8 {
        let p = Part::new(g.ids().next(), &HUMAN_HAND, LimbPos::Upper);
        g.inventory.push(p);
    }
    let hand = find(&g.player().body, &HUMAN_HAND);
    let before = g.player_turns;
    assert!(equip_floor(&mut g, &CLUB, hand));
    assert_eq!(g.player_turns - before, 1);
    // Swapping in a second weapon sends the first to the floor (full pack).
    assert!(equip_floor(&mut g, &SHORT_SWORD, hand));
    assert!(g.gear_at(g.player().pos).iter().any(|x| std::ptr::eq(x.def, &CLUB)));
}

#[test]
fn moving_a_holding_arm_down_lets_go() {
    let mut g = human_game(6);
    let hand = find(&g.player().body, &HUMAN_HAND);
    assert!(equip_floor(&mut g, &SHORT_SWORD, hand));
    let arm = g.player().body.holder_of(hand).unwrap().0;
    assert!(g.player_act(Action::SetLimbPos { part: arm, pos: LimbPos::Lower }));
    assert!(g.player().body.grips.is_empty());
    assert!(g.gear.iter().any(|x| std::ptr::eq(x.def, &SHORT_SWORD)));
}

#[test]
fn unequip_and_drop() {
    let mut g = human_game(7);
    let hand = find(&g.player().body, &HUMAN_HAND);
    assert!(equip_floor(&mut g, &KNIFE, hand));
    let id = g.player().body.grips[0].gear.id;
    assert!(g.player_act(Action::Unequip { gear: id }));
    assert_eq!(g.gear.len(), 1);
    assert!(g.player_act(Action::Drop { thing: Thing::Gear(GearSource::Inventory(0)) }));
    assert!(g.gear.is_empty());
    assert_eq!(g.gear_at(g.player().pos).len(), 1);
    assert!(!g.player_act(Action::Drop { thing: Thing::Gear(GearSource::Floor(0)) }));
}

// ---- Armour ----

#[test]
fn armour_fits_its_category_and_cuts_damage() {
    let mut g = human_game(8);
    let head = find(&g.player().body, &HUMAN_HEAD);
    let arm = find(&g.player().body, &HUMAN_ARM);
    assert!(!equip_floor(&mut g, &HELMET, arm), "a helmet doesn't go on an arm");
    assert_eq!(g.equip_targets(GearSource::Floor(0)), vec![head]);
    assert!(g.player_act(Action::Equip { source: GearSource::Floor(0), on: head }));
    assert_eq!(g.player().body.protection(head), 2);
}

#[test]
fn armour_drops_with_a_severed_part_and_dies_with_a_destroyed_one() {
    let mut ids = body::IdGen::default();
    let mut b = human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    b.wear(arm, Gear::new(ids.next(), &items::BRACER)).unwrap();
    let loose = b.sever(arm);
    assert!(loose[0].armour.is_some(), "armour stays on the severed part");
    let mut b = human(&mut ids);
    let arm = find(&b, &HUMAN_ARM);
    b.wear(arm, Gear::new(ids.next(), &items::BRACER)).unwrap();
    b.destroy(arm);
    assert!(b.parts.iter().all(|p| p.armour.is_none()));
}

#[test]
fn a_killed_creature_drops_its_gear() {
    let mut g = human_game(9);
    let id = g.place_only_enemy(Species::Ape, (4, 4));
    g.actors[1].energy = -1_000_000;
    let sword = gear(&mut g, &SHORT_SWORD);
    let hand = find(&g.actors[1].body, &APE_HAND);
    g.actors[1].body.hold(hand, sword).unwrap();
    let head = g.actors[1].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    let helmet = gear(&mut g, &HELMET);
    g.actors[1].body.wear(head, helmet).unwrap();
    let foot = find(&g.actors[1].body, &body::APE_FOOT);
    let gauntlet = gear(&mut g, &items::GAUNTLET);
    g.actors[1].body.wear(foot, gauntlet).unwrap();
    g.mulch_chance = 100;
    // Cut the head off: the ape dies and everything it wore or held drops.
    g.actors[1].body.parts.iter_mut().find(|p| p.id == head).unwrap().hp = 1;
    let hands = all(&g.player().body, &HUMAN_HAND);
    assert!(equip_floor(&mut g, &GREATSWORD, hands[0]));
    g.floor_gear.clear();
    for _ in 0..200 {
        if g.actor(id).is_none() {
            break;
        }
        let i = g.player().body.attacks().iter().position(|a| a.verb == "cleave").unwrap();
        g.actors[0].energy = 1000;
        g.player_act(Action::Attack { target: id, attack: i, aim: Some(head) });
    }
    assert!(g.actor(id).is_none(), "{:?}", g.log);
    let names: Vec<&str> = g.floor_gear.iter().map(|(_, x)| x.def.name).collect();
    // The helmet went with the destroyed head; the gauntlet's foot rotted
    // into mulch, which leaves the gauntlet on the floor.
    assert_eq!(names, vec!["short sword", "gauntlet"]);
}

#[test]
fn animals_without_hands_only_spawn_with_armour() {
    let mut g = human_game(10);
    g.enemy_gear_chance = 100;
    for _ in 0..40 {
        g.place_only_enemy(Species::Hound, (10, 4));
        assert!(g.actors[1].body.grips.is_empty());
    }
    let mut armed = 0;
    for _ in 0..40 {
        g.place_only_enemy(Species::Ape, (10, 4));
        armed += g.actors[1].body.grips.len();
    }
    assert!(armed > 0, "apes have hands, so some get weapons");
}

// ---- Ranged ----

#[test]
fn falloff_drops_chance_per_tile_beyond_the_first() {
    assert_eq!(ranged_chance(60, 2.5, 1), 60);
    assert_eq!(ranged_chance(60, 2.5, 3), 55);
    assert_eq!(ranged_chance(60, 12.5, 6), 5, "never below 5%");
    assert_eq!(items::default_throw_range(2).falloff, 5.0);
    assert_eq!(items::default_throw_range(5).falloff, 12.5);
}

#[test]
fn shots_check_range() {
    let mut g = human_game(11);
    let knife = gear(&mut g, &KNIFE);
    g.gear.push(knife);
    let near = sturdy(&mut g, Species::Hound, 8);
    let opt = g.shot_options().into_iter().find(|o| o.label == "throw knife").unwrap();
    assert!(g.shot_chance(&opt.attack, near).unwrap_err().starts_with("Out of range"));
    g.actors[1].pos = (g.player().pos.0 + 3, g.player().pos.1);
    assert!(g.shot_chance(&opt.attack, near).is_ok());
}

#[test]
fn thrown_things_take_the_damage_they_deal() {
    let mut g = human_game(12);
    let id = sturdy(&mut g, Species::Hound, 2);
    for _ in 0..20 {
        let knife = gear(&mut g, &KNIFE);
        g.gear.push(knife);
        let shot = Shot::Throw(Thing::Gear(GearSource::Inventory(0)));
        assert!(g.player_act(Action::Shoot { shot, target: id }), "{:?}", g.log.last());
    }
    assert!(g.gear.is_empty());
    // Every knife either broke or lies near the hound having lost what it dealt.
    let landed = g.floor_gear.len();
    let broke = g.log.iter().filter(|m| *m == "The knife breaks.").count();
    assert_eq!(landed + broke, 20);
    assert!(g.floor_gear.iter().any(|(_, k)| k.durability < KNIFE.durability), "some knives hit and got worn");
    // A thrown spare part works too.
    let hand = Part::new(g.ids().next(), &HUMAN_HAND, LimbPos::Upper);
    g.inventory.push(hand);
    let shot = Shot::Throw(Thing::Part(Source::Inventory(0)));
    assert!(g.player_act(Action::Shoot { shot, target: id }));
    assert!(g.inventory.is_empty());
}

#[test]
fn a_bow_fires_loaded_arrows() {
    let mut g = human_game(13);
    let hands = all(&g.player().body, &HUMAN_HAND);
    assert!(equip_floor(&mut g, &SHORTBOW, hands[0]));
    assert_eq!(g.player().body.grips[0].hands.len(), 2, "a size 3 bow takes two human hands");
    let id = sturdy(&mut g, Species::Hound, 4);
    assert!(!g.shot_options().iter().any(|o| matches!(o.shot, Shot::Fire(_))), "nothing loaded");
    assert!(equip_floor(&mut g, &ARROWS, hands[0]));
    let opt = g.shot_options().into_iter().find(|o| matches!(o.shot, Shot::Fire(_))).unwrap();
    let range = opt.attack.range.unwrap();
    assert_eq!(range.falloff, 2.0 + 1.0, "bow falloff plus 1% for size 1 arrows");
    for _ in 0..3 {
        assert!(g.player_act(Action::Shoot { shot: opt.shot, target: id }), "{:?}", g.log.last());
    }
    let loaded = g.player().body.grips[0].gear.loaded.as_ref().unwrap();
    assert_eq!(loaded.count, items::AMMO_STACK - 3);
    // Too close to shoot.
    g.actors[1].pos = (g.player().pos.0 + 1, g.player().pos.1);
    assert!(!g.player_act(Action::Shoot { shot: opt.shot, target: id }));
}

#[test]
fn pick_up_takes_gear_and_merges_ammo() {
    let mut g = human_game(14);
    on_floor(&mut g, &ARROWS);
    on_floor(&mut g, &ARROWS);
    on_floor(&mut g, &KNIFE);
    assert!(g.player_act(Action::PickUp));
    assert_eq!(g.gear.len(), 2);
    assert_eq!(g.carried(), 2);
    assert_eq!(g.gear[0].count, 2 * items::AMMO_STACK);
}

#[test]
fn a_mixed_pair_of_hands_holds_bigger_weapons() {
    let mut ids = body::IdGen::default();
    let mut b = ape(&mut ids);
    let hand = find(&b, &APE_HAND);
    assert_eq!(b.hands_for(hand, GREATSWORD.size).unwrap().len(), 1, "an ape hand (grip 3) holds a greatsword alone");
    let maul = Gear::new(ids.next(), &MAUL);
    assert!(b.hold(hand, maul).is_ok());
    assert_eq!(b.grips[0].hands.len(), 2);
}

#[test]
fn a_rock_is_a_basic_throwable() {
    let mut g = human_game(12);
    let id = sturdy(&mut g, Species::Hound, 3);
    let rock = gear(&mut g, &items::ROCK);
    g.gear.push(rock);
    let opt = g.shot_options().into_iter().find(|o| o.label == "throw rock").expect("a rock can be thrown");
    assert!(g.shot_chance(&opt.attack, id).is_ok());
    let hp = g.actor(id).unwrap().body.total_hp();
    let mut hit = false;
    for _ in 0..10 {
        if g.gear.is_empty() {
            let rock = gear(&mut g, &items::ROCK);
            g.gear.push(rock);
        }
        let shot = Shot::Throw(Thing::Gear(GearSource::Inventory(0)));
        assert!(g.player_act(Action::Shoot { shot, target: id }), "{:?}", g.log.last());
        hit |= g.actor(id).is_none_or(|a| a.body.total_hp() < hp);
    }
    assert!(hit, "ten rocks never hurt the hound");
    assert!(
        g.floor_gear.iter().any(|(_, x)| std::ptr::eq(x.def, &items::ROCK)),
        "a thrown rock lands and can be picked up again"
    );
}
