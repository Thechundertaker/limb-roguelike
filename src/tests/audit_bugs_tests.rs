//! Consistency audit (handoff/consistency-audit-handoff.md): tests for the bugs fixes.

use crate::body::{self, Body, Category, DamageType, ExtraEffect, IdGen, LimbPos, PartDef};
use crate::creatures::mutation_extras::is_mutation_only;
use crate::creatures::{self, arthropods_b2 as ar, bugs, young};
use crate::game::Species;
use crate::status::{Inflict, StatusKind};
use crate::test_util::{human_game, toughen};

fn species(name: &str) -> Species {
    *Species::ALL.iter().find(|s| s.name() == name).unwrap_or_else(|| panic!("no species {name}"))
}

fn body_of(name: &str) -> Body {
    species(name).body(&mut IdGen::default())
}

fn limbs(b: &Body, pos: LimbPos) -> usize {
    b.parts.iter().filter(|p| p.category() == Category::Limb && p.pos == pos).count()
}

fn has_part(b: &Body, name: &str) -> bool {
    b.parts.iter().any(|p| p.name() == name)
}

fn part_named(name: &str) -> Option<&'static PartDef> {
    body::ALL_PARTS.iter().copied().find(|d| d.name == name)
}

/// Finding 24 (widened): every arthropod walks on the right number of
/// legs. (walking legs, arms or forelimbs that are not walked on).
#[test]
fn arthropods_have_the_right_number_of_legs() {
    let insects_six = [
        "giant beetle",
        "giant ant",
        "giant dung beetle",
        "giant stag beetle",
        "giant cricket",
        "giant dragonfly",
        "giant termite",
        "giant bee",
        "giant rhinoceros beetle",
        "giant earwig",
        "giant flea",
        "giant grasshopper",
        "giant cockroach",
        "giant butterfly",
        "giant bombardier beetle",
        "giant cicada",
        "giant firefly",
        "giant moth",
        "giant mosquito",
        "giant fire ant",
        "giant wasp",
        "giant hornet",
        "giant silverfish",
        "giant stick insect",
        "giant locust",
        "giant assassin bug",
        "giant velvet ant",
        "giant antlion",
        "giant tiger beetle",
        "giant hercules beetle",
    ];
    for name in insects_six {
        let b = body_of(name);
        assert_eq!((limbs(&b, LimbPos::Lower), limbs(&b, LimbPos::Upper)), (6, 0), "{name}");
    }
    // (species, walking legs, arms): insects with raptorial or digging
    // forelegs have six limbs in all; arachnids walk on eight; crabs,
    // lobsters and shrimps on eight beside their claws.
    let others = [
        ("giant mantis", 4, 2),
        ("giant mole cricket", 4, 2),
        ("giant water bug", 4, 2),
        ("giant spider", 8, 0),
        ("giant bolas spider", 8, 0),
        ("giant tarantula", 8, 0),
        ("giant wolf spider", 8, 0),
        ("giant trapdoor spider", 8, 0),
        ("giant tick", 8, 0),
        ("spiderling", 8, 0),
        ("giant scorpion", 8, 2),
        ("giant vinegaroon", 8, 2),
        ("giant camel spider", 8, 2),
        ("crab", 8, 2),
        ("giant coconut crab", 8, 2),
        ("giant lobster", 8, 2),
        ("giant pistol shrimp", 8, 0),
        ("giant mantis shrimp", 6, 2),
        ("giant horseshoe crab", 10, 0),
        ("giant eurypterid", 8, 2),
        ("giant woodlouse", 14, 0),
        ("giant isopod", 14, 0),
        ("giant centipede", 14, 0),
        ("giant millipede", 20, 0),
        // Six true legs and five pairs of prolegs.
        ("giant caterpillar", 16, 0),
    ];
    for (name, legs, arms) in others {
        let b = body_of(name);
        assert_eq!((limbs(&b, LimbPos::Lower), limbs(&b, LimbPos::Upper)), (legs, arms), "{name}");
    }
}

/// Finding 24: the crab and the scorpion keep both clawed arms on their
/// wider bodies, and the vinegaroon's front pair are feelers.
#[test]
fn crab_and_scorpion_keep_their_claws() {
    for (name, claw) in [("crab", "crab claw"), ("giant scorpion", "giant scorpion pincer")] {
        let b = body_of(name);
        let claws: Vec<_> = b.parts.iter().filter(|p| p.name() == claw).collect();
        assert_eq!(claws.len(), 2, "{name}");
        for c in claws {
            let arm = b.parent(c.id).expect("a claw sits on an arm");
            assert_eq!((arm.category(), arm.pos), (Category::Limb, LimbPos::Upper), "{name}");
        }
        assert_eq!(b.attacks().iter().filter(|a| a.verb == "pinch").count(), 2, "{name}");
    }
    let v = body_of("giant vinegaroon");
    assert_eq!(v.parts.iter().filter(|p| std::ptr::eq(p.def, &ar::VINEGAROON_FEELER_LEG)).count(), 2);
    assert!(has_part(&body_of("giant scorpion"), "scorpion tail"));
}

/// Finding 24: the spiderling is a small wolf spider, with a weak dose of
/// its parent's poison.
#[test]
fn spiderling_has_a_weak_poison_bite() {
    let poison = |d: &PartDef| {
        d.extra.iter().find_map(|e| match e {
            ExtraEffect::BiteInflict(i) if i.kind == StatusKind::Poison => Some(*i),
            _ => None,
        })
    };
    let young = poison(&young::SPIDERLING_HEAD).expect("a poison bite");
    let parent = poison(&ar::WOLF_SPIDER_HEAD).expect("the wolf spider's poison bite");
    assert!(young.chance < parent.chance && young.turns <= parent.turns && young.power <= parent.power);
    assert!(body_of("spiderling").parts.iter().any(|p| p.category() == Category::Extra), "it keeps an extra");
}

/// Findings 3, 42 and 45: the bombardier beetle has the bombardier gland,
/// and there is no second copy for mutants only. Elemental damage (Chig
/// 12): the spray is element-only Wood and can leave its target rotting.
#[test]
fn bombardier_beetle_has_the_real_bombardier_gland() {
    let gland = &creatures::BOMBARDIER_GLAND;
    assert_eq!(gland.name, "bombardier gland");
    assert!(has_part(&body_of("giant bombardier beetle"), "bombardier gland"));
    assert!(!is_mutation_only(gland));
    assert_eq!(body::ALL_PARTS.iter().filter(|d| d.name == "bombardier gland").count(), 1);
    assert!(part_named("spray gland").is_none());
    assert!(gland.element == Some(crate::element::Element::Wood));
    let shot = gland.ranged.as_ref().expect("a spray");
    assert_eq!(shot.kind, DamageType::Elemental);
    let burn = shot.inflict.expect("it rots");
    assert_eq!(burn.kind, StatusKind::Rotting);
    assert!((25..=50).contains(&burn.chance), "{}", burn.chance);
}

/// Finding 45: in play the spray leaves its target rotting on some hits
/// and not on others (Burning until elemental damage, Chig 12).
#[test]
fn bombardier_spray_sets_the_target_rotting_sometimes() {
    let (mut burned, mut fired) = (0, 0);
    for seed in 0..60 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let id = g.place_only_enemy(Species::GiantBombardierBeetle, (5, 4));
        let i = crate::test_util::index(&g, id);
        let gland = crate::test_util::find(&g.actors[i].body, &creatures::BOMBARDIER_GLAND);
        g.fire_natural(i, 0, gland).expect("the gland is ready");
        fired += 1;
        if g.player().status.has(StatusKind::Rotting) {
            burned += 1;
        }
    }
    assert!(burned > 0, "no spray of {fired} set the player rotting");
    assert!(burned < fired, "every spray set the player rotting");
}

/// Finding 12: the giant centipede bites, and its bite is venomous.
#[test]
fn giant_centipede_has_a_poison_bite() {
    let head = &bugs::CENTIPEDE_HEAD;
    assert_eq!(head.attack.as_ref().unwrap().verb, "bite");
    assert!(head.extra.contains(&ExtraEffect::BiteInflict(Inflict::new(StatusKind::Poison, 1, 3))));
}

/// Finding 25: the giant tiger beetle has an armoured shell and wings
/// like every other beetle.
#[test]
fn every_beetle_has_an_armoured_shell_and_wings() {
    for s in Species::ALL.iter().filter(|s| s.name().ends_with("beetle")) {
        let b = s.body(&mut IdGen::default());
        let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
        assert!(torso.def.armored && torso.name().ends_with("shell"), "{}: {}", s.name(), torso.name());
        assert!(has_part(&b, "giant beetle wings"), "{}", s.name());
    }
    assert!(has_part(&body_of("giant tiger beetle"), "charging legs"));
}

/// Finding 49: a part called a shell is armoured; the cockroach has a
/// thorax.
#[test]
fn arthropod_shells_are_armoured() {
    assert_eq!(bugs::COCKROACH_THORAX.name, "giant cockroach thorax");
    assert!(!bugs::COCKROACH_THORAX.armored);
    for d in body::ALL_PARTS.iter().filter(|d| d.category == Category::Structural && d.name.ends_with("shell")) {
        assert!(d.armored, "{}", d.name);
    }
}

fn hi(d: &PartDef) -> i32 {
    d.attack.as_ref().unwrap().damage.1
}

/// Finding 35: the tier 2 vinegaroon no longer out-hits or outlasts the
/// tier 3 scorpion, and the tier 2 antlion no longer out-bites a dragon.
#[test]
fn lower_tier_arthropods_hit_no_harder_than_higher_tiers() {
    let pincer = part_named("giant scorpion pincer").unwrap();
    let carapace = part_named("giant scorpion carapace").unwrap();
    assert!(hi(&ar::VINEGAROON_PINCER) < hi(pincer));
    assert!(ar::VINEGAROON_TORSO.max_hp < carapace.max_hp);
    let snap = ar::ANTLION_HEAD.attack.as_ref().unwrap().damage;
    assert!(snap.0 <= 5 && snap.1 <= 8, "{snap:?}");
    assert!(snap.1 <= hi(part_named("giant stag beetle head").unwrap()));
}

/// Finding 40: the tier 5 eurypterid's grabbing claws are no weaker than
/// the tier 3 water bug's.
#[test]
fn eurypterid_claws_match_lesser_grabbing_claws() {
    let (big, small) =
        (ar::SPINED_CLAW.attack.as_ref().unwrap().damage, ar::RAPTOR_GRIP.attack.as_ref().unwrap().damage);
    assert!(big.0 >= small.0 && big.1 >= small.1, "{big:?} vs {small:?}");
}

/// Findings 38 and 41: the beetle's horn is a "beetle horn", and a gore is
/// sharp while a lash is blunt on every arthropod.
#[test]
fn beetle_horn_name_and_verb_damage_types() {
    assert_eq!(bugs::RHINO_HORN.name, "beetle horn");
    assert!(part_named("rhino horn").is_none());
    assert!(has_part(&body_of("giant rhinoceros beetle"), "beetle horn"));
    assert_eq!(bugs::RHINO_HORN.attack.as_ref().unwrap().kind, DamageType::Sharp);
    assert_eq!(ar::HERCULES_BEETLE_HEAD.attack.as_ref().unwrap().kind, DamageType::Sharp);
    // The spiked telson cuts, so it rakes rather than lashes.
    let telson = ar::TELSON_LASH.attack.as_ref().unwrap();
    assert_eq!((telson.verb, telson.kind), ("rake", DamageType::Sharp));
    for s in ["giant rhinoceros beetle", "giant hercules beetle", "giant eurypterid", "giant centipede"] {
        for p in body_of(s).parts.iter() {
            let Some(a) = p.def.attack.as_ref() else { continue };
            match a.verb {
                "gore" | "bite" | "nip" | "claw" => assert_eq!(a.kind, DamageType::Sharp, "{}", p.name()),
                "butt" | "lash" => assert_eq!(a.kind, DamageType::Blunt, "{}", p.name()),
                _ => {}
            }
        }
    }
}

/// Finding 44: names say what the part does.
#[test]
fn arthropod_extras_are_named_for_what_they_do() {
    // The water bug's poison works through its bite: saliva, not a spit.
    assert!(part_named("digestive spit").is_none());
    assert!(has_part(&body_of("giant water bug"), "digestive saliva"));
    assert!(ar::DIGESTIVE_SALIVA.ranged.is_none());
    // One pair of eyes on the eurypterid, with both effects.
    let e = body_of("giant eurypterid");
    assert_eq!(e.parts.iter().filter(|p| p.name().ends_with("eyes")).count(), 1);
    assert!(ar::SEA_SCORPION_EYES.extra.contains(&ExtraEffect::Accuracy(2.0)));
    assert!(ar::SEA_SCORPION_EYES.extra.contains(&ExtraEffect::Vision(3)));
    // The charge and the dodge no longer share a name.
    assert!(part_named("sprinter legs").is_none() && part_named("sprinting legs").is_none());
    assert_eq!(ar::CHARGING_LEGS.extra, &[ExtraEffect::Charge(3)]);
    assert_eq!(ar::DARTING_LEGS.extra, &[ExtraEffect::Evasion(2.0)]);
    assert!(has_part(&body_of("giant camel spider"), "darting legs"));
}

/// Finding 44: the flea's jumping legs are real jumping legs, like the
/// cricket's.
#[test]
fn flea_jumping_legs_jump() {
    let (jump, walk) = (&bugs::FLEA_JUMPING_LEG, &bugs::FLEA_LEG);
    assert!(jump.lower_speed >= 2.0 * walk.lower_speed, "{} vs {}", jump.lower_speed, walk.lower_speed);
    assert!(jump.lower_damage > 0.0 && jump.lower_evasion > walk.lower_evasion);
    let cricket = part_named("giant cricket jumping leg").unwrap();
    assert!(jump.lower_speed >= cricket.lower_speed);
}

/// Finding 54: slick scales take 1 off the first hit each turn, and say so.
#[test]
fn slick_scales_say_each_turn() {
    assert!(ar::SLICK_SCALES.extra.contains(&ExtraEffect::FirstHitArmour(1)));
    assert!(
        ar::SLICK_SCALES.extra_text().contains("the first hit each turn deals 1 less"),
        "{}",
        ar::SLICK_SCALES.extra_text()
    );
}

/// Every arthropod keeps at least one extra after the audit's changes.
#[test]
fn changed_arthropods_keep_an_extra() {
    for name in [
        "crab",
        "giant scorpion",
        "spiderling",
        "giant tiger beetle",
        "giant vinegaroon",
        "giant eurypterid",
        "giant bombardier beetle",
        "giant water bug",
        "giant cockroach",
        "giant pistol shrimp",
        "giant caterpillar",
    ] {
        assert!(body_of(name).parts.iter().any(|p| p.category() == Category::Extra), "{name}");
    }
}

// ---- Finding 27: the leap sits on the legs that leap ----

#[test]
fn the_locust_and_the_grasshopper_leap_with_their_jumping_legs() {
    for (species, leg, leap) in [
        (Species::GiantLocust, &ar::LOCUST_JUMPING_LEG, (4, 5)),
        (Species::GiantGrasshopper, &bugs::GRASSHOPPER_JUMPING_LEG, (2, 3)),
    ] {
        let mut b = species.body(&mut IdGen::default());
        assert_eq!(b.leap(), Some(leap), "{}", species.name());
        // No extra leaps for the legs, and it still has a real extra.
        let extras: Vec<&PartDef> = b.parts.iter().filter(|p| p.category() == Category::Extra).map(|p| p.def).collect();
        assert!(!extras.is_empty(), "{}", species.name());
        for d in &extras {
            assert!(!d.extra.is_empty() && !d.extra.iter().any(|e| matches!(e, ExtraEffect::Leap(..))), "{}", d.name);
        }
        let legs: Vec<_> = b.parts.iter().filter(|p| std::ptr::eq(p.def, leg)).map(|p| p.id).collect();
        assert_eq!(legs.len(), 2, "{}", species.name());
        b.sever(legs[0]);
        assert_eq!(b.leap(), Some(leap), "one jumping leg still leaps");
        b.sever(legs[1]);
        assert_eq!(b.leap(), None, "{}", species.name());
    }
    assert!(body::ALL_PARTS.iter().all(|d| d.name != "spring legs"));
    assert_eq!(bugs::HOPPER_WINGS.extra, &[ExtraEffect::Speed(5.0)]);
}
