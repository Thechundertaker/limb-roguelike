//! Undead from the tier 3 batch: lich and dullahan. Builders and parts
//! shared with other groups are in `creatures::parts`. Every stat is a
//! GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::undead_b2::BLOODLESS_BONES;
use crate::element::Element;
use crate::status::{Inflict, StatusKind};
use Category::{Extra as X, Head as H, Limb as L};
use LimbPos::{Lower, Upper};

// ---- Lich: tier 4, size 2. A frail skeleton with a great mind. ----

/// Two extras on the torso: the stitching kit and its bloodless bones.
const LICH_TORSO_SLOTS: &[Category] = &[H, L, L, L, L, X, X];

/// Dread hangs about it: hostile creatures within 2 tiles have 15% a
/// turn to flee a step (consistency audit finding 45). GUESS.
pub static LICH_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::Aura(2, Inflict::new(StatusKind::Frightened, 15, 1))],
    point_bonus: 0.5,
    ..smart_head("lich skull", ANIMAL_HEAD_SLOTS, 9, 1, 7.0, 12, 14.0, None)
};
pub static LICH_TORSO: PartDef = torso("lich bony torso", 30, 2, LICH_TORSO_SLOTS, 20);
pub static LICH_ARM: PartDef = limb("lich bony arm", Upper, 5, 1, true, 2.5, (0.0, 0.0, 0.0));
/// A withering touch is no cut: blunt, and half its hits leave the
/// target weakened (-1 damage a hit) for 3 turns (consistency audit
/// finding 43). GUESS.
pub static LICH_HAND: PartDef = PartDef {
    element: Some(Element::Wood),
    name: "lich withering hand",
    natural: Upper,
    max_hp: 3,
    attack: hit("wither", 6, 10, 1, DamageType::Blunt),
    upper_eff: 0.15,
    grasping: true,
    grip: 2,
    extra: &[ExtraEffect::StrikeInflict(Inflict::new(StatusKind::Weakened, 1, 3).with_chance(50))],
    point_bonus: 0.5,
    ..BLANK
};
pub static LICH_LEG: PartDef = limb("lich bony leg", Lower, 6, 1, false, 1.0, (0.0, 22.0, 1.2));
/// Torso extra: the stitching action (src/game/tier3.rs). GUESS bonus.
pub static STITCHING_KIT: PartDef = extra("stitching kit", 2, 1, &[ExtraEffect::StitchingKit], 1.0);

/// Lich: two withering hands, bony legs, a stitching kit, and a
/// skeleton's bloodless bones (no poison, no bleeding: consistency audit
/// finding 14).
pub fn lich(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&LICH_HEAD, None, Lower),
            (&LICH_TORSO, Some(0), Lower),
            (&LICH_ARM, Some(1), Upper),
            (&LICH_ARM, Some(1), Upper),
            (&LICH_LEG, Some(1), Lower),
            (&LICH_LEG, Some(1), Lower),
            (&LICH_HAND, Some(2), Upper),
            (&LICH_HAND, Some(3), Upper),
            (&STITCHING_KIT, Some(1), Lower),
            (&BLOODLESS_BONES, Some(1), Lower),
        ],
    )
}

// ---- Dullahan: tier 4, size 3. A headless knight carrying its head. ----

/// Its own head. Like an animal's, it is the root of the body and holds
/// the torso, but in play it is carried in a hand: hits on that hand may
/// land on the head instead (`Game::hit_held_head`).
/// Its dead stare unnerves: hostile creatures next to it have 20% a turn
/// to flee a step (consistency audit finding 45). GUESS.
pub static DULLAHAN_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::Aura(1, Inflict::new(StatusKind::Frightened, 20, 1))],
    point_bonus: 0.5,
    ..smart_head("dullahan head", ANIMAL_HEAD_SLOTS, 8, 1, 6.0, 10, 12.0, hit("bite", 1, 3, 1, DamageType::Sharp))
};
/// The torso's head slot (its neck) is empty from the start.
pub static DULLAHAN_TORSO: PartDef = PartDef {
    element: Some(Element::Metal),
    armored: true,
    point_bonus: 0.5,
    ..torso("dullahan armoured torso", 32, 3, TAILED_TORSO_SLOTS, 30)
};
pub static DULLAHAN_ARM: PartDef = PartDef {
    element: Some(Element::Metal),
    armored: true,
    point_bonus: 0.5,
    ..limb("dullahan armoured arm", Upper, 7, 2, true, 2.0, (0.0, 0.0, 0.0))
};
/// A "fist", not a "gauntlet": that is the name of a piece of gear it
/// could wear on this very hand (consistency audit finding 44). Metal (an
/// armoured blade-hand): 30% of its slashes bleed 1 a turn for 3 turns.
/// GUESS.
pub static DULLAHAN_HAND: PartDef = PartDef {
    element: Some(Element::Metal),
    name: "dullahan fist",
    extra: &[ExtraEffect::StrikeInflict(Inflict::new(StatusKind::Bleed, 1, 3).with_chance(30))],
    natural: Upper,
    max_hp: 4,
    attack: hit("slash", 6, 9, 2, DamageType::Sharp),
    upper_eff: 0.10,
    grasping: true,
    grip: 2,
    armored: true,
    point_bonus: 0.5,
    ..BLANK
};
/// The hand that carries its head: no attack, holds nothing else. Half
/// the hits on it land on the head (GUESS).
pub static DULLAHAN_HEAD_HAND: PartDef =
    PartDef { name: "dullahan head-holding hand", natural: Upper, max_hp: 4, armored: true, point_bonus: 0.5, ..BLANK };
pub static DULLAHAN_LEG: PartDef = PartDef {
    element: Some(Element::Metal),
    armored: true,
    point_bonus: 0.5,
    ..limb("dullahan armoured leg", Lower, 8, 2, false, 1.0, (0.0, 24.0, 0.8))
};
/// Torso extra: picks up loose heads and grafts them onto its neck.
pub static NECK_STUMP: PartDef = extra("dullahan neck stump", 3, 1, &[ExtraEffect::HeadTaker], 1.0);

/// Dullahan: armoured torso, arms and legs; an empty neck (the torso's
/// head slot); its head carried in its left hand.
pub fn dullahan(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&DULLAHAN_HEAD, None, Lower),
            (&DULLAHAN_TORSO, Some(0), Lower),
            (&DULLAHAN_ARM, Some(1), Upper),
            (&DULLAHAN_ARM, Some(1), Upper),
            (&DULLAHAN_LEG, Some(1), Lower),
            (&DULLAHAN_LEG, Some(1), Lower),
            (&DULLAHAN_HAND, Some(2), Upper),
            (&DULLAHAN_HEAD_HAND, Some(3), Upper),
            (&NECK_STUMP, Some(1), Lower),
        ],
    )
}
