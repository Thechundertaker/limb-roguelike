//! Elemental damage build, review fixes: Wood poisons carry their element,
//! poison spread survives its owner dying, healing hits on a whole part,
//! mulch prices leave rotting parts out, element pick's convertibility,
//! self-inflicted downsides scaled once, Freezing log and aura text, and
//! thorns lines coloured.

use crate::body::{Category, ExtraEffect, PartDef, BLANK, HUMAN_ARM, HUMAN_HAND, HUMAN_TORSO};
use crate::creatures::{arthropods_b2, beasts_b2, fantastic_b2, mundane_b2};
use crate::element::Element;
use crate::game::{attack_element_of, Action, Game, Species};
use crate::status::{Inflict, StatusKind};
use crate::test_util::{
    elemented, every_part, extra_with, find, give, graft, human_game, logged, sturdy, sturdy_east, toughen,
};

/// Whether a part puts poison on anything (an effect or its shot).
fn poisons(def: &PartDef) -> bool {
    let shot = def.ranged.as_ref().and_then(|r| r.inflict);
    let effects = def.extra.iter().filter_map(|e| match e {
        ExtraEffect::Aura(_, i)
        | ExtraEffect::OnBitten(i)
        | ExtraEffect::OnStruck(i)
        | ExtraEffect::BiteInflict(i)
        | ExtraEffect::Burst(_, _, i)
        | ExtraEffect::ScreamWhenHit(i)
        | ExtraEffect::StrikeInflict(i)
        | ExtraEffect::ChargeInflict(i)
        | ExtraEffect::OnUse(i) => Some(*i),
        _ => None,
    });
    shot.into_iter().chain(effects).any(|i| i.kind == StatusKind::Poison)
}

/// The hound's head bite.
fn bite(g: &Game, e: usize) -> crate::body::Attack {
    let b = &g.actors[e].body;
    b.attacks().into_iter().find(|a| b.part(a.source).is_some_and(|p| p.category() == Category::Head)).expect("a bite")
}

// ---- 1. Wood poisons ----

#[test]
fn the_wood_poisons_are_wood_parts_and_the_rest_are_plain() {
    let wood = [
        &arthropods_b2::DIGESTIVE_SALIVA,
        &beasts_b2::ROT_BREATH,
        &fantastic_b2::BLIGHT_BREATH,
        &mundane_b2::SEPTIC_SALIVA,
    ];
    for d in wood {
        assert_eq!(d.element, Some(Element::Wood), "{}", d.name);
        assert!(!d.affinity_only, "{}", d.name);
        assert_eq!(d.attack_element(), Some(Element::Wood), "{}", d.name);
    }
    let all = every_part();
    let others: Vec<&PartDef> =
        all.iter().copied().filter(|d| poisons(d) && !wood.iter().any(|w| std::ptr::eq(*w, *d))).collect();
    assert!(others.len() >= 10, "{} other poison sources", others.len());
    for d in others {
        assert_eq!(d.attack_element(), None, "{} poisons but is elemental", d.name);
    }
}

#[test]
fn a_poison_takes_its_parts_element() {
    use crate::game::el_test_inflict as inflict_with_element;
    let plain = Inflict::new(StatusKind::Poison, 1, 3);
    assert_eq!(inflict_with_element(plain, &mundane_b2::SEPTIC_SALIVA).element, Some(Element::Wood));
    assert_eq!(inflict_with_element(plain, &HUMAN_TORSO).element, None);
    // Another element already on it stays; other kinds are untouched.
    let water = plain.with_element(Element::Water);
    assert_eq!(inflict_with_element(water, &mundane_b2::SEPTIC_SALIVA), water);
    let slow = Inflict::new(StatusKind::Slow, 10, 3);
    assert_eq!(inflict_with_element(slow, &mundane_b2::SEPTIC_SALIVA), slow);
}

#[test]
fn a_bite_lent_septic_saliva_poisons_with_wood() {
    let mut g = human_game(31);
    toughen(&mut g);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    let head = g.actors[e].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    graft(&mut g, e, &mundane_b2::SEPTIC_SALIVA, Some(head));
    let atk = bite(&g, e);
    // The panels name the element of the lent bite (finding 7).
    assert_eq!(atk.element, None);
    assert_eq!(attack_element_of(&g.actors[e].body, &atk), Some(Element::Wood));
    let torso = find(&g.player().body, &HUMAN_TORSO);
    assert!(g.test_strike(e, 0, &atk, Some(torso)).is_some_and(|d| d > 0), "{:?}", g.log);
    assert!(g.player().status.has(StatusKind::Poison), "{:?}", g.log);
    assert_eq!(g.player().status.poison_element, Some(Element::Wood));

    // A plain venomous bite stays plain.
    let mut g = human_game(32);
    toughen(&mut g);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    let head = g.actors[e].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
    graft(&mut g, e, extra_with(ExtraEffect::BiteInflict(Inflict::new(StatusKind::Poison, 1, 3))), Some(head));
    let atk = bite(&g, e);
    let torso = find(&g.player().body, &HUMAN_TORSO);
    assert!(g.test_strike(e, 0, &atk, Some(torso)).is_some_and(|d| d > 0), "{:?}", g.log);
    assert!(g.player().status.has(StatusKind::Poison));
    assert_eq!(g.player().status.poison_element, None);
}

// ---- 2. Poison spread when its owner dies ----

#[test]
fn a_poison_that_kills_its_owner_stops_there() {
    // Two rats with the same part ids (one body cloned), so a point meant
    // for the first can't land on the second by its id.
    let mut g = human_game(33);
    let body = Species::Rat.body(&mut crate::body::IdGen::default());
    let id = g.add_test_creature(Species::Rat, body.clone(), (4, 4));
    let other_id = g.add_test_creature(Species::Rat, body, (8, 8));
    assert_eq!(g.actors.iter().position(|a| a.id == id), Some(1));
    for a in g.actors.iter_mut().skip(1) {
        a.energy = -1_000_000;
    }
    let other = g.actors.iter().position(|a| a.id == other_id).unwrap();
    for p in g.actors[other].body.parts.iter_mut() {
        p.hp = 100_000;
    }
    let before: i32 = g.actors[other].body.parts.iter().map(|p| p.hp).sum();
    // Every part of the first rat Earth at 1 HP: a Wood poison destroys
    // them, killing it partway through.
    for p in g.actors[1].body.parts.iter_mut() {
        p.def = elemented(p.def, Element::Earth, p.def.size);
        p.hp = 1;
    }
    give(&mut g, 1, StatusKind::Poison, 200, 3);
    g.actors[1].status.poison_element = Some(Element::Wood);
    g.end_turn_effects(id);
    assert!(g.actor(id).is_none(), "the rat died: {:?}", g.log);
    let o = g.actor(other_id).expect("the other rat lives");
    assert_eq!(o.body.parts.iter().map(|p| p.hp).sum::<i32>(), before, "{:?}", g.log);
}

// ---- 3. A healing hit on a whole part ----

#[test]
fn a_healing_hit_on_a_whole_part_mends_nothing_and_says_so() {
    // Fire 50 against metal: S 50, multiplier -0.5 (hits heal from 34).
    static FIRE_50: PartDef = PartDef {
        name: "test fire heap",
        category: Category::Extra,
        max_hp: 3,
        size: 50,
        element: Some(Element::Fire),
        ..BLANK
    };
    let mut g = human_game(34);
    graft(&mut g, 0, &FIRE_50, None);
    let e = sturdy(&mut g, Species::Hound, (4, 4));
    let t = find(&g.player().body, &HUMAN_TORSO);
    let max = g.player().body.part(t).unwrap().max_hp();
    g.actors[0].body.part_mut(t).unwrap().hp = max;
    let mut atk = bite(&g, e);
    atk.damage = (4, 4);
    atk.element = Some(Element::Metal);
    assert_eq!(g.test_strike(e, 0, &atk, Some(t)), Some(0), "{:?}", g.log);
    assert!(logged(&g, "The metal mends your human torso, but it is already whole."), "{:?}", g.log);
    assert!(!logged(&g, "for 0 metal"), "{:?}", g.log);
    assert_eq!(g.player().body.part(t).unwrap().hp, max);
}

// ---- 4. Mulch and rotting parts ----

#[test]
fn heal_all_prices_and_logs_without_rotting_parts() {
    let mut g = human_game(35);
    let arm = find(&g.player().body, &HUMAN_ARM);
    let hand = find(&g.player().body, &HUMAN_HAND);
    for id in [arm, hand] {
        g.actors[0].body.part_mut(id).unwrap().hp = 1;
    }
    assert!(g.inflict(0, Inflict::new(StatusKind::Rotting, 1, 5), "test", "the test", Some(arm)));
    let hand_cost = g.player().body.part(hand).unwrap().heal_cost();
    assert_eq!(g.heal_all_parts(), vec![hand]);
    assert_eq!(g.heal_all_cost_now(), hand_cost);
    assert_eq!(
        crate::ui::body_screen::heal_all_hint(&g).unwrap(),
        format!("Shift+H: heal all ({hand_cost} mulch, skips rotting)")
    );
    g.mulch = hand_cost;
    assert!(g.player_act(Action::HealAll), "{:?}", g.log);
    assert_eq!(g.mulch, 0);
    assert!(logged(&g, "Your rotting part takes none."), "{:?}", g.log);
    assert_eq!(g.player().body.part(arm).unwrap().hp, 1);
    // Only the rotting part left hurt: nothing to buy.
    assert_eq!(g.heal_all_cost_now(), 0);
    assert_eq!(
        crate::ui::body_screen::heal_all_hint(&g).unwrap(),
        "Shift+H: heal all (rotting parts won't take mulch)"
    );
}

// ---- 5. Element pick's convertibility ----

#[test]
fn element_pick_spares_heads_with_elemental_bites_and_foreign_statuses() {
    use crate::mutate::test_convertible as convertible;
    let mut body = Species::Hound.body(&mut crate::body::IdGen::default());
    let head = body.parts.iter().find(|p| p.category() == Category::Head).unwrap();
    let (head, head_def) = (head.id, head.def);
    assert!(convertible(&body, head, head_def, Element::Fire));
    // A child extra lends the bite Wood: the head stays as it is.
    let mut ids = crate::body::IdGen::after(&body);
    body.add(crate::body::Part::grown(ids.next(), &mundane_b2::SEPTIC_SALIVA), Some(head));
    assert!(!convertible(&body, head, head_def, Element::Fire));
    // A neutral part that burns: Fire only.
    let burner = extra_with(ExtraEffect::StrikeInflict(Inflict::new(StatusKind::Burning, 1, 2)));
    let id = body.parts.last().unwrap().id;
    assert!(!convertible(&body, id, burner, Element::Water));
    assert!(convertible(&body, id, burner, Element::Fire));
}

// ---- 6. A self-inflicted downside is scaled once ----

#[test]
fn an_on_use_downside_is_scaled_by_affinity_once() {
    let mut g = human_game(36);
    // Water 32: fire statuses at 0.5 (27% at 9 points, then 1% a point).
    let p = &mut g.actors[0].body.parts[0];
    p.def = elemented(p.def, Element::Water, 32);
    assert!((g.player().body.net_affinity().status_multiplier(Element::Fire) - 0.5).abs() < 1e-5);
    let gland = graft(&mut g, 0, extra_with(ExtraEffect::OnUse(Inflict::new(StatusKind::Burning, 2, 4))), None);
    // Power 1, 2 turns, 50% chance, rolled once and quietly.
    let mut landed = 0;
    for _ in 0..40 {
        g.test_use_downside(0, gland);
        if let Some(s) = g.player().status.get(StatusKind::Burning) {
            assert_eq!((s.power, s.turns), (1, 2), "{:?}", g.log);
            landed += 1;
        }
        g.actors[0].status.list.clear();
    }
    assert!((5..35).contains(&landed), "landed {landed} of 40");
    assert!(!logged(&g, "misses its mark"), "{:?}", g.log);
}

// ---- 8. The Freezing log shows the total ----

#[test]
fn the_freezing_log_shows_the_total() {
    let mut g = human_game(37);
    let chill = Inflict::new(StatusKind::Freezing, 1, 3);
    assert!(g.inflict(0, chill, "test", "the test", None));
    assert!(g.inflict(0, chill, "test", "the test", None));
    assert!(logged(&g, "You are chilled by the test (-20 speed, frozen at 3, 3 turns)."), "{:?}", g.log);
}

// ---- 9. Auras never freeze ----

#[test]
fn a_freezing_aura_slows_but_never_freezes() {
    let mut g = human_game(38);
    sturdy_east(&mut g, Species::Rat, 1);
    let aura = ExtraEffect::Aura(1, Inflict::new(StatusKind::Freezing, 3, 1));
    graft(&mut g, 1, extra_with(aura), None);
    let lines: Vec<String> = g.status_lines(g.player()).into_iter().map(|l| l.text).collect();
    assert!(lines.iter().any(|l| l.starts_with("Freezing (-30 speed,")), "{lines:?}");
    assert!(lines.iter().all(|l| !l.contains("frozen")), "{lines:?}");
    assert!(!g.loses_turn(0));
    assert!(!aura.describe().contains("frozen"), "{}", aura.describe());
}

// ---- 10. Thorns lines are coloured ----

#[test]
fn thorns_lines_mark_the_element() {
    let msg = "Your human hand takes 3 fire from the hound's ember skin.";
    let marks: Vec<(&str, Element)> =
        crate::ui::element_ui::element_marks(msg).into_iter().map(|(r, e)| (&msg[r], e)).collect();
    assert_eq!(marks, vec![("3 fire", Element::Fire)]);
}
