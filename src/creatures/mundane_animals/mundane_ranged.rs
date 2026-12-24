//! Mundane animals from the natural ranged batch (enemy AI and ranged
//! handoff, section 6): spitting cobra and llama. Builders and parts shared
//! with other groups stay in `creatures::ranged_e`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::ranged_e::*;
use crate::creatures::serpents_d2::COBRA_HOOD;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};

/// A serpent body: only the (empty) head slot, as in `serpents_d2`.
const SERPENT_BODY_SLOTS_E: &[Category] = &[H];
/// Four legs, no extra (the llama's is on its head).
const FOUR_LEG_SLOTS_E: &[Category] = &[H, L, L, L, L];

// ---- Spitting cobra: tier 2, size 2. Blinds from range, then bites. ----

/// Venom: its sharp bites poison 2 for 3 turns (was 1). The head holds
/// its fangs and its hood. Bite 3-5 (was 4-7, harder than the tier 4
/// basilisk's and naga's: consistency audit finding 35); the stronger
/// venom keeps it where it was in tier 2. GUESS.
pub static COBRA_HEAD: PartDef = PartDef {
    extra: &[ExtraEffect::BiteInflict(Inflict::new(Poison, 2, 3))],
    point_bonus: 1.5,
    ..head("spitting cobra head", &[S, X, X], 10, 1, 6.0, 8, hit("bite", 3, 5, 1, DamageType::Sharp))
};
/// A serpent body: it slithers (+30 speed, +2 evasion). GUESS.
pub static COBRA_BODY: PartDef = PartDef {
    lower_speed: 50.0,
    lower_evasion: 2.0,
    point_bonus: 0.5,
    ..torso("spitting cobra body", 32, 2, SERPENT_BODY_SLOTS_E, 20)
};
/// Head extra: spitting cobra. Venom in the eyes: 3 tiles, -3 accuracy
/// for 4 turns, every 6 turns. GUESS.
pub static SPITTING_FANGS: PartDef = shooter_e(
    "spitting fangs",
    1,
    shot_e("spit", (0, 0), 1, DamageType::Blunt, 3, 1, 6, Some(Inflict::new(AccuracyDown, 3, 4))),
    &[],
);

/// Spitting cobra: a venomous head on a serpent body, spitting fangs and
/// a cobra hood (the naga's: enemies within 2 tiles -2 accuracy) on the
/// head (consistency audit finding 13).
pub fn spitting_cobra(ids: &mut IdGen) -> Body {
    body_e(ids, &COBRA_HEAD, &COBRA_BODY, &[], &[(&SPITTING_FANGS, 0), (&COBRA_HOOD, 0)])
}

// ---- Llama: tier 1, size 3. Spits, then kicks a little. ----

pub static LLAMA_HEAD: PartDef = head("llama head", HEAD_SLOTS_E, 5, 2, 5.0, 10, None);
pub static LLAMA_TORSO: PartDef = torso("llama torso", 12, 3, FOUR_LEG_SLOTS_E, 20);
pub static LLAMA_LEG: PartDef = leg("llama leg", 3, 1, 16.0, 0.75);
pub static LLAMA_HOOF: PartDef = PartDef {
    name: "llama hoof",
    max_hp: 2,
    attack: hit("kick", 1, 2, 1, DamageType::Blunt),
    lower_eff: 0.10,
    ..BLANK
};
/// Head extra: llama. A mouthful of cud in the face: 3 tiles, -2 accuracy
/// for 3 turns, every 6 turns. GUESS.
pub static CUD_POUCH: PartDef = shooter_e(
    "cud pouch",
    1,
    shot_e("spit", (0, 0), 1, DamageType::Blunt, 3, 1, 6, Some(Inflict::new(AccuracyDown, 2, 3))),
    &[],
);

/// Llama: four hoofed legs, a cud pouch on the head.
pub fn llama(ids: &mut IdGen) -> Body {
    let legs = [(&LLAMA_LEG, Some(&LLAMA_HOOF)); 4];
    body_e(ids, &LLAMA_HEAD, &LLAMA_TORSO, &legs, &[(&CUD_POUCH, 0)])
}
