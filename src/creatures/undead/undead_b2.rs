//! Undead from creature batch 2's fantastic group: zombie, skeleton and
//! wendigo. Builders and parts shared with other groups stay in
//! `creatures::fantastic_b2`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::fantastic_b2::*;
use crate::creatures::parts::*;
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

/// Two arms, two legs, two extras.
const B2F_BIPED_TWO_X_SLOTS: &[Category] = &[H, L, L, L, L, X, X];

// ---- Zombie: tier 1, size 2. Slow, and grafts what it finds. ----

/// Wood (rot), for its affinity only: its bite stays plain.
pub static ZOMBIE_HEAD: PartDef = PartDef {
    element: Some(Element::Wood),
    affinity_only: true,
    ..head("rotting zombie head", B2F_BARE_HEAD_SLOTS, 4, 2, 3.0, 7, sharp("bite", 1, 2, 1))
}; // GUESS
/// Wood (rot).
pub static ZOMBIE_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("rotting zombie torso", 8, 2, B2F_BIPED_SLOTS, 20) }; // GUESS
pub static ZOMBIE_ARM: PartDef = limb("rotting zombie arm", Upper, 3, 2, true, 1.0, (0.5, 5.0, 0.3)); // GUESS
pub static ZOMBIE_HAND: PartDef = hand("rotting zombie hand", 2, 1, sharp("claw", 1, 2, 1), 0.05, 1); // GUESS: a claw is sharp (audit finding 41)
pub static ZOMBIE_LEG: PartDef = limb("rotting zombie leg", Lower, 3, 2, true, 0.5, (0.5, 6.0, 0.3)); // GUESS: speed 70
pub static ZOMBIE_FOOT: PartDef = foot("rotting zombie foot", 2, 1, blunt("kick", 1, 1, 1), 0.05); // GUESS

pub fn zombie(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &ZOMBIE_HEAD,
        &ZOMBIE_TORSO,
        &[],
        &[
            (&ZOMBIE_ARM, Some(&ZOMBIE_HAND), Upper),
            (&ZOMBIE_ARM, Some(&ZOMBIE_HAND), Upper),
            (&ZOMBIE_LEG, Some(&ZOMBIE_FOOT), Lower),
            (&ZOMBIE_LEG, Some(&ZOMBIE_FOOT), Lower),
        ],
        &[(&HUNGRY_STITCHES, 1)],
    )
}

// ---- Skeleton: tier 2, size 2. Bloodless; its bones crawl back. ----

pub static SKELETON_SKULL: PartDef = head("skeleton skull", B2F_BARE_HEAD_SLOTS, 12, 2, 5.0, 8, sharp("bite", 2, 3, 1)); // GUESS
pub static SKELETON_RIBCAGE: PartDef = torso("skeleton ribcage", 10, 2, B2F_BIPED_TWO_X_SLOTS, 20); // GUESS
pub static SKELETON_ARM: PartDef = limb("skeleton arm", Upper, 4, 2, true, 1.5, (1.0, 12.0, 1.0)); // GUESS
pub static SKELETON_HAND: PartDef = hand("skeleton bony hand", 3, 2, sharp("claw", 2, 5, 2), 0.10, 2); // GUESS
pub static SKELETON_LEG: PartDef = limb("skeleton leg", Lower, 5, 2, true, 1.0, (1.0, 24.0, 1.5)); // GUESS
pub static SKELETON_FOOT: PartDef = foot("skeleton bony foot", 3, 1, blunt("kick", 1, 3, 2), 0.15); // GUESS
/// Torso extra: skeleton. Its own cut parts crawl back and reattach after
/// 5 turns unless taken or mulched (new rule, `BoneKnit`).
pub static KNITTING_MARROW: PartDef = extra("knitting marrow", 2, 1, &[BoneKnit { turns: 5, heads_only: false }], 1.0);
/// Torso extra: skeleton. No blood: immune to poison and bleed (new rule).
pub static BLOODLESS_BONES: PartDef = extra("bloodless bones", 2, 1, &[PoisonProof, BleedProof], 0.5);

pub fn skeleton(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &SKELETON_SKULL,
        &SKELETON_RIBCAGE,
        &[],
        &[
            (&SKELETON_ARM, Some(&SKELETON_HAND), Upper),
            (&SKELETON_ARM, Some(&SKELETON_HAND), Upper),
            (&SKELETON_LEG, Some(&SKELETON_FOOT), Lower),
            (&SKELETON_LEG, Some(&SKELETON_FOOT), Lower),
        ],
        &[(&KNITTING_MARROW, 1), (&BLOODLESS_BONES, 1)],
    )
}

// ---- Wendigo: tier 4, size 4. Fast, gaunt and always hungry. ----

/// Plain "skull": its antlers are their own part and can come off
/// (consistency audit finding 44). Its howl is the fear it is known for:
/// every 10 turns, everything hostile within 3 tiles has 25% a turn to
/// flee a step, for 2 turns (finding 45). GUESS.
pub static WENDIGO_SKULL: PartDef = PartDef {
    extra: &[Burst(3, 10, Inflict::new(Frightened, 25, 2))],
    point_bonus: 0.5,
    ..head("wendigo skull", B2F_HEAD_SLOTS, 8, 2, 6.0, 10, sharp("bite", 2, 4, 2))
}; // GUESS
/// Water (winter cold). Two extra slots: its hunger and its frost heart.
pub static WENDIGO_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("wendigo gaunt torso", 18, 4, B2F_BIPED_TWO_X_SLOTS, 20) }; // GUESS
pub static WENDIGO_ARM: PartDef = limb("wendigo long arm", Upper, 7, 2, true, 2.0, (0.5, 15.0, 1.0)); // GUESS
pub static WENDIGO_CLAW: PartDef = hand("wendigo clawed hand", 4, 2, sharp("rake", 2, 3, 2), 0.10, 2); // GUESS
pub static WENDIGO_LEG: PartDef = limb("wendigo leg", Lower, 7, 2, true, 1.0, (0.0, 36.0, 1.25)); // GUESS: speed 120
pub static WENDIGO_FOOT: PartDef = foot("wendigo foot", 4, 1, blunt("kick", 1, 2, 1), 0.20); // GUESS
/// Head extra: wendigo. A charge (2+ straight steps, then a bump) adds 3
/// damage. GUESS.
pub static WENDIGO_ANTLERS: PartDef = extra("wendigo antlers", 4, 1, &[Charge(3)], 0.5);
/// Torso extra: wendigo. Heals 3 per kill or part torn off a foe (the
/// carrion gut's `Feed`). GUESS: the list's "+10 speed for 10 turns after
/// eating" has no rule yet.
pub static ENDLESS_HUNGER: PartDef = extra("endless hunger", 3, 1, &[Feed(3)], 1.0);
/// Torso extra: wendigo. A heart of winter (Water 1, Chig F14): its bites
/// have a 50% chance to leave the target freezing (power 1, 3 turns).
/// GUESS: 3 HP, no point bonus (the formula prices the status).
pub static FROST_HEART: PartDef = PartDef {
    element: Some(Element::Water),
    ..extra("frost heart", 3, 1, &[BiteInflict(Inflict::new(Freezing, 1, 3).with_chance(50))], 0.0)
};

pub fn wendigo(ids: &mut IdGen) -> Body {
    let arm = (&WENDIGO_ARM, Some(&WENDIGO_CLAW), Upper);
    let leg = (&WENDIGO_LEG, Some(&WENDIGO_FOOT), Lower);
    assemble_heads(
        ids,
        &WENDIGO_SKULL,
        &WENDIGO_TORSO,
        &[],
        &[arm, arm, leg, leg],
        &[(&WENDIGO_ANTLERS, 0), (&ENDLESS_HUNGER, 1), (&FROST_HEART, 1)],
    )
}
