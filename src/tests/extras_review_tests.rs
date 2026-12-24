//! Review 3 (extras pass, diff 2cbba68..b183c49): failing tests for bugs
//! found in review, written `#[ignore]`d and now fixed, plus tests for
//! the fixes' finer points.

use crate::body::Category;
use crate::creatures::{bugs::RESILIN_PAD, humanoids_b1::TROLL_GLAND, mutation_extras, FIRE_GLAND};
use crate::game::{Action, Shot, Species};
use crate::status::StatusKind;
use crate::test_util::{find, give, graft, human_game, sturdy, sturdy_player};

// ---- 1. One-turn self statuses (OnUse) run out before they do anything ----

/// Resilin pad: "after a leap, Slowed 20 for 1 turn". The status is put on
/// during the leaper's own turn and `end_turn_effects` ticks it off at the
/// end of that same turn, so it is gone before any energy is handed out:
/// the downside never slows anything. Same for dragon fire gland (Slow 20
/// for 1), petrifying gaze (Exposed 1 for 1) and fairy dust (20% Asleep 1:
/// never costs a turn); storm crest's Blinded 3 for 2 lasts 1.
#[test]
fn xreview_one_turn_on_use_status_outlasts_the_turn_it_was_used() {
    let mut g = human_game(31);
    graft(&mut g, 0, &RESILIN_PAD, None);
    assert!(g.player_act(Action::Leap { dx: 1, dy: 0 }), "{:?}", g.log);
    assert!(g.log.iter().any(|l| l.contains("slowed by your resilin pad")), "the downside was applied: {:?}", g.log);
    assert!(
        g.player().status.has(StatusKind::Slow),
        "the 1-turn slow should still be on when the player's next turn comes: {:?}",
        g.log
    );
}

// ---- 2. Burning put on during the victim's own turn never burns ----

/// Fire gland: "each scorch: 25% chance you are Burning 1 for 2 turns".
/// The shooter doesn't move to shoot, so at the end of that very turn
/// `burn_for_a_turn` sees `reactive.still` and puts the flames out before they
/// deal anything. The same happens to every melee attacker set burning
/// by phoenix feathers (OnStruck, during the attacker's own bump turn).
#[test]
fn xreview_burning_set_during_own_turn_burns_at_least_once() {
    let mut g = human_game(32);
    sturdy_player(&mut g);
    let gland = graft(&mut g, 0, &FIRE_GLAND, None);
    let e = sturdy(&mut g, Species::Hound, (6, 4));
    let target = g.actors[e].id;
    for _ in 0..200 {
        g.actors[0].status.charges.clear();
        let len = g.log.len();
        assert!(g.player_act(Action::Shoot { shot: Shot::Natural(gland), target }), "{:?}", &g.log[len..]);
        let new = &g.log[len..];
        if new.iter().any(|l| l.contains("You are set burning by your fire gland")) {
            let burned = new.iter().any(|l| l.starts_with("Flames lick at your"));
            assert!(
                burned || g.player().status.has(StatusKind::Burning),
                "set burning by its own scorch, then put out the same turn without ever burning: {new:?}"
            );
            return;
        }
        g.actors[0].status.list.clear();
    }
    panic!("the 25% self-burn never rolled");
}

// ---- 3. Bites of fire-gland heads count as fire ----

/// Handoff section 3 tags fire gland *scorch*, fox fire *burn*, dragon fire
/// gland *roast* and hellhound maw *bites*. `attack_is_fire` makes every
/// bite of any head carrying a fire-tagged extra a fire attack, so a drake
/// (fire gland on its head), kitsune (fox fire) or dragon biting douses a
/// troll gland. Not in the spec.
#[test]
fn xreview_a_drakes_bite_is_not_fire() {
    let mut g = human_game(33);
    sturdy_player(&mut g);
    graft(&mut g, 0, &TROLL_GLAND, None);
    let e = sturdy(&mut g, Species::Drake, (4, 4));
    let body = &g.actors[e].body;
    let bite = body
        .attacks()
        .into_iter()
        .find(|a| body.part(a.source).is_some_and(|p| p.category() == Category::Head))
        .expect("a drake bites");
    assert!(!g.attack_is_fire(e, &bite), "a drake's bite is not one of the fire attacks");
    for _ in 0..20 {
        if g.test_strike(e, 0, &bite, None).is_some() {
            break;
        }
    }
    let b = &g.actors[0].body;
    assert_eq!(b.part(find(b, &TROLL_GLAND)).unwrap().fire_doused, 0, "{:?}", g.log);
}

// ---- 4. A cocooned player still panics and walks ----

/// Creatures check `cocoon_skips` before `take_frightened_turn`; the player's
/// panic (`player_panics`, in `run_until_player_ready`) runs before the
/// cocoon check in `player_act`, so a player helpless in a cocoon steps
/// out of it when frightened.
#[test]
fn xreview_a_cocooned_player_does_not_panic() {
    let mut g = human_game(34);
    sturdy_player(&mut g);
    sturdy(&mut g, Species::Hound, (4, 4));
    g.actors[0].reactive.cocoon = 5;
    g.actors[0].reactive.cocoon_spun = true;
    give(&mut g, 0, StatusKind::Frightened, 100, 2);
    let pos = g.player().pos;
    assert!(g.player_act(Action::Wait));
    assert!(!g.log.iter().any(|l| l.starts_with("You panic")), "{:?}", g.log);
    assert_eq!(g.player().pos, pos, "a cocooned player can't move");
}

// ---- 5. Two bursts on one extra share one cooldown ----

/// Ink sac (M1) is two `Burst`s (AccuracyDown 3 and Blinded 3, both every
/// 10 turns). `bursts` keys the cooldown by part: the first burst uses the
/// part's charge, the second then finds it empty and never goes off, so
/// the ink never blinds.
#[test]
fn xreview_an_ink_cloud_blinds_as_well_as_distracts() {
    let mut g = human_game(35);
    sturdy_player(&mut g);
    graft(&mut g, 0, &mutation_extras::INK_SAC, None);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    g.end_turn_effects(g.actors[0].id);
    assert!(g.actors[e].status.has(StatusKind::AccuracyDown), "{:?}", g.log);
    assert!(g.actors[e].status.has(StatusKind::Blinded), "{:?}", g.log);
}

// ---- 6. Mutation-only extras reachable through mulch upgrades ----

/// Handoff section 4: mutation-only extras come only from mutated
/// creatures, rarer than catalogue extras. `PartDef::upgrade_options`
/// walks all of `ALL_PARTS`, so upgrading any catalogue extra with mulch
/// can turn it into one, at full odds.
#[test]
fn xreview_upgrades_never_give_a_mutation_only_extra() {
    let leaks: Vec<(&str, &str)> = crate::body::ALL_PARTS
        .iter()
        .filter(|d| d.category == Category::Extra && !mutation_extras::is_mutation_only(d))
        .flat_map(|d| {
            d.upgrade_options()
                .into_iter()
                .filter(|o| mutation_extras::is_mutation_only(o))
                .map(move |o| (d.name, o.name))
        })
        .collect();
    assert!(
        leaks.is_empty(),
        "{} catalogue extra -> mutation-only upgrades, e.g. {:?}",
        leaks.len(),
        &leaks[..leaks.len().min(5)]
    );
    let grown: Vec<&str> = crate::body::basic_parts(Category::Extra)
        .into_iter()
        .filter(|d| mutation_extras::is_mutation_only(d))
        .map(|d| d.name)
        .collect();
    assert!(grown.is_empty(), "grown with mulch: {grown:?}");
}

// ---- Fix 1 in both directions: N turns cost the owner N own turns ----

/// A 1-turn status put on during the owner's own turn (a leap's slow) is
/// still on for the owner's next turn and gone after it; one put on
/// between its turns (during anyone else's, here no one's) is gone after
/// the owner's next turn, as before. A 2-turn one lasts 2 owner turns.
#[test]
fn xreview_a_status_of_n_turns_costs_its_owner_n_own_turns() {
    // Put on during the player's own turn.
    let mut g = human_game(36);
    graft(&mut g, 0, &RESILIN_PAD, None);
    assert!(g.player_act(Action::Leap { dx: 1, dy: 0 }), "{:?}", g.log);
    assert!(g.player().status.has(StatusKind::Slow), "on through the next turn: {:?}", g.log);
    assert!(g.player_act(Action::Wait));
    assert!(!g.player().status.has(StatusKind::Slow), "gone after 1 own turn: {:?}", g.log);

    // Put on outside the player's turn.
    let mut g = human_game(37);
    g.test_inflict(0, crate::status::Inflict::new(StatusKind::Slow, 20, 1));
    assert!(!g.player().status.get(StatusKind::Slow).unwrap().fresh);
    assert!(g.player_act(Action::Wait));
    assert!(!g.player().status.has(StatusKind::Slow), "gone after 1 own turn: {:?}", g.log);
    g.test_inflict(0, crate::status::Inflict::new(StatusKind::Slow, 20, 2));
    assert!(g.player_act(Action::Wait));
    assert!(g.player().status.has(StatusKind::Slow));
    assert!(g.player_act(Action::Wait));
    assert!(!g.player().status.has(StatusKind::Slow), "gone after 2 own turns: {:?}", g.log);
}

// ---- Fix 2: attacking in place is not standing still ----

#[test]
fn xreview_attacking_in_place_does_not_put_out_flames() {
    let mut g = human_game(38);
    sturdy_player(&mut g);
    sturdy(&mut g, Species::Hound, (4, 4));
    give(&mut g, 0, StatusKind::Burning, 1, 5);
    assert!(g.player_act(Action::Move(1, 0)), "bump the hound: {:?}", g.log);
    assert_eq!(g.player().pos, (3, 4));
    assert!(g.player().status.has(StatusKind::Burning), "an attack is no standing still: {:?}", g.log);
    assert!(g.player_act(Action::Wait));
    assert!(!g.player().status.has(StatusKind::Burning), "waiting puts it out: {:?}", g.log);
}

/// Chig 2026-12-16: next to its target, a creature bites instead of firing
/// a shot its bite beats (a giant spider's web stays for range).
#[test]
fn melee_beats_a_weak_shot_next_to_you() {
    use crate::body::{Attack, DamageType};
    use crate::items::RangeDef;
    let mut g = human_game(7);
    let spider = sturdy(&mut g, Species::GiantSpider, (4, 4));
    let src = g.actors[spider].body.parts[0].id;
    let weak = Attack {
        source: src,
        source_name: "test",
        verb: "spit",
        damage: (0, 0),
        size: 1,
        accuracy: 0,
        damage_type: DamageType::Blunt,
        element: None,
        weapon: None,
        helpers: vec![],
        range: Some(RangeDef { min: 1, max: 4, falloff: 0.0 }),
    };
    assert!(g.melee_beats_shot(spider, 0, &weak, None), "a 0-damage shot never beats a bite");
    let huge = Attack { damage: (500, 500), accuracy: 50, ..weak.clone() };
    assert!(!g.melee_beats_shot(spider, 0, &huge, None), "a far stronger shot still fires");
    g.actors[spider].pos = (6, 4);
    assert!(!g.melee_beats_shot(spider, 0, &weak, None), "at range there is no bite to prefer");
}
