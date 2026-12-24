//! Elementals, constructs and oddities from creature batch 2's fantastic
//! group: will-o'-wisp, bog leech, myconid, mimic, rock kraken, golem and
//! treant. Builders and parts shared with other groups stay in
//! `creatures::fantastic_b2`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::fantastic_b2::*;
use crate::creatures::mutation_extras::INK_SAC as INK_GLAND;
use crate::creatures::parts::*;
use crate::creatures::GLOW_LANTERN;
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Will-o'-wisp: tier 1, size 1. A floating glow, no body. ----

/// The whole wisp: a glowing head with no torso. No legs: it drifts at
/// crawl speed. It is a light with no body at all, so there is no blood
/// to lose or poison, and its singeing touch is fire: a quarter of its
/// hits set the target burning, 1 a turn for 2 turns (consistency audit
/// findings 14, 15 and 45). The singe is element-only fire: a touch of
/// flame, no body behind it (GUESS).
pub static WISP_GLOW: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(25)), PoisonProof, BleedProof],
    point_bonus: 0.5,
    element: Some(Element::Fire),
    ..head(
        "will-o'-wisp glow",
        &[X, X],
        4,
        1,
        5.0,
        8,
        Some(AttackDef { verb: "singe", damage: (1, 1), size: 1, kind: DamageType::Elemental }),
    )
}; // GUESS
/// Head extra: wisp. Ghostly fire: 3 tiles, 1-3 element-only fire, 25%
/// to set the target burning (1 a turn, 2 turns), every 5 turns, like
/// every other fire shot (consistency audit findings 15, 42 and 45).
/// GUESS.
pub static WISP_FIRE: PartDef = PartDef {
    element: Some(Element::Fire),
    ..b2f_shooter(
        "wisp fire",
        1,
        b2f_shot("burn", (1, 3), 1, DamageType::Elemental, 3, 5, Some(Inflict::new(Burning, 1, 2).with_chance(25))),
        &[],
        0.0,
    )
};

/// Will-o'-wisp: a glow head with a glow lantern (the firefly's: aura 2,
/// -2 accuracy) and wisp fire.
pub fn will_o_wisp(ids: &mut IdGen) -> Body {
    build(ids, &[(&WISP_GLOW, None, Lower), (&GLOW_LANTERN, Some(0), Lower), (&WISP_FIRE, Some(0), Lower)])
}

// ---- Bog leech: tier 1, size 1. A sucker head on a slithering body. ----

pub static LEECH_HEAD: PartDef = head("bog leech sucker head", B2F_HEAD_SLOTS, 3, 1, 4.0, 5, sharp("bite", 1, 2, 1)); // GUESS
/// The body slithers like a serpent's. Water (a bog creature). GUESS.
pub static LEECH_BODY: PartDef = PartDef {
    lower_speed: 15.0,
    lower_evasion: 0.5,
    element: Some(Element::Water),
    ..torso("bog leech body", 5, 1, &[H], 10)
};
/// Head extra: leech. Each bite heals 1. Water. Its bleed is gone: only
/// Metal sources inflict Bleed (elemental damage, Chig F5). GUESS.
/// Point bonus 0.5 kept: lifesteal.
pub static LATCH_BITE: PartDef = PartDef {
    element: Some(Element::Water),
    affinity_only: true,
    ..extra("latching sucker", 1, 1, &[Lifesteal(1), Swims], 0.5)
};

pub fn bog_leech(ids: &mut IdGen) -> Body {
    assemble_heads(ids, &LEECH_HEAD, &LEECH_BODY, &[], &[], &[(&LATCH_BITE, 0)])
}

// ---- Myconid: tier 2, size 2. A walking mushroom with sleepy spores. ----

pub static MYCONID_CAP: PartDef =
    PartDef { element: Some(Element::Wood), ..head("myconid cap head", B2F_HEAD_SLOTS, 18, 2, 6.5, 7, None) }; // GUESS
pub static MYCONID_STALK: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("myconid stalk torso", 11, 2, &[H, L, L, L, L], 20) }; // GUESS
/// Root arms lash with their own blunt tips. GUESS.
pub static MYCONID_ROOT_ARM: PartDef = PartDef {
    element: Some(Element::Wood),
    attack: blunt("lash", 3, 7, 2),
    ..limb("myconid root arm", Upper, 8, 2, true, 2.5, (0.5, 8.0, 0.5))
};
pub static MYCONID_ROOT_LEG: PartDef =
    PartDef { element: Some(Element::Wood), ..limb("myconid root leg", Lower, 5, 2, false, 0.5, (0.5, 25.0, 1.0)) }; // GUESS
/// Head extra: myconid. When struck, 30% to put the attacker to sleep
/// for 1 turn. GUESS.
pub static SPORE_CAP: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("spore cap", 2, 1, &[OnStruck(Inflict::new(Sleep, 0, 1).with_chance(30))], 0.0)
};

pub fn myconid(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &MYCONID_CAP,
        &MYCONID_STALK,
        &[],
        &[
            (&MYCONID_ROOT_ARM, None, Upper),
            (&MYCONID_ROOT_ARM, None, Upper),
            (&MYCONID_ROOT_LEG, None, Lower),
            (&MYCONID_ROOT_LEG, None, Lower),
        ],
        &[(&SPORE_CAP, 0)],
    )
}

// ---- Mimic: tier 3, size 3. A chest with teeth. ----

/// A big, accurate bite for its stats: +0.5 points. GUESS.
pub static MIMIC_LID: PartDef =
    PartDef { point_bonus: 0.5, ..head("mimic lid", B2F_HEAD_SLOTS, 18, 2, 6.0, 8, sharp("chomp", 4, 8, 2)) }; // GUESS
pub static MIMIC_CHEST: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("mimic chest", 18, 3, &[H, L, L, X], 30) }; // GUESS
/// Pseudopods: they hold it up and slam with their own tips. GUESS.
pub static MIMIC_PSEUDOPOD: PartDef =
    PartDef { attack: blunt("slam", 2, 5, 2), ..limb("mimic pseudopod", Lower, 6, 2, false, 1.0, (0.5, 26.0, 0.5)) };
/// Head extra: mimic. A sticky tongue that lashes from up to 2 tiles
/// away (the frog's tongue, `mundane::FROG_TONGUE`). GUESS.
pub static MIMIC_TONGUE: PartDef =
    b2f_shooter("mimic sticky tongue", 2, b2f_shot("lash", (1, 3), 1, DamageType::Blunt, 2, 0, None), &[], 0.0);
/// Torso extra: mimic. Spawns looking like a gear item until something
/// steps next to it (new rule, `Mimicry`).
pub static GILDED_VENEER: PartDef = extra("gilded veneer", 2, 1, &[Mimicry], 1.0);

pub fn mimic(ids: &mut IdGen) -> Body {
    let pod = (&MIMIC_PSEUDOPOD, None, Lower);
    assemble_heads(ids, &MIMIC_LID, &MIMIC_CHEST, &[], &[pod, pod], &[(&MIMIC_TONGUE, 0), (&GILDED_VENEER, 1)])
}

// ---- Rock kraken: tier 4, size 4. Eight gripping tentacles. ----

pub static KRAKEN_HEAD: PartDef = head("rock kraken head", B2F_HEAD_SLOTS, 14, 2, 6.0, 8, sharp("beak", 3, 5, 2)); // GUESS
/// 18 HP (was 20) now that its ink also blinds (tier re-sim).
/// Water (a sea monster).
pub static KRAKEN_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("rock kraken mantle", 18, 4, &[H, L, L, L, L, L, L, L, L], 30) }; // GUESS
/// Each tentacle grabs what it hits and squeezes 1 a turn; cutting it
/// frees the target (new rule, `Grab`). GUESS.
pub static KRAKEN_TENTACLE: PartDef = PartDef {
    attack: blunt("lash", 2, 3, 1),
    extra: &[Grab { damage: 1 }, Swims],
    point_bonus: 0.5,
    element: Some(Element::Water),
    affinity_only: true,
    ..limb("rock kraken tentacle", Lower, 5, 2, false, 1.0, (0.0, 18.0, 1.0))
};
// Head extra: the ink gland (`mutation_extras::INK_SAC`, once mutation
// only): every 10 turns, everything hostile within 2 tiles gets -3
// accuracy and is blinded for 3 turns. The kraken's own "ink sac" was the
// first half of it and shared its name with the octopus's squirt
// (consistency audit findings 7 and 16).

pub fn rock_kraken(ids: &mut IdGen) -> Body {
    let up = (&KRAKEN_TENTACLE, None, Upper);
    let down = (&KRAKEN_TENTACLE, None, Lower);
    assemble_heads(ids, &KRAKEN_HEAD, &KRAKEN_TORSO, &[], &[up, up, up, up, down, down, down, down], &[(&INK_GLAND, 0)])
}

// ---- Golem: tier 5, size 4. Was the stone golem. ----
// Creature batch 3 (doc snapshot, "golem (existing, reworked)"): the stone
// golem becomes the plain golem, element-less: it picks one element when
// generated (stone, iron, wood, fire, water or lightning golem; the rules
// builder's element pick). Armour 2 on every part: each part is armored
// (1) and the rune core adds 1 to every hit. Slow; its slam
// knocks the target back; nothing in it bleeds or takes poison.

pub static GOLEM_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("golem head", B2F_BARE_HEAD_SLOTS, 16, 3, 5.0, 8, blunt("headbutt", 2, 4, 2))
}; // GUESS: 16 HP (was 8, the lowest size 3 head in the game by far: audit finding 37)
/// Nothing in it bleeds or takes poison (consistency audit finding 14).
pub static GOLEM_TORSO: PartDef = PartDef {
    armored: true,
    extra: &[PoisonProof, BleedProof],
    point_bonus: 1.0,
    ..torso("golem torso", 36, 4, B2F_BIPED_SLOTS, 30)
}; // GUESS
pub static GOLEM_ARM: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..limb("golem arm", Upper, 14, 3, true, 1.5, (1.0, 10.0, 0.5)) }; // GUESS
/// Its slam knocks the target back. GUESS.
pub static GOLEM_FIST: PartDef = PartDef {
    armored: true,
    extra: &[Knockback(1)],
    point_bonus: 1.0,
    ..hand("golem fist", 8, 3, blunt("slam", 1, 3, 3), 0.10, 0)
}; // GUESS
pub static GOLEM_LEG: PartDef = PartDef { armored: true, point_bonus: 0.5, ..leg("golem leg", 14, 3, 11.0, 0.0) }; // GUESS: slow
pub static GOLEM_FOOT: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..foot("golem foot", 8, 3, blunt("stomp", 1, 3, 3), 0.10) }; // GUESS
/// Torso extra: golem. Every hit loses 1 more (armour 2 with the armored
/// parts) and sharp hits on the torso 2 more (3 there for a blade). GUESS:
/// the snapshot's armour 3 on every part measured 0.4% in the bump sim
/// (tier 5 target 20-45%), so it stays at the stone golem's 2.
pub static RUNE_CORE: PartDef =
    PartDef { armored: true, ..extra("rune core", 6, 2, &[Armour(1), SharpProtection(2)], 1.5) };

pub fn golem(ids: &mut IdGen) -> Body {
    let arm = (&GOLEM_ARM, Some(&GOLEM_FIST), Upper);
    let leg = (&GOLEM_LEG, Some(&GOLEM_FOOT), Lower);
    assemble_heads(ids, &GOLEM_HEAD, &GOLEM_TORSO, &[], &[arm, arm, leg, leg], &[(&RUNE_CORE, 1)])
}

// ---- Treant: tier 5, size 5. A walking tree that roots to heal. ----

pub static TREANT_HEAD: PartDef = PartDef {
    element: Some(Element::Wood),
    armored: true,
    point_bonus: 0.5,
    ..head("treant bark head", B2F_BARE_HEAD_SLOTS, 42, 3, 6.0, 8, None)
}; // GUESS: bark
pub static TREANT_TRUNK: PartDef = PartDef {
    element: Some(Element::Wood),
    armored: true,
    point_bonus: 0.5,
    ..torso("treant trunk", 40, 5, &[H, L, L, L, L, L, L, X], 30)
}; // GUESS: bark
/// Branch arms club with their own weight. GUESS.
pub static TREANT_BRANCH: PartDef = PartDef {
    element: Some(Element::Wood),
    attack: blunt("club", 4, 8, 3),
    ..limb("treant branch arm", Upper, 10, 3, true, 1.0, (0.5, 5.0, 0.0))
};
pub static TREANT_ROOT: PartDef =
    PartDef { element: Some(Element::Wood), ..limb("treant root leg", Lower, 14, 3, false, 0.0, (1.0, 6.0, 0.0)) }; // GUESS: speed 50
/// Torso extra: treant. While it stood still: regenerates 2 HP a turn and
/// gains 1 armour. GUESS.
pub static DEEP_ROOTS: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("deep roots", 6, 2, &[WhenStill(&RegenEvery(2, 1)), WhenStill(&Armour(1))], 1.5)
};

pub fn treant(ids: &mut IdGen) -> Body {
    let branch = (&TREANT_BRANCH, None, Upper);
    let root = (&TREANT_ROOT, None, Lower);
    assemble_heads(
        ids,
        &TREANT_HEAD,
        &TREANT_TRUNK,
        &[],
        &[branch, branch, branch, branch, root, root],
        &[(&DEEP_ROOTS, 1)],
    )
}
