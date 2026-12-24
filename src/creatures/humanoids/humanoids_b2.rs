//! Humanoids from creature batch 2's fantastic group: cyclops. Builders and
//! parts shared with other groups stay in `creatures::fantastic_b2`. Every
//! stat is a GUESS.

use crate::body::*;
use crate::creatures::fantastic_b2::*;
use crate::creatures::mutation_extras::CYCLOPS_EYE;
use crate::creatures::parts::*;
use crate::element::Element;
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Cyclops: tier 4, size 4. A one-eyed giant that hurls boulders. ----

/// The head holds its one great eye as an extra (`mutation_extras::
/// CYCLOPS_EYE`: +3 accuracy, -2 vision), so the head itself sees like a
/// human's (10) and the eye supplies the -2 (consistency audit finding 1).
/// The eye's +3 accuracy is new strength, so the head aims at +3 (was +5)
/// and the hands pound 3-6 like a troll's or yeti's (was 3-7): the sim
/// keeps it where it was in tier 4. GUESS.
pub static CYCLOPS_HEAD: PartDef =
    head("cyclops one-eyed head", B2F_HEAD_SLOTS, 14, 2, 3.0, 10, blunt("headbutt", 1, 3, 2)); // GUESS
pub static CYCLOPS_TORSO: PartDef = torso("cyclops huge torso", 24, 4, B2F_BIPED_SLOTS, 25); // GUESS
pub static CYCLOPS_ARM: PartDef = limb("cyclops big arm", Upper, 9, 3, true, 1.5, (1.0, 15.0, 1.0)); // GUESS
pub static CYCLOPS_HAND: PartDef = hand("cyclops hand", 5, 2, blunt("pound", 3, 6, 2), 0.15, 3); // GUESS
pub static CYCLOPS_LEG: PartDef = limb("cyclops leg", Lower, 9, 3, true, 1.0, (0.0, 26.0, 1.0)); // GUESS
pub static CYCLOPS_FOOT: PartDef = foot("cyclops foot", 5, 2, blunt("stomp", 1, 3, 2), 0.15); // GUESS
/// Torso extra: cyclops. Boulder hurl: 5 tiles, 4-8 blunt, knocks the
/// target back 1 tile, every 6 turns. GUESS. While it recharges, the
/// cyclops picks up a floor rock (`items::ROCK`) to have it ready at once
/// (`Game::fetch_rock`, src/game/natural_rules.rs).
/// Point bonus 0.5 (was 1.0): knockback and the rock refill; the formula prices the shot.
/// Earth (a thrown rock); the hurl stays blunt + earth.
pub static BOULDER_HURL: PartDef = PartDef {
    element: Some(Element::Earth),
    ..b2f_shooter("boulder hurl", 4, b2f_shot("hurl", (4, 8), 3, DamageType::Blunt, 5, 6, None), &[Knockback(1)], 0.5)
};

pub fn cyclops(ids: &mut IdGen) -> Body {
    let arm = (&CYCLOPS_ARM, Some(&CYCLOPS_HAND), Upper);
    let leg = (&CYCLOPS_LEG, Some(&CYCLOPS_FOOT), Lower);
    assemble_heads(
        ids,
        &CYCLOPS_HEAD,
        &CYCLOPS_TORSO,
        &[],
        &[arm, arm, leg, leg],
        &[(&CYCLOPS_EYE, 0), (&BOULDER_HURL, 1)],
    )
}
