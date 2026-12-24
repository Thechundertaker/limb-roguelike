//! mundane creatures. See `creatures` (mod.rs) for the roster.
//!
//! Ordinary animals: bat, eagle, fox, horse, owl, rabbit, raccoon,
//! squirrel, weasel, wolf. Bodies are head-rooted like the first animals
//! (index 0 the head, index 1 the torso hanging from it). All stats GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::{
    ANTLERS, BIG_EARS, BUSHY_TAIL, ECHOLOCATION, FACIAL_DISC, FEATHERED_WINGS, HORSE_TAIL, KEEN_EYES, LITHE_SPINE,
    LONG_EARS, SENSITIVE_WHISKERS, THICK_RUFF,
};
use crate::creatures::{MANE, PAROTOID_GLANDS, ROARING_LARYNX, SCENT_GLAND};
use crate::items::RangeDef;
use Category::{Extra as X, Head as H, Limb as L};
use LimbPos::{Lower, Upper};

/// A two-legged torso with a natural extra slot (birds: wings).
const BIRD_TORSO_SLOTS: &[Category] = &[H, L, L, X];
/// A head that holds the torso and two extras (lion: mane and roar;
/// elephant: trunk and tusks).
const TWO_EXTRA_HEAD_SLOTS: &[Category] = &[Category::Structural, X, X];

// ---- Bat: tier 1, size 1. Weak on the ground, flits about. ----

pub static BAT_HEAD: PartDef = PartDef {
    name: "bat head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 5.0,
    vision: 8,
    attack: sharp("bite", 1, 2, 1),
    ..BLANK
};
pub static BAT_TORSO: PartDef =
    PartDef { name: "bat torso", category: Category::Structural, max_hp: 3, slots: TORSO_SLOTS, redirect: 10, ..BLANK };
/// The arm a bat's wing membrane stretches over: the wing itself, so the
/// flight sits here (+5 speed and +1 evasion each; the pair gives what the
/// old "leather wings" extra gave, and a torn-off wing takes its half
/// away). Clumsy as a leg. No end slot: nothing grafts onto a wing.
pub static BAT_WING_ARM: PartDef = PartDef {
    name: "bat wing arm",
    category: Category::Limb,
    natural: LimbPos::Upper,
    max_hp: 1,
    upper_accuracy: 0.5,
    lower_speed: 5.0,
    lower_evasion: 0.3,
    extra: &[ExtraEffect::Speed(5.0), ExtraEffect::Evasion(1.0), ExtraEffect::Flies(2)],
    // Flight on a limb. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static BAT_LEG: PartDef = PartDef {
    name: "bat leg",
    category: Category::Limb,
    max_hp: 1,
    slots: END_SLOT,
    upper_accuracy: 0.3,
    lower_speed: 8.0,
    lower_evasion: 0.5,
    ..BLANK
};
pub static BAT_FOOT: PartDef =
    PartDef { name: "bat foot", max_hp: 1, attack: sharp("scratch", 1, 1, 1), lower_eff: 0.05, ..BLANK };

/// Bat: bites, roosts, flits. Its two wing arms are its wings (counted
/// once: no separate wing extra); echolocation on the head.
pub fn bat(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BAT_HEAD,
        &BAT_TORSO,
        &[
            (&BAT_WING_ARM, None, Upper),
            (&BAT_WING_ARM, None, Upper),
            (&BAT_LEG, Some(&BAT_FOOT), Lower),
            (&BAT_LEG, Some(&BAT_FOOT), Lower),
        ],
        &[(&ECHOLOCATION, 0)],
    )
}

// ---- Eagle: tier 3, size 2. Keen eyes, beak, big talons. ----

pub static EAGLE_HEAD: PartDef = PartDef {
    name: "eagle head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 7,
    size: 1,
    accuracy: 7.0,
    vision: 12,
    attack: sharp("peck", 2, 3, 1),
    ..BLANK
};
pub static EAGLE_TORSO: PartDef = PartDef {
    name: "eagle torso",
    category: Category::Structural,
    max_hp: 14,
    size: 2,
    slots: BIRD_TORSO_SLOTS,
    redirect: 25,
    ..BLANK
};
pub static EAGLE_LEG: PartDef = PartDef {
    name: "eagle leg",
    category: Category::Limb,
    max_hp: 5,
    size: 1,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_damage: 1.0,
    lower_speed: 15.0,
    lower_evasion: 1.5,
    ..BLANK
};
pub static EAGLE_TALON: PartDef = PartDef {
    name: "eagle talon",
    max_hp: 4,
    attack: sharp("rake", 3, 5, 1),
    upper_eff: 0.10,
    lower_eff: 0.20,
    ..BLANK
};

/// Eagle: keen eyes on the head, feathered wings on the torso.
pub fn eagle(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &EAGLE_HEAD,
        &EAGLE_TORSO,
        &[(&EAGLE_LEG, Some(&EAGLE_TALON), Lower), (&EAGLE_LEG, Some(&EAGLE_TALON), Lower)],
        &[(&KEEN_EYES, 0), (&FEATHERED_WINGS, 1)],
    )
}

// ---- Fox: tier 1, size 2. A lanky small dog with big ears. ----

pub static FOX_HEAD: PartDef = PartDef {
    name: "fox head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 3,
    accuracy: 5.0,
    vision: 10,
    attack: sharp("bite", 1, 3, 1),
    ..BLANK
};
pub static FOX_TORSO: PartDef = PartDef {
    name: "fox torso",
    category: Category::Structural,
    max_hp: 6,
    size: 2,
    slots: TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static FOX_LEG: PartDef = PartDef {
    name: "fox leg",
    category: Category::Limb,
    max_hp: 2,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 15.0,
    lower_evasion: 0.8,
    ..BLANK
};
/// Scratches like the wolf's (1-1): the kitsune, a fox, scratches 1-2 and
/// the plain fox must not out-scratch it.
pub static FOX_PAW: PartDef = PartDef {
    name: "fox paw",
    max_hp: 1,
    attack: sharp("scratch", 1, 1, 1),
    lower_eff: 0.10,
    evasion_mod: 0.25,
    ..BLANK
};

/// Fox: big ears on the head.
pub fn fox(ids: &mut IdGen) -> Body {
    assemble(ids, &FOX_HEAD, &FOX_TORSO, &four_legs(&FOX_LEG, Some(&FOX_PAW)), &[(&BIG_EARS, 0)])
}

// ---- Horse: tier 3, size 4. Big, fast, kicks hard. ----

pub static HORSE_HEAD: PartDef = PartDef {
    name: "horse head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 7,
    size: 2,
    accuracy: 4.0,
    vision: 10,
    attack: sharp("bite", 1, 3, 1),
    ..BLANK
};
pub static HORSE_TORSO: PartDef = PartDef {
    name: "horse torso",
    category: Category::Structural,
    max_hp: 22,
    size: 4,
    slots: TAILED_TORSO_SLOTS,
    redirect: 25,
    ..BLANK
};
pub static HORSE_LEG: PartDef = PartDef {
    name: "horse leg",
    category: Category::Limb,
    max_hp: 8,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_damage: 0.0,
    lower_speed: 24.0,
    lower_evasion: 0.75,
    ..BLANK
};
pub static HORSE_HOOF: PartDef = PartDef {
    name: "horse hoof",
    max_hp: 5,
    attack: Some(AttackDef { verb: "kick", damage: (1, 3), size: 2, kind: DamageType::Blunt }),
    lower_eff: 0.20,
    ..BLANK
};

/// Horse: a horse tail on the torso.
pub fn horse(ids: &mut IdGen) -> Body {
    assemble(ids, &HORSE_HEAD, &HORSE_TORSO, &four_legs(&HORSE_LEG, Some(&HORSE_HOOF)), &[(&HORSE_TAIL, 1)])
}

// ---- Owl: tier 2, size 2. A smaller, quieter eagle. ----

pub static OWL_HEAD: PartDef = PartDef {
    name: "owl head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 10,
    size: 1,
    accuracy: 6.0,
    vision: 10,
    attack: sharp("peck", 3, 5, 1),
    ..BLANK
};
pub static OWL_TORSO: PartDef = PartDef {
    name: "owl torso",
    category: Category::Structural,
    max_hp: 18,
    size: 2,
    slots: BIRD_TORSO_SLOTS,
    redirect: 15,
    ..BLANK
};
pub static OWL_LEG: PartDef = PartDef {
    name: "owl leg",
    category: Category::Limb,
    max_hp: 6,
    size: 1,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 12.0,
    lower_evasion: 1.5,
    ..BLANK
};
pub static OWL_TALON: PartDef =
    PartDef { name: "owl talon", max_hp: 4, attack: sharp("rake", 3, 6, 1), upper_eff: 0.10, lower_eff: 0.10, ..BLANK };

/// Owl: a facial disc on the head, feathered wings on the torso. Batch 3
/// balance pass: harder peck and talons, tougher head, torso and legs. GUESS.
pub fn owl(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &OWL_HEAD,
        &OWL_TORSO,
        &[(&OWL_LEG, Some(&OWL_TALON), Lower), (&OWL_LEG, Some(&OWL_TALON), Lower)],
        &[(&FACIAL_DISC, 0), (&FEATHERED_WINGS, 1)],
    )
}

// ---- Rabbit: tier 1, size 1. Quick and jumpy, kicks a little. ----

pub static RABBIT_HEAD: PartDef = PartDef {
    name: "rabbit head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 4.0,
    vision: 10,
    attack: sharp("bite", 1, 1, 1),
    ..BLANK
};
pub static RABBIT_TORSO: PartDef = PartDef {
    name: "rabbit torso",
    category: Category::Structural,
    max_hp: 4,
    slots: TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static RABBIT_LEG: PartDef = PartDef {
    name: "rabbit leg",
    category: Category::Limb,
    max_hp: 1,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_speed: 15.0,
    lower_evasion: 1.0,
    ..BLANK
};
pub static RABBIT_FOOT: PartDef = PartDef {
    name: "rabbit foot",
    max_hp: 1,
    attack: Some(AttackDef { verb: "kick", damage: (1, 3), size: 1, kind: DamageType::Blunt }),
    lower_eff: 0.15,
    ..BLANK
};

/// Rabbit: long ears on the head.
pub fn rabbit(ids: &mut IdGen) -> Body {
    assemble(ids, &RABBIT_HEAD, &RABBIT_TORSO, &four_legs(&RABBIT_LEG, Some(&RABBIT_FOOT)), &[(&LONG_EARS, 0)])
}

// ---- Raccoon: tier 1, size 1. Front paws are little hands. ----

pub static RACCOON_HEAD: PartDef = PartDef {
    name: "raccoon head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 3,
    accuracy: 5.0,
    vision: 8,
    attack: sharp("bite", 1, 2, 1),
    ..BLANK
};
pub static RACCOON_TORSO: PartDef = PartDef {
    name: "raccoon torso",
    category: Category::Structural,
    max_hp: 4,
    slots: TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
/// Walks on it too, but it's built for handling things.
pub static RACCOON_FORELEG: PartDef = PartDef {
    name: "raccoon foreleg",
    category: Category::Limb,
    natural: LimbPos::Upper,
    max_hp: 2,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 10.0,
    lower_evasion: 0.5,
    ..BLANK
};
pub static RACCOON_HIND_LEG: PartDef = PartDef {
    name: "raccoon hind leg",
    category: Category::Limb,
    max_hp: 2,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_speed: 12.0,
    lower_evasion: 0.75,
    ..BLANK
};
/// A small hand: holds small items.
pub static RACCOON_FRONT_PAW: PartDef = PartDef {
    name: "raccoon front paw",
    natural: LimbPos::Upper,
    max_hp: 1,
    attack: sharp("scratch", 1, 2, 1),
    upper_eff: 0.10,
    lower_eff: 0.05,
    grasping: true,
    // Deft fingers: the grip its whiskers used to add is here. GUESS.
    grip: 2,
    ..BLANK
};
pub static RACCOON_HIND_PAW: PartDef = PartDef { name: "raccoon hind paw", max_hp: 1, lower_eff: 0.10, ..BLANK };

/// Raccoon: sensitive whiskers on the head, deft grasping front paws on
/// upper limbs.
pub fn raccoon(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &RACCOON_HEAD,
        &RACCOON_TORSO,
        &[
            (&RACCOON_FORELEG, Some(&RACCOON_FRONT_PAW), Upper),
            (&RACCOON_FORELEG, Some(&RACCOON_FRONT_PAW), Upper),
            (&RACCOON_HIND_LEG, Some(&RACCOON_HIND_PAW), Lower),
            (&RACCOON_HIND_LEG, Some(&RACCOON_HIND_PAW), Lower),
        ],
        &[(&SENSITIVE_WHISKERS, 0)],
    )
}

// ---- Squirrel: tier 1, size 1. Grasping paws, front pair held up. ----

pub static SQUIRREL_HEAD: PartDef = PartDef {
    name: "squirrel head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 5.0,
    vision: 10,
    attack: sharp("bite", 1, 2, 1),
    ..BLANK
};
pub static SQUIRREL_TORSO: PartDef = PartDef {
    name: "squirrel torso",
    category: Category::Structural,
    max_hp: 3,
    slots: TAILED_TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static SQUIRREL_FORELEG: PartDef = PartDef {
    name: "squirrel foreleg",
    category: Category::Limb,
    natural: LimbPos::Upper,
    max_hp: 1,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 10.0,
    lower_evasion: 0.5,
    ..BLANK
};
pub static SQUIRREL_HIND_LEG: PartDef = PartDef {
    name: "squirrel hind leg",
    category: Category::Limb,
    max_hp: 1,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_speed: 15.0,
    lower_evasion: 1.0,
    ..BLANK
};
/// Grips bark and nuts. The hind ones grip too, but only the front pair
/// (on upper limbs) count as hands.
pub static SQUIRREL_PAW: PartDef = PartDef {
    name: "squirrel paw",
    natural: LimbPos::Upper,
    max_hp: 1,
    attack: sharp("scratch", 1, 1, 1),
    upper_eff: 0.10,
    lower_eff: 0.10,
    grasping: true,
    grip: 1,
    ..BLANK
};

/// Squirrel: a bushy tail on the torso.
pub fn squirrel(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SQUIRREL_HEAD,
        &SQUIRREL_TORSO,
        &[
            (&SQUIRREL_FORELEG, Some(&SQUIRREL_PAW), Upper),
            (&SQUIRREL_FORELEG, Some(&SQUIRREL_PAW), Upper),
            (&SQUIRREL_HIND_LEG, Some(&SQUIRREL_PAW), Lower),
            (&SQUIRREL_HIND_LEG, Some(&SQUIRREL_PAW), Lower),
        ],
        &[(&BUSHY_TAIL, 1)],
    )
}

// ---- Weasel: tier 1, size 1. Long, quick, bites hard for its size. ----

pub static WEASEL_HEAD: PartDef = PartDef {
    name: "weasel head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 6.0,
    vision: 8,
    attack: sharp("bite", 2, 3, 1),
    ..BLANK
};
/// Long and bendy.
pub static WEASEL_TORSO: PartDef = PartDef {
    name: "weasel torso",
    category: Category::Structural,
    max_hp: 5,
    slots: TAILED_TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static WEASEL_LEG: PartDef = PartDef {
    name: "weasel leg",
    category: Category::Limb,
    max_hp: 1,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 13.0,
    lower_evasion: 1.0,
    ..BLANK
};
pub static WEASEL_PAW: PartDef = PartDef { name: "weasel paw", max_hp: 1, lower_eff: 0.10, evasion_mod: 0.25, ..BLANK };

/// Weasel: a lithe spine on the torso.
pub fn weasel(ids: &mut IdGen) -> Body {
    assemble(ids, &WEASEL_HEAD, &WEASEL_TORSO, &four_legs(&WEASEL_LEG, Some(&WEASEL_PAW)), &[(&LITHE_SPINE, 1)])
}

// ---- Wolf: tier 2, size 2. A sturdier hound. ----

pub static WOLF_HEAD: PartDef = PartDef {
    name: "wolf head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 5,
    size: 1,
    accuracy: 5.0,
    vision: 10,
    attack: sharp("bite", 2, 4, 1),
    ..BLANK
};
pub static WOLF_TORSO: PartDef = PartDef {
    name: "wolf torso",
    category: Category::Structural,
    max_hp: 12,
    size: 2,
    slots: TORSO_SLOTS,
    redirect: 15,
    ..BLANK
};
pub static WOLF_LEG: PartDef = PartDef {
    name: "wolf leg",
    category: Category::Limb,
    max_hp: 4,
    size: 1,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_damage: 0.25,
    lower_speed: 20.0,
    lower_evasion: 1.0,
    ..BLANK
};
pub static WOLF_PAW: PartDef = PartDef {
    name: "wolf paw",
    max_hp: 3,
    attack: sharp("scratch", 1, 1, 1),
    lower_eff: 0.15,
    evasion_mod: 0.5,
    ..BLANK
};

/// Wolf: a thick ruff on the head. Ranged-sim balance pass (5-tile starts):
/// weaker scratches, tougher torso. GUESS.
pub fn wolf(ids: &mut IdGen) -> Body {
    assemble(ids, &WOLF_HEAD, &WOLF_TORSO, &four_legs(&WOLF_LEG, Some(&WOLF_PAW)), &[(&THICK_RUFF, 0)])
}

/// An extra that attacks with every bump: name, HP, size, attack and
/// point bonus. GUESS.
const fn striking_extra(
    name: &'static str,
    max_hp: i32,
    size: i32,
    attack: Option<AttackDef>,
    point_bonus: f32,
) -> PartDef {
    PartDef { name, category: Category::Extra, max_hp, size, attack, point_bonus, ..BLANK }
}

// ---- Boar: tier 2, size 3. Stocky, charges and gores with its tusks. ----

pub static BOAR_HEAD: PartDef = PartDef {
    name: "boar head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 8,
    size: 2,
    accuracy: 6.0,
    vision: 7,
    attack: sharp("bite", 1, 3, 1),
    ..BLANK
};
pub static BOAR_TORSO: PartDef = PartDef {
    name: "boar torso",
    category: Category::Structural,
    max_hp: 28,
    size: 3,
    slots: TORSO_SLOTS,
    redirect: 30,
    ..BLANK
};
pub static BOAR_LEG: PartDef = leg("boar leg", 4, 1, 14.0, 0.75);
pub static BOAR_HOOF: PartDef =
    PartDef { name: "boar hoof", max_hp: 3, attack: blunt("kick", 1, 3, 2), lower_eff: 0.10, ..BLANK };
/// Head extra: gores with every bump; a charge (2+ straight steps, then a
/// bump) hits 1 harder. These were the mutation-only "charging tusks"
/// (M3); the boar they came from now carries them. Tier re-sim: the gore
/// stays 2-5 and the charge is +1 (the mutation part's was +4). The
/// charge no longer opens a bleeding wound: only Metal sources inflict
/// Bleed (elemental damage, Chig F5). GUESS.
pub static BOAR_TUSKS: PartDef =
    PartDef { extra: &[ExtraEffect::Charge(1)], ..striking_extra("charging tusks", 4, 1, sharp("gore", 2, 5, 1), 1.5) };

/// Boar: charging tusks on the head, four hoofed legs.
pub fn boar(ids: &mut IdGen) -> Body {
    assemble(ids, &BOAR_HEAD, &BOAR_TORSO, &four_legs(&BOAR_LEG, Some(&BOAR_HOOF)), &[(&BOAR_TUSKS, 0)])
}

// ---- Deer: tier 2, size 3. Fast and skittish, butts with antlers. ----

pub static DEER_HEAD: PartDef = PartDef {
    name: "deer head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 7,
    size: 2,
    accuracy: 6.0,
    vision: 12,
    ..BLANK
};
pub static DEER_TORSO: PartDef = PartDef {
    name: "deer torso",
    category: Category::Structural,
    max_hp: 18,
    size: 3,
    slots: TORSO_SLOTS,
    redirect: 20,
    ..BLANK
};
pub static DEER_LEG: PartDef = PartDef { lower_damage: 0.5, ..leg("deer leg", 3, 1, 22.0, 1.0) };
pub static DEER_HOOF: PartDef =
    PartDef { name: "deer hoof", max_hp: 2, attack: blunt("kick", 1, 2, 2), lower_eff: 0.15, ..BLANK };

/// Deer: antlers on the head, four fast hoofed legs.
pub fn deer(ids: &mut IdGen) -> Body {
    assemble(ids, &DEER_HEAD, &DEER_TORSO, &four_legs(&DEER_LEG, Some(&DEER_HOOF)), &[(&ANTLERS, 0)])
}

// ---- Crocodile: tier 3, size 4. Armored jaws on short legs. ----

pub static CROCODILE_HEAD: PartDef = PartDef {
    name: "crocodile head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 9,
    size: 2,
    accuracy: 4.0,
    vision: 8,
    attack: Some(AttackDef { verb: "bite", damage: (4, 7), size: 2, kind: DamageType::Sharp }),
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..BLANK
};
pub static CROCODILE_TORSO: PartDef = PartDef {
    name: "crocodile torso",
    category: Category::Structural,
    max_hp: 20,
    size: 4,
    slots: TAILED_TORSO_SLOTS,
    redirect: 30,
    armored: true,
    point_bonus: 0.5,
    ..BLANK
};
pub static CROCODILE_LEG: PartDef = PartDef {
    name: "crocodile short leg",
    category: Category::Limb,
    max_hp: 5,
    size: 1,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_speed: 12.0,
    lower_evasion: 0.25,
    ..BLANK
};
pub static CROCODILE_FOOT: PartDef = PartDef {
    name: "crocodile clawed foot",
    max_hp: 3,
    attack: sharp("claw", 1, 2, 1),
    lower_eff: 0.10,
    extra: &[ExtraEffect::Swims],
    ..BLANK
};
/// Torso extra: a heavy armoured tail that swipes with every bump.
pub static ARMOURED_TAIL: PartDef =
    PartDef { armored: true, ..striking_extra("armoured tail", 8, 2, blunt("swipe", 2, 5, 2), 1.5) };

/// Crocodile: an armoured tail on the torso, four short clawed legs.
pub fn crocodile(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CROCODILE_HEAD,
        &CROCODILE_TORSO,
        &four_legs(&CROCODILE_LEG, Some(&CROCODILE_FOOT)),
        &[(&ARMOURED_TAIL, 1)],
    )
}

// ---- Elephant: tier 4, size 5. Huge; its trunk is a hand. ----

pub static ELEPHANT_HEAD: PartDef = PartDef {
    name: "elephant head",
    category: Category::Head,
    slots: TWO_EXTRA_HEAD_SLOTS,
    max_hp: 14,
    size: 3,
    accuracy: 5.0,
    vision: 8,
    ..BLANK
};
pub static ELEPHANT_TORSO: PartDef = PartDef {
    name: "elephant torso",
    category: Category::Structural,
    max_hp: 33,
    size: 5,
    slots: TORSO_SLOTS,
    redirect: 30,
    ..BLANK
};
pub static ELEPHANT_LEG: PartDef = leg("elephant pillar leg", 10, 3, 20.0, 0.25);
/// Stomps 1-3 like every other size 4-5 foot (was 3-6): the damage moved
/// to the tusks.
pub static ELEPHANT_FOOT: PartDef =
    PartDef { name: "elephant foot", max_hp: 6, size: 2, attack: blunt("stomp", 1, 3, 3), lower_eff: 0.10, ..BLANK };
/// Head extra: gores with every bump. Carries the damage the feet gave up
/// (two stomps a bump at 3-6, now 1-3). GUESS.
pub static ELEPHANT_TUSKS: PartDef = striking_extra(
    "elephant tusks",
    8,
    2,
    Some(AttackDef { verb: "gore", damage: (4, 7), size: 3, kind: DamageType::Sharp }),
    1.5,
);
/// Head extra: grasps like a hand (grip 3, holds gear, carries a little)
/// and slams with every bump.
pub static ELEPHANT_TRUNK: PartDef = PartDef {
    grasping: true,
    grip: 3,
    extra: &[ExtraEffect::Hand, ExtraEffect::Carry(2), ExtraEffect::Speed(-5.0)],
    ..striking_extra("elephant trunk", 8, 2, blunt("slam", 2, 4, 2), 1.5)
};

/// Elephant: a trunk and tusks on the head, four pillar legs.
pub fn elephant(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ELEPHANT_HEAD,
        &ELEPHANT_TORSO,
        &four_legs(&ELEPHANT_LEG, Some(&ELEPHANT_FOOT)),
        &[(&ELEPHANT_TRUNK, 0), (&ELEPHANT_TUSKS, 0)],
    )
}

// ---- Frog: tier 1, size 1. Keeps its distance and lashes. ----

pub static FROG_HEAD: PartDef = PartDef {
    name: "frog head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 5.0,
    vision: 8,
    ..BLANK
};
pub static FROG_TORSO: PartDef = PartDef {
    name: "frog torso",
    category: Category::Structural,
    max_hp: 4,
    slots: TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static FROG_ARM: PartDef = PartDef {
    name: "frog arm",
    category: Category::Limb,
    natural: LimbPos::Upper,
    max_hp: 1,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_speed: 5.0,
    lower_evasion: 0.3,
    ..BLANK
};
pub static FROG_HAND: PartDef = PartDef {
    name: "frog hand",
    natural: LimbPos::Upper,
    max_hp: 1,
    upper_eff: 0.05,
    grasping: true,
    grip: 1,
    ..BLANK
};
pub static FROG_JUMPING_LEG: PartDef = PartDef {
    name: "frog jumping leg",
    category: Category::Limb,
    max_hp: 2,
    upper_accuracy: 0.5,
    lower_damage: 0.5,
    lower_speed: 18.0,
    lower_evasion: 1.0,
    // A jumping leg jumps: a short leap, up to 3 tiles every 5 turns.
    // GUESS.
    extra: &[ExtraEffect::Leap(3, 5), ExtraEffect::Swims],
    point_bonus: 0.5,
    ..BLANK
};
/// Head extra: lashes out from up to 2 tiles away.
pub static FROG_TONGUE: PartDef = PartDef {
    name: "sticky tongue",
    category: Category::Extra,
    max_hp: 1,
    ranged: Some(NaturalRanged {
        verb: "lash",
        damage: (1, 2),
        size: 1,
        kind: DamageType::Blunt,
        range: RangeDef { min: 1, max: 2, falloff: 5.0 },
        charges: 1,
        recharge: 0,
        inflict: None,
    }),
    // An attack from 2 tiles. GUESS.
    point_bonus: 0.0,
    ..BLANK
};

/// Frog: a sticky tongue on the head, two small arms with hands, two
/// jumping legs.
pub fn frog(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &FROG_HEAD,
        &FROG_TORSO,
        &[
            (&FROG_ARM, Some(&FROG_HAND), Upper),
            (&FROG_ARM, Some(&FROG_HAND), Upper),
            (&FROG_JUMPING_LEG, None, Lower),
            (&FROG_JUMPING_LEG, None, Lower),
        ],
        &[(&FROG_TONGUE, 0)],
    )
}

// ---- Goat: tier 2, size 2. Nimble; charges with curled horns. ----

pub static GOAT_HEAD: PartDef = PartDef {
    name: "goat head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 7,
    accuracy: 6.0,
    vision: 10,
    attack: sharp("bite", 1, 1, 1),
    ..BLANK
};
pub static GOAT_TORSO: PartDef = PartDef {
    name: "goat torso",
    category: Category::Structural,
    max_hp: 14,
    size: 2,
    slots: TORSO_SLOTS,
    redirect: 15,
    ..BLANK
};
pub static GOAT_LEG: PartDef = PartDef { lower_damage: 0.5, ..leg("goat nimble leg", 3, 1, 16.0, 1.25) };
pub static GOAT_HOOF: PartDef =
    PartDef { name: "goat hoof", max_hp: 2, attack: blunt("kick", 1, 3, 1), lower_eff: 0.15, ..BLANK };
/// Head extra: a charge (2+ straight steps, then a bump) hits 3 harder.
pub static CURLED_HORNS: PartDef = PartDef {
    name: "curled horns",
    category: Category::Extra,
    max_hp: 4,
    extra: &[ExtraEffect::Charge(3)],
    point_bonus: 0.5,
    ..BLANK
};

/// Goat: curled horns on the head, four nimble hoofed legs. Ranged-sim
/// balance pass (5-tile starts): weaker kick. GUESS.
pub fn goat(ids: &mut IdGen) -> Body {
    assemble(ids, &GOAT_HEAD, &GOAT_TORSO, &four_legs(&GOAT_LEG, Some(&GOAT_HOOF)), &[(&CURLED_HORNS, 0)])
}

// ---- Bull: tier 3, size 4. Kicks, and charges hard. ----

pub static BULL_HEAD: PartDef = PartDef {
    name: "bull head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 12,
    size: 2,
    accuracy: 5.0,
    vision: 8,
    ..BLANK
};
pub static BULL_TORSO: PartDef = PartDef {
    name: "bull torso",
    category: Category::Structural,
    max_hp: 34,
    size: 4,
    slots: TORSO_SLOTS,
    redirect: 25,
    ..BLANK
};
pub static BULL_LEG: PartDef = PartDef { lower_damage: 1.0, ..leg("bull leg", 7, 2, 20.0, 0.5) };
pub static BULL_HOOF: PartDef =
    PartDef { name: "bull hoof", max_hp: 4, attack: blunt("kick", 1, 2, 2), lower_eff: 0.15, ..BLANK };

/// Head extra: the bull's own horns. The minotaur's `BULL_HORNS` (charge
/// 5, knockback, -5 speed), but they also gore with every bump: a bull
/// that only kicked lost to a basic human 99% of the time (tier re-price,
/// 2026-12-21). GUESS.
pub static BULL_GORING_HORNS: PartDef = PartDef {
    size: 2,
    attack: sharp("gore", 2, 4, 2),
    point_bonus: 1.5,
    ..extra(
        "goring horns",
        5,
        1,
        &[ExtraEffect::Charge(5), ExtraEffect::ChargeKnockback, ExtraEffect::Speed(-5.0)],
        0.0,
    )
};

/// Bull: goring horns on the head, four hoofed legs. Ranged-sim balance
/// pass (5-tile starts): the charge does the work, so weaker kicks and a
/// tougher torso. GUESS.
pub fn bull(ids: &mut IdGen) -> Body {
    assemble(ids, &BULL_HEAD, &BULL_TORSO, &four_legs(&BULL_LEG, Some(&BULL_HOOF)), &[(&BULL_GORING_HORNS, 0)])
}

// ---- Group B (roster batch 2): animals with reactive extras. ----

// ---- Badger: tough and loose-skinned. Tier 2, size 2. ----

pub static BADGER_HEAD: PartDef = head("badger head", ANIMAL_HEAD_SLOTS, 5, 1, 5.0, 8, sharp("bite", 2, 4, 1));
pub static BADGER_TORSO: PartDef = torso("badger torso", 12, 2, TAILED_TORSO_SLOTS, 20);
pub static BADGER_LEG: PartDef = limb("badger leg", Lower, 4, 1, true, 1.0, (0.0, 15.0, 0.6));
/// The front claws dig: out of sight of foes the badger digs in (burrow),
/// like every other digger. GUESS.
pub static BADGER_CLAW: PartDef = PartDef {
    extra: &[ExtraEffect::Burrow],
    point_bonus: 0.5,
    ..foot("badger digging claw", 3, 1, sharp("claw", 2, 3, 1), 0.10)
};
/// The hind paws claw as hard but don't dig (so the burrow is paid for
/// twice, not four times).
pub static BADGER_HIND_PAW: PartDef = foot("badger hind paw", 3, 1, sharp("claw", 2, 3, 1), 0.10);
/// Torso extra: the first hit each turn deals 2 less. GUESS.
pub static LOOSE_SKIN: PartDef = extra("loose skin", 3, 1, &[ExtraEffect::FirstHitArmour(2)], 0.5);

/// Badger: a sturdy torso, digging claws on the front legs, loose skin.
pub fn badger(ids: &mut IdGen) -> Body {
    let front = (&BADGER_LEG, Some(&BADGER_CLAW), Lower);
    let hind = (&BADGER_LEG, Some(&BADGER_HIND_PAW), Lower);
    assemble(ids, &BADGER_HEAD, &BADGER_TORSO, &[front, front, hind, hind], &[(&LOOSE_SKIN, 1)])
}

// ---- Lizard: drops its tail to get away. Tier 1, size 1. ----

pub static LIZARD_HEAD: PartDef = head("lizard head", ANIMAL_HEAD_SLOTS, 2, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static LIZARD_TORSO: PartDef = torso("lizard torso", 4, 1, TAILED_TORSO_SLOTS, 10);
pub static LIZARD_LEG: PartDef = limb("lizard leg", Lower, 1, 1, true, 1.0, (0.0, 14.0, 0.8));
pub static LIZARD_FOOT: PartDef = foot("lizard clawed foot", 1, 1, sharp("scratch", 1, 1, 1), 0.10);
/// Torso extra: once, takes a hit on the torso and drops off; +1 evasion.
/// GUESS.
pub static DETACHABLE_TAIL: PartDef =
    extra("detachable tail", 2, 1, &[ExtraEffect::Decoy, ExtraEffect::Evasion(1.0)], 0.5);

/// Lizard: clawed feet and a detachable tail.
pub fn lizard(ids: &mut IdGen) -> Body {
    assemble(ids, &LIZARD_HEAD, &LIZARD_TORSO, &four_legs(&LIZARD_LEG, Some(&LIZARD_FOOT)), &[(&DETACHABLE_TAIL, 1)])
}

// ---- Hedgehog: spiny ball. Tier 1, size 1. ----

pub static HEDGEHOG_HEAD: PartDef = head("hedgehog head", ANIMAL_HEAD_SLOTS, 2, 1, 4.0, 6, sharp("bite", 1, 2, 1));
pub static HEDGEHOG_TORSO: PartDef = torso("hedgehog torso", 5, 1, TAILED_TORSO_SLOTS, 15);
pub static HEDGEHOG_LEG: PartDef = limb("hedgehog leg", Lower, 1, 1, false, 1.0, (0.0, 10.0, 0.4));
/// Torso extra: melee attackers take 1 sharp damage (spines are sharp
/// thorns, like quills); +1 armour after standing still. GUESS.
pub static SPINES: PartDef = extra(
    "spines",
    3,
    1,
    &[ExtraEffect::Thorns { damage: 1, sharp: true }, ExtraEffect::WhenStill(&ExtraEffect::Armour(1))],
    0.5,
);

/// Hedgehog: four short legs and spines.
pub fn hedgehog(ids: &mut IdGen) -> Body {
    assemble(ids, &HEDGEHOG_HEAD, &HEDGEHOG_TORSO, &four_legs(&HEDGEHOG_LEG, None), &[(&SPINES, 1)])
}

// ---- Porcupine: a modest bite, painful quills, hard to get at. Tier 2, size 2. ----

pub static PORCUPINE_HEAD: PartDef = head("porcupine head", ANIMAL_HEAD_SLOTS, 6, 1, 5.0, 6, sharp("bite", 2, 4, 1));
pub static PORCUPINE_TORSO: PartDef = torso("porcupine torso", 16, 2, TAILED_TORSO_SLOTS, 20);
pub static PORCUPINE_LEG: PartDef = limb("porcupine leg", Lower, 3, 1, false, 1.0, (0.0, 12.0, 0.5));
/// Torso extra: melee attackers take 2 sharp damage (it may sever), and
/// it shoots quills (3 tiles, 1-2 sharp, 3 shots, regrown in 10 turns:
/// ranged handoff, see `ranged_e::QUILL_VOLLEY`). GUESS. Point bonus 1.0
/// (was 0.5): the sim fit says thorns were underpriced (review 3). GUESS.
pub static QUILLS: PartDef = PartDef {
    ranged: Some(crate::creatures::ranged_e::QUILL_VOLLEY),
    ..extra("quills", 4, 1, &[ExtraEffect::Thorns { damage: 2, sharp: true }, ExtraEffect::Speed(-10.0)], 1.0)
};

/// Porcupine: four legs and quills. It wins by its quills: every melee
/// hit on it costs the attacker 2 sharp damage. GUESS.
pub fn porcupine(ids: &mut IdGen) -> Body {
    assemble(ids, &PORCUPINE_HEAD, &PORCUPINE_TORSO, &four_legs(&PORCUPINE_LEG, None), &[(&QUILLS, 1)])
}

// ---- Bear: big, clawed, slowly heals. Tier 3, size 4. ----

pub static BEAR_HEAD: PartDef = PartDef {
    size: 2,
    ..head(
        "bear head",
        ANIMAL_HEAD_SLOTS,
        10,
        1,
        5.0,
        8,
        Some(AttackDef { verb: "bite", damage: (3, 5), size: 2, kind: DamageType::Sharp }),
    )
};
pub static BEAR_TORSO: PartDef = torso("bear torso", 27, 4, TAILED_TORSO_SLOTS, 25);
/// Size 4 legs: low damage on purpose, since two join every bump.
pub static BEAR_LEG: PartDef = PartDef { size: 2, ..limb("bear leg", Lower, 9, 1, true, 1.0, (0.0, 18.0, 0.8)) };
pub static BEAR_PAW: PartDef = PartDef {
    size: 2,
    ..foot(
        "bear clawed paw",
        5,
        1,
        Some(AttackDef { verb: "maul", damage: (1, 3), size: 2, kind: DamageType::Sharp }),
        0.10,
    )
};
/// Torso extra: heals 1 HP every 4 turns. GUESS.
pub static FAT_STORES: PartDef =
    PartDef { size: 2, ..extra("fat stores", 4, 1, &[ExtraEffect::RegenEvery(1, 4), ExtraEffect::Speed(-5.0)], 0.5) };

/// Bear: a big torso on four legs with clawed paws, fat stores.
/// Ranged-sim balance pass (5-tile starts): weaker maul, smaller torso.
/// GUESS.
pub fn bear(ids: &mut IdGen) -> Body {
    assemble(ids, &BEAR_HEAD, &BEAR_TORSO, &four_legs(&BEAR_LEG, Some(&BEAR_PAW)), &[(&FAT_STORES, 1)])
}

// ---- Tortoise: a slow armored shell. Tier 2, size 2. ----

/// Snaps 4-7 at accuracy 6: under the tier 3 snapping turtle (5-8, size
/// 2), whose whole design is the bite. Was 5-8 at accuracy 7; the audit's
/// 3-5 left it too easy for tier 2 in the tier re-sim (97%). GUESS.
pub static TORTOISE_HEAD: PartDef = PartDef {
    slots: EXTRA_HEAD_SLOTS,
    ..head("tortoise head", ANIMAL_HEAD_SLOTS, 5, 1, 6.0, 6, sharp("snap", 4, 7, 1))
};
/// Shell: armour 2 (armoured, and its own +1 torso armour), like the
/// snapping turtle's. GUESS.
pub static TORTOISE_SHELL: PartDef = PartDef {
    slots: TORSO_SLOTS,
    armored: true,
    extra: &[ExtraEffect::TorsoArmour(1)],
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 1.0,
    ..torso("tortoise shell", 26, 2, TAILED_TORSO_SLOTS, 50)
};
pub static TORTOISE_LEG: PartDef = limb("tortoise stumpy leg", Lower, 3, 1, false, 1.0, (0.0, 6.0, 0.1));
/// Head extra: its head can't be aimed at unless it attacked last turn.
/// GUESS.
pub static RETRACTING_NECK: PartDef = extra("retracting neck", 2, 1, &[ExtraEffect::RetractingNeck], 0.0);

/// Tortoise: an armored shell on stumpy legs, a retracting neck.
pub fn tortoise(ids: &mut IdGen) -> Body {
    assemble(ids, &TORTOISE_HEAD, &TORTOISE_SHELL, &four_legs(&TORTOISE_LEG, None), &[(&RETRACTING_NECK, 0)])
}

// ---- Roster batch 2, group C: status effects and natural ranged attacks. ----

// ---- Lion: tier 3, size 3. Big claws, a mane that unsettles, a roar. ----

pub static LION_HEAD: PartDef = PartDef {
    name: "lion head",
    category: Category::Head,
    slots: TWO_EXTRA_HEAD_SLOTS,
    max_hp: 7,
    size: 2,
    accuracy: 5.0,
    vision: 10,
    attack: Some(AttackDef { verb: "bite", damage: (2, 4), size: 2, kind: DamageType::Sharp }),
    ..BLANK
};
pub static LION_TORSO: PartDef = PartDef {
    name: "lion torso",
    category: Category::Structural,
    // 16 (was 18): makes up for the roaring larynx (tier re-sim). GUESS.
    max_hp: 16,
    size: 3,
    slots: TORSO_SLOTS,
    redirect: 20,
    ..BLANK
};
pub static LION_LEG: PartDef = PartDef {
    name: "lion leg",
    category: Category::Limb,
    max_hp: 6,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 1.5,
    lower_damage: 0.0,
    lower_speed: 20.0,
    lower_evasion: 1.0,
    ..BLANK
};
pub static LION_PAW: PartDef = PartDef {
    name: "lion paw",
    max_hp: 4,
    attack: Some(AttackDef { verb: "claw", damage: (1, 4), size: 2, kind: DamageType::Sharp }),
    upper_eff: 0.15,
    lower_eff: 0.15,
    ..BLANK
};

/// Lion: a mane on the head (enemies next to it -1 accuracy, -5 speed)
/// and a roaring larynx (every 10 turns, foes within 3 tiles are
/// frightened).
pub fn lion(ids: &mut IdGen) -> Body {
    assemble(ids, &LION_HEAD, &LION_TORSO, &four_legs(&LION_LEG, Some(&LION_PAW)), &[(&MANE, 0), (&ROARING_LARYNX, 0)])
}

// ---- Toad: tier 1, size 1. Weak, but poisonous to bite. ----

pub static TOAD_HEAD: PartDef = PartDef {
    name: "toad head",
    category: Category::Head,
    slots: EXTRA_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 4.0,
    vision: 7,
    attack: sharp("bite", 1, 1, 1),
    ..BLANK
};
pub static TOAD_TORSO: PartDef = PartDef {
    name: "toad warty torso",
    category: Category::Structural,
    max_hp: 5,
    slots: TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static TOAD_ARM: PartDef = PartDef {
    name: "toad arm",
    category: Category::Limb,
    natural: Upper,
    max_hp: 1,
    slots: END_SLOT,
    upper_accuracy: 0.5,
    lower_speed: 6.0,
    lower_evasion: 0.3,
    ..BLANK
};
/// A small sticky hand: holds small things, doesn't hit.
pub static TOAD_HAND: PartDef =
    PartDef { name: "toad hand", natural: Upper, max_hp: 1, upper_eff: 0.05, grasping: true, grip: 1, ..BLANK };
/// Big hopping legs with webbed feet built in.
pub static TOAD_LEG: PartDef = PartDef {
    name: "toad leg",
    category: Category::Limb,
    max_hp: 2,
    upper_accuracy: 0.5,
    lower_speed: 15.0,
    lower_evasion: 1.0,
    extra: &[ExtraEffect::Swims],
    ..BLANK
};

/// Toad: parotoid glands on the head (whatever bites it is poisoned, 1 a
/// turn for 3 turns).
pub fn toad(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &TOAD_HEAD,
        &TOAD_TORSO,
        &[
            (&TOAD_ARM, Some(&TOAD_HAND), Upper),
            (&TOAD_ARM, Some(&TOAD_HAND), Upper),
            (&TOAD_LEG, None, Lower),
            (&TOAD_LEG, None, Lower),
        ],
        &[(&PAROTOID_GLANDS, 0)],
    )
}

// ---- Skunk: tier 2, size 1. Small bite, foul spray. ----

pub static SKUNK_HEAD: PartDef = PartDef {
    name: "skunk head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 9,
    accuracy: 7.0,
    vision: 8,
    attack: sharp("bite", 3, 6, 1),
    ..BLANK
};
pub static SKUNK_TORSO: PartDef = PartDef {
    name: "skunk torso",
    category: Category::Structural,
    // 14 (was 19): the top of the size 1 band, not above size 2 bodies.
    max_hp: 14,
    slots: TAILED_TORSO_SLOTS,
    redirect: 15,
    ..BLANK
};
pub static SKUNK_LEG: PartDef = PartDef {
    name: "skunk leg",
    category: Category::Limb,
    max_hp: 4,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 14.0,
    lower_evasion: 1.0,
    ..BLANK
};
pub static SKUNK_PAW: PartDef = PartDef { name: "skunk paw", max_hp: 2, lower_eff: 0.10, ..BLANK };

/// Skunk: a scent gland on the torso (2 tiles: -3 accuracy for 5 turns,
/// every 8 turns). Batch 3 balance pass: harder bite, tougher body.
/// Ranged-sim balance pass (5-tile starts): bite 3-5, torso 19; the
/// consistency audit brought the torso back to 14, and the tier re-sim
/// made up for it with a surer bite (accuracy 5 to 7). GUESS.
pub fn skunk(ids: &mut IdGen) -> Body {
    assemble(ids, &SKUNK_HEAD, &SKUNK_TORSO, &four_legs(&SKUNK_LEG, Some(&SKUNK_PAW)), &[(&SCENT_GLAND, 1)])
}

/// Mole (roster batch 3, group D1): built in `effects_d1`.
pub fn mole(ids: &mut IdGen) -> Body {
    crate::creatures::effects_d1::mole(ids)
}

/// Monkey torso: `effects_d1`'s monkey torso with 16 HP (was 12). The
/// tier re-price (2026-12-21) found the monkey a little weak for tier 2;
/// the shared parts stay as they are. GUESS.
pub static MONKEY_WIRY_TORSO: PartDef = torso("monkey wiry torso", 16, 2, TAILED_TORSO_SLOTS, 25);

/// Monkey (roster batch 3, group D1): `effects_d1`'s monkey (bite 1-2,
/// two arms with hands, two legs with grasping feet, a prehensile tail
/// that holds a small item) on its own wiry torso.
pub fn monkey(ids: &mut IdGen) -> Body {
    let mut b = crate::creatures::effects_d1::monkey(ids);
    let torso = b
        .parts
        .iter_mut()
        .find(|p| std::ptr::eq(p.def, &crate::creatures::effects_d1::MONKEY_TORSO))
        .expect("monkey torso");
    torso.def = &MONKEY_WIRY_TORSO;
    torso.hp = MONKEY_WIRY_TORSO.max_hp;
    b
}

/// Snake (roster batch 3, group D2): built in `serpents_d2`.
pub fn snake(ids: &mut IdGen) -> Body {
    crate::creatures::mundane_d2::snake_d2(ids)
}

/// Crow (roster batch 3, group D3): see `creatures::effects_d3`.
pub fn crow(ids: &mut IdGen) -> Body {
    crate::creatures::crow_d3(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    type Maker = fn(&mut IdGen) -> Body;

    /// Every mundane creature with its expected size class.
    fn roster() -> Vec<(&'static str, Maker, i32)> {
        vec![
            ("bat", bat, 1),
            ("eagle", eagle, 2),
            ("fox", fox, 2),
            ("horse", horse, 4),
            ("owl", owl, 2),
            ("rabbit", rabbit, 1),
            ("raccoon", raccoon, 1),
            ("squirrel", squirrel, 1),
            ("weasel", weasel, 1),
            ("wolf", wolf, 2),
            ("boar", boar, 3),
            ("deer", deer, 3),
            // A size-4 torso on small legs and head (`Body::size_class`).
            ("crocodile", crocodile, 3),
            ("elephant", elephant, 5),
            ("frog", frog, 1),
            ("goat", goat, 2),
            ("bull", bull, 4),
        ]
    }

    #[test]
    fn mundane_bodies_have_their_size_class() {
        let mut ids = IdGen::default();
        for (name, make, size) in roster() {
            assert_eq!(make(&mut ids).size_class(), size, "{name}");
        }
    }

    #[test]
    fn mundane_bodies_have_an_extra() {
        let mut ids = IdGen::default();
        for (name, make, _) in roster() {
            let b = make(&mut ids);
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{name}");
        }
    }

    #[test]
    fn mundane_bodies_are_head_rooted() {
        let mut ids = IdGen::default();
        for (name, make, _) in roster() {
            let b = make(&mut ids);
            let head = &b.parts[0];
            assert_eq!(head.category(), Category::Head, "{name}");
            assert!(b.holder_of(head.id).is_none(), "{name}: the head hangs from something");
            let torso = &b.parts[1];
            assert_eq!(torso.category(), Category::Structural, "{name}");
            assert_eq!(b.holder_of(torso.id).map(|(h, _)| h), Some(head.id), "{name}");
            for p in &b.parts[1..] {
                assert!(b.holder_of(p.id).is_some(), "{name}: {} is loose", p.name());
            }
        }
    }

    #[test]
    fn mundane_parts_sit_in_slots_of_their_category() {
        let mut ids = IdGen::default();
        for (name, make, _) in roster() {
            let b = make(&mut ids);
            for p in &b.parts {
                assert_eq!(p.slots.len(), p.slot_kinds.len(), "{name}: {}", p.name());
                for (i, c) in p.slots.iter().enumerate() {
                    if let Some(c) = c {
                        assert_eq!(Some(b.part(*c).unwrap().category()), b.slot_kind(p.id, i), "{name}: {}", p.name());
                    }
                }
                // Built bodies fit their parts' own slots: nothing had to grow.
                assert_eq!(p.slot_kinds, p.def.slots, "{name}: {} grew a slot", p.name());
            }
        }
    }

    #[test]
    fn mundane_raccoon_and_squirrel_have_hands() {
        let mut ids = IdGen::default();
        let r = raccoon(&mut ids);
        assert_eq!(r.hands().len(), 2);
        assert!(r.can_carry());
        assert_eq!(squirrel(&mut ids).hands().len(), 2);
        let b = bat(&mut ids);
        assert!(b.parts.iter().filter(|p| std::ptr::eq(p.def, &BAT_WING_ARM)).all(|p| p.pos == Upper));
    }

    /// Balance printout: `cargo test mundane_balance -- --nocapture`.
    #[test]
    fn mundane_balance_printout() {
        let mut ids = IdGen::default();
        let mut all: Vec<(&str, Maker)> =
            vec![("rat", rat), ("cat", cat), ("small dog", small_dog), ("hound", hound), ("ape", ape), ("crab", crab)];
        all.extend(roster().into_iter().map(|(n, f, _)| (n, f)));
        for (name, make) in all {
            let b = make(&mut ids);
            let hp: i32 = b.parts.iter().map(|p| p.def.max_hp).sum();
            println!(
                "{name:10} points {:5.1}  speed {:3}  evasion {:2}  size {}  hp {:3}",
                b.total_points(),
                b.speed(),
                b.evasion(),
                b.size_class(),
                hp
            );
        }
    }
}
