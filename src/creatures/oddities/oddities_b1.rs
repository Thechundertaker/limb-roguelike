//! Elementals, constructs and oddities from the first fantastic batch
//! (roster draft 2026-12-15): salamander, ooze, gargoyle and mandrake.
//! Builders and parts shared with other groups stay in
//! `creatures::fantastic`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::fantastic::*;
use crate::creatures::parts::*;
use crate::creatures::ROOT_SCREAM;
use crate::element::Element;
use crate::status::{Inflict, StatusKind};
use LimbPos::{Lower, Upper};

// ---- Salamander: a small lizard too hot to touch. Tier 2, size 1. ----

pub static SALAMANDER_HEAD: PartDef =
    head("salamander head", ANIMAL_HEAD_SLOTS, 5, 1, 5.0, 7, hit("bite", 2, 4, 1, DamageType::Sharp));
/// Fire (the mythic fire salamander).
pub static SALAMANDER_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("salamander torso", 11, 1, TAILED_TORSO_SLOTS, 15) };
pub static SALAMANDER_LEG: PartDef = limb("salamander leg", Lower, 2, 1, true, 1.0, (0.0, 13.0, 0.6));
pub static SALAMANDER_FOOT: PartDef = PartDef {
    name: "salamander clawed foot",
    max_hp: 1,
    attack: hit("scratch", 1, 2, 1, DamageType::Sharp),
    lower_eff: 0.10,
    ..BLANK
};
/// Torso extra: melee attackers take 2 damage, and a quarter of the
/// blows that land on it set the attacker burning (1 a turn, 2 turns:
/// consistency audit finding 45). The formula prices the status. GUESS.
pub static EMBER_SKIN: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra(
        "ember skin",
        2,
        1,
        &[
            ExtraEffect::Thorns { damage: 2, sharp: false },
            ExtraEffect::OnStruck(Inflict::new(StatusKind::Burning, 1, 2).with_chance(25)),
            ExtraEffect::Conspicuous(2),
        ],
        0.5,
    )
};

/// Salamander: four legs with clawed feet, ember skin.
pub fn salamander(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&SALAMANDER_HEAD, None, Lower), (&SALAMANDER_TORSO, Some(0), Lower)];
    spec.extend((0..4).map(|_| (&SALAMANDER_LEG, Some(1), Lower)));
    spec.extend((2..6).map(|i| (&SALAMANDER_FOOT, Some(i), Lower)));
    spec.push((&EMBER_SKIN, Some(1), Lower));
    build(ids, &spec)
}

// ---- Ooze: a jelly that slaps and dissolves blades. Tier 2, size 2. ----

/// The nucleus: it sees and steers, but can't attack.
pub static OOZE_NUCLEUS: PartDef = head("ooze nucleus", ANIMAL_HEAD_SLOTS, 8, 1, 7.0, 5, None);
/// A jelly body with two pseudopod slots and an extra. Water (slime,
/// Chig F13).
pub static OOZE_BODY: PartDef = PartDef {
    slots: &[Category::Head, Category::Limb, Category::Limb, Category::Extra],
    element: Some(Element::Water),
    ..torso("ooze jelly body", 50, 2, TAILED_TORSO_SLOTS, 60)
};
/// A pseudopod is a limb that slaps by itself. Its attack adds no points
/// by limb stats alone, so it gets a whole point on top. GUESS.
pub static OOZE_PSEUDOPOD: PartDef = PartDef {
    attack: hit("slap", 5, 8, 2, DamageType::Blunt),
    point_bonus: 1.0,
    ..limb("ooze pseudopod", Upper, 6, 2, false, 2.0, (0.0, 8.0, 0.2))
};
/// Torso extra: sharp hits on the body deal 2 less, and its acid eats at
/// whatever strikes it: 15% to leave the attacker exposed (+1 damage from
/// every hit) for 2 turns (consistency audit findings 44 and 45: the
/// membrane had no acid, and nothing natural left a foe Exposed). The
/// formula prices the status; the bonus is for the sharp protection.
/// Wood (acid, Chig F13); its Exposed stays plain Exposed. GUESS.
pub static ACID_MEMBRANE: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra(
        "acid membrane",
        3,
        1,
        &[
            ExtraEffect::SharpProtection(2),
            ExtraEffect::OnStruck(Inflict::new(StatusKind::Exposed, 1, 2).with_chance(15)),
        ],
        0.5,
    )
};

/// Ooze: a nucleus in a jelly body, two pseudopods, an acid membrane.
pub fn ooze(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&OOZE_NUCLEUS, None, Lower),
            (&OOZE_BODY, Some(0), Lower),
            (&OOZE_PSEUDOPOD, Some(1), Upper),
            (&OOZE_PSEUDOPOD, Some(1), Upper),
            (&ACID_MEMBRANE, Some(1), Lower),
        ],
    )
}

// ---- Gargoyle: stone that hardens when it stands still. Tier 3, size 2. ----

pub static GARGOYLE_HEAD: PartDef = PartDef {
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    element: Some(Element::Earth),
    affinity_only: true,
    ..head("gargoyle stone head", ANIMAL_HEAD_SLOTS, 6, 1, 5.0, 8, hit("bite", 2, 4, 1, DamageType::Sharp))
};
pub static GARGOYLE_TORSO: PartDef = PartDef {
    armored: true,
    extra: GARGOYLE_STONE,
    point_bonus: 1.0,
    element: Some(Element::Earth),
    ..torso("gargoyle stone torso", 18, 2, TAILED_TORSO_SLOTS, 25)
};
/// Stone all through, like the stone golem: nothing in it bleeds or
/// takes poison (consistency audit finding 14, widened to the other stone
/// body).
const GARGOYLE_STONE: &[ExtraEffect] = &[ExtraEffect::PoisonProof, ExtraEffect::BleedProof];
pub static GARGOYLE_ARM: PartDef = limb("gargoyle arm", Upper, 6, 2, true, 1.5, (0.0, 10.0, 0.6));
pub static GARGOYLE_CLAW: PartDef = hand("gargoyle claw", 4, 1, hit("claw", 2, 5, 2, DamageType::Sharp), 0.10, 0);
pub static GARGOYLE_LEG: PartDef = limb("gargoyle leg", Lower, 6, 2, false, 1.0, (0.0, 18.0, 0.8));
/// Torso extra: +5 speed; +1 armour after standing still (was +2: it
/// all but nullified a human's punches). GUESS.
pub static STONE_WINGS: PartDef = PartDef {
    size: 2,
    element: Some(Element::Earth),
    ..extra(
        "stone wings",
        4,
        1,
        &[
            ExtraEffect::Speed(5.0),
            ExtraEffect::WhenStill(&ExtraEffect::Armour(1)),
            ExtraEffect::Evasion(-1.0),
            ExtraEffect::Flies(2),
        ],
        0.5,
    )
};

/// Gargoyle: stone head and torso, clawed arms, two legs, stone wings.
/// 5-tile sim pass: bite 2-4 to 1-3, claws 2-4 to 1-4. GUESS.
pub fn gargoyle(ids: &mut IdGen) -> Body {
    humanoid(
        ids,
        &GARGOYLE_HEAD,
        &GARGOYLE_TORSO,
        (&GARGOYLE_ARM, &GARGOYLE_CLAW),
        (&GARGOYLE_LEG, None),
        &[(&STONE_WINGS, 1)],
    )
}

// ---- Mandrake: tier 1, size 1. A walking root that screams. ----

/// Wood: the mandrake is a root all through.
pub static MANDRAKE_HEAD: PartDef =
    PartDef { element: Some(Element::Wood), ..head("mandrake root head", EXTRA_HEAD_SLOTS, 3, 1, 3.0, 6, None) };
pub static MANDRAKE_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("mandrake root torso", 5, 1, TORSO_SLOTS, 10) };
pub static MANDRAKE_ARM: PartDef =
    PartDef { element: Some(Element::Wood), ..limb("mandrake root arm", Upper, 2, 1, false, 0.5, (0.0, 5.0, 0.2)) };
pub static MANDRAKE_LEG: PartDef =
    PartDef { element: Some(Element::Wood), ..limb("mandrake root leg", Lower, 2, 1, false, 0.3, (0.0, 8.0, 0.3)) };

/// Mandrake: no attack; its root scream stuns adjacent enemies for 1 turn
/// the first time it is hit.
pub fn mandrake(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &MANDRAKE_HEAD,
        &MANDRAKE_TORSO,
        &[
            (&MANDRAKE_ARM, None, Upper),
            (&MANDRAKE_ARM, None, Upper),
            (&MANDRAKE_LEG, None, Lower),
            (&MANDRAKE_LEG, None, Lower),
        ],
        &[(&ROOT_SCREAM, 0)],
    )
}
