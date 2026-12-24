//! Humanoids, creature batch 4 (groups to 75, Chig 2026-12-21): bogle,
//! troglodyte, selkie, woodwose and sasquatch. None has tier 3
//! intelligence: their heads carry `SMART_INTELLIGENCE` like the other
//! humanoids. Bodies are head-rooted (index 0 the head, index 1 the torso
//! hanging from it) like batch 3, and reuse batch 3's shared limbs. Every
//! number is a GUESS, tuned in the bump sim to the power tiers.

use super::humanoids_b3::{
    HU3_GIANT_ARM, HU3_GIANT_FOOT, HU3_GIANT_LEG, HU3_MAN_ARM, HU3_MAN_FOOT, HU3_MAN_HAND, HU3_MAN_LEG, HU3_SMALL_ARM,
    HU3_SMALL_FOOT, HU3_SMALL_HAND, HU3_SMALL_LEG,
};
use crate::body::*;
use crate::creatures::parts::*;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// A head holding the torso and one extra.
const HU4_HEAD_X: &[Category] = &[S, X];
/// A head holding the torso only.
const HU4_HEAD: &[Category] = &[S];
/// Two arms, two legs, one extra (the torso's head slot is the neck).
const HU4_BODY_X: &[Category] = &[H, L, L, L, L, X];
/// Two arms, two legs, two extras.
const HU4_BODY_XX: &[Category] = &[H, L, L, L, L, X, X];

/// Where an extra grows in `hu4_man`: the head or the torso.
const HU4_ON_HEAD: usize = 0;
const HU4_ON_TORSO: usize = 1;

/// Head (0), torso (1), two arms with hands and two legs with feet on the
/// torso, then extras on the head (0) or torso (1).
#[allow(clippy::too_many_arguments)]
fn hu4_man(
    ids: &mut IdGen,
    head: &'static PartDef,
    torso: &'static PartDef,
    arm: &'static PartDef,
    hand: &'static PartDef,
    leg: &'static PartDef,
    foot: &'static PartDef,
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let mut spec = vec![
        (head, None, Lower),
        (torso, Some(0), Lower),
        (arm, Some(1), Upper),
        (arm, Some(1), Upper),
        (leg, Some(1), Lower),
        (leg, Some(1), Lower),
        (hand, Some(2), Upper),
        (hand, Some(3), Upper),
        (foot, Some(4), Lower),
        (foot, Some(5), Lower),
    ];
    spec.extend(extras.iter().map(|(def, holder)| (*def, Some(*holder), Lower)));
    build(ids, &spec)
}

// ======================= Tier 1 =======================

// ---- Bogle: tier 1, size 2, predator. A nasty little bogey. ----

pub static BOGLE_HEAD: PartDef =
    smart_head("bogle head", HU4_HEAD_X, 3, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 1, 1));
pub static BOGLE_TORSO: PartDef = torso("bogle torso", 6, 2, HU4_BODY_X, 20);
/// Head extra: a horrid bogey face; foes next to it may take fright
/// (20% a turn to flee a step). GUESS.
pub static BOGLE_FACE: PartDef = extra("bogle face", 2, 1, &[Aura(1, Inflict::new(Frightened, 20, 1))], 0.0);

/// Bogle: small folk limbs, a frightening face.
pub fn bogle(ids: &mut IdGen) -> Body {
    hu4_man(
        ids,
        &BOGLE_HEAD,
        &BOGLE_TORSO,
        &HU3_SMALL_ARM,
        &HU3_SMALL_HAND,
        &HU3_SMALL_LEG,
        &HU3_SMALL_FOOT,
        &[(&BOGLE_FACE, HU4_ON_HEAD)],
    )
}

// ======================= Tier 2 =======================

// ---- Troglodyte: tier 2, size 3, predator, earth. A reeking cave dweller. ----

pub static TROGLODYTE_HEAD: PartDef =
    smart_head("troglodyte head", HU4_HEAD, 6, 2, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static TROGLODYTE_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("troglodyte scaly torso", 24, 3, HU4_BODY_X, 20) };
/// Clawed hands. GUESS.
pub static TROGLODYTE_HAND: PartDef = hand("troglodyte clawed hand", 3, 2, sharp("claw", 2, 3, 2), 0.10, 2);
/// Torso extra: a reeking musk; foes next to it are weakened (1 less
/// damage a hit) while they stay near. GUESS.
pub static TROGLODYTE_STENCH: PartDef = extra("troglodyte stench", 2, 1, &[Aura(1, Inflict::new(Weakened, 1, 1))], 0.0);

/// Troglodyte: clawed hands, a weakening stench.
pub fn troglodyte(ids: &mut IdGen) -> Body {
    hu4_man(
        ids,
        &TROGLODYTE_HEAD,
        &TROGLODYTE_TORSO,
        &HU3_MAN_ARM,
        &TROGLODYTE_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&TROGLODYTE_STENCH, HU4_ON_TORSO)],
    )
}

// ---- Selkie: tier 2, size 3, neutral, water. A seal in a woman's shape. ----

pub static SELKIE_HEAD: PartDef =
    smart_head("selkie head", HU4_HEAD, 6, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static SELKIE_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("selkie torso", 22, 3, HU4_BODY_XX, 20) };
/// Torso extra: the shed sealskin. Once, a hit on the torso lands on the
/// skin instead, which slips off whole (decoy); slick, +1 evasion. GUESS.
pub static SELKIE_SEALSKIN: PartDef = extra("selkie sealskin", 3, 1, &[Decoy, Evasion(1.0), Swims], 0.5);
/// Torso extra: a sea heart, water hits heal it (element-fed); a swimmer's
/// ease, +10 speed. Water. GUESS.
pub static SELKIE_HEART: PartDef =
    PartDef { element: Some(Element::Water), ..extra("selkie sea heart", 2, 1, &[ElementFed, Speed(10.0)], 0.5) };

/// Selkie: brawny limbs, a shed sealskin, a sea heart.
pub fn selkie(ids: &mut IdGen) -> Body {
    hu4_man(
        ids,
        &SELKIE_HEAD,
        &SELKIE_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&SELKIE_SEALSKIN, HU4_ON_TORSO), (&SELKIE_HEART, HU4_ON_TORSO)],
    )
}

// ======================= Tier 3 =======================

// ---- Woodwose: tier 3, size 3, neutral, wood. The hairy wild man. ----

pub static WOODWOSE_HEAD: PartDef =
    smart_head("woodwose shaggy head", HU4_HEAD, 9, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static WOODWOSE_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("woodwose hairy torso", 32, 3, HU4_BODY_XX, 20) };
/// Huge hands that grab and squeeze 2 a turn. GUESS.
pub static WOODWOSE_HAND: PartDef = PartDef {
    extra: &[Grab { damage: 2 }],
    point_bonus: 1.0,
    ..hand("woodwose huge hand", 4, 2, blunt("punch", 2, 3, 2), 0.10, 3)
};
/// Torso extra: a matted pelt of hair and moss, sharp hits on the torso
/// deal 1 less. GUESS.
pub static WOODWOSE_PELT: PartDef = extra("woodwose matted pelt", 4, 1, &[SharpProtection(1)], 0.0);
/// Torso extra: wild vigour, +1 HP every 3 turns. GUESS.
pub static WOODWOSE_VIGOUR: PartDef = extra("woodwose wild vigour", 3, 1, &[RegenEvery(1, 3)], 0.5);

/// Woodwose: grabbing hands, a matted pelt, wild vigour.
pub fn woodwose(ids: &mut IdGen) -> Body {
    hu4_man(
        ids,
        &WOODWOSE_HEAD,
        &WOODWOSE_TORSO,
        &HU3_MAN_ARM,
        &WOODWOSE_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&WOODWOSE_PELT, HU4_ON_TORSO), (&WOODWOSE_VIGOUR, HU4_ON_TORSO)],
    )
}

// ======================= Tier 4 =======================

// ---- Sasquatch: tier 4, size 4, prey, earth. A huge, shy forest giant. ----

pub static SASQUATCH_HEAD: PartDef =
    smart_head("sasquatch head", HU4_HEAD, 14, 2, 5.0, 12, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static SASQUATCH_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("sasquatch torso", 54, 4, HU4_BODY_XX, 25) };
/// Big hairy hands. GUESS.
pub static SASQUATCH_HAND: PartDef = hand("sasquatch hand", 6, 2, blunt("pound", 2, 4, 2), 0.10, 3);
/// Torso extra: throws rocks, 5 tiles, 2 charges, knocks the target back
/// (like the hill giant's boulders). GUESS.
pub static SASQUATCH_ROCKS: PartDef = PartDef {
    ranged: Some(NaturalRanged {
        verb: "hurl",
        damage: (2, 5),
        size: 3,
        kind: DamageType::Blunt,
        range: RangeDef { min: 1, max: 5, falloff: 4.0 },
        charges: 2,
        recharge: 6,
        inflict: None,
    }),
    ..extra("sasquatch rock pile", 4, 1, &[Knockback(1)], 0.5)
};
/// Torso extra: shy and elusive, hard to hit from afar (+3 evasion vs
/// ranged attacks) and quick to spot you (+2 vision). GUESS.
pub static SASQUATCH_GAIT: PartDef = extra("sasquatch elusive gait", 3, 1, &[RangedEvasion(3.0), Vision(2)], 1.0);

/// Sasquatch: giant limbs, a rock pile to throw, an elusive gait.
pub fn sasquatch(ids: &mut IdGen) -> Body {
    hu4_man(
        ids,
        &SASQUATCH_HEAD,
        &SASQUATCH_TORSO,
        &HU3_GIANT_ARM,
        &SASQUATCH_HAND,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&SASQUATCH_ROCKS, HU4_ON_TORSO), (&SASQUATCH_GAIT, HU4_ON_TORSO)],
    )
}
