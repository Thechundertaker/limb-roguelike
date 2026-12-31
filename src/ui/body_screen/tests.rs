use super::*;

use crate::body::{human, IdGen, HUMAN_ARM, HUMAN_LEG};
use crate::game::ship::Keepsake;

#[test]
fn the_evolve_hint_says_what_acceptance_it_needs() {
    let mut p = Part::new(1, &HUMAN_ARM, crate::body::LimbPos::Upper);
    p.acceptance = 0.049;
    assert_eq!(evolve_wait(&p).as_deref(), Some("Evolve: needs 10% acceptance (now 4%)"));
    p.acceptance = 0.10;
    assert_eq!(evolve_wait(&p), None);
}

use crate::items::{ARROWS, GREATSWORD, HELMET, KNIFE, SHORTBOW, SHORT_SWORD};

/// A human holding a greatsword in its first hand (the second helps)
/// and wearing a helmet. Returns the body, the hands and the head.
fn armed_human() -> (Body, Vec<PartId>, PartId) {
    let mut ids = IdGen::default();
    let mut body = human(&mut ids);
    let hands = body.hands();
    assert_eq!(hands.len(), 2);
    body.hold(hands[0], Gear::new(ids.next(), &GREATSWORD)).unwrap();
    let head = body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    body.wear(head, Gear::new(ids.next(), &HELMET)).unwrap();
    (body, hands, head)
}

/// The text of laid-out lines, one string per row.
fn rows_text(lines: &[Line], width: f32, max_rows: usize) -> (Vec<String>, bool) {
    let (placed, cut) = layout_lines(lines, width, max_rows, |t| 10.0 * t.chars().count() as f32);
    let mut rows = vec![String::new(); placed.iter().map(|p| p.row + 1).max().unwrap_or(0)];
    for p in placed {
        rows[p.row].push_str(&p.text);
    }
    (rows, cut)
}

fn all_text(lines: &[Line]) -> String {
    lines.iter().map(|l| l.iter().flatten().map(|(t, _)| t.as_str()).collect::<String>()).collect::<Vec<_>>().join("\n")
}

#[test]
fn lines_wrap_between_chunks_and_cut() {
    let line: Line = vec![chunk("aaaa", TEXT_COLOR), chunk("   bbbb", TEXT_COLOR), chunk("   cccc", TEXT_COLOR)];
    // 10 px a character: "aaaa   bbbb" is 110 px, so "cccc" wraps
    // (indented, its leading spaces dropped).
    let (rows, cut) = rows_text(std::slice::from_ref(&line), 120.0, 5);
    assert_eq!(rows, ["aaaa   bbbb", "cccc"]);
    assert!(!cut);
    let (placed, _) = layout_lines(std::slice::from_ref(&line), 120.0, 5, |t| 10.0 * t.len() as f32);
    assert_eq!(placed.last().unwrap().x, INDENT);
    let (rows, cut) = rows_text(&[line.clone(), line], 120.0, 3);
    assert_eq!(rows.len(), 3);
    assert!(cut);
}

#[test]
fn stats_panel_shows_size_and_bonuses_with_base() {
    let mut ids = IdGen::default();
    let mut body = human(&mut ids);
    let arm = body.parts.iter().find(|p| p.def.name == HUMAN_ARM.name).unwrap().id;
    body.part_mut(arm).unwrap().acceptance = 1.0;
    let part = body.part(arm).unwrap();
    let text = all_text(&part_stats_lines(part, &body.part_stats(arm), Some(&body)));
    assert!(text.contains(&format!("Size {}", HUMAN_ARM.size)), "{text}");
    // Acceptance raises max HP; the base is shown in brackets.
    assert!(text.contains(&format!("Max HP {} ({})", part.max_hp(), HUMAN_ARM.max_hp)), "{text}");
    assert!(text.contains(&format!("HP {}/{}", part.hp, part.max_hp())), "{text}");
    assert!(text.contains("Slots: "), "{text}");
    // The panel's stat text matches `PartStat::text`.
    for stat in body.part_stats(arm) {
        assert!(stat.label == "Effect" || text.contains(&stat.text()), "{} not in {text}", stat.text());
    }

    // A loose, unaccepted part: plain numbers, no brackets.
    let loose = Part::new(ids.next(), &HUMAN_LEG, LimbPos::Lower);
    let text = all_text(&part_stats_lines(&loose, &loose.stats(), None));
    assert!(text.contains(&format!("Max HP {}", HUMAN_LEG.max_hp)), "{text}");
    assert!(!text.contains('('), "{text}");
}

#[test]
fn empty_slots_graft_at_once_and_swaps_ask_first() {
    let (holder, old, new): (PartId, PartId, PartId) = (1, 2, 3);
    let source = Source::Inventory(0);
    let empty = BodyRow::EmptySlot { holder, slot: 1, depth: 1 };
    assert_eq!(pick(&empty, source, new), Pick::Act(Action::Graft { holder, slot: 1, source }));
    let full = BodyRow::Part { id: old, depth: 1 };
    assert_eq!(pick(&full, source, new), Pick::Compare(PendingSwap { old, new }));
}

#[test]
fn swap_view_notes_a_refused_swap() {
    let mut ids = IdGen::default();
    let body = human(&mut ids);
    let hand = body.parts.iter().find(|p| p.category() == Category::Appendage).unwrap();
    let arm = body.parts.iter().find(|p| p.def.name == HUMAN_ARM.name).unwrap();
    // A leg can't go in a hand's slot; another arm can replace an arm.
    let leg = Part::new(ids.next(), &HUMAN_LEG, LimbPos::Lower);
    assert!(SwapView::new(&body, hand, &leg).refused.is_some());
    let arm2 = Part::new(ids.next(), &HUMAN_ARM, LimbPos::Upper);
    assert!(SwapView::new(&body, arm, &arm2).refused.is_none());
}

#[test]
fn scroll_offsets_stay_in_range() {
    assert_eq!(clamp_scroll(10, 14, 7), 7);
    assert_eq!(clamp_scroll(3, 5, 7), 0);
    assert_eq!(scroll_by(0, -1, 14, 7), 0);
    assert_eq!(scroll_by(0, 1, 14, 7), 1);
    assert_eq!(scroll_by(6, 5, 14, 7), 7);
    assert_eq!(scroll_by(20, -1, 14, 7), 6);
}

#[test]
fn clicks_map_to_lines_after_scrolling() {
    // 14 lines, 7 shown, scrolled down 5: row 0 is line 5.
    assert_eq!(line_at(1.0, 5, 14, 7), Some(5));
    assert_eq!(line_at(ROW_H * 6.5, 5, 14, 7), Some(11));
    // Below the last shown row, or above the list: nothing.
    assert_eq!(line_at(ROW_H * 7.0 + 1.0, 5, 14, 7), None);
    assert_eq!(line_at(-1.0, 5, 14, 7), None);
    // Past the end of a short list.
    assert_eq!(line_at(ROW_H * 3.5, 0, 3, 7), None);
    // Every line can be reached by some scroll offset and row.
    for line in 0..14 {
        let top = clamp_scroll(line, 14, 7);
        assert_eq!(line_at((line - top) as f32 * ROW_H + 1.0, top, 14, 7), Some(line));
    }
}

#[test]
fn scrollbar_thumb_spans_the_track() {
    assert_eq!(scrollbar_thumb(0, 5, 7, 100.0), (0.0, 100.0));
    let (off, len) = scrollbar_thumb(0, 14, 7, 140.0);
    assert_eq!((off, len), (0.0, 70.0));
    let (off, len) = scrollbar_thumb(7, 14, 7, 140.0);
    assert_eq!(off + len, 140.0);
    let (_, len) = scrollbar_thumb(0, 1000, 7, 140.0);
    assert_eq!(len, 12.0);
}

#[test]
fn letters_round_trip_and_skip_reserved() {
    assert_eq!(index_to_letter(0), Some('a'));
    assert_eq!(index_to_letter(3), Some('f'));
    assert_eq!(index_to_letter(5), Some('j'));
    assert_eq!(index_to_letter(10), Some('q'));
    assert_eq!(index_to_letter(15), Some('z'));
    assert_eq!(index_to_letter(16), None);
    for i in 0..16 {
        let c = index_to_letter(i).unwrap();
        assert_eq!(letter_to_index((c as u8 - b'a') as usize), Some(i));
    }
    for c in RESERVED {
        assert_eq!(letter_to_index((c as u8 - b'a') as usize), None);
    }
}

#[test]
fn body_rows_show_held_and_worn_gear() {
    let (body, hands, head) = armed_human();
    let main = on_part(&body, hands[0]);
    assert_eq!(main.len(), 1);
    assert_eq!(main[0].how, How::Holding);
    assert_eq!(row_gear_text(&main), (None, Some("holding greatsword".to_string())));
    let helper = on_part(&body, hands[1]);
    assert_eq!(helper[0].how, How::Helping);
    assert_eq!(helper[0].gear, main[0].gear);
    assert_eq!(row_gear_text(&helper), (None, Some("helping hold greatsword".to_string())));
    let worn = on_part(&body, head);
    assert_eq!(row_gear_text(&worn), (Some("[helmet]".to_string()), None));
    assert_eq!(worn[0].unequip_text(), "take off helmet");
    assert_eq!(main[0].unequip_text(), "let go of greatsword");

    // The panel for the head lists the helmet and its protection.
    let part = body.part(head).unwrap();
    let text = all_text(&part_stats_lines(part, &body.part_stats(head), Some(&body)));
    assert!(text.contains(&format!("wearing helmet (protection {})", body.protection(head))), "{text}");
}

#[test]
fn launcher_hand_lists_its_loaded_ammo_after_it() {
    let mut ids = IdGen::default();
    let mut body = human(&mut ids);
    let hands = body.hands();
    let mut bow = Gear::new(ids.next(), &SHORTBOW);
    let arrows = Gear::new(ids.next(), &ARROWS);
    let arrow_id = arrows.id;
    bow.loaded = Some(Box::new(arrows));
    body.hold(hands[0], bow).unwrap();
    let on = on_part(&body, hands[0]);
    assert_eq!(on.iter().map(|o| o.how).collect::<Vec<_>>(), [How::Holding, How::Loaded]);
    assert_eq!(on[1].gear, arrow_id);
    assert_eq!(on[1].unequip_text(), "unload 8 arrows");
    // Only the main hand lists the ammo.
    assert!(on_part(&body, hands[1]).iter().all(|o| o.how == How::Helping));
}

#[test]
fn hands_needed_follows_size_and_grip() {
    assert_eq!(hands_needed(KNIFE.size, HUMAN_HAND.grip), 1);
    assert_eq!(hands_needed(SHORT_SWORD.size, HUMAN_HAND.grip), 1);
    assert_eq!(hands_needed(GREATSWORD.size, HUMAN_HAND.grip), 2);
    assert_eq!(hands_needed(5, 2), 4);
    assert_eq!(hands_needed(3, 3), 1);
}

#[test]
fn equip_goes_on_the_selected_part_or_the_only_one() {
    assert_eq!(equip_on(Some(4), &[3, 4]), Some(4));
    assert_eq!(equip_on(Some(9), &[3, 4]), None);
    assert_eq!(equip_on(None, &[3, 4]), None);
    assert_eq!(equip_on(Some(9), &[3]), Some(3));
    assert_eq!(equip_on(Some(3), &[]), None);
}

/// "U take off helmet" for each key.
fn keys_text(keys: &[Key]) -> Vec<String> {
    keys.iter().map(|k| format!("{} {}", k.key, k.what)).collect()
}

#[test]
fn gear_keys_name_what_u_and_d_do() {
    let (body, hands, _) = armed_human();
    let on = on_part(&body, hands[0]);
    assert_eq!(keys_text(&gear_keys(Some("knife"), &on, 0)), ["D drop knife", "U let go of greatsword"]);
    assert_eq!(keys_text(&gear_keys(None, &on, 0)), ["U let go of greatsword", "D drop it"]);
    let two = vec![on[0].clone(), OnPart { gear: 99, label: "gauntlet".into(), how: How::Worn }];
    assert_eq!(keys_text(&gear_keys(None, &two, 1)), ["U take off gauntlet", "D drop it", "1-2 choose its gear"]);
    // A pick past the end falls back to the last.
    assert_eq!(keys_text(&gear_keys(None, &two, 5))[0], "U take off gauntlet");
    assert!(gear_keys(None, &[], 0).is_empty());
}

#[test]
fn only_the_keys_that_work_on_the_row_are_listed() {
    let mut g = crate::test_util::bare_arena(1, (3, 4));
    let row = |g: &Game, name: &str| {
        let id = g.player().body.parts.iter().find(|p| p.name() == name).unwrap().id;
        BodyRow::Part { id, depth: 0 }
    };
    let keys = |g: &Game, row: &BodyRow| keys_text(&selection_keys(g, row, &loose_things(g), None, 0));
    // A whole foot: only taking it off. The last head can't be.
    assert_eq!(keys(&g, &row(&g, "human foot")), ["Shift+U detach", "Del cut off"]);
    for off in ["Shift+U detach", "Del cut off"] {
        assert!(!keys(&g, &row(&g, "human head")).contains(&off.to_string()));
    }
    assert!(keys(&g, &row(&g, "human arm")).contains(&"T make it lower".to_string()));
    // A hurt one can be healed, and shows what is missing to pay for it.
    let i = g.player().body.parts.iter().position(|p| p.name() == "human foot").unwrap();
    g.actors[0].body.parts[i].hp = 1;
    g.mulch = 0;
    let foot = row(&g, "human foot");
    let list = selection_keys(&g, &foot, &[], None, 0);
    assert_eq!(keys_text(&list), ["H heal", "Shift+U detach", "Del cut off"]);
    let text = |mulch| list[0].chunk(mulch).iter().map(|(t, _)| t.as_str()).collect::<String>();
    let price = list[0].cost.unwrap();
    assert_eq!(text(0).trim_end(), format!("H heal, {price} mulch (you have 0)"));
    assert_eq!(text(price).trim_end(), format!("H heal, {price} mulch"));
    // A spare foot can go there, but not where the arm is.
    let id = g.ids().next();
    let pos = g.player().pos;
    g.floor.push((pos, Part::new(id, &crate::body::HUMAN_FOOT, LimbPos::Lower)));
    assert!(keys(&g, &foot).contains(&"letter swap for a spare part".to_string()));
    assert!(!keys(&g, &row(&g, "human arm")).contains(&"letter swap for a spare part".to_string()));
}

#[test]
fn gear_panel_shows_its_stats() {
    let mut ids = IdGen::default();
    let mut sword = Gear::new(ids.next(), &GREATSWORD);
    sword.durability = 5;
    let text = all_text(&gear_stats_lines(&sword, &["human hand"]));
    for want in [
        "greatsword",
        "weapon",
        "size 3",
        "durability 5/14",
        "Needs 2 human hands",
        "cleave 9-13 sharp",
        "accuracy -1",
        "Thrown: 9-13 sharp, range 1-6, -7.5% a tile",
        "Goes on: human hand",
    ] {
        assert!(text.contains(want), "{want} not in {text}");
    }
    let bow = Gear::new(ids.next(), &SHORTBOW);
    let text = all_text(&gear_stats_lines(&bow, &[]));
    for want in [
        "launcher",
        "shoot arrows, range 2-10, -2% a tile (+1% per ammo size), accuracy +1",
        "Loaded: nothing",
        "nothing you have now",
    ] {
        assert!(text.contains(want), "{want} not in {text}");
    }
    let text = all_text(&gear_stats_lines(&Gear::new(ids.next(), &HELMET), &[]));
    assert!(text.contains("fits a head, protection 2"), "{text}");
    assert!(!text.contains("Needs"), "{text}");
    let text = all_text(&gear_stats_lines(&Gear::new(ids.next(), &ARROWS), &[]));
    assert!(text.contains("8 arrows") && text.contains("Ammo: arrows, 3-5 sharp"), "{text}");
}

/// It is listed with what is carried, takes no slot and can't be dropped.
#[test]
fn a_keepsake_is_in_the_pack_and_stays_there() {
    let mut g = crate::test_util::human_game(1);
    let (used, listed) = (g.carried(), loose_things(&g).iter().filter(|l| l.carried()).count());
    assert!(loose_things(&g).iter().all(|l| !matches!(l.key(), LooseKey::Keepsake(_))));
    (g.alien_fights.last.summons, g.alien_fights.last.compass) = (true, true);
    let loose = loose_things(&g);
    for kept in [Keepsake::Summons, Keepsake::Compass] {
        let it = loose.iter().find(|l| l.key() == LooseKey::Keepsake(kept)).expect("listed");
        assert!(it.carried() && it.drop_thing().is_none() && it.consumable().is_none());
    }
    assert_eq!(loose.iter().filter(|l| l.carried()).count(), listed + 2);
    assert_eq!(g.carried(), used);
}

#[test]
fn carried_heading_counts_slots() {
    assert_eq!(carried_heading(3, 8), "Carried 3/8");
    assert_eq!(gear_summary(&Gear::new(1, &HELMET)), "prot 2 head");
    assert_eq!(falloff_text(2.0), "2%");
    assert_eq!(falloff_text(12.5), "12.5%");
    assert_eq!(group_names(&["human hand", "claw", "human hand"]), ["human hand x2", "claw"]);
}
