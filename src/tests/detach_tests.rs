//! Taking one of your own parts off whole (`game::detach`).

use crate::body::{Category, ExtraEffect, Part, PartDef, PartId, CAT_WHISKERS, HUMAN_ARM, HUMAN_HAND, HUMAN_HEAD};
use crate::creatures::alien_parts::SPORE_VENTS;
use crate::game::{Action, Game, GearSource, Source, SWAP_COST, TURN};
use crate::items::{Gear, GAUNTLET, KNIFE};
use crate::test_util::{bare_arena, extra_with, find, graft, logged};

/// A human alone in the arena with nothing carried, who remembers their slots.
fn human() -> Game {
    let mut g = bare_arena(1, (3, 4));
    g.actors.truncate(1);
    g.inventory.clear();
    g.gear.clear();
    g.actors[0].body.remember_slots();
    g
}

fn detach(g: &mut Game, part: PartId) -> bool {
    g.player_act(Action::Detach { part })
}

/// Everything loose: carried, then on the player's tile.
fn loose(g: &Game) -> Vec<PartId> {
    g.inventory.iter().chain(g.items_at(g.player().pos)).map(|p| p.id).collect()
}

fn equip(g: &mut Game, def: &'static crate::items::GearDef, cursed: bool, on: PartId) -> u32 {
    let mut item = Gear::new(g.ids().next(), def);
    item.roll.cursed = cursed;
    let id = item.id;
    g.gear.push(item);
    assert!(g.player_act(Action::Equip { source: GearSource::Inventory(0), on }), "{:?}", g.log);
    id
}

/// Checks that detaching `part` is refused, saying `why`, and changes nothing.
fn refused(g: &mut Game, part: PartId, why: &str) {
    let (turns, parts) = (g.player_turns, g.player().body.parts.len());
    assert!(g.can_detach(part).is_err());
    assert!(!detach(g, part));
    assert!(logged(g, why), "{:?}", g.log);
    assert_eq!((g.player_turns, g.player().body.parts.len()), (turns, parts));
    assert!(loose(g).is_empty());
}

#[test]
fn a_hand_comes_off_whole_and_its_slot_stays() {
    let mut g = human();
    let hand = find(&g.player().body, &HUMAN_HAND);
    let (arm, slot) = g.player().body.holder_of(hand).unwrap();
    g.actors[0].body.part_mut(hand).unwrap().hp -= 1;
    g.actors[0].body.add_acceptance(hand, 0.4);
    let (hp, turns) = (g.player().body.part(hand).unwrap().hp, g.player_turns);
    assert!(detach(&mut g, hand));
    assert_eq!(g.player_turns - turns, (SWAP_COST / TURN) as u64);
    assert_eq!(g.inventory.iter().map(|p| p.id).collect::<Vec<_>>(), [hand]);
    assert_eq!((g.inventory[0].hp, g.inventory[0].acceptance), (hp, 0.0));
    assert!(logged(&g, "You detach your human hand. (5 turns)"), "{:?}", g.log);
    // It goes back where it was.
    assert!(g.player_act(Action::Graft { holder: arm, slot, source: Source::Inventory(0) }));
    assert!(g.player().body.part(hand).is_some());
}

#[test]
fn what_hangs_from_it_comes_along_whole() {
    let mut g = human();
    let hand = find(&g.player().body, &HUMAN_HAND);
    let arm = g.player().body.holder_of(hand).unwrap().0;
    assert!(detach(&mut g, arm));
    assert_eq!(loose(&g), [arm, hand]);
    assert_eq!(g.mulch, 0, "nothing rots");
    assert!(logged(&g, "You detach your human arm, and with it your human hand."), "{:?}", g.log);
}

#[test]
fn without_room_it_lands_on_the_floor() {
    let mut g = human();
    while g.carried() < g.capacity() {
        let spare = Part::grown(g.ids().next(), &HUMAN_ARM);
        g.inventory.push(spare);
    }
    let foot = find(&g.player().body, &crate::body::HUMAN_FOOT);
    assert!(detach(&mut g, foot));
    assert!(g.items_at(g.player().pos).iter().any(|p| p.id == foot));
}

#[test]
fn armour_stays_on_it_and_what_it_held_is_kept() {
    let mut g = human();
    let hand = find(&g.player().body, &HUMAN_HAND);
    let glove = equip(&mut g, &GAUNTLET, false, hand);
    let knife = equip(&mut g, &KNIFE, false, hand);
    assert!(detach(&mut g, hand));
    let off = g.inventory.iter().find(|p| p.id == hand).expect("carried");
    assert_eq!(off.armour.as_ref().map(|a| a.id), Some(glove));
    assert!(g.gear.iter().any(|x| x.id == knife));
}

#[test]
fn cursed_gear_keeps_its_part_on() {
    for def in [&KNIFE, &GAUNTLET] {
        let mut g = human();
        let hand = find(&g.player().body, &HUMAN_HAND);
        let arm = g.player().body.holder_of(hand).unwrap().0;
        equip(&mut g, def, true, hand);
        for part in [hand, arm] {
            refused(&mut g, part, "is cursed: it won't come off. Cut the part off instead.");
        }
    }
}

#[test]
fn the_last_head_stays_but_a_second_one_can_go() {
    let mut g = human();
    let head = find(&g.player().body, &HUMAN_HEAD);
    refused(&mut g, head, "that would leave you without a head");
    let second = graft(&mut g, 0, &HUMAN_HEAD, None);
    assert!(detach(&mut g, second));
    assert!(g.player().body.is_alive() && loose(&g).contains(&second));
}

#[test]
fn an_alien_part_and_what_it_hangs_from_stay() {
    let mut g = human();
    let vents = graft(&mut g, 0, &SPORE_VENTS, None);
    let holder = g.player().body.holder_of(vents).expect("on a part").0;
    refused(&mut g, vents, "won't let go");
    refused(&mut g, holder, "would come off with it");
}

/// A cut would make these fall, or grow a head back.
#[test]
fn it_is_no_cut() {
    let mut g = human();
    let halo = graft(&mut g, 0, extra_with(ExtraEffect::Halo), None);
    assert!(detach(&mut g, halo));
    assert!(!g.player().body.fallen);
    let stumps = extra_with(ExtraEffect::RegrowHeads { delay: 1, count: 2, cap: 9 });
    graft(&mut g, 0, stumps, None);
    let second = graft(&mut g, 0, &HUMAN_HEAD, None);
    assert!(detach(&mut g, second));
    let heads = g.player().body.parts.iter().filter(|p| p.category() == Category::Head).count();
    assert_eq!(heads, 1, "{:?}", g.log);
}

#[test]
fn a_part_that_quickens_swaps_quickens_this_too() {
    let mut g = human();
    let whiskers: &'static PartDef = &CAT_WHISKERS;
    let plain = graft(&mut g, 0, whiskers, None);
    graft(&mut g, 0, extra_with(ExtraEffect::QuickSwaps), None);
    let turns = g.player_turns;
    assert!(detach(&mut g, plain));
    assert_eq!(g.player_turns, turns + 1);
}
