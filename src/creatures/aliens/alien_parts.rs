//! Alien parts, living flesh and machine: heads (bulb skull, lamprey crown,
//! eyestalk cluster, visor dome, brain jar), torsos (grey trunk, brood
//! carapace, gel sac, saucer hull, reactor chest), limbs, limb ends and
//! extras.
//!
//! All numbers are GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::element::Element;
use crate::game::Species;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind};
use Category::{Extra as X, Head as H, Limb as L};
use ExtraEffect::*;
use LimbPos::Upper;

/// Every alien part. Not in `ALL_PARTS` on purpose (see `NOTES.md`).
pub static ALIEN_PARTS: &[&PartDef] = &[
    // Heads.
    &BULB_SKULL,
    &LAMPREY_CROWN,
    &EYESTALK_CLUSTER,
    &VISOR_DOME,
    &BRAIN_JAR,
    // Torsos.
    &GREY_TRUNK,
    &BROOD_CARAPACE,
    &GEL_SAC,
    &SAUCER_HULL,
    &REACTOR_CHEST,
    // Limbs.
    &TOO_LONG_ARM,
    &WHIP_TENTACLE,
    &BACKWARD_LEG,
    &ROOT_LEG,
    &PHASE_LEG,
    &STILT_LEG,
    &HOVER_POD,
    &FOLDING_ARM,
    // Hands and feet.
    &SUCKER_PAD,
    &TENDRIL_BUNDLE,
    &BARBED_HOOF,
    &GRAFTING_CLAW,
    &RAY_EMITTER,
    &SURGEONS_HAND,
    &PROBE_FINGER,
    // Extras.
    &ANTENNA,
    &SECOND_PULSE,
    &SPORE_VENTS,
    &CLOAK_SKIN,
    &TRANSLATOR,
];

/// Make a template an alien part.
pub(super) const fn alien(def: PartDef) -> PartDef {
    PartDef { alien: Some(Share::Full), ..def }
}

// ---- Heads ----

/// Sees far and aims well, but has no attack.
pub static BULB_SKULL: PartDef = alien(smart_head("bulb skull", &[], 12, 3, 9.0, 14, ALIEN_INTELLIGENCE, None));

pub static LAMPREY_CROWN: PartDef = alien(PartDef {
    extra: &[HealOnHit(2)],
    ..smart_head("lamprey crown", &[], 14, 2, 6.0, 9, ALIEN_INTELLIGENCE, sharp("latch onto", 3, 7, 2))
});

pub static EYESTALK_CLUSTER: PartDef = alien(PartDef {
    extra: &[SeesThroughWalls(4)],
    point_bonus: 0.5,
    ..smart_head("eyestalk cluster", &[], 10, 2, 8.0, 12, ALIEN_INTELLIGENCE, None)
});

pub static VISOR_DOME: PartDef = alien(PartDef {
    ranged: Some(NaturalRanged {
        verb: "burn",
        damage: (3, 7),
        size: 2,
        kind: DamageType::Sharp,
        range: RangeDef { min: 1, max: 9, falloff: 2.0 },
        charges: 1,
        recharge: 3,
        inflict: None,
    }),
    ..smart_head("visor dome", &[], 14, 2, 8.0, 12, ALIEN_INTELLIGENCE, None)
});

pub static BRAIN_JAR: PartDef = alien(PartDef {
    extra: &[FearProof, BlindProof],
    point_bonus: 0.5,
    ..smart_head("brain jar", &[], 10, 2, 7.0, 9, ALIEN_INTELLIGENCE, None)
});

// ---- Torsos ----

pub static GREY_TRUNK: PartDef =
    alien(PartDef { extra: &[Evasion(4.0)], ..torso("grey trunk", 18, 2, &[H, L, L, L, L, X], 25) });

pub static BROOD_CARAPACE: PartDef = alien(PartDef {
    armored: true,
    extra: &[HatchWhenStruck { damage: 6, every: 8, young: Species::Spiderling }],
    point_bonus: 1.0,
    ..torso("brood carapace", 26, 4, &[H, L, L, L, L, X], 30)
});

pub static GEL_SAC: PartDef =
    alien(PartDef { extra: &[HoldsFast], point_bonus: 1.0, ..torso("gel sac", 24, 3, &[H, L, L, L, L, X], 30) });

pub static SAUCER_HULL: PartDef =
    alien(PartDef { extra: &[Flies(4)], ..torso("saucer hull", 30, 4, &[H, L, L, L, L, X], 35) });

pub static REACTOR_CHEST: PartDef = alien(PartDef {
    armored: true,
    extra: &[Burst(1, 5, Inflict::new(StatusKind::Burning, 2, 3))],
    point_bonus: 1.0,
    ..torso("reactor chest", 26, 3, &[H, L, L, L, L, X], 30)
});

// ---- Limbs ----

pub static TOO_LONG_ARM: PartDef = alien(PartDef {
    extra: &[LongReach],
    point_bonus: 0.5,
    ..limb("too-long arm", Upper, 11, 2, true, 3.0, (1.0, 12.0, 1.0))
});

pub static WHIP_TENTACLE: PartDef = alien(PartDef {
    attack: blunt("lash", 3, 6, 2),
    extra: &[Grab { damage: 1 }],
    point_bonus: 1.5,
    ..limb("whip tentacle", Upper, 12, 2, false, 2.0, (0.0, 15.0, 1.0))
});

pub static BACKWARD_LEG: PartDef = alien(PartDef { extra: &[Leap(3, 8)], ..leg("backward leg", 12, 2, 32.0, 3.0) });

pub static ROOT_LEG: PartDef =
    alien(PartDef { extra: &[WhenStill(&RegenEvery(2, 1))], point_bonus: 0.5, ..leg("root leg", 18, 3, 20.0, 0.0) });

pub static PHASE_LEG: PartDef =
    alien(PartDef { extra: &[WallStep(10)], point_bonus: 0.5, ..leg("phase leg", 11, 2, 30.0, 4.0) });

pub static STILT_LEG: PartDef =
    alien(PartDef { extra: &[Strides], point_bonus: 0.5, ..leg("stilt leg", 12, 3, 34.0, 1.0) });

/// Very fast, and no good at dodging.
pub static HOVER_POD: PartDef = alien(bare_leg("hover pod", 12, 2, 50.0, 0.0));

pub static FOLDING_ARM: PartDef = alien(PartDef {
    extra: &[StrikesLeavers],
    point_bonus: 0.5,
    ..limb("folding arm", Upper, 12, 2, true, 3.0, (1.0, 12.0, 0.0))
});

// ---- Hands and feet ----

pub static SUCKER_PAD: PartDef = alien(PartDef {
    extra: &[PassStatus],
    point_bonus: 0.5,
    ..hand("sucker pad", 8, 1, blunt("slap", 2, 5, 1), 0.15, 1)
});

pub static TENDRIL_BUNDLE: PartDef = alien(PartDef {
    extra: &[HoldsTwo],
    point_bonus: 0.5,
    ..hand("tendril bundle", 9, 1, blunt("whip", 2, 5, 1), 0.15, 3)
});

pub static BARBED_HOOF: PartDef = alien(PartDef {
    extra: &[StrikeInflict(Inflict::new(StatusKind::Bleed, 1, 4).with_chance(60))],
    ..foot("barbed hoof", 10, 2, sharp("kick", 3, 7, 2), 0.2)
});

/// Its aliens never graft (Chig), so none is made with one
/// (`alien_builder`): it is a prize only.
pub static GRAFTING_CLAW: PartDef = alien(PartDef {
    extra: &[LimbThief],
    point_bonus: 1.0,
    ..hand("grafting claw", 10, 2, sharp("claw", 3, 6, 2), 0.1, 2)
});

pub static RAY_EMITTER: PartDef = alien(PartDef {
    element: Some(Element::Fire),
    ranged: Some(NaturalRanged {
        verb: "scorch",
        damage: (3, 6),
        size: 1,
        kind: DamageType::Elemental,
        range: RangeDef { min: 1, max: 4, falloff: 3.0 },
        charges: 1,
        recharge: 2,
        inflict: None,
    }),
    ..hand("ray emitter", 8, 1, None, 0.1, 0)
});

pub static SURGEONS_HAND: PartDef = alien(PartDef {
    extra: &[SeverBonus(1.0)],
    point_bonus: 0.5,
    ..hand("surgeon's hand", 8, 1, sharp("slice", 2, 6, 1), 0.2, 2)
});

pub static PROBE_FINGER: PartDef = alien(PartDef {
    extra: &[StrikeInflict(Inflict::new(StatusKind::Numbed, 0, 3).with_chance(50))],
    ..hand("probe finger", 8, 1, sharp("probe", 2, 6, 1), 0.2, 2)
});

// ---- Extras ----

pub static ANTENNA: PartDef = alien(extra("antenna", 5, 1, &[SensesAll], 0.5));
pub static SECOND_PULSE: PartDef = alien(extra("second pulse", 6, 1, &[ExtraEffect::SecondPulse], 2.0));
pub static SPORE_VENTS: PartDef =
    alien(extra("spore vents", 6, 1, &[OnStruck(Inflict::new(StatusKind::Blinded, 2, 2).with_chance(50))], 0.0));
pub static CLOAK_SKIN: PartDef = alien(extra("cloak skin", 6, 1, &[HardToSee(4)], 1.0));
pub static TRANSLATOR: PartDef = alien(extra("translator", 5, 1, &[Intelligence(4)], 0.0));
