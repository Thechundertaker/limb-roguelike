//! Humanoids from the tier 3 batch: sphinx, rakshasa and three-headed ogre.
//! Builders and parts shared with other groups are in `creatures::parts`.
//! Every stat is a GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use Category::{Extra as X, Head as H, Limb as L};
use LimbPos::{Lower, Upper};

// ---- Sphinx: tier 5, size 4. A lion with eagle wings and a sage's head. ----

pub static SPHINX_HEAD: PartDef =
    smart_head("sphinx head", ANIMAL_HEAD_SLOTS, 12, 2, 6.0, 12, 12.0, hit("bite", 3, 6, 2, DamageType::Sharp));
pub static SPHINX_TORSO: PartDef = torso("sphinx lion torso", 30, 4, TAILED_TORSO_SLOTS, 25);
pub static SPHINX_LEG: PartDef = limb("sphinx lion leg", Lower, 9, 2, true, 1.5, (0.0, 20.0, 1.0));
pub static SPHINX_PAW: PartDef = PartDef {
    name: "sphinx lion paw",
    max_hp: 5,
    size: 2,
    attack: hit("claw", 2, 4, 2, DamageType::Sharp),
    upper_eff: 0.15,
    lower_eff: 0.15,
    ..BLANK
};
/// Torso extra: a leap of up to 4 tiles every 5 turns. Size 2, like
/// other wings (they were size 1 on a size 4 body). GUESS.
pub static SPHINX_WINGS: PartDef =
    PartDef { size: 2, ..extra("sphinx eagle wings", 4, 1, &[ExtraEffect::Leap(4, 5), ExtraEffect::Flies(4)], 0.5) };

/// Sphinx: a lion's body and paws, eagle wings that leap, a head of
/// intelligence 12.
pub fn sphinx(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&SPHINX_HEAD, None, Lower), (&SPHINX_TORSO, Some(0), Lower)];
    spec.extend((0..4).map(|_| (&SPHINX_LEG, Some(1), Lower)));
    spec.extend((2..6).map(|i| (&SPHINX_PAW, Some(i), Lower)));
    spec.push((&SPHINX_WINGS, Some(1), Lower));
    build(ids, &spec)
}

// ---- Rakshasa: tier 4, size 3. A tiger-demon in another's shape. ----

pub static RAKSHASA_HEAD: PartDef =
    smart_head("rakshasa tiger head", ANIMAL_HEAD_SLOTS, 9, 2, 6.0, 10, 12.0, hit("bite", 3, 5, 2, DamageType::Sharp));
pub static RAKSHASA_TORSO: PartDef = torso("rakshasa tiger torso", 20, 3, TAILED_TORSO_SLOTS, 20);
/// Also the giveaway limb a disguised rakshasa shows (src/game/tier3.rs).
pub static RAKSHASA_LEG: PartDef = limb("striped tiger leg", Lower, 6, 2, true, 1.5, (0.0, 20.0, 1.0));
pub static RAKSHASA_PAW: PartDef = PartDef {
    name: "rakshasa tiger paw",
    max_hp: 4,
    size: 2,
    attack: hit("claw", 1, 3, 2, DamageType::Sharp),
    upper_eff: 0.15,
    lower_eff: 0.15,
    ..BLANK
};
/// Torso extra: the disguise (src/game/tier3.rs).
pub static SHAPESHIFTER_SKIN: PartDef = extra("shapeshifter's skin", 3, 1, &[ExtraEffect::Shapeshifter], 1.0);

/// Rakshasa: a tiger's head, body and paws, and a shapeshifter's skin.
pub fn rakshasa(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&RAKSHASA_HEAD, None, Lower), (&RAKSHASA_TORSO, Some(0), Lower)];
    spec.extend((0..4).map(|_| (&RAKSHASA_LEG, Some(1), Lower)));
    spec.extend((2..6).map(|i| (&RAKSHASA_PAW, Some(i), Lower)));
    spec.push((&SHAPESHIFTER_SKIN, Some(1), Lower));
    build(ids, &spec)
}

// ---- Three-headed ogre: tier 4, size 4. Three dim heads make one mind. ----

/// The torso holds the two heads that are not the root, four limbs and
/// its hide.
const OGRE_TORSO_SLOTS: &[Category] = &[H, H, L, L, L, L, X];

pub static OGRE_HEAD: PartDef = smart_head(
    "ogre head",
    ANIMAL_HEAD_SLOTS,
    8,
    2,
    5.0,
    8,
    SMART_INTELLIGENCE,
    hit("bite", 1, 3, 2, DamageType::Sharp),
);
pub static OGRE_TORSO: PartDef = torso("ogre torso", 54, 4, OGRE_TORSO_SLOTS, 25);
pub static OGRE_ARM: PartDef = limb("ogre arm", Upper, 10, 2, true, 1.5, (0.0, 0.0, 0.0));
pub static OGRE_HAND: PartDef = PartDef {
    name: "ogre hand",
    natural: Upper,
    max_hp: 6,
    size: 2,
    attack: hit("pound", 4, 7, 2, DamageType::Blunt),
    upper_eff: 0.10,
    grasping: true,
    grip: 3,
    ..BLANK
};
pub static OGRE_LEG: PartDef = limb("ogre leg", Lower, 11, 2, false, 1.0, (0.0, 18.0, 0.8));
/// Torso extra: every hit on the body deals 1 less. GUESS.
pub static OGRE_HIDE: PartDef = extra("ogre thick hide", 4, 1, &[ExtraEffect::Armour(1)], 1.0);

/// Three-headed ogre: three heads of intelligence 4 (12 together), big
/// arms and hands, a thick hide. It spawns holding a maul
/// (`Game::tier3_on_add`).
pub fn three_headed_ogre(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&OGRE_HEAD, None, Lower),
            (&OGRE_TORSO, Some(0), Lower),
            (&OGRE_HEAD, Some(1), Lower),
            (&OGRE_HEAD, Some(1), Lower),
            (&OGRE_ARM, Some(1), Upper),
            (&OGRE_ARM, Some(1), Upper),
            (&OGRE_LEG, Some(1), Lower),
            (&OGRE_LEG, Some(1), Lower),
            (&OGRE_HAND, Some(4), Upper),
            (&OGRE_HAND, Some(5), Upper),
            (&OGRE_HIDE, Some(1), Lower),
        ],
    )
}
