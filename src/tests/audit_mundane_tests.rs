//! Consistency audit (handoff/consistency-audit-handoff.md): tests for the mundane fixes.

use crate::body::{self, Body, Category, DamageType, ExtraEffect, IdGen, LimbPos, PartDef};
use crate::creatures::mutation_extras::{is_mutation_only, MUTATION_ONLY_EXTRAS};
use crate::creatures::rules_b2::digs_in;
use crate::creatures::{self, beasts_b1, effects_d1, mundane, mundane_b2};
use crate::game::Species;
use crate::status::StatusKind;
use crate::test_util::{all_of, find};

/// Every real-world animal that is not an arthropod or a dinosaur.
const MUNDANE: &[&str] = &[
    "rat",
    "cat",
    "small dog",
    "hound",
    "ape",
    "bat",
    "eagle",
    "fox",
    "horse",
    "owl",
    "rabbit",
    "raccoon",
    "squirrel",
    "weasel",
    "wolf",
    "boar",
    "deer",
    "crocodile",
    "elephant",
    "frog",
    "goat",
    "bull",
    "badger",
    "lizard",
    "hedgehog",
    "porcupine",
    "bear",
    "tortoise",
    "lion",
    "toad",
    "skunk",
    "mole",
    "monkey",
    "snake",
    "crow",
    "spitting cobra",
    "llama",
    "armadillo",
    "vulture",
    "pangolin",
    "octopus",
    "mongoose",
    "ostrich",
    "wolverine",
    "hyena",
    "komodo dragon",
    "snapping turtle",
    "kangaroo",
    "cassowary",
    "reticulated python",
    "tiger",
    "rhinoceros",
    "gorilla",
    "moose",
    "walrus",
    "hippopotamus",
    "bison",
];

fn mundane_bodies() -> Vec<(&'static str, Body)> {
    let mut ids = IdGen::default();
    let all: Vec<(&'static str, Body)> =
        Species::ALL.iter().filter(|s| MUNDANE.contains(&s.name())).map(|s| (s.name(), s.body(&mut ids))).collect();
    assert_eq!(all.len(), MUNDANE.len(), "every listed animal is a species");
    all
}

fn body_of(name: &str) -> Body {
    mundane_bodies().into_iter().find(|(n, _)| *n == name).unwrap().1
}

fn count(b: &Body, cat: Category) -> usize {
    b.parts.iter().filter(|p| p.category() == cat).count()
}

fn extras(b: &Body) -> Vec<&'static PartDef> {
    b.parts.iter().filter(|p| p.category() == Category::Extra).map(|p| p.def).collect()
}

fn named(name: &str) -> Vec<&'static PartDef> {
    body::ALL_PARTS.iter().copied().filter(|d| d.name == name).collect()
}

// ---- Finding 4: the boar carries the charging tusks. ----

#[test]
fn boar_charges_with_its_tusks() {
    let boar = body_of("boar");
    let tusks = find(&boar, &mundane::BOAR_TUSKS);
    assert_eq!(mundane::BOAR_TUSKS.name, "charging tusks");
    assert_eq!(boar.charge_bonus(), 1);
    // No bleed on the charge since elemental damage: only Metal bleeds (Chig F5).
    assert!(boar.charge_statuses().is_empty());
    assert!(boar.attacks().iter().any(|a| a.source == tusks && a.verb == "gore" && a.damage_type == DamageType::Sharp));
    // One part of that name, and mutation no longer keeps a second copy.
    assert_eq!(named("charging tusks").len(), 1);
    assert!(!is_mutation_only(&mundane::BOAR_TUSKS));
    assert!(MUTATION_ONLY_EXTRAS.iter().all(|d| d.name != "charging tusks"));
}

// ---- Finding 5: the lion roars; a roar frightens. ----

#[test]
fn lion_roars_and_a_roar_frightens() {
    let lion = body_of("lion");
    let roar = find(&lion, &creatures::ROARING_LARYNX);
    let head = find(&lion, &mundane::LION_HEAD);
    assert_eq!(lion.parent(roar).map(|p| p.id), Some(head));
    assert_eq!(lion.parent(find(&lion, &creatures::MANE)).map(|p| p.id), Some(head));
    assert!(creatures::ROARING_LARYNX
        .extra
        .iter()
        .any(|e| matches!(e, ExtraEffect::Burst(_, _, i) if i.kind == StatusKind::Frightened)));
    assert_eq!(named("roaring larynx").len(), 1);
    assert!(!is_mutation_only(&creatures::ROARING_LARYNX));
    // No part of these animals is called a roar unless it frightens.
    for (name, b) in mundane_bodies() {
        for p in b.parts.iter().filter(|p| p.name().contains("roar")) {
            let frightens = p
                .def
                .extra
                .iter()
                .any(|e| matches!(e, ExtraEffect::Burst(_, _, i) if i.kind == StatusKind::Frightened));
            assert!(frightens, "{name}: {}", p.name());
        }
    }
}

// ---- Findings 8 and 35: the tortoise's shell and bite. ----

#[test]
fn tortoise_shell_is_armoured_and_its_bite_is_below_the_snapping_turtle() {
    let t = body_of("tortoise");
    let shell = find(&t, &mundane::TORTOISE_SHELL);
    assert_eq!(t.torso_armour(shell), 1);
    let snapper = body_of("snapping turtle");
    assert_eq!(snapper.torso_armour(find(&snapper, &mundane_b2::SNAPPING_TURTLE_SHELL)), 1);
    let snap = |b: &Body| b.attacks().into_iter().find(|a| a.verb == "snap").unwrap();
    let (mine, theirs) = (snap(&t), snap(&snapper));
    // Weaker at both ends (the tier re-sim brought 3-5 back up to 4-7).
    assert!(
        mine.damage.0 < theirs.damage.0 && mine.damage.1 < theirs.damage.1,
        "tortoise {:?} vs snapping turtle {:?}",
        mine.damage,
        theirs.damage
    );
    assert!(mine.size <= theirs.size);
    assert!(mundane::TORTOISE_HEAD.accuracy <= mundane_b2::SNAPPING_TURTLE_HEAD.accuracy);
}

// ---- Finding 10: the elephant has tusks; its feet stomp like its peers. ----

#[test]
fn elephant_gores_with_tusks_and_stomps_like_other_big_feet() {
    let e = body_of("elephant");
    let head = find(&e, &mundane::ELEPHANT_HEAD);
    let tusks = find(&e, &mundane::ELEPHANT_TUSKS);
    assert_eq!(e.parent(tusks).map(|p| p.id), Some(head));
    assert_eq!(e.parent(find(&e, &mundane::ELEPHANT_TRUNK)).map(|p| p.id), Some(head));
    let gore = e.attacks().into_iter().find(|a| a.source == tusks).unwrap();
    assert_eq!((gore.verb, gore.damage_type), ("gore", DamageType::Sharp));
    // Every foot of a size 4-5 animal here stays in the 1-3 band.
    for (name, b) in mundane_bodies() {
        if b.size_class() < 4 {
            continue;
        }
        for p in b.parts.iter().filter(|p| p.category() == Category::Appendage) {
            if let Some(a) = p.def.attack.as_ref().filter(|a| matches!(a.verb, "stomp" | "kick")) {
                assert!(a.damage.1 <= 3, "{name}: {} {:?}", p.name(), a.damage);
            }
        }
    }
}

// ---- Finding 11: diggers burrow. ----

#[test]
fn every_digging_animal_can_burrow() {
    for name in ["mole", "badger", "pangolin", "armadillo"] {
        let b = body_of(name);
        assert!(digs_in(&b), "{name}");
        // The digging is in the front claws (or one extra): never paid
        // for on all four feet.
        let diggers = b.parts.iter().filter(|p| p.def.extra.contains(&ExtraEffect::Burrow)).count();
        assert!((1..=2).contains(&diggers), "{name}: {diggers}");
    }
    // A part of these animals that says it digs does dig.
    for (name, b) in mundane_bodies() {
        for p in b.parts.iter().filter(|p| p.name().contains("digging") && p.category() != Category::Limb) {
            assert!(p.def.extra.contains(&ExtraEffect::Burrow), "{name}: {}", p.name());
        }
    }
    // The mole's hind legs end in feet now, not an empty slot.
    let mole = body_of("mole");
    assert_eq!(all_of(&mole, &effects_d1::MOLE_DIGGING_CLAW).len(), 2);
    assert_eq!(all_of(&mole, &effects_d1::MOLE_HIND_FOOT).len(), 2);
    // Without its front claws the badger can't dig.
    let mut badger = body_of("badger");
    for c in all_of(&badger, &mundane::BADGER_CLAW) {
        badger.sever(c);
    }
    assert!(!digs_in(&badger));
}

// ---- Finding 18: hands are hands. ----

#[test]
fn every_hand_is_an_upper_appendage_and_every_foot_a_lower_one() {
    for d in [&mundane_b2::GORILLA_HAND, &mundane_b2::KANGAROO_PAW, &mundane_b2::OCTOPUS_SUCKERS] {
        assert_eq!(d.natural, LimbPos::Upper, "{}", d.name);
        assert!(d.grasping && d.grip >= 1, "{}", d.name);
    }
    for (name, b) in mundane_bodies() {
        for p in b.parts.iter().filter(|p| p.category() == Category::Appendage) {
            let on = b.parent(p.id).unwrap().pos;
            if b.is_hand(p.id) {
                assert_eq!(p.def.natural, LimbPos::Upper, "{name}: {} holds gear but counts as a foot", p.name());
            }
            // The squirrel's hind paws are its front paws again (they
            // grip bark); everything else on a lower limb is a foot.
            // (And the octopus walks on four of its eight sucker arms.)
            if on == LimbPos::Lower && name != "squirrel" && name != "octopus" {
                assert_eq!(p.def.natural, LimbPos::Lower, "{name}: {} is a hand on a leg", p.name());
            }
        }
    }
    assert_eq!(all_of(&body_of("octopus"), &mundane_b2::OCTOPUS_SUCKERS).len(), 8);
    assert_eq!(body_of("gorilla").hands().len(), 2);
}

// ---- Findings 31 and 32: the bat's and the crow's wings. ----

#[test]
fn bat_flies_on_its_wing_arms_only_and_small_fliers_have_small_wings() {
    let bat = body_of("bat");
    assert!(bat.parts.iter().all(|p| !std::ptr::eq(p.def, &creatures::LEATHER_WINGS)), "wings counted once");
    assert_eq!(all_of(&bat, &mundane::BAT_WING_ARM).len(), 2);
    assert_eq!(mundane::BAT_WING_ARM.slots, &[] as &[Category], "nothing grafts onto a wing");
    // It still has an extra: echolocation, on the head.
    let echo = find(&bat, &creatures::ECHOLOCATION);
    assert_eq!(bat.parent(echo).map(|p| p.id), Some(find(&bat, &mundane::BAT_HEAD)));
    assert_eq!(bat.ranged_evasion(), 2);
    // The flight is in the wings: tearing one off costs speed.
    let before = bat.speed();
    let mut torn = bat.clone();
    torn.sever(all_of(&torn, &mundane::BAT_WING_ARM)[0]);
    assert!(torn.speed() < before, "{} -> {}", before, torn.speed());

    let crow = body_of("crow");
    find(&crow, &creatures::SMALL_FEATHERED_WINGS);
    let but_for_lift =
        |d: &'static PartDef| d.extra.iter().filter(|e| !matches!(e, ExtraEffect::Flies(_))).collect::<Vec<_>>();
    assert_eq!(
        but_for_lift(&creatures::SMALL_FEATHERED_WINGS),
        but_for_lift(&creatures::FEATHERED_WINGS),
        "same flight"
    );
    assert!(creatures::SMALL_FEATHERED_WINGS.max_hp < creatures::FEATHERED_WINGS.max_hp);
    // No part of a mundane animal is bigger than its torso. (The body's
    // size class may sit under its torso's: smaller heads and limbs pull
    // it down, `Body::size_class`.)
    for (name, b) in mundane_bodies() {
        let torso = b.parts.iter().filter(|p| p.category() == Category::Structural).map(|p| p.def.size).max().unwrap();
        assert!(b.size_class() <= torso, "{name}");
        for p in &b.parts {
            assert!(p.def.size <= torso, "{name}: {} is size {}, the torso {torso}", p.name(), p.def.size);
        }
    }
}

// ---- Finding 36: the fox scratches, no harder than the kitsune. ----

#[test]
fn fox_paw_scratches_no_harder_than_the_kitsune() {
    let fox = mundane::FOX_PAW.attack.as_ref().expect("the fox paw scratches");
    assert_eq!((fox.verb, fox.kind), ("scratch", DamageType::Sharp));
    let kitsune = beasts_b1::KITSUNE_PAW.attack.as_ref().expect("the kitsune paw scratches");
    assert!(
        fox.damage.0 <= kitsune.damage.0 && fox.damage.1 <= kitsune.damage.1,
        "{:?} vs {:?}",
        fox.damage,
        kitsune.damage
    );
}

// ---- Finding 40: the skunk's torso. ----

#[test]
fn skunk_torso_is_in_the_size_1_band() {
    assert_eq!(mundane::SKUNK_TORSO.size, 1);
    assert!(mundane::SKUNK_TORSO.max_hp <= 14);
}

// ---- Finding 41: one damage type per verb. ----

#[test]
fn verbs_keep_one_damage_type() {
    for (name, b) in mundane_bodies() {
        for p in &b.parts {
            let melee = p.def.attack.as_ref().map(|a| (a.verb, a.kind));
            let Some((verb, kind)) = melee else { continue };
            let want = match verb {
                "bite" | "nip" | "claw" | "gore" | "scratch" | "peck" | "snap" => DamageType::Sharp,
                "butt" | "lash" | "kick" | "stomp" => DamageType::Blunt,
                _ => continue,
            };
            assert_eq!(kind, want, "{name}: {} {verb}", p.name());
        }
    }
    // Antlers: one model. Deer and moose both butt, blunt.
    let deer = creatures::ANTLERS.attack.as_ref().unwrap();
    let moose = mundane_b2::PALMATE_ANTLERS.attack.as_ref().unwrap();
    assert_eq!((deer.verb, deer.kind), ("butt", DamageType::Blunt));
    assert_eq!((moose.verb, moose.kind), ("butt", DamageType::Blunt));
    // Spines are sharp thorns, like quills.
    assert!(mundane::SPINES.extra.contains(&ExtraEffect::Thorns { damage: 1, sharp: true }));
}

// ---- Finding 44: names that match what the part does. ----

#[test]
fn part_names_match_what_they_do() {
    // A pangolin has no teeth.
    let pangolin = body_of("pangolin");
    assert!(pangolin.attacks().iter().all(|a| a.verb != "bite"));
    // The hound's nose senses and aims; the healing is its tongue's.
    assert!(!body::HOUND_NOSE.extra.iter().any(|e| matches!(e, ExtraEffect::Regen(_))));
    assert!(body::HOUND_NOSE.extra.iter().any(|e| matches!(e, ExtraEffect::Accuracy(_) | ExtraEffect::Vision(_))));
    assert_eq!(body_of("hound").regen_bonus(), 1);
    // The raccoon's grip is in its hands; whiskers don't grip.
    let raccoon = body_of("raccoon");
    assert_eq!(raccoon.grip(raccoon.hands()[0]), 2);
    for (name, b) in mundane_bodies() {
        for p in b.parts.iter().filter(|p| p.name().contains("whiskers")) {
            assert!(!p.def.extra.iter().any(|e| matches!(e, ExtraEffect::Grip(_))), "{name}");
        }
    }
    // The ape has no monkey cheek pouches.
    assert!(body_of("ape").parts.iter().all(|p| !p.name().contains("cheek")));
    assert!(named("ape cheek pouches").is_empty());
}

// ---- Finding 52: the mongoose's extras each do their own thing. ----

#[test]
fn mongoose_extras_do_not_overlap() {
    let m = body_of("mongoose");
    let ex = extras(&m);
    assert_eq!(ex.len(), 3);
    let mut kinds = Vec::new();
    for d in ex {
        for e in d.extra {
            let k = std::mem::discriminant(e);
            assert!(!kinds.contains(&k), "{}: {:?} is on another extra too", d.name, e);
            kinds.push(k);
        }
    }
}

// ---- Finding 24 (widened): anatomy. ----

#[test]
fn mundane_animals_have_the_right_limbs() {
    let four_legged = [
        "rat",
        "cat",
        "small dog",
        "hound",
        "fox",
        "horse",
        "rabbit",
        "raccoon",
        "squirrel",
        "weasel",
        "wolf",
        "boar",
        "deer",
        "crocodile",
        "elephant",
        "goat",
        "bull",
        "badger",
        "lizard",
        "hedgehog",
        "porcupine",
        "bear",
        "tortoise",
        "lion",
        "skunk",
        "mole",
        "llama",
        "armadillo",
        "pangolin",
        "mongoose",
        "wolverine",
        "hyena",
        "komodo dragon",
        "snapping turtle",
        "tiger",
        "rhinoceros",
        "moose",
        "walrus",
        "hippopotamus",
        "bison",
        // Two arms and two legs.
        "ape",
        "monkey",
        "gorilla",
        "kangaroo",
        "frog",
        "toad",
        // Two wing arms and two legs.
        "bat",
    ];
    let two_legged = ["eagle", "owl", "crow", "vulture", "ostrich", "cassowary"];
    let legless = ["snake", "spitting cobra", "reticulated python"];
    for (name, b) in mundane_bodies() {
        let limbs = count(&b, Category::Limb);
        let want = if four_legged.contains(&name) {
            4
        } else if two_legged.contains(&name) {
            2
        } else if legless.contains(&name) {
            0
        } else {
            assert_eq!(name, "octopus");
            8
        };
        assert_eq!(limbs, want, "{name}");
        assert_eq!(count(&b, Category::Head), 1, "{name}");
        assert!(count(&b, Category::Extra) >= 1, "{name} keeps an extra");
        // No limb of these animals ends in an empty slot.
        for p in b.parts.iter().filter(|p| p.category() == Category::Limb) {
            assert!(p.slots.iter().all(|s| s.is_some()), "{name}: {} has an empty slot", p.name());
        }
    }
    // Every bird has wings (the flightless ones, stubs).
    for name in two_legged {
        assert!(body_of(name).parts.iter().any(|p| p.name().contains("wings")), "{name}");
    }
    // A frog's jumping legs jump; a kangaroo has its tail.
    assert_eq!(body_of("frog").leap(), Some((3, 5)));
    find(&body_of("kangaroo"), &mundane_b2::KANGAROO_TAIL);
}
