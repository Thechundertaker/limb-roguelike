//! The affixes on alien parts: what each adds, how a copy with them is
//! named, scaled and saved, and the rules only they have
//! (`body::alien_affixes`, `game::affix_rules`).

use crate::body::*;
use crate::creatures::alien_parts::*;
use crate::game::{swap_cost, Action, Game, Source, Species, SWAP_COST, TURN};
use crate::save;
use crate::test_util::*;
use AlienAffix::*;

const ME: (i32, i32) = (3, 4);

fn with(def: &'static PartDef, affixes: &[AlienAffix]) -> &'static PartDef {
    let mut all = AlienAffixes::default();
    for (slot, a) in all.iter_mut().zip(affixes) {
        *slot = Some(*a);
    }
    affixed(def, all)
}

/// The player alone, with a mind that makes alien parts work whole, and
/// `def` with these affixes on their arm.
fn wearing(def: &'static PartDef, affixes: &[AlienAffix]) -> (Game, PartId) {
    let mut g = bare_arena(1, ME);
    g.actors.truncate(1);
    graft(&mut g, 0, &BULB_SKULL, None);
    let on = (def.category == Category::Appendage).then(|| find(&g.player().body, &HUMAN_ARM));
    let id = graft(&mut g, 0, with(def, affixes), on);
    for p in g.actors[0].body.parts.iter_mut() {
        p.pos = p.def.natural;
    }
    (g, id)
}

#[test]
fn a_part_is_named_for_its_first_affix_and_has_them_all() {
    let def = with(&BULB_SKULL, &[Swift, Keen, Lucid]);
    assert_eq!(def.name, "swift bulb skull");
    for e in [ExtraEffect::Speed(10.0), ExtraEffect::Accuracy(1.0), ExtraEffect::Intelligence(3)] {
        assert!(def.extra.contains(&e), "{e:?}");
    }
    assert_eq!((def.max_hp, def.intelligence), (BULB_SKULL.max_hp, BULB_SKULL.intelligence));
    assert!(def.point_value() > BULB_SKULL.point_value());
    assert!(std::ptr::eq(def, with(&BULB_SKULL, &[Swift, Keen, Lucid])), "one copy for the program");
}

#[test]
fn new_affixes_take_the_place_of_the_old_and_none_gives_the_part_back() {
    let swift = with(&BULB_SKULL, &[Swift]);
    assert!(std::ptr::eq(with(swift, &[Keen]), with(&BULB_SKULL, &[Keen])));
    assert!(std::ptr::eq(with(swift, &[]), &BULB_SKULL));
    assert!(std::ptr::eq(with(&HUMAN_ARM, &[Swift]), &HUMAN_ARM), "only alien parts have them");
}

#[test]
fn affixes_work_as_far_as_the_part_does() {
    let half = at_share(with(&GEL_SAC, &[Dense, Lucid, Echoing]), Share::Half);
    assert!(half.extra.contains(&ExtraEffect::OwnProtection(1)));
    assert!(half.extra.contains(&ExtraEffect::Intelligence(3)), "a mind never scales itself");
    assert!(half.extra.contains(&ExtraEffect::StrikesTwice(15)));
    let none = at_share(with(&GEL_SAC, &[Dense, Restless]), Share::Nothing);
    assert!(!none.extra.iter().any(|e| matches!(e, ExtraEffect::OwnProtection(_) | ExtraEffect::QuickSwaps)));
    // Rolled for a part that is worn, it stays at the wearer's share.
    assert!(std::ptr::eq(with(at_share(&GEL_SAC, Share::Half), &[Dense, Lucid, Echoing]), half));
}

#[test]
fn a_cruel_part_hits_harder_and_so_does_its_shot() {
    let claw = with(&LAMPREY_CROWN, &[Cruel]);
    let damage = |d: &PartDef| d.attack.as_ref().unwrap().damage;
    assert!(damage(claw).0 > damage(&LAMPREY_CROWN).0 && damage(claw).1 > damage(&LAMPREY_CROWN).1);
    let shot = |d: &PartDef| d.ranged.as_ref().unwrap().damage;
    assert!(shot(with(&VISOR_DOME, &[Cruel])).1 > shot(&VISOR_DOME).1);
}

#[test]
fn a_dense_part_takes_less_and_its_neighbours_do_not() {
    let (g, id) = wearing(&GREY_TRUNK, &[Dense]);
    let (plain, other) = wearing(&GREY_TRUNK, &[Swift]);
    assert_eq!(g.player().body.protection(id), plain.player().body.protection(other) + 2);
    let arm = |g: &Game| g.player().body.protection(find(&g.player().body, &HUMAN_ARM));
    assert_eq!(arm(&g), arm(&plain));
}

/// How often, of 400 bumps by a hand with these affixes, the log says `needle`.
fn bumps_that_say(affixes: &[AlienAffix], needle: &str) -> usize {
    let (mut g, id) = wearing(&SURGEONS_HAND, affixes);
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    let mut said = 0;
    for _ in 0..400 {
        let at = g.player().body.attacks().iter().position(|a| a.source == id).expect("the hand strikes");
        g.log.clear();
        toughen(&mut g);
        g.test_bump(0, i, at, false);
        said += usize::from(logged(&g, needle));
    }
    said
}

#[test]
fn an_echoing_hand_strikes_again_three_times_in_ten() {
    let again = "strikes again.";
    let times = bumps_that_say(&[Echoing], again);
    assert!((80..160).contains(&times), "{times}");
    assert_eq!(bumps_that_say(&[Swift], again), 0);
}

#[test]
fn hits_pass_through_a_phasing_body_now_and_then() {
    let (mut g, _) = wearing(&GREY_TRUNK, &[Phasing]);
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    let mut passed = 0;
    for _ in 0..400 {
        g.log.clear();
        toughen(&mut g);
        g.test_bump(i, 0, 0, false);
        passed += usize::from(logged(&g, "passes through (10%)"));
    }
    assert!((8..80).contains(&passed), "{passed}");
}

#[test]
fn a_magnetic_arm_pulls_what_its_hand_strikes() {
    let mut g = bare_arena(1, ME);
    g.actors.truncate(1);
    graft(&mut g, 0, &BULB_SKULL, None);
    let arm = graft(&mut g, 0, with(&TOO_LONG_ARM, &[Magnetic]), None);
    let hand = graft(&mut g, 0, &SURGEONS_HAND, Some(arm));
    for p in g.actors[0].body.parts.iter_mut() {
        p.pos = p.def.natural;
    }
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 2, ME.1));
    let atk = g.player().body.attacks().into_iter().find(|a| a.source == hand).expect("the hand strikes");
    for _ in 0..40 {
        g.test_strike(0, i, &atk, None);
    }
    assert_eq!(g.actors[i].pos, (ME.0 + 1, ME.1), "next to you, and no closer");
    assert!(logged(&g, "pulls the ape closer."), "{:?}", g.log);
}

#[test]
fn a_greedy_part_leaves_more_mulch_from_your_kills_only() {
    let mulch = |affix, killer: &str| {
        let (mut g, _) = wearing(&GREY_TRUNK, &[affix]);
        let i = spawn(&mut g, Species::Ape, (ME.0 + 1, ME.1));
        let id = g.actors[i].id;
        g.mulch_chance = 100;
        g.test_kill(id, killer);
        g.mulch_piles.iter().map(|(_, n)| n).sum::<u32>()
    };
    assert!(mulch(Greedy, "your fist") > mulch(Swift, "your fist"));
    assert_eq!(mulch(Greedy, "hound"), mulch(Swift, "hound"));
}

#[test]
fn a_restless_part_makes_a_swap_take_a_turn() {
    for (affix, cost) in [(Restless, TURN), (Swift, SWAP_COST)] {
        let (mut g, _) = wearing(&GREY_TRUNK, &[affix]);
        assert_eq!(swap_cost(&g.player().body), cost);
        let hand = find(&g.player().body, &HUMAN_HAND);
        loose(&mut g, &HUMAN_HAND, ME);
        assert!(g.player_act(Action::Replace { part: hand, source: Source::Floor(g.floor.len() - 1) }));
        let says = if cost == TURN { "(1 turn)" } else { "(5 turns)" };
        assert!(logged(&g, says), "{:?}", g.log);
    }
}

#[test]
fn affixes_are_gibberish_until_the_mind_can_read_them() {
    let mut g = human_game(3);
    let id = graft(&mut g, 0, with(&GREY_TRUNK, &[Swift]), None);
    g.read_alien_parts();
    let name = g.player().body.part(id).unwrap().name();
    assert!(!name.contains("swift") && name.split(' ').count() == 3, "{name}");
    graft(&mut g, 0, &BULB_SKULL, None);
    g.read_alien_parts();
    assert_eq!(g.player().body.part(id).unwrap().name(), "swift grey trunk");
}

#[test]
fn a_saved_run_keeps_the_affixes_of_worn_and_resized_parts() {
    let mut g = human_game(3);
    let id = graft(&mut g, 0, with(&GREY_TRUNK, &[Swift, Phasing]), None);
    let small = graft(&mut g, 0, resized(with(&SPORE_VENTS, &[Mending]), 3), None);
    let back = save::decode(&save::encode(&g).expect("saves")).expect("loads");
    for id in [id, small] {
        let def = |g: &Game| g.player().body.part(id).unwrap().def;
        assert!(std::ptr::eq(def(&g), def(&back)), "{}", def(&g).name);
    }
}

#[test]
fn a_charge_counts_only_on_the_first_of_two_strikes() {
    let (mut g, id) = wearing(&SURGEONS_HAND, &[Echoing]);
    let horns = graft(&mut g, 0, extra_with(ExtraEffect::Charge(3)), None);
    assert!(g.player().body.part(horns).is_some());
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    let most = g.player().body.attacks().iter().find(|a| a.source == id).expect("the hand strikes").damage.1;
    for _ in 0..200 {
        let at = g.player().body.attacks().iter().position(|a| a.source == id).expect("the hand strikes");
        g.log.clear();
        toughen(&mut g);
        g.test_bump(0, i, at, true);
        let Some(again) = g.log.iter().position(|l| l.contains("strikes again.")) else { continue };
        let dealt = g.log[again..].iter().find_map(|l| l.split(" for ").nth(1)?.split([' ', ',']).next()?.parse().ok());
        assert!(dealt.unwrap_or(0) < most + 3, "{:?}", g.log);
    }
}
