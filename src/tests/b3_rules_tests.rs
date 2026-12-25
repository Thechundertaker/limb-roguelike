//! Creature batch 3, the shared rules (src/game/grips_and_rising.rs): sticky hide,
//! snatch, telekinesis, rise again, element-fed, hollow, the
//! random-element species and where the rules sit in mutation and prices.
//! The roster rows that carry these rules come from the category
//! builders, so these tests put test-only parts on existing species.

use crate::body::{self, Body, Category, ExtraEffect, IdGen, LimbPos, Part, PartDef, PartId, BLANK};
use crate::creatures::points::{body_points, pt_once_per_body, ONCE_PER_BODY_BONUS};
use crate::element::Element;
use crate::game::grips_and_rising::{self, FlungItem, POLTERGEIST_MOVE_PENALTY, RISE_TURNS};
use crate::game::{Action, Game, Shot, Species, Temperament};
use crate::map::distance;
use crate::mutate::{self, finish_handmade_kind, History};
use crate::rng::Rng;
use crate::status::{Inflict, StatusKind};
use crate::test_util::{give, graft, heads, human_game, index, logged, loose, sturdy, torso, toughen};

const fn rl3_extra(name: &'static str, effects: &'static [ExtraEffect]) -> PartDef {
    PartDef { name, category: Category::Extra, max_hp: 6, size: 1, extra: effects, point_bonus: 0.5, ..BLANK }
}

static HIDE_STUCK: PartDef = rl3_extra("rl3 glue hide", &[ExtraEffect::StickyHide(0)]);
static HIDE_LOOSE: PartDef = rl3_extra("rl3 slick hide", &[ExtraEffect::StickyHide(100)]);
static TALON: PartDef = rl3_extra("rl3 talon", &[ExtraEffect::Snatch(3)]);
static SMALL_TALON: PartDef = rl3_extra("rl3 small talon", &[ExtraEffect::Snatch(1)]);
static TK: PartDef = rl3_extra("rl3 mind", &[ExtraEffect::Telekinesis(4)]);
static RISE: PartDef = rl3_extra("rl3 heart", &[ExtraEffect::RiseAgain(1)]);
static FED: PartDef = rl3_extra("rl3 core", &[ExtraEffect::ElementFed]);
static HOLLOW: PartDef = rl3_extra("rl3 shell", &[ExtraEffect::Hollow]);
static TK_AND_RISE: PartDef = rl3_extra("rl3 odd", &[ExtraEffect::Telekinesis(2), ExtraEffect::RiseAgain(1)]);
/// A head whose only attack is telekinesis (a poltergeist).
static TK_HEAD: PartDef = PartDef {
    name: "rl3 wisp",
    category: Category::Head,
    max_hp: 30,
    size: 1,
    vision: 8,
    accuracy: 3.0,
    extra: &[ExtraEffect::Telekinesis(4)],
    ..BLANK
};

/// Index into `Body::attacks()` of the player's attack from `source`.
fn attack_from(g: &Game, source: PartId) -> usize {
    g.actors[0].body.attacks().iter().position(|a| a.source == source).expect("an attack from that part")
}

fn hand(g: &Game) -> PartId {
    g.actors[0].body.hands()[0]
}

// ---- Sticky hide ----

/// A human at (3, 4) and a sturdy rat next to it wearing `hide`. Returns
/// the game and the rat's index.
fn sticky_rat(seed: u64, hide: &'static PartDef) -> (Game, usize) {
    let mut g = human_game(seed);
    toughen(&mut g);
    let r = sturdy(&mut g, Species::Rat, (4, 4));
    let head = g.actors[r].body.parts[0].id;
    graft(&mut g, r, hide, Some(head));
    g.log.clear();
    (g, r)
}

#[test]
fn a_fist_that_hits_a_sticky_hide_sticks_and_holds_you() {
    let mut stuck = false;
    for seed in 0..60 {
        let (mut g, r) = sticky_rat(seed, &HIDE_STUCK);
        let rat = g.actors[r].id;
        let atk = attack_from(&g, hand(&g));
        assert!(g.player_act(Action::Attack { target: rat, attack: atk, aim: None }));
        if !logged(&g, "sticks to the rat's rl3 glue hide!") {
            continue;
        }
        assert!(g.actors[0].rules.grab.held.iter().any(|h| h.by == rat), "{:?}", g.log);
        // Held: no stepping away (0% a turn to pull free).
        g.log.clear();
        assert!(!g.player_act(Action::Move(-1, 0)));
        assert_eq!(g.actors[0].pos, (3, 4));
        assert!(
            g.grab_lines(&g.actors[0]).iter().any(|l| l.contains("rl3 glue hide (0% a turn")),
            "{:?}",
            g.grab_lines(&g.actors[0])
        );
        stuck = true;
        break;
    }
    assert!(stuck, "no hit landed in 60 seeds");
}

#[test]
fn a_sticky_hide_lets_go_at_its_own_chance() {
    for seed in 0..60 {
        let (mut g, r) = sticky_rat(seed, &HIDE_LOOSE);
        let rat = g.actors[r].id;
        assert!(g.player_act(Action::Move(1, 0)), "bump");
        if logged(&g, "sticks to the rat's rl3 slick hide!") {
            assert!(logged(&g, "You pull free of the rat's rl3 slick hide."), "{:?}", g.log);
            assert!(!g.actors[0].rules.grab.held.iter().any(|h| h.by == rat));
            return;
        }
    }
    panic!("no hit landed in 60 seeds");
}

#[test]
fn a_creature_that_bites_your_sticky_hide_is_stuck_to_you() {
    for seed in 0..80 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let t = torso(&g, 0);
        graft(&mut g, 0, &HIDE_STUCK, Some(t));
        let r = sturdy(&mut g, Species::Rat, (4, 4));
        g.actors[r].mind.fixed = Some(Temperament::Aggressive);
        g.log.clear();
        g.enemy_act(r);
        if logged(&g, "sticks to your rl3 glue hide!") {
            assert!(g.actors[r].rules.grab.held.iter().any(|h| h.by == 0 && h.damage == 0));
            return;
        }
    }
    panic!("the rat never landed a bite");
}

#[test]
fn a_held_weapon_does_not_stick() {
    // Only a bare limb touches the hide: the strike path checks the
    // attack's weapon before anything sticks.
    for seed in 0..60 {
        let (mut g, r) = sticky_rat(seed, &HIDE_STUCK);
        let knife = crate::items::Gear::new(g.ids().next(), &crate::items::KNIFE);
        let h = hand(&g);
        g.actors[0].body.hold(h, knife).expect("a hand holds a knife");
        let rat = g.actors[r].id;
        let atk = attack_from(&g, h);
        assert!(g.actors[0].body.attacks()[atk].weapon.is_some());
        g.player_act(Action::Attack { target: rat, attack: atk, aim: None });
        assert!(!logged(&g, "sticks to"), "{:?}", g.log);
    }
}

// ---- Snatch ----

#[test]
fn a_snatching_hand_carries_its_target_off_and_drops_it() {
    for seed in 0..80 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let h = hand(&g);
        graft(&mut g, 0, &TALON, Some(h));
        let r = sturdy(&mut g, Species::Rat, (4, 4));
        let rat = g.actors[r].id;
        let hp = |g: &Game| g.actors[index(g, rat)].body.parts.iter().map(|p| p.hp).sum::<i32>();
        let before = hp(&g);
        let atk = attack_from(&g, h);
        g.log.clear();
        g.player_act(Action::Attack { target: rat, attack: atk, aim: None });
        if logged(&g, "snatches the rat up") {
            let at = g.actors[index(&g, rat)].pos;
            assert!(distance(at, (4, 4)) >= 1 && distance(at, (4, 4)) <= 3, "{at:?}");
            assert!(logged(&g, "The fall jars the rat's"), "{:?}", g.log);
            assert!(hp(&g) < before);
            return;
        }
    }
    panic!("no snatch in 80 seeds");
}

#[test]
fn a_creature_snatches_you_and_too_big_a_target_stays_put() {
    // A rat whose bite snatches size 3 (a human) carries the player off.
    let mut carried = false;
    for seed in 0..80 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let r = sturdy(&mut g, Species::Rat, (4, 4));
        let head = g.actors[r].body.parts[0].id;
        graft(&mut g, r, &TALON, Some(head));
        g.actors[r].mind.fixed = Some(Temperament::Aggressive);
        g.log.clear();
        g.enemy_act(r);
        if logged(&g, "snatches you up") {
            assert_ne!(g.actors[0].pos, (3, 4));
            carried = true;
            break;
        }
    }
    assert!(carried);
    // One that snatches size 1 only can't lift the player.
    for seed in 0..40 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let r = sturdy(&mut g, Species::Rat, (4, 4));
        let head = g.actors[r].body.parts[0].id;
        graft(&mut g, r, &SMALL_TALON, Some(head));
        g.actors[r].mind.fixed = Some(Temperament::Aggressive);
        g.enemy_act(r);
        assert!(!logged(&g, "snatches"), "{:?}", g.log);
        assert_eq!(g.actors[0].pos, (3, 4));
    }
}

// ---- Telekinesis ----

#[test]
fn a_creature_with_telekinesis_flings_a_loose_part_at_you() {
    let mut flung = false;
    for seed in 0..60 {
        let mut g = human_game(seed);
        toughen(&mut g);
        g.floor.clear();
        g.floor_gear.clear();
        let r = sturdy(&mut g, Species::Rat, (6, 4));
        let head = g.actors[r].body.parts[0].id;
        graft(&mut g, r, &TK, Some(head));
        g.actors[r].mind.fixed = Some(Temperament::Aggressive);
        loose(&mut g, &body::HUMAN_ARM, (7, 5));
        g.log.clear();
        g.enemy_act(r);
        assert!(logged(&g, "The rat flings the human arm at you with telekinesis!"), "{:?}", g.log);
        // It left its spot: it lies where it hit (or by you on a miss).
        let at = g.floor.iter().find(|(_, p)| p.def.name == "human arm").map(|(p, _)| *p);
        assert!(at.is_none_or(|p| distance(p, (3, 4)) <= 1), "{at:?}");
        flung |= at == Some((3, 4));
        if flung {
            break;
        }
    }
    assert!(flung, "a hit lands the arm on your tile");
}

#[test]
fn nothing_in_reach_means_no_fling() {
    let mut g = human_game(1);
    toughen(&mut g);
    g.floor.clear();
    g.floor_gear.clear();
    let r = sturdy(&mut g, Species::Rat, (6, 4));
    let head = g.actors[r].body.parts[0].id;
    graft(&mut g, r, &TK, Some(head));
    loose(&mut g, &body::HUMAN_ARM, (11, 4)); // 5 tiles from the rat: out of reach
    assert_eq!(g.telekinesis_item(r, (6, 4), 4), None);
    assert_eq!(g.telekinesis_item(r, (7, 4), 4), Some(FlungItem::Part(0)));
    g.actors[r].mind.fixed = Some(Temperament::Aggressive);
    g.enemy_act(r);
    assert!(!logged(&g, "telekinesis"), "{:?}", g.log);
}

#[test]
fn a_player_with_telekinesis_flings_from_the_shot_menu() {
    for seed in 0..60 {
        let mut g = human_game(seed);
        g.floor.clear();
        g.floor_gear.clear();
        let head = heads(&g.actors[0].body)[0];
        let part = graft(&mut g, 0, &TK, Some(head));
        let r = sturdy(&mut g, Species::Rat, (6, 4));
        let rat = g.actors[r].id;
        g.update_fov();
        assert!(!g.shot_options().iter().any(|o| o.shot == Shot::Natural(part)), "nothing to fling yet");
        loose(&mut g, &body::HUMAN_LEG, (2, 4));
        let opt = g.shot_options().into_iter().find(|o| o.shot == Shot::Natural(part)).expect("telekinesis is a shot");
        assert_eq!(opt.label, "fling human leg (telekinesis)");
        assert_eq!(opt.attack.range.map(|r| r.max), Some(4));
        g.log.clear();
        assert!(g.player_act(Action::Shoot { shot: Shot::Natural(part), target: rat }), "{:?}", g.log);
        assert!(logged(&g, "You fling the human leg at the rat with telekinesis!"), "{:?}", g.log);
        assert!(!g.floor.iter().any(|(p, _)| *p == (2, 4)), "the leg left its spot");
        if g.floor.iter().any(|(p, _)| *p == (6, 4)) {
            return; // a hit: it lies where it hit
        }
    }
    panic!("no hit in 60 seeds");
}

/// A creature whose only attack is telekinesis, at `pos`.
fn poltergeist(g: &mut Game, pos: (i32, i32)) -> usize {
    let mut b = Body::default();
    let id = g.ids().next();
    b.add(Part::new(id, &TK_HEAD, LimbPos::Lower), None);
    let id = g.add_test_creature(Species::Rat, b, pos);
    let i = index(g, id);
    g.actors[i].mind.fixed = Some(Temperament::Aggressive);
    i
}

#[test]
fn a_poltergeist_with_nothing_to_throw_backs_off_slowly() {
    let mut g = human_game(3);
    toughen(&mut g);
    g.floor.clear();
    g.floor_gear.clear();
    let p = poltergeist(&mut g, (5, 4));
    assert!(grips_and_rising::only_telekinesis(&g.actors[p].body));
    g.enemy_act(p);
    assert!(distance(g.actors[p].pos, (3, 4)) > 2, "it keeps its distance: {:?}", g.actors[p].pos);
    assert_eq!(g.actors[p].mind.extra_cost, POLTERGEIST_MOVE_PENALTY, "its step cost extra");
    // With something in reach it flings instead, at no extra cost.
    g.actors[p].mind.extra_cost = 0;
    let at = g.actors[p].pos;
    loose(&mut g, &body::HUMAN_ARM, (at.0, at.1 + 1));
    g.log.clear();
    g.enemy_act(p);
    assert!(logged(&g, "flings the human arm at you with telekinesis!"), "{:?}", g.log);
    assert_eq!(g.actors[p].mind.extra_cost, 0);
}

// ---- Rise again ----

/// A human at (3, 4) and a rat with a rise again next to it, whose head
/// (only) is at 1 HP, so it dies whole at the first hit that reaches it.
fn riser(seed: u64) -> (Game, u32) {
    let mut g = human_game(seed);
    toughen(&mut g);
    let id = g.add_test_enemy(Species::Rat, (4, 4));
    let r = index(&g, id);
    let head = g.actors[r].body.parts[0].id;
    graft(&mut g, r, &RISE, Some(head));
    frail_head(&mut g, id);
    g.log.clear();
    (g, id)
}

/// Every part of the creature `id` sturdy but its root head, at 1 HP; it
/// never gets a turn.
fn frail_head(g: &mut Game, id: u32) {
    let r = index(g, id);
    for p in g.actors[r].body.parts.iter_mut() {
        p.hp = if p.category() == Category::Head { 1 } else { 100_000 };
    }
    g.actors[r].energy = -1_000_000;
}

/// Bump the rat until it falls. False if it never did.
fn bump_until_down(g: &mut Game, id: u32) -> bool {
    for _ in 0..40 {
        if g.actor(id).is_none() {
            return true;
        }
        let at = g.actor(id).unwrap().pos;
        let me = g.actors[0].pos;
        g.player_act(Action::Move(at.0 - me.0, at.1 - me.1));
    }
    g.actor(id).is_none()
}

#[test]
fn a_riser_falls_leaves_its_corpse_and_rises_at_half_health() {
    let (mut g, id) = riser(1);
    let score = g.score;
    let floor = g.floor.len();
    assert!(bump_until_down(&mut g, id), "{:?}", g.log);
    assert!(logged(&g, "The rat falls... but it will rise again."), "{:?}", g.log);
    assert_eq!(g.rules.rl3.risers.len(), 1);
    assert_eq!(g.rules.rl3.risers[0].pos, (4, 4));
    assert_eq!(g.score, score, "no score yet");
    assert_eq!(g.floor.len(), floor, "nothing drops");
    assert_eq!(g.mulch_at((4, 4)), 0, "nothing rots");
    for _ in 0..RISE_TURNS - 1 {
        g.player_act(Action::Wait);
        assert!(g.actor(id).is_none());
    }
    g.player_act(Action::Wait);
    let a = g.actor(id).expect("it rose");
    assert!(logged(&g, "The rat rises again!"), "{:?}", g.log);
    assert!(g.rules.rl3.risers.is_empty());
    assert_eq!(a.rules.rl3.risen, 1);
    for p in &a.body.parts {
        assert_eq!(p.hp, (p.max_hp() + 1) / 2, "{}", p.name());
    }
    // The second death is the last: it dies and scores.
    frail_head(&mut g, id);
    assert!(bump_until_down(&mut g, id));
    assert!(g.rules.rl3.risers.is_empty());
    assert!(g.score > score);
}

#[test]
fn a_guardian_that_will_rise_keeps_the_stairs_sealed() {
    let (mut g, id) = riser(4);
    let r = index(&g, id);
    let head = g.actors[r].body.parts[0].id;
    let seal = Part::new(g.ids().next(), &body::SEAL, LimbPos::Lower);
    g.actors[r].body.add(seal, Some(head));
    frail_head(&mut g, id);
    assert_eq!(g.seals(), 1);
    assert!(bump_until_down(&mut g, id));
    assert_eq!(g.rules.rl3.risers.len(), 1, "{:?}", g.log);
    assert_eq!(g.seals(), 1, "the corpse keeps its seal");
    assert!(!logged(&g, "the stairs are open"), "{:?}", g.log);
    for _ in 0..RISE_TURNS {
        g.player_act(Action::Wait);
    }
    assert!(g.actor(id).is_some_and(|a| a.body.has_seal()));
}

#[test]
fn a_killing_blow_of_an_element_the_body_is_weak_to_keeps_it_down() {
    // Burning is a fire blow. A rat with a metal torso is weak to fire
    // (fire beats metal); a plain rat is not, and gets up.
    for weak in [true, false] {
        let (mut g, id) = riser(2);
        let r = index(&g, id);
        if weak {
            let t = g.actors[r].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
            let (tid, def) = (t.id, t.def);
            g.actors[r].body.replace_def(tid, body::elemented(def, Element::Metal));
            assert!(g.actors[r].body.net_affinity().damage_multiplier(Element::Fire) > 1.0);
        }
        // Flames on the head only (its rise again stays on till then).
        let head = g.actors[r].body.parts[0].id;
        for p in g.actors[r].body.parts.iter_mut() {
            p.hp = if p.id == head { 1 } else { 1_000_000 };
        }
        give(&mut g, r, StatusKind::Burning, 1000, 50);
        for _ in 0..30 {
            if g.actor(id).is_none() {
                break;
            }
            g.end_turn_effects(id);
        }
        assert!(g.actor(id).is_none());
        if weak {
            assert!(logged(&g, "The fire keeps the rat from rising again."), "{:?}", g.log);
            assert!(g.rules.rl3.risers.is_empty());
        } else {
            assert_eq!(g.rules.rl3.risers.len(), 1, "{:?}", g.log);
        }
    }
}

#[test]
fn a_player_with_a_rise_again_lies_still_instead_of_dying() {
    let mut g = human_game(1);
    let t = torso(&g, 0);
    graft(&mut g, 0, &RISE, Some(t));
    let head = heads(&g.actors[0].body)[0];
    g.actors[0].body.part_mut(head).unwrap().hp = 1;
    give(&mut g, 0, StatusKind::Bleed, 50, 5);
    g.end_turn_effects(0);
    assert_eq!(g.state, crate::game::RunState::Playing, "{:?}", g.log);
    assert!(logged(&g, "You fall... and rise again"), "{:?}", g.log);
    assert!(g.actors[0].status.has(StatusKind::Stun));
    assert_eq!(g.actors[0].rules.rl3.risen, 1);
    let h = g.actors[0].body.part(head).unwrap();
    assert!(h.hp >= (h.max_hp() + 1) / 2);
    // Only once.
    g.actors[0].body.part_mut(head).unwrap().hp = 1;
    give(&mut g, 0, StatusKind::Bleed, 50, 5);
    g.end_turn_effects(0);
    assert_eq!(g.state, crate::game::RunState::Dead);
}

// ---- Element-fed ----

#[test]
fn element_fed_heals_only_while_the_body_has_that_affinity() {
    let mut g = human_game(1);
    let r = sturdy(&mut g, Species::Rat, (6, 4));
    let head = g.actors[r].body.parts[0].id;
    graft(&mut g, r, &FED, Some(head));
    // No fire affinity: a fire hit hurts as usual.
    assert_eq!(g.elem_hit_damage(r, Some(Element::Fire), 5), (5, None));
    // A fire torso: fire hits heal by their damage.
    let t = g.actors[r].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
    let (tid, def) = (t.id, t.def);
    g.actors[r].body.replace_def(tid, body::elemented(def, Element::Fire));
    assert!(g.actors[r].body.net_affinity().get(Element::Fire) > 0.0);
    assert_eq!(g.elem_hit_damage(r, Some(Element::Fire), 5), (0, Some(5)));
    assert_eq!(g.elem_hit_damage(r, Some(Element::Water), 1).1, None, "other elements still hurt");
    // A lightning part drains the fire affinity: no more healing.
    let leg = g.actors[r].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap();
    let (lid, ldef) = (leg.id, leg.def);
    g.actors[r].body.replace_def(lid, body::elemented(ldef, Element::Lightning));
    assert!(g.actors[r].body.net_affinity().get(Element::Fire) <= 0.0);
    assert_ne!(g.elem_hit_damage(r, Some(Element::Fire), 5).0, 0);
}

// ---- Hollow ----

#[test]
fn a_hollow_body_lives_and_sees_without_a_head() {
    let mut ids = IdGen::default();
    let mut b = body::human(&mut ids);
    let t = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    b.add(Part::new(ids.next(), &HOLLOW, LimbPos::Lower), Some(t));
    let n = b.parts.len();
    let head = b.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    let off = b.destroy(head);
    assert!(off.is_empty(), "nothing falls off: the hollow part holds the body together");
    assert_eq!(b.parts.len(), n - 1);
    assert!(b.is_alive());
    assert_eq!(b.vision(), body::HOLLOW_VISION);
    // Its hollow part gone, it dies.
    let shell = b.parts.iter().find(|p| std::ptr::eq(p.def, &HOLLOW)).unwrap().id;
    b.destroy(shell);
    assert!(!b.is_alive());
}

/// Review fuzz (`review2_tests`): a head carrying a hollow extra in its
/// own extra slot, upgraded to a head with no extra slot, left the extra
/// cut loose. Head and extra each kept "their" half alive and tied, and
/// the body kept the extra and dropped the head. A real head now wins.
#[test]
fn a_hollow_extra_cut_loose_from_its_head_falls_off_not_the_head() {
    use crate::creatures::{mundane_b2::CASSOWARY_HEAD, oddities_b1::GARGOYLE_HEAD};
    let mut ids = IdGen::default();
    let mut b = Body::default();
    let head = b.add(Part::new(ids.next(), &CASSOWARY_HEAD, LimbPos::Lower), None);
    let slot = b.part(head).unwrap().slot_kinds.iter().position(|k| *k == Category::Extra).expect("an extra slot");
    b.attach(head, slot, Part::grown(ids.next(), &HOLLOW)).unwrap();
    assert!(!GARGOYLE_HEAD.slots.contains(&Category::Extra), "the new head has no room for it");
    let off = b.upgrade(head, &GARGOYLE_HEAD).unwrap();
    assert!(std::ptr::eq(b.part(head).unwrap().def, &GARGOYLE_HEAD), "the head stays");
    assert_eq!(b.parts.len(), 1);
    assert!(off.iter().any(|p| std::ptr::eq(p.def, &HOLLOW)), "the shell falls off");
}

#[test]
fn a_hollow_body_shrugs_off_blinding_fright_and_sleep_and_cant_be_head_shot() {
    let mut g = human_game(1);
    let t = torso(&g, 0);
    graft(&mut g, 0, &HOLLOW, Some(t));
    for kind in [StatusKind::Blinded, StatusKind::Frightened, StatusKind::Sleep] {
        assert!(!g.inflict(0, Inflict::new(kind, 3, 3), "test", "a test", None), "{kind:?}");
        assert!(!g.actors[0].status.has(kind));
    }
    assert!(logged(&g, "Your hollow body has no eyes to blind."), "{:?}", g.log);
    assert!(g.inflict(0, Inflict::new(StatusKind::Slow, 3, 3), "test", "a test", None), "other statuses take");
    // No head shots on a hollow rat; its other parts may be aimed at.
    let r = sturdy(&mut g, Species::Rat, (4, 4));
    let rat = g.actors[r].id;
    let head = g.actors[r].body.parts[0].id;
    let other = g.actors[r].body.parts[1].id;
    assert!(g.may_aim_at(rat, head));
    graft(&mut g, r, &HOLLOW, Some(other));
    assert!(!g.may_aim_at(rat, head));
    assert!(g.may_aim_at(rat, other));
    g.log.clear();
    let atk = attack_from(&g, hand(&g));
    assert!(!g.player_act(Action::Attack { target: rat, attack: atk, aim: Some(head) }));
}

// ---- Random-element species ----

#[test]
fn golems_elementals_and_jotuns_are_found_by_name() {
    for name in ["golem", "elemental", "jotun"] {
        assert!(mutate::is_random_element_name(name));
    }
    for name in ["stone golem", "fire elemental", "rat", "giant"] {
        assert!(!mutate::is_random_element_name(name), "{name}");
    }
    // The current roster has none (the category builders add them).
    for s in Species::ALL {
        assert_eq!(mutate::picks_random_element(s), mutate::RANDOM_ELEMENT_NAMES.contains(&s.name()));
    }
}

#[test]
fn random_element_names_use_the_golem_words() {
    use Element::*;
    let cases = [
        ("golem", Earth, "stone golem"),
        ("golem", Metal, "iron golem"),
        ("golem", Wood, "wood golem"),
        ("golem", Fire, "fire golem"),
        ("golem", Water, "water golem"),
        ("golem", Lightning, "lightning golem"),
        ("elemental", Earth, "earth elemental"),
        ("elemental", Metal, "metal elemental"),
        ("jotun", Water, "water jotun"),
        ("jotun", Lightning, "lightning jotun"),
        // A later swap of an element word stays consistent.
        ("stone golem", Fire, "fire golem"),
        ("iron golem", Earth, "stone golem"),
        ("fire golem", Metal, "iron golem"),
        ("earth elemental", Wood, "wood elemental"),
    ];
    for (name, e, want) in cases {
        assert_eq!(mutate::elemental_species_name(name, e), want, "{name} + {e:?}");
    }
    // Through the mutation namer: the old stone golem swaps to "iron".
    let name = |e: Element| {
        let body = Species::StoneGolem.body(&mut IdGen::default());
        finish_handmade_kind(Species::StoneGolem, body, History { element: Some(e), ..History::default() }).name
    };
    assert_eq!(name(Metal), "iron golem");
    assert_eq!(name(Earth), "stone golem");
    assert_eq!(name(Fire), "fire golem");
}

#[test]
fn a_free_element_pick_converts_every_part_it_can() {
    let proto = Species::Rat.body(&mut IdGen::default());
    let (b, name, added) = mutate::kind_of_element(Species::Rat, &proto, &History::default(), Element::Water);
    assert_eq!(name, "water rat");
    assert!(added > 0.0);
    assert!(b.parts.iter().all(|p| p.def.element == Some(Element::Water)), "every rat part takes water");
    assert_eq!(b.total_points() - proto.total_points(), added);
    // Any other species rolls nothing and gets nothing.
    let mut rng = Rng::new(7);
    assert!(mutate::random_element_kind(Species::Rat, &proto, &History::default(), &mut rng).is_none());
    assert_eq!(rng.next_u64(), Rng::new(7).next_u64(), "no roll made");
}

// ---- Mutation pool and prices ----

#[test]
fn four_rules_roll_rare_and_rise_again_and_snatch_stay_out() {
    for d in [&HIDE_STUCK, &TK, &FED, &HOLLOW] {
        assert!(mutate::is_rare_rule_extra(d), "{}", d.name);
        assert!(!mutate::keeps_part_out(d), "{}", d.name);
    }
    for d in [&RISE, &TALON, &TK_AND_RISE] {
        assert!(!mutate::is_rare_rule_extra(d), "{}", d.name);
        assert!(mutate::keeps_part_out(d), "{}", d.name);
    }
    // No catalogue part with a kept-out rule is in either pool.
    let (normal, rare) = mutate::extra_pools();
    assert!(normal.iter().chain(rare.iter()).all(|(d, _)| !mutate::keeps_part_out(d)));
}

#[test]
fn the_rules_that_do_not_stack_are_paid_for_once() {
    for e in [
        ExtraEffect::StickyHide(40),
        ExtraEffect::Telekinesis(4),
        ExtraEffect::RiseAgain(1),
        ExtraEffect::ElementFed,
        ExtraEffect::Hollow,
    ] {
        assert!(pt_once_per_body(&e).is_some(), "{e:?}");
    }
    assert_eq!(pt_once_per_body(&ExtraEffect::Snatch(3)), None, "each snatching part snatches");
    let one = HOLLOW.point_value();
    assert!(HOLLOW.point_bonus >= ONCE_PER_BODY_BONUS);
    assert_eq!(body_points([&HOLLOW, &HOLLOW].into_iter()), 2.0 * one - ONCE_PER_BODY_BONUS);
}

#[test]
fn rule_descriptions_name_their_keywords() {
    let text = |e: ExtraEffect| e.describe();
    assert!(text(ExtraEffect::StickyHide(40)).starts_with("sticky hide"));
    assert!(text(ExtraEffect::Snatch(3)).starts_with("snatch"));
    assert!(text(ExtraEffect::Telekinesis(4)).starts_with("telekinesis"));
    assert!(text(ExtraEffect::RiseAgain(1)).starts_with("rises again"));
    assert!(text(ExtraEffect::ElementFed).starts_with("element-fed"));
    assert!(text(ExtraEffect::Hollow).starts_with("hollow"));
}
