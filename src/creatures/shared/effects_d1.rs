//! Roster batch 3, group D1: venom stings and the creatures that carry
//! them (giant fire ant, wasp, hornet, scorpion), plus the mole, monkey
//! and centaur. Their builders in `bugs`, `mundane` and `fantastic` call
//! into this module.
//!
//! New effect: `ExtraEffect::StrikeInflict`. It sits on a part with its
//! own attack (a stinger, a scorpion's tail) and puts a status on whatever
//! that attack hits. The game rule is in `src/game/venom.rs`, hooked
//! from `Game::on_hit_effects`. Every number is a GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::{ANTENNAE, GAUZY_WINGS, HORSE_TAIL};
use crate::element::Element;
use crate::status::{Inflict, StatusKind::Poison};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// A bug leg with no foot.
const fn bug_leg_d1(name: &'static str, max_hp: i32, speed: f32, evasion: f32) -> PartDef {
    bare_leg(name, max_hp, 1, speed, evasion)
}

/// A thorax with six legs and one extra (the stinger).
const STING_THORAX_SLOTS: &[Category] = &[H, L, L, L, L, L, L, X];
/// A thorax with six legs, wings and a stinger.
const WINGED_STING_THORAX_SLOTS: &[Category] = &[H, L, L, L, L, L, L, X, X];

// ---- Venom stings (the new effect). ----

/// Torso extra: giant fire ant, wasp and hornet. Its sting joins every
/// bump and poisons what it hits: 1 damage a turn for 3 turns.
pub static VENOM_STINGER: PartDef = PartDef {
    name: "venom stinger",
    category: Category::Extra,
    max_hp: 2,
    attack: sharp("sting", 1, 3, 1),
    extra: &[ExtraEffect::StrikeInflict(Inflict::new(Poison, 1, 3))],
    // An attack that joins every bump, and venom on top. GUESS.
    point_bonus: 0.5,
    ..BLANK
};

/// Torso extra: giant scorpion. A heavy sting that joins every bump and
/// poisons what it hits: 2 damage a turn for 3 turns.
pub static SCORPION_TAIL: PartDef = PartDef {
    name: "scorpion tail",
    category: Category::Extra,
    max_hp: 5,
    size: 2,
    attack: sharp("sting", 2, 4, 1),
    extra: &[ExtraEffect::StrikeInflict(Inflict::new(Poison, 2, 3)), ExtraEffect::Speed(-5.0)],
    // GUESS.
    point_bonus: 1.0,
    ..BLANK
};

// ---- Giant fire ant: tier 2, size 1. Mandibles and a venom sting. ----

pub static FIRE_ANT_HEAD: PartDef = head("giant fire ant head", EXTRA_HEAD_SLOTS, 7, 1, 7.0, 6, sharp("bite", 2, 3, 1));
pub static FIRE_ANT_THORAX: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("giant fire ant thorax", 12, 1, STING_THORAX_SLOTS, 30) };
pub static FIRE_ANT_LEG: PartDef = bug_leg_d1("giant fire ant leg", 2, 16.0, 1.0);

/// Giant fire ant: mandibles 2-3, six quick legs, antennae, a venom
/// stinger (sting 1-3, poison 1 a turn for 3 turns).
pub fn giant_fire_ant(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &FIRE_ANT_HEAD,
        &FIRE_ANT_THORAX,
        &[(&FIRE_ANT_LEG, 6)],
        &[],
        &[(&ANTENNAE, 0), (&VENOM_STINGER, 1)],
    )
}

// ---- Giant wasp: tier 2, size 1. A quick flier with a sting. ----

pub static WASP_HEAD: PartDef = head("giant wasp head", ANIMAL_HEAD_SLOTS, 6, 1, 7.0, 8, sharp("bite", 1, 2, 1));
pub static WASP_THORAX: PartDef = torso("giant wasp thorax", 10, 1, WINGED_STING_THORAX_SLOTS, 30);
pub static WASP_LEG: PartDef = bug_leg_d1("giant wasp leg", 1, 12.0, 1.5);

/// Giant wasp: bite 1-2, six legs, gauzy wings, a venom stinger.
pub fn giant_wasp(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &WASP_HEAD, &WASP_THORAX, &[(&WASP_LEG, 6)], &[], &[(&GAUZY_WINGS, 1), (&VENOM_STINGER, 1)])
}

// ---- Giant hornet: tier 3, size 2. A big wasp with real mandibles. ----

pub static HORNET_HEAD: PartDef = head("giant hornet head", ANIMAL_HEAD_SLOTS, 9, 1, 6.0, 8, sharp("bite", 2, 4, 1));
pub static HORNET_THORAX: PartDef = torso("giant hornet thorax", 22, 2, WINGED_STING_THORAX_SLOTS, 35);
pub static HORNET_LEG: PartDef = bug_leg_d1("giant hornet leg", 3, 12.0, 1.0);

/// Giant hornet: mandibles 2-4, six legs, gauzy wings, a venom stinger.
pub fn giant_hornet(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &HORNET_HEAD,
        &HORNET_THORAX,
        &[(&HORNET_LEG, 6)],
        &[],
        &[(&GAUZY_WINGS, 1), (&VENOM_STINGER, 1)],
    )
}

// ---- Giant scorpion: tier 3, size 3. Pincers and a poison tail. ----

/// Eight legs, two pincer arms and the tail (an arachnid: it had six
/// legs; consistency audit, finding 24).
const SCORPION_CARAPACE_SLOTS: &[Category] = &[H, L, L, L, L, L, L, L, L, L, L, X];

pub static SCORPION_HEAD: PartDef =
    head("giant scorpion head", ANIMAL_HEAD_SLOTS, 5, 1, 5.0, 5, sharp("bite", 1, 2, 1));
pub static SCORPION_CARAPACE: PartDef = PartDef {
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..torso("giant scorpion carapace", 20, 3, SCORPION_CARAPACE_SLOTS, 35)
};
/// Evasion 0.4 to 0.3 a leg: eight legs dodge as well as the six did.
pub static SCORPION_LEG: PartDef = bug_leg_d1("giant scorpion leg", 2, 9.0, 0.3);
pub static SCORPION_ARM: PartDef = limb("giant scorpion arm", Upper, 5, 2, true, 1.5, (0.0, 5.0, 0.3));
pub static SCORPION_PINCER: PartDef = PartDef {
    name: "giant scorpion pincer",
    natural: Upper,
    max_hp: 4,
    size: 2,
    attack: sharp("pinch", 3, 5, 2),
    upper_eff: 0.10,
    ..BLANK
};

/// Giant scorpion: bite 1-2, eight legs, two arms with pincers 3-5, a
/// scorpion tail (sting 2-4, poison 2 a turn for 3 turns).
pub fn giant_scorpion(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&SCORPION_HEAD, None, Lower), (&SCORPION_CARAPACE, Some(0), Lower)];
    spec.extend((0..8).map(|_| (&SCORPION_LEG, Some(1), Lower)));
    spec.extend((0..2).map(|_| (&SCORPION_ARM, Some(1), Upper)));
    spec.extend((10..12).map(|i| (&SCORPION_PINCER, Some(i), Upper)));
    spec.push((&SCORPION_TAIL, Some(1), Lower));
    build(ids, &spec)
}

// ---- Mole: tier 1, size 1. Slow, half blind, digs. ----

pub static MOLE_HEAD: PartDef = head("mole head", EXTRA_HEAD_SLOTS, 3, 1, 4.0, 3, sharp("bite", 1, 2, 1));
pub static MOLE_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("mole torso", 5, 1, TORSO_SLOTS, 10) };
pub static MOLE_LEG: PartDef = leg("mole leg", 1, 1, 6.0, 0.3);
/// Broad spade claws on the front legs. They dig: out of sight of foes
/// the mole digs in (burrow), like every other digger. GUESS.
pub static MOLE_DIGGING_CLAW: PartDef = PartDef {
    element: Some(Element::Earth),
    affinity_only: true,
    name: "mole digging claw",
    max_hp: 2,
    attack: sharp("claw", 1, 3, 1),
    lower_eff: 0.05,
    extra: &[ExtraEffect::Burrow],
    point_bonus: 0.5,
    ..BLANK
};
/// Plain hind feet, so the hind legs don't end in an empty slot.
pub static MOLE_HIND_FOOT: PartDef = PartDef { name: "mole hind foot", max_hp: 1, ..BLANK };
/// Head extra: mole. A twitching star of a nose: +1 accuracy.
/// Later (not built yet) it will also sense creatures through walls.
pub static TREMOR_SNOUT: PartDef = PartDef {
    element: Some(Element::Earth),
    name: "tremor snout",
    category: Category::Extra,
    max_hp: 1,
    extra: &[ExtraEffect::Accuracy(1.0)],
    ..BLANK
};

/// Mole: bite 1-2, four short legs (digging claws 1-3 on the front two,
/// plain feet on the hind two), a tremor snout.
pub fn mole(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&MOLE_HEAD, None, Lower), (&MOLE_TORSO, Some(0), Lower)];
    spec.extend((0..4).map(|_| (&MOLE_LEG, Some(1), Lower)));
    spec.extend((2..4).map(|i| (&MOLE_DIGGING_CLAW, Some(i), Lower)));
    spec.extend((4..6).map(|i| (&MOLE_HIND_FOOT, Some(i), Lower)));
    spec.push((&TREMOR_SNOUT, Some(0), Lower));
    build(ids, &spec)
}

// ---- Monkey: tier 2, size 2. Four hands and a fifth on its tail. ----

pub static MONKEY_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("monkey head", ANIMAL_HEAD_SLOTS, 6, 1, 6.0, 9, sharp("bite", 1, 2, 1))
};
pub static MONKEY_TORSO: PartDef = torso("monkey torso", 12, 2, TAILED_TORSO_SLOTS, 25);
pub static MONKEY_ARM: PartDef = limb("monkey arm", Upper, 4, 1, true, 2.0, (0.5, 15.0, 2.0));
pub static MONKEY_LEG: PartDef = limb("monkey leg", Lower, 5, 1, true, 1.5, (0.5, 22.0, 2.5));
pub static MONKEY_HAND: PartDef = PartDef {
    name: "monkey hand",
    natural: Upper,
    max_hp: 2,
    attack: blunt("punch", 1, 3, 1),
    upper_eff: 0.10,
    grasping: true,
    grip: 2,
    ..BLANK
};
pub static MONKEY_FOOT: PartDef = PartDef {
    name: "monkey grasping foot",
    max_hp: 2,
    attack: blunt("kick", 1, 2, 1),
    lower_eff: 0.10,
    grasping: true,
    grip: 1,
    ..BLANK
};
/// Torso extra: monkey. Works as a small hand: holds one size 1 item.
pub static PREHENSILE_TAIL: PartDef = PartDef {
    name: "prehensile tail",
    category: Category::Extra,
    max_hp: 3,
    grasping: true,
    grip: 1,
    extra: &[ExtraEffect::Hand],
    ..BLANK
};

/// Monkey: bite 1-2, two arms with hands, two legs with grasping feet, a
/// prehensile tail that holds a small item.
pub fn monkey(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&MONKEY_HEAD, None, Lower),
            (&MONKEY_TORSO, Some(0), Lower),
            (&MONKEY_ARM, Some(1), Upper),
            (&MONKEY_ARM, Some(1), Upper),
            (&MONKEY_LEG, Some(1), Lower),
            (&MONKEY_LEG, Some(1), Lower),
            (&MONKEY_HAND, Some(2), Upper),
            (&MONKEY_HAND, Some(3), Upper),
            (&MONKEY_FOOT, Some(4), Lower),
            (&MONKEY_FOOT, Some(5), Lower),
            (&PREHENSILE_TAIL, Some(1), Lower),
        ],
    )
}

// ---- Centaur: tier 4, size 4. A human's front on a horse's body. ----

/// The human torso: head, two arms, and the horse body below.
const CENTAUR_TORSO_SLOTS: &[Category] = &[H, L, L, S];
/// The horse body: four legs and a tail (its head slot stays empty).
const CENTAUR_HORSE_SLOTS: &[Category] = &[H, L, L, L, L, X];

pub static CENTAUR_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("centaur head", ANIMAL_HEAD_SLOTS, 8, 2, 5.0, 10, blunt("headbutt", 1, 2, 2))
};
pub static CENTAUR_TORSO: PartDef = torso("centaur torso", 14, 3, CENTAUR_TORSO_SLOTS, 15);
pub static CENTAUR_ARM: PartDef = limb("centaur arm", Upper, 7, 2, true, 2.0, (1.0, 15.0, 1.0));
pub static CENTAUR_HAND: PartDef = PartDef {
    name: "centaur hand",
    natural: Upper,
    max_hp: 4,
    attack: blunt("punch", 2, 3, 2),
    upper_eff: 0.10,
    grasping: true,
    grip: 2,
    ..BLANK
};
pub static CENTAUR_HORSE_BODY: PartDef = torso("centaur horse body", 21, 4, CENTAUR_HORSE_SLOTS, 25);
pub static CENTAUR_LEG: PartDef = leg("centaur leg", 6, 2, 20.0, 0.75);
/// Kept weak: four kicking legs made the horse too strong before.
pub static CENTAUR_HOOF: PartDef =
    PartDef { name: "centaur hoof", max_hp: 3, attack: blunt("kick", 1, 2, 2), lower_eff: 0.20, ..BLANK };

/// Centaur: a human-like head and torso with two arms and hands (it can
/// wield gear), a horse body hanging from the torso on four hoofed legs,
/// a horse tail.
pub fn centaur(ids: &mut IdGen) -> Body {
    let mut spec = vec![
        (&CENTAUR_HEAD, None, Lower),
        (&CENTAUR_TORSO, Some(0), Lower),
        (&CENTAUR_ARM, Some(1), Upper),
        (&CENTAUR_ARM, Some(1), Upper),
        (&CENTAUR_HAND, Some(2), Upper),
        (&CENTAUR_HAND, Some(3), Upper),
        (&CENTAUR_HORSE_BODY, Some(1), Lower),
    ];
    spec.extend((0..4).map(|_| (&CENTAUR_LEG, Some(6), Lower)));
    spec.extend((7..11).map(|i| (&CENTAUR_HOOF, Some(i), Lower)));
    spec.push((&HORSE_TAIL, Some(6), Lower));
    build(ids, &spec)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::bugs::tests::{check_body, print_stats};
    use crate::creatures::{bugs, humanoids_b1, mundane};

    #[test]
    fn venom_reads_in_plain_words() {
        assert_eq!(
            ExtraEffect::StrikeInflict(Inflict::new(Poison, 1, 3)).describe(),
            "its hits: poisoned (1 damage a turn) for 3 turns"
        );
        assert_eq!(
            VENOM_STINGER.extra_text(),
            "its hits: poisoned (1 damage a turn) for 3 turns, its attack joins every bump"
        );
        assert_eq!(
            SCORPION_TAIL.extra_text(),
            "its hits: poisoned (2 damage a turn) for 3 turns, -5 speed, its attack joins every bump"
        );
        assert_eq!(TREMOR_SNOUT.extra_text(), "+1 accuracy");
        assert_eq!(PREHENSILE_TAIL.extra_text(), "holds gear like a hand");
    }

    #[test]
    fn d1_bodies_are_well_formed() {
        let mut ids = IdGen::default();
        for (name, b, size) in [
            ("giant fire ant", bugs::giant_fire_ant(&mut ids), 1),
            ("giant wasp", bugs::giant_wasp(&mut ids), 1),
            ("giant hornet", bugs::giant_hornet(&mut ids), 2),
            ("giant scorpion", bugs::giant_scorpion(&mut ids), 3),
            ("mole", mundane::mole(&mut ids), 1),
            ("monkey", mundane::monkey(&mut ids), 2),
            ("centaur", humanoids_b1::centaur(&mut ids), 4),
        ] {
            check_body(name, &b, size);
            print_stats(name, &b);
        }
    }

    #[test]
    fn stings_join_every_bump() {
        let mut ids = IdGen::default();
        for b in [bugs::giant_fire_ant(&mut ids), bugs::giant_wasp(&mut ids), bugs::giant_hornet(&mut ids)] {
            assert!(b.attacks().iter().any(|a| a.verb == "sting" && a.source_name == "venom stinger"));
            assert_eq!(b.parts.iter().filter(|p| p.category() == Category::Limb).count(), 6);
        }
        let s = bugs::giant_scorpion(&mut ids);
        assert!(s.attacks().iter().any(|a| a.verb == "sting" && a.damage == (2, 4)));
        assert_eq!(s.attacks().iter().filter(|a| a.verb == "pinch").count(), 2);
        let upper = s.parts.iter().filter(|p| p.category() == Category::Limb && p.pos == Upper).count();
        assert_eq!(upper, 2);
    }

    #[test]
    fn a_mole_has_a_tremor_snout_and_front_claws() {
        let mut ids = IdGen::default();
        let m = mundane::mole(&mut ids);
        assert_eq!(m.attacks().iter().filter(|a| a.verb == "claw").count(), 2);
        let mut bare = m.clone();
        bare.parts.retain(|p| !std::ptr::eq(p.def, &TREMOR_SNOUT));
        assert!((m.extra_accuracy() - bare.extra_accuracy() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn a_monkey_tail_holds_one_small_item() {
        let mut ids = IdGen::default();
        let m = mundane::monkey(&mut ids);
        let tail = m.parts.iter().find(|p| std::ptr::eq(p.def, &PREHENSILE_TAIL)).unwrap().id;
        assert!(m.is_hand(tail));
        assert_eq!(m.grip(tail), 1);
        assert_eq!(m.hands().len(), 3);
        assert!(m.parts.iter().filter(|p| std::ptr::eq(p.def, &MONKEY_FOOT)).all(|p| p.def.grasping));
    }

    #[test]
    fn a_centaur_is_a_human_front_on_a_horse_body() {
        let mut ids = IdGen::default();
        let c = humanoids_b1::centaur(&mut ids);
        let torso = c.parts[1].id;
        let horse = c.parts.iter().find(|p| std::ptr::eq(p.def, &CENTAUR_HORSE_BODY)).unwrap();
        assert_eq!(c.holder_of(horse.id).map(|(h, _)| h), Some(torso));
        let legs = c.parts.iter().filter(|p| std::ptr::eq(p.def, &CENTAUR_LEG));
        assert!(legs.clone().all(|l| c.holder_of(l.id).map(|(h, _)| h) == Some(horse.id)));
        assert_eq!(legs.count(), 4);
        assert_eq!(c.hands().len(), 2);
        assert!(c.can_carry());
        let tail = c.parts.iter().find(|p| std::ptr::eq(p.def, &HORSE_TAIL)).unwrap().id;
        assert_eq!(c.holder_of(tail).map(|(h, _)| h), Some(horse.id));
        assert_eq!(CENTAUR_HOOF.attack.as_ref().unwrap().damage, (1, 2), "hooves stay weak");
    }
}
