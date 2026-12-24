//! Player use of creature rules: the abilities UI side (build handoff
//! section 1, O1, O2, O3, O7): key binding and mode cycling, defaults,
//! settings kept per part kind, natural ranged on Automatic and Disabled,
//! leap Disabled.

use crate::body::PartId;
use crate::creatures::dinos_b::THAGOMIZER;
use crate::creatures::mundane_b2::POUNCE;
use crate::creatures::{SHRIEK, SPIKE_TAIL};
use crate::game::{AbilityKind, AbilityMode, Action, Game, Shot, Species};
use crate::test_util::{graft, human_game, sturdy_east};

const TAIL: &str = "spike tail";
const HAUNCH: &str = "pouncing haunches";

fn mode(g: &Game, part: &'static str, kind: AbilityKind) -> AbilityMode {
    g.ability_mode_of(part, kind)
}

/// A human with a spike tail (natural ranged), pouncing haunches (leap)
/// and a shriek (burst), settings filled in.
fn kitted() -> (Game, PartId) {
    let mut g = human_game(7);
    let tail = graft(&mut g, 0, &SPIKE_TAIL, None);
    graft(&mut g, 0, &POUNCE, None);
    graft(&mut g, 0, &SHRIEK, None);
    g.sync_abilities();
    (g, tail)
}

fn tail_charges(g: &Game, tail: PartId) -> u32 {
    g.player().status.charge(tail, 3).0
}

#[test]
fn leap_and_ranged_get_digits_and_the_rest_start_on_auto() {
    let (g, _) = kitted();
    let (AbilityMode::Key(a), AbilityMode::Key(b)) =
        (mode(&g, TAIL, AbilityKind::Ranged), mode(&g, HAUNCH, AbilityKind::Leap))
    else {
        panic!("ranged and leap should be keyed: {:?}", g.abilities.settings);
    };
    assert_ne!(a, b);
    assert_eq!(mode(&g, "shriek", AbilityKind::Burst), AbilityMode::Auto);
    assert_eq!(g.ability_for_key(a).map(|r| r.kind), Some(AbilityKind::Ranged));
    let line = g.abilities_line();
    assert!(line.starts_with("Abilities: "), "{line}");
    assert!(line.contains(&format!("{b} leap")) && line.contains("A:burst"), "{line}");
}

#[test]
fn binding_a_digit_takes_it_from_the_other_row() {
    let (mut g, _) = kitted();
    let AbilityMode::Key(leap_key) = mode(&g, HAUNCH, AbilityKind::Leap) else { panic!() };
    assert!(g.set_ability_mode(TAIL, AbilityKind::Ranged, AbilityMode::Key(leap_key)));
    assert_eq!(mode(&g, TAIL, AbilityKind::Ranged), AbilityMode::Key(leap_key));
    // Leap has no Automatic: it goes Off.
    assert_eq!(mode(&g, HAUNCH, AbilityKind::Leap), AbilityMode::Off);
    assert_eq!(g.ability_for_key(leap_key).map(|r| r.part_name), Some(TAIL));
    // Taking a key from a row that has Automatic puts it on Automatic.
    assert!(g.set_ability_mode("shriek", AbilityKind::Burst, AbilityMode::Key(leap_key)));
    assert_eq!(mode(&g, TAIL, AbilityKind::Ranged), AbilityMode::Auto);
    // Out of range digits are refused.
    assert!(!g.set_ability_mode("shriek", AbilityKind::Burst, AbilityMode::Key(0)));
}

#[test]
fn cycling_skips_modes_a_rule_lacks() {
    let mut g = human_game(8);
    graft(&mut g, 0, &THAGOMIZER, None);
    graft(&mut g, 0, &POUNCE, None);
    g.sync_abilities();
    // Sweep: Off and Auto only.
    assert_eq!(mode(&g, "thagomizer tail", AbilityKind::Sweep), AbilityMode::Auto);
    g.cycle_ability_mode("thagomizer tail", AbilityKind::Sweep, false);
    assert_eq!(mode(&g, "thagomizer tail", AbilityKind::Sweep), AbilityMode::Off);
    g.cycle_ability_mode("thagomizer tail", AbilityKind::Sweep, false);
    assert_eq!(mode(&g, "thagomizer tail", AbilityKind::Sweep), AbilityMode::Auto);
    assert!(!g.set_ability_mode("thagomizer tail", AbilityKind::Sweep, AbilityMode::Key(5)));
    // Leap: Key and Off only, keeping a free digit.
    assert!(matches!(mode(&g, HAUNCH, AbilityKind::Leap), AbilityMode::Key(_)));
    g.cycle_ability_mode(HAUNCH, AbilityKind::Leap, false);
    assert_eq!(mode(&g, HAUNCH, AbilityKind::Leap), AbilityMode::Off);
    g.cycle_ability_mode(HAUNCH, AbilityKind::Leap, true);
    assert!(matches!(mode(&g, HAUNCH, AbilityKind::Leap), AbilityMode::Key(_)));
    // Backwards from Off on a three-mode rule goes to Key.
    graft(&mut g, 0, &SHRIEK, None);
    g.sync_abilities();
    g.set_ability_mode("shriek", AbilityKind::Burst, AbilityMode::Off);
    g.cycle_ability_mode("shriek", AbilityKind::Burst, true);
    assert!(matches!(mode(&g, "shriek", AbilityKind::Burst), AbilityMode::Key(_)));
}

#[test]
fn settings_stay_with_the_part_kind_through_a_regraft() {
    let (mut g, tail) = kitted();
    g.set_ability_mode(TAIL, AbilityKind::Ranged, AbilityMode::Key(7));
    g.actors[0].body.destroy(tail);
    g.sync_abilities();
    assert!(g.ability_rows().iter().all(|r| r.part_name != TAIL), "gone parts have no row");
    assert_eq!(g.ability_for_key(7).map(|r| r.part_name), None);
    // Nobody takes its digit while it is away.
    graft(&mut g, 0, &THAGOMIZER, None);
    g.sync_abilities();
    let again = graft(&mut g, 0, &SPIKE_TAIL, None);
    g.sync_abilities();
    assert_eq!(mode(&g, TAIL, AbilityKind::Ranged), AbilityMode::Key(7));
    assert_eq!(g.ability_for_key(7).map(|r| r.part), Some(again));
}

#[test]
fn a_part_lists_its_ability_modes() {
    let (mut g, tail) = kitted();
    g.set_ability_mode(TAIL, AbilityKind::Ranged, AbilityMode::Key(3));
    let p = g.player().body.part(tail).unwrap();
    assert_eq!(g.part_ability_text(p, false).as_deref(), Some("Abilities: shot [Key 3]"));
}

#[test]
fn ranged_on_auto_shoots_instead_of_waiting() {
    let (mut g, tail) = kitted();
    sturdy_east(&mut g, Species::Rat, 3);
    // Keyed: a wait is a wait.
    assert!(g.player_act(Action::Wait));
    assert_eq!(tail_charges(&g, tail), 3);
    g.set_ability_mode(TAIL, AbilityKind::Ranged, AbilityMode::Auto);
    assert!(g.player_act(Action::Wait));
    assert_eq!(tail_charges(&g, tail), 2, "{:?}", g.log);
}

#[test]
fn ranged_on_auto_holds_with_nothing_in_range() {
    let (mut g, tail) = kitted();
    g.set_ability_mode(TAIL, AbilityKind::Ranged, AbilityMode::Auto);
    sturdy_east(&mut g, Species::Rat, 7);
    assert!(g.player_act(Action::Wait));
    assert_eq!(tail_charges(&g, tail), 3);
    let row = g.ability_rows().into_iter().find(|r| r.part_name == TAIL).unwrap();
    assert_eq!(g.ability_blocked(&row).as_deref(), Some("Nothing in range."));
}

#[test]
fn ranged_rows_show_their_recharge() {
    let (mut g, tail) = kitted();
    let rat = sturdy_east(&mut g, Species::Rat, 3);
    let row = g.ability_rows().into_iter().find(|r| r.part_name == TAIL).unwrap();
    assert_eq!(g.ability_blocked(&row), None);
    for _ in 0..3 {
        assert!(g.player_act(Action::Shoot { shot: Shot::Natural(tail), target: rat }), "{:?}", g.log);
    }
    let w = g.ability_wait(&row).expect("recharging");
    assert!(w > 0);
    assert!(g.ability_blocked(&row).is_some_and(|b| b.starts_with("Recharging")));
    assert!(g.abilities_line().contains(&format!("shot({w})")), "{}", g.abilities_line());
}

#[test]
fn ranged_off_is_hidden_and_refused() {
    let (mut g, tail) = kitted();
    let rat = sturdy_east(&mut g, Species::Rat, 3);
    g.set_ability_mode(TAIL, AbilityKind::Ranged, AbilityMode::Off);
    assert!(g.shot_options().iter().all(|o| o.shot != Shot::Natural(tail)));
    assert!(!g.player_act(Action::Shoot { shot: Shot::Natural(tail), target: rat }));
    assert!(g.player_act(Action::Wait));
    assert_eq!(tail_charges(&g, tail), 3);
}

#[test]
fn leap_off_is_refused() {
    let (mut g, _) = kitted();
    assert!(g.leap_wait(g.player()).is_some());
    g.set_ability_mode(HAUNCH, AbilityKind::Leap, AbilityMode::Off);
    assert!(g.leap_wait(g.player()).is_none());
    assert!(g.leap_disabled());
    let before = g.player().pos;
    assert!(!g.player_act(Action::Leap { dx: 1, dy: 0 }));
    assert_eq!(g.player().pos, before);
    g.set_ability_mode(HAUNCH, AbilityKind::Leap, AbilityMode::Key(9));
    assert!(!g.leap_disabled());
    assert!(g.player_act(Action::Leap { dx: 1, dy: 0 }), "{:?}", g.log);
    assert_ne!(g.player().pos, before);
    // Its row then shows the wait.
    let row = g.ability_for_key(9).unwrap();
    assert!(g.ability_wait(&row).is_some_and(|w| w > 0));
    assert!(g.ability_blocked(&row).is_some_and(|b| b.starts_with("Ready in")));
}

#[test]
fn ranged_on_auto_shoots_instead_of_a_bump() {
    let (mut g, tail) = kitted();
    sturdy_east(&mut g, Species::Rat, 2);
    g.set_ability_mode(TAIL, AbilityKind::Ranged, AbilityMode::Auto);
    let before = g.player().pos;
    // A plain step is not a bump: no shot.
    assert!(g.player_act(Action::Move(0, 1)));
    assert_eq!(tail_charges(&g, tail), 3);
    g.actors[0].pos = before;
    g.update_fov();
    // Bumping the rat (now one step east) shoots it instead.
    g.actors[1].pos = (before.0 + 1, before.1);
    assert!(g.player_act(Action::Move(1, 0)));
    assert_eq!(tail_charges(&g, tail), 2, "{:?}", g.log);
}
