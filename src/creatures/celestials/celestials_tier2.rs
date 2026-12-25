//! Celestials, tier 2: angel, apocalypse locust, aralez, hamsa, huma,
//! kalavinka, light elf, peri, pleiad, sun crow, sun dog, swinging censer,
//! temple bell, tennin, turul and vidyadhara.
//! Every number is a GUESS, tuned in the bump sim to its tier's band.

use super::celestials_shared::*;
use crate::body::*;
use crate::creatures::mundane::{WOLF_LEG, WOLF_PAW};
use crate::creatures::parts::*;
use crate::creatures::points::ONCE_PER_BODY_BONUS;
use crate::creatures::FEATHERED_WINGS;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

/// A head holding the torso, and one with an extra or two.
const PLAIN_HEAD: &[Category] = &[S];
const HEAD_ONE_EXTRA: &[Category] = &[S, X];
const HEAD_TWO_EXTRAS: &[Category] = &[S, X, X];
/// Four limbs and one extra or two (the torso's head slot is the neck).
const FOUR_LIMBS_ONE_EXTRA: &[Category] = &[H, L, L, L, L, X];
const FOUR_LIMBS_TWO_EXTRAS: &[Category] = &[H, L, L, L, L, X, X];
/// Two legs and one extra or two.
const BIRD_ONE_EXTRA: &[Category] = &[H, L, L, X];
const BIRD_TWO_EXTRAS: &[Category] = &[H, L, L, X, X];

/// Which body part an extra grows on, for `assemble`.
const HEAD: usize = 0;
const TORSO: usize = 1;

/// The limbs of the man-sized celestials.
fn angel_limbs() -> [LimbSpec; 4] {
    biped(&ANGEL_ARM, Some(&ANGEL_HAND), &ANGEL_LEG, Some(&ANGEL_FOOT))
}

/// Two bird legs with their feet.
fn bird_legs(leg: &'static PartDef, foot: &'static PartDef) -> [LimbSpec; 2] {
    [(leg, Some(foot), Lower); 2]
}

// ---- Angel: tier 2, size 3, neutral. ----

pub static ANGEL_HEAD: PartDef =
    smart_head("angel head", HEAD_ONE_EXTRA, 6, 2, 4.5, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 2));
pub static ANGEL_TORSO: PartDef = torso("angel robed torso", 14, 3, FOUR_LIMBS_ONE_EXTRA, 20);

/// Torso extra: slower than other feathered wings, since with their speed and
/// evasion a halo and a spear beat the human too often. GUESS.
pub static ANGEL_WINGS: PartDef = extra("angel wings", 4, 2, &[Speed(5.0), Flies(3)], 0.0);

/// Angel: a halo and wings; it spawns holding a spear.
pub fn angel(ids: &mut IdGen) -> Body {
    assemble(ids, &ANGEL_HEAD, &ANGEL_TORSO, &angel_limbs(), &[(&HALO, HEAD), (&ANGEL_WINGS, TORSO)])
}

// ---- Apocalypse locust: tier 2, size 2, predator, fire. ----

/// A human face with a lion's teeth. GUESS.
pub static APOCALYPSE_LOCUST_HEAD: PartDef =
    head("apocalypse locust head", PLAIN_HEAD, 6, 1, 5.0, 8, sharp("bite", 4, 6, 1));
/// A breastplate like iron: every hit on it deals 1 less. Fire. GUESS.
pub static APOCALYPSE_LOCUST_TORSO: PartDef = PartDef {
    element: Some(Element::Fire),
    armored: true,
    point_bonus: 0.5,
    ..torso("apocalypse locust torso", 18, 2, &[H, L, L, L, L, L, L, X], 20)
};
pub static APOCALYPSE_LOCUST_LEG: PartDef = bare_leg("apocalypse locust leg", 2, 1, 14.0, 0.5);
/// Hopping legs: a 2-tile leap every 3 turns. GUESS.
pub static APOCALYPSE_LOCUST_HOPPING_LEG: PartDef =
    PartDef { extra: &[Leap(2, 3)], point_bonus: 0.5, ..bare_leg("apocalypse locust hopping leg", 2, 1, 16.0, 0.8) };
/// Torso extra: the tail of a scorpion, which poisons 1 a turn for 3 turns.
/// GUESS.
pub static APOCALYPSE_LOCUST_TAIL: PartDef = PartDef {
    attack: sharp("sting", 2, 4, 1),
    ..extra("apocalypse locust tail", 3, 1, &[StrikeInflict(Inflict::new(Poison, 1, 3))], 0.5)
};

/// Apocalypse locust: four legs and two that hop, a stinging tail.
pub fn apocalypse_locust(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &APOCALYPSE_LOCUST_HEAD,
        &APOCALYPSE_LOCUST_TORSO,
        &[(&APOCALYPSE_LOCUST_LEG, 4), (&APOCALYPSE_LOCUST_HOPPING_LEG, 2)],
        &[],
        &[(&APOCALYPSE_LOCUST_TAIL, TORSO)],
    )
}

// ---- Aralez: tier 2, size 2, neutral. ----

pub static ARALEZ_HEAD: PartDef = head("aralez head", HEAD_ONE_EXTRA, 7, 1, 5.0, 10, sharp("bite", 2, 4, 1));
pub static ARALEZ_TORSO: PartDef = torso("aralez torso", 20, 2, FOUR_LIMBS_ONE_EXTRA, 20);
/// Head extra: it licks the wounds of the fallen (mending). GUESS.
pub static ARALEZ_TONGUE: PartDef = extra("aralez licking tongue", 2, 1, &[Mending], MENDING_BONUS);

/// Lighter legs than a wolf's: it flies more than it runs. GUESS.
pub static ARALEZ_LEG: PartDef = leg("aralez leg", 3, 1, 20.0, 0.8);
pub static ARALEZ_PAW: PartDef = foot("aralez paw", 2, 1, None, 0.10);

/// Aralez: a dog with a mending tongue and feathered wings.
pub fn aralez(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ARALEZ_HEAD,
        &ARALEZ_TORSO,
        &four_legs(&ARALEZ_LEG, Some(&ARALEZ_PAW)),
        &[(&ARALEZ_TONGUE, HEAD), (&FEATHERED_WINGS, TORSO)],
    )
}

// ---- Hamsa: tier 2, size 2, prey, water. ----

pub static HAMSA_HEAD: PartDef = head("hamsa head", HEAD_ONE_EXTRA, 7, 1, 5.0, 9, sharp("peck", 2, 4, 1));
pub static HAMSA_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("hamsa torso", 20, 2, BIRD_ONE_EXTRA, 20) };
pub static HAMSA_LEG: PartDef = leg("hamsa leg", 3, 1, 20.0, 0.8);
/// A webbed foot, for swimming. GUESS.
pub static HAMSA_FOOT: PartDef = PartDef { extra: &[Swims], ..foot("hamsa webbed foot", 2, 1, None, 0.10) };
/// Head extra: a bill that strains milk from water, so no poison gets
/// through it and what is left mends. GUESS.
pub static HAMSA_BILL: PartDef =
    extra("hamsa straining bill", 2, 1, &[Mending, PoisonProof], MENDING_BONUS + ONCE_PER_BODY_BONUS);
/// Torso extra: a swan's wings, whose buffet knocks back 1 tile. GUESS.
pub static HAMSA_WINGS: PartDef = PartDef {
    attack: blunt("buffet", 1, 2, 2),
    ..extra("hamsa wings", 4, 2, &[Knockback(1), Speed(10.0), Flies(3)], 1.0)
};

/// Hamsa: a straining bill, buffeting wings, webbed feet.
pub fn hamsa(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &HAMSA_HEAD,
        &HAMSA_TORSO,
        &bird_legs(&HAMSA_LEG, &HAMSA_FOOT),
        &[(&HAMSA_BILL, HEAD), (&HAMSA_WINGS, TORSO)],
    )
}

// ---- Huma: tier 2, size 2, prey. ----

pub static HUMA_HEAD: PartDef = head("huma head", PLAIN_HEAD, 9, 1, 5.0, 11, sharp("peck", 4, 7, 1));
pub static HUMA_TORSO: PartDef = torso("huma torso", 24, 2, BIRD_TWO_EXTRAS, 20);
/// Tiny legs: it never lands. GUESS.
pub static HUMA_LEG: PartDef = leg("huma leg", 2, 1, 16.0, 0.8);
pub static HUMA_FOOT: PartDef = foot("huma foot", 2, 1, sharp("scratch", 1, 2, 1), 0.10);
/// Torso extra: wings that never rest, +25 speed and +2 evasion. GUESS.
pub static HUMA_WINGS: PartDef = extra("huma wings", 4, 2, &[Speed(25.0), Evasion(2.0), Flies(4)], 1.5);
/// Torso extra: whoever would strike the bird of fortune may think better
/// of it (15%). GUESS.
pub static HUMA_PLUMAGE: PartDef = extra("huma royal plumage", 3, 1, &[Hesitate(15)], ONCE_PER_BODY_BONUS);

/// Huma: tireless wings and a royal plumage.
pub fn huma(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &HUMA_HEAD,
        &HUMA_TORSO,
        &bird_legs(&HUMA_LEG, &HUMA_FOOT),
        &[(&HUMA_WINGS, TORSO), (&HUMA_PLUMAGE, TORSO)],
    )
}

// ---- Kalavinka: tier 2, size 2, neutral. ----

/// A human head on a songbird. GUESS.
pub static KALAVINKA_HEAD: PartDef =
    smart_head("kalavinka head", HEAD_TWO_EXTRAS, 8, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 4, 6, 1));
pub static KALAVINKA_TORSO: PartDef = torso("kalavinka torso", 26, 2, BIRD_ONE_EXTRA, 20);
pub static KALAVINKA_LEG: PartDef = leg("kalavinka leg", 3, 1, 20.0, 0.8);
pub static KALAVINKA_TALON: PartDef = foot("kalavinka talon", 2, 1, sharp("scratch", 2, 3, 1), 0.10);
/// Head extra: a song of the pure land, which lulls one target to sleep for
/// a turn, 4 tiles, every 8 turns. GUESS.
pub static KALAVINKA_LULLABY: PartDef = PartDef {
    ranged: Some(NaturalRanged {
        verb: "sing",
        damage: (0, 0),
        size: 1,
        kind: DamageType::Blunt,
        range: RangeDef { min: 1, max: 4, falloff: 4.0 },
        charges: 1,
        recharge: 8,
        inflict: Some(Inflict::new(Sleep, 1, 1)),
    }),
    ..extra("kalavinka lullaby", 2, 1, &[], 0.0)
};

/// Kalavinka: a singer's throat, a lullaby, feathered wings.
pub fn kalavinka(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &KALAVINKA_HEAD,
        &KALAVINKA_TORSO,
        &bird_legs(&KALAVINKA_LEG, &KALAVINKA_TALON),
        &[(&SINGING_THROAT, HEAD), (&KALAVINKA_LULLABY, HEAD), (&FEATHERED_WINGS, TORSO)],
    )
}

// ---- Light elf: tier 2, size 3, neutral. ----

pub static LIGHT_ELF_HEAD: PartDef =
    smart_head("light elf head", HEAD_ONE_EXTRA, 7, 2, 5.0, 11, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 2));
pub static LIGHT_ELF_TORSO: PartDef = torso("light elf torso", 22, 3, FOUR_LIMBS_ONE_EXTRA, 20);
/// Head extra: a face too bright to look at from up close: enemies next to
/// it are blinded. GUESS.
pub static LIGHT_ELF_GLARE: PartDef = extra("light elf glare", 2, 1, &[Aura(1, Inflict::new(Blinded, 2, 1))], 0.0);
/// Torso extra: a slender elf's grace, +1 evasion. GUESS.
pub static LIGHT_ELF_GRACE: PartDef = extra("light elf grace", 3, 1, &[Evasion(1.0)], 0.0);

/// Light elf: a blinding glare and grace; it spawns holding a short sword.
pub fn light_elf(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &LIGHT_ELF_HEAD,
        &LIGHT_ELF_TORSO,
        &angel_limbs(),
        &[(&LIGHT_ELF_GLARE, HEAD), (&LIGHT_ELF_GRACE, TORSO)],
    )
}

// ---- Peri: tier 2, size 2, neutral, wood. ----

pub static PERI_HEAD: PartDef =
    smart_head("peri head", PLAIN_HEAD, 8, 1, 5.0, 10, SMART_INTELLIGENCE, sharp("bite", 3, 5, 1));
pub static PERI_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("peri torso", 24, 2, FOUR_LIMBS_TWO_EXTRAS, 20) };
pub static PERI_ARM: PartDef = limb("peri arm", Upper, 4, 1, true, 1.0, (0.0, 8.0, 0.2));
pub static PERI_HAND: PartDef = hand("peri hand", 3, 1, blunt("slap", 2, 3, 1), 0.10, 1);
pub static PERI_LEG: PartDef = leg("peri leg", 4, 1, 18.0, 1.0);
pub static PERI_FOOT: PartDef = foot("peri foot", 2, 1, blunt("kick", 1, 2, 1), 0.10);
/// Torso extra: the perfume it lives on, breathed at a target 3 tiles off:
/// 1 less damage a hit for 3 turns, every 5 turns. GUESS.
pub static PERI_PERFUME: PartDef = PartDef {
    ranged: Some(NaturalRanged {
        verb: "exhale",
        damage: (0, 0),
        size: 1,
        kind: DamageType::Blunt,
        range: RangeDef { min: 1, max: 3, falloff: 4.0 },
        charges: 1,
        recharge: 5,
        inflict: Some(Inflict::new(Weakened, 1, 3)),
    }),
    ..extra("peri perfume", 2, 1, &[], 0.0)
};
/// Torso extra: gauzy wings of a spirit, +2 evasion. GUESS.
pub static PERI_WINGS: PartDef = extra("peri wings", 2, 1, &[Evasion(2.0), Flies(2)], 0.0);

/// Peri: a weakening perfume and light wings.
pub fn peri(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PERI_HEAD,
        &PERI_TORSO,
        &biped(&PERI_ARM, Some(&PERI_HAND), &PERI_LEG, Some(&PERI_FOOT)),
        &[(&PERI_PERFUME, TORSO), (&PERI_WINGS, TORSO)],
    )
}

// ---- Pleiad: tier 2, size 3, prey, water. ----

pub static PLEIAD_HEAD: PartDef =
    smart_head("pleiad head", HEAD_ONE_EXTRA, 9, 2, 5.0, 11, SMART_INTELLIGENCE, blunt("headbutt", 3, 4, 2));
/// Water. GUESS.
pub static PLEIAD_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("pleiad torso", 30, 3, FOUR_LIMBS_ONE_EXTRA, 20) };
/// Torso extra: a bolt of cold starlight, 4 tiles, 1-3 water, every 3 turns;
/// it may freeze (35%). GUESS.
pub static PLEIAD_STARLIGHT: PartDef = PartDef {
    ranged: Some(NaturalRanged {
        verb: "frostbolt",
        damage: (1, 3),
        size: 1,
        kind: DamageType::Elemental,
        range: RangeDef { min: 1, max: 4, falloff: 4.0 },
        charges: 1,
        recharge: 3,
        inflict: Some(Inflict::new(Freezing, 1, 3).with_chance(35)),
    }),
    element: Some(Element::Water),
    ..extra("pleiad starlight", 2, 1, &[], 0.0)
};

/// Pleiad: a singer's throat and cold starlight.
pub fn pleiad(ids: &mut IdGen) -> Body {
    assemble(ids, &PLEIAD_HEAD, &PLEIAD_TORSO, &angel_limbs(), &[(&SINGING_THROAT, HEAD), (&PLEIAD_STARLIGHT, TORSO)])
}

// ---- Sun crow: tier 2, size 2, neutral, fire. ----

pub static SUN_CROW_HEAD: PartDef = head("sun crow head", PLAIN_HEAD, 7, 1, 5.0, 10, sharp("peck", 3, 5, 1));
/// Three legs. Fire. GUESS.
pub static SUN_CROW_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("sun crow torso", 18, 2, &[H, L, L, L, X], 20) };
pub static SUN_CROW_LEG: PartDef = leg("sun crow leg", 3, 1, 20.0, 1.0);
/// A hot talon that may burn (25%). Fire. GUESS.
pub static SUN_CROW_TALON: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(25))],
    ..foot("sun crow talon", 2, 1, sharp("rake", 1, 3, 1), 0.10)
};

/// Sun crow: three legs with burning talons, feathered wings.
pub fn sun_crow(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SUN_CROW_HEAD,
        &SUN_CROW_TORSO,
        &[(&SUN_CROW_LEG, Some(&SUN_CROW_TALON), Lower); 3],
        &[(&FEATHERED_WINGS, TORSO)],
    )
}

// ---- Sun dog: tier 2, size 2, predator, fire. ----

pub static SUN_DOG_HEAD: PartDef = head("sun dog head", PLAIN_HEAD, 6, 1, 5.0, 10, sharp("bite", 2, 4, 1));
/// Fire. GUESS.
pub static SUN_DOG_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("sun dog torso", 10, 2, FOUR_LIMBS_TWO_EXTRAS, 20) };
/// Torso extra: a false sun at its flank. Once, a hit on the torso lands on
/// it instead and puts it out (decoy). GUESS.
pub static MOCK_SUN: PartDef = extra("mock sun", 2, 1, &[Decoy], 0.5);

/// Sun dog: a hound on wolf's legs between two mock suns.
pub fn sun_dog(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &SUN_DOG_HEAD,
        &SUN_DOG_TORSO,
        &four_legs(&WOLF_LEG, Some(&WOLF_PAW)),
        &[(&MOCK_SUN, TORSO), (&MOCK_SUN, TORSO)],
    )
}

// ---- Swinging censer: tier 2, size 2, neutral, fire. ----

/// The pierced lid it peers through. GUESS.
pub static CENSER_LID: PartDef = head("censer lid", PLAIN_HEAD, 12, 1, 5.0, 7, blunt("butt", 3, 5, 1));
/// A brass bowl of coals. Fire. GUESS.
pub static CENSER_BOWL: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("censer bowl", 26, 2, &[H, L, L, L, X, X], 20) };
/// One of the chains it hangs and walks by. GUESS.
pub static CENSER_CHAIN: PartDef = bare_leg("censer chain", 3, 1, 16.0, 0.6);
/// Torso extra: a loose chain that swings at every tile round it. GUESS.
pub static CENSER_SWING: PartDef =
    PartDef { attack: blunt("swing", 4, 7, 2), ..extra("censer swinging chain", 4, 2, &[Sweep], 1.5) };
/// Torso extra: incense smoke, -2 accuracy to enemies within 1 tile. GUESS.
pub static CENSER_SMOKE: PartDef = extra("censer smoke", 3, 1, &[Aura(1, Inflict::new(AccuracyDown, 2, 1))], 0.0);

/// Swinging censer: a bowl on three chains, a fourth to swing, and smoke.
pub fn swinging_censer(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CENSER_LID,
        &CENSER_BOWL,
        &[(&CENSER_CHAIN, None, Lower); 3],
        &[(&CENSER_SWING, TORSO), (&CENSER_SMOKE, TORSO)],
    )
}

// ---- Temple bell: tier 2, size 2, neutral, metal. ----

/// The dragon-headed loop it hangs from, which butts. GUESS.
pub static TEMPLE_BELL_CROWN: PartDef = head("temple bell crown", PLAIN_HEAD, 9, 1, 5.0, 7, blunt("clang", 5, 7, 1));
/// Thick bronze: every hit on it deals 2 less. Metal. GUESS.
pub static TEMPLE_BELL_BODY: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[TorsoArmour(2)],
    point_bonus: 1.0,
    ..torso("temple bell body", 20, 2, FOUR_LIMBS_ONE_EXTRA, 30)
};
/// Stubs, far too short for it. GUESS.
pub static TEMPLE_BELL_LEG: PartDef = leg("temple bell stub leg", 3, 1, 9.0, 0.1);
pub static TEMPLE_BELL_FOOT: PartDef = foot("temple bell stub foot", 2, 1, None, 0.05);
/// Torso extra: every 8 turns it tolls, and enemies within 2 tiles may be
/// stunned for a turn (25%). GUESS.
pub static TEMPLE_BELL_TOLL: PartDef =
    extra("temple bell toll", 3, 1, &[Burst(2, 8, Inflict::new(Stun, 0, 1).with_chance(25))], 0.0);

/// Temple bell: a bronze body on four stub feet, and its toll.
pub fn temple_bell(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &TEMPLE_BELL_CROWN,
        &TEMPLE_BELL_BODY,
        &four_legs(&TEMPLE_BELL_LEG, Some(&TEMPLE_BELL_FOOT)),
        &[(&TEMPLE_BELL_TOLL, TORSO)],
    )
}

// ---- Tennin: tier 2, size 3, prey, water. ----

pub static TENNIN_HEAD: PartDef =
    smart_head("tennin head", PLAIN_HEAD, 8, 2, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 3, 4, 2));
/// Water. GUESS.
pub static TENNIN_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("tennin torso", 26, 3, FOUR_LIMBS_ONE_EXTRA, 20) };
/// Torso extra: her only way to fly, and +2 evasion while she has it. GUESS.
pub static TENNIN_ROBE: PartDef = extra("tennin feather robe", 3, 2, &[Evasion(2.0), Flies(3)], 0.0);

/// Tennin: a feather robe.
pub fn tennin(ids: &mut IdGen) -> Body {
    assemble(ids, &TENNIN_HEAD, &TENNIN_TORSO, &angel_limbs(), &[(&TENNIN_ROBE, TORSO)])
}

// ---- Turul: tier 2, size 2, predator, metal. ----

pub static TURUL_HEAD: PartDef = head("turul head", PLAIN_HEAD, 8, 1, 6.0, 12, sharp("peck", 4, 6, 1));
/// Metal. GUESS.
pub static TURUL_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("turul torso", 18, 2, BIRD_TWO_EXTRAS, 20) };
pub static TURUL_LEG: PartDef = leg("turul leg", 3, 1, 22.0, 1.2);
pub static TURUL_TALON: PartDef = foot("turul talon", 2, 1, sharp("rake", 2, 3, 1), 0.10);
/// Torso extra: it dives on its prey, 3 harder after 2 straight steps, and
/// the first hit bleeds. Metal. GUESS.
pub static TURUL_DIVE: PartDef = PartDef {
    element: Some(Element::Metal),
    ..extra("turul dive", 2, 1, &[Charge(3), ChargeInflict(Inflict::new(Bleed, 1, 3))], 0.5)
};

/// Turul: feathered wings and a bleeding dive.
pub fn turul(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &TURUL_HEAD,
        &TURUL_TORSO,
        &bird_legs(&TURUL_LEG, &TURUL_TALON),
        &[(&FEATHERED_WINGS, TORSO), (&TURUL_DIVE, TORSO)],
    )
}

// ---- Vidyadhara: tier 2, size 3, neutral. ----

pub static VIDYADHARA_HEAD: PartDef =
    smart_head("vidyadhara head", PLAIN_HEAD, 7, 2, 5.0, 10, SMART_INTELLIGENCE, blunt("headbutt", 1, 2, 2));
pub static VIDYADHARA_TORSO: PartDef = torso("vidyadhara torso", 24, 3, FOUR_LIMBS_ONE_EXTRA, 20);
/// A blade arm under a charm: all its owner's attacks deal 20% more. GUESS.
pub static VIDYADHARA_ARM: PartDef = PartDef {
    extra: &[Damage(0.2)],
    point_bonus: 1.0,
    ..limb("vidyadhara charmed arm", Upper, 5, 2, true, 1.5, (0.0, 8.0, 0.2))
};
/// Torso extra: a spell that carries it through the sky, wingless. GUESS.
pub static VIDYADHARA_SPELL: PartDef = extra("vidyadhara sky spell", 2, 1, &[Flies(3)], 0.0);

/// Vidyadhara: a charmed arm and a plain one, and a spell of flight; it
/// spawns holding a short sword.
pub fn vidyadhara(ids: &mut IdGen) -> Body {
    let mut limbs = angel_limbs();
    limbs[0].0 = &VIDYADHARA_ARM;
    assemble(ids, &VIDYADHARA_HEAD, &VIDYADHARA_TORSO, &limbs, &[(&VIDYADHARA_SPELL, TORSO)])
}
