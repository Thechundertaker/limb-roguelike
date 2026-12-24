use super::*;
use crate::body::{Part, HUMAN_HEAD, HUMAN_TORSO};
use crate::creatures::{FROST_FUR, MANE, SPIKE_TAIL, SPINNERETS};
use crate::status::Status;
use crate::test_util::{give, human_game, logged, sturdy_east as sturdy};

/// The player's head attack (the headbutt), for "bites".
fn head_attack(g: &Game) -> Attack {
    let head = g.player().body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_HEAD)).unwrap().id;
    g.player().body.attacks().into_iter().find(|a| a.source == head).unwrap()
}

fn graft(g: &mut Game, def: &'static crate::body::PartDef) -> PartId {
    let torso = g.player().body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_TORSO)).unwrap().id;
    let part = Part::new(g.ids().next(), def, LimbPos::Lower);
    g.actors[0].body.add(part, Some(torso))
}

#[test]
fn a_lions_mane_works_only_next_to_it() {
    let mut g = human_game(1);
    let base = g.actor_speed(g.player());
    sturdy(&mut g, Species::Lion, 1);
    assert_eq!(g.accuracy_penalty(g.player()), 1);
    assert_eq!(g.actor_speed(g.player()), base - 5);
    let lines = g.status_lines(g.player());
    assert!(lines.iter().any(|l| l.text == "Distracted (-1 accuracy, lion's mane, while near)"), "{lines:?}");
    g.actors[1].pos = (6, 4);
    assert_eq!(g.accuracy_penalty(g.player()), 0);
    assert_eq!(g.actor_speed(g.player()), base);
    assert!(g.status_lines(g.player()).is_empty());
}

#[test]
fn auras_cut_hit_chance_and_keep_the_strongest() {
    let mut g = human_game(2);
    let id = sturdy(&mut g, Species::GiantFirefly, 1);
    let atk = g.player().body.attacks()[0].clone();
    let with = g.chance(g.player(), &atk, g.actor(id).unwrap(), None);
    assert_eq!(g.accuracy_penalty(g.player()), 2);
    give(&mut g, 0, StatusKind::AccuracyDown, 1, 3);
    assert_eq!(g.accuracy_penalty(g.player()), 2, "the stronger of status and aura");
    g.actors[1].pos = (7, 4);
    g.actors[0].status.list.clear();
    let without = g.chance(g.player(), &atk, g.actor(id).unwrap(), None);
    assert_eq!(with, without - 10);
}

#[test]
fn a_player_with_a_mane_unsettles_enemies() {
    let mut g = human_game(3);
    graft(&mut g, &MANE);
    let id = sturdy(&mut g, Species::Hound, 1);
    let hound = g.actor(id).unwrap();
    assert_eq!(g.accuracy_penalty(hound), 1);
    assert_eq!(g.actor_speed(hound), hound.body.speed() - 5);
    assert!(g.status_lines(hound)[0].text.contains("your mane"));
}

#[test]
fn slowing_lowers_speed_but_not_below_the_floor() {
    let mut g = human_game(4);
    let base = g.player().body.speed();
    give(&mut g, 0, StatusKind::Slow, 50, 3);
    assert_eq!(g.actor_speed(g.player()), base - 50);
    give(&mut g, 0, StatusKind::Slow, 500, 3);
    assert_eq!(g.actor_speed(g.player()), MIN_SPEED);
    assert_eq!(g.status_lines(g.player())[0].text, "Slowed (-500 speed, 3 turns)");
}

#[test]
fn a_spider_webs_you_from_range_then_recharges() {
    let mut g = human_game(5);
    let id = g.place_only_enemy(Species::GiantSpider, (6, 4));
    let mut webbed = false;
    for _ in 0..40 {
        g.actors[0].status.list.clear();
        g.player_act(Action::Wait);
        g.actors[0].pos = (3, 4);
        if let Some(i) = g.index_of(id) {
            g.actors[i].pos = (6, 4);
        }
        if g.player().status.has(StatusKind::Slow) {
            webbed = true;
            break;
        }
    }
    assert!(webbed, "{:?}", g.log);
    assert!(logged(&g, "You are slowed by the giant spider's spinnerets (-50 speed, 3 turns)."), "{:?}", g.log);
    let spider = g.actor(id).unwrap();
    let web = spider.body.parts.iter().find(|p| std::ptr::eq(p.def, &SPINNERETS)).unwrap().id;
    assert_eq!(spider.status.charge(web, 1).0, 0, "the web is recharging");
}

#[test]
fn enemies_close_in_when_out_of_range() {
    let mut g = human_game(6);
    let id = g.place_only_enemy(Species::GiantSpider, (9, 4));
    g.player_act(Action::Wait);
    g.player_act(Action::Wait);
    assert!(distance(g.actor(id).unwrap().pos, (3, 4)) < 6);
    assert!(!g.player().status.has(StatusKind::Slow) || logged(&g, "spinnerets"));
}

#[test]
fn stunned_players_lose_their_turn_and_statuses_run_out() {
    let mut g = human_game(7);
    give(&mut g, 0, StatusKind::Stun, 0, 1);
    g.actors[0].energy = ACT_THRESHOLD;
    g.player_act(Action::Wait);
    assert!(logged(&g, "You are stunned and lose a turn."), "{:?}", g.log);
    assert_eq!(g.player_turns, 1, "the input only passed the stunned turn");
    assert!(logged(&g, "You are no longer stunned."));
    assert!(!g.player().status.has(StatusKind::Stun));
}

/// Floor fuzz (creature batch 3): a creature with many stunning or
/// chilling hits restunned or refroze its target on each of its turns,
/// and the target never acted again. A lost turn now always ends in a
/// turn of the target's own.
#[test]
fn after_a_lost_turn_no_new_stun_or_freeze_until_you_have_acted() {
    let mut g = human_game(9);
    let stun = Inflict::new(StatusKind::Stun, 0, 2);
    assert!(g.inflict(0, stun, "rat", "the club", None));
    assert!(g.loses_turn(0));
    assert!(g.player().status.recovering);
    // Stunned (and still so) after losing a turn: a new stun neither
    // takes nor lengthens the old one, and nor does sleep.
    assert!(!g.inflict(0, Inflict::new(StatusKind::Stun, 0, 5), "rat", "the club", None));
    assert!(!g.inflict(0, Inflict::new(StatusKind::Sleep, 0, 5), "rat", "the spore", None));
    assert_eq!(g.player().status.get(StatusKind::Stun).unwrap().turns, 2);
    // Chills still slow, but can't freeze solid.
    let chill = Inflict::new(StatusKind::Freezing, 2, 2);
    g.inflict(0, chill, "rat", "the frost", None);
    g.inflict(0, chill, "rat", "the frost", None);
    assert_eq!(g.player().status.power(StatusKind::Freezing), FREEZE_POWER - 1);
    // A turn of your own ends it.
    g.actors[0].status.list.clear();
    g.actors[0].energy = ACT_THRESHOLD;
    assert!(g.player_act(Action::Wait));
    assert!(!g.player().status.recovering);
    assert!(g.inflict(0, stun, "rat", "the club", None));
}

#[test]
fn frozen_solid_then_refrozen_only_after_acting() {
    let mut g = human_game(10);
    let id = g.place_only_enemy(Species::Hound, (4, 4));
    let chill = Inflict::new(StatusKind::Freezing, 3, 2);
    assert!(g.inflict(1, chill, "you", "the frost", None));
    assert!(g.loses_turn(1), "frozen solid");
    assert!(g.inflict(1, chill, "you", "the frost", None));
    assert!(g.actor(id).unwrap().status.power(StatusKind::Freezing) < FREEZE_POWER);
    assert!(!g.loses_turn(1), "it gets its next turn");
}

#[test]
fn stunned_enemies_lose_their_turn() {
    let mut g = human_game(8);
    let id = g.place_only_enemy(Species::Hound, (4, 4));
    give(&mut g, 1, StatusKind::Stun, 0, 2);
    let hp: i32 = g.player().body.parts.iter().map(|p| p.hp).sum();
    g.actors[1].energy = 0;
    g.actors[0].energy = 0;
    // Ticks pass until the player's next turn: the hound's turns go.
    g.run_until_player_ready();
    assert!(logged(&g, "The hound is stunned and loses its turn."));
    assert_eq!(g.player().body.parts.iter().map(|p| p.hp).sum::<i32>(), hp);
    assert!(g.actor(id).is_some());
}

#[test]
fn sleepers_wake_when_hit() {
    let mut g = human_game(9);
    let id = sturdy(&mut g, Species::Rat, 1);
    give(&mut g, 1, StatusKind::Sleep, 0, 5);
    let atk = g.player().body.attacks()[0].clone();
    let target = g.actor(id).unwrap().body.parts[1].id;
    g.on_hit_effects(0, 1, &atk, target);
    assert!(!g.actors[1].status.has(StatusKind::Sleep));
    assert!(logged(&g, "The rat wakes up!"));
}

#[test]
fn poison_hurts_each_turn_then_wears_off() {
    let mut g = human_game(10);
    give(&mut g, 0, StatusKind::Poison, 2, 2);
    let hp = |g: &Game| g.player().body.parts.iter().map(|p| p.hp).sum::<i32>();
    let before = hp(&g);
    g.end_turn_effects(PLAYER_ID);
    assert_eq!(hp(&g), before - 2);
    g.end_turn_effects(PLAYER_ID);
    assert_eq!(hp(&g), before - 4);
    assert!(logged(&g, "Poison eats at your"));
    assert!(logged(&g, "You are no longer poisoned."));
    g.end_turn_effects(PLAYER_ID);
    assert_eq!(hp(&g), before - 4);
}

#[test]
fn bleeding_hits_the_wound_and_can_destroy_it() {
    let mut g = human_game(11);
    let id = sturdy(&mut g, Species::Rat, 1);
    let leg = g.actors[1].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
    g.actors[1].body.part_mut(leg).unwrap().hp = 1;
    g.actors[1].status.add(Status {
        kind: StatusKind::Bleed,
        power: 1,
        turns: 3,
        source: "you",
        part: Some(leg),
        fresh: false,
        uses: 0,
    });
    g.end_turn_effects(id);
    assert!(g.actor(id).unwrap().body.part(leg).is_none(), "the bleeding leg is destroyed");
    assert!(logged(&g, "Blood runs from the rat's rat leg (1)."));
}

#[test]
fn toad_poisons_what_bites_it() {
    let mut g = human_game(12);
    sturdy(&mut g, Species::Toad, 1);
    let target = g.actors[1].body.parts[1].id;
    let head = head_attack(&g);
    g.on_hit_effects(0, 1, &head, target);
    assert_eq!(g.player().status.power(StatusKind::Poison), 1);
    assert!(logged(&g, "You are poisoned by the toad's parotoid glands (1 damage a turn, 3 turns)."), "{:?}", g.log);
    // A punch isn't a bite.
    g.actors[0].status.list.clear();
    let punch = g.player().body.attacks().into_iter().find(|a| a.verb == "punch").unwrap();
    g.on_hit_effects(0, 1, &punch, target);
    assert!(!g.player().status.has(StatusKind::Poison));
}

#[test]
fn frost_fur_and_dust_wings_mark_melee_attackers() {
    let mut g = human_game(13);
    sturdy(&mut g, Species::Yeti, 1);
    let punch = g.player().body.attacks().into_iter().find(|a| a.verb == "punch").unwrap();
    let target = g.actors[1].body.parts[1].id;
    g.on_hit_effects(0, 1, &punch, target);
    // Frost fur is Water: Freezing 1 for 3 turns (it was Slow 10).
    let s = g.player().status.get(StatusKind::Freezing).unwrap();
    assert_eq!((s.power, s.turns), (1, 3));
    sturdy(&mut g, Species::GiantMoth, 1);
    g.on_hit_effects(0, 1, &punch, target);
    assert_eq!(g.player().status.power(StatusKind::AccuracyDown), 1);
    // Ranged hits don't touch the fur.
    g.actors[0].status.list.clear();
    let mut thrown = punch.clone();
    thrown.range = Some(RangeDef { min: 1, max: 6, falloff: 0.0 });
    g.on_hit_effects(0, 1, &thrown, target);
    assert!(g.player().status.list.is_empty());
    assert_eq!(ExtraEffect::describe_all(FROST_FUR.extra), "melee attackers: -10 speed, frozen at 3 for 3 turns, downside: -3 affinity for the element that beats your strongest one; that element shuts it down for 3 turns");
}

/// Only Metal parts make wounds bleed now (the mosquito's spit lost
/// its Bleed): the dullahan fist's slash bleeds on the slashed part,
/// 30% of the time.
#[test]
fn dullahan_slashes_bleed_on_the_slashed_part() {
    let mut g = human_game(14);
    sturdy(&mut g, Species::Dullahan, 1);
    let fist = g.actors[1]
        .body
        .parts
        .iter()
        .find(|p| std::ptr::eq(p.def, &crate::creatures::undead_t3::DULLAHAN_HAND))
        .unwrap()
        .id;
    let slash = g.actors[1].body.attacks().into_iter().find(|a| a.source == fist).unwrap();
    let torso = g.player().body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_TORSO)).unwrap().id;
    let mut tries = 0;
    while !g.player().status.has(StatusKind::Bleed) {
        assert!(tries < 100, "a 30% bleed never landed");
        g.on_hit_effects(1, 0, &slash, torso);
        tries += 1;
    }
    let s = g.player().status.get(StatusKind::Bleed).unwrap();
    assert_eq!((s.power, s.turns, s.part), (1, 3, Some(torso)));
    assert!(logged(&g, "You are set bleeding by the dullahan's fist (1 damage a turn, 3 turns)."), "{:?}", g.log);
}

#[test]
fn eyespots_make_some_melee_attacks_hesitate() {
    let mut g = human_game(15);
    sturdy(&mut g, Species::GiantButterfly, 1);
    let punch = g.player().body.attacks()[0].clone();
    let n = (0..400).filter(|_| g.hesitates(0, 1, &punch)).count();
    assert!((40..130).contains(&n), "{n} of 400 hesitated");
    assert!(logged(&g, "You hesitate at the giant butterfly's eyespot wings and lose your attack."));
}

// Every part that bursts, and what its creature lets out: a noise or
// a cloud, never the organ. A census (`[parts.burst_noises]` in
// src/tests/snapshots.txt): a new burst part shows up in its diff, so
// check its noise reads well.
#[test]
fn every_burst_part_lets_out_something_sensible() {
    let noises: String = crate::body::ALL_PARTS
        .iter()
        .filter(|d| d.extra.iter().any(|e| matches!(e, ExtraEffect::Burst(..))))
        .map(|d| format!("{}: {}\n", d.name, burst_noise(d.name)))
        .collect();
    crate::tests::snapshot::snapshot("parts.burst_noises", &noises);
    // In play: the wendigo howls.
    let mut g = human_game(18);
    let id = sturdy(&mut g, Species::Wendigo, 1);
    g.end_turn_effects(id);
    assert!(logged(&g, "The wendigo lets out a howl!"), "{:?}", g.log);
}

#[test]
fn a_mandrake_screams_once() {
    let mut g = human_game(16);
    sturdy(&mut g, Species::Mandrake, 1);
    let punch = g.player().body.attacks()[0].clone();
    let target = g.actors[1].body.parts[1].id;
    g.on_hit_effects(0, 1, &punch, target);
    assert!(g.player().status.has(StatusKind::Stun));
    g.actors[0].status.list.clear();
    g.on_hit_effects(0, 1, &punch, target);
    assert!(!g.player().status.has(StatusKind::Stun), "only the first hit");
}

#[test]
fn a_harpy_shrieks_every_six_turns() {
    let mut g = human_game(17);
    let id = sturdy(&mut g, Species::Harpy, 3);
    g.end_turn_effects(id);
    assert_eq!(g.player().status.power(StatusKind::AccuracyDown), 2);
    assert!(logged(&g, "The harpy lets out a shriek!"));
    g.actors[0].status.list.clear();
    for _ in 0..5 {
        g.end_turn_effects(id);
    }
    assert!(g.player().status.list.is_empty(), "still recharging");
    g.end_turn_effects(id);
    assert!(g.player().status.has(StatusKind::AccuracyDown), "6 turns after the last");
    g.actors[0].status.list.clear();
    g.actors[1].pos = (8, 4);
    for _ in 0..8 {
        g.end_turn_effects(id);
    }
    assert!(g.player().status.list.is_empty(), "out of range");
}

#[test]
fn the_player_fires_a_grafted_spike_tail_three_times_then_waits() {
    let mut g = human_game(18);
    let tail = graft(&mut g, &SPIKE_TAIL);
    let id = sturdy(&mut g, Species::Rat, 3);
    let opt = g.shot_options().into_iter().find(|o| o.shot == Shot::Natural(tail)).expect("spike tail in the T menu");
    assert_eq!(opt.label, "fling (spike tail) (3 left)");
    for _ in 0..3 {
        assert!(g.player_act(Action::Shoot { shot: Shot::Natural(tail), target: id }), "{:?}", g.log);
    }
    let opt = g.shot_options().into_iter().find(|o| o.shot == Shot::Natural(tail)).unwrap();
    assert_eq!(g.shot_chance(&opt.attack, id), Err("Recharging (9 turns).".to_string()));
    assert!(!g.player_act(Action::Shoot { shot: Shot::Natural(tail), target: id }));
    for _ in 0..10 {
        g.player_act(Action::Wait);
    }
    let opt = g.shot_options().into_iter().find(|o| o.shot == Shot::Natural(tail)).unwrap();
    assert!(g.shot_chance(&opt.attack, id).is_ok());
}

#[test]
fn status_only_shots_roll_and_carry_their_status() {
    let mut g = human_game(19);
    let web = graft(&mut g, &SPINNERETS);
    let id = sturdy(&mut g, Species::Rat, 2);
    // Retry across recharges until it lands.
    for _ in 0..30 {
        g.actors[0].status.charges.clear();
        g.fire_natural(0, 1, web).unwrap();
        if g.actors[1].status.has(StatusKind::Slow) {
            break;
        }
    }
    assert!(logged(&g, "The rat is slowed by your spinnerets (-50 speed, 3 turns)."), "{:?}", g.log);
    assert!(logged(&g, "You shoot at the rat with your spinnerets and"));
    assert!(g.actor(id).is_some());
}
