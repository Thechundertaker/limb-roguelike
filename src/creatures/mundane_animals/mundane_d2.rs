//! Mundane animals from roster batch 3, group D2 (serpent bodies and many
//! heads): snake. Builders and parts shared with other groups stay in
//! `creatures::serpents_d2`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::serpents_d2::*;
use crate::status::{Inflict, StatusKind::*};
use ExtraEffect::*;

// ---- Snake: tier 1, size 2. A venomous bite, no legs. ----

/// Venom: its sharp bites poison 1 for 2 turns (an effect on the head
/// itself: it counts for every head on the body, as `BiteInflict` does).
pub static SNAKE_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 2))],
    point_bonus: 0.5,
    ..head("snake head", SERPENT_HEAD_SLOTS, 3, 1, 5.0, 8, sharp("bite", 1, 3, 1))
};

pub fn snake_d2(ids: &mut IdGen) -> Body {
    assemble_heads(ids, &SNAKE_HEAD, &SNAKE_BODY, &[], &[], &[(&HEAT_PITS, 0)])
}
