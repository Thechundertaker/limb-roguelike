//! Creature batch 3, humanoids (handoff/notes/batch3/doc-snapshot.txt,
//! "Fantastic: first 13" and "Humanoids: 56 more"): goblin and jorogumo
//! plus 56 more, barbegazi to yaksha. Bodies are head-rooted (index 0 the
//! head, index 1 the torso hanging from it) like the tier 3 batch.
//!
//! Weapons a creature "holds" in the doc are real gear handed out at
//! spawn (`given_weapons`, src/game/hex_and_swell.rs), like the ogre's maul;
//! tools with no gear item (axe, pick, hammer) are natural extras that
//! strike with every bump. The two new rules, Hex (the witch) and Swell
//! (the spriggan), sit on parts here; their game rules live in
//! src/game/hex_and_swell.rs. Every number is a GUESS, tuned in the bump sim to
//! the power tiers.

use crate::body::*;
use crate::creatures::parts::*;
use crate::element::Element;
use crate::items::{self, GearDef, RangeDef};
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// Intelligence of the doc's intelligent creatures: tier 3 behaviours,
/// loner or guardian only (`mutate::natural_tier3`).
const HU3_SAGE: f32 = 12.0;

/// An arm (upper limb with a hand slot): name, HP, size, accuracy.
const fn humanoid_arm(name: &'static str, max_hp: i32, size: i32, acc: f32) -> PartDef {
    PartDef {
        name,
        category: Category::Limb,
        natural: Upper,
        max_hp,
        size,
        slots: END_SLOT,
        upper_accuracy: acc,
        ..BLANK
    }
}

/// A natural ranged attack.
#[allow(clippy::too_many_arguments)]
const fn humanoid_shot(
    verb: &'static str,
    damage: (i32, i32),
    size: i32,
    kind: DamageType,
    max: i32,
    charges: u32,
    recharge: u32,
    inflict: Option<Inflict>,
) -> Option<NaturalRanged> {
    Some(NaturalRanged {
        verb,
        damage,
        size,
        kind,
        range: RangeDef { min: 1, max, falloff: 4.0 },
        charges,
        recharge,
        inflict,
    })
}

/// A head holding the torso and one extra.
const HU3_HEAD_X: &[Category] = &[S, X];
/// A head holding the torso only.
const HU3_HEAD: &[Category] = &[S];
/// Two arms, two legs, one extra (the torso's head slot is the neck).
const HU3_BODY_X: &[Category] = &[H, L, L, L, L, X];
/// Two arms, two legs, two extras.
const HU3_BODY_XX: &[Category] = &[H, L, L, L, L, X, X];
/// Two arms, two legs, three extras.
const HU3_BODY_XXX: &[Category] = &[H, L, L, L, L, X, X, X];

/// Where an extra grows in `two_arms_two_legs`: the head or the torso.
const HEAD: usize = 0;
const TORSO: usize = 1;

/// The usual two arms with hands and two legs with feet.
#[allow(clippy::too_many_arguments)]
fn two_arms_two_legs(
    ids: &mut IdGen,
    head: &'static PartDef,
    torso: &'static PartDef,
    arm: &'static PartDef,
    hand: &'static PartDef,
    leg: &'static PartDef,
    foot: &'static PartDef,
    extras: &[(&'static PartDef, usize)],
) -> Body {
    assemble(
        ids,
        head,
        torso,
        &[(arm, Some(hand), Upper), (arm, Some(hand), Upper), (leg, Some(foot), Lower), (leg, Some(foot), Lower)],
        extras,
    )
}

// ---- Shared limbs, one set per body size ----

/// Size 1 folk (brownie, gnome, leprechaun): tier 1.
pub static HU3_WEE_ARM: PartDef = humanoid_arm("wee folk arm", 2, 1, 1.0);
pub static HU3_WEE_HAND: PartDef = hand("wee folk hand", 1, 1, blunt("punch", 1, 1, 1), 0.10, 1);
pub static HU3_WEE_LEG: PartDef = leg("wee folk leg", 2, 1, 14.0, 0.6);
pub static HU3_WEE_FOOT: PartDef = foot("wee folk foot", 1, 1, None, 0.05);
/// Size 2 folk (goblin, kobold, dwarf): tier 1 up.
pub static HU3_SMALL_ARM: PartDef = humanoid_arm("small folk arm", 4, 1, 1.0);
pub static HU3_SMALL_HAND: PartDef = hand("small folk hand", 3, 1, blunt("punch", 1, 2, 1), 0.10, 2);
pub static HU3_SMALL_LEG: PartDef = leg("small folk leg", 3, 1, 16.0, 0.8);
pub static HU3_SMALL_FOOT: PartDef = foot("small folk foot", 2, 1, blunt("kick", 1, 1, 1), 0.10);
/// Size 3, man-sized: tier 2 up.
pub static HU3_MAN_ARM: PartDef = humanoid_arm("brawny arm", 5, 2, 1.5);
pub static HU3_MAN_HAND: PartDef = hand("brawny hand", 3, 2, blunt("punch", 1, 3, 2), 0.10, 2);
pub static HU3_MAN_LEG: PartDef = leg("brawny leg", 6, 2, 22.0, 1.0);
pub static HU3_MAN_FOOT: PartDef = foot("brawny foot", 3, 2, blunt("kick", 1, 2, 2), 0.15);
/// Size 4 giants: tier 3 up.
pub static HU3_GIANT_ARM: PartDef = humanoid_arm("giant arm", 8, 2, 1.5);
pub static HU3_GIANT_HAND: PartDef = hand("giant hand", 5, 2, blunt("pound", 1, 3, 2), 0.10, 3);
pub static HU3_GIANT_LEG: PartDef = leg("giant leg", 9, 2, 22.0, 0.6);
pub static HU3_GIANT_FOOT: PartDef = foot("giant foot", 4, 2, blunt("stomp", 1, 2, 2), 0.10);
/// Size 5 titans: tier 5.
pub static HU3_TITAN_ARM: PartDef = humanoid_arm("titan arm", 13, 3, 1.5);
pub static HU3_TITAN_HAND: PartDef = hand("titan hand", 8, 3, blunt("pound", 2, 3, 3), 0.10, 3);
pub static HU3_TITAN_LEG: PartDef = leg("titan leg", 14, 3, 20.0, 0.4);
pub static HU3_TITAN_FOOT: PartDef = foot("titan foot", 6, 3, blunt("stomp", 1, 3, 3), 0.10);

/// Which gear each weapon-holding species is handed at spawn, and how many
/// of its hands get one (src/game/hex_and_swell.rs). Pikes, tridents and bronze
/// spears are spears; maces and iron clubs are clubs. GUESS.
pub fn given_weapons(s: crate::game::Species) -> Option<(&'static GearDef, usize)> {
    use crate::game::Species as Sp;
    Some(match s {
        Sp::Goblin | Sp::Witch => (&items::KNIFE, 1),
        Sp::Kobold
        | Sp::Cynocephalus
        | Sp::Lizardman
        | Sp::Redcap
        | Sp::Valkyrie
        | Sp::Devil
        | Sp::Nephilim
        | Sp::Erlking => (&items::SPEAR, 1),
        Sp::Hobgoblin | Sp::Tengu | Sp::Cambion => (&items::SHORT_SWORD, 1),
        Sp::Asura => (&items::SHORT_SWORD, 1),
        Sp::Blemmyes | Sp::Oni | Sp::Jotun | Sp::Yaksha => (&items::CLUB, 1),
        Sp::Ettin => (&items::CLUB, 2),
        _ => return None,
    })
}

// ======================= Tier 1 =======================

// ---- Goblin: tier 1, size 2, predator. A knife and light fingers. ----

pub static GOBLIN_HEAD: PartDef =
    smart_head("goblin head", HU3_HEAD, 3, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 1, 1));
pub static GOBLIN_TORSO: PartDef = torso("goblin torso", 6, 2, HU3_BODY_X, 20);
/// Torso extra: snatches gear and runs (thieving crop rule), +1 evasion.
/// Priced like the thieving crop plus the evasion. GUESS.
pub static LIGHT_FINGERS: PartDef = extra("light fingers", 2, 1, &[ThievingCrop, Evasion(1.0)], 0.5);

/// Goblin: small folk limbs (it spawns holding a knife), light fingers.
pub fn goblin(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &GOBLIN_HEAD,
        &GOBLIN_TORSO,
        &HU3_SMALL_ARM,
        &HU3_SMALL_HAND,
        &HU3_SMALL_LEG,
        &HU3_SMALL_FOOT,
        &[(&LIGHT_FINGERS, TORSO)],
    )
}

// ---- Barbegazi: tier 1, size 2, prey, water. Huge feet, frosty fists. ----

pub static BARBEGAZI_HEAD: PartDef =
    smart_head("barbegazi bearded head", HU3_HEAD, 3, 1, 5.0, 10, SMART_INTELLIGENCE, None);
pub static BARBEGAZI_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("barbegazi furry torso", 6, 2, HU3_BODY_X, 20) };
/// Its punches may set freezing (Water). GUESS.
pub static BARBEGAZI_HAND: PartDef = PartDef {
    element: Some(Element::Water),
    extra: &[StrikeInflict(Inflict::new(Freezing, 1, 2).with_chance(30))],
    ..hand("barbegazi frosty hand", 2, 1, blunt("punch", 1, 2, 1), 0.10, 2)
};
/// Torso extra: huge snowshoe feet, +20 speed and a 3-tile leap every 5
/// turns. GUESS.
pub static BARBEGAZI_FEET: PartDef = extra("barbegazi snowshoe feet", 2, 1, &[Speed(20.0), Leap(3, 5)], 0.5);

/// Barbegazi: frosty hands, snowshoe feet.
pub fn barbegazi(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &BARBEGAZI_HEAD,
        &BARBEGAZI_TORSO,
        &HU3_SMALL_ARM,
        &BARBEGAZI_HAND,
        &HU3_SMALL_LEG,
        &HU3_SMALL_FOOT,
        &[(&BARBEGAZI_FEET, TORSO)],
    )
}

// ---- Brownie: tier 1, size 1, prey, wood. Quick, fears cold iron. ----

pub static BROWNIE_HEAD: PartDef = smart_head("brownie head", HU3_HEAD, 2, 1, 5.0, 10, SMART_INTELLIGENCE, None);
pub static BROWNIE_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("brownie torso", 5, 1, HU3_BODY_X, 15) };
/// Torso extra: darts aside (+2 evasion, +2 more against size 1); cold
/// iron undoes it (element bane: metal beats its wood). GUESS.
pub static BROWNIE_QUICKNESS: PartDef =
    extra("brownie quickness", 2, 1, &[Evasion(2.0), SmallEvasion(2.0), ElementBane(1)], 0.0);

/// Brownie: wee folk limbs, quickness.
pub fn brownie(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &BROWNIE_HEAD,
        &BROWNIE_TORSO,
        &HU3_WEE_ARM,
        &HU3_WEE_HAND,
        &HU3_WEE_LEG,
        &HU3_WEE_FOOT,
        &[(&BROWNIE_QUICKNESS, TORSO)],
    )
}

// ---- Domovoi: tier 1, size 1, neutral, earth. A house spirit. ----

pub static DOMOVOI_HEAD: PartDef =
    smart_head("domovoi head", HU3_HEAD_X, 3, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 1, 1));
pub static DOMOVOI_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("domovoi torso", 5, 1, HU3_BODY_X, 15) };
/// Head extra: +1 HP regeneration, and +1 protection once it stands
/// guard (still). GUESS.
pub static DOMOVOI_BEARD: PartDef = extra("domovoi beard", 2, 1, &[Regen(1), WhenStill(&Protection(1))], 0.5);

/// Domovoi: wee folk limbs, a guarding beard.
pub fn domovoi(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &DOMOVOI_HEAD,
        &DOMOVOI_TORSO,
        &HU3_WEE_ARM,
        &HU3_WEE_HAND,
        &HU3_WEE_LEG,
        &HU3_WEE_FOOT,
        &[(&DOMOVOI_BEARD, HEAD)],
    )
}

// ---- Gnome: tier 1, size 1, neutral, earth. Digs with its pick. ----

pub static GNOME_HEAD: PartDef = smart_head("gnome head", HU3_HEAD, 3, 1, 5.0, 12, SMART_INTELLIGENCE, None);
pub static GNOME_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("gnome stout torso", 5, 1, HU3_BODY_X, 15) };
/// Torso extra: a pick that strikes with every bump, and it digs in out
/// of sight (burrow). GUESS.
pub static GNOME_PICK: PartDef =
    PartDef { attack: sharp("pick", 1, 2, 1), ..extra("gnome pick", 2, 1, &[Burrow], 0.5) };

/// Gnome: keen-eyed head, wee folk limbs, a pick.
pub fn gnome(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &GNOME_HEAD,
        &GNOME_TORSO,
        &HU3_WEE_ARM,
        &HU3_WEE_HAND,
        &HU3_WEE_LEG,
        &HU3_WEE_FOOT,
        &[(&GNOME_PICK, TORSO)],
    )
}

// ---- Gremlin: tier 1, size 1, neutral, lightning. Wrecks armour. ----

pub static GREMLIN_HEAD: PartDef =
    smart_head("gremlin head", HU3_HEAD_X, 2, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 1, 1));
pub static GREMLIN_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("gremlin spindly torso", 4, 1, HU3_BODY_X, 15) };
/// Head extra: each bite strips 1 armour (corroding bite). GUESS.
pub static GREMLIN_TEETH: PartDef = extra("gremlin gnashing teeth", 1, 1, &[Corrode(1)], 0.5);
/// Torso extra: +2 evasion. GUESS.
pub static GREMLIN_SKITTER: PartDef = extra("gremlin twitchy ears", 1, 1, &[Evasion(2.0)], 0.0);

/// Gremlin: armour-wrecking teeth, a skitter.
pub fn gremlin(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &GREMLIN_HEAD,
        &GREMLIN_TORSO,
        &HU3_WEE_ARM,
        &HU3_WEE_HAND,
        &HU3_WEE_LEG,
        &HU3_WEE_FOOT,
        &[(&GREMLIN_TEETH, HEAD), (&GREMLIN_SKITTER, TORSO)],
    )
}

// ---- Knocker: tier 1, size 1, neutral, metal. A mine spirit's hammer. ----

pub static KNOCKER_HEAD: PartDef = smart_head("knocker head", HU3_HEAD, 3, 1, 5.0, 8, SMART_INTELLIGENCE, None);
pub static KNOCKER_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("knocker torso", 5, 1, HU3_BODY_X, 15) };
/// Torso extra: a hammer that strikes with every bump and knocks the
/// target back a tile; it digs in out of sight. GUESS.
pub static KNOCKER_HAMMER: PartDef =
    PartDef { attack: blunt("hammer", 1, 2, 1), ..extra("knocker hammer", 2, 1, &[Knockback(1), Burrow], 1.0) };

/// Knocker: wee folk limbs, a hammer.
pub fn knocker(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &KNOCKER_HEAD,
        &KNOCKER_TORSO,
        &HU3_WEE_ARM,
        &HU3_WEE_HAND,
        &HU3_WEE_LEG,
        &HU3_WEE_FOOT,
        &[(&KNOCKER_HAMMER, TORSO)],
    )
}

// ---- Kobold: tier 1, size 2, neutral, metal. A yapping spearman. ----

pub static KOBOLD_HEAD: PartDef =
    smart_head("kobold scaly head", HU3_HEAD_X, 3, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 1, 1));
pub static KOBOLD_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("kobold scaly torso", 5, 2, HU3_BODY_X, 20) };
/// Head extra: +2 accuracy, but it yaps when it spots you (seen from 3
/// more tiles). GUESS.
pub static KOBOLD_SNOUT: PartDef = extra("kobold yapping snout", 1, 1, &[Accuracy(2.0), Conspicuous(3)], 0.0);

/// Kobold: small folk limbs (it spawns holding a spear), a yapping snout.
pub fn kobold(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &KOBOLD_HEAD,
        &KOBOLD_TORSO,
        &HU3_SMALL_ARM,
        &HU3_SMALL_HAND,
        &HU3_SMALL_LEG,
        &HU3_SMALL_FOOT,
        &[(&KOBOLD_SNOUT, HEAD)],
    )
}

// ---- Leprechaun: tier 1, size 1, prey, metal. Steals and runs. ----

pub static LEPRECHAUN_HEAD: PartDef = smart_head("leprechaun head", HU3_HEAD, 2, 1, 5.0, 10, SMART_INTELLIGENCE, None);
pub static LEPRECHAUN_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("leprechaun torso", 4, 1, HU3_BODY_XX, 15) };
/// Torso extra: snatches gear and runs (thieving crop rule). GUESS.
pub static LEPRECHAUN_PURSE: PartDef = extra("leprechaun purse", 2, 1, &[ThievingCrop], 0.0);
/// Torso extra: buckled shoes, +20 speed and +2 evasion. GUESS.
pub static LEPRECHAUN_SHOES: PartDef = extra("leprechaun buckled shoes", 1, 1, &[Speed(20.0), Evasion(2.0)], 0.0);

/// Leprechaun: wee folk limbs, a purse, buckled shoes.
pub fn leprechaun(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &LEPRECHAUN_HEAD,
        &LEPRECHAUN_TORSO,
        &HU3_WEE_ARM,
        &HU3_WEE_HAND,
        &HU3_WEE_LEG,
        &HU3_WEE_FOOT,
        &[(&LEPRECHAUN_PURSE, TORSO), (&LEPRECHAUN_SHOES, TORSO)],
    )
}

// ---- Nixie: tier 1, size 1, prey, water. Spits pond water. ----

pub static NIXIE_HEAD: PartDef = smart_head("nixie head", HU3_HEAD_X, 2, 1, 5.0, 10, SMART_INTELLIGENCE, None);
pub static NIXIE_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("nixie torso", 5, 1, HU3_BODY_X, 15) };
/// Head extra: water spit, 3 tiles, 2 charges, may set freezing (the doc
/// says Muddy, which only earth parts give: Water gives Freezing).
/// GUESS.
pub static NIXIE_SPIT: PartDef = PartDef {
    ranged: humanoid_shot(
        "spit",
        (1, 1),
        1,
        DamageType::Elemental,
        3,
        2,
        4,
        Some(Inflict::new(Freezing, 1, 2).with_chance(40)),
    ),
    element: Some(Element::Water),
    ..extra("nixie spout", 1, 1, &[], 0.0)
};
/// Torso extra: water hits heal it (element-fed). GUESS.
pub static NIXIE_HEART: PartDef =
    PartDef { element: Some(Element::Water), ..extra("nixie pond heart", 2, 1, &[ElementFed, Swims], 0.5) };

/// Nixie: water spit, a pond heart.
pub fn nixie(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &NIXIE_HEAD,
        &NIXIE_TORSO,
        &HU3_WEE_ARM,
        &HU3_WEE_HAND,
        &HU3_WEE_LEG,
        &HU3_WEE_FOOT,
        &[(&NIXIE_SPIT, HEAD), (&NIXIE_HEART, TORSO)],
    )
}

// ---- Sciapod: tier 1, size 2, prey. One leg, one giant foot. ----

pub static SCIAPOD_HEAD: PartDef = smart_head("sciapod head", HU3_HEAD, 3, 1, 5.0, 10, SMART_INTELLIGENCE, None);
/// Two arms and its one leg.
pub static SCIAPOD_TORSO: PartDef = torso("sciapod torso", 6, 2, &[H, L, L, L, X], 20);
pub static SCIAPOD_LEG: PartDef = leg("sciapod great leg", 3, 1, 20.0, 0.8);
/// The giant foot kicks the target back a tile. GUESS.
pub static SCIAPOD_FOOT: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..foot("sciapod giant foot", 3, 1, blunt("kick", 1, 2, 1), 0.10)
};
/// Torso extra: hops 3 tiles every 5 turns; +1 protection while it rests
/// in its foot's shade (still). GUESS.
pub static SCIAPOD_HOP: PartDef = extra("sciapod hop", 2, 1, &[Leap(3, 5), WhenStill(&Protection(1))], 1.0);

/// Sciapod: two arms, one great leg with a giant foot.
pub fn sciapod(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SCIAPOD_HEAD,
        &SCIAPOD_TORSO,
        &[
            (&HU3_SMALL_ARM, Some(&HU3_SMALL_HAND), Upper),
            (&HU3_SMALL_ARM, Some(&HU3_SMALL_HAND), Upper),
            (&SCIAPOD_LEG, Some(&SCIAPOD_FOOT), Lower),
        ],
        &[(&SCIAPOD_HOP, TORSO)],
    )
}

// ---- Tokoloshe: tier 1, size 1, predator. Turns unseen, bites. ----

/// Its bite may frighten (30% a turn to step away, 2 turns). GUESS.
pub static TOKOLOSHE_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Frightened, 30, 2).with_chance(40))],
    ..smart_head("tokoloshe head", HU3_HEAD, 3, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 2, 1))
};
pub static TOKOLOSHE_TORSO: PartDef = torso("tokoloshe hairy torso", 4, 1, HU3_BODY_X, 15);
/// Torso extra: turns unseen, +1 evasion and +3 against shots. GUESS.
pub static TOKOLOSHE_PEBBLE: PartDef = extra("tokoloshe pebble", 1, 1, &[Evasion(1.0), RangedEvasion(3.0)], 0.0);

/// Tokoloshe: a frightening bite, vanishing.
pub fn tokoloshe(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &TOKOLOSHE_HEAD,
        &TOKOLOSHE_TORSO,
        &HU3_WEE_ARM,
        &HU3_WEE_HAND,
        &HU3_WEE_LEG,
        &HU3_WEE_FOOT,
        &[(&TOKOLOSHE_PEBBLE, TORSO)],
    )
}

// ======================= Tier 2 =======================

// ---- Blemmyes: tier 2, size 3, predator. Its face is in its chest. ----

/// The face in its chest: the root of the body, but hollow rules keep it
/// from being aimed at (shared rule, src/game/grips_and_rising.rs).
pub static BLEMMYES_FACE: PartDef =
    smart_head("blemmyes chest face", HU3_HEAD, 7, 1, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 1, 2, 1));
pub static BLEMMYES_TORSO: PartDef = torso("blemmyes torso", 24, 3, HU3_BODY_X, 20);
/// Torso extra: no head to strike (hollow); hits on the torso deal 1
/// less. GUESS.
pub static BLEMMYES_CHEST: PartDef = extra("blemmyes headless chest", 4, 1, &[Hollow, TorsoArmour(1)], 1.0);

/// Blemmyes: brawny limbs (it spawns holding a club), a headless chest.
pub fn blemmyes(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &BLEMMYES_FACE,
        &BLEMMYES_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&BLEMMYES_CHEST, TORSO)],
    )
}

// ---- Bugbear: tier 2, size 3, predator. Grabs from ambush. ----

pub static BUGBEAR_HEAD: PartDef =
    smart_head("bugbear head", HU3_HEAD, 6, 2, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 2, 3, 2));
pub static BUGBEAR_TORSO: PartDef = torso("bugbear hairy torso", 28, 3, HU3_BODY_X, 20);
/// Its grip holds you and squeezes 2 a turn. GUESS.
pub static BUGBEAR_HAND: PartDef = PartDef {
    extra: &[Grab { damage: 2 }],
    point_bonus: 1.0,
    ..hand("bugbear hairy hand", 3, 2, blunt("punch", 2, 3, 2), 0.10, 2)
};
/// Torso extra: a charge hits 2 harder. GUESS.
pub static BUGBEAR_LUNGE: PartDef = extra("bugbear ambush lunge", 3, 1, &[Charge(2)], 0.5);

/// Bugbear: grabbing hands, an ambush lunge.
pub fn bugbear(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &BUGBEAR_HEAD,
        &BUGBEAR_TORSO,
        &HU3_MAN_ARM,
        &BUGBEAR_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&BUGBEAR_LUNGE, TORSO)],
    )
}

// ---- Cynocephalus: tier 2, size 3, predator. A dog-headed spearman. ----

/// Its bite may set bleeding (Metal: Bleed is Metal's status). GUESS.
pub static CYNOCEPHALUS_HEAD: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[BiteInflict(Inflict::new(Bleed, 1, 3).with_chance(30))],
    ..smart_head("cynocephalus dog head", HU3_HEAD_X, 6, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2))
};
pub static CYNOCEPHALUS_TORSO: PartDef = torso("cynocephalus torso", 30, 3, HU3_BODY_X, 20);
/// Head extra: a dog's nose, +3 vision. GUESS.
pub static CYNOCEPHALUS_NOSE: PartDef = extra("cynocephalus keen nose", 2, 1, &[Vision(3)], 0.5);

/// Cynocephalus: a bleeding bite, brawny limbs (it spawns holding a spear).
pub fn cynocephalus(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &CYNOCEPHALUS_HEAD,
        &CYNOCEPHALUS_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&CYNOCEPHALUS_NOSE, HEAD)],
    )
}

// ---- Dryad: tier 2, size 3, neutral, wood. A bark-skinned tree maiden. ----

pub static DRYAD_HEAD: PartDef =
    smart_head("dryad head", HU3_HEAD, 6, 2, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 2));
pub static DRYAD_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("dryad torso", 20, 3, HU3_BODY_XX, 20) };
/// Torso extra: bark skin, every hit deals 1 less; cold iron undoes it
/// (element bane). GUESS.
pub static DRYAD_BARK: PartDef = extra("dryad bark skin", 3, 1, &[Armour(1), ElementBane(1)], 0.5);
/// Torso extra: wood hits heal it (element-fed); still, it heals 1 a turn.
/// GUESS.
pub static DRYAD_SAP: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("dryad sap heart", 3, 1, &[WhenStill(&Regen(1)), ElementFed], 0.5)
};

/// Dryad: bark skin and a sap heart.
pub fn dryad(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &DRYAD_HEAD,
        &DRYAD_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&DRYAD_BARK, TORSO), (&DRYAD_SAP, TORSO)],
    )
}

// ---- Dwarf: tier 2, size 2, neutral, metal. A stocky smith with an axe. ----

pub static DWARF_HEAD: PartDef =
    smart_head("dwarf bearded head", HU3_HEAD, 10, 1, 5.0, 8, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 1));
pub static DWARF_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("dwarf stocky torso", 26, 2, HU3_BODY_XX, 20) };
/// Torso extra: an axe that chops with every bump. GUESS.
pub static DWARF_AXE: PartDef = PartDef { attack: sharp("chop", 3, 5, 1), ..extra("dwarf axe", 3, 1, &[], 0.5) };
/// Torso extra: hits on the torso deal 2 less; never poisoned. GUESS.
pub static DWARF_CHEST: PartDef = extra("dwarf barrel chest", 4, 1, &[TorsoArmour(2), PoisonProof], 1.0);

/// Dwarf: small folk limbs, an axe and a barrel chest.
pub fn dwarf(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &DWARF_HEAD,
        &DWARF_TORSO,
        &HU3_SMALL_ARM,
        &HU3_SMALL_HAND,
        &HU3_SMALL_LEG,
        &HU3_SMALL_FOOT,
        &[(&DWARF_AXE, TORSO), (&DWARF_CHEST, TORSO)],
    )
}

// ---- Hobgoblin: tier 2, size 3, predator. A drilled soldier. ----

pub static HOBGOBLIN_HEAD: PartDef =
    smart_head("hobgoblin head", HU3_HEAD, 8, 2, 6.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 4, 2));
pub static HOBGOBLIN_TORSO: PartDef = torso("hobgoblin torso", 22, 3, HU3_BODY_X, 20);
/// Torso extra: a shield on its arm, sharp hits on the torso deal 1 less.
/// GUESS.
pub static HOBGOBLIN_SHIELD: PartDef = extra("hobgoblin shield arm", 4, 1, &[SharpProtection(1)], 0.0);

/// Hobgoblin: brawny limbs (it spawns holding a sword), a shield arm.
pub fn hobgoblin(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &HOBGOBLIN_HEAD,
        &HOBGOBLIN_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&HOBGOBLIN_SHIELD, TORSO)],
    )
}

// ---- Huldra: tier 2, size 3, neutral, wood. Lovely, with a cow's tail. ----

pub static HULDRA_HEAD: PartDef =
    smart_head("huldra head", HU3_HEAD, 6, 2, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 2));
pub static HULDRA_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("huldra hollow-backed torso", 32, 3, HU3_BODY_XX, 20) };
/// Torso extra: her loveliness makes attackers falter (20%). GUESS.
pub static HULDRA_CHARM: PartDef = extra("huldra charm", 2, 1, &[Hesitate(25)], 0.5);
/// Torso extra: a cow's tail that takes a hit meant for the torso once.
/// GUESS.
pub static HULDRA_TAIL: PartDef = extra("huldra cow tail", 3, 1, &[Decoy], 0.5);

/// Huldra: a charm and a cow's tail.
pub fn huldra(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &HULDRA_HEAD,
        &HULDRA_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&HULDRA_CHARM, TORSO), (&HULDRA_TAIL, TORSO)],
    )
}

// ---- Kallikantzaros: tier 2, size 2, predator, fire. A chimney goblin. ----

pub static KALLIKANTZAROS_HEAD: PartDef =
    smart_head("kallikantzaros sooty head", HU3_HEAD, 9, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 3, 1));
pub static KALLIKANTZAROS_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("kallikantzaros sooty torso", 26, 2, HU3_BODY_X, 20) };
/// Iron-hard claws that may set bleeding (Metal: Bleed is Metal's
/// status). GUESS.
pub static KALLIKANTZAROS_CLAW: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(30))],
    ..hand("kallikantzaros clawed hand", 2, 1, sharp("claw", 3, 4, 1), 0.10, 1)
};
/// Torso extra: +10 speed, a 2-tile leap every 4 turns. GUESS.
pub static KALLIKANTZAROS_SPRING: PartDef = extra("kallikantzaros goat shanks", 2, 1, &[Speed(10.0), Leap(2, 4)], 0.5);

/// Kallikantzaros: bleeding claws, springing legs.
pub fn kallikantzaros(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &KALLIKANTZAROS_HEAD,
        &KALLIKANTZAROS_TORSO,
        &HU3_SMALL_ARM,
        &KALLIKANTZAROS_CLAW,
        &HU3_SMALL_LEG,
        &HU3_SMALL_FOOT,
        &[(&KALLIKANTZAROS_SPRING, TORSO)],
    )
}

// ---- Lizardman: tier 2, size 3, predator, water. A scaly spearman. ----

pub static LIZARDMAN_HEAD: PartDef =
    smart_head("lizardman head", HU3_HEAD, 6, 2, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static LIZARDMAN_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("lizardman scaly torso", 13, 3, HU3_BODY_XX, 20) };
/// Torso extra: a tail that lashes with every bump and knocks the target
/// back a tile. GUESS.
pub static LIZARDMAN_TAIL: PartDef =
    PartDef { attack: blunt("lash", 1, 2, 2), ..extra("lizardman tail", 3, 1, &[Knockback(1)], 0.5) };
/// Torso extra: regrows a lost limb every 20 turns. GUESS.
pub static LIZARDMAN_SKIN: PartDef = extra("lizardman moulting skin", 2, 1, &[Moult(20)], 0.5);

/// Lizardman: brawny limbs (it spawns holding a spear), a tail, moulting
/// skin.
pub fn lizardman(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &LIZARDMAN_HEAD,
        &LIZARDMAN_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&LIZARDMAN_TAIL, TORSO), (&LIZARDMAN_SKIN, TORSO)],
    )
}

// ---- Orc: tier 2, size 3, predator. A tusked brute with an axe. ----

pub static ORC_HEAD: PartDef =
    smart_head("orc tusked head", HU3_HEAD, 7, 2, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static ORC_TORSO: PartDef = torso("orc torso", 24, 3, HU3_BODY_XX, 20);
/// Torso extra: an axe that chops with every bump. GUESS.
pub static ORC_AXE: PartDef = PartDef { attack: sharp("chop", 2, 3, 2), ..extra("orc axe", 3, 1, &[], 0.5) };
/// Torso extra: below half HP, +30% damage (berserk). GUESS.
pub static ORC_RAGE: PartDef = extra("orc berserk rage", 2, 1, &[WhenHurt(50, &Damage(0.3))], 0.5);

/// Orc: brawny limbs, an axe, berserk rage.
pub fn orc(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &ORC_HEAD,
        &ORC_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&ORC_AXE, TORSO), (&ORC_RAGE, TORSO)],
    )
}

// ---- Pukwudgie: tier 2, size 2, predator, wood. Poison arrows. ----

pub static PUKWUDGIE_HEAD: PartDef =
    smart_head("pukwudgie head", HU3_HEAD, 12, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 4, 1));
pub static PUKWUDGIE_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("pukwudgie grey torso", 32, 2, HU3_BODY_XX, 20) };
/// Grey clawed hands. GUESS.
pub static PUKWUDGIE_HAND: PartDef = hand("pukwudgie clawed hand", 2, 1, sharp("claw", 2, 4, 1), 0.10, 2);
/// Torso extra: poison arrows, 5 tiles, 3 charges. GUESS.
pub static PUKWUDGIE_QUIVER: PartDef = PartDef {
    ranged: humanoid_shot(
        "shoot",
        (1, 2),
        1,
        DamageType::Sharp,
        5,
        3,
        5,
        Some(Inflict::new(Poison, 1, 3).with_chance(50)),
    ),
    ..extra("pukwudgie arrows", 2, 1, &[], 0.0)
};
/// Torso extra: +2 evasion. GUESS.
pub static PUKWUDGIE_DODGE: PartDef = extra("pukwudgie grey cloak", 2, 1, &[Evasion(2.0)], 0.0);

/// Pukwudgie: a quiver of poison arrows, dodging.
pub fn pukwudgie(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &PUKWUDGIE_HEAD,
        &PUKWUDGIE_TORSO,
        &HU3_SMALL_ARM,
        &PUKWUDGIE_HAND,
        &HU3_SMALL_LEG,
        &HU3_SMALL_FOOT,
        &[(&PUKWUDGIE_QUIVER, TORSO), (&PUKWUDGIE_DODGE, TORSO)],
    )
}

// ---- Redcap: tier 2, size 2, predator, metal. Iron-shod killer. ----

pub static REDCAP_HEAD: PartDef =
    smart_head("redcap head", HU3_HEAD_X, 9, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 3, 4, 1));
pub static REDCAP_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("redcap torso", 24, 2, HU3_BODY_X, 20) };
/// Head extra: the blood-soaked cap, each hit heals it 1; +10 speed
/// (iron-shod boots). GUESS.
pub static REDCAP_CAP: PartDef = extra("redcap bloody cap", 2, 1, &[HealOnHit(1), Speed(10.0)], 0.5);

/// Redcap: small folk limbs (it spawns holding a pike), a bloody cap.
pub fn redcap(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &REDCAP_HEAD,
        &REDCAP_TORSO,
        &HU3_SMALL_ARM,
        &HU3_SMALL_HAND,
        &HU3_SMALL_LEG,
        &HU3_SMALL_FOOT,
        &[(&REDCAP_CAP, HEAD)],
    )
}

// ---- Satyr: tier 2, size 3, neutral, wood. Horns and pipes. ----

pub static SATYR_HEAD: PartDef =
    smart_head("satyr head", HU3_HEAD_X, 6, 2, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 2));
pub static SATYR_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("satyr torso", 28, 3, HU3_BODY_X, 20) };
pub static SATYR_LEG: PartDef = leg("satyr goat leg", 5, 2, 24.0, 1.0);
pub static SATYR_HOOF: PartDef = foot("satyr hoof", 3, 2, blunt("kick", 1, 2, 2), 0.15);
/// Head extra: horns that butt with every bump; a charge hits 2 harder
/// and knocks the target back. GUESS.
pub static SATYR_HORNS: PartDef =
    PartDef { attack: blunt("butt", 2, 3, 2), ..extra("satyr horns", 3, 1, &[Charge(2), ChargeKnockback], 1.0) };
/// Torso extra: pan pipes, 4 tiles, once every 8 turns, may lull to
/// sleep. GUESS.
pub static SATYR_PIPES: PartDef = PartDef {
    ranged: humanoid_shot(
        "pipe",
        (0, 0),
        1,
        DamageType::Blunt,
        4,
        1,
        8,
        Some(Inflict::new(Sleep, 1, 2).with_chance(50)),
    ),
    ..extra("satyr pan pipes", 1, 1, &[], 0.0)
};

/// Satyr: horns, pan pipes, goat legs.
pub fn satyr(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &SATYR_HEAD,
        &SATYR_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &SATYR_LEG,
        &SATYR_HOOF,
        &[(&SATYR_HORNS, HEAD), (&SATYR_PIPES, TORSO)],
    )
}

// ---- Spriggan: tier 2, size 2, neutral, earth. Swells when hurt. ----

pub static SPRIGGAN_HEAD: PartDef =
    smart_head("spriggan ugly head", HU3_HEAD, 5, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 3, 1));
pub static SPRIGGAN_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("spriggan torso", 26, 2, HU3_BODY_XX, 20) };
/// Torso extra (new rule): the first time it drops below half health it
/// grows a size, heals 2 and hits harder. GUESS.
pub static SPRIGGAN_SWELL: PartDef = extra("spriggan giant blood", 3, 1, &[Swell], 1.0);
/// Torso extra: every hit deals 1 less. GUESS.
pub static SPRIGGAN_HIDE: PartDef = extra("spriggan stony hide", 3, 1, &[Armour(1)], 1.0);

/// Spriggan: small folk limbs, swelling and a stony hide.
pub fn spriggan(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &SPRIGGAN_HEAD,
        &SPRIGGAN_TORSO,
        &HU3_SMALL_ARM,
        &HU3_SMALL_HAND,
        &HU3_SMALL_LEG,
        &HU3_SMALL_FOOT,
        &[(&SPRIGGAN_SWELL, TORSO), (&SPRIGGAN_HIDE, TORSO)],
    )
}

// ---- Tengu: tier 2, size 3, neutral, metal. A crow-headed swordsman. ----

pub static TENGU_HEAD: PartDef =
    smart_head("tengu crow head", HU3_HEAD, 6, 2, 6.0, 12, SMART_INTELLIGENCE, sharp("peck", 1, 2, 2));
pub static TENGU_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("tengu torso", 16, 3, HU3_BODY_X, 20) };
/// Torso extra: +10 speed, a 3-tile leap every 5 turns, +1 accuracy.
/// GUESS.
pub static TENGU_WINGS: PartDef =
    PartDef { size: 2, ..extra("tengu crow wings", 3, 2, &[Speed(10.0), Leap(3, 5), Accuracy(1.0), Flies(3)], 0.5) };

/// Tengu: a crow's head and wings (it spawns holding a sword).
pub fn tengu(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &TENGU_HEAD,
        &TENGU_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&TENGU_WINGS, TORSO)],
    )
}

// ======================= Tier 3 =======================

// ---- Aswang: tier 3, size 3, predator. A village shapeshifter. ----

/// Its bite heals it 1 per sharp hit. GUESS.
pub static ASWANG_HEAD: PartDef = PartDef {
    extra: &[Lifesteal(1)],
    point_bonus: 0.5,
    ..smart_head("aswang head", HU3_HEAD_X, 8, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 4, 2))
};
pub static ASWANG_TORSO: PartDef = torso("aswang torso", 22, 3, HU3_BODY_X, 20);
/// Tongue reach in tiles (tongue pull). GUESS.
pub const ASWANG_TONGUE_SHOT: i32 = 3;
/// Head extra: a long tongue, 3 tiles every 4 turns, drags you in. GUESS.
pub static ASWANG_TONGUE: PartDef = PartDef {
    ranged: humanoid_shot("lash", (1, 2), 1, DamageType::Blunt, ASWANG_TONGUE_SHOT, 1, 4, None),
    ..extra("aswang long tongue", 2, 1, &[TonguePull(ASWANG_TONGUE_SHOT)], 0.5)
};
/// Torso extra: it passes for a villager, so attackers sometimes falter
/// (20%). The tier 3 shapeshifter rule is for loners only and the aswang
/// is no intelligent creature, so its human guise is this. GUESS.
pub static ASWANG_SKIN: PartDef = extra("aswang villager guise", 3, 1, &[Hesitate(20)], 0.5);

/// Aswang: a lifestealing bite, a long tongue, a villager's guise.
pub fn aswang(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &ASWANG_HEAD,
        &ASWANG_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&ASWANG_TONGUE, HEAD), (&ASWANG_SKIN, TORSO)],
    )
}

// ---- Cambion: tier 3, size 3, predator, fire. A horned half-demon. ----

pub static CAMBION_HEAD: PartDef =
    smart_head("cambion horned head", HU3_HEAD, 8, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static CAMBION_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("cambion torso", 28, 3, HU3_BODY_X, 20) };
/// Its strikes may set burning (Fire). GUESS.
pub static CAMBION_HAND: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(30))],
    ..hand("cambion smouldering hand", 3, 2, blunt("punch", 1, 3, 2), 0.10, 2)
};
/// Torso extra: fire hits heal it (element-fed). GUESS.
pub static CAMBION_BLOOD: PartDef =
    PartDef { element: Some(Element::Fire), ..extra("cambion fiery blood", 3, 1, &[ElementFed], 0.5) };

/// Cambion: smouldering hands (it spawns holding a sword), fiery blood.
pub fn cambion(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &CAMBION_HEAD,
        &CAMBION_TORSO,
        &HU3_MAN_ARM,
        &CAMBION_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&CAMBION_BLOOD, TORSO)],
    )
}

// ---- Dokkaebi: tier 3, size 3, neutral, wood. A horned goblin's club. ----

pub static DOKKAEBI_HEAD: PartDef =
    smart_head("dokkaebi head", HU3_HEAD_X, 8, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 2, 2));
pub static DOKKAEBI_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("dokkaebi torso", 26, 3, HU3_BODY_X, 20) };
/// Torso extra: its magic club (a natural part) strikes with every bump
/// and may stun for a turn (Stun is Lightning's: the club is). GUESS.
pub static DOKKAEBI_CLUB: PartDef = PartDef {
    attack: blunt("club", 2, 3, 2),
    element: Some(Element::Lightning),
    ..extra("dokkaebi magic club", 3, 1, &[StrikeInflict(Inflict::new(Stun, 1, 1).with_chance(20))], 0.0)
};
/// Head extra: a horn, heals 1 HP every 5 turns. GUESS.
pub static DOKKAEBI_HORN: PartDef = extra("dokkaebi horn", 2, 1, &[RegenEvery(1, 5)], 0.5);

/// Dokkaebi: a magic club and a horn.
pub fn dokkaebi(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &DOKKAEBI_HEAD,
        &DOKKAEBI_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&DOKKAEBI_HORN, HEAD), (&DOKKAEBI_CLUB, TORSO)],
    )
}

// ---- Kishi: tier 3, size 3, predator. A handsome face and a hyena's. ----

pub static KISHI_HEAD: PartDef = smart_head("kishi handsome head", HU3_HEAD, 8, 2, 5.0, 10, SMART_INTELLIGENCE, None);
/// The rear hyena head on its neck: a bone-crushing bite (ignores 1
/// armour). GUESS.
pub static KISHI_HYENA_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..smart_head("kishi hyena head", HU3_HEAD_X, 8, 2, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 2, 4, 2))
};
pub static KISHI_TORSO: PartDef = torso("kishi torso", 26, 3, HU3_BODY_X, 20);
/// Rear head extra: fangs whose bites may set bleeding (Metal: Bleed is
/// Metal's status). GUESS.
pub static KISHI_FANGS: PartDef = PartDef {
    element: Some(Element::Metal),
    ..extra("kishi hyena fangs", 2, 1, &[BiteInflict(Inflict::new(Bleed, 1, 3).with_chance(30))], 0.0)
};

/// Kishi: a handsome root head, a hyena head on its neck with fangs.
pub fn kishi(ids: &mut IdGen) -> Body {
    let mut b = two_arms_two_legs(
        ids,
        &KISHI_HEAD,
        &KISHI_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[],
    );
    let torso = b.parts[1].id;
    let rear = b.add(Part::new(ids.next(), &KISHI_HYENA_HEAD, Lower), Some(torso));
    b.add(Part::new(ids.next(), &KISHI_FANGS, Lower), Some(rear));
    b
}

// ---- Leshy: tier 3, size 3, neutral, wood. A mossy forest lord. ----

pub static LESHY_HEAD: PartDef =
    smart_head("leshy mossy head", HU3_HEAD_X, 8, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static LESHY_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("leshy mossy torso", 34, 3, HU3_BODY_X, 20) };
/// Head extra: leads you astray, -2 accuracy to enemies within 2 tiles.
/// GUESS.
pub static LESHY_WHISPERS: PartDef =
    extra("leshy wandering voice", 2, 1, &[Aura(2, Inflict::new(AccuracyDown, 2, 1))], 0.0);
/// Torso extra: still, it heals 2 a turn. GUESS.
pub static LESHY_MOSS: PartDef = extra("leshy moss", 3, 1, &[WhenStill(&Regen(2))], 0.0);

/// Leshy: whispers that lead astray, healing moss.
pub fn leshy(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &LESHY_HEAD,
        &LESHY_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&LESHY_WHISPERS, HEAD), (&LESHY_MOSS, TORSO)],
    )
}

// ---- Night hag: tier 3, size 3, predator. Intelligent. Rides sleepers. ----

/// Its bite heals it 1 per sharp hit. GUESS.
pub static NIGHT_HAG_HEAD: PartDef = PartDef {
    intelligence: HU3_SAGE,
    extra: &[Lifesteal(1)],
    point_bonus: 0.5,
    ..smart_head("night hag head", HU3_HEAD, 11, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 3, 2))
};
pub static NIGHT_HAG_TORSO: PartDef = torso("night hag torso", 34, 3, HU3_BODY_X, 20);
/// Its clawing touch may put the target to sleep. GUESS.
pub static NIGHT_HAG_HAND: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Sleep, 1, 2).with_chance(20))],
    ..hand("night hag clawed hand", 3, 2, sharp("claw", 2, 4, 2), 0.10, 2)
};
/// Torso extra: a shroud of night, +3 evasion against shots. GUESS.
pub static NIGHT_HAG_SHROUD: PartDef = extra("night hag shroud", 2, 1, &[RangedEvasion(3.0)], 0.0);

/// Night hag: a lifestealing bite, sleep-bringing claws, a shroud.
pub fn night_hag(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &NIGHT_HAG_HEAD,
        &NIGHT_HAG_TORSO,
        &HU3_MAN_ARM,
        &NIGHT_HAG_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&NIGHT_HAG_SHROUD, TORSO)],
    )
}

// ---- Oni: tier 3, size 4, predator, lightning. An ogre-demon's club. ----

pub static ONI_HEAD: PartDef =
    smart_head("oni horned head", HU3_HEAD, 10, 2, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static ONI_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("oni torso", 24, 4, HU3_BODY_X, 25) };
/// Whatever it swings knocks the target back a tile. GUESS.
pub static ONI_HAND: PartDef =
    PartDef { extra: &[Knockback(1)], point_bonus: 0.5, ..hand("oni hand", 5, 2, blunt("pound", 1, 2, 2), 0.10, 3) };
/// Torso extra: a tiger-skin loincloth over a hard belly: hits on the
/// torso deal 1 less. GUESS.
pub static ONI_HIDE: PartDef = extra("oni tiger-skin hide", 4, 1, &[TorsoArmour(1)], 0.5);

/// Oni: giant limbs (it spawns holding a club), knocking hands, a hide.
pub fn oni(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &ONI_HEAD,
        &ONI_TORSO,
        &HU3_GIANT_ARM,
        &ONI_HAND,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&ONI_HIDE, TORSO)],
    )
}

// ---- Siren: tier 3, size 3, predator, water. A bird-winged singer. ----

pub static SIREN_HEAD: PartDef =
    smart_head("siren head", HU3_HEAD_X, 11, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 3, 2));
pub static SIREN_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("siren torso", 34, 3, HU3_BODY_X, 20) };
pub static SIREN_LEG: PartDef = leg("siren bird leg", 5, 2, 20.0, 1.0);
/// Taloned feet that hold what they rake. GUESS.
pub static SIREN_TALON: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..foot("siren talon", 3, 1, sharp("rake", 2, 4, 1), 0.15)
};
/// Head extra: a song, 5 tiles, 2 charges, may lull to sleep. GUESS.
pub static SIREN_SONG: PartDef = PartDef {
    ranged: humanoid_shot(
        "sing",
        (0, 0),
        1,
        DamageType::Blunt,
        5,
        2,
        6,
        Some(Inflict::new(Sleep, 1, 2).with_chance(50)),
    ),
    ..extra("siren song", 2, 1, &[], 0.0)
};
/// Torso extra: wings, a 3-tile leap every 5 turns, +1 evasion. GUESS.
pub static SIREN_WINGS: PartDef =
    PartDef { size: 2, ..extra("siren bird wings", 3, 2, &[Leap(3, 5), Evasion(1.0), Flies(3)], 0.5) };

/// Siren: a song, wings, gripping talons.
pub fn siren(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &SIREN_HEAD,
        &SIREN_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &SIREN_LEG,
        &SIREN_TALON,
        &[(&SIREN_SONG, HEAD), (&SIREN_WINGS, TORSO)],
    )
}

// ---- Succubus: tier 3, size 3, predator, fire. Intelligent. ----

pub static SUCCUBUS_HEAD: PartDef = PartDef {
    intelligence: HU3_SAGE,
    ..smart_head("succubus head", HU3_HEAD, 8, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2))
};
pub static SUCCUBUS_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("succubus torso", 22, 3, HU3_BODY_XX, 20) };
/// Its touch may weaken (-1 damage a hit, 3 turns) and heals it 1 per
/// sharp hit. GUESS.
pub static SUCCUBUS_HAND: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Weakened, 1, 3).with_chance(40)), Lifesteal(1)],
    point_bonus: 0.5,
    ..hand("succubus clawed hand", 3, 2, sharp("claw", 1, 3, 2), 0.10, 2)
};
/// Torso extra: bat wings, a 3-tile leap every 5 turns, +1 evasion.
/// GUESS.
pub static SUCCUBUS_WINGS: PartDef =
    PartDef { size: 2, ..extra("succubus bat wings", 3, 2, &[Leap(3, 5), Evasion(1.0), Flies(3)], 0.5) };

/// Succubus: weakening claws that drink, bat wings.
pub fn succubus(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &SUCCUBUS_HEAD,
        &SUCCUBUS_TORSO,
        &HU3_MAN_ARM,
        &SUCCUBUS_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&SUCCUBUS_WINGS, TORSO)],
    )
}

// ---- Tikbalang: tier 3, size 3, neutral, earth. A long-limbed horse-man. ----

pub static TIKBALANG_HEAD: PartDef =
    smart_head("tikbalang horse head", HU3_HEAD, 8, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static TIKBALANG_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("tikbalang lanky torso", 22, 3, HU3_BODY_X, 20) };
pub static TIKBALANG_LEG: PartDef = leg("tikbalang long leg", 6, 2, 24.0, 1.0);
/// A hoof whose charging kick knocks the target back. GUESS.
pub static TIKBALANG_HOOF: PartDef = PartDef {
    extra: &[ChargeKnockback],
    point_bonus: 0.5,
    ..foot("tikbalang hoof", 4, 2, blunt("kick", 1, 3, 2), 0.15)
};
/// Torso extra: +20 speed, a 3-tile leap every 5 turns. GUESS.
pub static TIKBALANG_STRIDE: PartDef = extra("tikbalang stride", 3, 1, &[Speed(20.0), Leap(3, 5)], 0.5);

/// Tikbalang: long legs, knocking hooves, a long stride.
pub fn tikbalang(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &TIKBALANG_HEAD,
        &TIKBALANG_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &TIKBALANG_LEG,
        &TIKBALANG_HOOF,
        &[(&TIKBALANG_STRIDE, TORSO)],
    )
}

// ---- Valkyrie: tier 3, size 3, neutral, metal. Intelligent. ----

pub static VALKYRIE_HEAD: PartDef = PartDef {
    intelligence: HU3_SAGE,
    ..smart_head("valkyrie head", HU3_HEAD, 8, 2, 6.0, 12, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 2))
};
pub static VALKYRIE_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("valkyrie torso", 22, 3, HU3_BODY_XX, 20) };
/// Torso extra: a round shield on its arm, +2 protection on the torso and
/// +15% redirect onto it. GUESS.
pub static VALKYRIE_SHIELD: PartDef = extra("valkyrie shield arm", 6, 1, &[Protection(2), Redirect(15)], 0.0);
/// Torso extra: swan wings, a 4-tile leap every 5 turns, +1 evasion.
/// GUESS.
pub static VALKYRIE_WINGS: PartDef =
    PartDef { size: 2, ..extra("valkyrie swan wings", 3, 2, &[Leap(4, 5), Evasion(1.0), Flies(3)], 0.5) };

/// Valkyrie: brawny limbs (it spawns holding a spear), a shield, wings.
pub fn valkyrie(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &VALKYRIE_HEAD,
        &VALKYRIE_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&VALKYRIE_SHIELD, TORSO), (&VALKYRIE_WINGS, TORSO)],
    )
}

// ---- Vodyanoy: tier 3, size 3, predator, water. The bog's old man. ----

pub static VODYANOY_HEAD: PartDef =
    smart_head("vodyanoy frog head", HU3_HEAD, 8, 2, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static VODYANOY_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("vodyanoy bloated torso", 24, 3, HU3_BODY_XX, 20) };
/// Webbed hands that hold you and squeeze 2 a turn. GUESS.
pub static VODYANOY_HAND: PartDef = PartDef {
    extra: &[Grab { damage: 2 }, Swims],
    point_bonus: 1.0,
    ..hand("vodyanoy webbed hand", 3, 2, blunt("slap", 1, 3, 2), 0.10, 2)
};
/// Torso extra: bog mud, melee attackers get muddy (Earth). GUESS.
pub static VODYANOY_MUD: PartDef = PartDef {
    element: Some(Element::Earth),
    ..extra("vodyanoy bog mud", 3, 1, &[OnStruck(Inflict::new(Muddy, 1, 2).with_chance(50))], 0.0)
};
/// Torso extra: water hits heal it (element-fed). GUESS.
pub static VODYANOY_GILLS: PartDef =
    PartDef { element: Some(Element::Water), ..extra("vodyanoy gills", 2, 1, &[ElementFed, Swims], 0.5) };

/// Vodyanoy: grabbing webbed hands, bog mud, gills.
pub fn vodyanoy(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &VODYANOY_HEAD,
        &VODYANOY_TORSO,
        &HU3_MAN_ARM,
        &VODYANOY_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&VODYANOY_MUD, TORSO), (&VODYANOY_GILLS, TORSO)],
    )
}

// ---- Werebear: tier 3, size 4, predator. Silver hurts it. ----

pub static WEREBEAR_HEAD: PartDef =
    smart_head("werebear head", HU3_HEAD, 10, 2, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static WEREBEAR_TORSO: PartDef = torso("werebear torso", 30, 4, HU3_BODY_XX, 25);
/// Claws that may set bleeding (Metal: Bleed is Metal's status). GUESS.
pub static WEREBEAR_CLAW: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(30))],
    ..hand("werebear clawed hand", 5, 2, sharp("claw", 1, 3, 2), 0.10, 2)
};
/// Torso extra: below half HP every hit deals 1 less; silver (metal)
/// undoes it (element bane). GUESS.
pub static WEREBEAR_HIDE: PartDef =
    extra("werebear thick hide", 4, 1, &[WhenHurt(50, &Armour(1)), ElementBane(1)], 0.5);
/// Torso extra: +1 HP regeneration. GUESS.
pub static WEREBEAR_BLOOD: PartDef = extra("werebear blood", 3, 1, &[Regen(1)], 0.0);

/// Werebear: giant limbs with bleeding claws, a thick hide, healing
/// blood.
pub fn werebear(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &WEREBEAR_HEAD,
        &WEREBEAR_TORSO,
        &HU3_GIANT_ARM,
        &WEREBEAR_CLAW,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&WEREBEAR_HIDE, TORSO), (&WEREBEAR_BLOOD, TORSO)],
    )
}

// ---- Witch: tier 3, size 3, neutral, wood. Intelligent. Hexes. ----

pub static WITCH_HEAD: PartDef = PartDef {
    intelligence: HU3_SAGE,
    ..smart_head("witch head", HU3_HEAD_X, 13, 2, 5.0, 12, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2))
};
pub static WITCH_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("witch torso", 35, 3, HU3_BODY_X, 20) };
/// Long-nailed hands. GUESS.
pub static WITCH_HAND: PartDef = hand("witch long-nailed hand", 3, 2, sharp("claw", 3, 4, 2), 0.10, 2);
/// Hex range in tiles (new rule). GUESS.
pub const HEX_RANGE: i32 = 5;
/// Head extra (new rule): a hex, 5 tiles, 3 charges: a hit puts one
/// random status on the target (Slow, Weakened, AccuracyDown, Frightened
/// or Rotting) and the log names it. Wood (Rotting is Wood's). GUESS.
pub static WITCH_HEX: PartDef = PartDef {
    ranged: humanoid_shot("hex", (1, 2), 1, DamageType::Elemental, HEX_RANGE, 3, 6, None),
    element: Some(Element::Wood),
    ..extra("witch hex", 2, 1, &[Hex(HEX_RANGE)], 0.5)
};
/// Torso extra: a cauldron-reek shawl, +1 HP every 4 turns. GUESS.
pub static WITCH_SHAWL: PartDef = extra("witch shawl", 2, 1, &[RegenEvery(1, 4)], 0.5);

/// Witch: a keen-eyed head with a hex (it spawns holding a knife).
pub fn witch(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &WITCH_HEAD,
        &WITCH_TORSO,
        &HU3_MAN_ARM,
        &WITCH_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&WITCH_HEX, HEAD), (&WITCH_SHAWL, TORSO)],
    )
}

// ---- Yuki-onna: tier 3, size 3, predator, water. The snow woman. ----

pub static YUKI_ONNA_HEAD: PartDef =
    smart_head("yuki-onna pale head", HU3_HEAD_X, 8, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 3, 2));
pub static YUKI_ONNA_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("yuki-onna torso", 34, 3, HU3_BODY_X, 20) };
/// Head extra: frost breath, 3 tiles, 2 charges, may set freezing. GUESS.
pub static YUKI_ONNA_BREATH: PartDef = PartDef {
    ranged: humanoid_shot(
        "breathe",
        (2, 4),
        2,
        DamageType::Elemental,
        3,
        2,
        5,
        Some(Inflict::new(Freezing, 1, 2).with_chance(50)),
    ),
    element: Some(Element::Water),
    ..extra("yuki-onna frost breath", 2, 1, &[], 0.0)
};
/// Torso extra: a cold that reaches the tile around her (freezing), and
/// earth undoes it (element bane). GUESS.
pub static YUKI_ONNA_CHILL: PartDef = PartDef {
    element: Some(Element::Water),
    ..extra("yuki-onna chill", 3, 1, &[Aura(1, Inflict::new(Freezing, 1, 1).with_chance(50)), ElementBane(1)], 0.0)
};

/// Yuki-onna: frost breath and a chill about her.
pub fn yuki_onna(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &YUKI_ONNA_HEAD,
        &YUKI_ONNA_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&YUKI_ONNA_BREATH, HEAD), (&YUKI_ONNA_CHILL, TORSO)],
    )
}

// ======================= Tier 4 =======================

// ---- Jorogumo: tier 4, size 3, predator. A spider woman. ----

/// A venomous bite: poison 1 a turn for 4 turns. GUESS.
pub static JOROGUMO_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 4).with_chance(60))],
    ..smart_head("jorogumo head", HU3_HEAD_X, 9, 2, 6.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 4, 2))
};
/// Two arms, four spider legs, a spinneret.
pub static JOROGUMO_TORSO: PartDef = torso("jorogumo spider torso", 30, 3, &[H, L, L, L, L, L, L, X], 25);
pub static JOROGUMO_LEG: PartDef = leg("jorogumo spider leg", 5, 2, 18.0, 0.8);
/// The spider legs end in grasping hooks that hold their prey. GUESS.
pub static JOROGUMO_HOOK: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..foot("jorogumo leg hook", 3, 1, sharp("hook", 1, 2, 1), 0.10)
};
/// Head extra: a web, 4 tiles, every 5 turns: -40 speed for 3 turns.
/// GUESS.
pub static JOROGUMO_WEB: PartDef = PartDef {
    ranged: humanoid_shot("web", (0, 0), 1, DamageType::Blunt, 4, 1, 5, Some(Inflict::new(Slow, 40, 3))),
    ..extra("jorogumo web shot", 3, 1, &[], 0.0)
};

/// Jorogumo: a woman's head and arms on a spider's body.
pub fn jorogumo(ids: &mut IdGen) -> Body {
    let leg = (&JOROGUMO_LEG, Some(&JOROGUMO_HOOK), Lower);
    assemble(
        ids,
        &JOROGUMO_HEAD,
        &JOROGUMO_TORSO,
        &[(&HU3_MAN_ARM, Some(&HU3_MAN_HAND), Upper), (&HU3_MAN_ARM, Some(&HU3_MAN_HAND), Upper), leg, leg, leg, leg],
        &[(&JOROGUMO_WEB, HEAD)],
    )
}

// ---- Devil: tier 4, size 3, predator, fire. A trident and a tail. ----

pub static DEVIL_HEAD: PartDef =
    smart_head("devil horned head", HU3_HEAD, 9, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 3, 2));
pub static DEVIL_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("devil torso", 26, 3, HU3_BODY_XXX, 20) };
/// Iron-clawed: whatever it strikes with may set bleeding (the trident's
/// barbs; Metal: Bleed is Metal's status). GUESS.
pub static DEVIL_HAND: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(30))],
    ..hand("devil iron-clawed hand", 4, 2, sharp("claw", 1, 3, 2), 0.10, 2)
};
/// Torso extra: a tail that stabs with every bump and may set burning.
/// GUESS.
pub static DEVIL_TAIL: PartDef = PartDef {
    attack: sharp("stab", 1, 3, 1),
    element: Some(Element::Fire),
    ..extra("devil barbed tail", 3, 1, &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(30))], 0.0)
};
/// Torso extra: fire hits heal it (element-fed). GUESS.
pub static DEVIL_BLOOD: PartDef =
    PartDef { element: Some(Element::Fire), ..extra("devil brimstone blood", 3, 1, &[ElementFed], 0.5) };
/// Torso extra: bat wings, a 3-tile leap every 5 turns, +1 evasion.
/// GUESS.
pub static DEVIL_WINGS: PartDef =
    PartDef { size: 2, ..extra("devil bat wings", 4, 2, &[Leap(3, 5), Evasion(1.0), Flies(3)], 0.5) };

/// Devil: iron claws (it spawns holding a trident), a burning tail,
/// brimstone blood, wings.
pub fn devil(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &DEVIL_HEAD,
        &DEVIL_TORSO,
        &HU3_MAN_ARM,
        &DEVIL_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&DEVIL_TAIL, TORSO), (&DEVIL_BLOOD, TORSO), (&DEVIL_WINGS, TORSO)],
    )
}

// ---- Djinn: tier 4, size 3, neutral, lightning. Intelligent. ----

pub static DJINN_HEAD: PartDef = PartDef {
    intelligence: HU3_SAGE,
    ..smart_head("djinn head", HU3_HEAD_X, 16, 2, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 2))
};
/// Smoke from the waist down: a torso with arms and no legs that drifts
/// on its smoke (the smoke tail extra gives its speed).
pub static DJINN_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("djinn smoky torso", 44, 3, &[H, L, L, X], 20) };
/// Torso extra: the smoke it drifts on, +40 speed, +2 evasion and +3
/// against shots. GUESS.
pub static DJINN_SMOKE: PartDef =
    extra("djinn smoke tail", 3, 1, &[Speed(40.0), Evasion(2.0), RangedEvasion(3.0)], 0.0);
/// Fists of whirling smoke. GUESS.
pub static DJINN_ARM: PartDef = humanoid_arm("djinn smoke arm", 12, 2, 1.5);
pub static DJINN_FIST: PartDef = hand("djinn smoke fist", 10, 2, blunt("pound", 4, 6, 2), 0.10, 2);
/// Head extra: a lightning bolt, 5 tiles, 3 charges, may stun. GUESS.
pub static DJINN_BOLT: PartDef = PartDef {
    ranged: humanoid_shot(
        "blast",
        (1, 3),
        2,
        DamageType::Elemental,
        5,
        3,
        6,
        Some(Inflict::new(Stun, 1, 1).with_chance(20)),
    ),
    element: Some(Element::Lightning),
    ..extra("djinn lightning bolt", 2, 1, &[], 0.0)
};

/// Djinn: arms on a smoke tail, a lightning bolt.
pub fn djinn(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &DJINN_HEAD,
        &DJINN_TORSO,
        &[(&DJINN_ARM, Some(&DJINN_FIST), Upper), (&DJINN_ARM, Some(&DJINN_FIST), Upper)],
        &[(&DJINN_BOLT, HEAD), (&DJINN_SMOKE, TORSO)],
    )
}

// ---- Efreet: tier 4, size 4, predator, fire. A huge flame jinn. ----

pub static EFREET_HEAD: PartDef =
    smart_head("efreet head", HU3_HEAD_X, 10, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 4, 2));
pub static EFREET_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("efreet torso", 56, 4, HU3_BODY_XX, 25) };
/// Head extra: fire breath, 3 tiles, 2 charges, may set burning. GUESS.
pub static EFREET_BREATH: PartDef = PartDef {
    ranged: humanoid_shot(
        "breathe",
        (2, 5),
        2,
        DamageType::Elemental,
        3,
        2,
        5,
        Some(Inflict::new(Burning, 1, 3).with_chance(40)),
    ),
    element: Some(Element::Fire),
    ..extra("efreet fire breath", 3, 1, &[], 0.0)
};
/// Torso extra: flames about it (burning, 30% a turn next to it); fire
/// hits heal it. GUESS.
pub static EFREET_FLAMES: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra("efreet flames", 4, 1, &[Aura(1, Inflict::new(Burning, 1, 1).with_chance(30)), ElementFed], 0.5)
};
/// Torso extra: smoke-and-flame body, water douses it (element bane),
/// +1 evasion. GUESS.
pub static EFREET_SMOKE: PartDef = extra("efreet smoke body", 3, 1, &[Evasion(1.0), ElementBane(1)], 0.0);

/// Efreet: fire breath, flames, a smoke body.
pub fn efreet(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &EFREET_HEAD,
        &EFREET_TORSO,
        &HU3_GIANT_ARM,
        &HU3_GIANT_HAND,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&EFREET_BREATH, HEAD), (&EFREET_FLAMES, TORSO), (&EFREET_SMOKE, TORSO)],
    )
}

// ---- Ettin: tier 4, size 4, predator, earth. Two heads, two clubs. ----

pub static ETTIN_HEAD: PartDef =
    smart_head("ettin head", HU3_HEAD_X, 10, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static ETTIN_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("ettin torso", 30, 4, HU3_BODY_X, 25) };
/// Head extra (one on each head): +2 vision. GUESS.
pub static ETTIN_EYES: PartDef = extra("ettin watchful eyes", 2, 1, &[Vision(2)], 0.0);
/// Torso extra: it barges with every bump, into every tile around it.
/// GUESS.
pub static ETTIN_SWING: PartDef =
    PartDef { attack: blunt("barge", 1, 2, 2), ..extra("ettin brute shoulders", 4, 1, &[Sweep], 1.0) };

/// Ettin: two heads with watchful eyes, giant limbs (it spawns holding two
/// clubs), a wide swing.
pub fn ettin(ids: &mut IdGen) -> Body {
    let mut b = two_arms_two_legs(
        ids,
        &ETTIN_HEAD,
        &ETTIN_TORSO,
        &HU3_GIANT_ARM,
        &HU3_GIANT_HAND,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&ETTIN_EYES, HEAD), (&ETTIN_SWING, TORSO)],
    );
    let torso = b.parts[1].id;
    let second = b.add(Part::new(ids.next(), &ETTIN_HEAD, Lower), Some(torso));
    b.add(Part::new(ids.next(), &ETTIN_EYES, Lower), Some(second));
    b
}

// ---- Hill giant: tier 4, size 4, predator, earth. Hurls boulders. ----

pub static HILL_GIANT_HEAD: PartDef =
    smart_head("hill giant head", HU3_HEAD, 22, 2, 4.0, 8, SMART_INTELLIGENCE, blunt("headbutt", 2, 4, 2));
pub static HILL_GIANT_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("hill giant torso", 54, 4, HU3_BODY_XX, 25) };
/// Big rock-hard hands. GUESS.
pub static HILL_GIANT_HAND: PartDef = hand("hill giant hand", 6, 2, blunt("pound", 2, 4, 2), 0.10, 3);
/// Torso extra: a boulder throw, 5 tiles, 2 charges, knocks the target
/// back. GUESS.
pub static HILL_GIANT_BOULDER: PartDef = PartDef {
    ranged: humanoid_shot("hurl", (3, 6), 3, DamageType::Blunt, 5, 2, 6, None),
    ..extra("hill giant boulder sack", 4, 1, &[Knockback(1)], 0.5)
};
/// Torso extra: a big back, +2 carry. GUESS.
pub static HILL_GIANT_BACK: PartDef = extra("hill giant broad back", 4, 1, &[Carry(2)], 0.0);

/// Hill giant: giant limbs, a boulder sack, a broad back.
pub fn hill_giant(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &HILL_GIANT_HEAD,
        &HILL_GIANT_TORSO,
        &HU3_GIANT_ARM,
        &HILL_GIANT_HAND,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&HILL_GIANT_BOULDER, TORSO), (&HILL_GIANT_BACK, TORSO)],
    )
}

// ---- Kapre: tier 4, size 4, neutral, wood. A pipe-smoking tree giant. ----

pub static KAPRE_HEAD: PartDef =
    smart_head("kapre head", HU3_HEAD_X, 16, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 4, 2));
pub static KAPRE_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("kapre torso", 54, 4, HU3_BODY_X, 25) };
/// Head extra: pipe smoke, -2 accuracy to enemies next to it. GUESS.
pub static KAPRE_PIPE: PartDef = extra("kapre smoking pipe", 2, 1, &[Aura(1, Inflict::new(AccuracyDown, 2, 1))], 0.0);
/// Torso extra: still, it heals 2 a turn. GUESS.
pub static KAPRE_BARK: PartDef = extra("kapre barky skin", 4, 1, &[WhenStill(&Regen(2))], 0.0);

/// Kapre: a smoking pipe, barky skin.
pub fn kapre(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &KAPRE_HEAD,
        &KAPRE_TORSO,
        &HU3_GIANT_ARM,
        &HU3_GIANT_HAND,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&KAPRE_PIPE, HEAD), (&KAPRE_BARK, TORSO)],
    )
}

// ======================= Tier 5 =======================

// ---- Asura: tier 5, size 4, predator, fire. Six arms. ----

pub static ASURA_HEAD: PartDef =
    smart_head("asura head", HU3_HEAD, 12, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
/// Six arms and two legs (no neck slot: the torso slot cap).
pub static ASURA_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("asura torso", 30, 4, &[L, L, L, L, L, L, L, L, X], 25) };
/// Its blows may set burning (Fire; the doc's "Kindled" is a good status,
/// so Burning instead). GUESS.
pub static ASURA_HAND: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(25))],
    ..hand("asura burning hand", 4, 2, blunt("pound", 1, 2, 2), 0.10, 2)
};
/// Torso extra: its arms whirl with every bump, into every tile around
/// it. GUESS.
pub static ASURA_FURY: PartDef =
    PartDef { attack: blunt("whirl", 1, 2, 2), ..extra("asura whirling fury", 5, 1, &[Sweep], 1.0) };

/// Asura: six burning hands (it spawns holding two swords), whirling fury.
pub fn asura(ids: &mut IdGen) -> Body {
    let arm = (&HU3_GIANT_ARM, Some(&ASURA_HAND), Upper);
    let leg = (&HU3_GIANT_LEG, Some(&HU3_GIANT_FOOT), Lower);
    assemble(ids, &ASURA_HEAD, &ASURA_TORSO, &[arm, arm, arm, arm, arm, arm, leg, leg], &[(&ASURA_FURY, TORSO)])
}

// ---- Fomorian: tier 5, size 5, predator, earth. One evil eye. ----

/// Its bite ignores 1 armour. GUESS.
pub static FOMORIAN_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..smart_head("fomorian one-eyed head", HU3_HEAD_X, 20, 3, 5.0, 8, SMART_INTELLIGENCE, sharp("bite", 2, 4, 3))
};
pub static FOMORIAN_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("fomorian misshapen torso", 80, 5, HU3_BODY_X, 25) };
/// Its touch may rot the part it hits (Wood: Rotting is Wood's). GUESS.
pub static FOMORIAN_HAND: PartDef = PartDef {
    element: Some(Element::Wood),
    extra: &[StrikeInflict(Inflict::new(Rotting, 1, 3).with_chance(30))],
    ..hand("fomorian rotting hand", 8, 3, blunt("pound", 2, 4, 3), 0.10, 3)
};
/// Head extra: the evil eye, 6 tiles, once every 5 turns: weakened. GUESS.
pub static FOMORIAN_EYE: PartDef = PartDef {
    ranged: humanoid_shot("glare", (0, 0), 1, DamageType::Blunt, 6, 1, 5, Some(Inflict::new(Weakened, 2, 3))),
    ..extra("fomorian evil eye", 4, 1, &[], 0.0)
};

/// Fomorian: titan limbs with rotting hands, an evil eye.
pub fn fomorian(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &FOMORIAN_HEAD,
        &FOMORIAN_TORSO,
        &HU3_TITAN_ARM,
        &FOMORIAN_HAND,
        &HU3_TITAN_LEG,
        &HU3_TITAN_FOOT,
        &[(&FOMORIAN_EYE, HEAD)],
    )
}

// ---- Hecatoncheires: tier 5, size 5, neutral, earth. A hundred hands. ----

pub static HECATONCHEIRES_HEAD: PartDef =
    smart_head("hecatoncheires head", HU3_HEAD_X, 16, 3, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 3));
/// Six arms (the doc's eight would pass the eight-limb cap with its two
/// legs), two legs and its spare arms; no neck slot (the torso slot cap).
pub static HECATONCHEIRES_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("hecatoncheires torso", 65, 5, &[L, L, L, L, L, L, L, L, X], 25) };
/// Hands that hold what they hit. GUESS.
pub static HECATONCHEIRES_HAND: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..hand("hecatoncheires grasping hand", 5, 3, blunt("pound", 1, 2, 3), 0.10, 3)
};
/// Torso extra: spare arms that soak hits, +15% redirect. GUESS.
pub static HECATONCHEIRES_ARMS: PartDef = extra("hecatoncheires spare arms", 8, 2, &[Redirect(15)], 0.0);
/// Head extra: a boulder volley, 5 tiles, 3 charges. GUESS.
pub static HECATONCHEIRES_VOLLEY: PartDef = PartDef {
    ranged: humanoid_shot("hurl", (2, 5), 3, DamageType::Blunt, 5, 3, 6, None),
    ..extra("hecatoncheires boulder volley", 6, 2, &[], 0.0)
};

/// Hecatoncheires: six grasping arms, spare arms, a boulder volley.
pub fn hecatoncheires(ids: &mut IdGen) -> Body {
    let arm = (&HU3_GIANT_ARM, Some(&HECATONCHEIRES_HAND), Upper);
    let leg = (&HU3_TITAN_LEG, Some(&HU3_TITAN_FOOT), Lower);
    assemble(
        ids,
        &HECATONCHEIRES_HEAD,
        &HECATONCHEIRES_TORSO,
        &[arm, arm, arm, arm, arm, arm, leg, leg],
        &[(&HECATONCHEIRES_VOLLEY, HEAD), (&HECATONCHEIRES_ARMS, TORSO)],
    )
}

// ---- Marid: tier 5, size 4, neutral, water. A proud water jinn. ----

pub static MARID_HEAD: PartDef =
    smart_head("marid head", HU3_HEAD_X, 36, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 2, 4, 2));
pub static MARID_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("marid torso", 70, 4, HU3_BODY_XX, 25) };
/// Hands of rushing water. GUESS.
pub static MARID_HAND: PartDef = hand("marid surging hand", 6, 2, blunt("pound", 2, 4, 2), 0.10, 3);
/// Head extra: a water jet, 5 tiles, 3 charges, knocks the target back.
/// GUESS.
pub static MARID_JET: PartDef = PartDef {
    ranged: humanoid_shot("jet", (2, 4), 2, DamageType::Elemental, 5, 3, 6, None),
    element: Some(Element::Water),
    ..extra("marid water jet", 3, 1, &[Knockback(1)], 0.0)
};
/// Torso extra: water hits heal it (element-fed). GUESS.
pub static MARID_TIDE: PartDef =
    PartDef { element: Some(Element::Water), ..extra("marid tide heart", 4, 1, &[ElementFed], 0.5) };
/// Torso extra: flowing robes, +2 evasion. GUESS.
pub static MARID_ROBES: PartDef = extra("marid flowing robes", 3, 1, &[Evasion(2.0)], 0.0);

/// Marid: a water jet, a tide heart, flowing robes.
pub fn marid(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &MARID_HEAD,
        &MARID_TORSO,
        &HU3_GIANT_ARM,
        &MARID_HAND,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&MARID_JET, HEAD), (&MARID_TIDE, TORSO), (&MARID_ROBES, TORSO)],
    )
}

// ---- Nephilim: tier 5, size 4, predator, metal. A half-angel giant. ----

pub static NEPHILIM_HEAD: PartDef =
    smart_head("nephilim head", HU3_HEAD, 9, 2, 6.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 3, 2));
pub static NEPHILIM_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("nephilim towering torso", 22, 4, HU3_BODY_XX, 25) };
/// Torso extra: bronze skin, every hit deals 1 less. GUESS (the doc's
/// armour 3 with first-hit armour: 0% wins against a human).
pub static NEPHILIM_SKIN: PartDef = extra("nephilim bronze skin", 5, 1, &[Armour(1)], 1.0);
/// Torso extra: below half HP every hit deals 1 less. GUESS.
pub static NEPHILIM_HALO: PartDef = extra("nephilim dim halo", 3, 1, &[WhenHurt(50, &Armour(1))], 0.5);

/// Nephilim: giant limbs (it spawns holding a spear), bronze skin, a halo.
pub fn nephilim(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &NEPHILIM_HEAD,
        &NEPHILIM_TORSO,
        &HU3_GIANT_ARM,
        &HU3_GIANT_HAND,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&NEPHILIM_SKIN, TORSO), (&NEPHILIM_HALO, TORSO)],
    )
}

// ---- Titan: tier 5, size 5, neutral, earth. A primordial giant. ----

/// Its blows ignore 1 armour. GUESS.
pub static TITAN_HAND: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..hand("titan crushing hand", 8, 3, blunt("pound", 3, 4, 3), 0.10, 3)
};
pub static TITAN_HEAD: PartDef =
    smart_head("titan head", HU3_HEAD, 38, 3, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 3, 3));
pub static TITAN_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("titan primordial torso", 78, 5, HU3_BODY_XX, 25) };
/// Torso extra: a charge hits 3 harder and knocks the target back. GUESS.
pub static TITAN_STRIDE: PartDef = extra("titan earthshaking stride", 5, 2, &[Charge(3), ChargeKnockback], 1.0);
/// Torso extra: +2 HP regeneration, +1 protection on the torso. GUESS.
pub static TITAN_HEART: PartDef = extra("titan primordial heart", 5, 1, &[Regen(2), Protection(1)], 0.0);

/// Titan: crushing hands, an earthshaking stride, a primordial heart.
pub fn titan(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &TITAN_HEAD,
        &TITAN_TORSO,
        &HU3_TITAN_ARM,
        &TITAN_HAND,
        &HU3_TITAN_LEG,
        &HU3_TITAN_FOOT,
        &[(&TITAN_STRIDE, TORSO), (&TITAN_HEART, TORSO)],
    )
}

// ---- Erlking: tier 5, size 3, predator, wood. Intelligent. ----

pub static ERLKING_HEAD: PartDef = PartDef {
    intelligence: HU3_SAGE,
    ..smart_head("erlking crowned head", HU3_HEAD_X, 22, 2, 6.0, 12, SMART_INTELLIGENCE, sharp("bite", 3, 5, 2))
};
pub static ERLKING_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("erlking torso", 64, 3, HU3_BODY_XX, 25) };
/// Head extra: a lulling song, every 6 turns enemies within 2 tiles may
/// fall asleep (50%, 2 turns). The doc's sleep aura re-applied every turn
/// kept a sleeper asleep for good next to an erlking that would not
/// strike (the five-floor fuzz), so it comes in bursts. GUESS.
pub static ERLKING_SONG: PartDef =
    extra("erlking lulling song", 3, 1, &[Burst(2, 6, Inflict::new(Sleep, 1, 2).with_chance(50))], 0.0);
/// Torso extra: wood hits heal it; a 3-tile leap every 5 turns. GUESS.
pub static ERLKING_MANTLE: PartDef =
    PartDef { element: Some(Element::Wood), ..extra("erlking leaf mantle", 4, 1, &[ElementFed, Leap(3, 5)], 1.0) };

/// Erlking: a lulling song, a leaf mantle (it spawns holding a spear).
pub fn erlking(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &ERLKING_HEAD,
        &ERLKING_TORSO,
        &HU3_MAN_ARM,
        &HU3_MAN_HAND,
        &HU3_MAN_LEG,
        &HU3_MAN_FOOT,
        &[(&ERLKING_SONG, HEAD), (&ERLKING_MANTLE, TORSO)],
    )
}

// ---- Jotun: tier 5, size 5, predator, random element. ----

/// Element-less: the rules builder picks its element at spawn and names
/// it (fire jotun, water jotun...).
pub static JOTUN_HEAD: PartDef =
    smart_head("jotun head", HU3_HEAD, 16, 3, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 3, 3));
pub static JOTUN_TORSO: PartDef = torso("jotun torso", 62, 5, HU3_BODY_X, 25);
/// Whatever it swings knocks the target back a tile. GUESS.
pub static JOTUN_HAND: PartDef =
    PartDef { extra: &[Knockback(1)], point_bonus: 0.5, ..hand("jotun hand", 8, 3, blunt("pound", 2, 3, 3), 0.10, 3) };
/// Torso extra: hurls rock or ice, 4 tiles, 2 charges (its element's
/// status comes with its element). GUESS.
pub static JOTUN_HURL: PartDef = PartDef {
    ranged: humanoid_shot("hurl", (3, 6), 3, DamageType::Blunt, 4, 2, 6, None),
    ..extra("jotun hurling arm", 5, 2, &[], 0.0)
};

/// Jotun: titan limbs (it spawns holding a club), a hurling arm.
pub fn jotun(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &JOTUN_HEAD,
        &JOTUN_TORSO,
        &HU3_TITAN_ARM,
        &JOTUN_HAND,
        &HU3_TITAN_LEG,
        &HU3_TITAN_FOOT,
        &[(&JOTUN_HURL, TORSO)],
    )
}

// ---- Yaksha: tier 5, size 4, neutral, earth. A treasure guardian. ----

pub static YAKSHA_HEAD: PartDef =
    smart_head("yaksha head", HU3_HEAD, 12, 2, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 1, 3, 2));
pub static YAKSHA_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("yaksha torso", 30, 4, HU3_BODY_XX, 25) };
/// Torso extra: every hit deals 1 less (the doc's 2: 0% wins). GUESS.
pub static YAKSHA_ARMOUR: PartDef = extra("yaksha jewelled hide", 5, 1, &[Armour(1)], 1.0);
/// Torso extra: +2 HP regeneration; it guards (attackers falter 20%).
/// GUESS.
pub static YAKSHA_VIGIL: PartDef = extra("yaksha vigil", 4, 1, &[Regen(2), Hesitate(20)], 0.5);

/// Yaksha: giant limbs (it spawns holding a mace), a jewelled hide, a
/// vigil.
pub fn yaksha(ids: &mut IdGen) -> Body {
    two_arms_two_legs(
        ids,
        &YAKSHA_HEAD,
        &YAKSHA_TORSO,
        &HU3_GIANT_ARM,
        &HU3_GIANT_HAND,
        &HU3_GIANT_LEG,
        &HU3_GIANT_FOOT,
        &[(&YAKSHA_ARMOUR, TORSO), (&YAKSHA_VIGIL, TORSO)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::roster::Group;
    use crate::game::Species;

    /// Every humanoid this file builds (batch 3, from the goblin on).
    pub(crate) fn humanoids_of_batch_3() -> Vec<Species> {
        Species::ALL.iter().copied().filter(|s| s.builder_module() == "humanoids_b3").collect()
    }

    #[test]
    fn hu3_species_build_with_extras_glyph_size_and_group() {
        let mut ids = IdGen::default();
        let list = humanoids_of_batch_3();
        assert_eq!(list.len(), 58, "goblin, jorogumo and 56 more");
        for s in list {
            assert_eq!(s.group(), Group::Humanoid, "{}", s.name());
            let b = s.body(&mut ids);
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}", s.name());
            assert_eq!(s.bold(), b.size_class() == 5, "{}", s.name());
            assert_eq!(b.parts[0].category(), Category::Head, "{}: root", s.name());
            for p in &b.parts {
                assert_eq!(p.slot_kinds, p.def.slots, "{}: {} grew a slot", s.name(), p.name());
                assert!(
                    crate::body::ALL_PARTS.iter().any(|d| std::ptr::eq(*d, p.def)),
                    "{}: {} not in ALL_PARTS",
                    s.name(),
                    p.name()
                );
            }
        }
    }

    #[test]
    fn hu3_sizes_follow_the_doc() {
        let mut ids = IdGen::default();
        for (s, size) in [
            (Species::Goblin, 2),
            (Species::Brownie, 1),
            (Species::Sciapod, 2),
            (Species::Blemmyes, 3),
            (Species::Oni, 4),
            (Species::Werebear, 4),
            (Species::Jorogumo, 3),
            (Species::Djinn, 3),
            (Species::Asura, 4),
            (Species::Fomorian, 5),
            (Species::Hecatoncheires, 5),
            (Species::Titan, 5),
            (Species::Jotun, 5),
            (Species::Erlking, 3),
        ] {
            assert_eq!(s.body(&mut ids).size_class(), size, "{}", s.name());
        }
    }

    #[test]
    fn hu3_intelligent_ones_think_at_tier_3_and_the_rest_do_not() {
        let mut ids = IdGen::default();
        let sages =
            [Species::Witch, Species::NightHag, Species::Succubus, Species::Valkyrie, Species::Djinn, Species::Erlking];
        for s in humanoids_of_batch_3() {
            let tier = s.body(&mut ids).intelligence_tier();
            assert_eq!(tier == 3, sages.contains(&s), "{}: tier {tier}", s.name());
        }
    }

    #[test]
    fn hu3_rules_sit_on_the_right_parts() {
        assert!(WITCH_HEX.extra.contains(&Hex(HEX_RANGE)));
        assert_eq!(WITCH_HEX.ranged.as_ref().map(|r| r.range.max), Some(HEX_RANGE));
        assert!(SPRIGGAN_SWELL.extra.contains(&Swell));
        assert!(BLEMMYES_CHEST.extra.contains(&Hollow));
        assert!(ASWANG_TONGUE.extra.contains(&TonguePull(ASWANG_TONGUE_SHOT)));
        for d in [
            &NIXIE_HEART,
            &DRYAD_SAP,
            &CAMBION_BLOOD,
            &VODYANOY_GILLS,
            &DEVIL_BLOOD,
            &EFREET_FLAMES,
            &MARID_TIDE,
            &ERLKING_MANTLE,
        ] {
            assert!(d.extra.contains(&ElementFed), "{}", d.name);
        }
        // The jotun is element-less: the rules builder picks its element.
        let mut ids = IdGen::default();
        assert!(jotun(&mut ids).parts.iter().all(|p| p.def.element.is_none()));
        assert_eq!(Species::Jotun.name(), "jotun");
        assert_eq!(kishi(&mut ids).parts.iter().filter(|p| p.category() == Category::Head).count(), 2);
        assert_eq!(ettin(&mut ids).parts.iter().filter(|p| p.category() == Category::Head).count(), 2);
        assert!(given_weapons(Species::Goblin).is_some() && given_weapons(Species::Brownie).is_none());
    }
}
