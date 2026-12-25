//! Celestials, tier 3: all-seeing eye, apsara, aurora, capricorn, comet,
//! drangue, einherjar, firebird, fravashi, gandharva, golden ram, guardian
//! angel, haetae, kinnara, snow lion, ugallu, virtue and wind horse.
//! Every number is a GUESS, tuned in the bump sim to its tier's band.

use super::celestials_shared::{
    ANGEL_ARM, ANGEL_FOOT, ANGEL_HAND, ANGEL_LEG, EYE_FOR_AN_EYE_BONUS, HALO, MENDING_BONUS, SINGING_THROAT,
    STARFALL_BONUS,
};
use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::ranged_e::shot_e;
use crate::creatures::{FEATHERED_WINGS, HORSE_TAIL};
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use DamageType::Elemental;
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

/// A head holding the torso, and with an extra.
const HEAD_BARE: &[Category] = &[S];
const HEAD_X: &[Category] = &[S, X];
/// Four limbs (the head slot is the neck), with one or two extras.
const FOUR_LIMBS_X: &[Category] = &[H, L, L, L, L, X];
const FOUR_LIMBS_XX: &[Category] = &[H, L, L, L, L, X, X];
/// Two limbs with extras: birds, and bodies with no legs.
const TWO_LIMBS_XX: &[Category] = &[H, L, L, X, X];

/// Where an extra grows in `assemble`.
const ON_HEAD: usize = 0;
const ON_TORSO: usize = 1;

// ---- All-seeing eye: tier 3, size 2, neutral, lightning. A lone lidless eye. ----

/// The whole creature: an eye with a mind of tier 3, no torso and no limbs.
pub static ALL_SEEING_EYE: PartDef = PartDef {
    element: Some(Element::Lightning),
    ..smart_head(
        "all-seeing eye",
        &[X, X, X],
        18,
        2,
        5.0,
        10,
        DRAGON_INTELLIGENCE,
        Some(AttackDef { verb: "sear", damage: (3, 5), size: 2, kind: Elemental }),
    )
};
/// Its extra: nothing hides from it, +4 vision. It is only light, so half
/// the hits that would land pass through.
pub static ALL_SEEING_PUPIL: PartDef = extra("all-seeing pupil", 8, 1, &[Vision(4), Incorporeal], 2.0);
/// Its extra: a gaze that lays a target bare: 5 tiles, 1-2 lightning,
/// Exposed (+1 damage from every hit) for 3 turns.
pub static EXPOSING_GAZE: PartDef = PartDef {
    element: Some(Element::Lightning),
    ranged: Some(shot_e("gaze", (1, 2), 1, Elemental, 5, 1, 4, Some(Inflict::new(Exposed, 1, 3)))),
    ..extra("exposing gaze", 8, 1, &[], 0.0)
};
/// Its extra: the triangle of light it floats in. It burns what it is
/// pushed into and carries the eye along.
pub static LIGHT_TRIANGLE: PartDef =
    PartDef { attack: blunt("flare", 4, 6, 1), ..extra("light triangle", 8, 1, &[Speed(40.0), Flies(2)], 2.0) };

/// All-seeing eye: the eye, its pupil, its gaze and its triangle.
pub fn all_seeing_eye(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&ALL_SEEING_EYE, None, Lower),
            (&ALL_SEEING_PUPIL, Some(0), Lower),
            (&EXPOSING_GAZE, Some(0), Lower),
            (&LIGHT_TRIANGLE, Some(0), Lower),
        ],
    )
}

// ---- Apsara: tier 3, size 3, prey. A heavenly dancer. ----

pub static APSARA_HEAD: PartDef =
    smart_head("apsara head", HEAD_BARE, 7, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 2, 2));
pub static APSARA_TORSO: PartDef = torso("apsara torso", 30, 3, FOUR_LIMBS_X, 20);
/// A dancer's foot: its kick sweeps every tile round her.
pub static APSARA_FOOT: PartDef =
    PartDef { extra: &[Sweep], point_bonus: 1.0, ..foot("apsara dancing foot", 3, 2, blunt("kick", 2, 4, 2), 0.15) };
/// Torso extra: ankle bells. A melee attacker loses its attack to them one
/// time in four.
pub static ANKLE_BELLS: PartDef = extra("ankle bells", 3, 1, &[Hesitate(25)], 0.5);

/// Apsara: sweeping feet and ankle bells.
pub fn apsara(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &APSARA_HEAD,
        &APSARA_TORSO,
        &biped(&ANGEL_ARM, Some(&ANGEL_HAND), &ANGEL_LEG, Some(&APSARA_FOOT)),
        &[(&ANKLE_BELLS, ON_TORSO)],
    )
}

// ---- Aurora: tier 3, size 3, neutral, lightning. A curtain of light. ----

/// The brightest fold, which sees and steers.
pub static AURORA_CREST: PartDef = PartDef {
    element: Some(Element::Lightning),
    ..head(
        "aurora crest",
        HEAD_BARE,
        16,
        2,
        4.0,
        8,
        Some(AttackDef { verb: "sear", damage: (4, 6), size: 2, kind: Elemental }),
    )
};
pub static AURORA_CURTAIN: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("aurora curtain", 33, 3, TWO_LIMBS_XX, 25) };
/// A hanging fold, one of two. Lightning, so its touch may numb what it
/// brushes. It drags the body along slowly.
pub static AURORA_FOLD: PartDef = PartDef {
    element: Some(Element::Lightning),
    attack: blunt("crackle", 4, 6, 2),
    ..bare_leg("aurora fold", 8, 1, 10.0, 0.3)
};
/// Torso extra: it is only light. Half the hits that would land pass
/// through.
pub static AURORA_GLOW: PartDef = extra("aurora glow", 3, 1, &[Incorporeal], 1.5);

/// Aurora: a curtain with two numbing folds, incorporeal.
pub fn aurora(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &AURORA_CREST,
        &AURORA_CURTAIN,
        &[(&AURORA_FOLD, None, Lower), (&AURORA_FOLD, None, Lower)],
        &[(&AURORA_GLOW, ON_TORSO)],
    )
}

// ---- Capricorn: tier 3, size 3, neutral, water. Goat before, fish behind. ----

pub static CAPRICORN_HEAD: PartDef = head("capricorn head", HEAD_X, 13, 2, 5.0, 10, sharp("bite", 3, 5, 2));
pub static CAPRICORN_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("capricorn scaly torso", 32, 3, TWO_LIMBS_XX, 20) };
pub static CAPRICORN_LEG: PartDef = leg("capricorn foreleg", 5, 2, 24.0, 0.8);
pub static CAPRICORN_HOOF: PartDef = foot("capricorn hoof", 3, 2, blunt("kick", 2, 4, 2), 0.15);
/// Head extra: horns that hit 3 harder on a charge.
pub static CAPRICORN_HORNS: PartDef =
    PartDef { attack: blunt("butt", 1, 3, 2), ..extra("capricorn horns", 4, 1, &[Charge(3)], 1.0) };
/// Torso extra: a fish's tail in place of hind legs. It swims, and its lash
/// hits every tile round the body.
pub static CAPRICORN_TAIL: PartDef = PartDef {
    element: Some(Element::Water),
    attack: blunt("lash", 1, 3, 2),
    ..extra("capricorn fish tail", 5, 2, &[Sweep, Swims], 1.0)
};

/// Capricorn: two forelegs, horns and a fish's tail.
pub fn capricorn(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CAPRICORN_HEAD,
        &CAPRICORN_TORSO,
        &[(&CAPRICORN_LEG, Some(&CAPRICORN_HOOF), Lower), (&CAPRICORN_LEG, Some(&CAPRICORN_HOOF), Lower)],
        &[(&CAPRICORN_HORNS, ON_HEAD), (&CAPRICORN_TAIL, ON_TORSO)],
    )
}

// ---- Comet: tier 3, size 3, predator, fire. A burning head with a long tail. ----

pub static COMET_CORE: PartDef = PartDef {
    element: Some(Element::Fire),
    ..head(
        "comet core",
        HEAD_X,
        14,
        2,
        5.0,
        9,
        Some(AttackDef { verb: "sear", damage: (4, 7), size: 2, kind: Elemental }),
    )
};
/// The coma round the core: the bulk of it, with no limbs.
pub static COMET_COMA: PartDef = PartDef { element: Some(Element::Fire), ..torso("comet coma", 33, 3, &[H, X, X], 25) };
/// Head extra: it calls smaller stars down.
pub static COMET_OMEN: PartDef =
    PartDef { element: Some(Element::Fire), ..extra("comet omen", 4, 1, &[Starfall], STARFALL_BONUS) };
/// Torso extra: a tail of burning ice. Whatever strikes the comet may catch
/// fire from it.
pub static COMET_TAIL: PartDef = PartDef {
    element: Some(Element::Fire),
    attack: blunt("scorch", 4, 6, 2),
    ..extra("comet tail", 5, 2, &[OnStruck(Inflict::new(Burning, 1, 3).with_chance(40))], 1.0)
};
/// Torso extra: a headlong fall. A charge hits 5 harder and knocks its
/// target back.
pub static COMET_PLUNGE: PartDef = extra("comet plunge", 4, 1, &[Charge(5), ChargeKnockback, Speed(45.0)], 2.0);

/// Comet: core, coma and tail, an omen of falling stars.
pub fn comet(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &COMET_CORE,
        &COMET_COMA,
        &[],
        &[(&COMET_OMEN, ON_HEAD), (&COMET_TAIL, ON_TORSO), (&COMET_PLUNGE, ON_TORSO)],
    )
}

// ---- Drangue: tier 3, size 3, predator, lightning. A dragon-fighter. ----

pub static DRANGUE_HEAD: PartDef =
    smart_head("drangue head", HEAD_BARE, 8, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static DRANGUE_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("drangue torso", 22, 3, FOUR_LIMBS_XX, 20) };
/// Torso extra: small wings under his arms. They quicken him but don't
/// carry him.
pub static DRANGUE_WINGS: PartDef = extra("drangue underarm wings", 2, 1, &[Speed(10.0), Evasion(1.0)], 1.0);
/// Torso extra: below half health he hits 20% harder.
pub static DRANGUE_WRATH: PartDef = extra("drangue storm heart", 3, 1, &[WhenHurt(50, &Damage(0.2))], 0.5);

/// Drangue: brawny limbs (he spawns holding a club), small wings, wrath.
pub fn drangue(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &DRANGUE_HEAD,
        &DRANGUE_TORSO,
        &biped(&ANGEL_ARM, Some(&ANGEL_HAND), &ANGEL_LEG, Some(&ANGEL_FOOT)),
        &[(&DRANGUE_WINGS, ON_TORSO), (&DRANGUE_WRATH, ON_TORSO)],
    )
}

// ---- Einherjar: tier 3, size 3, predator, metal. Slain, and up again. ----

pub static EINHERJAR_HEAD: PartDef =
    smart_head("einherjar helmed head", HEAD_BARE, 7, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 2, 2));
/// Metal: that is what makes fire stop him from rising.
pub static EINHERJAR_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("einherjar mailed torso", 22, 3, FOUR_LIMBS_X, 20) };
/// Torso extra: once, he gets up again 5 turns after dying, unless the
/// killing blow carried an element he is weak to (fire).
pub static EINHERJAR_HEART: PartDef = extra("einherjar heart", 3, 1, &[RiseAgain(1)], 1.5);

/// Einherjar: brawny limbs (he spawns holding a spear), a heart that rises.
pub fn einherjar(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &EINHERJAR_HEAD,
        &EINHERJAR_TORSO,
        &biped(&ANGEL_ARM, Some(&ANGEL_HAND), &ANGEL_LEG, Some(&ANGEL_FOOT)),
        &[(&EINHERJAR_HEART, ON_TORSO)],
    )
}

// ---- Firebird: tier 3, size 3, neutral, fire. A bird of glowing plumes. ----

pub static FIREBIRD_HEAD: PartDef = head("firebird head", HEAD_BARE, 13, 2, 5.0, 11, sharp("peck", 3, 6, 2));
pub static FIREBIRD_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("firebird torso", 34, 3, TWO_LIMBS_XX, 20) };
pub static FIREBIRD_LEG: PartDef = leg("firebird leg", 7, 2, 18.0, 1.0);
pub static FIREBIRD_TALON: PartDef = foot("firebird talon", 3, 2, sharp("claw", 3, 5, 2), 0.15);
/// Torso extra: glowing plumes. Each of three flies 3 tiles and burns; they
/// grow back in 8 turns. The glow shows from 3 more tiles away.
pub static FIREBIRD_PLUMES: PartDef = PartDef {
    element: Some(Element::Fire),
    ranged: Some(shot_e("burn", (1, 3), 1, Elemental, 3, 3, 8, Some(Inflict::new(Burning, 1, 3).with_chance(40)))),
    ..extra("firebird plumes", 4, 1, &[Conspicuous(3)], 0.0)
};

/// Firebird: talons, feathered wings and burning plumes.
pub fn firebird(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &FIREBIRD_HEAD,
        &FIREBIRD_TORSO,
        &[(&FIREBIRD_LEG, Some(&FIREBIRD_TALON), Lower), (&FIREBIRD_LEG, Some(&FIREBIRD_TALON), Lower)],
        &[(&FEATHERED_WINGS, ON_TORSO), (&FIREBIRD_PLUMES, ON_TORSO)],
    )
}

// ---- Fravashi: tier 3, size 3, neutral, fire. A spirit in a winged disc. ----

pub static FRAVASHI_HEAD: PartDef =
    smart_head("fravashi head", HEAD_X, 6, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static FRAVASHI_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("fravashi torso", 13, 3, TWO_LIMBS_XX, 20) };
pub static FRAVASHI_HAND: PartDef = hand("fravashi hand", 4, 2, blunt("strike", 2, 4, 2), 0.10, 2);
/// Head extra: a boon that mends whoever it watches over.
pub static FRAVASHI_BOON: PartDef = extra("fravashi boon", 3, 1, &[Mending], MENDING_BONUS);
/// Torso extra: the winged disc it rises from instead of legs. It flies,
/// and shields the whole body (+1 armour).
pub static FRAVASHI_DISC: PartDef = extra("fravashi winged disc", 6, 2, &[Speed(40.0), Armour(1), Flies(3)], 2.0);
/// Torso extra: a spirit. Half the hits that would land pass through.
pub static FRAVASHI_SPIRIT: PartDef = extra("fravashi spirit form", 3, 1, &[Incorporeal], 1.5);

/// Fravashi: two arms, a winged disc for legs, a mending boon.
pub fn fravashi(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &FRAVASHI_HEAD,
        &FRAVASHI_TORSO,
        &[(&ANGEL_ARM, Some(&FRAVASHI_HAND), Upper), (&ANGEL_ARM, Some(&FRAVASHI_HAND), Upper)],
        &[(&FRAVASHI_BOON, ON_HEAD), (&FRAVASHI_DISC, ON_TORSO), (&FRAVASHI_SPIRIT, ON_TORSO)],
    )
}

// ---- Gandharva: tier 3, size 3, neutral. A musician with a horse's head. ----

pub static GANDHARVA_HEAD: PartDef =
    smart_head("gandharva horse head", HEAD_X, 7, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static GANDHARVA_TORSO: PartDef = torso("gandharva torso", 20, 3, FOUR_LIMBS_XX, 20);
/// A hoof whose kick knocks back 1 tile.
pub static GANDHARVA_HOOF: PartDef =
    PartDef { extra: &[Knockback(1)], point_bonus: 0.5, ..foot("gandharva hoof", 4, 2, blunt("kick", 2, 4, 2), 0.15) };
/// Torso extra: a lute. Its chord slows a target up to 4 tiles away.
pub static GANDHARVA_LUTE: PartDef = PartDef {
    ranged: Some(shot_e("sing", (1, 2), 1, DamageType::Blunt, 4, 1, 5, Some(Inflict::new(Slow, 30, 3)))),
    ..extra("gandharva lute", 3, 1, &[], 0.0)
};

/// Gandharva: hoofed legs, a singing throat, a lute, a horse's tail.
pub fn gandharva(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GANDHARVA_HEAD,
        &GANDHARVA_TORSO,
        &biped(&ANGEL_ARM, Some(&ANGEL_HAND), &ANGEL_LEG, Some(&GANDHARVA_HOOF)),
        &[(&SINGING_THROAT, ON_HEAD), (&GANDHARVA_LUTE, ON_TORSO), (&HORSE_TAIL, ON_TORSO)],
    )
}

// ---- Golden ram: tier 3, size 3, neutral, metal. The flying ram. ----

pub static GOLDEN_RAM_HEAD: PartDef = head("golden ram head", HEAD_X, 9, 2, 5.0, 10, sharp("bite", 1, 2, 2));
pub static GOLDEN_RAM_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("golden ram torso", 19, 3, FOUR_LIMBS_XX, 20) };
pub static GOLDEN_RAM_LEG: PartDef = leg("golden ram leg", 5, 2, 16.0, 0.6);
pub static GOLDEN_RAM_HOOF: PartDef = foot("golden ram hoof", 3, 2, blunt("kick", 1, 3, 2), 0.15);
/// Head extra: curled horns that hit 3 harder on a charge.
pub static GOLDEN_RAM_HORNS: PartDef = PartDef {
    element: Some(Element::Metal),
    attack: blunt("butt", 1, 3, 2),
    ..extra("golden ram horns", 5, 1, &[Charge(3)], 1.0)
};
/// Torso extra: the golden fleece. Sharp hits on the torso deal 2 less.
pub static GOLDEN_FLEECE: PartDef =
    PartDef { element: Some(Element::Metal), ..extra("golden fleece", 5, 1, &[SharpProtection(2)], 0.5) };

/// Golden ram: four hooves, horns, the fleece and feathered wings.
pub fn golden_ram(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GOLDEN_RAM_HEAD,
        &GOLDEN_RAM_TORSO,
        &four_legs(&GOLDEN_RAM_LEG, Some(&GOLDEN_RAM_HOOF)),
        &[(&GOLDEN_RAM_HORNS, ON_HEAD), (&GOLDEN_FLEECE, ON_TORSO), (&FEATHERED_WINGS, ON_TORSO)],
    )
}

// ---- Guardian angel: tier 3, size 3, neutral. A broad-winged protector. ----

pub static GUARDIAN_ANGEL_HEAD: PartDef =
    smart_head("guardian angel head", HEAD_X, 4, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 2, 2));
/// Every hit on it deals 2 less.
pub static GUARDIAN_ANGEL_TORSO: PartDef =
    PartDef { extra: &[TorsoArmour(2)], point_bonus: 1.0, ..torso("guardian angel torso", 9, 3, FOUR_LIMBS_X, 25) };
/// Torso extra: broad wings that fly and fold round the body: 20% more hits
/// land on the torso.
pub static GUARDIAN_WINGS: PartDef = extra("guardian wings", 5, 2, &[Redirect(20), Speed(10.0), Flies(3)], 1.0);

/// Guardian angel: brawny limbs (it spawns holding a short sword), a halo
/// and guarding wings.
pub fn guardian_angel(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GUARDIAN_ANGEL_HEAD,
        &GUARDIAN_ANGEL_TORSO,
        &biped(&ANGEL_ARM, Some(&ANGEL_HAND), &ANGEL_LEG, Some(&ANGEL_FOOT)),
        &[(&HALO, ON_HEAD), (&GUARDIAN_WINGS, ON_TORSO)],
    )
}

// ---- Haetae: tier 3, size 3, neutral, water. A horned lion that judges. ----

/// Its bite ignores 1 armour.
pub static HAETAE_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("haetae head", HEAD_X, 10, 2, 5.0, 10, sharp("bite", 3, 5, 2))
};
pub static HAETAE_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("haetae scaly torso", 28, 3, FOUR_LIMBS_X, 20) };
pub static HAETAE_LEG: PartDef = leg("haetae leg", 6, 2, 16.0, 0.6);
pub static HAETAE_PAW: PartDef = foot("haetae paw", 4, 2, sharp("claw", 1, 3, 2), 0.15);
/// Head extra: the horn of judgement. Whatever takes a part off it in melee
/// is paid back (eye for an eye).
pub static HAETAE_HORN: PartDef = extra("haetae horn", 4, 1, &[EyeForAnEye], EYE_FOR_AN_EYE_BONUS);
/// Torso extra: a heart that knows no fear.
pub static HAETAE_HEART: PartDef =
    PartDef { element: Some(Element::Water), ..extra("haetae stout heart", 3, 1, &[FearProof], 0.5) };

/// Haetae: clawed paws, a judging horn and a fearless heart.
pub fn haetae(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &HAETAE_HEAD,
        &HAETAE_TORSO,
        &four_legs(&HAETAE_LEG, Some(&HAETAE_PAW)),
        &[(&HAETAE_HORN, ON_HEAD), (&HAETAE_HEART, ON_TORSO)],
    )
}

// ---- Kinnara: tier 3, size 3, prey. Human above, bird below. ----

pub static KINNARA_HEAD: PartDef =
    smart_head("kinnara head", HEAD_BARE, 6, 2, 5.0, 11, SMART_INTELLIGENCE, sharp("bite", 1, 2, 2));
pub static KINNARA_TORSO: PartDef = torso("kinnara feathered torso", 18, 3, FOUR_LIMBS_XX, 20);
pub static KINNARA_LEG: PartDef = leg("kinnara leg", 5, 2, 22.0, 1.0);
pub static KINNARA_TALON: PartDef = foot("kinnara talon", 3, 2, sharp("scratch", 2, 4, 2), 0.15);
/// Torso extra: a bird's stride, +20 speed.
pub static KINNARA_STRIDE: PartDef = extra("kinnara springy step", 2, 1, &[Speed(20.0)], 1.0);

/// Kinnara: human arms, bird legs and feathered wings.
pub fn kinnara(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &KINNARA_HEAD,
        &KINNARA_TORSO,
        &biped(&ANGEL_ARM, Some(&ANGEL_HAND), &KINNARA_LEG, Some(&KINNARA_TALON)),
        &[(&KINNARA_STRIDE, ON_TORSO), (&FEATHERED_WINGS, ON_TORSO)],
    )
}

// ---- Snow lion: tier 3, size 3, predator, water. White, turquoise-maned. ----

pub static SNOW_LION_HEAD: PartDef = head("snow lion head", HEAD_X, 9, 2, 5.0, 10, sharp("bite", 2, 4, 2));
pub static SNOW_LION_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("snow lion torso", 24, 3, FOUR_LIMBS_X, 20) };
pub static SNOW_LION_LEG: PartDef = leg("snow lion leg", 6, 2, 18.0, 0.8);
/// A cold paw: one claw in four may freeze.
pub static SNOW_LION_PAW: PartDef = PartDef {
    element: Some(Element::Water),
    extra: &[StrikeInflict(Inflict::new(Freezing, 1, 3).with_chance(25))],
    point_bonus: 0.5,
    ..foot("snow lion paw", 3, 1, sharp("claw", 1, 3, 2), 0.15)
};
/// Head extra: a roar every 8 turns that frightens foes within 2 tiles.
pub static SNOW_LION_ROAR: PartDef =
    extra("snow lion roar", 2, 1, &[Burst(2, 8, Inflict::new(Frightened, 30, 2))], 0.0);
/// Torso extra: it bounds from peak to peak, a leap of 3 every 4 turns.
pub static SNOW_LION_HAUNCHES: PartDef = extra("snow lion haunches", 4, 1, &[Leap(3, 4)], 0.5);

/// Snow lion: freezing paws, a roar and a leap.
pub fn snow_lion(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SNOW_LION_HEAD,
        &SNOW_LION_TORSO,
        &four_legs(&SNOW_LION_LEG, Some(&SNOW_LION_PAW)),
        &[(&SNOW_LION_ROAR, ON_HEAD), (&SNOW_LION_HAUNCHES, ON_TORSO)],
    )
}

// ---- Ugallu: tier 3, size 3, predator, lightning. A lion-headed storm demon. ----

/// Lightning, so its bite may numb.
pub static UGALLU_HEAD: PartDef = PartDef {
    element: Some(Element::Lightning),
    ..smart_head("ugallu lion head", HEAD_X, 9, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 5, 2))
};
pub static UGALLU_TORSO: PartDef = torso("ugallu torso", 24, 3, FOUR_LIMBS_X, 20);
/// An eagle's foot.
pub static UGALLU_TALON: PartDef = foot("ugallu eagle foot", 4, 2, sharp("claw", 1, 3, 2), 0.15);
/// Head extra: a roar like thunder. Every 8 turns foes next to it may be
/// stunned (25%).
pub static UGALLU_ROAR: PartDef = PartDef {
    element: Some(Element::Lightning),
    ..extra("ugallu roar", 3, 1, &[Burst(1, 8, Inflict::new(Stun, 0, 1).with_chance(25))], 0.0)
};

/// Ugallu: a numbing bite, a stunning roar, eagle feet (it spawns holding a
/// knife).
pub fn ugallu(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &UGALLU_HEAD,
        &UGALLU_TORSO,
        &biped(&ANGEL_ARM, Some(&ANGEL_HAND), &ANGEL_LEG, Some(&UGALLU_TALON)),
        &[(&UGALLU_ROAR, ON_HEAD)],
    )
}

// ---- Virtue: tier 3, size 3, neutral, wood. An angel of miracles. ----

pub static VIRTUE_HEAD: PartDef =
    smart_head("virtue head", HEAD_X, 5, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 2, 2));
pub static VIRTUE_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("virtue torso", 14, 3, FOUR_LIMBS_XX, 20) };
/// A healing hand: each hit gives the virtue 1 HP back.
pub static VIRTUE_HAND: PartDef = PartDef {
    extra: &[HealOnHit(1)],
    point_bonus: 0.5,
    ..hand("virtue healing hand", 4, 2, blunt("strike", 2, 4, 2), 0.10, 2)
};
/// Torso extra: miracles. The most hurt friend near it is mended.
pub static VIRTUE_GRACE: PartDef =
    PartDef { element: Some(Element::Wood), ..extra("virtue grace", 3, 1, &[Mending], MENDING_BONUS) };

/// Virtue: healing hands, a halo, mending grace and feathered wings.
pub fn virtue(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &VIRTUE_HEAD,
        &VIRTUE_TORSO,
        &biped(&ANGEL_ARM, Some(&VIRTUE_HAND), &ANGEL_LEG, Some(&ANGEL_FOOT)),
        &[(&HALO, ON_HEAD), (&VIRTUE_GRACE, ON_TORSO), (&FEATHERED_WINGS, ON_TORSO)],
    )
}

// ---- Wind horse: tier 3, size 4, prey, lightning. It carries a flaming jewel. ----

pub static WIND_HORSE_HEAD: PartDef = head("wind horse head", HEAD_BARE, 6, 2, 5.0, 10, sharp("bite", 1, 3, 2));
pub static WIND_HORSE_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("wind horse torso", 15, 4, &[H, L, L, L, L, X, X, X], 25) };
pub static WIND_HORSE_LEG: PartDef = leg("wind horse leg", 7, 2, 24.0, 0.8);
pub static WIND_HORSE_HOOF: PartDef = foot("wind horse hoof", 4, 2, blunt("kick", 1, 2, 2), 0.20);
/// Torso extra: a gallop on the wind, +30 speed, and 3 harder on a charge.
pub static WIND_HORSE_GALLOP: PartDef = extra("wind horse gallop", 4, 1, &[Speed(30.0), Charge(3)], 1.5);
/// Torso extra: the wish-granting jewel on its back, +2 regeneration.
pub static WIND_HORSE_JEWEL: PartDef = extra("flaming jewel", 3, 1, &[Regen(2)], 1.0);

/// Wind horse: four hooves, a gallop, the jewel and a horse's tail.
pub fn wind_horse(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WIND_HORSE_HEAD,
        &WIND_HORSE_TORSO,
        &four_legs(&WIND_HORSE_LEG, Some(&WIND_HORSE_HOOF)),
        &[(&WIND_HORSE_GALLOP, ON_TORSO), (&WIND_HORSE_JEWEL, ON_TORSO), (&HORSE_TAIL, ON_TORSO)],
    )
}
