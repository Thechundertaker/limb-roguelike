//! Consistency audit (handoff/consistency-audit-handoff.md): tests for the dinos fixes.

use crate::body::{Body, Category, DamageType, ExtraEffect, IdGen, LimbPos, Part, PartDef};
use crate::creatures::{dinos_a, dinos_b};
use crate::game::Species;
use crate::status::StatusKind;
use crate::test_util::{all_of, find};

/// Every dinosaur, pterosaur and sea reptile.
const DINOS: [Species; 50] = [
    Species::Compsognathus,
    Species::Microraptor,
    Species::Hypsilophodon,
    Species::MeiLong,
    Species::Anurognathus,
    Species::Sinosauropteryx,
    Species::Oviraptor,
    Species::Velociraptor,
    Species::Psittacosaurus,
    Species::Stygimoloch,
    Species::Leaellynasaura,
    Species::Troodon,
    Species::Dimorphodon,
    Species::Protoceratops,
    Species::Minmi,
    Species::Coelophysis,
    Species::Dilophosaurus,
    Species::Pachycephalosaurus,
    Species::Deinonychus,
    Species::Gallimimus,
    Species::Iguanodon,
    Species::Pteranodon,
    Species::Parasaurolophus,
    Species::Ouranosaurus,
    Species::Kentrosaurus,
    Species::Nothosaurus,
    Species::Herrerasaurus,
    Species::Sauropelta,
    Species::Utahraptor,
    Species::Allosaurus,
    Species::Carnotaurus,
    Species::Stegosaurus,
    Species::Euoplocephalus,
    Species::Therizinosaurus,
    Species::Baryonyx,
    Species::Quetzalcoatlus,
    Species::Elasmosaurus,
    Species::Styracosaurus,
    Species::Maiasaura,
    Species::Ceratosaurus,
    Species::Tyrannosaurus,
    Species::Triceratops,
    Species::Ankylosaurus,
    Species::Spinosaurus,
    Species::Giganotosaurus,
    Species::Brachiosaurus,
    Species::Diplodocus,
    Species::Argentinosaurus,
    Species::Amargasaurus,
    Species::Mosasaurus,
];

fn body(s: Species) -> Body {
    s.body(&mut IdGen::default())
}

fn has(b: &Body, def: &'static PartDef) -> bool {
    b.parts.iter().any(|p| std::ptr::eq(p.def, def))
}

/// Every dinosaur with its body.
fn every_body() -> Vec<(Species, Body)> {
    DINOS.iter().map(|s| (*s, body(*s))).collect()
}

fn is_wing(p: &Part) -> bool {
    p.category() == Category::Limb && p.name().contains("wing") && !p.name().contains("wing-leg")
}

fn is_flipper(p: &Part) -> bool {
    p.category() == Category::Limb && p.name().contains("flipper")
}

// ---- 17: one "pouncing haunches" ----

#[test]
fn audit_dinos_17_no_dinosaur_has_haunches_and_the_utahraptor_pounces_with_its_legs() {
    for (s, b) in every_body() {
        assert!(b.parts.iter().all(|p| !p.name().contains("haunches")), "{}", s.name());
    }
    assert!(crate::body::ALL_PARTS.iter().all(|d| d.name != "raptor haunches"));
    // Finding 27: the leap is on its two legs, and goes with them; the
    // tail is still its extra.
    let mut b = body(Species::Utahraptor);
    assert_eq!(b.leap(), Some((3, 4)));
    assert!(b.parts.iter().any(|p| p.category() == Category::Extra && p.name().contains("tail")));
    let legs: Vec<_> = b.parts.iter().filter(|p| std::ptr::eq(p.def, &dinos_b::UTAHRAPTOR_LEG)).map(|p| p.id).collect();
    assert_eq!(legs.len(), 2);
    b.sever(legs[0]);
    assert_eq!(b.leap(), Some((3, 4)), "one leg still pounces");
    b.sever(legs[1]);
    assert_eq!(b.leap(), None);
}

// ---- 19 and 33: hands grip, claws don't ----

#[test]
fn audit_dinos_19_33_a_hand_grips_and_a_claw_does_not() {
    assert!(dinos_a::IGUANODON_THUMB.extra.is_empty(), "the dead Hand effect is gone");
    assert_eq!(dinos_a::IGUANODON_THUMB.point_bonus, 0.0);
    // The two thumb-spike hands are the same design.
    let (i, o) = (&dinos_a::IGUANODON_THUMB, &dinos_a::OURANOSAURUS_THUMB);
    assert!(i.grasping && o.grasping);
    assert_eq!(
        (i.grip, i.attack.as_ref().map(|a| (a.damage, a.size))),
        (o.grip, o.attack.as_ref().map(|a| (a.damage, a.size)))
    );
    // On every dinosaur: an end piece on an arm is called a hand exactly
    // when it can hold gear.
    for (s, b) in every_body() {
        for p in b.parts.iter().filter(|p| p.category() == Category::Appendage && p.def.natural == LimbPos::Upper) {
            assert_eq!(p.name().contains("hand"), p.def.grasping, "{}: {}", s.name(), p.name());
        }
    }
}

// ---- 27: the leap sits on the limbs that do it ----

#[test]
fn audit_dinos_27_tearing_off_the_wings_or_flippers_ends_the_leap() {
    for (s, leap) in [
        (Species::Quetzalcoatlus, (6, 5)),
        (Species::Pteranodon, (5, 6)),
        (Species::Dimorphodon, (3, 4)),
        (Species::Anurognathus, (3, 4)),
        (Species::Elasmosaurus, (2, 3)),
    ] {
        let mut b = body(s);
        assert_eq!(b.leap(), Some(leap), "{}", s.name());
        let limbs: Vec<_> = b.parts.iter().filter(|p| is_wing(p) || is_flipper(p)).map(|p| p.id).collect();
        assert!(limbs.len() >= 2, "{}", s.name());
        // One left: it still leaps (they don't stack).
        for id in &limbs[1..] {
            b.sever(*id);
        }
        assert_eq!(b.leap(), Some(leap), "{}", s.name());
        b.sever(limbs[0]);
        assert_eq!(b.leap(), None, "{}", s.name());
    }
    // The mosasaur swims with its tail.
    let mut m = body(Species::Mosasaurus);
    assert_eq!(m.leap(), Some((2, 3)));
    let tail = find(&m, &dinos_b::MOSASAURUS_TAIL);
    m.sever(tail);
    assert_eq!(m.leap(), None);
    // No stand-in "wings" or "flipper stroke" extras are left.
    for d in crate::body::ALL_PARTS.iter() {
        assert!(d.name != "giant wings" && !d.name.contains("flipper stroke"), "{}", d.name);
    }
    // Plesiosaurs and mosasaurs have four flippers, pterosaurs two wings.
    for s in [Species::Elasmosaurus, Species::Mosasaurus] {
        assert_eq!(body(s).parts.iter().filter(|p| is_flipper(p)).count(), 4, "{}", s.name());
    }
    for s in [Species::Quetzalcoatlus, Species::Pteranodon, Species::Dimorphodon, Species::Anurognathus] {
        assert_eq!(body(s).parts.iter().filter(|p| is_wing(p)).count(), 2, "{}", s.name());
    }
}

// ---- 28: one neck model ----

#[test]
fn audit_dinos_28_long_necks_are_structural_and_carry_their_extras() {
    for (s, neck, redirect, extra) in [
        (Species::Brachiosaurus, &dinos_b::BRACHIOSAURUS_NECK, 40, Some(&dinos_b::TREETOP_NECK)),
        (Species::Diplodocus, &dinos_b::DIPLODOCUS_NECK, 40, None),
        (Species::Argentinosaurus, &dinos_b::ARGENTINOSAURUS_NECK, 60, None),
        (Species::Elasmosaurus, &dinos_b::ELASMOSAURUS_NECK, 40, Some(&dinos_b::SNAKE_NECK)),
        (Species::Quetzalcoatlus, &dinos_b::QUETZALCOATLUS_NECK, 40, None),
        // The spine fence adds its 10 to the plain neck's 20, doubled.
        (Species::Amargasaurus, &dinos_b::AMARGASAURUS_NECK, 60, Some(&dinos_b::NECK_SPINES)),
        (Species::Nothosaurus, &dinos_a::NOTHOSAURUS_NECK, 40, None),
    ] {
        let b = body(s);
        let head = b.parts[0].id;
        assert_eq!(b.parts[0].category(), Category::Head, "{}", s.name());
        let n = find(&b, neck);
        assert_eq!(neck.category, Category::Structural);
        // Head, then neck, then torso.
        assert_eq!(b.parent(n).map(|p| p.id), Some(head), "{}", s.name());
        let torso = b.children(n).into_iter().filter_map(|c| b.part(c)).find(|p| p.category() == Category::Structural);
        let torso = torso.unwrap_or_else(|| panic!("{}: the neck holds the torso", s.name())).id;
        // Hits on the head go to the neck; every other hit to the torso.
        assert_eq!(b.redirect_for(head), Some((n, redirect)), "{}", s.name());
        assert_eq!(b.redirect_part().map(|(id, _)| id), Some(torso), "{}", s.name());
        if let Some(x) = extra {
            let x = find(&b, x);
            assert_eq!(b.parent(x).map(|p| p.id), Some(n), "{}: the neck's extra hangs on the neck", s.name());
        }
        // Cutting the neck through takes the torso with it.
        let mut cut = b.clone();
        cut.sever(n);
        assert!(cut.part(torso).is_none(), "{}", s.name());
    }
    // Each torso has a head slot, as every torso does (the amargasaurus
    // had a second structural slot there instead).
    assert_eq!(dinos_b::AMARGASAURUS_TORSO.slots, dinos_b::DIPLODOCUS_TORSO.slots);
    assert_eq!(dinos_b::AMARGASAURUS_NECK.redirect, dinos_b::DIPLODOCUS_NECK.redirect);
    assert_eq!(dinos_a::NOTHOSAURUS_NECK.redirect, dinos_b::DIPLODOCUS_NECK.redirect);
    // The extras still count from the neck.
    assert_eq!(body(Species::Brachiosaurus).vision(), dinos_b::BRACHIOSAURUS_HEAD.vision + 6);
}

// ---- 29 and 30: feet on legs, nothing on wings ----

#[test]
fn audit_dinos_29_30_every_walking_leg_has_a_foot_and_no_wing_has_a_slot() {
    for (s, b) in every_body() {
        for p in b.parts.iter().filter(|p| p.category() == Category::Limb) {
            if is_wing(p) || is_flipper(p) {
                assert!(p.def.slots.is_empty(), "{}: {} has a slot", s.name(), p.name());
                continue;
            }
            if p.pos != LimbPos::Lower {
                continue;
            }
            assert_eq!(p.def.slots, &[Category::Appendage], "{}: {}", s.name(), p.name());
            let feet = b
                .children(p.id)
                .into_iter()
                .filter_map(|c| b.part(c))
                .filter(|c| c.category() == Category::Appendage)
                .count();
            assert_eq!(feet, 1, "{}: {} has no foot", s.name(), p.name());
        }
    }
    // The new feet of the big dinosaurs don't attack.
    for d in [
        &dinos_b::DINOB_THREE_TOED_FOOT,
        &dinos_b::DINOB_BROAD_FOOT,
        &dinos_b::QUETZALCOATLUS_FOOT,
        &dinos_a::KENTROSAURUS_FOOT,
    ] {
        assert!(d.attack.is_none(), "{}", d.name);
    }
}

/// The feet were added without changing how fast the species walks.
/// (Spinosaurus and ankylosaurus have since dropped to size class 4 under
/// the 2026-12-19 size rule, x0.9 instead of x0.8.)
#[test]
fn audit_dinos_29_new_feet_keep_the_old_speed() {
    for (s, speed) in [
        (Species::Allosaurus, 95),
        (Species::Carnotaurus, 130),
        (Species::Baryonyx, 92),
        (Species::Ceratosaurus, 95),
        (Species::Therizinosaurus, 92),
        (Species::Spinosaurus, 88),
        (Species::Maiasaura, 88),
        (Species::Kentrosaurus, 97),
        (Species::Euoplocephalus, 88),
        (Species::Ankylosaurus, 87),
        (Species::Quetzalcoatlus, 98),
    ] {
        assert_eq!(body(s).speed(), speed, "{}", s.name());
    }
}

// ---- 34: ceratopsians have their own tail ----

#[test]
fn audit_dinos_34_ceratopsians_have_their_own_tail_horns_and_frill() {
    for s in [Species::Styracosaurus, Species::Triceratops] {
        let b = body(s);
        assert!(has(&b, &dinos_b::DINOB_CERATOPSIAN_TAIL), "{}", s.name());
        assert!(b.parts.iter().any(|p| p.name().contains("frill")), "{}", s.name());
        assert!(b.parts.iter().any(|p| p.name().contains("horn")), "{}", s.name());
    }
    // Only theropods carry the theropod tail.
    let theropods =
        [Species::Utahraptor, Species::Carnotaurus, Species::Baryonyx, Species::Ceratosaurus, Species::Therizinosaurus];
    for (s, b) in every_body() {
        assert_eq!(has(&b, &dinos_b::DINOB_BALANCING_TAIL), theropods.contains(&s), "{}", s.name());
    }
}

// ---- 35, 37, 40: numbers inside their tier ----

fn top_damage(d: &PartDef) -> i32 {
    d.attack.as_ref().map_or(0, |a| a.damage.1)
}

fn low_damage(d: &PartDef) -> i32 {
    d.attack.as_ref().map_or(0, |a| a.damage.0)
}

#[test]
fn audit_dinos_35_lower_tiers_do_not_out_hit_higher_ones() {
    // Pteranodon (t3) no longer beats the t4 and t5 heads.
    let spear = top_damage(&dinos_a::PTERANODON_HEAD);
    assert!(spear <= top_damage(&dinos_b::QUETZALCOATLUS_HEAD));
    assert!(spear <= top_damage(&dinos_b::TYRANNOSAURUS_HEAD));
    // Pachycephalosaurus (t3) out-butts stygimoloch (t2).
    let (p, st) = (&dinos_a::PACHYCEPHALOSAURUS_HEAD, &dinos_a::STYGIMOLOCH_HEAD);
    assert!(low_damage(p) > low_damage(st) && top_damage(p) >= top_damage(st));
    assert!(body(Species::Pachycephalosaurus).charge_bonus() > body(Species::Stygimoloch).charge_bonus());
}

#[test]
fn audit_dinos_37_small_heads_on_long_necks_share_one_hp_band() {
    let heads = [
        &dinos_b::AMARGASAURUS_HEAD,
        &dinos_b::ELASMOSAURUS_HEAD,
        &dinos_b::DIPLODOCUS_HEAD,
        &dinos_b::BRACHIOSAURUS_HEAD,
        &dinos_b::ARGENTINOSAURUS_HEAD,
    ];
    for h in heads {
        assert!(h.name.contains("small"), "{}", h.name);
        assert!((10..=14).contains(&h.max_hp), "{}: {}", h.name, h.max_hp);
        assert!(h.max_hp < dinos_b::TYRANNOSAURUS_HEAD.max_hp, "{} is not small", h.name);
    }
    // Bigger body, no smaller head.
    for pair in heads.windows(2) {
        assert!(pair[0].max_hp <= pair[1].max_hp, "{} > {}", pair[0].name, pair[1].name);
    }
}

#[test]
fn audit_dinos_40_stat_outliers_are_back_in_line() {
    // Utahraptor (t4) hits harder than velociraptor (t2).
    assert!(top_damage(&dinos_b::UTAHRAPTOR_HEAD) > top_damage(&dinos_a::VELOCIRAPTOR_HEAD));
    assert!(low_damage(&dinos_b::UTAHRAPTOR_SICKLE_FOOT) > low_damage(&dinos_a::VELOCIRAPTOR_SICKLE));
    assert!(top_damage(&dinos_b::UTAHRAPTOR_HAND) >= top_damage(&dinos_a::VELOCIRAPTOR_CLAW));
    // Size 4-5 legs add no damage of their own.
    for s in &DINOS[28..] {
        for p in body(*s).parts.iter().filter(|p| p.category() == Category::Limb) {
            assert_eq!(p.def.lower_damage, 0.0, "{}: {}", s.name(), p.name());
        }
    }
    // No end piece strikes bigger than it is.
    for (s, b) in every_body() {
        for p in b.parts.iter().filter(|p| p.category() == Category::Appendage) {
            if let Some(a) = &p.def.attack {
                assert!(a.size <= p.def.size, "{}: {} strikes at size {}", s.name(), p.name(), a.size);
            }
        }
    }
    assert!(dinos_a::GALLIMIMUS_TORSO.max_hp >= 12);
}

// ---- 41: one damage type per verb ----

#[test]
fn audit_dinos_41_verbs_keep_their_damage_type() {
    for (s, b) in every_body() {
        for p in &b.parts {
            if let Some(a) = &p.def.attack {
                let want = match a.verb {
                    // A beak cuts: "peck" and "beak" are sharp on every
                    // bird, so on every beaked dinosaur too.
                    "bite" | "nip" | "gore" | "claw" | "peck" | "beak" => Some(DamageType::Sharp),
                    "butt" | "lash" => Some(DamageType::Blunt),
                    _ => None,
                };
                if let Some(kind) = want {
                    assert!(a.kind == kind, "{}: {} {}", s.name(), p.name(), a.verb);
                }
            }
            for e in p.def.extra {
                if let ExtraEffect::Thorns { sharp, .. } = e {
                    assert!(*sharp, "{}: {} has blunt thorns", s.name(), p.name());
                }
            }
        }
    }
}

// ---- 44: named things exist ----

#[test]
fn audit_dinos_44_the_sail_and_the_brow_horns_exist() {
    let spino = body(Species::Spinosaurus);
    assert!(has(&spino, &dinos_b::SPINOSAURUS_SAIL));
    assert!(dinos_b::SPINOSAURUS_SAIL.extra.contains(&ExtraEffect::RegenEvery(1, 4)));
    let allo = body(Species::Allosaurus);
    let horns = find(&allo, &dinos_b::ALLOSAURUS_HORNS);
    assert_eq!(allo.parent(horns).map(|p| p.category()), Some(Category::Head));
    // No "sprinter" part is left on a dinosaur.
    for (s, b) in every_body() {
        for p in &b.parts {
            assert!(!p.name().contains("sprinter"), "{}: {}", s.name(), p.name());
        }
    }
    assert_eq!(dinos_a::HYPSILOPHODON_LEG.name, "hypsilophodon runner leg");
}

// ---- 47: no guaranteed area stun ----

#[test]
fn audit_dinos_47_area_stuns_are_a_chance() {
    let mut seen = 0;
    for (s, b) in every_body() {
        for p in &b.parts {
            for e in p.def.extra {
                if let ExtraEffect::Burst(_, _, i) = e {
                    if i.kind == StatusKind::Stun {
                        seen += 1;
                        assert!((25..=35).contains(&i.chance), "{}: {} stuns at {}%", s.name(), p.name(), i.chance);
                    }
                }
            }
        }
    }
    assert_eq!(seen, 2, "the tube crest and the diplodocus whip tail");
}

// ---- 51: the two "angry when hurt" extras match ----

#[test]
fn audit_dinos_51_herd_anger_matches_fury() {
    assert_eq!(dinos_b::HERD_ANGER.extra, dinos_b::GIGANOTOSAURUS_FURY.extra);
    assert_eq!(dinos_b::HERD_ANGER.point_bonus, dinos_b::GIGANOTOSAURUS_FURY.point_bonus);
}

// ---- 53: the tail extras carry the evasion and the speed ----

#[test]
fn audit_dinos_53_small_runners_keep_their_gift_in_the_tail() {
    assert!(dinos_a::COMPSOGNATHUS_LEG.extra.is_empty() && dinos_a::HYPSILOPHODON_LEG.extra.is_empty());
    assert!(dinos_a::COMPSOGNATHUS_TAIL.extra.contains(&ExtraEffect::Evasion(2.0)));
    assert!(dinos_a::HYPSILOPHODON_TAIL.extra.contains(&ExtraEffect::Speed(8.0)));
    // Same totals as before, and they go when the tail does.
    let mut c = body(Species::Compsognathus);
    let mut h = body(Species::Hypsilophodon);
    assert_eq!((c.speed(), h.speed()), (139, 160));
    let (c_eva, h_speed) = (c.evasion(), h.speed());
    let tail = find(&c, &dinos_a::COMPSOGNATHUS_TAIL);
    c.sever(tail);
    assert_eq!(c.evasion(), c_eva - 2);
    let tail = find(&h, &dinos_a::HYPSILOPHODON_TAIL);
    h.sever(tail);
    assert_eq!(h.speed(), h_speed - 8);
}

// ---- The roar rule: a roar frightens ----

#[test]
fn audit_dinos_a_roar_frightens() {
    let roar = &dinos_b::TYRANNOSAURUS_ROAR;
    assert!(roar.name.contains("roar"));
    let frightens =
        roar.extra.iter().any(|e| matches!(e, ExtraEffect::Burst(_, _, i) if i.kind == StatusKind::Frightened));
    assert!(frightens);
}

// ---- 24 (widened): anatomy ----

#[test]
fn audit_dinos_24_every_dinosaur_has_the_body_of_its_kind() {
    let legs = |b: &Body| b.parts.iter().filter(|p| p.category() == Category::Limb && p.pos == LimbPos::Lower).count();
    let arms = |b: &Body| b.parts.iter().filter(|p| p.category() == Category::Limb && p.pos == LimbPos::Upper).count();
    let named = |b: &Body, word: &str| b.parts.iter().any(|p| p.name().contains(word));
    let quadrupeds = [
        Species::Protoceratops,
        Species::Minmi,
        Species::Kentrosaurus,
        Species::Nothosaurus,
        Species::Sauropelta,
        Species::Stegosaurus,
        Species::Euoplocephalus,
        Species::Quetzalcoatlus,
        Species::Elasmosaurus,
        Species::Styracosaurus,
        Species::Triceratops,
        Species::Ankylosaurus,
        Species::Brachiosaurus,
        Species::Diplodocus,
        Species::Argentinosaurus,
        Species::Amargasaurus,
        Species::Mosasaurus,
    ];
    for (s, b) in every_body() {
        // Four limbs each: four legs, or two legs and two arms or wings.
        let want = if quadrupeds.contains(&s) { (4, 0) } else { (2, 2) };
        assert_eq!((legs(&b), arms(&b)), want, "{}", s.name());
        assert_eq!(b.parts.iter().filter(|p| p.category() == Category::Head).count(), 1, "{}", s.name());
        // Every one has a tail, but the short-tailed pterosaurs.
        let tailless = [Species::Pteranodon, Species::Quetzalcoatlus];
        assert_eq!(named(&b, "tail") || named(&b, "thagomizer"), !tailless.contains(&s), "{}: tail", s.name());
        // At least one extra part.
        assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}: no extra", s.name());
    }
    // Stegosaurs: plates and spikes. Ankylosaurs: a club. Sail-backs: a sail.
    let b = body(Species::Stegosaurus);
    assert!(named(&b, "plates") && named(&b, "thagomizer"));
    let b = body(Species::Kentrosaurus);
    assert!(named(&b, "plated") && named(&b, "spikes") && named(&b, "spiked tail"));
    for s in [Species::Euoplocephalus, Species::Ankylosaurus] {
        assert!(named(&body(s), "club tail"), "{}", s.name());
    }
    for s in [Species::Spinosaurus, Species::Ouranosaurus] {
        assert!(named(&body(s), "sail back"), "{}", s.name());
    }
    for (s, crest) in
        [(Species::Parasaurolophus, "crest"), (Species::Dilophosaurus, "crests"), (Species::Pteranodon, "crested")]
    {
        assert!(named(&body(s), crest), "{}", s.name());
    }
    // The sauropods got their tails; the argentinosaurus its own feet.
    assert!(has(&body(Species::Brachiosaurus), &dinos_b::BRACHIOSAURUS_TAIL));
    assert_eq!(all_of(&body(Species::Argentinosaurus), &dinos_b::ARGENTINOSAURUS_FOOT).len(), 4);
}
