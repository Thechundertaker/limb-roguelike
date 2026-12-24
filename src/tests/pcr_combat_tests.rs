//! Player use of combat rules (src/game/player_combat.rs): grab, swallow,
//! one-shot, sweep, burst, cocoon on Disabled / Automatic / a key, the
//! swallow fix for everyone, boulder hurl reload and bone knit on the
//! player.

use crate::body::{self, Body, Category, LimbPos, Part, PartDef, PartId, CRAB_CLAW, HUMAN_LEG};
use crate::creatures::arthropods_b2::RAPTOR_GRIP;
use crate::creatures::bugs::{BARBED_STINGER, SILK_GLAND};
use crate::creatures::dinos_b::THAGOMIZER;
use crate::creatures::humanoids_b2::BOULDER_HURL;
use crate::creatures::serpents_b2::{sandworm, SANDWORM_GULLET};
use crate::creatures::undead_b2::KNITTING_MARROW;
use crate::creatures::ROARING_LARYNX;
use crate::game::{AbilityKind, AbilityMode, Action, Cut, Game, RunState, Shot, Species, Temperament, PLAYER_ID};
use crate::items::{self, Gear};
use crate::test_util::{all_of, bare_arena, graft, index, logged, sturdy, toughen};

/// A human player at (20, 7) in the big room, nothing else there.
fn arena() -> Game {
    bare_arena(7, (20, 7))
}

/// The player's body is `body`, made tough.
fn become_(g: &mut Game, body: Body) {
    g.set_player_body(body);
    toughen(g);
}

/// A crab whose claws seize and grab (raptor grips).
fn grabbing_crab(g: &mut Game) -> Body {
    let mut b = body::crab(g.ids());
    for id in all_of(&b, &CRAB_CLAW) {
        b.part_mut(id).unwrap().def = &RAPTOR_GRIP;
    }
    b
}

/// The index of the player's attack made by a part of `def`.
fn attack_of(g: &Game, def: &'static PartDef) -> usize {
    let body = &g.player().body;
    body.attacks().iter().position(|a| body.part(a.source).is_some_and(|p| std::ptr::eq(p.def, def))).expect("attack")
}

/// Attack the creature with id `target` with attack `attack` up to `n`
/// times, until `done`.
fn attack_until(g: &mut Game, target: u32, attack: usize, n: usize, done: impl Fn(&Game) -> bool) {
    for _ in 0..n {
        if done(g) || g.state != RunState::Playing {
            return;
        }
        assert!(g.player_act(Action::Attack { target, attack, aim: None }), "{:?}", g.log);
    }
}

fn held_by_me(g: &Game, id: u32) -> bool {
    g.actor(id).is_some_and(|a| a.rules.grab.held.iter().any(|gr| gr.by == PLAYER_ID))
}

fn swallowed_by_me(g: &Game, id: u32) -> bool {
    g.actor(id).is_some_and(|a| a.rules.grab.swallowed.as_ref().is_some_and(|gr| gr.by == PLAYER_ID))
}

/// A crab player with a tough, frozen rat to the east. Returns the rat's id.
fn crab_and_rat(mode: AbilityMode) -> (Game, u32) {
    let mut g = arena();
    let b = grabbing_crab(&mut g);
    become_(&mut g, b);
    let rat = sturdy(&mut g, Species::Rat, (21, 7));
    let id = g.actors[rat].id;
    assert!(g.set_ability_mode(RAPTOR_GRIP.name, AbilityKind::Grab, mode));
    (g, id)
}

// ---- Grab ----

#[test]
fn grab_on_automatic_holds_and_the_sidebar_says_so() {
    let (mut g, rat) = crab_and_rat(AbilityMode::Auto);
    let atk = attack_of(&g, &RAPTOR_GRIP);
    attack_until(&mut g, rat, atk, 40, |g| held_by_me(g, rat));
    assert!(held_by_me(&g, rat), "{:?}", g.log);
    assert!(logged(&g, "Your raptor grip grabs the rat!"));
    assert_eq!(g.player_holding_line().as_deref(), Some("Holding: rat (your raptor grip)"));
    assert!(g.combat_warning_lines().contains(&"Holding: rat (your raptor grip)".to_string()));
    // Stepping away lets go, with a log line.
    assert!(g.player_act(Action::Move(-1, 0)));
    assert!(!held_by_me(&g, rat));
    assert!(logged(&g, "Your raptor grip no longer holds the rat."), "{:?}", g.log);
    assert_eq!(g.player_holding_line(), None);
}

#[test]
fn grab_disabled_never_holds() {
    let (mut g, rat) = crab_and_rat(AbilityMode::Off);
    let atk = attack_of(&g, &RAPTOR_GRIP);
    attack_until(&mut g, rat, atk, 30, |_| false);
    assert!(logged(&g, "You seize"), "{:?}", g.log);
    assert!(!held_by_me(&g, rat));
}

#[test]
fn grab_on_a_key_holds_only_once_armed_and_the_key_lets_go() {
    let (mut g, rat) = crab_and_rat(AbilityMode::Key(3));
    let atk = attack_of(&g, &RAPTOR_GRIP);
    attack_until(&mut g, rat, atk, 20, |_| false);
    assert!(logged(&g, "You seize"));
    assert!(!held_by_me(&g, rat), "grabbed without being armed");
    let key = Action::Ability { part: RAPTOR_GRIP.name, kind: AbilityKind::Grab };
    assert!(g.player_act(key));
    assert!(g.ability_armed(RAPTOR_GRIP.name, AbilityKind::Grab));
    attack_until(&mut g, rat, atk, 40, |g| held_by_me(g, rat));
    assert!(held_by_me(&g, rat));
    assert!(!g.ability_armed(RAPTOR_GRIP.name, AbilityKind::Grab), "the latch clears once it grabs");
    // Pressing the key while holding lets go.
    assert!(g.player_act(key));
    assert!(!held_by_me(&g, rat));
    assert!(logged(&g, "You let go of the rat."), "{:?}", g.log);
    assert!(!g.ability_armed(RAPTOR_GRIP.name, AbilityKind::Grab));
}

// ---- Swallow ----

/// A human player with a sandworm gullet on the torso.
fn gullet_human(g: &mut Game) {
    let b = body::human(g.ids());
    become_(g, b);
    graft(g, 0, &SANDWORM_GULLET, None);
}

#[test]
fn a_headbutt_never_swallows() {
    let mut g = arena();
    gullet_human(&mut g);
    let rat = sturdy(&mut g, Species::Rat, (21, 7));
    let id = g.actors[rat].id;
    let headbutt = {
        let body = &g.player().body;
        body.attacks().iter().position(|a| body.part(a.source).is_some_and(|p| p.category() == Category::Head)).unwrap()
    };
    attack_until(&mut g, id, headbutt, 30, |_| false);
    assert!(logged(&g, "headbutt"), "{:?}", g.log);
    assert!(!swallowed_by_me(&g, id));
}

/// A sandworm player at (20, 7).
fn worm_player() -> Game {
    let mut g = arena();
    let b = sandworm(g.ids());
    become_(&mut g, b);
    assert_eq!(g.player().body.size_class(), 5);
    g
}

#[test]
fn a_bite_swallows_one_small_creature_at_a_time() {
    let mut g = worm_player();
    let a = sturdy(&mut g, Species::Rat, (21, 7));
    let a = g.actors[a].id;
    let b = sturdy(&mut g, Species::Rat, (19, 7));
    let b = g.actors[b].id;
    attack_until(&mut g, a, 0, 40, |g| swallowed_by_me(g, a));
    assert!(swallowed_by_me(&g, a), "{:?}", g.log);
    assert!(logged(&g, "You swallow the rat!"));
    assert_eq!(g.player_holding_line().as_deref(), Some("In your gullet: rat (4/turn)"));
    for _ in 0..30 {
        if g.actor(b).is_none() {
            break;
        }
        g.player_act(Action::Attack { target: b, attack: 0, aim: None });
        assert!(!swallowed_by_me(&g, b), "a second one swallowed");
    }
}

#[test]
fn prey_must_be_a_size_class_smaller() {
    // A size-3 swallower (a human with a gullet and a biting head) can't
    // swallow a size-3 creature.
    let mut g = arena();
    gullet_human(&mut g);
    let head = g.player().body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    let me = g.player().body.size_class();
    let big = sturdy(&mut g, Species::Rat, (21, 7));
    let id = g.actors[big].id;
    // Make the rat as big as the player.
    let mut human = body::human(g.ids());
    for p in human.parts.iter_mut() {
        p.hp = 100_000;
    }
    g.actors[big].body = human;
    assert_eq!(g.actors[big].body.size_class(), me);
    // Swap the player's head for a sandworm maw (a sharp bite).
    g.actors[0].body.part_mut(head).unwrap().def = &crate::creatures::serpents_b2::SANDWORM_MAW;
    let bite = g.player().body.attacks().iter().position(|a| a.source == head).unwrap();
    attack_until(&mut g, id, bite, 30, |_| false);
    assert!(logged(&g, "You bite"), "{:?}", g.log);
    assert!(!swallowed_by_me(&g, id));
}

#[test]
fn a_creature_swallows_only_smaller_prey_with_a_bite() {
    // A hound with a gullet: a size class no smaller than the player's
    // human means no swallow, however often it bites.
    let mut g = arena();
    toughen(&mut g);
    let w = sturdy(&mut g, Species::Hound, (21, 7));
    let p = Part::new(g.ids().next(), &SANDWORM_GULLET, LimbPos::Lower);
    let torso = g.actors[w].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    g.actors[w].body.add(p, Some(torso));
    assert!(g.actors[w].body.size_class() <= g.player().body.size_class());
    g.actors[w].energy = 0;
    g.actors[w].mind.fixed = Some(Temperament::Aggressive);
    for _ in 0..30 {
        g.player_act(Action::Wait);
    }
    assert!(logged(&g, "The hound bites"), "{:?}", g.log);
    assert!(!g.player().swallowed());
    // A sandworm swallows the player, and only the one.
    let mut g = arena();
    toughen(&mut g);
    let w = sturdy(&mut g, Species::Rat, (21, 7));
    let worm = sandworm(g.ids());
    g.actors[w].body = worm;
    crate::test_util::tough(&mut g, w);
    let rat = sturdy(&mut g, Species::Rat, (22, 7));
    let rat = g.actors[rat].id;
    g.actors[w].energy = 0;
    g.actors[w].mind.fixed = Some(Temperament::Aggressive);
    for _ in 0..40 {
        if g.player().swallowed() {
            break;
        }
        g.player_act(Action::Wait);
    }
    assert!(g.player().swallowed(), "{:?}", g.log);
    assert!(g.actor(rat).is_some_and(|r| !r.swallowed()));
}

#[test]
fn swallow_on_a_key_waits_for_the_key_and_the_key_spits_out() {
    let mut g = worm_player();
    let a = sturdy(&mut g, Species::Rat, (21, 7));
    let a = g.actors[a].id;
    assert!(g.set_ability_mode(SANDWORM_GULLET.name, AbilityKind::Swallow, AbilityMode::Key(2)));
    attack_until(&mut g, a, 0, 15, |_| false);
    assert!(logged(&g, "You bite"));
    assert!(!swallowed_by_me(&g, a));
    let key = Action::Ability { part: SANDWORM_GULLET.name, kind: AbilityKind::Swallow };
    assert!(g.player_act(key));
    attack_until(&mut g, a, 0, 40, |g| swallowed_by_me(g, a));
    assert!(swallowed_by_me(&g, a));
    assert!(!g.ability_armed(SANDWORM_GULLET.name, AbilityKind::Swallow));
    assert!(g.player_act(key));
    assert!(!swallowed_by_me(&g, a));
    assert!(logged(&g, "You spit out the rat."), "{:?}", g.log);
    // Disabled: never.
    assert!(g.set_ability_mode(SANDWORM_GULLET.name, AbilityKind::Swallow, AbilityMode::Off));
    if g.actor(a).is_some() {
        attack_until(&mut g, a, 0, 20, |_| false);
        assert!(!swallowed_by_me(&g, a));
    }
}

// ---- One-shot ----

#[test]
fn a_keyed_one_shot_joins_only_the_bump_after_arming() {
    let mut g = arena();
    toughen(&mut g);
    let sting = graft(&mut g, 0, &BARBED_STINGER, None);
    let rat = sturdy(&mut g, Species::Rat, (21, 7));
    let id = g.actors[rat].id;
    let stings = |g: &Game| {
        let all = g.player().body.attacks();
        g.bump_attacks(g.player(), g.actor(id).unwrap()).iter().any(|i| all[*i].source == sting)
    };
    // Automatic: as before, it joins every bump.
    assert!(stings(&g));
    assert!(g.set_ability_mode(BARBED_STINGER.name, AbilityKind::OneShot, AbilityMode::Off));
    assert!(!stings(&g));
    assert!(g.set_ability_mode(BARBED_STINGER.name, AbilityKind::OneShot, AbilityMode::Key(4)));
    assert!(!stings(&g));
    assert!(g.player_act(Action::Move(1, 0)));
    assert!(g.player().body.part(sting).is_some(), "it stayed out of the bump");
    assert!(g.player_act(Action::Ability { part: BARBED_STINGER.name, kind: AbilityKind::OneShot }));
    assert!(stings(&g));
    assert!(g.player_act(Action::Move(1, 0)));
    assert!(!g.ability_armed(BARBED_STINGER.name, AbilityKind::OneShot), "spent with the bump");
    assert!(logged(&g, "sting"), "{:?}", g.log);
}

// ---- Sweep ----

#[test]
fn the_players_sweep_spares_allies_and_can_be_turned_off() {
    let mut g = arena();
    toughen(&mut g);
    graft(&mut g, 0, &THAGOMIZER, None);
    let foe = sturdy(&mut g, Species::Rat, (21, 7));
    let foe = g.actors[foe].id;
    let ally = sturdy(&mut g, Species::Rat, (20, 6));
    g.actors[ally].rules.b2.parent = Some(PLAYER_ID);
    let ally = g.actors[ally].id;
    let other = sturdy(&mut g, Species::Rat, (20, 8));
    let other = g.actors[other].id;
    let hp = |g: &Game, id: u32| g.actor(id).unwrap().body.parts.iter().map(|p| p.hp).sum::<i32>();
    let tail = attack_of(&g, &THAGOMIZER);
    let (ally_hp, other_hp) = (hp(&g, ally), hp(&g, other));
    attack_until(&mut g, foe, tail, 30, |g| hp(g, other) < other_hp);
    assert!(logged(&g, "sweeps round!"), "{:?}", g.log);
    assert!(hp(&g, other) < other_hp, "the sweep never hit the other rat");
    assert_eq!(hp(&g, ally), ally_hp, "the sweep hit an ally");
    // Disabled: only the target.
    assert!(g.set_ability_mode(THAGOMIZER.name, AbilityKind::Sweep, AbilityMode::Off));
    g.log.clear();
    let other_hp = hp(&g, other);
    attack_until(&mut g, foe, tail, 20, |_| false);
    assert!(!logged(&g, "sweeps round!"));
    assert_eq!(hp(&g, other), other_hp);
    assert_eq!(hp(&g, ally), ally_hp);
}

// ---- Burst ----

fn roaring_player() -> (Game, u32) {
    let mut g = arena();
    toughen(&mut g);
    graft(&mut g, 0, &ROARING_LARYNX, None);
    let rat = sturdy(&mut g, Species::Rat, (22, 7));
    let id = g.actors[rat].id;
    (g, id)
}

#[test]
fn burst_off_stays_charged_and_a_key_fires_it_now() {
    let (mut g, rat) = roaring_player();
    assert!(g.set_ability_mode(ROARING_LARYNX.name, AbilityKind::Burst, AbilityMode::Off));
    for _ in 0..3 {
        assert!(g.player_act(Action::Wait));
    }
    assert!(!logged(&g, "You let out"), "{:?}", g.log);
    assert!(g.set_ability_mode(ROARING_LARYNX.name, AbilityKind::Burst, AbilityMode::Key(5)));
    assert!(g.player_act(Action::Wait));
    assert!(!logged(&g, "You let out"));
    let row = g.ability_rows().into_iter().find(|r| r.kind == AbilityKind::Burst).unwrap();
    assert_eq!(g.ability_blocked(&row), None);
    let turns = g.player_turns;
    assert!(g.player_act(Action::Ability { part: ROARING_LARYNX.name, kind: AbilityKind::Burst }));
    assert!(logged(&g, "You let out"), "{:?}", g.log);
    assert_eq!(g.player_turns, turns, "a burst is free");
    assert!(g.actor(rat).unwrap().status.list.iter().any(|s| s.kind == crate::status::StatusKind::Frightened));
    assert!(g.ability_wait(&row).is_some());
    assert!(g.ability_blocked(&row).unwrap().starts_with("recharging"));
    assert!(!g.player_act(Action::Ability { part: ROARING_LARYNX.name, kind: AbilityKind::Burst }));
}

#[test]
fn a_keyed_burst_needs_an_enemy_in_range() {
    let (mut g, rat) = roaring_player();
    let i = index(&g, rat);
    g.actors[i].pos = (30, 7);
    assert!(g.set_ability_mode(ROARING_LARYNX.name, AbilityKind::Burst, AbilityMode::Key(5)));
    let row = g.ability_rows().into_iter().find(|r| r.kind == AbilityKind::Burst).unwrap();
    assert_eq!(g.ability_blocked(&row).as_deref(), Some("no enemy in range"));
    assert!(!g.player_act(Action::Ability { part: ROARING_LARYNX.name, kind: AbilityKind::Burst }));
}

// ---- Cocoon ----

fn hurt(g: &mut Game) {
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = (p.max_hp() / 5).max(1);
    }
}

#[test]
fn cocoon_off_never_spins_and_a_key_spins_when_hurt() {
    let mut g = arena();
    graft(&mut g, 0, &SILK_GLAND, None);
    g.sync_abilities();
    assert!(g.combat_warning_lines().contains(&"cocoon below 33% HP".to_string()));
    assert!(g.set_ability_mode(SILK_GLAND.name, AbilityKind::Cocoon, AbilityMode::Off));
    assert!(!g.combat_warning_lines().iter().any(|l| l.starts_with("cocoon")));
    hurt(&mut g);
    assert!(g.player_act(Action::Wait));
    assert!(!g.player().reactive.cocoon_spun, "{:?}", g.log);
    assert!(g.set_ability_mode(SILK_GLAND.name, AbilityKind::Cocoon, AbilityMode::Key(6)));
    assert!(g.player_act(Action::Wait));
    assert!(!g.player().reactive.cocoon_spun);
    assert!(g.player_act(Action::Ability { part: SILK_GLAND.name, kind: AbilityKind::Cocoon }));
    assert!(g.player().reactive.cocoon_spun);
    assert!(logged(&g, "You spin a cocoon (silk gland)"), "{:?}", g.log);
}

#[test]
fn a_keyed_cocoon_needs_the_player_hurt() {
    let mut g = arena();
    graft(&mut g, 0, &SILK_GLAND, None);
    assert!(g.set_ability_mode(SILK_GLAND.name, AbilityKind::Cocoon, AbilityMode::Key(6)));
    let row = g.ability_rows().into_iter().find(|r| r.kind == AbilityKind::Cocoon).unwrap();
    assert_eq!(g.ability_blocked(&row).as_deref(), Some("not hurt enough"));
    assert!(!g.player_act(Action::Ability { part: SILK_GLAND.name, kind: AbilityKind::Cocoon }));
    // Automatic: forced below the threshold, as before.
    assert!(g.set_ability_mode(SILK_GLAND.name, AbilityKind::Cocoon, AbilityMode::Auto));
    hurt(&mut g);
    assert!(g.player_act(Action::Wait));
    assert!(g.player().reactive.cocoon_spun);
}

// ---- Boulder hurl ----

#[test]
fn a_carried_rock_fires_a_recharging_boulder_hurl() {
    let mut g = arena();
    toughen(&mut g);
    let hurl = graft(&mut g, 0, &BOULDER_HURL, None);
    let rat = sturdy(&mut g, Species::Rat, (23, 7));
    let id = g.actors[rat].id;
    g.update_fov();
    let shoot = Action::Shoot { shot: Shot::Natural(hurl), target: id };
    assert!(g.player_act(shoot), "{:?}", g.log);
    assert!(!g.player_act(shoot), "recharging, no rock");
    assert!(logged(&g, "Recharging"));
    let rock = Gear::new(g.ids().next(), &items::ROCK);
    g.gear.push(rock);
    assert!(g.player_act(shoot), "{:?}", g.log);
    assert!(logged(&g, "You hurl a rock."));
    assert!(!g.gear.iter().any(|x| std::ptr::eq(x.def, &items::ROCK)), "the rock is spent");
    assert!(!g.player_act(shoot));
}

// ---- Bone knit ----

#[test]
fn the_players_cut_leg_crawls_back_and_knits_on() {
    let mut g = arena();
    toughen(&mut g);
    graft(&mut g, 0, &KNITTING_MARROW, None);
    let legs = |g: &Game| all_of(&g.player().body, &HUMAN_LEG);
    let leg: PartId = legs(&g)[0];
    let n = legs(&g).len();
    let parts = g.player().body.parts.len();
    g.test_cut(PLAYER_ID, leg, "test", Cut::Sever);
    assert_eq!(legs(&g).len(), n - 1);
    // The leg and the foot on it.
    assert_eq!(g.rules.b2.crawling.len(), 2, "{:?}", g.log);
    let at = g.floor.iter().find(|(_, p)| p.id == leg).unwrap().0;
    assert!(g.crawling_part_notes(at)[0].contains("crawling back to you"), "{:?}", g.crawling_part_notes(at));
    for _ in 0..10 {
        if g.player().body.parts.len() == parts {
            break;
        }
        assert!(g.player_act(Action::Wait));
    }
    assert_eq!(legs(&g).len(), n, "{:?}", g.log);
    assert_eq!(g.player().body.parts.len(), parts, "the foot comes back too");
    assert!(logged(&g, "crawls back and knits onto you!"), "{:?}", g.log);
}

// ---- Hover notes ----

#[test]
fn dullahan_hand_and_moult_notes_on_the_players_parts() {
    use crate::creatures::arthropods_b2::MOULTING_SHELL;
    use crate::creatures::undead_t3::DULLAHAN_HEAD_HAND;
    let mut ids = body::IdGen::default();
    let hand = Part::new(ids.next(), &DULLAHAN_HEAD_HAND, LimbPos::Upper);
    let stats = Game::player_part_stats(&hand, hand.stats());
    assert!(stats.iter().any(|s| s.value == "half the hits on it go to your dullahan head"));
    let shell = Part::new(ids.next(), &MOULTING_SHELL, LimbPos::Lower);
    let stats = Game::player_part_stats(&shell, shell.stats());
    assert!(stats.iter().any(|s| s.label == "Effect" && s.value.ends_with("(natural limbs only)")), "{stats:?}");
}
