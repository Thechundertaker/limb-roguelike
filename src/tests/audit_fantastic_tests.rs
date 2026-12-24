//! Consistency audit (handoff/consistency-audit-handoff.md): tests for the fantastic fixes.

use crate::body::{self, AttackDef, Body, Category, DamageType, ExtraEffect, IdGen, PartDef};
use crate::creatures::mutation_extras::{self as mx, is_mutation_only};
use crate::creatures::rules_b2::{is_bleed_proof, is_poison_proof};
use crate::creatures::{
    self, beasts_b1, beasts_b2, beasts_d2, fantastic, humanoids_b1, humanoids_b2, humanoids_t3, mundane,
    mundane_ranged, oddities_b1, oddities_b2, serpents_b2, serpents_d2, undead_b2, undead_t3,
};
use crate::game::Species;
use crate::status::{Inflict, StatusKind};
use crate::test_util::{all_of, find, graft, heads, human_game, sturdy, toughen};

fn body_of(s: Species) -> Body {
    s.body(&mut IdGen::default())
}

/// Whether `body` has a part made from `def`.
fn carries(body: &Body, def: &'static PartDef) -> bool {
    body.parts.iter().any(|p| std::ptr::eq(p.def, def))
}

/// The part made from `child` sits in a slot of a part made from `holder`.
fn grows_on(body: &Body, child: &'static PartDef, holder: &'static PartDef) -> bool {
    all_of(body, holder)
        .into_iter()
        .any(|h| body.children(h).into_iter().any(|c| body.part(c).is_some_and(|p| std::ptr::eq(p.def, child))))
}

/// How many catalogue parts have this name.
fn named(name: &str) -> usize {
    body::ALL_PARTS.iter().filter(|d| d.name == name).count()
}

/// A part's own attack, as plain values.
fn attack_of(d: &PartDef) -> Option<(&'static str, (i32, i32), i32, DamageType)> {
    d.attack.as_ref().map(|a: &AttackDef| (a.verb, a.damage, a.size, a.kind))
}

/// A wing's effects but for how big a body it carries (`Flies`).
fn but_for_lift(d: &'static PartDef) -> Vec<&'static ExtraEffect> {
    d.extra.iter().filter(|e| !matches!(e, ExtraEffect::Flies(_))).collect()
}

/// Speed the body's extra effects add.
fn extra_speed(b: &Body) -> f32 {
    b.extra_sum(|e| if let ExtraEffect::Speed(x) = e { x } else { 0.0 })
}

/// Every status a body's parts can put on someone else (auras, bursts, on
/// a hit, on being struck, natural shots), not the ones it puts on itself.
fn statuses_given(body: &Body) -> Vec<StatusKind> {
    let mut out = Vec::new();
    for p in &body.parts {
        for e in p.def.extra {
            match e {
                ExtraEffect::Aura(_, i)
                | ExtraEffect::Burst(_, _, i)
                | ExtraEffect::OnStruck(i)
                | ExtraEffect::BiteInflict(i)
                | ExtraEffect::StrikeInflict(i) => out.push(i.kind),
                _ => {}
            }
        }
        if let Some(i) = p.def.ranged.as_ref().and_then(|r| r.inflict) {
            out.push(i.kind);
        }
    }
    out
}

// ---- Findings 1, 2, 6, 7, 13, 16: creatures carry their own part ----

#[test]
fn the_cyclops_head_holds_the_cyclops_eye() {
    let b = body_of(Species::Cyclops);
    assert!(grows_on(&b, &mx::CYCLOPS_EYE, &humanoids_b2::CYCLOPS_HEAD));
    assert_eq!(humanoids_b2::CYCLOPS_HEAD.vision, 10);
    assert_eq!(b.vision(), 8, "the eye takes 2 off the head's 10");
    assert!(!is_mutation_only(&mx::CYCLOPS_EYE));
}

#[test]
fn the_phoenix_wears_phoenix_feathers_not_a_crows_wings() {
    let b = body_of(Species::Phoenix);
    assert!(grows_on(&b, &mx::PHOENIX_FEATHERS, &creatures::PHOENIX_TORSO));
    assert!(!carries(&b, &creatures::FEATHERED_WINGS));
    assert!(!is_mutation_only(&mx::PHOENIX_FEATHERS));
}

#[test]
fn one_cerberus_head_has_the_hellhound_maw_and_its_bite_is_fire() {
    let mut g = human_game(1);
    let e = sturdy(&mut g, Species::Cerberus, (4, 4));
    let b = &g.actors[e].body;
    assert_eq!(all_of(b, &mx::HELLHOUND_MAW).len(), 1);
    assert!(grows_on(b, &mx::HELLHOUND_MAW, &beasts_d2::CERBERUS_HEAD));
    assert!(!is_mutation_only(&mx::HELLHOUND_MAW));
    let maw = find(b, &mx::HELLHOUND_MAW);
    let (head, _) = b.holder_of(maw).unwrap();
    let bites: Vec<_> = b.attacks().into_iter().filter(|a| a.verb == "bite").collect();
    assert_eq!(bites.len(), 3);
    for a in &bites {
        assert_eq!(g.attack_is_fire(e, a), a.source == head, "only the maw's own head bites with fire");
    }
}

#[test]
fn the_rock_kraken_has_the_ink_gland_and_only_the_octopus_an_ink_sac() {
    let b = body_of(Species::RockKraken);
    assert!(grows_on(&b, &mx::INK_SAC, &oddities_b2::KRAKEN_HEAD));
    assert!(!is_mutation_only(&mx::INK_SAC));
    assert_eq!(named("ink sac"), 1);
    assert_eq!(named("ink gland"), 1);
    assert!(statuses_given(&b).contains(&StatusKind::Blinded));
}

#[test]
fn the_spitting_cobra_has_a_hood() {
    let b = body_of(Species::SpittingCobra);
    assert!(grows_on(&b, &serpents_d2::COBRA_HOOD, &mundane_ranged::COBRA_HEAD));
    assert!(grows_on(&b, &mundane_ranged::SPITTING_FANGS, &mundane_ranged::COBRA_HEAD));
}

// ---- Finding 14: no blood, no poison ----

#[test]
fn lich_golem_wisp_and_gargoyle_cannot_bleed_or_be_poisoned() {
    for s in [Species::Lich, Species::StoneGolem, Species::WillOWisp, Species::Gargoyle] {
        let mut g = human_game(1);
        let e = sturdy(&mut g, s, (4, 4));
        assert!(is_poison_proof(&g.actors[e].body) && is_bleed_proof(&g.actors[e].body), "{}", s.name());
        assert!(!g.test_inflict(e, Inflict::new(StatusKind::Poison, 1, 3)), "{} poisoned", s.name());
        assert!(!g.test_inflict(e, Inflict::new(StatusKind::Bleed, 1, 3)), "{} bleeding", s.name());
    }
    assert!(carries(&body_of(Species::Lich), &undead_b2::BLOODLESS_BONES));
    assert!(carries(&body_of(Species::Lich), &undead_t3::STITCHING_KIT));
}

// ---- Findings 15, 42, 45: fire ----

#[test]
fn every_fire_shot_is_element_only_fire_and_may_set_its_target_burning() {
    let shots: [&PartDef; 4] =
        [&creatures::FIRE_GLAND, &creatures::FOX_FIRE, &oddities_b2::WISP_FIRE, &creatures::DRAGON_FIRE_GLAND];
    for d in shots {
        let r = d.ranged.as_ref().unwrap();
        // Element-only since elemental damage (it was blunt).
        assert_eq!(r.kind, DamageType::Elemental, "{}", d.name);
        assert!(d.element == Some(crate::element::Element::Fire), "{} is fire", d.name);
        let i = r.inflict.unwrap();
        assert_eq!(i.kind, StatusKind::Burning, "{}", d.name);
        assert!((25..=50).contains(&i.chance), "{}: {}%", d.name, i.chance);
    }
    // No attack or shot of a fire part of these species is sharp.
    for d in [&oddities_b2::WISP_GLOW, &oddities_b1::EMBER_SKIN, &creatures::FIRE_GLAND, &creatures::FOX_FIRE] {
        assert!(d.ranged.as_ref().is_none_or(|r| r.kind != DamageType::Sharp), "{}", d.name);
        assert!(d.attack.as_ref().is_none_or(|a| a.kind != DamageType::Sharp), "{}", d.name);
    }
    for s in [
        Species::Salamander,
        Species::WillOWisp,
        Species::Phoenix,
        Species::Cerberus,
        Species::Chimera,
        Species::Kitsune,
    ] {
        assert!(statuses_given(&body_of(s)).contains(&StatusKind::Burning), "{}", s.name());
    }
}

#[test]
fn a_drakes_fire_sometimes_sets_the_player_burning() {
    let mut burned = 0;
    for seed in 1..=120 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let e = sturdy(&mut g, Species::Drake, (5, 4));
        let gland = find(&g.actors[e].body, &creatures::FIRE_GLAND);
        g.fire_natural(e, 0, gland).unwrap();
        if g.player().status.has(StatusKind::Burning) {
            burned += 1;
        }
    }
    assert!(burned > 5 && burned < 60, "35% of the shots that hit: {burned} of 120 shots");
}

/// The troll gland is Wood, so its bane trigger is Metal (the element
/// that beats the body's strongest): a dullahan's metal slash shuts it
/// down, and the will-o'-wisp's fire, its old trigger, no longer does.
#[test]
fn a_dullahan_slash_shuts_a_troll_gland_and_wisp_fire_does_not() {
    let mut g = human_game(3);
    let gland = graft(&mut g, 0, &humanoids_b1::TROLL_GLAND, None);
    toughen(&mut g);
    let land = |g: &mut crate::game::Game, e: usize, atk: &crate::body::Attack| {
        assert!((0..40).any(|_| g.test_strike(e, 0, atk, None).is_some()), "{:?}", g.log);
    };
    let w = sturdy(&mut g, Species::WillOWisp, (5, 4));
    let fire = find(&g.actors[w].body, &oddities_b2::WISP_FIRE);
    let atk = g.actors[w].body.ranged_attacks().into_iter().find(|a| a.source == fire).unwrap();
    assert!(g.attack_is_fire(w, &atk));
    land(&mut g, w, &atk);
    assert_eq!(g.player().body.part(gland).unwrap().fire_doused, 0, "{:?}", g.log);
    let d = sturdy(&mut g, Species::Dullahan, (4, 5));
    let fist = find(&g.actors[d].body, &undead_t3::DULLAHAN_HAND);
    let atk = g.actors[d].body.attacks().into_iter().find(|a| a.source == fist).unwrap();
    assert_eq!(atk.element, Some(crate::element::Element::Metal));
    land(&mut g, d, &atk);
    assert!(g.player().body.part(gland).unwrap().fire_doused > 0, "{:?}", g.log);
}

#[test]
fn fear_weakness_exposure_and_blindness_come_from_natural_creatures() {
    for s in [Species::Dullahan, Species::Wendigo, Species::Lich, Species::Harpy] {
        assert!(statuses_given(&body_of(s)).contains(&StatusKind::Frightened), "{} frightens", s.name());
    }
    assert!(statuses_given(&body_of(Species::Lich)).contains(&StatusKind::Weakened));
    assert!(statuses_given(&body_of(Species::Ooze)).contains(&StatusKind::Exposed));
    assert!(statuses_given(&body_of(Species::RockKraken)).contains(&StatusKind::Blinded));
}

// ---- Finding 43: the withering hand ----

#[test]
fn a_lich_withers_bluntly_and_leaves_its_target_weakened() {
    let a = undead_t3::LICH_HAND.attack.as_ref().unwrap();
    assert_eq!((a.verb, a.kind), ("wither", DamageType::Blunt));
    let mut g = human_game(2);
    toughen(&mut g);
    let e = sturdy(&mut g, Species::Lich, (4, 4));
    let hand = find(&g.actors[e].body, &undead_t3::LICH_HAND);
    let atk = g.actors[e].body.attacks().into_iter().find(|a| a.source == hand).unwrap();
    for _ in 0..30 {
        g.test_strike(e, 0, &atk, None);
        if g.player().status.has(StatusKind::Weakened) {
            break;
        }
    }
    let w = g.player().status.get(StatusKind::Weakened).expect("weakened within 30 blows");
    assert_eq!((w.power, w.source), (1, "lich"));
}

// ---- Findings 26, 30, 31: wings and antlers ----

#[test]
fn wing_limbs_leap_and_take_no_hand() {
    for (s, wing) in [
        (Species::Wyvern, &serpents_b2::WYVERN_WING),
        (Species::Vouivre, &serpents_b2::VOUIVRE_WING),
        (Species::Peryton, &beasts_b2::PERYTON_WING),
    ] {
        assert!(wing.slots.is_empty(), "{} has no slot", wing.name);
        assert!(wing.extra.iter().any(|e| matches!(e, ExtraEffect::Leap(..))), "{} leaps", wing.name);
        let mut b = body_of(s);
        assert!(b.leaping_part().is_some(), "{} leaps", s.name());
        // Tear both wings off and the leap goes with them.
        for w in all_of(&b, wing) {
            b.sever(w);
        }
        assert!(b.leaping_part().is_none(), "a wingless {} does not leap", s.name());
    }
    assert!(humanoids_b1::HARPY_WING_ARM.slots.is_empty());
}

#[test]
fn shared_parts_fit_the_body_that_carries_them() {
    let imp = body_of(Species::Imp);
    assert!(carries(&imp, &fantastic::SMALL_LEATHER_WINGS) && !carries(&imp, &creatures::LEATHER_WINGS));
    assert!(fantastic::SMALL_LEATHER_WINGS.size <= humanoids_b1::IMP_TORSO.size);
    assert_eq!(
        but_for_lift(&fantastic::SMALL_LEATHER_WINGS),
        but_for_lift(&creatures::LEATHER_WINGS),
        "the same flight"
    );

    let dragon = body_of(Species::Dragon);
    assert!(carries(&dragon, &creatures::DRAGON_WINGS) && !carries(&dragon, &creatures::LEATHER_WINGS));
    // The dragon's and the roc's own wings are the great ones but for
    // carrying a size 5 body.
    for (own, great) in [
        (&creatures::DRAGON_WINGS, &creatures::GREAT_LEATHER_WINGS),
        (&creatures::beasts_b3::ROC_WINGS, &creatures::GREAT_FEATHERED_WINGS),
    ] {
        assert_eq!(but_for_lift(own), but_for_lift(great));
        assert_eq!(
            (own.max_hp, own.size, creatures::points::formula_points(own)),
            (great.max_hp, great.size, creatures::points::formula_points(great))
        );
        assert!(own.extra.contains(&ExtraEffect::Flies(5)) && great.extra.contains(&ExtraEffect::Flies(4)));
    }
    assert!(creatures::GREAT_LEATHER_WINGS.max_hp > creatures::LEATHER_WINGS.max_hp);
    assert!(creatures::GREAT_LEATHER_WINGS.size > creatures::LEATHER_WINGS.size);

    // The size 4 fliers carry great wings: the same flight on a part
    // with HP fit for the body, not a bat's or an owl's 3.
    let manticore = body_of(Species::Manticore);
    assert!(carries(&manticore, &creatures::GREAT_LEATHER_WINGS) && !carries(&manticore, &creatures::LEATHER_WINGS));
    assert_eq!(
        but_for_lift(&creatures::GREAT_LEATHER_WINGS),
        but_for_lift(&creatures::LEATHER_WINGS),
        "the same flight"
    );
    for s in [Species::Griffin, Species::Hippogriff, Species::Thunderbird] {
        let b = body_of(s);
        assert!(
            carries(&b, &creatures::GREAT_FEATHERED_WINGS) && !carries(&b, &creatures::FEATHERED_WINGS),
            "{}",
            s.name()
        );
    }
    assert_eq!(
        but_for_lift(&creatures::GREAT_FEATHERED_WINGS),
        but_for_lift(&creatures::FEATHERED_WINGS),
        "the same flight"
    );
    assert!(creatures::GREAT_FEATHERED_WINGS.max_hp > creatures::FEATHERED_WINGS.max_hp);
    assert!(creatures::GREAT_FEATHERED_WINGS.size > creatures::FEATHERED_WINGS.size);
    // No size 4 or 5 body flies on a 3 HP leather or feathered wing.
    for s in Species::ALL {
        let b = body_of(s);
        let size = b.parts.iter().map(|p| p.def.size).max().unwrap_or(0);
        let wings = |p: &&body::Part| {
            p.category() == Category::Extra
                && (p.name().ends_with("leather wings") || p.name().ends_with("feathered wings"))
        };
        for p in b.parts.iter().filter(wings) {
            assert!(
                size < 4 || p.def.max_hp > 3,
                "{}: {} ({} HP) on a size {size} body",
                s.name(),
                p.name(),
                p.def.max_hp
            );
        }
    }

    let jack = body_of(Species::Jackalope);
    assert!(
        grows_on(&jack, &beasts_b1::SMALL_ANTLERS, &beasts_b1::JACKALOPE_HEAD) && !carries(&jack, &creatures::ANTLERS)
    );
    assert_eq!(beasts_b1::SMALL_ANTLERS.size, 1);
    assert!(grows_on(&jack, &creatures::LONG_EARS, &beasts_b1::JACKALOPE_HEAD), "a rabbit's ears");
}

// ---- Findings 35, 36, 37, 39, 40: numbers against peers ----

#[test]
fn higher_tiers_bite_at_least_as_hard() {
    let dmg = |d: &PartDef| d.attack.as_ref().unwrap().damage;
    let (cobra, basilisk) = (dmg(&mundane_ranged::COBRA_HEAD), dmg(&serpents_d2::BASILISK_HEAD));
    assert!(cobra.0 < basilisk.0 && cobra.1 < basilisk.1, "cobra {cobra:?} under basilisk {basilisk:?}");
    assert!(Species::SpittingCobra.tier() < Species::Basilisk.tier());
    let (cock, phoenix) = (dmg(&beasts_b1::COCKATRICE_HEAD), dmg(&creatures::PHOENIX_HEAD));
    assert!(cock.0 < phoenix.0 && cock.1 < phoenix.1, "cockatrice {cock:?} under phoenix {phoenix:?}");
    // The dragon's bite is the hardest of the four-legged tier 5 heads.
    let dragon = dmg(&creatures::DRAGON_HEAD);
    for d in
        [&beasts_d2::CERBERUS_HEAD, &serpents_d2::HYDRA_HEAD, &beasts_b1::MANTICORE_HEAD, &humanoids_t3::SPHINX_HEAD]
    {
        assert!(dmg(d).1 < dragon.1, "{}", d.name);
    }
}

#[test]
fn paws_feet_legs_hands_and_heads_match_their_peers() {
    assert_eq!(attack_of(&humanoids_b1::WEREWOLF_PAW), attack_of(&mundane::WOLF_PAW), "the wolf's scratch");
    assert!(beasts_b1::KITSUNE_PAW.attack.is_some());
    assert!(oddities_b2::GOLEM_HEAD.max_hp >= 12, "a size 3 head");
    assert_eq!(humanoids_b1::MINOTAUR_HEAD.name, "minotaur head");
    assert_eq!(named("minotaur bull head"), 0);
    assert_eq!(humanoids_b1::TROLL_HAND.size, humanoids_b1::YETI_HAND.size);
    assert_eq!(humanoids_b1::TROLL_HAND.size, humanoids_b2::CYCLOPS_HAND.size);
    assert!(creatures::DRAGON_HEAD.accuracy > 2.0 && beasts_d2::CERBERUS_HEAD.accuracy > 2.0);
    assert_eq!(beasts_b1::UNICORN_LEG.lower_speed, mundane::HORSE_LEG.lower_speed);
    assert_eq!(beasts_b1::UNICORN_LEG.lower_evasion, mundane::HORSE_LEG.lower_evasion);
    assert_eq!(attack_of(&beasts_b1::JACKALOPE_FOOT), attack_of(&mundane::RABBIT_FOOT));
}

// ---- Findings 41, 44: verbs and names ----

#[test]
fn verbs_keep_one_damage_type_on_fantastic_bodies() {
    #[rustfmt::skip]
    let mine = [
        Species::Griffin, Species::Hippogriff, Species::Imp, Species::Jackalope, Species::Minotaur, Species::Unicorn,
        Species::Chupacabra, Species::Salamander, Species::Ooze, Species::Ghoul, Species::Gargoyle, Species::Troll,
        Species::Werewolf, Species::Pixie, Species::Cockatrice, Species::Harpy, Species::Mandrake, Species::Drake,
        Species::Kitsune, Species::Manticore, Species::Yeti, Species::Centaur, Species::Basilisk, Species::Naga,
        Species::Cerberus, Species::Chimera, Species::Hydra, Species::Kappa, Species::Dragon, Species::Phoenix,
        Species::WillOWisp, Species::Zombie, Species::Skeleton, Species::Myconid, Species::Amphisbaena, Species::Peryton,
        Species::Mimic, Species::Barghest, Species::Vouivre, Species::Catoblepas, Species::Wendigo, Species::Wyvern,
        Species::Cyclops, Species::Owlbear, Species::Nuckelavee, Species::RockKraken, Species::StoneGolem,
        Species::Treant, Species::Sandworm, Species::Sphinx, Species::Lich, Species::Dullahan, Species::Rakshasa,
        Species::ThreeHeadedOgre, Species::SpittingCobra, Species::Thunderbird,
    ];
    for s in mine {
        for p in &body_of(s).parts {
            let Some(a) = p.def.attack.as_ref() else { continue };
            match a.verb {
                "gore" | "bite" | "nip" | "claw" => assert_eq!(a.kind, DamageType::Sharp, "{} {}", s.name(), p.name()),
                "butt" | "lash" => assert_eq!(a.kind, DamageType::Blunt, "{} {}", s.name(), p.name()),
                _ => {}
            }
        }
    }
    assert_eq!(undead_b2::ZOMBIE_HAND.attack.as_ref().unwrap().kind, DamageType::Sharp);
    assert_eq!(beasts_b1::DORSAL_SPINES.extra[0], ExtraEffect::Thorns { damage: 1, sharp: true });
}

#[test]
fn names_say_what_the_part_is() {
    // The wendigo's antlers are their own part, so the skull is a skull.
    let w = body_of(Species::Wendigo);
    assert_eq!(undead_b2::WENDIGO_SKULL.name, "wendigo skull");
    assert!(grows_on(&w, &undead_b2::WENDIGO_ANTLERS, &undead_b2::WENDIGO_SKULL));
    // No part of these species is called a gauntlet: that is gear.
    assert_eq!(undead_t3::DULLAHAN_HAND.name, "dullahan fist");
    assert_eq!(named("dullahan gauntlet"), 0);
    // The acid membrane has acid.
    assert!(oddities_b1::ACID_MEMBRANE
        .extra
        .iter()
        .any(|e| matches!(e, ExtraEffect::OnStruck(i) if i.kind == StatusKind::Exposed)));
    for n in ["ink sac", "cobra hood", "wisp fire", "small antlers", "small leather wings", "great leather wings"] {
        assert_eq!(named(n), 1, "{n}");
    }
    assert_eq!(named("stoop feathers"), 0, "the peryton's leap is on its wings");
}

// ---- Finding 24 (widened): anatomy ----

#[test]
fn every_horse_body_has_a_horse_tail() {
    for s in [Species::Horse, Species::Centaur, Species::Hippogriff, Species::Unicorn, Species::Nuckelavee] {
        let b = body_of(s);
        assert!(
            b.parts.iter().any(|p| p.category() == Category::Extra && p.name().contains("tail")),
            "{} has no tail",
            s.name()
        );
    }
    let n = body_of(Species::Nuckelavee);
    assert!(grows_on(&n, &creatures::HORSE_TAIL, &beasts_b2::NUCKELAVEE_TORSO));
}

#[test]
fn bodies_follow_their_myths() {
    // A harpy's arms are its wings: no second pair on its back, and each
    // wing arm carries half the flight.
    let h = body_of(Species::Harpy);
    assert_eq!(all_of(&h, &humanoids_b1::HARPY_WING_ARM).len(), 2);
    assert!(!carries(&h, &creatures::FEATHERED_WINGS));
    let mut one = body_of(Species::Harpy);
    let w = find(&one, &humanoids_b1::HARPY_WING_ARM);
    one.sever(w);
    assert!(extra_speed(&h) > extra_speed(&one) && extra_speed(&one) > 0.0);

    // Horse-bodied creatures have a horse's tail.
    assert!(grows_on(&body_of(Species::Unicorn), &creatures::HORSE_TAIL, &beasts_b1::UNICORN_TORSO));
    assert!(grows_on(&body_of(Species::Hippogriff), &creatures::HORSE_TAIL, &beasts_b1::HIPPOGRIFF_TORSO));
    assert!(!carries(&body_of(Species::Griffin), &creatures::HORSE_TAIL), "a griffin's back half is a lion");

    // Head counts.
    let count = |s: Species| heads(&body_of(s)).len();
    assert_eq!(count(Species::Cerberus), 3);
    assert_eq!(count(Species::Chimera), 3);
    assert_eq!(count(Species::Hydra), 5);
    assert_eq!(count(Species::ThreeHeadedOgre), 3);
    assert_eq!(count(Species::Amphisbaena), 2);
    assert_eq!(count(Species::Nuckelavee), 2);

    // Sphinx wings are no smaller than other wings.
    assert_eq!(humanoids_t3::SPHINX_WINGS.size, creatures::FEATHERED_WINGS.size);
    // Every species but the human still has at least one extra.
    for s in Species::ALL {
        if s.key() != "human" {
            assert!(body_of(s).parts.iter().any(|p| p.category() == Category::Extra), "{}", s.name());
        }
    }
}
