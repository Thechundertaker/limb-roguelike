//! Humanoids from the first fantastic batch (roster draft 2026-12-15): imp,
//! minotaur, troll, werewolf, pixie, harpy, yeti and centaur. Builders and
//! parts shared with other groups stay in `creatures::fantastic`. Every stat
//! is a GUESS.

use crate::body::*;
use crate::creatures::fantastic::*;
use crate::creatures::parts::*;
use crate::creatures::{BULL_HORNS, FAIRY_DUST, GAUZY_WINGS, SHRIEK};
use crate::element::Element;
use Category::{Extra as X, Head as H, Limb as L};
use LimbPos::{Lower, Upper};

// ---- Imp: tier 1, size 1. A small winged devil with a barbed tail. ----

/// An imp's torso: a head, four limbs, wings and a tail.
const IMP_TORSO_SLOTS: &[Category] =
    &[Category::Head, Category::Limb, Category::Limb, Category::Limb, Category::Limb, Category::Extra, Category::Extra];

pub static IMP_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    name: "imp head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 5.0,
    vision: 9,
    attack: sharp("bite", 1, 2, 1),
    ..BLANK
};
pub static IMP_TORSO: PartDef = PartDef {
    name: "imp torso",
    category: Category::Structural,
    max_hp: 4,
    slots: IMP_TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static IMP_ARM: PartDef = PartDef {
    name: "imp arm",
    category: Category::Limb,
    natural: Upper,
    max_hp: 2,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 5.0,
    lower_evasion: 0.3,
    ..BLANK
};
pub static IMP_HAND: PartDef = PartDef {
    name: "imp clawed hand",
    natural: Upper,
    max_hp: 1,
    attack: sharp("claw", 1, 2, 1),
    upper_eff: 0.10,
    grasping: true,
    grip: 1,
    ..BLANK
};
pub static IMP_LEG: PartDef = PartDef {
    name: "imp leg",
    category: Category::Limb,
    max_hp: 2,
    upper_accuracy: 0.5,
    lower_speed: 12.0,
    lower_evasion: 0.75,
    ..BLANK
};
/// Torso extra: stabs with every bump (a barb is sharp, so it is not a
/// "lash": lashes are blunt, consistency audit finding 41).
pub static BARBED_TAIL: PartDef = PartDef {
    name: "barbed tail",
    category: Category::Extra,
    max_hp: 2,
    attack: sharp("stab", 1, 3, 1),
    // An attack that joins every bump. GUESS.
    point_bonus: 0.5,
    ..BLANK
};

/// Imp: clawed grasping hands, small leather wings and a barbed tail.
pub fn imp(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &IMP_HEAD,
        &IMP_TORSO,
        &[
            (&IMP_ARM, Some(&IMP_HAND), Upper),
            (&IMP_ARM, Some(&IMP_HAND), Upper),
            (&IMP_LEG, None, Lower),
            (&IMP_LEG, None, Lower),
        ],
        &[(&SMALL_LEATHER_WINGS, 1), (&BARBED_TAIL, 1)],
    )
}

// ---- Minotaur: tier 4, size 4. A bull-headed giant that wields gear. ----

/// Not a "bull head": the real bull's head has no attack, this one
/// bites (consistency audit finding 39).
pub static MINOTAUR_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    name: "minotaur head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 10,
    size: 2,
    accuracy: 6.0,
    vision: 9,
    attack: sharp("bite", 2, 3, 2),
    ..BLANK
};
pub static MINOTAUR_TORSO: PartDef = PartDef {
    name: "minotaur torso",
    category: Category::Structural,
    max_hp: 28, // GUESS: was 24, 20 for the 5-tile sim, 28 for the reprice
    size: 4,
    slots: TORSO_SLOTS,
    redirect: 25,
    ..BLANK
};
pub static MINOTAUR_ARM: PartDef = PartDef {
    name: "minotaur arm",
    category: Category::Limb,
    natural: Upper,
    max_hp: 9,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 2.0,
    lower_damage: 1.0,
    lower_speed: 15.0,
    lower_evasion: 1.0,
    ..BLANK
};
pub static MINOTAUR_HAND: PartDef = PartDef {
    name: "minotaur hand",
    natural: Upper,
    max_hp: 5,
    attack: blunt("pound", 3, 4, 2), // GUESS: was 2-4, then 2-3; 3-4 for the reprice
    upper_eff: 0.15,
    grasping: true,
    grip: 3,
    ..BLANK
};
pub static MINOTAUR_LEG: PartDef = PartDef {
    name: "minotaur leg",
    category: Category::Limb,
    max_hp: 9,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 25.0,
    lower_evasion: 1.5,
    ..BLANK
};
pub static MINOTAUR_HOOF: PartDef =
    // GUESS: kick was 2-4.
    PartDef { name: "minotaur hoof", max_hp: 5, attack: blunt("kick", 2, 3, 2), lower_eff: 0.20, ..BLANK };

/// Minotaur: bull horns on a bull's head, a man's arms and hands, hooved
/// legs.
pub fn minotaur(ids: &mut IdGen) -> Body {
    let arm = (&MINOTAUR_ARM, Some(&MINOTAUR_HAND), Upper);
    let leg = (&MINOTAUR_LEG, Some(&MINOTAUR_HOOF), Lower);
    assemble(ids, &MINOTAUR_HEAD, &MINOTAUR_TORSO, &[arm, arm, leg, leg], &[(&BULL_HORNS, 0)])
}

// ---- Troll: big, slow to kill, heals every turn. Tier 4, size 4. ----

pub static TROLL_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("troll head", ANIMAL_HEAD_SLOTS, 10, 2, 5.0, 8, hit("bite", 3, 5, 2, DamageType::Sharp))
};
pub static TROLL_TORSO: PartDef = torso("troll torso", 32, 4, TAILED_TORSO_SLOTS, 25);
pub static TROLL_ARM: PartDef = limb("troll long arm", Upper, 9, 2, true, 2.0, (0.0, 14.0, 0.8));
/// Size 2, like the yeti's and cyclops's hands (consistency audit finding 40).
pub static TROLL_HAND: PartDef =
    PartDef { size: 2, ..hand("troll hand", 6, 1, hit("pound", 3, 6, 2, DamageType::Blunt), 0.10, 3) };
pub static TROLL_LEG: PartDef = limb("troll leg", Lower, 10, 2, false, 1.0, (0.0, 22.0, 1.0));
/// Torso extra: heals 1 HP every turn. GUESS.
pub static TROLL_GLAND: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("troll gland", 3, 1, &[ExtraEffect::RegenEvery(1, 1), ExtraEffect::ElementBane(5)], 1.0)
};

/// Troll: long arms with big hands, two legs, a troll gland.
pub fn troll(ids: &mut IdGen) -> Body {
    humanoid(ids, &TROLL_HEAD, &TROLL_TORSO, (&TROLL_ARM, &TROLL_HAND), (&TROLL_LEG, None), &[(&TROLL_GLAND, 1)])
}

// ---- Werewolf: a wolf-headed brute, wilder when hurt. Tier 4, size 3. ----

pub static WEREWOLF_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("werewolf head", ANIMAL_HEAD_SLOTS, 8, 2, 6.0, 10, hit("bite", 3, 5, 1, DamageType::Sharp))
};
// GUESS: torso was 20 HP, claw 2-4; retuned for the 5-tile sim.
pub static WEREWOLF_TORSO: PartDef = torso("werewolf torso", 20, 3, TAILED_TORSO_SLOTS, 20);
pub static WEREWOLF_ARM: PartDef = limb("werewolf arm", Upper, 7, 2, true, 2.0, (0.0, 14.0, 1.0));
pub static WEREWOLF_HAND: PartDef =
    hand("werewolf clawed hand", 4, 1, hit("claw", 2, 3, 2, DamageType::Sharp), 0.10, 2);
pub static WEREWOLF_LEG: PartDef = limb("werewolf leg", Lower, 8, 2, true, 1.0, (0.0, 24.0, 1.5));
/// The wolf's paw, scratch and all (consistency audit finding 36).
pub static WEREWOLF_PAW: PartDef = PartDef {
    name: "werewolf paw",
    max_hp: 3,
    attack: hit("scratch", 1, 1, 1, DamageType::Sharp),
    lower_eff: 0.15,
    evasion_mod: 0.5,
    ..BLANK
};
/// Torso extra: below half HP, +20% damage. GUESS.
pub static MOON_BLOOD: PartDef = extra(
    "moon blood",
    2,
    1,
    &[ExtraEffect::WhenHurt(50, &ExtraEffect::Damage(0.2)), ExtraEffect::WhenHurt(50, &ExtraEffect::Evasion(-2.0))],
    0.0,
);

/// Werewolf: clawed hands, legs with paws, moon blood.
pub fn werewolf(ids: &mut IdGen) -> Body {
    humanoid(
        ids,
        &WEREWOLF_HEAD,
        &WEREWOLF_TORSO,
        (&WEREWOLF_ARM, &WEREWOLF_HAND),
        (&WEREWOLF_LEG, Some(&WEREWOLF_PAW)),
        &[(&MOON_BLOOD, 1)],
    )
}

// ---- Roster batch 2, group C: status effects and natural ranged attacks. ----

/// Pixie: two extras (wings, fairy dust) on a human-shaped torso.
const PIXIE_TORSO_SLOTS: &[Category] = &[H, L, L, L, L, X, X];

// ---- Pixie: tier 1, size 1. Tiny fists, sleeping dust. ----

pub static PIXIE_HEAD: PartDef = head("pixie head", ANIMAL_HEAD_SLOTS, 3, 1, 6.0, 10, None);
pub static PIXIE_TORSO: PartDef = torso("pixie tiny torso", 4, 1, PIXIE_TORSO_SLOTS, 10);
pub static PIXIE_ARM: PartDef = limb("pixie arm", Upper, 1, 1, true, 1.5, (0.0, 8.0, 0.5));
pub static PIXIE_HAND: PartDef = PartDef {
    name: "pixie hand",
    natural: Upper,
    max_hp: 1,
    attack: hit("punch", 1, 1, 1, DamageType::Blunt),
    upper_eff: 0.10,
    grasping: true,
    grip: 1,
    ..BLANK
};
pub static PIXIE_LEG: PartDef = limb("pixie leg", Lower, 1, 1, false, 0.5, (0.0, 10.0, 0.8));

/// Pixie: gauzy wings and fairy dust (3 tiles: asleep 2 turns, every 8).
pub fn pixie(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PIXIE_HEAD,
        &PIXIE_TORSO,
        &[
            (&PIXIE_ARM, Some(&PIXIE_HAND), Upper),
            (&PIXIE_ARM, Some(&PIXIE_HAND), Upper),
            (&PIXIE_LEG, None, Lower),
            (&PIXIE_LEG, None, Lower),
        ],
        &[(&GAUZY_WINGS, 1), (&FAIRY_DUST, 1)],
    )
}

// ---- Harpy: tier 3, size 2. Wing arms, talons, a shriek. ----

pub static HARPY_HEAD: PartDef =
    PartDef { intelligence: SMART_INTELLIGENCE, ..head("harpy head", EXTRA_HEAD_SLOTS, 8, 2, 7.0, 12, None) };
pub static HARPY_TORSO: PartDef = torso("harpy torso", 14, 2, TORSO_SLOTS, 25);
/// Arms that are wings: clumsy for anything but flying. They are the
/// harpy's only wings (it used to carry a pair of feathered wings on its
/// back as well: consistency audit finding 24), so each one carries half
/// of the flight: +8 speed and +0.5 evasion. No hand slot. GUESS.
pub static HARPY_WING_ARM: PartDef = PartDef {
    extra: &[ExtraEffect::Speed(8.0), ExtraEffect::Evasion(0.5), ExtraEffect::Flies(3)],
    point_bonus: 0.5,
    ..limb("harpy wing arm", Upper, 4, 2, false, 1.0, (0.0, 8.0, 0.5))
};
pub static HARPY_LEG: PartDef = limb("harpy leg", Lower, 5, 1, true, 1.0, (1.0, 20.0, 1.2));
pub static HARPY_TALON: PartDef = PartDef {
    name: "harpy talon",
    max_hp: 3,
    attack: hit("rake", 4, 6, 1, DamageType::Sharp),
    upper_eff: 0.10,
    lower_eff: 0.15,
    ..BLANK
};

/// Harpy: wings for arms and a shriek (enemies within 3 tiles -2
/// accuracy for 3 turns and 20% frightened for 2, every 6 turns).
pub fn harpy(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &HARPY_HEAD,
        &HARPY_TORSO,
        &[
            (&HARPY_WING_ARM, None, Upper),
            (&HARPY_WING_ARM, None, Upper),
            (&HARPY_LEG, Some(&HARPY_TALON), Lower),
            (&HARPY_LEG, Some(&HARPY_TALON), Lower),
        ],
        &[(&SHRIEK, 0)],
    )
}

// ---- Yeti: tier 4, size 4. Big fists, numbing fur. ----

pub static YETI_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("yeti head", ANIMAL_HEAD_SLOTS, 9, 2, 5.0, 10, hit("bite", 3, 5, 2, DamageType::Sharp))
};
/// Water (a snow creature).
pub static YETI_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("yeti shaggy torso", 26, 4, TAILED_TORSO_SLOTS, 25) };
pub static YETI_ARM: PartDef = limb("yeti arm", Upper, 9, 2, true, 2.0, (1.0, 15.0, 1.0));
pub static YETI_HAND: PartDef = PartDef {
    name: "yeti hand",
    natural: Upper,
    max_hp: 6,
    size: 2,
    attack: hit("pound", 3, 6, 2, DamageType::Blunt),
    upper_eff: 0.10,
    grasping: true,
    grip: 3,
    ..BLANK
};
pub static YETI_LEG: PartDef = limb("yeti leg", Lower, 9, 2, false, 1.0, (0.0, 22.0, 1.5));

/// Torso extra: the yeti's own frost fur. A copy of the shared
/// `FROST_FUR` whose Freezing lands on 20% of the blows that strike it,
/// not all of them: on every blow, three hits froze a basic human solid
/// and it lost 87% of fights (reprice, 2026-12-21). GUESS.
pub static YETI_FROST_FUR: PartDef = PartDef {
    size: 2,
    point_bonus: 0.0,
    element: Some(Element::Water),
    ..extra(
        "yeti frost fur",
        4,
        1,
        &[
            ExtraEffect::OnStruck(
                crate::status::Inflict::new(crate::status::StatusKind::Freezing, 1, 3).with_chance(20),
            ),
            ExtraEffect::ElementBane(3),
        ],
        0.0,
    )
};

/// Yeti: frost fur on the torso (melee attackers may start freezing).
pub fn yeti(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &YETI_HEAD,
        &YETI_TORSO,
        &[
            (&YETI_ARM, Some(&YETI_HAND), Upper),
            (&YETI_ARM, Some(&YETI_HAND), Upper),
            (&YETI_LEG, None, Lower),
            (&YETI_LEG, None, Lower),
        ],
        &[(&YETI_FROST_FUR, 1)],
    )
}

/// The centaur's human torso: a copy of the shared
/// `effects_d1::CENTAUR_TORSO` with 13 HP, not 14 (reprice, 2026-12-21:
/// the human won only 43%, under the tier 4 band). GUESS.
pub static CENTAUR_MAN_TORSO: PartDef = torso("centaur man torso", 13, 3, &[H, L, L, Category::Structural], 15);

/// The centaur's hand: a copy of the shared `effects_d1::CENTAUR_HAND`
/// that punches 1-3, not 2-3 (reprice, 2026-12-21). GUESS.
pub static CENTAUR_MAN_HAND: PartDef = PartDef {
    name: "centaur man hand",
    natural: Upper,
    max_hp: 4,
    attack: blunt("punch", 1, 3, 2),
    upper_eff: 0.10,
    grasping: true,
    grip: 2,
    ..BLANK
};

/// Centaur (roster batch 3, group D1): built in `effects_d1`, then its
/// human torso and hands are swapped for its own `CENTAUR_MAN_TORSO` and
/// `CENTAUR_MAN_HAND` (same slots, a little weaker), so the shared parts
/// stay as they are.
pub fn centaur(ids: &mut IdGen) -> Body {
    let mut b = crate::creatures::effects_d1::centaur(ids);
    for p in b.parts.iter_mut().filter(|p| std::ptr::eq(p.def, &crate::creatures::effects_d1::CENTAUR_TORSO)) {
        p.def = &CENTAUR_MAN_TORSO;
        p.hp = CENTAUR_MAN_TORSO.max_hp;
    }
    for p in b.parts.iter_mut().filter(|p| std::ptr::eq(p.def, &crate::creatures::effects_d1::CENTAUR_HAND)) {
        p.def = &CENTAUR_MAN_HAND;
        p.hp = CENTAUR_MAN_HAND.max_hp;
    }
    b
}
