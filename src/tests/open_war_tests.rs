//! The Sergeant once he fights (`game::final_offer`), his empty bridge, and
//! the console at its window with its four endings (`game::open_war`).

use super::alien_fight_tests::{aliens, win, wise};
use super::ending_tests::body_of_tier;
use super::final_offer_tests::{answer, met_him, sergeant, walk_up};
use crate::game::alien_fights::Stop;
use crate::game::open_war::OPEN_WAR;
use crate::game::{Action, Game, RunState, Shot, Way};
use crate::map::Tile;
use crate::save::{decode, encode};
use crate::scores::Score;
use crate::test_util::{index, logged};
use crate::theme::Theme;

/// Next to the Sergeant, having turned him down.
fn turned_down(seed: u64) -> (Game, u32) {
    let (mut g, (dx, dy)) = met_him(seed);
    g.player_act(Action::Move(dx, dy));
    answer(&mut g, false);
    let id = sergeant(&g);
    // He would be done with this body in a turn.
    let him = index(&g, id);
    g.actors[him].energy = -1_000_000;
    (g, id)
}

fn strike(id: u32) -> Action {
    Action::Attack { target: id, attack: 0, aim: None }
}

/// The Sergeant is dead, and the player stands below the console. Gives the
/// step into it.
pub(super) fn at_the_console(seed: u64) -> (Game, (i32, i32)) {
    let (mut g, id) = turned_down(seed);
    assert!(g.player_act(strike(id)));
    win(&mut g);
    to_the_console(&mut g);
    (g, (0, -1))
}

/// Give the player a body with a mind of `tier`.
pub(super) fn with_mind(g: &mut Game, tier: u32) {
    let mut ids = std::mem::take(g.ids());
    g.actors[0].body = body_of_tier(if tier < 4 { tier } else { 1 }, &mut ids);
    *g.ids() = ids;
    if tier == 4 {
        wise(g);
    }
}

fn to_the_console(g: &mut Game) {
    let at = g.map.tiles_of(Tile::Console)[0];
    g.actors[0].pos = (at.0, at.1 + 1);
    g.update_fov();
}

#[test]
fn a_blow_after_a_refusal_starts_the_fight_and_shuts_the_stairs() {
    let (mut g, id) = turned_down(31);
    let stairs = g.stairs.expect("open after a refusal");
    let turns = g.player_turns;
    assert!(g.player_act(strike(id)));
    assert!(g.player_turns > turns && g.open_ending().is_none(), "it was a blow, not a question");
    assert_eq!((aliens(&g), g.aliens_live(), g.stairs), (vec![id], true, None));
    assert_eq!(g.map.tile(stairs.0, stairs.1), Tile::Floor);
    let him = g.actor(id).expect("there");
    assert!(!him.at_ease() && him.name() == "Sergeant" && g.hostile(him, g.player()));
    let back = decode(&encode(&g).expect("saves")).expect("loads");
    assert!(back.aliens_live() && back.actor(id).is_some_and(|a| !a.at_ease()));
    // He can be hurt now, and he hits back.
    let atk = g.player().body.attacks()[0].clone();
    let i = index(&g, id);
    assert!(g.strike(0, i, &atk, None, 100).is_some());
    g.actors[i].energy = 0;
    let hp = g.player().body.total_hp();
    for _ in 0..5 {
        g.player_act(Action::Wait);
    }
    assert!(g.state == RunState::Dead || g.player().body.total_hp() < hp);
}

#[test]
fn a_blow_that_cannot_be_struck_starts_nothing() {
    let (mut g, id) = turned_down(32);
    let part = g.player().body.parts[0].id;
    for bad in
        [Action::Attack { target: id, attack: 99, aim: None }, Action::Shoot { shot: Shot::Natural(part), target: id }]
    {
        assert!(!g.player_act(bad), "{bad:?}");
        assert!(g.stairs_open() && g.stairs.is_some() && g.actor(id).is_some_and(|a| a.at_ease()));
    }
}

/// Chig: nothing in the game may hint at it.
#[test]
fn nothing_he_says_or_shows_hints_at_a_fight() {
    use crate::game::endings::FINAL_ENDINGS;
    let (g, _) = turned_down(33);
    let said = FINAL_ENDINGS.iter().flat_map(|e| [e.scene, e.accept, e.deny, e.denied]);
    let shown = [g.theme.arrival(), g.theme.looks(), g.theme.dwellers(), crate::game::ship::Keepsake::Summons.text()];
    for line in said.chain(shown).chain(g.log.iter().map(String::as_str)) {
        let line = line.to_lowercase();
        assert!(
            !["attack him", "fight him", "kill him", "shoot him", "console"].iter().any(|w| line.contains(w)),
            "{line}"
        );
    }
}

#[test]
fn his_death_heals_opens_the_stairs_and_leaves_no_chip() {
    let (mut g, id) = turned_down(34);
    g.player_act(strike(id));
    let on_the_bridge =
        |g: &Game| g.floor_gear.iter().filter(|(at, x)| g.rooms[0].contains(*at) && x.is_junk()).count();
    let junk = on_the_bridge(&g);
    let part = g.actors[0].body.parts[0].id;
    g.actors[0].body.part_mut(part).expect("there").hp = 1;
    g.log.clear();
    win(&mut g);
    assert!(logged(&g, "The Sergeant is dead, and every wound you have closes."));
    assert!(g.alien_fights.last.sergeant_dead && g.stairs_open() && g.stairs.is_some());
    assert!(g.player().body.parts.iter().all(|p| p.hp == p.max_hp()));
    assert_eq!(on_the_bridge(&g), junk);
    assert!(g.actors.iter().all(|a| !a.rules.alien.is_alien()));
}

#[test]
fn the_summons_leads_back_to_an_empty_bridge() {
    let (mut g, _) = at_the_console(35);
    g.actors[0].pos = g.stairs.expect("open");
    assert!(g.player_act(Action::Descend) && g.summons_works_here());
    g.actors.truncate(1);
    g.actors[0].pos = g.stairs.expect("stairs");
    g.kinds.clear();
    g.actors[0].body.parts.iter_mut().for_each(|p| p.hp = p.max_hp());
    g.boss = None;
    assert!(g.player_act(Action::DescendTo(Way::Stop(Stop::FinalOffer))), "{:?}", g.log.last());
    assert!(g.theme == Theme::FinalOffer && g.actors.len() == 1 && g.stairs_open());
    assert!(logged(&g, "The bridge again. Nobody is here."));
    to_the_console(&mut g);
    assert!(g.player_act(Action::Move(0, -1)) && g.open_ending().is_some());
}

#[test]
fn the_console_does_nothing_while_he_lives() {
    let (mut g, id) = turned_down(36);
    let him = index(&g, id);
    g.actors[him].pos = (g.actors[him].pos.0 + 4, g.actors[him].pos.1 + 1);
    to_the_console(&mut g);
    assert!(!g.player_act(Action::Move(0, -1)) && g.open_ending().is_none());
    assert!(!logged(&g, "use it"));
}

#[test]
fn the_console_asks_each_mind_its_own_question_and_leaving_it_costs_nothing() {
    let (mut g, (dx, dy)) = at_the_console(37);
    for tier in [2, 4, 1, 3] {
        with_mind(&mut g, tier);
        let turns = g.player_turns;
        assert!(g.player_act(Action::Move(dx, dy)));
        assert_eq!(g.open_ending().map(|e| e.title), Some(OPEN_WAR[tier as usize - 1].title));
        assert!(!g.player_act(Action::Wait) && logged(&g, "The console is waiting for your answer."));
        answer(&mut g, false);
        assert_eq!((g.player_turns, g.state), (turns, RunState::Playing));
        assert!(g.stairs_open() && g.stairs.is_some());
    }
}

#[test]
fn using_it_wins_the_run_with_a_title_of_its_own() {
    let (mut g, (dx, dy)) = at_the_console(38);
    g.player_act(Action::Move(dx, dy));
    let mut g = decode(&encode(&g).expect("saves")).expect("loads");
    let title = g.open_ending().expect("a save keeps the question").title;
    answer(&mut g, true);
    assert_eq!((g.state, g.won_ending().map(|e| e.title)), (RunState::Won, Some(title)));
    assert!(title.starts_with("Open war: ") && Score::of(&g).cause == title && Score::of(&g).won);
}

/// He stands between the window's console and the room.
#[test]
fn the_console_is_right_behind_him() {
    for seed in 40..46 {
        let (mut g, _) = met_him(seed);
        let him = g.actor(sergeant(&g)).expect("there").pos;
        assert_eq!(g.map.tiles_of(Tile::Console), [(him.0, him.1 - 1)], "seed {seed}");
        walk_up(&mut g);
    }
}
