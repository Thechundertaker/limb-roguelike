//! Tests for the extras pass game rules (src/game/extras_pass.rs): charge
//! statuses, the fire tag, fire-bane, conspicuous, fragile, on-use
//! statuses, `WhenStill` for any stat, negative stats and the "Downside"
//! panel line. No catalogue part carries these effects yet, so the tests
//! build their own extras.

use crate::body::{
    Attack, Body, Category, DamageType, ExtraEffect, LimbPos, NaturalRanged, Part, PartDef, BLANK, HUMAN_HAND,
    HUMAN_HEAD, HUMAN_TORSO,
};
use crate::game::{counts_as_downside, is_fire_source, Action, Game, Species};
use crate::items::RangeDef;
use crate::status::{Inflict, Status, StatusKind};
use crate::test_util::{doused, find, find_seed, graft, human_game, logged, sturdy};
use ExtraEffect::*;

// ---- Test extras ----

/// The same part, tagged Fire.
const fn fire(d: PartDef) -> PartDef {
    PartDef { element: Some(crate::element::Element::Fire), ..d }
}

const fn extra(name: &'static str, max_hp: i32, effects: &'static [ExtraEffect]) -> PartDef {
    PartDef { name, category: Category::Extra, max_hp, size: 1, extra: effects, ..BLANK }
}

static TUSKS: PartDef = extra("test tusks", 3, &[Charge(2), ChargeInflict(Inflict::new(StatusKind::Bleed, 1, 3))]);
static HORN: PartDef = extra("test horn", 3, &[ChargeInflict(Inflict::new(StatusKind::Frightened, 40, 3))]);
static EMBER: PartDef = fire(extra("test ember skin", 3, &[Thorns { damage: 1, sharp: false }]));
/// A fire extra whose effect is on bites, like the hellhound maw.
static MAW: PartDef = fire(extra("test maw", 3, &[BiteInflict(Inflict::new(StatusKind::Slow, 1, 1))]));
/// A bane extra tagged Metal: on a body with no other element its bane
/// trigger (the element that beats the strongest, `Body::bane_trigger`) is
/// Fire, so the fire tests below keep working through the generic rule.
static TROLL_GLAND: PartDef = PartDef {
    element: Some(crate::element::Element::Metal),
    ..extra("test troll gland", 3, &[RegenEvery(1, 1), Conspicuous(1), ElementBane(5)])
};
static PHOENIX: PartDef = fire(extra("test phoenix feathers", 3, &[OnStruck(Inflict::new(StatusKind::Slow, 10, 3))]));
static LANTERN: PartDef = extra("test lantern", 2, &[Conspicuous(4)]);
static BEACON: PartDef = extra("test beacon", 2, &[Conspicuous(30)]);
static WINGS: PartDef = extra("test wings", 6, &[Speed(10.0), Fragile(1)]);
static SHROUD: PartDef = extra("test shroud", 3, &[Evasion(2.0), Armour(-1)]);
static CHAMELEON: PartDef = extra("test chameleon skin", 3, &[WhenStill(&Evasion(3.0))]);
static STILL_PLATES: PartDef = extra("test plates", 3, &[WhenStill(&Armour(1))]);
static SLIME: PartDef = extra("test slime", 3, &[Grip(-5)]);
static CYCLOPS: PartDef = extra("test cyclops eye", 3, &[Accuracy(3.0), Vision(-50)]);
static HEAVY: PartDef = extra("test heavy shell", 3, &[TorsoArmour(2), Speed(-20.0)]);
static LEGS: PartDef = extra("test leaping legs", 3, &[Leap(3, 5), OnUse(Inflict::new(StatusKind::Exposed, 1, 5))]);
static HEART: PartDef =
    extra("test ash heart", 3, &[AshHeart, Conspicuous(2), OnUse(Inflict::new(StatusKind::Weakened, 2, 10))]);
/// `TROLL_GLAND` with HP to spare: the bane makes its body weak to fire,
/// so long burning tests would otherwise burn the gland itself off.
static STURDY_TROLL_GLAND: PartDef = PartDef {
    element: Some(crate::element::Element::Metal),
    ..extra("test troll gland", 60, &[RegenEvery(1, 1), Conspicuous(1), ElementBane(5)])
};
/// Metal like `TROLL_GLAND`, so Fire is its trigger.
static STUMPS: PartDef = PartDef {
    element: Some(crate::element::Element::Metal),
    ..extra("test stumps", 3, &[RegrowHeads { delay: 2, count: 2, cap: 9 }, ElementBane(10)])
};
static FIRE_GLAND: PartDef = PartDef {
    ranged: Some(NaturalRanged {
        verb: "scorch",
        damage: (0, 0),
        size: 1,
        kind: DamageType::Sharp,
        range: RangeDef { min: 1, max: 4, falloff: 0.0 },
        charges: 1,
        recharge: 0,
        inflict: Some(Inflict::new(StatusKind::Slow, 10, 3)),
    }),
    element: Some(crate::element::Element::Fire),
    ..extra("test fire gland", 3, &[OnUse(Inflict::new(StatusKind::Burning, 1, 5))])
};

// ---- Helpers ----

/// Index into the actor's attacks of the first one made by a part of kind `def`.
fn attack_of(g: &Game, idx: usize, def: &'static PartDef) -> (usize, Attack) {
    let body = &g.actors[idx].body;
    body.attacks()
        .into_iter()
        .enumerate()
        .find(|(_, a)| body.part(a.source).is_some_and(|p| std::ptr::eq(p.def, def)))
        .unwrap()
}

/// The first attack made by a head of the actor.
fn head_attack(g: &Game, idx: usize) -> Attack {
    let body = &g.actors[idx].body;
    body.attacks().into_iter().find(|a| body.part(a.source).is_some_and(|p| p.category() == Category::Head)).unwrap()
}

fn has_regen(b: &Body) -> bool {
    b.active_extras().any(|e| matches!(e, RegenEvery(..)))
}

// ---- 1. Charge statuses ----

#[test]
fn extras_pass_a_charges_first_hit_passes_on_its_status() {
    let mut g = human_game(1);
    graft(&mut g, 0, &TUSKS, None);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    let (punch, _) = attack_of(&g, 0, &HUMAN_HAND);
    // A plain bump never does.
    for _ in 0..20 {
        g.test_bump(0, e, punch, false);
    }
    assert!(!g.actors[e].status.has(StatusKind::Bleed), "no charge, no status");
    let mut done = false;
    for _ in 0..50 {
        if g.test_bump(0, e, punch, true).is_some() {
            done = true;
            break;
        }
    }
    assert!(done, "no charge landed in 50 tries");
    assert!(logged(&g, "You charge! (+2 damage"), "{:?}", g.log);
    assert!(g.actors[e].status.has(StatusKind::Bleed), "{:?}", g.log);
}

#[test]
fn extras_pass_a_charge_status_alone_makes_a_charge() {
    let mut g = human_game(2);
    graft(&mut g, 0, &HORN, None);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    let (punch, _) = attack_of(&g, 0, &HUMAN_HAND);
    let landed = (0..50).any(|_| g.test_bump(0, e, punch, true).is_some());
    assert!(landed);
    assert!(logged(&g, "You charge! (+0 damage"), "{:?}", g.log);
    assert!(g.actors[e].status.has(StatusKind::Frightened), "{:?}", g.log);
}

// ---- 2-3. Fire and fire-bane ----

#[test]
fn extras_pass_fire_source_is_the_fire_tag() {
    assert!(is_fire_source(&EMBER));
    assert!(is_fire_source(&FIRE_GLAND));
    assert!(!is_fire_source(&TROLL_GLAND));
    assert!(!is_fire_source(&HUMAN_HEAD));
}

#[test]
fn extras_pass_bites_of_a_head_with_a_fire_biting_extra_douse_fire_bane() {
    // A seed whose fire bite doesn't also set the hound Burning: fire's
    // status would keep the gland shut and stop the count down below.
    let (mut g, e) = find_seed(3..103, |seed| {
        let mut g = human_game(seed);
        let head = find(&g.actors[0].body, &HUMAN_HEAD);
        graft(&mut g, 0, &EMBER, Some(head));
        let e = sturdy(&mut g, Species::Hound, (4, 4));
        graft(&mut g, e, &TROLL_GLAND, None);
        assert!(has_regen(&g.actors[e].body));
        assert_eq!(g.actors[e].body.extra_notice_range(), 1);
        // A punch is not fire.
        let (_, punch) = attack_of(&g, 0, &HUMAN_HAND);
        assert!(!g.attack_is_fire(0, &punch));
        g.test_strike(0, e, &punch, None);
        // (Either blow may knock the gland off the hound: try another seed.)
        let gland_on = |g: &Game| g.actors[e].body.parts.iter().any(|p| std::ptr::eq(p.def, &TROLL_GLAND));
        if !gland_on(&g) {
            return None;
        }
        assert_eq!(doused(&g, e, &TROLL_GLAND), 0);
        // Review 3: a fire extra on the head doesn't make its bites fire
        // (this test used to say the ember skin did); only a fire extra whose
        // effect is on bites (the hellhound maw) does.
        let bite = head_attack(&g, 0);
        assert!(!g.attack_is_fire(0, &bite));
        graft(&mut g, 0, &MAW, Some(head));
        let bite = head_attack(&g, 0);
        assert!(g.attack_is_fire(0, &bite));
        assert!(g.test_strike(0, e, &bite, None).is_some());
        (gland_on(&g) && !g.actors[e].status.has(StatusKind::Burning)).then_some((g, e))
    });
    assert_eq!(doused(&g, e, &TROLL_GLAND), 5);
    assert!(logged(&g, "troll gland is shut down by the fire and stops working (5 turns)"), "{:?}", g.log);
    // Every effect but the fire-bane itself is off: no regeneration, not
    // conspicuous, shown in the sidebar.
    let b = &g.actors[e].body;
    assert!(!has_regen(b));
    assert_eq!(b.extra_notice_range(), 0);
    assert!(b.active_extras().any(|e| e == ElementBane(5)));
    assert!(g.actors[e].reactive_statuses().iter().any(|s| s == "test troll gland: shut down by fire (5 turns)"));
    // Five of its own turns later it works again.
    let id = g.actors[e].id;
    for n in (0..5).rev() {
        assert!(!has_regen(&g.actors[e].body));
        g.end_turn_effects(id);
        assert_eq!(doused(&g, e, &TROLL_GLAND), n);
    }
    assert!(has_regen(&g.actors[e].body));
}

#[test]
fn extras_pass_fire_thorns_douse_the_attacker() {
    let mut g = human_game(4);
    graft(&mut g, 0, &TROLL_GLAND, None);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    graft(&mut g, e, &EMBER, None);
    let (punch, _) = attack_of(&g, 0, &HUMAN_HAND);
    let landed = (0..50).any(|_| g.test_bump(0, e, punch, false).is_some());
    assert!(landed);
    assert!(logged(&g, "ember skin"), "{:?}", g.log);
    assert_eq!(doused(&g, 0, &TROLL_GLAND), 5);
}

#[test]
fn extras_pass_a_fire_extras_status_douses_the_attacker() {
    let mut g = human_game(5);
    graft(&mut g, 0, &TROLL_GLAND, None);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    graft(&mut g, e, &PHOENIX, None);
    let (_, mut punch) = attack_of(&g, 0, &HUMAN_HAND);
    punch.damage = (5, 5);
    let hit = (0..30).any(|_| g.test_strike(0, e, &punch, None).is_some_and(|d| d > 0));
    assert!(hit);
    assert!(g.actors[0].status.has(StatusKind::Slow), "{:?}", g.log);
    assert_eq!(doused(&g, 0, &TROLL_GLAND), 5);
}

#[test]
fn extras_pass_burning_douses_fire_bane_until_n_turns_after() {
    // The sturdy gland: the bane lowers the body's fire affinity, so the
    // burning hurts more and would burn a 3-HP gland off.
    let mut g = human_game(6);
    graft(&mut g, 0, &STURDY_TROLL_GLAND, None);
    assert!(g.test_inflict(0, Inflict::new(StatusKind::Burning, 1, 50)));
    assert_eq!(doused(&g, 0, &STURDY_TROLL_GLAND), 5, "set burning is a fire hit");
    // While it burns it stays out.
    for _ in 0..8 {
        g.end_turn_effects(0);
        assert!(g.actors[0].status.has(StatusKind::Burning) || doused(&g, 0, &STURDY_TROLL_GLAND) > 0);
        if g.actors[0].status.has(StatusKind::Burning) {
            assert_eq!(doused(&g, 0, &STURDY_TROLL_GLAND), 5);
        }
    }
    // Put out: five more turns.
    g.actors[0].status.remove(StatusKind::Burning);
    let left = doused(&g, 0, &STURDY_TROLL_GLAND);
    for _ in 0..left {
        assert!(!has_regen(&g.actors[0].body));
        g.end_turn_effects(0);
    }
    assert_eq!(doused(&g, 0, &STURDY_TROLL_GLAND), 0);
    assert!(has_regen(&g.actors[0].body));
    assert!(logged(&g, "Your test troll gland works again."), "{:?}", g.log);
}

#[test]
fn extras_pass_a_burning_status_added_directly_still_douses_at_turn_end() {
    let mut g = human_game(7);
    graft(&mut g, 0, &TROLL_GLAND, None);
    g.actors[0].status.add(Status {
        kind: StatusKind::Burning,
        power: 1,
        turns: 3,
        source: "test",
        part: None,
        fresh: false,
        uses: 0,
    });
    assert_eq!(doused(&g, 0, &TROLL_GLAND), 0);
    g.end_turn_effects(0);
    assert_eq!(doused(&g, 0, &TROLL_GLAND), 5);
}

#[test]
fn extras_pass_fire_shots_douse_and_their_use_burns_the_shooter() {
    let mut g = human_game(8);
    let gland = graft(&mut g, 0, &FIRE_GLAND, None);
    let e = sturdy(&mut g, Species::Hound, (6, 4));
    graft(&mut g, e, &TROLL_GLAND, None);
    let mut hit = false;
    for _ in 0..40 {
        g.actors[0].status.tick_charges();
        g.fire_natural(0, e, gland).unwrap();
        // OnUse at 100%: every shot sets the shooter burning.
        assert!(g.actors[0].status.has(StatusKind::Burning), "{:?}", g.log);
        g.actors[0].status.list.clear();
        if g.actors[e].status.has(StatusKind::Slow) {
            hit = true;
            break;
        }
    }
    assert!(hit, "never hit");
    assert_eq!(doused(&g, e, &TROLL_GLAND), 5);
    assert!(logged(&g, "You are set burning by your test fire gland"), "{:?}", g.log);
}

#[test]
fn extras_pass_regrowth_stumps_stop_while_doused() {
    let mut g = human_game(9);
    graft(&mut g, 0, &STUMPS, None);
    let torso = find(&g.actors[0].body, &HUMAN_TORSO);
    let extra_head = graft(&mut g, 0, &HUMAN_HEAD, Some(torso));
    g.test_cut_part(0, extra_head, true);
    assert_eq!(g.actors[0].rules.d2.regrow.len(), 1, "{:?}", g.log);
    let heads = |g: &Game| g.actors[0].body.parts.iter().filter(|p| p.category() == Category::Head).count();
    let before = heads(&g);
    g.touch_bane(0, crate::element::Element::Fire);
    assert!(g.actors[0].body.regrowth_shut_down());
    for _ in 0..5 {
        g.tick_regrowing_heads(0);
    }
    assert_eq!(heads(&g), before, "no regrowth while doused");
    assert_eq!(g.actors[0].rules.d2.regrow[0].turns, 2, "the wait is paused");
    // A head lost while doused is sealed: it never starts to regrow.
    let another = graft(&mut g, 0, &HUMAN_HEAD, Some(torso));
    g.test_cut_part(0, another, true);
    assert_eq!(g.actors[0].rules.d2.regrow.len(), 1);
    // Once it works again the pending heads grow.
    let stumps = find(&g.actors[0].body, &STUMPS);
    g.actors[0].body.part_mut(stumps).unwrap().fire_doused = 0;
    g.tick_regrowing_heads(0);
    g.tick_regrowing_heads(0);
    assert_eq!(heads(&g), before + 2, "{:?}", g.log);
}

// ---- 4. Conspicuous ----

#[test]
fn extras_pass_conspicuous_bodies_are_seen_from_further() {
    let mut g = human_game(10);
    let looker = sturdy(&mut g, Species::Hound, (2, 6));
    let v = g.actors[looker].body.vision();
    // The player, just out of sight, then seen with a lantern.
    g.actors[0].pos = (2 + v + 3, 6);
    assert!(!g.sees(looker, g.actors[0].pos));
    graft(&mut g, 0, &LANTERN, None);
    assert_eq!(g.actors[0].body.extra_notice_range(), 4);
    assert!(g.sees(looker, g.actors[0].pos));
    g.actors[0].pos = (2 + v + 5, 6);
    assert!(!g.sees(looker, g.actors[0].pos), "only 4 more tiles");
    // Creature against creature too.
    g.actors[0].pos = (3, 2);
    let other = sturdy(&mut g, Species::Rat, (2 + v + 3, 6));
    assert!(!g.sees(looker, g.actors[other].pos));
    graft(&mut g, other, &LANTERN, None);
    assert!(g.sees(looker, g.actors[other].pos));
    // Still needs line of sight: a wall stands between.
    let mut g = human_game(11);
    let looker = sturdy(&mut g, Species::Hound, (2, 8));
    graft(&mut g, 0, &BEACON, None);
    g.actors[0].pos = (13, 8);
    assert!(!g.sees(looker, g.actors[0].pos));
    g.actors[0].pos = (9, 8);
    assert!(g.sees(looker, g.actors[0].pos));
}

// ---- 5. Fragile, 8. negative armour ----

#[test]
fn extras_pass_hits_on_a_fragile_extra_deal_more() {
    let mut g = human_game(12);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    let wings = graft(&mut g, 0, &WINGS, None);
    let (_, mut bite) = (0, head_attack(&g, e));
    bite.damage = (2, 2);
    bite.damage_type = DamageType::Blunt;
    let mut found = false;
    for _ in 0..40 {
        let len = g.log.len();
        let dealt = g.test_strike(e, 0, &bite, Some(wings));
        if g.log[len..].iter().any(|l| l.contains("bites your test wings")) {
            assert_eq!(dealt, Some(3), "{:?}", &g.log[len..]);
            assert!(g.log[len..].iter().any(|l| l == "1 more damage through your test wings."), "{:?}", &g.log[len..]);
            found = true;
            break;
        }
        let p = g.actors[0].body.part_mut(wings);
        p.unwrap_or_else(|| panic!("{:?}", g.log)).hp = 6;
    }
    assert!(found);
}

#[test]
fn extras_pass_negative_armour_adds_damage_with_its_own_line() {
    let mut g = human_game(13);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    graft(&mut g, 0, &SHROUD, None);
    let torso = find(&g.actors[0].body, &HUMAN_TORSO);
    let mut bite = head_attack(&g, e);
    bite.damage = (2, 2);
    bite.damage_type = DamageType::Blunt;
    let len = g.log.len();
    let dealt = g.test_strike(e, 0, &bite, Some(torso));
    assert_eq!(dealt, Some(3), "{:?}", &g.log[len..]);
    assert!(g.log[len..].iter().any(|l| l == "1 more damage through your test shroud."), "{:?}", &g.log[len..]);
    assert!(!g.log[len..].iter().any(|l| l.contains("-1 damage soaked")));
}

// ---- 6. On-use statuses ----

#[test]
fn extras_pass_leaping_puts_the_legs_downside_on_you() {
    let mut g = human_game(14);
    graft(&mut g, 0, &LEGS, None);
    assert!(g.player_act(Action::Leap { dx: 1, dy: 0 }), "{:?}", g.log);
    assert!(g.actors[0].status.has(StatusKind::Exposed), "{:?}", g.log);
    assert!(logged(&g, "You are exposed by your test leaping legs"), "{:?}", g.log);
}

#[test]
fn extras_pass_rising_from_an_ash_heart_puts_its_downside_on_you() {
    let mut g = human_game(15);
    graft(&mut g, 0, &HEART, None);
    let head = find(&g.actors[0].body, &HUMAN_HEAD);
    g.test_cut_part(0, head, false);
    assert!(g.actors[0].body.is_alive(), "{:?}", g.log);
    assert!(g.actors[0].status.has(StatusKind::Weakened), "{:?}", g.log);
}

// ---- 7. WhenStill for any stat ----

#[test]
fn extras_pass_when_still_evasion_counts() {
    let mut g = human_game(16);
    let base = g.actors[0].body.evasion();
    graft(&mut g, 0, &CHAMELEON, None);
    assert_eq!(g.actors[0].body.evasion(), base);
    g.tick_reactive(0);
    g.tick_reactive(0);
    assert!(g.actors[0].reactive.still && g.actors[0].body.still);
    assert_eq!(g.actors[0].body.evasion(), base + 3);
    g.actors[0].pos = (4, 4);
    g.tick_reactive(0);
    assert_eq!(g.actors[0].body.evasion(), base);
}

#[test]
fn extras_pass_when_still_armour_still_soaks() {
    let mut g = human_game(17);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    graft(&mut g, 0, &STILL_PLATES, None);
    let torso = find(&g.actors[0].body, &HUMAN_TORSO);
    let mut bite = head_attack(&g, e);
    bite.damage = (2, 2);
    bite.damage_type = DamageType::Blunt;
    assert_eq!(g.test_strike(e, 0, &bite, Some(torso)), Some(2));
    g.tick_reactive(0);
    g.tick_reactive(0);
    assert_eq!(g.test_strike(e, 0, &bite, Some(torso)), Some(1), "{:?}", g.log);
    assert!(logged(&g, "1 damage soaked by your test plates."));
}

// ---- 8. Negative stats floor ----

#[test]
fn extras_pass_negative_grip_and_vision_floor() {
    let mut g = human_game(18);
    let hand = find(&g.actors[0].body, &HUMAN_HAND);
    assert!(g.actors[0].body.grip(hand) > 0);
    graft(&mut g, 0, &SLIME, None);
    assert_eq!(g.actors[0].body.grip(hand), 0);
    graft(&mut g, 0, &CYCLOPS, None);
    assert_eq!(g.actors[0].body.vision(), 1);
}

// ---- 9. Downside panel line ----

#[test]
fn extras_pass_downsides_are_told_apart() {
    assert!(counts_as_downside(Speed(-10.0)));
    assert!(!counts_as_downside(Speed(10.0)));
    assert!(counts_as_downside(Armour(-1)));
    assert!(counts_as_downside(Conspicuous(2)));
    assert!(counts_as_downside(Fragile(1)));
    assert!(counts_as_downside(ElementBane(3)));
    assert!(counts_as_downside(OnUse(Inflict::new(StatusKind::Burning, 1, 2))));
    assert!(counts_as_downside(WhenHurt(50, &Evasion(-2.0))));
    assert!(!counts_as_downside(WhenHurt(50, &Damage(0.2))));
    assert!(!counts_as_downside(ChargeInflict(Inflict::new(StatusKind::Bleed, 1, 3))));
}

#[test]
fn extras_pass_part_stats_show_downsides_on_their_own_line() {
    let mut g = human_game(19);
    let shroud = graft(&mut g, 0, &SHROUD, None);
    let stats = g.actors[0].body.part_stats(shroud);
    let get = |label: &str| stats.iter().find(|s| s.label == label).map(|s| s.value.clone());
    assert_eq!(get("Effect").as_deref(), Some("+2 evasion"));
    assert_eq!(get("Downside").as_deref(), Some("-1 armour (every hit deals 1 more)"));
    let heavy = Part::new(g.ids().next(), &HEAVY, LimbPos::Lower);
    let stats = heavy.stats();
    let get = |label: &str| stats.iter().find(|s| s.label == label).map(|s| s.value.clone());
    assert_eq!(get("Effect").as_deref(), Some("armored torso (hits on it deal 2 less)"));
    assert_eq!(get("Downside").as_deref(), Some("-20 speed"));
    let lantern = Part::new(g.ids().next(), &LANTERN, LimbPos::Lower);
    let stats = lantern.stats();
    let get = |label: &str| stats.iter().find(|s| s.label == label).map(|s| s.value.clone());
    assert_eq!(get("Effect").as_deref(), Some("no effect"));
    assert_eq!(get("Downside").as_deref(), Some("seen from 4 more tiles away"));
    let gland = Part::new(g.ids().next(), &TROLL_GLAND, LimbPos::Lower);
    let d = gland.stats().into_iter().find(|s| s.label == "Downside").unwrap().value;
    // The bane text, then the Metal part's own weaknesses.
    assert_eq!(
        d,
        "seen from 1 more tiles away, -5 affinity for the element that beats your strongest one; that element shuts it down for 5 turns; Weak: fire, water, lightning"
    );
    // A part with no downside has no such line.
    let tusks = Part::new(g.ids().next(), &TUSKS, LimbPos::Lower);
    assert!(tusks.stats().iter().all(|s| s.label != "Downside"));
}
