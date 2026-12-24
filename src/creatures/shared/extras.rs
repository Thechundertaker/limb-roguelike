//! Extras: passive parts in natural extra slots. Every creature but humans
//! has at least one (Chig, 2026-12-15). Extras that do two strong things
//! carry a `point_bonus` so they are worth (and cost) more mulch. Shared
//! extras sit here; an extra only one creature has may live in its group's
//! module instead. All numbers GUESS.

use crate::body::{AttackDef, DamageType, ExtraEffect, PartDef};
use crate::creatures::parts::*;
use ExtraEffect::*;

// ---- Shared by several creatures. ----

/// Head extra: giant ant, giant fire ant, giant termite.
pub static ANTENNAE: PartDef = extra("antennae", 1, 1, &[Vision(2)], 0.0);
/// Head extra: giant mantis, giant dragonfly.
pub static COMPOUND_EYES: PartDef = extra("compound eyes", 1, 1, &[Accuracy(2.0)], 0.0);
/// Torso extra: giant bee, wasp, hornet, mosquito, mantis, cicada, pixie.
pub static GAUZY_WINGS: PartDef = extra("gauzy wings", 1, 1, &[Speed(15.0), Fragile(2), Flies(2)], 0.0);
/// Torso extra: giant dragonfly.
pub static DRAGONFLY_WINGS: PartDef = PartDef {
    point_bonus: 0.5,
    ..extra("dragonfly wings", 2, 1, &[Speed(25.0), Evasion(1.0), RangedEvasion(-2.0), Flies(2)], 0.0)
};
/// Torso extra: birds and bird-like creatures of size 2 and 3 (eagle,
/// owl, vulture, cockatrice).
pub static FEATHERED_WINGS: PartDef = PartDef {
    point_bonus: 0.5,
    size: 2,
    ..extra("feathered wings", 3, 1, &[Speed(15.0), Evasion(1.0), RangedEvasion(-1.0), Flies(3)], 0.0)
};
/// Torso extra: size 1 birds (crow). The same flight on a smaller, frailer
/// wing, so it is not bigger than the torso it grows on (audit finding 31).
pub static SMALL_FEATHERED_WINGS: PartDef = PartDef {
    point_bonus: 0.5,
    ..extra("small feathered wings", 2, 1, &[Speed(15.0), Evasion(1.0), RangedEvasion(-1.0), Flies(2)], 0.0)
};
/// Torso extra: the big fliers of size 4 (griffin, hippogriff,
/// thunderbird). The same flight on a wing fit to carry them: a size 3
/// part with 6 HP, like the great leather wings, not an owl's 3 (audit
/// finding 31). GUESS.
pub static GREAT_FEATHERED_WINGS: PartDef = PartDef {
    point_bonus: 0.5,
    size: 3,
    ..extra("great feathered wings", 6, 1, &[Speed(15.0), Evasion(1.0), RangedEvasion(-1.0), Flies(4)], 0.0)
};
/// Torso extra: leather wings for a size 2 or 3 body. No species is born
/// with them now (the imp's are small, the manticore's and the dragon's
/// great, the bat flies on its wing arms); mutation still grows them.
pub static LEATHER_WINGS: PartDef =
    PartDef { point_bonus: 0.5, size: 2, ..extra("leather wings", 3, 1, &[Speed(10.0), Evasion(2.0), Flies(3)], 0.0) };
/// Torso extra: giant dung beetle.
pub static STRONGBACK: PartDef = extra("strongback", 3, 1, &[Carry(2)], 0.0);
/// Torso extra: giant cricket.
pub static TYMPANAL_EARS: PartDef = extra("tympanal ears", 1, 1, &[RangedEvasion(3.0)], 0.0);
/// Torso extra: giant centipede.
pub static SENSORY_LEGS: PartDef = extra("sensory legs", 2, 1, &[Accuracy(1.0), Evasion(1.0)], 0.0);
/// Head extra: eagle, hippogriff, griffin.
pub static KEEN_EYES: PartDef =
    PartDef { point_bonus: 1.0, ..extra("keen eyes", 1, 1, &[Vision(4), Accuracy(1.0)], 0.0) };
/// Head extra: owl.
pub static FACIAL_DISC: PartDef =
    PartDef { point_bonus: 1.0, ..extra("facial disc", 2, 1, &[Accuracy(2.0), Vision(2)], 0.0) };
/// Head extra: fox.
pub static BIG_EARS: PartDef = extra("big ears", 2, 1, &[Vision(2), RangedEvasion(2.0)], 0.0);
/// Head extra: rabbit.
pub static LONG_EARS: PartDef = extra("long ears", 2, 1, &[Vision(2), Evasion(1.0)], 0.0);
/// Torso extra: squirrel.
pub static BUSHY_TAIL: PartDef = extra("bushy tail", 2, 1, &[Evasion(1.0), Speed(5.0)], 0.0);
/// Torso extra: weasel.
pub static LITHE_SPINE: PartDef = extra("lithe spine", 2, 1, &[Evasion(1.0), Accuracy(1.0)], 0.0);
/// Head extra: wolf.
pub static THICK_RUFF: PartDef = extra("thick ruff", 3, 1, &[Redirect(10)], 0.0);
/// Head extra: raccoon. Feels out what it can't see. (Its deft grip is in
/// its front paws.)
pub static SENSITIVE_WHISKERS: PartDef = extra("sensitive whiskers", 1, 1, &[Accuracy(1.0)], 0.0);
/// Head extra: bat. Places prey by its echo and hears a shot coming.
pub static ECHOLOCATION: PartDef = extra("echolocation", 1, 1, &[Accuracy(1.0), RangedEvasion(2.0)], 0.0);
/// Torso extra: horse, centaur. Swats small things away.
pub static HORSE_TAIL: PartDef = PartDef { size: 2, ..extra("horse tail", 3, 1, &[SmallEvasion(2.0)], 0.0) };

// ---- Group A: extras that attack or move (roster batch 2). ----

/// Head extra: deer. Butts with every bump (blunt, like the
/// moose's palmate antlers: one model for all antlers).
pub static ANTLERS: PartDef = PartDef {
    size: 2,
    attack: Some(AttackDef { verb: "butt", damage: (2, 4), size: 2, kind: DamageType::Blunt }),
    // An attack that joins every bump on a 1-point extra. GUESS.
    point_bonus: 1.0,
    ..extra("antlers", 4, 1, &[], 0.0)
};
/// Head extra: bull, minotaur. A charge (2+ straight steps, then a bump)
/// hits 5 harder and knocks the target back.
pub static BULL_HORNS: PartDef =
    PartDef { size: 2, point_bonus: 1.5, ..extra("bull horns", 5, 1, &[Charge(5), ChargeKnockback, Speed(-5.0)], 0.0) };
// ---- Group B (roster batch 2): reactive extras shared by creatures. ----

/// Torso extra: giant millipede, giant woodlouse. Below a quarter of its
/// HP the body curls up: its torso is armored and pulls in far more hits.
pub static CURLING_PLATES: PartDef = PartDef {
    point_bonus: 0.5,
    ..extra(
        "curling plates",
        2,
        1,
        &[WhenHurt(25, &TorsoArmour(1)), WhenHurt(25, &Redirect(40)), WhenHurt(25, &Speed(-20.0))],
        0.0,
    )
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Body, Category, IdGen};
    use crate::creatures::{beasts_b1, bugs, mundane};

    /// The same body with its extras taken off, to measure what they add.
    fn without_extras(body: &Body) -> Body {
        let mut b = body.clone();
        b.parts.retain(|p| p.category() != Category::Extra);
        b
    }

    #[test]
    fn every_effect_reads_in_plain_words() {
        assert_eq!(
            ExtraEffect::describe_all(FEATHERED_WINGS.extra),
            "+15 speed, +1 evasion, -1 evasion vs ranged attacks, flies up to size 3"
        );
        assert_eq!(ExtraEffect::describe_all(TYMPANAL_EARS.extra), "+3 evasion vs ranged attacks");
        assert_eq!(ExtraEffect::describe_all(HORSE_TAIL.extra), "+2 evasion vs size 1 attackers");
        assert_eq!(ExtraEffect::describe_all(THICK_RUFF.extra), "+10% torso redirect");
        assert_eq!(ExtraEffect::describe_all(STRONGBACK.extra), "+2 carry capacity");
        assert_eq!(ExtraEffect::describe_all(SENSITIVE_WHISKERS.extra), "+1 accuracy");
        assert_eq!(ExtraEffect::describe_all(&[Grip(1)]), "+1 grip on every hand");
        assert_eq!(ExtraEffect::describe_all(&[]), "no effect");
    }

    #[test]
    fn stat_extras_change_the_body() {
        let mut ids = IdGen::default();
        let fox = mundane::fox(&mut ids);
        assert_eq!(fox.vision(), without_extras(&fox).vision() + 2);
        assert_eq!(fox.ranged_evasion(), 2);

        let dragonfly = bugs::giant_dragonfly(&mut ids);
        let bare = without_extras(&dragonfly);
        assert!((dragonfly.extra_accuracy() - bare.extra_accuracy() - 2.0).abs() < 1e-4);
        assert!(dragonfly.speed() >= bare.speed() + 25);

        let wolf = mundane::wolf(&mut ids);
        let (_, with) = wolf.redirect_part().unwrap();
        let (_, without) = without_extras(&wolf).redirect_part().unwrap();
        assert_eq!(with, without + 10);

        let beetle = bugs::giant_dung_beetle(&mut ids);
        assert_eq!(beetle.carry_capacity(), without_extras(&beetle).carry_capacity() + 2);

        // The raccoon's grip is in its paws; its whiskers help its aim.
        let raccoon = mundane::raccoon(&mut ids);
        let hand = raccoon.hands()[0];
        assert_eq!(raccoon.grip(hand), 2);
        assert_eq!(raccoon.grip(hand), without_extras(&raccoon).grip(hand));
        assert!((raccoon.extra_accuracy() - without_extras(&raccoon).extra_accuracy() - 1.0).abs() < 1e-4);

        let griffin = beasts_b1::griffin(&mut ids);
        assert_eq!(griffin.vision(), without_extras(&griffin).vision() + 4);
        assert_eq!(mundane::horse(&mut ids).small_evasion(), 2);
    }
}
