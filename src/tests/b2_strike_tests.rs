//! Creature batch 2 strike-path rules (src/game/grab.rs): Grab,
//! Bone-crusher, Sweep and Swallow, on test creatures built from existing
//! parts with the new extras.

use crate::body::{
    self, AttackDef, Body, DamageType, ExtraEffect, PartDef, PartId, BLANK, CRAB_CARAPACE, CRAB_CLAW, HOUND_TORSO,
};
use crate::game::{Action, Game, Grip, RunState, Species, PLAYER_ID};
use crate::test_util::{all_of as of_def, find_seed, logged, toughen};

/// A crab claw (same stats) with `extra` and `attack`.
macro_rules! claw {
    ($name:expr, $attack:expr, $extra:expr) => {
        PartDef {
            name: $name,
            natural: CRAB_CLAW.natural,
            max_hp: CRAB_CLAW.max_hp,
            size: CRAB_CLAW.size,
            attack: $attack,
            upper_eff: CRAB_CLAW.upper_eff,
            lower_eff: CRAB_CLAW.lower_eff,
            armored: true,
            extra: $extra,
            ..BLANK
        }
    };
}

const PINCH: AttackDef = AttackDef { verb: "pinch", damage: (4, 7), size: 2, kind: DamageType::Sharp };
const FIVE: AttackDef = AttackDef { verb: "pinch", damage: (5, 5), size: 2, kind: DamageType::Sharp };
static GRAB_CLAW: PartDef = claw!("grab claw", Some(PINCH), &[ExtraEffect::Grab { damage: 0 }]);
static FIVE_CLAW: PartDef = claw!("five claw", Some(FIVE), &[]);
static CRUSH_CLAW: PartDef = claw!("crush claw", Some(FIVE), &[ExtraEffect::BoneCrusher(1)]);
static SWEEP_CLAW: PartDef = claw!(
    "sweep claw",
    Some(AttackDef { verb: "sweep", damage: (0, 0), size: 2, kind: DamageType::Blunt }),
    &[ExtraEffect::Sweep]
);
static WORM_GUT: PartDef = PartDef {
    name: "worm gut",
    category: HOUND_TORSO.category,
    max_hp: HOUND_TORSO.max_hp,
    // Big enough to swallow a human: prey must be a size class smaller.
    size: 5,
    slots: HOUND_TORSO.slots,
    redirect: HOUND_TORSO.redirect,
    extra: &[ExtraEffect::Swallow { damage: 3, max_size: 3 }],
    ..BLANK
};

const ME: (i32, i32) = (3, 4);

/// A crab whose claws are `claw`.
fn crab_with(g: &mut Game, claw: &'static PartDef) -> Body {
    let mut b = body::crab(g.ids());
    for id in of_def(&b, &CRAB_CLAW) {
        b.part_mut(id).unwrap().def = claw;
    }
    b
}

/// A hound whose torso swallows (3 a turn, size 1-3).
fn worm(g: &mut Game) -> Body {
    let mut b = body::hound(g.ids());
    let torso = of_def(&b, &HOUND_TORSO)[0];
    b.part_mut(torso).unwrap().def = &WORM_GUT;
    b
}

/// An arena with a human player at `ME` and one aggressive enemy at `at`
/// with `body`. Returns its index (1).
fn setup(seed: u64, make: impl FnOnce(&mut Game) -> Body, at: (i32, i32)) -> Game {
    let mut g = Game::arena(seed);
    let human = body::human(g.ids());
    g.set_player_body(human);
    g.actors[0].pos = ME;
    g.place_only_enemy(Species::Rat, at);
    let body = make(&mut g);
    g.actors[1].body = body;
    g.log.clear();
    g
}

/// Another frozen creature at `at` (it never gets a turn).
fn add_frozen(g: &mut Game, species: Species, at: (i32, i32)) -> u32 {
    let id = g.add_test_enemy(species, at);
    let i = g.actors.iter().position(|a| a.id == id).unwrap();
    g.actors[i].energy = -1_000_000_000;
    id
}

fn freeze(g: &mut Game, i: usize) {
    g.actors[i].energy = -1_000_000_000;
}

fn grip_on_player(g: &Game, part: PartId, damage: i32) -> Grip {
    Grip { by: g.actors[1].id, part, damage, who: g.actors[1].name(), part_name: "rat claw", by_player: false }
}

fn total_hp(b: &Body) -> i32 {
    b.parts.iter().map(|p| p.hp).sum()
}

#[test]
fn a_grabbing_claw_holds_the_player_until_they_break_free() {
    let mut held = false;
    for seed in 0..20 {
        let mut g = setup(seed, |g| crab_with(g, &GRAB_CLAW), (4, 4));
        let crab = g.actors[1].id;
        for _ in 0..30 {
            if g.state != RunState::Playing || !g.player().rules.grab.held.is_empty() {
                break;
            }
            g.player_act(Action::Wait);
        }
        if g.player().rules.grab.held.is_empty() || g.state != RunState::Playing {
            continue;
        }
        held = true;
        assert!(logged(&g, "The rat's grab claw grabs you!"), "{:?}", g.log);
        assert!(g.player().rules.grab.held.iter().all(|gr| gr.by == crab));
        assert!(g.grab_lines(g.player()).iter().any(|l| l.starts_with("Held by the rat's grab claw")));
        // Held: no step away, no leap; nothing passes.
        freeze(&mut g, 1);
        assert!(!g.player_act(Action::Move(-1, 0)));
        assert_eq!(g.player().pos, ME);
        assert!(logged(&g, "You are held by the rat's grab claw!"));
        // A roll each turn breaks free.
        for _ in 0..40 {
            if g.player().rules.grab.held.is_empty() {
                break;
            }
            g.player_act(Action::Wait);
        }
        assert!(g.player().rules.grab.held.is_empty());
        assert!(logged(&g, "You break free."));
        assert!(g.player_act(Action::Move(-1, 0)));
        assert_eq!(g.player().pos, (2, 4));
        break;
    }
    assert!(held, "the crab never grabbed in 20 seeds");
}

#[test]
fn cutting_the_grabbing_part_frees_that_grip_only() {
    let mut g = setup(3, |g| crab_with(g, &GRAB_CLAW), (4, 4));
    freeze(&mut g, 1);
    let claws = of_def(&g.actors[1].body, &GRAB_CLAW);
    assert_eq!(claws.len(), 2);
    for c in &claws {
        let grip = grip_on_player(&g, *c, 0);
        g.actors[0].rules.grab.held.push(grip);
    }
    // The first claw is cut off: that grip goes, the other holds.
    g.actors[1].body.destroy(claws[0]);
    assert!(!g.player_act(Action::Move(-1, 0)));
    assert_eq!(g.player().rules.grab.held.len(), 1);
    assert_eq!(g.player().rules.grab.held[0].part, claws[1]);
    assert!(logged(&g, "no longer holds you"));
    // Killed in a real fight: the player beats the last claw off.
    g.actors[1].body.part_mut(claws[1]).unwrap().hp = 1;
    let fist = 0;
    for _ in 0..200 {
        if g.actors[1].body.part(claws[1]).is_none() {
            break;
        }
        // Keep it held (a lucky break-free roll would end the test early).
        if g.player().rules.grab.held.is_empty() {
            let grip = grip_on_player(&g, claws[1], 0);
            g.actors[0].rules.grab.held.push(grip);
        }
        let crab = g.actors[1].id;
        g.player_act(Action::Attack { target: crab, attack: fist, aim: Some(claws[1]) });
    }
    assert!(g.actors[1].body.part(claws[1]).is_none(), "the claw never went");
    assert!(g.player().rules.grab.held.is_empty(), "the grip of a cut claw is gone at once");
    assert!(g.player_act(Action::Move(-1, 0)));
}

#[test]
fn a_grip_deals_its_damage_each_turn() {
    let mut g = setup(5, |g| crab_with(g, &GRAB_CLAW), (4, 4));
    freeze(&mut g, 1);
    let claws = of_def(&g.actors[1].body, &GRAB_CLAW);
    // Two tentacles, each dealing its own damage.
    for c in &claws {
        let grip = grip_on_player(&g, *c, 2);
        g.actors[0].rules.grab.held.push(grip);
    }
    let before = total_hp(&g.player().body);
    g.player_act(Action::Wait);
    let lost = before - total_hp(&g.player().body);
    assert!(lost > 2 && lost <= 4, "lost {lost}");
    assert_eq!(g.log.iter().filter(|l| l.contains("crushes your") && l.ends_with("(2).")).count(), 2, "{:?}", g.log);
}

#[test]
fn a_held_creature_does_not_step_away() {
    // The player's claws grab; a skittish rat wants to run.
    let mut g = setup(7, |g| body::rat(g.ids()), (4, 4));
    let me = crab_with(&mut g, &GRAB_CLAW);
    g.set_player_body(me);
    g.actors[1].mind.fixed = Some(crate::game::Temperament::Skittish);
    let rat = g.actors[1].id;
    let claw = of_def(&g.player().body, &GRAB_CLAW)[0];
    let atk = g.player().body.attacks().iter().position(|a| a.source == claw).unwrap();
    for _ in 0..100 {
        if g.actors.len() < 2 || !g.actors[1].rules.grab.held.is_empty() {
            break;
        }
        g.actors[1].pos = (4, 4);
        for p in g.actors[1].body.parts.iter_mut() {
            p.hp = 100;
        }
        g.player_act(Action::Attack { target: rat, attack: atk, aim: None });
    }
    assert!(g.actors.len() == 2 && !g.actors[1].rules.grab.held.is_empty(), "never grabbed");
    assert!(logged(&g, "Your grab claw grabs the rat!"));
    assert!(g.grab_lines(g.player()).iter().any(|l| l == "Holding the rat with your grab claw"));
    let at = g.actors[1].pos;
    for _ in 0..10 {
        g.player_act(Action::Wait);
        if g.actors.len() < 2 || g.actors[1].rules.grab.held.is_empty() {
            break;
        }
        assert_eq!(g.actors[1].pos, at, "a held rat stepped away");
    }
}

#[test]
fn bone_crusher_ignores_one_armour() {
    // The player's claws hit 5 every time; the target crab's carapace has
    // 2 armour (armored + barnacles).
    for (claw, expect) in [(&FIVE_CLAW, 3), (&CRUSH_CLAW, 4)] {
        let mut g = setup(11, |g| body::crab(g.ids()), (4, 4));
        freeze(&mut g, 1);
        let me = crab_with(&mut g, claw);
        g.set_player_body(me);
        let carapace = of_def(&g.actors[1].body, &CRAB_CARAPACE)[0];
        assert_eq!(g.actors[1].body.protection(carapace), 2);
        let src = of_def(&g.player().body, claw)[0];
        let atk = g.player().body.attacks().iter().position(|a| a.source == src).unwrap();
        let crab = g.actors[1].id;
        let mut hit = false;
        for _ in 0..50 {
            let hp = g.actors[1].body.part(carapace).unwrap().hp;
            g.player_act(Action::Attack { target: crab, attack: atk, aim: Some(carapace) });
            let now = g.actors[1].body.part(carapace).unwrap().hp;
            if now < hp {
                assert_eq!(hp - now, expect, "{:?}", g.log);
                hit = true;
                break;
            }
        }
        assert!(hit);
        assert_eq!(logged(&g, "crushes through 1 armour"), expect == 4);
    }
}

#[test]
fn a_sweep_attacks_every_adjacent_creature() {
    let mut g = setup(13, |g| body::rat(g.ids()), (4, 4));
    freeze(&mut g, 1);
    let me = crab_with(&mut g, &SWEEP_CLAW);
    g.set_player_body(me);
    let others = [add_frozen(&mut g, Species::Rat, (4, 3)), add_frozen(&mut g, Species::Rat, (2, 5))];
    let far = add_frozen(&mut g, Species::Rat, (6, 4));
    for _ in 0..40 {
        g.player_act(Action::Move(1, 0));
    }
    assert!(logged(&g, "Your sweep claw sweeps round!"), "{:?}", g.log);
    let foe = |id: u32| g.actor(id).and_then(|a| a.mind.foe);
    assert_eq!(foe(g.actors[1].id), Some(PLAYER_ID));
    for id in others {
        assert_eq!(foe(id), Some(PLAYER_ID), "an adjacent rat was never swept");
    }
    assert_eq!(foe(far), None, "a rat 3 tiles off was swept");
}

#[test]
fn a_creatures_sweep_hits_its_allies_too() {
    let mut g = setup(17, |g| crab_with(g, &SWEEP_CLAW), (4, 4));
    let ally = add_frozen(&mut g, Species::Rat, (5, 4));
    let crab = g.actors[1].id;
    for _ in 0..40 {
        g.player_act(Action::Wait);
        if g.actor(ally).and_then(|a| a.mind.foe) == Some(crab) {
            break;
        }
    }
    assert_eq!(g.actor(ally).and_then(|a| a.mind.foe), Some(crab), "{:?}", g.log);
}

/// A worm next to the player that has swallowed them, frozen.
fn swallowed_player(seed: u64) -> Option<Game> {
    let mut g = setup(seed, worm, (4, 4));
    for _ in 0..30 {
        if g.state != RunState::Playing || g.player().swallowed() {
            break;
        }
        g.player_act(Action::Wait);
    }
    // A seed where the worm's blows before the swallow left the player
    // whole: a sever can take the torso and most of the body with it.
    let whole = g.player().body.parts.iter().any(|p| std::ptr::eq(p.def, &body::HUMAN_TORSO));
    if !g.player().swallowed() || g.state != RunState::Playing || !whole {
        return None;
    }
    freeze(&mut g, 1);
    Some(g)
}

#[test]
fn a_worm_swallows_the_player_who_can_only_attack_its_segment() {
    let mut g = (0..20).find_map(swallowed_player).expect("never swallowed");
    // Digestion can't destroy a part on the way, so each turn's bite of it
    // shows in the player's HP.
    toughen(&mut g);
    let w = g.actors[1].id;
    let gut = of_def(&g.actors[1].body, &WORM_GUT)[0];
    assert!(logged(&g, "The rat swallows you!"), "{:?}", g.log);
    assert!(logged(&g, "SWALLOWED: attack the rat's worm gut to cut free."));
    assert_eq!(g.player().pos, g.actors[1].pos);
    assert!(g.grab_lines(g.player()).contains(&"SWALLOWED: attack the rat's worm gut to cut free".to_string()));
    assert!(g.grab_lines(&g.actors[1]).iter().any(|l| l.starts_with("Has swallowed you")));
    // The map shows the worm on that tile; it is the only thing to attack.
    assert_eq!(g.actor_at(g.player().pos).map(|a| a.id), Some(w));
    assert_eq!(g.seen_adjacent_enemies(), vec![w]);
    assert!(g.may_aim_at(w, gut));
    let head = g.actors[1].body.parts[0].id;
    assert!(!g.may_aim_at(w, head));
    // No stepping out; every bump and aimed attack lands on the gut.
    let others: Vec<(PartId, i32)> =
        g.actors[1].body.parts.iter().filter(|p| p.id != gut).map(|p| (p.id, p.hp)).collect();
    g.actors[1].body.part_mut(gut).unwrap().hp = 500;
    for i in 0..12 {
        if g.state != RunState::Playing {
            break;
        }
        let before = total_hp(&g.player().body);
        if i % 2 == 0 {
            assert!(g.player_act(Action::Move(-1, 0)));
        } else {
            assert!(g.player_act(Action::Attack { target: w, attack: 0, aim: Some(head) }));
        }
        // Digested a little every turn.
        assert!(g.state != RunState::Playing || total_hp(&g.player().body) < before, "{:?}", g.log);
        assert!(g.player().swallowed());
    }
    assert!(g.actors[1].body.part(gut).unwrap().hp < 500, "the gut was never hit: {:?}", g.log);
    for (id, hp) in others {
        assert_eq!(g.actors[1].body.part(id).map(|p| p.hp), Some(hp), "a part other than the gut was hit");
    }
    assert!(logged(&g, "digests your"));
    if g.state == RunState::Playing {
        assert!(!g.player_act(Action::Descend));
    }
}

#[test]
fn cutting_the_segment_lets_the_player_out() {
    let mut g = (0..20).find_map(swallowed_player).expect("never swallowed");
    let gut = of_def(&g.actors[1].body, &WORM_GUT)[0];
    g.actors[1].body.part_mut(gut).unwrap().hp = 1;
    for _ in 0..40 {
        if g.state != RunState::Playing || !g.player().swallowed() {
            break;
        }
        g.player_act(Action::Move(1, 0));
    }
    assert_eq!(g.state, RunState::Playing);
    assert!(!g.player().swallowed());
    assert!(logged(&g, "You are cut free of the rat!"), "{:?}", g.log);
    // Out on a free tile next to the worm.
    let worm_at = g.actors.get(1).map(|a| a.pos);
    if let Some(w) = worm_at {
        assert_ne!(g.player().pos, w);
        assert_eq!(crate::map::distance(g.player().pos, w), 1);
    }
    assert!(g.grab_lines(g.player()).is_empty());
}

#[test]
fn a_swallowed_creature_attacks_only_the_segment_and_comes_out_when_it_goes() {
    // The player is the worm. A seed where it swallows the rat before a
    // bite kills it.
    let (mut g, rat) = find_seed(19..119, |seed| {
        let mut g = setup(seed, |g| body::rat(g.ids()), (4, 4));
        let me = worm(&mut g);
        g.set_player_body(me);
        let rat = g.actors[1].id;
        let bite = 0;
        for _ in 0..60 {
            if g.actor(rat).is_none_or(|a| a.swallowed()) {
                break;
            }
            g.actors[1].body = body::rat(g.ids());
            g.player_act(Action::Attack { target: rat, attack: bite, aim: None });
        }
        g.actor(rat).is_some_and(|a| a.swallowed()).then_some((g, rat))
    });
    let i = g.actors.iter().position(|a| a.id == rat).unwrap();
    assert!(logged(&g, "You swallow the rat!"));
    // Tough enough to outlast a few turns of digestion.
    for p in g.actors[i].body.parts.iter_mut() {
        p.hp = 100;
    }
    assert_eq!(g.actors[i].pos, g.player().pos);
    assert_eq!(g.actor_at(g.player().pos).map(|a| a.id), Some(PLAYER_ID));
    assert!(g.visible_enemies().is_empty());
    // Its bites land only on the player's gut.
    let gut = of_def(&g.player().body, &WORM_GUT)[0];
    // At full HP, so waiting heals nothing the rat's blows before the
    // swallow took.
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = p.max_hp();
    }
    g.actors[0].body.part_mut(gut).unwrap().hp = 100;
    let others: Vec<(PartId, i32)> =
        g.player().body.parts.iter().filter(|p| p.id != gut).map(|p| (p.id, p.hp)).collect();
    for _ in 0..8 {
        if g.actor(rat).is_none() {
            break;
        }
        g.player_act(Action::Wait);
    }
    for (id, hp) in others {
        assert_eq!(g.player().body.part(id).map(|p| p.hp), Some(hp), "the rat hit outside the gut");
    }
    // A rat in a worm gets digested (3 a turn): it may already be dead.
    if g.actor(rat).is_some() {
        // Release when the gut goes.
        g.actors[0].body.destroy(gut);
        g.player_act(Action::Wait);
        let r = g.actor(rat).expect("still alive");
        assert!(!r.swallowed());
        assert_eq!(crate::map::distance(r.pos, g.player().pos), 1);
        assert!(logged(&g, "The rat spills out of you."));
    } else {
        assert!(logged(&g, "digests the rat's"));
    }
}
