//! Tests for the enemy close-up (`ui::inspect`): which creature a V press
//! or middle-click opens, that hidden creatures are refused, that the
//! screen closes when its creature is gone, the folding and selection of
//! the part tree, and that looking changes nothing in the game.

use crate::body::BodyRow;
use crate::game::{Action, Game, Species};
use crate::ui::inspect::{facts, open_target, title, InspectScreen, Nav, HELP};

/// The arena with only an ape, three tiles east of the player.
fn ape_arena(seed: u64) -> (Game, u32) {
    let mut g = Game::arena(seed);
    let me = g.player().pos;
    let id = g.place_only_enemy(Species::ALL.into_iter().find(|s| s.key() == "ape").unwrap(), (me.0 + 3, me.1));
    (g, id)
}

/// What play changes in a game, as text. (Not the whole `Debug` output:
/// a body's slot memory is a hash map, printed in no fixed order.)
fn snapshot(g: &Game) -> String {
    let actors: Vec<String> = g
        .actors
        .iter()
        .map(|a| {
            let parts: Vec<(u32, i32)> = a.body.parts.iter().map(|p| (p.id, p.hp)).collect();
            format!(
                "{} {:?} {} {} {:?} {:?} {:?} {:?} {:?}",
                a.id, a.pos, a.energy, a.turns, a.motion, a.reactive, a.status, a.mind, parts
            )
        })
        .collect();
    format!("{:?}|{:?}|{}|{}|{:?}", actors, g.log, g.inventory.len(), g.mulch, g.state)
}

#[test]
fn v_opens_the_creature_under_the_mouse() {
    let (g, ape) = ape_arena(1);
    let pos = g.actor(ape).unwrap().pos;
    assert!(g.player_sees(pos));
    assert_eq!(open_target(&g, Some(pos)), Ok(ape));
    let screen = InspectScreen::new(ape);
    assert_eq!(screen.actor_id(), ape);
    assert_eq!(screen.subject(&g).map(|a| a.id), Some(ape));
}

#[test]
fn nothing_opens_without_a_creature_or_on_yourself() {
    let (g, ape) = ape_arena(1);
    let me = g.player().pos;
    assert!(open_target(&g, None).is_err());
    assert!(open_target(&g, Some(me)).unwrap_err().contains("Tab"));
    // The tile between you and the ape is empty.
    assert!(open_target(&g, Some((me.0 + 1, me.1))).is_err());
    // Off the map.
    assert!(open_target(&g, Some((-5, -5))).is_err());
    assert!(g.actor(ape).is_some());
}

#[test]
fn creatures_out_of_view_are_refused_on_a_floor() {
    let g = Game::new(5);
    let hidden = g.actors.iter().find(|a| !a.is_player() && !g.player_sees(a.pos)).expect("someone out of view");
    assert!(open_target(&g, Some(hidden.pos)).is_err());
    // A screen cannot be kept on it either.
    assert!(InspectScreen::new(hidden.id).subject(&g).is_none());
    // Everyone in view can be opened.
    for id in g.visible_enemies() {
        let a = g.actor(id).unwrap();
        assert_eq!(open_target(&g, Some(a.pos)), Ok(id));
    }
}

#[test]
fn the_arena_uses_line_of_sight() {
    let (mut g, ape) = ape_arena(1);
    let (w, h) = (g.map.width, g.map.height);
    let hidden = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .find(|&p| g.map.is_walkable(p.0, p.1) && !g.player_sees(p) && g.actor_at(p).is_none())
        .expect("the arena has a tile out of sight");
    let screen = InspectScreen::new(ape);
    assert!(screen.subject(&g).is_some());
    g.actors[1].pos = hidden;
    assert!(open_target(&g, Some(hidden)).is_err());
    assert!(screen.subject(&g).is_none(), "the close-up closes once its creature is out of view");
}

#[test]
fn the_screen_closes_when_its_creature_is_gone() {
    let (mut g, ape) = ape_arena(1);
    let screen = InspectScreen::new(ape);
    assert!(screen.subject(&g).is_some());
    g.actors.truncate(1);
    assert!(screen.subject(&g).is_none());
    // The player is never the subject.
    assert!(InspectScreen::new(g.player().id).subject(&g).is_none());
}

#[test]
fn the_creature_is_kept_by_id_not_by_index() {
    let (mut g, ape) = ape_arena(1);
    let me = g.player().pos;
    let rat = g.add_test_enemy(Species::ALL.into_iter().find(|s| s.key() == "rat").unwrap(), (me.0 + 2, me.1));
    let screen = InspectScreen::new(rat);
    assert_eq!(screen.subject(&g).unwrap().name(), "rat");
    // The ape before it in the list goes: the rat's index shifts.
    g.actors.retain(|a| a.id != ape);
    assert_eq!(screen.subject(&g).map(|a| a.id), Some(rat));
    g.actors.retain(|a| a.id != rat);
    assert!(screen.subject(&g).is_none());
}

#[test]
fn rows_select_and_wrap() {
    let (g, ape) = ape_arena(1);
    let body = &g.actor(ape).unwrap().body;
    let mut s = InspectScreen::new(ape);
    let n = s.rows(body).len();
    assert!(n > 3);
    assert_eq!(s.selected(), 0);
    assert_eq!(s.selected_part(body), Some(body.parts[0].id), "the tree starts at the head");
    s.apply(body, Nav::Up);
    assert_eq!(s.selected(), n - 1);
    s.apply(body, Nav::Down);
    assert_eq!(s.selected(), 0);
    s.apply(body, Nav::Down);
    assert_eq!(s.selected(), 1);
    s.apply(body, Nav::Click { row: 3, arrow: false });
    assert_eq!(s.selected(), 3);
    assert_eq!(s.rows(body).len(), n, "a click off the arrow folds nothing");
    // A click past the list is ignored.
    s.apply(body, Nav::Click { row: n + 4, arrow: false });
    assert_eq!(s.selected(), 3);
}

#[test]
fn parts_fold_and_unfold() {
    let (g, ape) = ape_arena(1);
    let body = &g.actor(ape).unwrap().body;
    let mut s = InspectScreen::new(ape);
    let open = s.rows(body);
    assert!(open[0].has_children && !open[0].collapsed);
    // Folding the head hides everything under it.
    s.apply(body, Nav::Toggle);
    let folded = s.rows(body);
    assert_eq!(folded.len(), 1);
    assert!(folded[0].collapsed);
    assert_eq!(s.selected(), 0);
    // Right unfolds, then steps in; Left steps back out, then folds.
    s.apply(body, Nav::Right);
    assert_eq!(s.rows(body).len(), open.len());
    assert_eq!(s.selected(), 0);
    s.apply(body, Nav::Right);
    assert_eq!(s.selected(), 1);
    // Go to the deepest row: Left from a leaf jumps to its parent.
    let (deep, row) = open.iter().enumerate().max_by_key(|(_, r)| r.row.depth()).unwrap();
    assert!(!row.has_children);
    s.apply(body, Nav::Click { row: deep, arrow: false });
    s.apply(body, Nav::Left);
    assert!(s.selected() < deep);
    let parent = &open[s.selected()];
    assert_eq!(parent.row.depth() + 1, row.row.depth());
    s.apply(body, Nav::Left);
    assert!(s.rows(body)[s.selected()].collapsed);
    assert!(s.rows(body).len() < open.len());
    // A click on the arrow unfolds it again and keeps it selected.
    let at = s.selected();
    s.apply(body, Nav::Click { row: at, arrow: true });
    assert_eq!(s.rows(body).len(), open.len());
    assert_eq!(s.selected(), at);
    // Folding a part above the selection moves the selection onto it.
    s.apply(body, Nav::Click { row: deep, arrow: false });
    s.apply(body, Nav::Click { row: 0, arrow: true });
    assert_eq!(s.selected(), 0);
    assert_eq!(s.rows(body).len(), 1);
}

#[test]
fn an_empty_slot_row_has_no_part() {
    let (mut g, ape) = ape_arena(1);
    // Cut something off so the ape has an empty slot.
    let body = &mut g.actors[1].body;
    let leaf = body.parts.iter().rev().find(|p| p.slots.iter().all(|s| s.is_none())).unwrap().id;
    body.sever(leaf);
    let body = &g.actor(ape).unwrap().body;
    let mut s = InspectScreen::new(ape);
    let rows = s.rows(body);
    let slot = rows.iter().position(|r| matches!(r.row, BodyRow::EmptySlot { .. })).expect("an empty slot row");
    s.apply(body, Nav::Click { row: slot, arrow: true });
    assert_eq!(s.selected(), slot);
    assert_eq!(s.selected_part(body), None);
    assert_eq!(s.rows(body).len(), rows.len(), "an empty slot has nothing to fold");
}

#[test]
fn looking_changes_nothing_and_takes_no_time() {
    let (mut looked, ape) = ape_arena(7);
    let (mut plain, _) = ape_arena(7);
    assert_eq!(snapshot(&looked), snapshot(&plain));
    let before = snapshot(&looked);
    let energy: Vec<i32> = looked.actors.iter().map(|a| a.energy).collect();

    // Open the close-up and use everything in it.
    let pos = looked.actor(ape).unwrap().pos;
    let id = open_target(&looked, Some(pos)).unwrap();
    let mut s = InspectScreen::new(id);
    {
        let a = s.subject(&looked).unwrap();
        for nav in [Nav::Down, Nav::Toggle, Nav::Right, Nav::Left, Nav::Up, Nav::Click { row: 2, arrow: true }] {
            s.apply(&a.body, nav);
        }
        assert!(!facts(&looked, a).is_empty());
        s.selected_part(&a.body);
    }
    assert_eq!(snapshot(&looked), before);
    assert_eq!(looked.actors.iter().map(|a| a.energy).collect::<Vec<_>>(), energy);

    // The random numbers are untouched too: both games play on alike.
    for action in [Action::Wait, Action::Move(1, 0), Action::Wait, Action::Move(1, 0), Action::Wait, Action::Wait] {
        looked.player_act(action);
        plain.player_act(action);
        assert_eq!(snapshot(&looked), snapshot(&plain));
    }
}

#[test]
fn heading_facts_say_how_far_and_how_it_thinks() {
    let (g, ape) = ape_arena(1);
    let a = g.actor(ape).unwrap();
    let f = facts(&g, a);
    assert!(f[0].1.starts_with("3 tiles away"));
    assert!(f.iter().any(|(_, text, _)| text.contains("mind")));
    assert_eq!(title("giant spider"), "Giant spider's body");
    assert_eq!(title(""), "'s body");
}

#[test]
fn the_help_line_lists_no_actions() {
    for word in ["graft", "swap", "equip", "drop", "flip", "heal", "grow", "upgrade", "mulch", "pick up", "Tab"] {
        assert!(!HELP.contains(word), "{word}");
    }
    assert!(HELP.contains("Esc or V: close"));
}
