//! Undead from the first fantastic batch (roster draft 2026-12-15): ghoul.
//! Builders and parts shared with other groups stay in
//! `creatures::fantastic`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::fantastic::*;
use crate::creatures::parts::*;
use LimbPos::{Lower, Upper};

// ---- Ghoul: feeds on what it tears off. Tier 3, size 2. ----

pub static GHOUL_HEAD: PartDef =
    head("ghoul head", ANIMAL_HEAD_SLOTS, 8, 1, 5.0, 9, hit("bite", 2, 4, 1, DamageType::Sharp));
pub static GHOUL_TORSO: PartDef = torso("ghoul gaunt torso", 20, 2, TAILED_TORSO_SLOTS, 15);
pub static GHOUL_ARM: PartDef = limb("ghoul arm", Upper, 6, 2, true, 2.0, (0.0, 12.0, 1.0));
pub static GHOUL_CLAW: PartDef = hand("ghoul grasping claw", 4, 1, hit("claw", 2, 4, 2, DamageType::Sharp), 0.10, 2);
pub static GHOUL_LEG: PartDef = limb("ghoul leg", Lower, 6, 2, false, 1.0, (0.0, 22.0, 1.5));

/// Ghoul: grasping claws, two legs, a carrion gut. Batch 3 balance pass:
/// head 6 to 8 HP. 5-tile sim pass: bite back to 2-4, claws 2-5 to 2-4.
/// GUESS.
pub fn ghoul(ids: &mut IdGen) -> Body {
    humanoid(ids, &GHOUL_HEAD, &GHOUL_TORSO, (&GHOUL_ARM, &GHOUL_CLAW), (&GHOUL_LEG, None), &[(&CARRION_GUT, 1)])
}
