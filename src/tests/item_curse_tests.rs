//! Item generation, scope C: identification on first equip, curses, the
//! Cut off action and the Blessed potion (Chig 9, 25).

use crate::body::{Category, LimbPos, PartId, HUMAN_ARM, HUMAN_HAND, HUMAN_HEAD};
use crate::consumables::{Consumable, PotionKind};
use crate::game::{weapons_to_shed, Action, ConsumableSource, Cut, Game, GearSource, Shot, Species, Thing, PLAYER_ID};
use crate::item_roll::{Affix, AffixRoll, Downside, Make, Material, Roll};
use crate::items::{Gear, GearDef, CLUB, HELMET, KNIFE, SHORT_SWORD};
use crate::test_util::{all_of, find, human_game, logged, sturdy};

/// A creature-made item with two affixes, known or not, cursed or not.
fn enchanted(g: &mut Game, def: &'static GearDef, cursed: bool) -> Gear {
    let roll = Roll {
        material: Some(Material::Bone),
        make: Make::Creature,
        floor: 1,
        affixes: vec![
            AffixRoll { affix: Affix::Keen, downside: Some(Downside::Clumsy) },
            AffixRoll { affix: Affix::Serrated, downside: Some(Downside::Loud) },
        ],
        source: Some(Species::Rat),
        cursed,
        ..Roll::default()
    };
    Gear::rolled(g.ids().next(), def, roll)
}

fn game() -> Game {
    let mut g = human_game(1);
    g.floor_gear.clear();
    // The starting helmet is out of the way.
    let head = find(&g.player().body, &HUMAN_HEAD);
    g.actors[0].body.part_mut(head).unwrap().armour = None;
    g
}

fn hand(g: &Game) -> PartId {
    find(&g.player().body, &HUMAN_HAND)
}

/// Put `item` on the player's tile and equip it on `on`.
fn equip(g: &mut Game, item: Gear, on: PartId) -> bool {
    let pos = g.player().pos;
    g.floor_gear.push((pos, item));
    let i = g.gear_at(pos).len() - 1;
    g.player_act(Action::Equip { source: GearSource::Floor(i), on })
}

fn held_id(g: &Game) -> crate::items::GearId {
    g.player().body.grips[0].gear.id
}

/// A player holding a cursed (now known) bone knife in one hand.
fn cursed_knife() -> (Game, crate::items::GearId) {
    let mut g = game();
    let k = enchanted(&mut g, &KNIFE, true);
    let h = hand(&g);
    assert!(equip(&mut g, k, h));
    let id = held_id(&g);
    (g, id)
}

// ---- Identification ----

#[test]
fn affixes_stay_hidden_until_the_player_first_equips_the_item() {
    let mut g = game();
    let k = enchanted(&mut g, &KNIFE, false);
    assert!(!k.roll.known);
    assert!(k.roll_lines().iter().any(|l| l == "unknown enchantment"));
    assert!(k.name().starts_with("unusual"), "{}", k.name());
    let pos = g.player().pos;
    g.floor_gear.push((pos, k));
    assert!(g.player_act(Action::Wait));
    assert!(!g.gear_at(pos)[0].roll.known, "lying on the floor teaches nothing");
    let h = hand(&g);
    assert!(g.player_act(Action::Equip { source: GearSource::Floor(0), on: h }));
    let held = &g.player().body.grips[0].gear;
    assert!(held.roll.known);
    assert!(held.name().contains("Keen"), "{}", held.name());
    assert!(logged(&g, "Keen (Clumsy), Serrated (Loud)"), "{:?}", g.log);
    assert!(!logged(&g, "cursed"));
    // Taking it off keeps it known.
    let id = held.id;
    assert!(g.player_act(Action::Unequip { gear: id }));
    assert!(g.gear[0].roll.known);
}

#[test]
fn a_cursed_item_says_so_when_it_goes_on() {
    let (g, _) = cursed_knife();
    assert!(logged(&g, "It is cursed!"), "{:?}", g.log);
    assert!(g.player().body.grips[0].gear.roll_lines().iter().any(|l| l.starts_with("Cursed")));
}

#[test]
fn worn_armour_is_identified_too_and_enemy_gear_stays_unknown() {
    let mut g = game();
    let helm = enchanted(&mut g, &HELMET, false);
    let head = find(&g.player().body, &HUMAN_HEAD);
    assert!(equip(&mut g, helm, head));
    assert!(g.player().body.part(head).unwrap().armour.as_ref().unwrap().roll.known);
    // A creature's item is not learned by it holding the item.
    let rat = sturdy(&mut g, Species::Ape, (8, 8));
    let k = enchanted(&mut g, &CLUB, false);
    let ape_hand = g.actors[rat].body.hands()[0];
    assert!(g.actors[rat].body.hold(ape_hand, k).is_ok());
    assert!(g.player_act(Action::Wait));
    assert!(g.actors.get(rat).is_none_or(|a| a.body.grips.iter().all(|gr| !gr.gear.roll.known)));
}

#[test]
fn the_starting_helmet_is_known_from_the_start() {
    let g = Game::new(5);
    for p in &g.player().body.parts {
        if let Some(a) = &p.armour {
            assert!(a.roll.known);
        }
    }
}

// ---- Curses ----

#[test]
fn a_cursed_item_cant_be_unequipped_dropped_or_thrown() {
    let (mut g, id) = cursed_knife();
    assert!(!g.player_act(Action::Unequip { gear: id }));
    assert!(logged(&g, "cursed: it won't come off"), "{:?}", g.log);
    assert!(!g.player_act(Action::Drop { thing: Thing::Equipped(id) }));
    let rat = sturdy(&mut g, Species::Rat, (5, 4));
    let target = g.actors[rat].id;
    assert!(!g.player_act(Action::Shoot { shot: Shot::Throw(Thing::Equipped(id)), target }));
    assert_eq!(held_id(&g), id, "still held");
}

#[test]
fn a_cursed_item_cant_be_swapped_out_for_another() {
    let (mut g, id) = cursed_knife();
    let h = g.player().body.grips[0].hands[0];
    let sword = Gear::new(g.ids().next(), &SHORT_SWORD);
    assert!(!equip(&mut g, sword, h));
    assert!(logged(&g, "won't let go"), "{:?}", g.log);
    assert!(g.player().body.grip_with(id).is_some());
    // The other hand is free to hold something.
    let other = all_of(&g.player().body, &HUMAN_HAND).into_iter().find(|x| *x != h).unwrap();
    let sword = Gear::new(g.ids().next(), &SHORT_SWORD);
    assert!(equip(&mut g, sword, other));
}

#[test]
fn cursed_armour_cant_be_covered_or_its_limb_moved_to_shed_it() {
    let mut g = game();
    let helm = enchanted(&mut g, &HELMET, true);
    let head = find(&g.player().body, &HUMAN_HEAD);
    assert!(equip(&mut g, helm, head));
    let other = Gear::new(g.ids().next(), &HELMET);
    assert!(!equip(&mut g, other, head));
    assert!(logged(&g, "nothing else will go on over it"), "{:?}", g.log);
    // A cursed knife: moving its arm to a lower slot would drop it.
    let (mut g, id) = cursed_knife();
    let h = g.player().body.grips[0].hands[0];
    let arm = g.player().body.holder_of(h).unwrap().0;
    assert!(!g.player_act(Action::SetLimbPos { part: arm, pos: LimbPos::Lower }));
    assert!(g.player().body.grip_with(id).is_some());
}

#[test]
fn a_cursed_item_drops_still_cursed_when_its_part_is_severed_or_destroyed() {
    // Destroyed hand: the knife drops to the floor.
    let (mut g, id) = cursed_knife();
    let h = g.player().body.grips[0].hands[0];
    g.test_cut(PLAYER_ID, h, "rat", Cut::Destroy);
    let pos = g.player().pos;
    let dropped = g.gear_at(pos).into_iter().find(|x| x.id == id).expect("on the floor");
    assert!(dropped.roll.cursed, "still cursed");
    // Destroyed leg with cursed greaves: the armour drops rather than vanish.
    let mut g = game();
    let greaves = crate::items::ALL_GEAR.iter().copied().find(|d| d.name == "greaves").expect("greaves base");
    let gr = enchanted(&mut g, greaves, true);
    let gid = gr.id;
    let leg =
        g.player().body.parts.iter().find(|p| p.category() == Category::Limb && p.pos == LimbPos::Lower).unwrap().id;
    assert!(equip(&mut g, gr, leg));
    g.test_cut(PLAYER_ID, leg, "rat", Cut::Destroy);
    assert!(g.gear_at(g.player().pos).iter().any(|x| x.id == gid && x.roll.cursed), "{:?}", g.log);
    // Severed arm: the arm drops loose and the knife falls to the floor.
    let (mut g, id) = cursed_knife();
    let h = g.player().body.grips[0].hands[0];
    let arm = g.player().body.holder_of(h).unwrap().0;
    g.test_cut(PLAYER_ID, arm, "rat", Cut::Sever);
    assert!(g.player().body.grip_with(id).is_none());
    assert!(g.gear_at(g.player().pos).iter().any(|x| x.id == id && x.roll.cursed));
}

#[test]
fn creatures_never_shed_a_cursed_weapon() {
    let mut g = game();
    let i = sturdy(&mut g, Species::Ape, (8, 8));
    let mut cursed = enchanted(&mut g, &KNIFE, true);
    cursed.roll.affixes.clear();
    let h = g.actors[i].body.hands()[0];
    assert!(g.actors[i].body.hold(h, cursed).is_ok());
    let body = &g.actors[i].body;
    assert!(weapons_to_shed(body, &[], true).is_empty());
    assert!(!crate::game::would_throw(body, &[], &body.grips[0].gear));
}

// ---- Cut off ----

#[test]
fn cut_off_destroys_the_part_and_frees_its_cursed_item() {
    let (mut g, id) = cursed_knife();
    let h = g.player().body.grips[0].hands[0];
    let parts = g.player().body.parts.len();
    let turns = g.player_turns;
    assert!(g.player_act(Action::CutOff { part: h }));
    assert!(g.player().body.part(h).is_none());
    assert_eq!(g.player().body.parts.len(), parts - 1);
    assert_eq!(g.player_turns, turns + 1, "one turn");
    assert!(g.gear_at(g.player().pos).iter().any(|x| x.id == id && x.roll.cursed));
    assert!(logged(&g, "You cut off your human hand"), "{:?}", g.log);
    // No loose hand: it was destroyed.
    assert!(g.items_at(g.player().pos).iter().all(|p| p.id != h));
}

#[test]
fn cut_off_an_arm_drops_its_hand_loose_and_its_armour_to_the_floor() {
    let mut g = game();
    let arm = find(&g.player().body, &HUMAN_ARM);
    let hand_on_arm = g.player().body.part(arm).unwrap().slots.iter().flatten().copied().next().unwrap();
    assert!(g.player_act(Action::CutOff { part: arm }));
    assert!(g.player().body.part(arm).is_none());
    assert!(g.player().body.part(hand_on_arm).is_none());
    assert!(
        g.items_at(g.player().pos).iter().any(|p| p.id == hand_on_arm) || g.mulch_at(g.player().pos) > 0,
        "the hand fell off by the usual rules"
    );
    // Armour on a cut part falls to the floor.
    let mut g = game();
    let leg_part =
        g.player().body.parts.iter().find(|p| p.category() == Category::Limb && p.pos == LimbPos::Lower).unwrap().id;
    let greaves = crate::items::ALL_GEAR
        .iter()
        .copied()
        .find(|d| d.armour.is_some_and(|a| a.fits == Category::Limb && a.min_size == 0));
    if let Some(def) = greaves {
        let gr = Gear::new(g.ids().next(), def);
        let gid = gr.id;
        assert!(equip(&mut g, gr, leg_part));
        assert!(g.player_act(Action::CutOff { part: leg_part }));
        assert!(g.gear_at(g.player().pos).iter().any(|x| x.id == gid));
    }
}

#[test]
fn cut_off_refuses_the_last_head() {
    let mut g = game();
    let head = find(&g.player().body, &HUMAN_HEAD);
    assert!(g.can_cut_off(head).is_err());
    assert!(!g.player_act(Action::CutOff { part: head }));
    assert!(g.player().body.part(head).is_some());
    assert!(logged(&g, "last head"), "{:?}", g.log);
}

// ---- Blessed potion ----

#[test]
fn drinking_a_blessed_potion_lifts_the_curse() {
    let (mut g, id) = cursed_knife();
    g.consumables.push(Consumable::potion(PotionKind::Blessed, 1));
    assert!(g.player_act(Action::Use { source: ConsumableSource::Inventory(0), part: None }));
    let held = g.player().body.grip_with(id).expect("it stays on");
    assert!(!held.gear.roll.cursed);
    assert!(logged(&g, "curse lifts"), "{:?}", g.log);
    assert!(g.player_act(Action::Unequip { gear: id }), "now it comes off");
}

#[test]
fn clarity_does_not_lift_a_curse() {
    let (mut g, id) = cursed_knife();
    g.consumables.push(Consumable::potion(PotionKind::Clarity, 1));
    assert!(g.player_act(Action::Use { source: ConsumableSource::Inventory(0), part: None }));
    assert!(g.player().body.grip_with(id).unwrap().gear.roll.cursed);
}

#[test]
fn a_thrown_blessed_potion_lifts_the_target_s_curses() {
    let mut g = game();
    let i = sturdy(&mut g, Species::Ape, (4, 4));
    let k = enchanted(&mut g, &CLUB, true);
    let h = g.actors[i].body.hands()[0];
    assert!(g.actors[i].body.hold(h, k).is_ok());
    let target = g.actors[i].id;
    let mut c = Consumable::potion(PotionKind::Blessed, 1);
    c.count = 30;
    g.consumables.push(c);
    let shot = Shot::Throw(Thing::Consumable(ConsumableSource::Inventory(0)));
    for _ in 0..30 {
        let i = g.actors.iter().position(|a| a.id == target).unwrap();
        if !g.actors[i].body.grips[0].gear.roll.cursed {
            break;
        }
        g.player_act(Action::Shoot { shot, target });
    }
    let i = g.actors.iter().position(|a| a.id == target).unwrap();
    assert!(!g.actors[i].body.grips[0].gear.roll.cursed);
}
