//! Alien parts: how much of one works, that nothing but a graft room's
//! table takes one off, and how it reads (`body::alien`,
//! `game::alien_parts`, `game::alien_language`).

use crate::body::*;
use crate::creatures::alien_parts::*;
use crate::element::Element;
use crate::game::special_rooms::{SpecialKind, SpecialRoom};
use crate::game::{AbilityKind, AbilityMode, Action, Cut, Game, Operation, Source, Species, PLAYER_ID};
use crate::map::{Room, Tile};
use crate::save;
use crate::test_util::{bare_arena, find, graft, human_game, logged, spawn, sturdy, torso};

const ME: (i32, i32) = (3, 4);

fn arena() -> Game {
    let mut g = bare_arena(1, ME);
    g.actors.truncate(1);
    g.inventory.clear();
    g.gear.clear();
    g
}

/// `arena` on an operating table that works.
fn at_table() -> Game {
    let mut g = arena();
    g.map.set(ME.0, ME.1, Tile::Table);
    g.rooms = vec![Room::rect(ME.0 - 1, ME.1 - 1, 3, 3)];
    g.special = vec![SpecialRoom { seen: true, table_ready: true, ..SpecialRoom::empty(0, SpecialKind::GraftRoom) }];
    g
}

/// The player with `def` on them, as they would find it after a turn.
fn wearing(mut g: Game, def: &'static PartDef) -> (Game, PartId) {
    let id = graft(&mut g, 0, def, None);
    g.read_alien_parts();
    (g, id)
}

fn worn(g: &Game, id: PartId) -> &Part {
    g.player().body.part(id).expect("still worn")
}

/// Hurt a part of the player's the way every blow does.
fn hurt(g: &mut Game, idx: usize, id: PartId, n: i32) -> bool {
    let spent = g.actors[idx].body.damage(id, n);
    g.actors[idx].body.refresh_disabled();
    spent
}

// ---- How much works ----

#[test]
fn a_part_works_by_its_wearers_mind() {
    let mut ids = IdGen::default();
    let mut b = human(&mut ids);
    let hull = b.add(Part::new(ids.next(), &SAUCER_HULL, LimbPos::Lower), None);
    // The human's head alone is too dim for tier 4.
    for (intel, tier, redirect) in [(0.0, 1, 0), (5.0, 2, 4), (12.0, 3, 18), (30.0, 4, 35)] {
        let head = b.parts.iter_mut().find(|p| p.category() == Category::Head).unwrap();
        head.def = Box::leak(Box::new(PartDef { intelligence: intel, ..HUMAN_HEAD.clone() }));
        b.refresh_disabled();
        assert_eq!(b.intelligence_tier(), tier);
        let p = b.part(hull).unwrap();
        assert_eq!(p.def.redirect, redirect, "tier {tier}");
        assert_eq!(p.def.extra.contains(&ExtraEffect::Flies(4)), tier >= 3, "flying is all or nothing");
        assert_eq!(p.max_hp(), SAUCER_HULL.max_hp, "HP never scales");
        assert_eq!((p.def.name, p.def.size, p.def.slots), (SAUCER_HULL.name, SAUCER_HULL.size, SAUCER_HULL.slots));
    }
    assert!(std::ptr::eq(b.part(hull).unwrap().def, &SAUCER_HULL), "whole again: the template itself");
}

#[test]
fn an_alien_head_is_a_tier_4_mind_until_it_is_knocked_out() {
    for def in ALIEN_PARTS.iter().filter(|d| d.category == Category::Head) {
        let (mut g, head) = wearing(arena(), def);
        assert_eq!(g.player().body.intelligence_tier(), 4, "{}", def.name);
        assert_eq!(worn(&g, head).def.alien, Some(Share::Full));
        hurt(&mut g, 0, head, 1000);
        assert!(g.player().body.intelligence_tier() < 4, "{}", def.name);
        assert!(worn(&g, head).def.alien < Some(Share::Full));
        g.actors[0].body.heal_all();
        assert_eq!(g.player().body.intelligence_tier(), 4, "healed");
    }
}

#[test]
fn effects_scale_by_what_they_are() {
    use crate::status::{Inflict, StatusKind};
    use ExtraEffect as E;
    let numb = |chance| Inflict::new(StatusKind::Numbed, 0, 3).with_chance(chance);
    for e in [E::HealOnHit(10), E::StrikeInflict(numb(50)), E::Speed(20.0), E::Flies(4), E::Leap(3, 8)] {
        assert_eq!(e.at_share(Share::Nothing), None, "{e:?}");
        assert_eq!(e.at_share(Share::Full), Some(e));
    }
    assert_eq!(E::HealOnHit(10).at_share(Share::Tenth), Some(E::HealOnHit(1)));
    assert_eq!(E::HealOnHit(2).at_share(Share::Tenth), None, "rounds away");
    assert_eq!(E::StrikeInflict(numb(50)).at_share(Share::Half), Some(E::StrikeInflict(numb(25))));
    assert_eq!(E::Grab { damage: 4 }.at_share(Share::Tenth), None);
    assert_eq!(E::Grab { damage: 4 }.at_share(Share::Half), Some(E::Grab { damage: 2 }));
    assert_eq!(E::WhenStill(&E::Regen(4)).at_share(Share::Half), Some(E::WhenStill(&E::Regen(2))));
    assert_eq!(E::Leap(3, 8).at_share(Share::Half), Some(E::Leap(3, 8)));
}

#[test]
fn a_changed_part_keeps_its_share_and_scales_from_the_change() {
    let half = at_share(&SAUCER_HULL, Share::Half);
    assert!(std::ptr::eq(half, at_share(at_share(&SAUCER_HULL, Share::Tenth), Share::Half)), "copies never chain");
    let big = resized(half, 7);
    assert_eq!((big.size, big.alien), (7, Some(Share::Half)));
    assert_eq!(whole_part(big).redirect, SAUCER_HULL.redirect);
    assert!(std::ptr::eq(at_share(&HUMAN_ARM, Share::Tenth), &HUMAN_ARM), "ordinary parts have no share");
}

// ---- Indestructible ----

#[test]
fn no_damage_destroys_one_on_the_player_or_a_creature() {
    let mut g = arena();
    let rat = spawn(&mut g, Species::Rat, (5, 4));
    for idx in [0, rat] {
        let vents = graft(&mut g, idx, &SPORE_VENTS, None);
        for _ in 0..3 {
            assert!(!hurt(&mut g, idx, vents, 500), "never spent");
        }
        let p = g.actors[idx].body.part(vents).unwrap();
        assert_eq!((p.hp, p.disabled, p.works()), (0, true, false));
        g.actors[idx].body.heal(vents);
        g.actors[idx].body.refresh_disabled();
        let p = g.actors[idx].body.part(vents).unwrap();
        assert_eq!((p.hp, p.disabled), (p.max_hp(), false), "a heal brings it back");
    }
}

#[test]
fn an_element_that_mends_a_creatures_part_switches_it_back_on_at_once() {
    let mut g = arena();
    let rat = spawn(&mut g, Species::Rat, (5, 4));
    let vents = graft(&mut g, rat, &SPORE_VENTS, None);
    hurt(&mut g, rat, vents, 500);
    assert!(g.actors[rat].body.part(vents).unwrap().disabled);
    g.elem_mend(rat, vents, Element::Fire, 2, "its spore vents");
    let p = g.actors[rat].body.part(vents).unwrap();
    assert_eq!((p.hp, p.disabled), (2, false));
}

#[test]
fn healing_out_of_turn_switches_a_creatures_part_back_on_at_once() {
    let ways: [fn(&mut Game, usize); 2] =
        [|g, i| g.heal_for_hit(i, 2, "The rat's teeth"), |g, i| _ = g.heal_logged(i, 2, "blood drinker")];
    for heal in ways {
        let mut g = arena();
        let rat = spawn(&mut g, Species::Rat, (5, 4));
        let vents = graft(&mut g, rat, &SPORE_VENTS, None);
        hurt(&mut g, rat, vents, 500);
        heal(&mut g, rat);
        let p = g.actors[rat].body.part(vents).unwrap();
        assert_eq!((p.hp, p.disabled), (2, false), "{:?}", g.log);
    }
}

#[test]
fn a_knocked_out_torso_that_swells_works_again_at_once() {
    let mut g = arena();
    let rat = spawn(&mut g, Species::Rat, (5, 4));
    let hull = graft(&mut g, rat, &SAUCER_HULL, None);
    graft(&mut g, rat, &crate::creatures::humanoids_b3::SPRIGGAN_SWELL, None);
    hurt(&mut g, rat, hull, 500);
    assert!(g.actors[rat].body.part(hull).unwrap().disabled);
    g.tick_swell(rat);
    let p = g.actors[rat].body.part(hull).unwrap();
    assert_eq!((p.hp, p.disabled), (crate::game::hex_and_swell::SWELL_HEAL, false));
}

#[test]
fn a_hit_that_heals_your_disabled_limb_says_so_and_it_works_again() {
    let mut g = arena();
    let arm = find(&g.player().body, &HUMAN_ARM);
    let to_minus_one = worn(&g, arm).hp + 1;
    hurt(&mut g, 0, arm, to_minus_one);
    assert_eq!((worn(&g, arm).hp, worn(&g, arm).disabled), (-1, true));
    g.heal_for_hit(0, 1, "Your fangs");
    assert!(worn(&g, arm).disabled, "still at 0");
    g.heal_for_hit(0, 1, "Your fangs");
    assert!(!worn(&g, arm).disabled);
    assert!(logged(&g, "Your fangs heals you 1 HP."));
    assert!(logged(&g, "works again") || logged(&g, "work again"), "{:?}", g.log);
}

#[test]
fn a_knocked_out_torso_stops_alone_and_what_hangs_from_it_works_on() {
    let (mut g, hull) = wearing(arena(), &SAUCER_HULL);
    let arm = graft(&mut g, 0, &HUMAN_ARM, Some(hull));
    graft(&mut g, 0, &BULB_SKULL, None);
    let before = g.player().body.redirect_part();
    assert_eq!(before.map(|(id, _)| id), Some(hull));
    hurt(&mut g, 0, hull, 1000);
    let own = find(&g.player().body, &HUMAN_TORSO);
    let after = g.player().body.redirect_part();
    assert_eq!(after.map(|(id, _)| id), Some(own), "a dead hull takes no hits for others");
    assert!(worn(&g, arm).works());
    assert!(!worn(&g, hull).works());
}

#[test]
fn a_knocked_out_head_neither_sees_nor_aims() {
    let (mut g, skull) = wearing(arena(), &BULB_SKULL);
    let (sight, aim) = (g.player().body.vision(), g.player().body.head_accuracy());
    hurt(&mut g, 0, skull, 1000);
    assert!(g.player().body.vision() < sight);
    assert!(g.player().body.head_accuracy() < aim);
    assert!(g.player().body.is_alive(), "the human head is left");
}

#[test]
fn you_die_when_no_head_works() {
    let (mut g, skull) = wearing(arena(), &BULB_SKULL);
    let own = find(&g.player().body, &HUMAN_HEAD);
    assert!(!hurt(&mut g, 0, skull, 1000));
    g.test_cut(PLAYER_ID, own, "a rat", Cut::Destroy);
    assert!(!g.player().body.is_alive());

    let (mut g, skull) = wearing(arena(), &BULB_SKULL);
    let own = find(&g.player().body, &HUMAN_HEAD);
    g.test_cut(PLAYER_ID, own, "a rat", Cut::Destroy);
    assert!(g.player().body.is_alive());
    assert!(hurt(&mut g, 0, skull, 1000), "the last head is the end of the body");
    g.test_cut(PLAYER_ID, skull, "a rat", Cut::Destroy);
    assert!(logged(&g, "goes dark") && logged(&g, "You die."));
}

// ---- Nothing but the table takes one off ----

#[test]
fn it_refuses_everything_that_would_remove_or_use_it_up() {
    let (mut g, vents) = wearing(at_table(), &SPORE_VENTS);
    g.mulch = 100_000;
    g.actors[0].body.part_mut(vents).unwrap().acceptance = 1.0;
    let whiskers = Part::grown(g.ids().next(), &CAT_WHISKERS);
    g.inventory.push(whiskers);
    let source = Source::Inventory(0);
    for action in [
        Action::Replace { part: vents, source },
        Action::Operate(Operation::CarefulGraft { part: vents, source }),
        Action::CutOff { part: vents },
        Action::UpgradePart { part: vents },
    ] {
        assert!(!g.player_act(action), "{action:?}");
    }
    assert!(g.offer_refusal(vents).is_some());
    assert!(SPORE_VENTS.upgrade_options().is_empty());
    g.test_cut(PLAYER_ID, vents, "a rat", Cut::Sever);
    assert!(g.player().body.part(vents).is_some());
    assert_eq!(g.inventory.len(), 1);
}

#[test]
fn a_sharp_blow_never_severs_one() {
    use crate::game::alien_parts::sever_chance_on;
    let mut g = arena();
    for (def, severs) in [(&SPORE_VENTS, false), (&CAT_WHISKERS, true)] {
        let id = graft(&mut g, 0, def, None);
        g.actors[0].body.part_mut(id).unwrap().hp = 0;
        assert_eq!(sever_chance_on(&g.player().body, worn(&g, id)) > 0.0, severs, "{}", def.name);
    }
}

#[test]
fn creatures_leave_a_loose_one_lying() {
    let mut g = arena();
    // It takes any other loose head, and grafts what makes it stronger.
    let at = (6, 4);
    let i = spawn(&mut g, Species::Dullahan, at);
    let head = g.actors[i].body.parts.iter().find(|p| p.category() == Category::Head).map(|p| p.id);
    g.actors[i].body.sever(head.expect("a dullahan carries its head"));
    for def in ALIEN_PARTS {
        let p = Part::grown(g.ids().next(), def);
        g.floor.push((at, p));
    }
    for _ in 0..20 {
        g.actors[0].body.heal_all();
        g.player_act(Action::Wait);
    }
    assert_eq!(g.floor.iter().filter(|(_, p)| p.is_alien()).count(), ALIEN_PARTS.len());
    assert!(g.actors.iter().skip(1).all(|a| a.body.parts.iter().all(|p| !p.is_alien())));
}

#[test]
fn a_loose_one_gives_no_mulch_and_is_kept() {
    let mut g = arena();
    let p = Part::grown(g.ids().next(), &SPORE_VENTS);
    g.inventory.push(p);
    let mulch = g.mulch;
    assert!(!g.player_act(Action::MulchPart { source: Source::Inventory(0) }));
    assert_eq!((g.mulch, g.inventory.len()), (mulch, 1));
}

#[test]
fn it_comes_off_whole_with_the_ordinary_part_it_hangs_from() {
    for how in [Cut::Sever, Cut::Destroy] {
        let mut g = arena();
        g.mulch_chance = 100;
        let arm = graft(&mut g, 0, &HUMAN_ARM, None);
        let finger = graft(&mut g, 0, &PROBE_FINGER, Some(arm));
        hurt(&mut g, 0, finger, 1000);
        g.test_cut(PLAYER_ID, arm, "a rat", how);
        let (_, p) = g.floor.iter().find(|(_, p)| p.id == finger).expect("on the floor, not rotten");
        assert!(std::ptr::eq(p.def, &PROBE_FINGER), "nobody wears it, so it is whole");
        assert!(!p.disabled);
    }
}

#[test]
fn a_creatures_dissolve_when_they_come_loose() {
    for how in [Cut::Sever, Cut::Destroy] {
        let mut g = arena();
        g.mulch_chance = 0;
        let ape = spawn(&mut g, Species::Ape, (5, 4));
        let id = g.actors[ape].id;
        let on = torso(&g, ape);
        graft(&mut g, ape, &SPORE_VENTS, Some(on));
        let arm = graft(&mut g, ape, &HUMAN_ARM, Some(on));
        graft(&mut g, ape, &PROBE_FINGER, Some(arm));
        g.test_cut(id, arm, "you", how);
        assert!(g.actors[ape].body.part(arm).is_none());
        g.test_kill(id, "you");
        assert!(g.actors.len() == 1, "the ape is dead");
        assert!(!g.floor.is_empty(), "its own parts drop");
        assert!(g.floor.iter().all(|(_, p)| !p.is_alien()));
    }
}

#[test]
fn the_table_takes_one_off_whole_and_leaves_the_slot() {
    let (mut g, hull) = wearing(at_table(), &SAUCER_HULL);
    let arm = graft(&mut g, 0, &HUMAN_ARM, Some(hull));
    let (holder, slot) = g.player().body.holder_of(hull).unwrap();
    assert!(g.player_act(Action::Operate(Operation::TakeOff { part: hull })), "{:?}", g.log.last());
    assert!(!g.table_here(), "used up");
    let b = &g.player().body;
    assert!(b.part(hull).is_none() && b.part(arm).is_none());
    assert_eq!(b.part(holder).unwrap().slots[slot], None);
    let loose = |id| g.inventory.iter().any(|p| p.id == id) || g.floor.iter().any(|(_, p)| p.id == id);
    assert!(loose(hull) && loose(arm));
}

#[test]
fn the_table_only_takes_alien_parts_and_never_the_last_head() {
    let (mut g, skull) = wearing(at_table(), &BULB_SKULL);
    let own = find(&g.player().body, &HUMAN_HEAD);
    assert!(g.take_off_refusal(own).is_some(), "not alien");
    assert!(g.take_off_refusal(skull).is_none());
    g.test_cut(PLAYER_ID, own, "a rat", Cut::Destroy);
    assert!(g.take_off_refusal(skull).is_some());
    assert!(!g.player_act(Action::Operate(Operation::TakeOff { part: skull })));
    assert!(g.table_here(), "a refusal costs nothing");
}

// ---- How it reads ----

#[test]
fn names_and_effects_are_gibberish_below_tier_4() {
    let (mut g, vents) = wearing(arena(), &SPORE_VENTS);
    let p = worn(&g, vents);
    assert!(!p.is_readable());
    assert_ne!(p.name(), SPORE_VENTS.name);
    assert_eq!(p.name().len(), SPORE_VENTS.name.len());
    assert!(p.tags().is_empty());
    let stats = g.player().body.part_stats(vents);
    let labels: Vec<&str> = stats.iter().map(|s| s.label).collect();
    assert_eq!(labels, ["Size", "Max HP", "Effect"]);

    let skull = graft(&mut g, 0, &BULB_SKULL, None);
    g.read_alien_parts();
    assert_eq!(worn(&g, vents).name(), SPORE_VENTS.name);
    assert_eq!(worn(&g, skull).name(), BULB_SKULL.name);
    assert!(worn(&g, vents).is_readable());

    hurt(&mut g, 0, skull, 1000);
    g.read_alien_parts();
    assert_ne!(worn(&g, vents).name(), SPORE_VENTS.name, "lost with the mind");
}

#[test]
fn a_worn_part_reads_plainer_the_more_it_is_accepted() {
    let (mut g, whip) = wearing(arena(), &WHIP_TENTACLE);
    let loose = Part::grown(g.ids().next(), &WHIP_TENTACLE);
    g.inventory.push(loose);
    let mut plain = Vec::new();
    for accepted in [0.0, 0.3, 0.6, 1.0] {
        g.actors[0].body.part_mut(whip).expect("worn").acceptance = accepted;
        g.read_alien_parts();
        let shown = worn(&g, whip).name().chars().zip(WHIP_TENTACLE.name.chars()).filter(|(a, b)| a == b).count();
        plain.push(shown);
        assert_eq!(worn(&g, whip).is_readable(), accepted == 1.0);
    }
    assert!(plain.is_sorted_by(|a, b| a < b), "{plain:?}");
    assert_eq!(worn(&g, whip).name(), WHIP_TENTACLE.name);
    assert_ne!(g.inventory[0].name(), WHIP_TENTACLE.name, "one in the pack is still strange");
}

#[test]
fn an_unread_parts_attack_gives_nothing_away() {
    let (mut g, whip) = wearing(arena(), &WHIP_TENTACLE);
    let ape = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    let strike = |g: &mut Game| {
        let attacks = g.player().body.attacks();
        let at = attacks.iter().position(|a| a.source == whip).expect("it strikes");
        g.log.clear();
        g.test_bump(0, ape, at, true);
        let shown = g.player().body.attack_text(&attacks[at], "lash 1-3");
        (shown, g.log.concat())
    };
    let (shown, log) = strike(&mut g);
    assert!(!shown.contains("lash") && !shown.contains(['1', '3']), "{shown}");
    assert!(log.starts_with("You ") && !log.contains("lash"), "{log}");
    let hand = g.player().body.attacks().into_iter().find(|a| a.source != whip).expect("a hand");
    assert_eq!(g.player().body.attack_text(&hand, hand.verb), hand.verb, "an ordinary part's is plain");

    graft(&mut g, 0, &BULB_SKULL, None);
    g.read_alien_parts();
    let (shown, log) = strike(&mut g);
    assert!(shown == "lash 1-3" && log.contains("You lash"), "{log}");
}

#[test]
fn an_unread_parts_abilities_give_nothing_away() {
    let mut g = arena();
    // Below tier 3 the whip can't grab at all.
    let head = g.actors[0].body.parts.iter_mut().find(|p| p.category() == Category::Head).expect("a head");
    head.def = Box::leak(Box::new(PartDef { intelligence: 15.0, ..HUMAN_HEAD.clone() }));
    let whip = graft(&mut g, 0, &WHIP_TENTACLE, None);
    g.actors[0].body.refresh_disabled();
    g.read_alien_parts();
    let texts = |g: &Game| [g.abilities_line(), g.part_ability_text(worn(g, whip), false).expect("it grabs")];
    assert!(texts(&g).iter().all(|t| !t.contains("grab")), "{:?}", texts(&g));
    g.set_ability_mode(WHIP_TENTACLE.name, AbilityKind::Grab, AbilityMode::Key(1));
    g.player_act(Action::Ability { part: WHIP_TENTACLE.name, kind: AbilityKind::Grab });
    let line = g.log.last().expect("a line");
    assert!(line.contains("is ready to") && !line.contains("whip") && !line.contains("grab"), "{line}");

    graft(&mut g, 0, &BULB_SKULL, None);
    g.read_alien_parts();
    assert!(texts(&g).iter().all(|t| t.contains("grab")), "{:?}", texts(&g));
}

#[test]
fn a_loose_part_is_read_as_soon_as_it_is_seen() {
    let mut g = human_game(3);
    let p = Part::grown(g.ids().next(), &GREY_TRUNK);
    let at = g.player().pos;
    g.floor.push((at, p));
    assert!(g.player_act(Action::Wait));
    let (_, p) = g.known_parts().into_iter().find(|(_, p)| p.is_alien()).expect("in view");
    assert!(p.read_as.is_some());
    assert_ne!(p.name(), GREY_TRUNK.name);
}

// ---- Data and saves ----

#[test]
fn a_saved_run_keeps_its_alien_parts() {
    let (mut g, vents) = wearing(human_game(3), &SPORE_VENTS);
    g.actors[0].body.part_mut(vents).unwrap().def = resized(worn(&g, vents).def, 3);
    let loose = Part::grown(g.ids().next(), &BULB_SKULL);
    g.inventory.push(loose);
    g.read_alien_parts();
    let back = save::decode(&save::encode(&g).expect("saves")).expect("loads");
    let (old, new) = (worn(&g, vents), worn(&back, vents));
    assert!(std::ptr::eq(old.def, new.def));
    assert_eq!((new.name(), new.def.size, new.is_alien()), (old.name(), 3, true));
    assert_eq!(back.inventory.last().unwrap().name(), g.inventory.last().unwrap().name());
}

#[test]
fn alien_parts_are_in_no_list_and_never_let_go() {
    for def in ALIEN_PARTS {
        assert_eq!(def.alien, Some(Share::Full), "{}", def.name);
        assert!(!ALL_PARTS.iter().any(|d| d.name == def.name), "{} is an ordinary part's name", def.name);
        assert_eq!(ALIEN_PARTS.iter().filter(|d| d.name == def.name).count(), 1);
        assert!(def.category != Category::Head || def.intelligence >= INTELLIGENCE_TIER_4, "{}", def.name);
        // Each takes the part off the body, or keeps a headless one alive.
        for e in def.extra {
            let bad = matches!(
                e,
                ExtraEffect::Hollow
                    | ExtraEffect::Decoy
                    | ExtraEffect::OneShot
                    | ExtraEffect::Seal
                    | ExtraEffect::AshHeart
                    | ExtraEffect::WeakSpot
            );
            assert!(!bad, "{}: {e:?}", def.name);
        }
    }
    assert!(ALL_PARTS.iter().all(|d| d.alien.is_none()));
}
