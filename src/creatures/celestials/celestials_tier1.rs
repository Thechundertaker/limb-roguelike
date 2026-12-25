//! Celestials, tier 1: aitvaras, cloud lamb, cupid, fallen star, lac bird,
//! moon rabbit, moon toad, olive dove, putto, ratatoskr, stray halo, sunbeam,
//! wind chime and zephyr.
//! Every number is a GUESS, tuned in the bump sim to its tier's band.

use super::celestials_shared::*;
use crate::body::*;
use crate::creatures::fantastic_b2::{b2f_shooter, b2f_shot};
use crate::creatures::parts::*;
use crate::creatures::points::ONCE_PER_BODY_BONUS;
use crate::creatures::{LONG_EARS, SMALL_FEATHERED_WINGS};
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

/// Two legs and one extra, a bird's wings or tail.
const BIRD_SLOTS: &[Category] = &[H, L, L, X];

/// Where an extra grows: the root (a head) or the torso.
const HEAD: usize = 0;
const TORSO: usize = 1;

/// A bird: two legs with feet, then its extras.
fn bird(
    ids: &mut IdGen,
    head: &'static PartDef,
    torso: &'static PartDef,
    leg: &'static PartDef,
    foot: &'static PartDef,
    extras: &[(&'static PartDef, usize)],
) -> Body {
    assemble(ids, head, torso, &[(leg, Some(foot), Lower); 2], extras)
}

/// A light or a wisp of air: a head with no torso, and extras on it.
fn bodiless(ids: &mut IdGen, core: &'static PartDef, extras: &[&'static PartDef]) -> Body {
    let mut spec = vec![(core, None, Lower)];
    spec.extend(extras.iter().map(|x| (*x, Some(0), Lower)));
    build(ids, &spec)
}

// ---- Aitvaras: tier 1, size 1, neutral, fire. A rooster with a tail of sparks. ----

pub static AITVARAS_HEAD: PartDef =
    head("aitvaras crested head", ANIMAL_HEAD_SLOTS, 3, 1, 5.0, 8, sharp("peck", 1, 2, 1));
pub static AITVARAS_TORSO: PartDef = torso("aitvaras torso", 5, 1, BIRD_SLOTS, 15);
pub static AITVARAS_LEG: PartDef = leg("aitvaras leg", 2, 1, 14.0, 0.6);
pub static AITVARAS_SPUR: PartDef = foot("aitvaras spurred foot", 1, 1, sharp("scratch", 1, 2, 1), 0.10);
/// Torso extra: a trail of sparks. A quarter of the blows that land on it
/// set the attacker burning; it runs as a fire does, +10 speed. GUESS.
pub static AITVARAS_TAIL: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra("aitvaras fiery tail", 2, 1, &[OnStruck(Inflict::new(Burning, 1, 2).with_chance(25)), Speed(10.0)], 0.5)
};

/// Aitvaras: spurred feet and a fiery tail.
pub fn aitvaras(ids: &mut IdGen) -> Body {
    bird(ids, &AITVARAS_HEAD, &AITVARAS_TORSO, &AITVARAS_LEG, &AITVARAS_SPUR, &[(&AITVARAS_TAIL, TORSO)])
}

// ---- Cloud lamb: tier 1, size 2, prey, water. A lamb of cloud. ----

pub static CLOUD_LAMB_HEAD: PartDef = head("cloud lamb head", ANIMAL_HEAD_SLOTS, 3, 1, 4.0, 8, blunt("butt", 1, 2, 1));
pub static CLOUD_LAMB_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("cloud lamb torso", 6, 2, TAILED_TORSO_SLOTS, 20) };
pub static CLOUD_LAMB_LEG: PartDef = leg("cloud lamb short leg", 2, 1, 10.0, 0.4);
pub static CLOUD_LAMB_HOOF: PartDef = foot("cloud lamb hoof", 1, 1, blunt("kick", 1, 1, 1), 0.10);
/// Torso extra: a fleece of cloud. The first hit each turn sinks into it (2
/// less damage), and it is a shame to strike: 15% of attackers hesitate.
/// GUESS.
pub static CLOUD_FLEECE: PartDef = extra("cloud lamb fleece", 2, 1, &[FirstHitArmour(2), Hesitate(15)], 1.5);

/// Cloud lamb: four short legs and a fleece of cloud.
pub fn cloud_lamb(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CLOUD_LAMB_HEAD,
        &CLOUD_LAMB_TORSO,
        &four_legs(&CLOUD_LAMB_LEG, Some(&CLOUD_LAMB_HOOF)),
        &[(&CLOUD_FLEECE, TORSO)],
    )
}

// ---- Putto: tier 1, size 1, prey. A chubby winged infant that sings. ----

pub static PUTTO_HEAD: PartDef =
    smart_head("putto curly head", EXTRA_HEAD_SLOTS, 3, 1, 5.0, 8, SMART_INTELLIGENCE, None);
pub static PUTTO_TORSO: PartDef = torso("putto chubby torso", 6, 1, TAILED_TORSO_SLOTS, 15);
/// The dimpled limbs of a putto, and a cupid's too.
pub static PUTTO_ARM: PartDef = limb("putto arm", Upper, 2, 1, true, 1.0, (0.0, 8.0, 0.2));
pub static PUTTO_HAND: PartDef = hand("putto small fist", 1, 1, blunt("punch", 1, 2, 1), 0.10, 1);
pub static PUTTO_LEG: PartDef = leg("putto leg", 2, 1, 10.0, 0.5);
pub static PUTTO_FOOT: PartDef = foot("putto foot", 1, 1, None, 0.05);

/// Putto: small wings and a singing throat.
pub fn putto(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PUTTO_HEAD,
        &PUTTO_TORSO,
        &biped(&PUTTO_ARM, Some(&PUTTO_HAND), &PUTTO_LEG, Some(&PUTTO_FOOT)),
        &[(&SINGING_THROAT, HEAD), (&SMALL_FEATHERED_WINGS, TORSO)],
    )
}

// ---- Cupid: tier 1, size 1, neutral. A winged child with a tiny bow. ----

pub static CUPID_HEAD: PartDef = smart_head("cupid head", ANIMAL_HEAD_SLOTS, 3, 1, 5.0, 10, SMART_INTELLIGENCE, None);
pub static CUPID_TORSO: PartDef = torso("cupid torso", 5, 1, &[H, L, L, L, L, X, X], 15);
/// Torso extra: a tiny bow. Its love dart flies 4 tiles for 1-2 and leaves
/// the target dreamy (-2 accuracy, 3 turns), every 4 turns. GUESS.
pub static CUPID_BOW: PartDef = b2f_shooter(
    "cupid bow",
    2,
    b2f_shot("shoot", (1, 2), 1, DamageType::Sharp, 4, 4, Some(Inflict::new(AccuracyDown, 2, 3))),
    &[],
    0.0,
);

/// Cupid: small wings and a tiny bow.
pub fn cupid(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CUPID_HEAD,
        &CUPID_TORSO,
        &biped(&PUTTO_ARM, Some(&PUTTO_HAND), &PUTTO_LEG, Some(&PUTTO_FOOT)),
        &[(&SMALL_FEATHERED_WINGS, TORSO), (&CUPID_BOW, TORSO)],
    )
}

// ---- Fallen star: tier 1, size 1, neutral, fire. A glowing lump that drifts. ----

/// The whole star: a glowing lump, no torso and no legs. It has no blood to
/// lose or poison.
pub static FALLEN_STAR_LUMP: PartDef = PartDef {
    element: Some(Element::Fire),
    extra: &[PoisonProof, BleedProof],
    point_bonus: 0.5,
    ..head("fallen star lump", &[X], 5, 1, 4.0, 8, hit("singe", 1, 2, 1, DamageType::Elemental))
};
/// Extra: its glow. Half of those that touch it catch fire, and it is seen
/// from 3 more tiles away. GUESS.
pub static FALLEN_STAR_GLOW: PartDef = PartDef {
    element: Some(Element::Fire),
    ..extra("fallen star glow", 3, 1, &[OnStruck(Inflict::new(Burning, 1, 2).with_chance(50)), Conspicuous(3)], 0.5)
};

/// Fallen star: a lump and its glow.
pub fn fallen_star(ids: &mut IdGen) -> Body {
    bodiless(ids, &FALLEN_STAR_LUMP, &[&FALLEN_STAR_GLOW])
}

// ---- Lac bird: tier 1, size 1, prey, metal. The bird of the bronze drums. ----

pub static LAC_BIRD_HEAD: PartDef =
    head("lac bird long-billed head", EXTRA_HEAD_SLOTS, 3, 1, 5.0, 8, sharp("peck", 1, 3, 1));
pub static LAC_BIRD_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("lac bird bronze torso", 5, 1, BIRD_SLOTS, 15) };
pub static LAC_BIRD_LEG: PartDef = leg("lac bird stilt leg", 2, 1, 10.0, 0.5);
pub static LAC_BIRD_FOOT: PartDef = foot("lac bird foot", 1, 1, None, 0.05);

/// Lac bird: a long bill, a singing throat, small wings.
pub fn lac_bird(ids: &mut IdGen) -> Body {
    let extras = [(&SINGING_THROAT, HEAD), (&SMALL_FEATHERED_WINGS, TORSO)];
    bird(ids, &LAC_BIRD_HEAD, &LAC_BIRD_TORSO, &LAC_BIRD_LEG, &LAC_BIRD_FOOT, &extras)
}

// ---- Moon rabbit: tier 1, size 1, prey, wood. It pounds the elixir of life. ----

pub static MOON_RABBIT_HEAD: PartDef =
    head("moon rabbit head", EXTRA_HEAD_SLOTS, 2, 1, 5.0, 10, sharp("nibble", 1, 1, 1));
pub static MOON_RABBIT_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("moon rabbit torso", 4, 1, TAILED_TORSO_SLOTS, 10) };
pub static MOON_RABBIT_FORELEG: PartDef = limb("moon rabbit foreleg", Upper, 1, 1, true, 1.0, (0.0, 10.0, 0.5));
/// Both forepaws hold the pestle. GUESS.
pub static MOON_RABBIT_PESTLE: PartDef = hand("moon rabbit pestle paw", 1, 1, blunt("pound", 1, 2, 1), 0.10, 1);
/// Long hind legs: a hop of up to 3 tiles every 5 turns. GUESS.
pub static MOON_RABBIT_HIND_LEG: PartDef =
    PartDef { extra: &[Leap(3, 5)], point_bonus: ONCE_PER_BODY_BONUS, ..leg("moon rabbit hind leg", 1, 1, 15.0, 0.8) };
pub static MOON_RABBIT_FOOT: PartDef = foot("moon rabbit foot", 1, 1, blunt("kick", 1, 2, 1), 0.10);
/// Torso extra: the elixir it pounds, which mends its friends. GUESS.
pub static MOON_RABBIT_ELIXIR: PartDef = extra("moon rabbit elixir", 2, 1, &[Mending], MENDING_BONUS);

/// Moon rabbit: long ears, pestle paws, hopping hind legs, the elixir.
pub fn moon_rabbit(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &MOON_RABBIT_HEAD,
        &MOON_RABBIT_TORSO,
        &biped(&MOON_RABBIT_FORELEG, Some(&MOON_RABBIT_PESTLE), &MOON_RABBIT_HIND_LEG, Some(&MOON_RABBIT_FOOT)),
        &[(&LONG_EARS, HEAD), (&MOON_RABBIT_ELIXIR, TORSO)],
    )
}

// ---- Moon toad: tier 1, size 1, neutral, water. A toad on three legs. ----

pub static MOON_TOAD_HEAD: PartDef = head("moon toad head", EXTRA_HEAD_SLOTS, 3, 1, 5.0, 8, blunt("butt", 1, 1, 1));
pub static MOON_TOAD_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("moon toad warty torso", 6, 1, &[H, L, L, L], 15) };
pub static MOON_TOAD_LEG: PartDef = leg("moon toad leg", 2, 1, 9.0, 0.3);
pub static MOON_TOAD_FOOT: PartDef = foot("moon toad webbed foot", 1, 1, blunt("slap", 1, 1, 1), 0.10);
/// The odd third leg: it leaps up to 3 tiles every 5 turns, and swims. GUESS.
pub static MOON_TOAD_ODD_LEG: PartDef = PartDef {
    extra: &[Leap(3, 5), Swims],
    point_bonus: ONCE_PER_BODY_BONUS,
    ..leg("moon toad odd leg", 3, 1, 16.0, 0.8)
};
/// Head extra: a tongue that reaches 2 tiles. GUESS.
pub static MOON_TOAD_TONGUE: PartDef =
    b2f_shooter("moon toad tongue", 1, b2f_shot("lash", (1, 2), 1, DamageType::Blunt, 2, 0, None), &[], 0.0);

/// Moon toad: two forelegs, one odd hind leg, a long tongue.
pub fn moon_toad(ids: &mut IdGen) -> Body {
    let foreleg = (&MOON_TOAD_LEG, Some(&MOON_TOAD_FOOT), Lower);
    assemble(
        ids,
        &MOON_TOAD_HEAD,
        &MOON_TOAD_TORSO,
        &[foreleg, foreleg, (&MOON_TOAD_ODD_LEG, Some(&MOON_TOAD_FOOT), Lower)],
        &[(&MOON_TOAD_TONGUE, HEAD)],
    )
}

// ---- Olive dove: tier 1, size 1, prey, wood. The dove that found land. ----

pub static OLIVE_DOVE_HEAD: PartDef = head("olive dove head", EXTRA_HEAD_SLOTS, 2, 1, 4.0, 10, sharp("peck", 1, 1, 1));
pub static OLIVE_DOVE_TORSO: PartDef = torso("olive dove torso", 4, 1, BIRD_SLOTS, 10);
pub static OLIVE_DOVE_LEG: PartDef = leg("olive dove leg", 1, 1, 8.0, 0.4);
pub static OLIVE_DOVE_FOOT: PartDef = foot("olive dove foot", 1, 1, sharp("scratch", 1, 1, 1), 0.05);
/// Head extra: the leafy twig in its beak, +1 HP every 3 turns. Wood. GUESS.
pub static OLIVE_TWIG: PartDef =
    PartDef { element: Some(Element::Wood), ..extra("olive dove twig", 1, 1, &[RegenEvery(1, 3)], 0.5) };
/// Torso extra: white wings, +2 evasion. GUESS.
pub static OLIVE_DOVE_WINGS: PartDef = extra("olive dove white wings", 2, 1, &[Evasion(2.0), Flies(2)], 0.0);

/// Olive dove: white wings and a leafy twig.
pub fn olive_dove(ids: &mut IdGen) -> Body {
    let extras = [(&OLIVE_TWIG, HEAD), (&OLIVE_DOVE_WINGS, TORSO)];
    bird(ids, &OLIVE_DOVE_HEAD, &OLIVE_DOVE_TORSO, &OLIVE_DOVE_LEG, &OLIVE_DOVE_FOOT, &extras)
}

// ---- Ratatoskr: tier 1, size 1, neutral, wood. The world tree's gossip. ----

pub static RATATOSKR_HEAD: PartDef = head("ratatoskr head", EXTRA_HEAD_SLOTS, 3, 1, 5.0, 10, sharp("bite", 1, 2, 1));
pub static RATATOSKR_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("ratatoskr torso", 5, 1, TAILED_TORSO_SLOTS, 10) };
pub static RATATOSKR_LEG: PartDef = leg("ratatoskr leg", 1, 1, 13.0, 0.7);
pub static RATATOSKR_PAW: PartDef = foot("ratatoskr paw", 1, 1, sharp("scratch", 1, 1, 1), 0.10);
/// Head extra: insults without end. Enemies within 2 tiles have 1 less
/// accuracy. GUESS.
pub static RATATOSKR_TONGUE: PartDef =
    extra("ratatoskr gossiping tongue", 1, 1, &[Aura(2, Inflict::new(AccuracyDown, 1, 1))], 0.0);
/// Torso extra: a bushy tail, +3 evasion against size 1 attackers. GUESS.
pub static RATATOSKR_TAIL: PartDef = extra("ratatoskr bushy tail", 2, 1, &[SmallEvasion(3.0)], 0.0);

/// Ratatoskr: a gossiping tongue and a bushy tail.
pub fn ratatoskr(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &RATATOSKR_HEAD,
        &RATATOSKR_TORSO,
        &four_legs(&RATATOSKR_LEG, Some(&RATATOSKR_PAW)),
        &[(&RATATOSKR_TONGUE, HEAD), (&RATATOSKR_TAIL, TORSO)],
    )
}

// ---- Stray halo: tier 1, size 1, neutral, metal. A halo with nobody under it. ----

/// The light inside the ring: it steers, and spins the ring's sharp edge into
/// whoever is near.
pub static STRAY_HALO_LIGHT: PartDef = PartDef {
    element: Some(Element::Metal),
    ..head("stray halo light", &[X, X], 5, 1, 5.0, 8, sharp("slice", 1, 3, 1))
};
/// Extra: nobody is there. Hollow; an empty thing spins fast, +15 speed.
/// GUESS.
pub static STRAY_HALO_HOLLOW: PartDef = extra("stray halo hollow", 2, 1, &[Hollow, Speed(15.0)], 1.0);

/// Stray halo: a light, its halo and nothing else.
pub fn stray_halo(ids: &mut IdGen) -> Body {
    bodiless(ids, &STRAY_HALO_LIGHT, &[&HALO, &STRAY_HALO_HOLLOW])
}

// ---- Sunbeam: tier 1, size 1, neutral, fire. A drifting shaft of light. ----

/// The whole beam. Its touch is warmth and nothing else.
pub static SUNBEAM_SHAFT: PartDef = PartDef {
    element: Some(Element::Fire),
    ..head("sunbeam shaft", &[X, X], 4, 1, 5.0, 10, hit("sear", 1, 2, 1, DamageType::Elemental))
};
/// Extra: a flash that blinds one target 3 tiles off for 2 turns, every 5
/// turns. GUESS.
pub static SUNBEAM_FLASH: PartDef = PartDef {
    element: Some(Element::Fire),
    ..b2f_shooter(
        "sunbeam flash",
        1,
        b2f_shot("glare", (0, 0), 1, DamageType::Elemental, 3, 5, Some(Inflict::new(Blinded, 2, 2))),
        &[],
        0.0,
    )
};
/// Extra: light, and nothing in it. Hollow, and hits on it do 1 more. GUESS.
pub static SUNBEAM_HOLLOW: PartDef = extra("sunbeam hollow", 2, 1, &[Hollow, PoisonProof, BleedProof, Fragile(1)], 0.5);

/// Sunbeam: a shaft of light that flashes.
pub fn sunbeam(ids: &mut IdGen) -> Body {
    bodiless(ids, &SUNBEAM_SHAFT, &[&SUNBEAM_FLASH, &SUNBEAM_HOLLOW])
}

// ---- Wind chime: tier 1, size 1, prey, metal. Tubes that ring when struck. ----

pub static WIND_CHIME_CROWN: PartDef = head("wind chime crown", ANIMAL_HEAD_SLOTS, 3, 1, 4.0, 8, None);
pub static WIND_CHIME_FRAME: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("wind chime frame", 5, 1, &[H, L, L, L, X], 15) };
/// Three of its tubes swing like limbs. GUESS.
pub static WIND_CHIME_TUBE: PartDef = PartDef {
    attack: blunt("clang", 1, 2, 1),
    point_bonus: 0.5,
    ..limb("wind chime tube", Upper, 2, 1, false, 1.0, (0.0, 8.0, 0.2))
};
/// Torso extra: the tongue in the middle. The first blow it takes sets every tube
/// clanging, which slows everyone next to it by 20 for 2 turns. Bronze has
/// no blood. GUESS.
pub static WIND_CHIME_TONGUE: PartDef =
    extra("wind chime tongue", 2, 1, &[ScreamWhenHit(Inflict::new(Slow, 20, 2)), PoisonProof, BleedProof], 0.5);

/// Wind chime: a frame, three swinging tubes and a tongue.
pub fn wind_chime(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WIND_CHIME_CROWN,
        &WIND_CHIME_FRAME,
        &[(&WIND_CHIME_TUBE, None, Upper); 3],
        &[(&WIND_CHIME_TONGUE, TORSO)],
    )
}

// ---- Zephyr: tier 1, size 1, neutral, lightning. The small west wind. ----

/// The whole wind. Each of its gusts pushes the target back 1 tile. GUESS.
pub static ZEPHYR_GUST: PartDef = PartDef {
    element: Some(Element::Lightning),
    affinity_only: true,
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..head("zephyr gust", &[X], 4, 1, 5.0, 8, blunt("buffet", 1, 2, 1))
};
/// Extra: a west wind's haste. +25 speed; it blows over water and chasms; it
/// is so frail that hits on it do 1 more. GUESS.
pub static ZEPHYR_HASTE: PartDef = extra("zephyr haste", 1, 1, &[Speed(25.0), Flies(1), Fragile(1)], 0.5);

/// Zephyr: a gust and its haste.
pub fn zephyr(ids: &mut IdGen) -> Body {
    bodiless(ids, &ZEPHYR_GUST, &[&ZEPHYR_HASTE])
}
