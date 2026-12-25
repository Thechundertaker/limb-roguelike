//! Mythic beasts, creature batch 4 (groups to 75, Chig 2026-12-21): the
//! cait sith, pooka, gamayun, bai ze and Fenrir. All five are tier 3
//! intelligence (a head of intelligence 12), so they only come alone or
//! as guardians (`mutate::natural_tier3`) and use the tier 3 behaviours:
//! called shots at your weak spot, retreat to heal, rally, picking their
//! fights (src/game/tier3_ai.rs).
//!
//! No new rules: the pooka wears the rakshasa's disguise (`Shapeshifter`,
//! src/game/tier3.rs; its giveaway limb is its own horse leg), the
//! gamayun sings the witch's hex (`Hex`, src/game/hex_and_swell.rs), the rest
//! are existing extras and statuses.
//!
//! Bodies are head-rooted like batch 3's (`parts::assemble`). Size 4-5 bodies
//! keep their limb damage low. Every number is a GUESS, tuned with
//! `SIM_ONLY=... cargo test --release sim_only -- --ignored --nocapture`.

use crate::body::*;
use crate::creatures::mundane::HORSE_LEG;
use crate::creatures::parts::*;
use crate::creatures::FEATHERED_WINGS;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::Lower;

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// Tier 3 intelligence: every head here is a sage's (12, like the
/// dragon's).
const BE4_SAGE: f32 = DRAGON_INTELLIGENCE;

/// `N` copies of one lower limb.
fn be4_legs<const N: usize>(leg: &'static PartDef, end: &'static PartDef) -> [LimbSpec; N] {
    [(leg, Some(end), Lower); N]
}

/// A head holding the torso.
const BE4_HEAD: &[Category] = &[S];
/// A head holding the torso and one extra.
const BE4_HEAD_X: &[Category] = &[S, X];
/// Four legs and one extra.
const BE4_FOUR_X: &[Category] = &[H, L, L, L, L, X];
/// Four legs and two extras.
const BE4_FOUR_XX: &[Category] = &[H, L, L, L, L, X, X];
/// Two legs and two extras (wings and one more).
const BE4_BIRD_XX: &[Category] = &[H, L, L, X, X];

// ==== Tier 2 ====

// ---- Cait sith: tier 2, size 2, predator, Water. Steals souls. ----

/// A fairy cat's head. GUESS.
pub static CAIT_SITH_HEAD: PartDef =
    smart_head("cait sith head", BE4_HEAD_X, 7, 1, 5.0, 10, BE4_SAGE, sharp("bite", 2, 3, 1));
/// Water: a black cat of the night and the dead. GUESS.
pub static CAIT_SITH_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("cait sith torso", 20, 2, BE4_FOUR_XX, 20) };
pub static CAIT_SITH_LEG: PartDef = limb("cait sith leg", Lower, 3, 1, true, 1.0, (0.0, 18.0, 1.0));
pub static CAIT_SITH_PAW: PartDef = limb_end("cait sith paw", 2, 1, sharp("claw", 1, 2, 1), (0.05, 0.10));
/// Head extra: it breathes in souls, healing 1 a sharp hit, and its
/// stare may frighten whatever stands next to it. GUESS.
pub static SOUL_BREATH: PartDef =
    extra("soul breath", 2, 1, &[Lifesteal(1), Aura(1, Inflict::new(Frightened, 15, 1))], 0.5);
/// Torso extra: the white star on its black breast, +1 evasion (priced
/// like the fan tail). GUESS.
pub static WHITE_STAR: PartDef = extra("white breast star", 2, 1, &[Evasion(1.0)], 0.0);

/// Cait sith: a soul-stealing fairy cat.
pub fn cait_sith(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CAIT_SITH_HEAD,
        &CAIT_SITH_TORSO,
        &be4_legs::<4>(&CAIT_SITH_LEG, &CAIT_SITH_PAW),
        &[(&SOUL_BREATH, 0), (&WHITE_STAR, 1)],
    )
}

// ==== Tier 3 ====

// ---- Pooka: tier 3, size 3, neutral, Water. A shape-shifting horse. ----

pub static POOKA_HEAD: PartDef = smart_head("pooka head", BE4_HEAD, 10, 2, 5.0, 10, BE4_SAGE, sharp("bite", 2, 3, 2));
/// Water: a black horse of rivers and bogs. GUESS.
pub static POOKA_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("pooka torso", 20, 3, BE4_FOUR_XX, 25) };
pub static POOKA_HOOF: PartDef = limb_end("pooka hoof", 4, 2, blunt("kick", 1, 1, 2), (0.0, 0.15));
/// Torso extra: spawns disguised as the floor's weakest creature, one
/// leg its own horse leg (the rakshasa's rule). Priced like the
/// rakshasa's skin. GUESS.
pub static POOKA_GLAMOUR: PartDef = extra("pooka glamour", 3, 1, &[Shapeshifter], 1.0);
/// Torso extra: the wild ride it takes you on: a charge hits 2 harder
/// and knocks the target back. GUESS.
pub static WILD_GALLOP: PartDef = extra("wild gallop", 3, 1, &[Charge(2), ChargeKnockback], 1.0);

/// Pooka: a disguised black horse that charges.
pub fn pooka(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &POOKA_HEAD,
        &POOKA_TORSO,
        &be4_legs::<4>(&HORSE_LEG, &POOKA_HOOF),
        &[(&POOKA_GLAMOUR, 1), (&WILD_GALLOP, 1)],
    )
}

// ---- Gamayun: tier 3, size 2, neutral, Wood. The prophet bird. ----

/// A woman's head with sharp teeth. GUESS.
pub static GAMAYUN_HEAD: PartDef =
    smart_head("gamayun head", BE4_HEAD_X, 17, 1, 5.0, 12, BE4_SAGE, sharp("bite", 2, 4, 1));
/// Wood: a bird of the eastern paradise forest. GUESS.
pub static GAMAYUN_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("gamayun torso", 34, 2, BE4_BIRD_XX, 20) };
pub static GAMAYUN_LEG: PartDef = limb("gamayun leg", Lower, 4, 1, true, 1.0, (0.0, 18.0, 1.2));
/// Talons that find the weak spot: the target may be Exposed (every
/// hit deals 1 more) for 2 turns. GUESS.
pub static GAMAYUN_TALON: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Exposed, 1, 2).with_chance(30))],
    point_bonus: 0.5,
    ..limb_end("gamayun talon", 2, 1, sharp("rake", 3, 5, 1), (0.10, 0.15))
};
/// Hex range in tiles. GUESS.
pub const BE4_SONG_RANGE: i32 = 4;
/// Head extra: a prophecy sung at the target, 4 tiles, 2 songs regrown
/// 6 turns after the last; each puts one random ill (the witch's hex)
/// on it and the log names it. Wood (Rotting is Wood's). GUESS.
pub static PROPHET_SONG: PartDef = PartDef {
    ranged: Some(NaturalRanged {
        verb: "sing",
        damage: (1, 2),
        size: 1,
        kind: DamageType::Elemental,
        range: RangeDef { min: 1, max: BE4_SONG_RANGE, falloff: 5.0 },
        charges: 2,
        recharge: 6,
        inflict: None,
    }),
    element: Some(Element::Wood),
    ..extra("prophet song", 2, 1, &[Hex(BE4_SONG_RANGE)], 0.5)
};

/// Torso extra: omen plumage that shows it where you will be: +2
/// accuracy on every attack (priced like compound eyes). GUESS.
pub static OMEN_PLUMAGE: PartDef = extra("omen plumage", 3, 1, &[Accuracy(2.0)], 0.0);

/// Gamayun: a woman-headed bird that sings doom and rakes weak spots.
pub fn gamayun(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GAMAYUN_HEAD,
        &GAMAYUN_TORSO,
        &be4_legs::<2>(&GAMAYUN_LEG, &GAMAYUN_TALON),
        &[(&PROPHET_SONG, 0), (&FEATHERED_WINGS, 1), (&OMEN_PLUMAGE, 1)],
    )
}

// ==== Tier 4 ====

// ---- Bai ze: tier 4, size 4, neutral, Earth. Knows every monster. ----

pub static BAI_ZE_HEAD: PartDef =
    smart_head("bai ze head", BE4_HEAD_X, 16, 2, 5.0, 12, BE4_SAGE, sharp("bite", 2, 4, 2));
/// Earth: it met the Yellow Emperor. GUESS.
pub static BAI_ZE_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("bai ze torso", 40, 4, BE4_FOUR_X, 25) };
pub static BAI_ZE_LEG: PartDef = leg("bai ze leg", 7, 2, 16.0, 0.4);
/// Very low limb damage (a size 4 body bumps with every leg). GUESS.
pub static BAI_ZE_HOOF: PartDef = limb_end("bai ze hoof", 4, 2, blunt("kick", 1, 1, 2), (0.0, 0.15));
/// Head extra: horns that gore with every bump. GUESS.
pub static BAI_ZE_HORNS: PartDef = PartDef { attack: sharp("gore", 2, 3, 2), ..extra("bai ze horns", 4, 1, &[], 0.5) };
/// Torso extra: eyes along its flanks that name every monster's
/// weakness: enemies within 2 tiles are Exposed (every hit deals 1
/// more), and it sees 2 tiles further. GUESS.
pub static FLANK_EYES: PartDef = extra("flank eyes", 5, 1, &[Aura(2, Inflict::new(Exposed, 1, 1)), Vision(2)], 0.0);

/// Bai ze: a horned beast with eyes along its flanks.
pub fn bai_ze(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &BAI_ZE_HEAD,
        &BAI_ZE_TORSO,
        &be4_legs::<4>(&BAI_ZE_LEG, &BAI_ZE_HOOF),
        &[(&BAI_ZE_HORNS, 0), (&FLANK_EYES, 1)],
    )
}

// ==== Tier 5 ====

// ---- Fenrir: tier 5, size 5, predator, Metal. The bound wolf. ----

/// A huge bite that holds on and crushes through 2 armour. GUESS.
pub static FENRIR_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }, BoneCrusher(2)],
    point_bonus: 0.5,
    ..smart_head("fenrir head", BE4_HEAD_X, 22, 3, 6.0, 12, BE4_SAGE, sharp("bite", 4, 6, 3))
};
/// Metal: bound by iron fate. GUESS.
pub static FENRIR_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("fenrir torso", 40, 5, BE4_FOUR_X, 25) };
pub static FENRIR_LEG: PartDef = limb("fenrir leg", Lower, 12, 3, true, 1.0, (0.0, 20.0, 0.5));
/// Low limb damage (a size 5 body bumps with every leg). GUESS.
pub static FENRIR_PAW: PartDef = limb_end("fenrir paw", 5, 2, sharp("claw", 1, 1, 2), (0.10, 0.15));
/// Head extra: fangs whose bites may bleed (Metal: Bleed is Metal's).
/// GUESS.
pub static FENRIR_FANGS: PartDef = PartDef {
    element: Some(Element::Metal),
    ..extra("fenrir fangs", 4, 1, &[BiteInflict(Inflict::new(Bleed, 2, 3).with_chance(25))], 0.0)
};
/// Torso extra: the broken chain Gleipnir that bound it: +10 speed, and below half
/// health its fated fury adds 30% to every attack. GUESS.
pub static GLEIPNIR_CHAIN: PartDef = extra("gleipnir chain", 8, 2, &[Speed(10.0), WhenHurt(50, &Damage(0.3))], 1.0);

/// Fenrir: a giant wolf with a crushing, grabbing bite.
pub fn fenrir(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &FENRIR_HEAD,
        &FENRIR_TORSO,
        &be4_legs::<4>(&FENRIR_LEG, &FENRIR_PAW),
        &[(&FENRIR_FANGS, 0), (&GLEIPNIR_CHAIN, 1)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Species;
    use crate::test_util::{bare_arena, spawn};

    const BE4_SPECIES: [Species; 5] =
        [Species::CaitSith, Species::Pooka, Species::Gamayun, Species::BaiZe, Species::Fenrir];

    #[test]
    fn be4_species_are_tier_3_minds_with_an_extra() {
        let mut ids = IdGen::default();
        for s in BE4_SPECIES {
            let b = s.body(&mut ids);
            assert_eq!(b.intelligence_tier(), 3, "{}", s.name());
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}", s.name());
            assert_eq!(s.bold(), b.size_class() == 5, "{}", s.name());
        }
    }

    /// The disguise's giveaway limb is the shapeshifter's own: a horse
    /// leg on the pooka, still the tiger leg on the rakshasa.
    #[test]
    fn a_disguise_shows_the_shapeshifters_own_leg() {
        for (s, leg) in
            [(Species::Pooka, &HORSE_LEG), (Species::Rakshasa, &crate::creatures::humanoids_t3::RAKSHASA_LEG)]
        {
            let mut g = bare_arena(1, (20, 7));
            let i = spawn(&mut g, s, (30, 7));
            assert!(g.actors[i].disguised(), "{}", s.name());
            let shown = g.actors[i].shown_body();
            assert!(shown.parts.iter().any(|p| std::ptr::eq(p.def, leg)), "{}", s.name());
        }
    }
}
