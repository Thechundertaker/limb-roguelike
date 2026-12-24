//! Consumables in the UI (handoff/consumables-build-handoff.md, section
//! 8): list building, labels and colours, and the Use steps on the body
//! screen (potion at once; organ: pick a part, Esc cancels). Only logic
//! that needs no window is tested here.

use crate::body::BodyRow;
use crate::consumables::{Consumable, OrganKind, PotionKind};
use crate::game::{Action, ConsumableSource, Game, Species, Thing};
use crate::ui::body_screen::{index_to_letter, letter_to_index, loose_things, BodyScreen, RESERVED};
use crate::ui::consumable_ui::*;
use crate::ui::ScreenResult;

fn game() -> Game {
    Game::new(11)
}

fn potion() -> Consumable {
    Consumable::potion(PotionKind::Mending, 1)
}

fn organ() -> Consumable {
    Consumable::organ(OrganKind::Heart, Species::Rat, 1)
}

/// `g` with `c` lying under the player.
fn underfoot(g: &mut Game, c: Consumable) {
    let pos = g.player().pos;
    g.floor_consumables.push((pos, c));
}

#[test]
fn potions_are_drunk_at_once_and_organs_ask_for_a_part() {
    let src = ConsumableSource::Inventory(0);
    assert_eq!(use_step(src, &potion()), UseStep::Act(Action::Use { source: src, part: None }));
    assert_eq!(use_step(src, &organ()), UseStep::PickPart);
}

#[test]
fn an_organ_goes_on_a_part_not_an_empty_slot() {
    let src = ConsumableSource::Floor(0);
    assert_eq!(organ_use_on(&BodyRow::Part { id: 7, depth: 1 }, src), Some(Action::Use { source: src, part: Some(7) }));
    assert_eq!(organ_use_on(&BodyRow::EmptySlot { holder: 7, slot: 0, depth: 2 }, src), None);
}

#[test]
fn loose_lists_hold_pack_then_floor_consumables() {
    let mut g = game();
    g.consumables.push(potion());
    underfoot(&mut g, organ());
    let loose = loose_things(&g);
    let cs: Vec<_> =
        loose.iter().filter_map(|l| l.consumable().map(|(s, _)| (s, l.carried(), l.drop_thing()))).collect();
    assert_eq!(
        cs,
        vec![
            (ConsumableSource::Inventory(0), true, Some(Thing::Consumable(ConsumableSource::Inventory(0)))),
            (ConsumableSource::Floor(0), false, None),
        ]
    );
    // Carried things come before the floor's.
    let first_floor = loose.iter().position(|l| !l.carried()).unwrap_or(loose.len());
    assert!(loose[..first_floor].iter().all(|l| l.carried()));
    // Names come from the lore.
    let names: Vec<String> = loose.iter().filter(|l| l.consumable().is_some()).map(|l| l.name(&g.lore)).collect();
    assert_eq!(names, vec![g.lore.name(&potion()), "rat heart".to_string()]);
}

#[test]
fn carried_consumables_count_toward_the_carried_heading() {
    let mut g = game();
    let before = g.carried();
    g.consumables.push(potion());
    assert_eq!(g.carried(), before + 1);
    assert_eq!(pack_names(&g), vec![g.lore.name(&potion())]);
}

#[test]
fn use_key_prefers_underfoot_then_the_pack_then_says_nothing() {
    let mut g = game();
    assert_eq!(first_usable(&g), None);
    assert_eq!(NOTHING_TO_USE, "You have nothing to use.");
    g.consumables.push(potion());
    assert_eq!(first_usable(&g), Some(ConsumableSource::Inventory(0)));
    underfoot(&mut g, organ());
    assert_eq!(first_usable(&g), Some(ConsumableSource::Floor(0)));
}

#[test]
fn hover_names_each_stack_with_one_description_line() {
    let mut g = game();
    underfoot(&mut g, potion());
    let pos = g.player().pos;
    let e = hover_entries(&g, &g.consumables_at(pos));
    assert_eq!(e.len(), 1);
    assert!(e[0].0.ends_with(" potion") && e[0].0 != "mending potion", "{}", e[0].0);
    assert_eq!(e[0].1, "Effect unknown.");
    g.lore.learn_potion(PotionKind::Mending);
    let e = hover_entries(&g, &g.consumables_at(pos));
    assert_eq!(e[0].0, "mending potion");
    assert_eq!(e[0].1, PotionKind::Mending.describe(1));
    // Nothing anywhere else.
    assert!(hover_entries(&g, &g.consumables_at((pos.0 + 50, pos.1))).is_empty());
}

#[test]
fn body_screen_use_drinks_a_potion() {
    let mut g = game();
    g.consumables.push(potion());
    let mut s = BodyScreen::for_use(&g, ConsumableSource::Inventory(0));
    assert_eq!(s.focused_consumable(&g).map(|(src, _)| src), Some(ConsumableSource::Inventory(0)));
    assert_eq!(s.press_use(&g), ScreenResult::Act(Action::Use { source: ConsumableSource::Inventory(0), part: None }));
    assert!(!s.picking());
}

#[test]
fn body_screen_organ_picks_a_part_and_esc_cancels() {
    let mut g = game();
    underfoot(&mut g, organ());
    let src = ConsumableSource::Floor(0);
    let mut s = BodyScreen::for_use(&g, src);
    assert_eq!(s.press_use(&g), ScreenResult::Stay);
    assert!(s.picking());
    // Esc cancels the pick but keeps the organ focused; again lets go.
    assert!(s.press_escape());
    assert!(!s.picking());
    assert!(s.focused_consumable(&g).is_some());
    assert!(s.press_escape());
    assert!(s.focused_consumable(&g).is_none());
    assert!(!s.press_escape(), "a third Esc closes the screen");
    // Pick again, then choose a part.
    let mut s = BodyScreen::for_use(&g, src);
    s.press_use(&g);
    let id = g.player().body.parts[0].id;
    assert_eq!(
        s.pick_row(&g, &BodyRow::Part { id, depth: 0 }),
        ScreenResult::Act(Action::Use { source: src, part: Some(id) })
    );
    assert!(!s.picking());
}

#[test]
fn body_screen_e_with_nothing_focused_focuses_the_first_consumable() {
    let mut g = game();
    let mut s = BodyScreen::new();
    assert_eq!(s.press_use(&g), ScreenResult::Stay);
    assert!(s.focused_consumable(&g).is_none());
    g.consumables.push(organ());
    assert_eq!(s.press_use(&g), ScreenResult::Stay);
    assert_eq!(s.focused_consumable(&g).map(|(src, _)| src), Some(ConsumableSource::Inventory(0)));
    assert!(!s.picking(), "the first E only shows it");
}

#[test]
fn e_is_reserved_for_use_on_the_body_screen() {
    assert!(RESERVED.contains(&'e'));
    assert_eq!(letter_to_index((b'e' - b'a') as usize), None);
    assert!((0..26).filter_map(index_to_letter).all(|c| c != 'e'));
}

#[test]
fn potions_wear_their_look_and_organs_a_threat_colour() {
    let g = game();
    let (r, gr, b) = g.lore.look(PotionKind::Mending).rgb();
    let c = consumable_color(&g, &potion());
    assert!(
        (c.r - r as f32 / 255.0).abs() < 1e-3
            && (c.g - gr as f32 / 255.0).abs() < 1e-3
            && (c.b - b as f32 / 255.0).abs() < 1e-3
    );
    let t = organ_threat(&g, Species::Rat);
    assert!((0.0..=1.0).contains(&t));
    let o = consumable_color(&g, &organ());
    let expect = crate::ui::world::threat_color(t);
    assert!((o.r - expect.r).abs() < 1e-5 && (o.g - expect.g).abs() < 1e-5);
    // A tougher creature looks more dangerous.
    assert!(organ_threat(&g, Species::Wolf) >= t);
}

#[test]
fn good_statuses_have_their_own_colour() {
    let warn = macroquad::prelude::Color::new(0.9, 0.8, 0.3, 1.0);
    assert_eq!(status_color(true, warn), warn);
    assert_eq!(status_color(false, warn), crate::ui::BOON_COLOR);
    assert_ne!(crate::ui::BOON_COLOR, crate::ui::GOOD_COLOR);
}

#[test]
fn labels_and_hints() {
    assert_eq!(kind_word(&potion()), "potion");
    assert_eq!(kind_word(&organ()), "organ");
    assert!(use_hint(&potion(), false).starts_with("E: drink"));
    assert!(use_hint(&organ(), false).starts_with("E: pick a part"));
    assert!(use_hint(&organ(), true).contains("Esc cancels"));
}
