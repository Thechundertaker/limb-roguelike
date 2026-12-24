//! Creature batch 3: sixteen more giant arthropods
//! (handoff/notes/batch3/animals.md, "Arthropods"), from a tier 1
//! pseudoscorpion up to a tier 5 arthropleura.
//!
//! Bodies are head-rooted like batch 2's (head, then a torso hanging from
//! it); the arthropleura hangs three armoured segments one after another.
//! The rust mite brings the batch's new rule, the corroding bite
//! (`ExtraEffect::Corrode`, game side in src/game/corrosion.rs), on its
//! head; `CORROSIVE_SALIVA` carries the same rule for mutation, which rolls
//! it at the rare weight (`mutation_extras::MUTATION_ONLY_EXTRAS`).
//! "Armour 3" is an armored torso that also carries `TorsoArmour(2)`.
//! Every number is a GUESS, tuned in the bump sim (docs/balance/).

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::{DRAGONFLY_WINGS, GAUZY_WINGS};
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Slot lists (suffixed _AR3: shared names clash between groups) ----

/// A head that holds its torso and one extra.
const HEAD_X1_AR3: &[Category] = &[S, X];
/// Six limbs, one extra.
const SIX_X1_AR3: &[Category] = &[H, L, L, L, L, L, L, X];
/// Six limbs, two extras.
const SIX_X2_AR3: &[Category] = &[H, L, L, L, L, L, L, X, X];
/// Eight limbs, one extra.
const EIGHT_X1_AR3: &[Category] = &[H, L, L, L, L, L, L, L, L, X];
/// The arthropleura's front segment: the head, the next segment, four
/// legs and an extra.
const FRONT_SEG_AR3: &[Category] = &[H, S, L, L, L, L, X];
/// Its middle segment: the next segment and four legs.
const MID_SEG_AR3: &[Category] = &[S, L, L, L, L];
/// Its tail segment: four legs and the tail.
const TAIL_SEG_AR3: &[Category] = &[L, L, L, L, X];

// ---- The corroding bite for mutation ----

/// Mutation only: a corroding bite (each bite that lands strips 1 armour
/// from the part it hits). The rust mite has the rule on its head; this is
/// the extra mutation rolls at the rare weight. Price: like the
/// bone-crusher it answers (1 armour), so +0.5. GUESS.
pub static CORROSIVE_SALIVA: PartDef = extra("corrosive fangs", 2, 1, &[Corrode(1)], 0.5);

// ---- Giant pseudoscorpion: tier 1, size 1, predator. ----

pub static PSEUDOSCORPION_HEAD: PartDef =
    head("giant pseudoscorpion head", ANIMAL_HEAD_SLOTS, 2, 1, 4.0, 4, hit("nip", 1, 1, 1, DamageType::Sharp));
pub static PSEUDOSCORPION_TORSO: PartDef = torso("giant pseudoscorpion flat torso", 4, 1, SIX_X1_AR3, 15);
/// Speed about 110 with the pedipalps. GUESS.
pub static PSEUDOSCORPION_LEG: PartDef = bare_leg("giant pseudoscorpion leg", 1, 1, 14.0, 0.3);
pub static PSEUDOSCORPION_PEDIPALP: PartDef =
    limb("giant pseudoscorpion pedipalp", Upper, 2, 1, true, 1.0, (0.0, 8.0, 0.2));
/// Tiny venom pincers: a hit has 50% to poison 1 a turn for 2 turns.
/// GUESS.
pub static PSEUDOSCORPION_PINCER: PartDef = PartDef {
    extra: &[StrikeInflict(Inflict::new(Poison, 1, 2).with_chance(50))],
    ..hand("giant pseudoscorpion venom pincer", 1, 1, hit("pinch", 1, 1, 1, DamageType::Sharp), 0.10, 0)
};
/// Torso extra: a flat body that slips aside, +1 evasion. GUESS.
pub static PSEUDOSCORPION_FLATNESS: PartDef = extra("flat body", 1, 1, &[Evasion(1.0)], 0.0);

/// Giant pseudoscorpion: two venom-pincered pedipalps, four legs, a flat
/// slippery body.
pub fn giant_pseudoscorpion(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &PSEUDOSCORPION_HEAD,
        &PSEUDOSCORPION_TORSO,
        &[(&PSEUDOSCORPION_LEG, 4)],
        &[
            (&PSEUDOSCORPION_PEDIPALP, Some(&PSEUDOSCORPION_PINCER)),
            (&PSEUDOSCORPION_PEDIPALP, Some(&PSEUDOSCORPION_PINCER)),
        ],
        &[(&PSEUDOSCORPION_FLATNESS, 1)],
    )
}

// ---- Giant ladybird: tier 1, size 2, neutral, Fire. ----

pub static LADYBIRD_HEAD: PartDef =
    head("giant ladybird head", ANIMAL_HEAD_SLOTS, 2, 1, 4.0, 5, hit("chew", 1, 2, 1, DamageType::Sharp));
/// Hard red wing cases: armour 1. Fire (its warning red).
pub static LADYBIRD_SHELL: PartDef = PartDef {
    element: Some(Element::Fire),
    armored: true,
    point_bonus: 0.5,
    ..torso("giant ladybird shell", 6, 2, SIX_X2_AR3, 25)
};
pub static LADYBIRD_LEG: PartDef = bare_leg("giant ladybird leg", 1, 1, 9.0, 0.2);
/// Torso extra: foul blood. Whatever bites it is poisoned 1 a turn for 3
/// turns. GUESS.
pub static FOUL_BLOOD: PartDef = extra("foul blood", 2, 1, &[OnBitten(Inflict::new(Poison, 1, 3))], 0.0);

/// Giant ladybird: a hard red shell on six legs, foul blood, beetle wings.
pub fn giant_ladybird(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &LADYBIRD_HEAD,
        &LADYBIRD_SHELL,
        &[(&LADYBIRD_LEG, 6)],
        &[],
        &[(&FOUL_BLOOD, 1), (&BEETLE_WINGS, 1)],
    )
}

// ---- Giant mayfly: tier 1, size 2, neutral, Water. ----

/// A mayfly hardly eats: a feeble nibble.
pub static MAYFLY_HEAD: PartDef =
    head("giant mayfly head", ANIMAL_HEAD_SLOTS, 2, 1, 4.0, 6, hit("nibble", 1, 1, 1, DamageType::Sharp));
/// A soft body from the water.
pub static MAYFLY_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("giant mayfly soft torso", 4, 2, SIX_X1_AR3, 15) };
pub static MAYFLY_LEG: PartDef = bare_leg("giant mayfly leg", 1, 1, 8.0, 0.3);
/// Torso extra: big fluttering wings, +3 evasion and +10 speed, but frail
/// (every hit on them deals 2 more). With the legs, about 25% to dodge.
/// GUESS.
pub static MAYFLY_WINGS: PartDef =
    extra("fluttering wings", 1, 1, &[Evasion(3.0), Speed(10.0), Fragile(2), Flies(2)], 0.5);

/// Giant mayfly: a soft body on six legs, big fluttering wings.
pub fn giant_mayfly(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &MAYFLY_HEAD, &MAYFLY_TORSO, &[(&MAYFLY_LEG, 6)], &[], &[(&MAYFLY_WINGS, 1)])
}

// ---- Giant harvestman: tier 1, size 2, neutral. ----

pub static HARVESTMAN_HEAD: PartDef =
    head("giant harvestman head", ANIMAL_HEAD_SLOTS, 2, 1, 4.0, 4, hit("bite", 1, 2, 1, DamageType::Sharp));
pub static HARVESTMAN_TORSO: PartDef = torso("giant harvestman round torso", 5, 2, SIX_X1_AR3, 20);
/// Very long legs: quick, speed about 100. GUESS.
pub static HARVESTMAN_LEG: PartDef = bare_leg("giant harvestman long leg", 1, 1, 14.0, 0.3);
/// Torso extra: a loose leg that keeps twitching. Once, a hit on the torso
/// lands on it instead, and it drops off (decoy). GUESS.
pub static TWITCHING_LEG: PartDef = PartDef { size: 2, ..extra("twitching leg", 2, 1, &[Decoy], 0.5) };

/// Giant harvestman: a small round body slung between six long legs, one
/// more that it sheds and leaves twitching.
pub fn giant_harvestman(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &HARVESTMAN_HEAD, &HARVESTMAN_TORSO, &[(&HARVESTMAN_LEG, 6)], &[], &[(&TWITCHING_LEG, 1)])
}

// ---- Giant tsetse fly: tier 2, size 2, predator. ----

pub static TSETSE_HEAD: PartDef =
    head("giant tsetse fly head", HEAD_X1_AR3, 6, 1, 6.0, 6, hit("pierce", 4, 6, 1, DamageType::Sharp));
pub static TSETSE_TORSO: PartDef = torso("giant tsetse fly torso", 28, 2, SIX_X2_AR3, 25);
pub static TSETSE_LEG: PartDef = bare_leg("giant tsetse fly leg", 2, 1, 10.0, 0.3);
/// Head extra: its bites have 15% to put the target to sleep for 2 turns
/// (sleeping sickness). GUESS.
pub static DROWSING_GLANDS: PartDef =
    extra("drowsing glands", 1, 1, &[BiteInflict(Inflict::new(Sleep, 0, 2).with_chance(15))], 0.0);

/// Giant tsetse fly: a piercing beak with drowsing saliva, six legs,
/// dragonfly-quick wings.
pub fn giant_tsetse_fly(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &TSETSE_HEAD,
        &TSETSE_TORSO,
        &[(&TSETSE_LEG, 6)],
        &[],
        &[(&DROWSING_GLANDS, 0), (&DRAGONFLY_WINGS, 1)],
    )
}

// ---- Giant jumping spider: tier 2, size 2, predator. ----

pub static JUMPING_SPIDER_HEAD: PartDef =
    head("giant jumping spider head", HEAD_X1_AR3, 7, 1, 6.0, 8, hit("bite", 4, 7, 1, DamageType::Sharp));
pub static JUMPING_SPIDER_ABDOMEN: PartDef = torso("giant jumping spider abdomen", 28, 2, EIGHT_X1_AR3, 30);
pub static JUMPING_SPIDER_LEG: PartDef = bare_leg("giant jumping spider leg", 2, 1, 11.0, 0.4);
/// The hind pair: it leaps up to 3 tiles onto prey every 4 turns. GUESS.
pub static JUMPING_SPIDER_HIND_LEG: PartDef =
    PartDef { extra: &[Leap(3, 4)], point_bonus: 0.5, ..bare_leg("giant jumping spider hind leg", 2, 1, 14.0, 0.4) };
/// Head extra: eight eyes, +2 accuracy (like compound eyes).
pub static EIGHT_EYES: PartDef = extra("eight eyes", 1, 1, &[Accuracy(2.0)], 0.0);

/// Giant jumping spider: eight eyes, six legs and two leaping hind legs.
pub fn giant_jumping_spider(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &JUMPING_SPIDER_HEAD,
        &JUMPING_SPIDER_ABDOMEN,
        &[(&JUMPING_SPIDER_LEG, 6), (&JUMPING_SPIDER_HIND_LEG, 2)],
        &[],
        &[(&EIGHT_EYES, 0)],
    )
}

// ---- Giant rust mite: tier 2, size 2, neutral, Metal. The new rule. ----

/// Corroding bite (new rule): each bite that lands strips 1 armour from
/// the part it hits, down to 0. GUESS.
pub static RUST_MITE_HEAD: PartDef = PartDef {
    extra: &[Corrode(1)],
    point_bonus: 0.5,
    ..head("giant rust mite head", ANIMAL_HEAD_SLOTS, 11, 1, 6.0, 4, hit("bite", 4, 7, 1, DamageType::Sharp))
};
/// Armour 1. Metal (it eats metal).
pub static RUST_MITE_TORSO: PartDef = PartDef {
    element: Some(Element::Metal),
    armored: true,
    point_bonus: 0.5,
    ..torso("giant rust mite hard torso", 24, 2, EIGHT_X1_AR3, 30)
};
pub static RUST_MITE_LEG: PartDef = bare_leg("giant rust mite leg", 2, 1, 9.0, 0.2);
/// Torso extra: a gut that lives on rust, heals 2 HP when it kills or
/// tears a part off. GUESS.
pub static RUST_GUT: PartDef = extra("rust gut", 2, 1, &[Feed(2)], 0.5);

/// Giant rust mite: a corroding bite, a hard body on eight legs, a rust
/// gut.
pub fn giant_rust_mite(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &RUST_MITE_HEAD, &RUST_MITE_TORSO, &[(&RUST_MITE_LEG, 8)], &[], &[(&RUST_GUT, 1)])
}

// ---- Giant stink bug: tier 2, size 2, neutral, Wood. ----

pub static STINK_BUG_HEAD: PartDef =
    head("giant stink bug head", ANIMAL_HEAD_SLOTS, 10, 1, 6.0, 5, hit("pierce", 4, 7, 1, DamageType::Sharp));
/// A shield-shaped back, armour 1. Wood (a plant-sucker).
pub static STINK_BUG_SHIELD: PartDef = PartDef {
    element: Some(Element::Wood),
    armored: true,
    point_bonus: 0.5,
    ..torso("giant stink bug shield torso", 24, 2, SIX_X1_AR3, 30)
};
pub static STINK_BUG_LEG: PartDef = bare_leg("giant stink bug leg", 2, 1, 9.0, 0.3);
/// Torso extra: whatever strikes it in melee reels from the stink, -2
/// accuracy for 3 turns. GUESS.
pub static STINK_GLANDS: PartDef = extra("stink glands", 2, 1, &[OnStruck(Inflict::new(AccuracyDown, 2, 3))], 0.0);

/// Giant stink bug: a shield-backed body on six legs, stink glands.
pub fn giant_stink_bug(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &STINK_BUG_HEAD, &STINK_BUG_SHIELD, &[(&STINK_BUG_LEG, 6)], &[], &[(&STINK_GLANDS, 1)])
}

// ---- Giant orchid mantis: tier 3, size 2, predator, Wood. ----

pub static ORCHID_MANTIS_HEAD: PartDef =
    head("giant orchid mantis head", ANIMAL_HEAD_SLOTS, 8, 1, 6.0, 8, hit("bite", 3, 5, 1, DamageType::Sharp));
/// Petal-pink and white. Wood.
pub static ORCHID_MANTIS_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("giant orchid mantis torso", 22, 2, SIX_X2_AR3, 30) };
pub static ORCHID_MANTIS_LEG: PartDef = bare_leg("giant orchid mantis petal leg", 2, 1, 11.0, 0.4);
pub static ORCHID_MANTIS_FORELEG: PartDef =
    limb("giant orchid mantis raptorial foreleg", Upper, 4, 1, true, 1.5, (0.0, 4.0, 0.2));
/// Spiked grasping forelegs: a hit holds the target (grab). GUESS.
pub static ORCHID_GRASPER: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..hand("orchid mantis claw", 3, 1, hit("seize", 2, 4, 1, DamageType::Sharp), 0.10, 0)
};
/// Torso extra: it looks like a loose item until something steps next to
/// it (mimicry). Wood.
pub static ORCHID_PETALS: PartDef =
    PartDef { element: Some(Element::Wood), ..extra("orchid petals", 2, 1, &[Mimicry], 1.0) };

/// Giant orchid mantis: two grabbing raptorial forelegs, four petal legs,
/// orchid petals that hide it, gauzy wings.
pub fn giant_orchid_mantis(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &ORCHID_MANTIS_HEAD,
        &ORCHID_MANTIS_TORSO,
        &[(&ORCHID_MANTIS_LEG, 4)],
        &[(&ORCHID_MANTIS_FORELEG, Some(&ORCHID_GRASPER)), (&ORCHID_MANTIS_FORELEG, Some(&ORCHID_GRASPER))],
        &[(&ORCHID_PETALS, 1), (&GAUZY_WINGS, 1)],
    )
}

// ---- Giant bullet ant: tier 3, size 2, predator. ----

pub static BULLET_ANT_HEAD: PartDef =
    head("giant bullet ant head", ANIMAL_HEAD_SLOTS, 8, 1, 5.0, 5, hit("bite", 3, 5, 1, DamageType::Sharp));
pub static BULLET_ANT_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("giant bullet ant hard torso", 24, 2, SIX_X1_AR3, 30) };
pub static BULLET_ANT_LEG: PartDef = bare_leg("giant bullet ant leg", 2, 1, 11.0, 0.3);
/// Torso extra: the worst sting there is. It joins every bump; a hit
/// weakens (-1 damage on every attack) for 3 turns and has 15% to stun
/// for 1 turn. GUESS.
pub static BULLET_STING: PartDef = PartDef {
    attack: hit("sting", 3, 5, 1, DamageType::Sharp),
    ..extra(
        "bullet sting",
        2,
        1,
        &[StrikeInflict(Inflict::new(Weakened, 1, 3)), StrikeInflict(Inflict::new(Stun, 0, 1).with_chance(15))],
        0.0,
    )
};

/// Giant bullet ant: a hard body on six legs, the bullet sting.
pub fn giant_bullet_ant(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &BULLET_ANT_HEAD, &BULLET_ANT_TORSO, &[(&BULLET_ANT_LEG, 6)], &[], &[(&BULLET_STING, 1)])
}

// ---- Giant army ant: tier 3, size 2, predator, Metal. ----

/// Slicing jaws (Metal, so they bleed: 1 a turn for 3 turns). GUESS.
pub static ARMY_ANT_HEAD: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[BiteInflict(Inflict::new(Bleed, 1, 3))],
    ..head("giant army ant slicing head", ANIMAL_HEAD_SLOTS, 9, 1, 5.0, 3, hit("slice", 4, 6, 1, DamageType::Sharp))
};
pub static ARMY_ANT_TORSO: PartDef = torso("giant army ant torso", 22, 2, SIX_X1_AR3, 25);
pub static ARMY_ANT_LEG: PartDef = bare_leg("giant army ant marching leg", 2, 1, 12.0, 0.3);
/// Torso extra: it follows the column's trail, +15 speed. GUESS.
pub static TRAIL_PHEROMONES: PartDef = extra("trail pheromones", 1, 1, &[Speed(15.0)], 0.0);

/// Giant army ant: bleeding slicing jaws, six marching legs, trail
/// pheromones.
pub fn giant_army_ant(ids: &mut IdGen) -> Body {
    assemble_arthropod(ids, &ARMY_ANT_HEAD, &ARMY_ANT_TORSO, &[(&ARMY_ANT_LEG, 6)], &[], &[(&TRAIL_PHEROMONES, 1)])
}

// ---- Giant golden orb weaver: tier 3, size 3, predator, Metal. ----

/// Venom fangs: bites poison 1 a turn for 3 turns. GUESS.
pub static ORB_WEAVER_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 3))],
    point_bonus: 0.5,
    ..head("giant golden orb weaver head", ANIMAL_HEAD_SLOTS, 10, 2, 6.0, 6, hit("bite", 5, 7, 2, DamageType::Sharp))
};
/// A gold-banded abdomen. Metal (golden silk).
pub static ORB_WEAVER_ABDOMEN: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("giant golden orb weaver abdomen", 34, 3, EIGHT_X1_AR3, 30) };
pub static ORB_WEAVER_LEG: PartDef = bare_leg("giant golden orb weaver leg", 4, 1, 12.0, 0.5);
/// Torso extra: golden silk shot out to 4 tiles: -40 speed for 2 turns,
/// every 6 turns (a lighter web than the giant spider's, to fit the tier 3
/// extra price band). GUESS.
pub static GOLDEN_SPINNERETS: PartDef = PartDef {
    ranged: Some(NaturalRanged {
        verb: "shoot",
        damage: (0, 0),
        size: 1,
        kind: DamageType::Blunt,
        range: RangeDef { min: 1, max: 4, falloff: 5.0 },
        charges: 1,
        recharge: 6,
        inflict: Some(Inflict::new(Slow, 40, 2)),
    }),
    ..extra("golden spinnerets", 2, 1, &[], 0.0)
};

/// Giant golden orb weaver: venom fangs, a golden abdomen on eight legs,
/// golden spinnerets.
pub fn giant_golden_orb_weaver(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &ORB_WEAVER_HEAD,
        &ORB_WEAVER_ABDOMEN,
        &[(&ORB_WEAVER_LEG, 8)],
        &[],
        &[(&GOLDEN_SPINNERETS, 1)],
    )
}

// ---- Giant tarantula hawk: tier 4, size 3, predator. ----

pub static TARANTULA_HAWK_HEAD: PartDef =
    head("giant tarantula hawk head", ANIMAL_HEAD_SLOTS, 10, 2, 6.0, 7, hit("bite", 3, 5, 2, DamageType::Sharp));
pub static TARANTULA_HAWK_TORSO: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..torso("giant tarantula hawk hard torso", 20, 3, SIX_X2_AR3, 30) };
pub static TARANTULA_HAWK_LEG: PartDef = bare_leg("giant tarantula hawk hooked leg", 3, 1, 13.0, 0.4);
/// Torso extra: a paralysing sting that joins every bump; a hit has 25% to
/// stun for 2 turns. GUESS.
pub static PARALYSING_STING: PartDef = PartDef {
    attack: hit("sting", 4, 6, 2, DamageType::Sharp),
    ..extra("paralysing sting", 3, 1, &[StrikeInflict(Inflict::new(Stun, 0, 2).with_chance(25))], 0.5)
};

/// Giant tarantula hawk: a hard wasp body on six hooked legs, a
/// paralysing sting, quick wings.
pub fn giant_tarantula_hawk(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &TARANTULA_HAWK_HEAD,
        &TARANTULA_HAWK_TORSO,
        &[(&TARANTULA_HAWK_LEG, 6)],
        &[],
        &[(&PARALYSING_STING, 1), (&DRAGONFLY_WINGS, 1)],
    )
}

// ---- Giant king crab: tier 4, size 4, predator, Water. ----

pub static KING_CRAB_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("giant king crab head", HEAD_X1_AR3, 8, 2, 5.0, 5, hit("nip", 1, 2, 1, DamageType::Sharp))
};
/// Spiny shell: armour 3 (armored, and 2 more off hits on any torso).
pub static KING_CRAB_SHELL: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    extra: &[TorsoArmour(2)],
    point_bonus: 1.5,
    ..torso("giant king crab spiny shell", 14, 4, EIGHT_X1_AR3, 20)
};
pub static KING_CRAB_LEG: PartDef = bare_leg("giant king crab leg", 3, 2, 9.0, 0.2);
pub static KING_CRAB_ARM: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..limb("giant king crab arm", Upper, 8, 2, true, 1.0, (0.0, 5.0, 0.1)) };
/// Grabbing claw: a hit holds the target (grab). GUESS.
pub static KING_CRAB_GRABBING_CLAW: PartDef = PartDef {
    armored: true,
    extra: &[Grab { damage: 0 }],
    point_bonus: 1.0,
    ..hand("king crab grabbing claw", 8, 2, hit("pinch", 2, 3, 2, DamageType::Sharp), 0.10, 0)
};
/// Crushing claw: its blow ignores 1 armour (bone-crusher). GUESS.
pub static KING_CRAB_CRUSHING_CLAW: PartDef = PartDef {
    armored: true,
    extra: &[BoneCrusher(1)],
    point_bonus: 1.0,
    ..hand("king crab crushing claw", 9, 3, hit("crush", 2, 4, 3, DamageType::Blunt), 0.10, 0)
};
/// Torso extra: the shell's spines prick whatever strikes it, 1 sharp.
/// GUESS.
pub static SHELL_SPINES: PartDef = extra("shell spines", 3, 1, &[Thorns { damage: 1, sharp: true }], 0.5);

/// Giant king crab: a spiny shell, a grabbing and a crushing claw, six
/// walking legs (a king crab walks on six).
pub fn giant_king_crab(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &KING_CRAB_HEAD,
        &KING_CRAB_SHELL,
        &[(&KING_CRAB_LEG, 6)],
        &[(&KING_CRAB_ARM, Some(&KING_CRAB_GRABBING_CLAW)), (&KING_CRAB_ARM, Some(&KING_CRAB_CRUSHING_CLAW))],
        &[(&SHELL_SPINES, 1)],
    )
}

// ---- Giant meganeura: tier 4, size 3, predator, Lightning. ----

pub static MEGANEURA_HEAD: PartDef =
    head("giant meganeura head", ANIMAL_HEAD_SLOTS, 10, 2, 6.0, 9, hit("bite", 4, 6, 2, DamageType::Sharp));
pub static MEGANEURA_TORSO: PartDef = torso("giant meganeura long torso", 26, 3, SIX_X1_AR3, 30);
pub static MEGANEURA_LEG: PartDef = bare_leg("giant meganeura leg", 3, 1, 12.0, 0.4);
pub static MEGANEURA_FORELEG: PartDef = limb("giant meganeura foreleg", Upper, 4, 1, true, 1.5, (0.0, 6.0, 0.3));
/// Spined legs it snatches prey with: a hit holds the target (grab). GUESS.
pub static MEGANEURA_SNATCHER: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..hand("meganeura snatching spines", 3, 1, hit("snatch", 2, 4, 1, DamageType::Sharp), 0.10, 0)
};
/// Torso extra: huge crackling wings. +20 speed, +3 evasion, and it swoops
/// up to 4 tiles every 5 turns. Lightning. GUESS.
pub static STORMWINGS: PartDef = PartDef {
    element: Some(Element::Lightning),
    size: 2,
    ..extra("crackling wings", 3, 1, &[Speed(20.0), Evasion(3.0), Leap(4, 5), Flies(3)], 1.5)
};

/// Giant meganeura: a dragonfly the size of a hawk. Two snatching
/// forelegs, four legs, crackling wings it swoops with.
pub fn giant_meganeura(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &MEGANEURA_HEAD,
        &MEGANEURA_TORSO,
        &[(&MEGANEURA_LEG, 4)],
        &[(&MEGANEURA_FORELEG, Some(&MEGANEURA_SNATCHER)), (&MEGANEURA_FORELEG, Some(&MEGANEURA_SNATCHER))],
        &[(&STORMWINGS, 1)],
    )
}

// ---- Giant arthropleura: tier 5, size 5, neutral, Earth. ----

pub static ARTHROPLEURA_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..head("giant arthropleura head", ANIMAL_HEAD_SLOTS, 14, 3, 5.0, 4, hit("chew", 4, 6, 2, DamageType::Sharp))
};
/// The front segment: armour 3 on every segment (armored, and 2 more off
/// hits on any torso). Earth.
pub static ARTHROPLEURA_FRONT: PartDef = PartDef {
    element: Some(Element::Earth),
    armored: true,
    extra: &[TorsoArmour(2)],
    point_bonus: 1.5,
    ..torso("giant arthropleura front segment", 26, 5, FRONT_SEG_AR3, 30)
};
pub static ARTHROPLEURA_MIDDLE: PartDef = PartDef {
    element: Some(Element::Earth),
    armored: true,
    point_bonus: 0.5,
    ..torso("giant arthropleura middle segment", 24, 4, MID_SEG_AR3, 20)
};
pub static ARTHROPLEURA_TAIL_SEG: PartDef = PartDef {
    element: Some(Element::Earth),
    armored: true,
    point_bonus: 0.5,
    ..torso("giant arthropleura tail segment", 20, 4, TAIL_SEG_AR3, 20)
};
pub static ARTHROPLEURA_LEG: PartDef = bare_leg("giant arthropleura leg", 5, 3, 11.0, 0.1);
/// Tail extra: a heavy tail that sweeps every adjacent tile, joining every
/// bump. GUESS.
pub static ARTHROPLEURA_TAIL: PartDef =
    PartDef { size: 3, attack: hit("lash", 2, 4, 3, DamageType::Blunt), ..extra("sweeping tail", 8, 1, &[Sweep], 1.5) };

/// Giant arthropleura: an armoured head on three armoured segments, each
/// on four legs; the tail sweeps.
pub fn giant_arthropleura(ids: &mut IdGen) -> Body {
    let mut spec = vec![
        (&ARTHROPLEURA_HEAD, None, Lower),
        (&ARTHROPLEURA_FRONT, Some(0), Lower),
        (&ARTHROPLEURA_MIDDLE, Some(1), Lower),
        (&ARTHROPLEURA_TAIL_SEG, Some(2), Lower),
    ];
    for seg in [1, 2, 3] {
        spec.extend((0..4).map(|_| (&ARTHROPLEURA_LEG, Some(seg), Lower)));
    }
    spec.push((&ARTHROPLEURA_TAIL, Some(3), Lower));
    build(ids, &spec)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::bugs::tests::{check_body, print_stats};
    use crate::game::Species;

    /// Each species with its glyph and size class from the list.
    const ARTHROPODS_B3: [(Species, char, i32); 16] = [
        (Species::GiantPseudoscorpion, 'p', 1),
        (Species::GiantLadybird, 'l', 2),
        (Species::GiantMayfly, 'm', 2),
        (Species::GiantHarvestman, 'h', 2),
        (Species::GiantTsetseFly, 'f', 2),
        (Species::GiantJumpingSpider, 's', 2),
        (Species::GiantRustMite, 'm', 2),
        (Species::GiantStinkBug, 'b', 2),
        (Species::GiantOrchidMantis, 'm', 2),
        (Species::GiantBulletAnt, 'a', 2),
        (Species::GiantArmyAnt, 'a', 2),
        (Species::GiantGoldenOrbWeaver, 'w', 3),
        (Species::GiantTarantulaHawk, 'h', 3),
        (Species::GiantKingCrab, 'C', 4),
        (Species::GiantMeganeura, 'm', 3),
        (Species::GiantArthropleura, 'A', 5),
    ];

    #[test]
    fn arthropods_b3_build_with_their_glyph_size_and_an_extra() {
        let mut ids = IdGen::default();
        for (s, glyph, size) in ARTHROPODS_B3 {
            let b = s.body(&mut ids);
            check_body(s.name(), &b, size);
            assert_eq!(s.glyph(), glyph, "{}: glyph", s.name());
            assert_eq!(s.bold(), size >= 5, "{}: bold", s.name());
            assert_eq!(s.group(), crate::creatures::roster::Group::Arthropod, "{}: group", s.name());
            assert!(b.intelligence_tier() < 3, "{}: intelligence tier", s.name());
            print_stats(s.name(), &b);
        }
    }

    #[test]
    fn arthropods_b3_parts_are_in_the_catalogue() {
        let mut ids = IdGen::default();
        for (s, _, _) in ARTHROPODS_B3 {
            for p in &s.body(&mut ids).parts {
                assert!(
                    ALL_PARTS.iter().any(|d| std::ptr::eq(*d, p.def)),
                    "{}: {} not in ALL_PARTS",
                    s.name(),
                    p.name()
                );
            }
        }
        assert!(ALL_PARTS.iter().any(|d| std::ptr::eq(*d, &CORROSIVE_SALIVA)));
        assert!(crate::creatures::mutation_extras::is_mutation_only(&CORROSIVE_SALIVA));
    }

    #[test]
    fn arthropods_b3_rule_extras_sit_on_the_right_part() {
        let has = |d: &PartDef, e: ExtraEffect| d.extra.contains(&e);
        assert!(has(&RUST_MITE_HEAD, Corrode(1)) && RUST_MITE_HEAD.attack.is_some());
        assert!(has(&CORROSIVE_SALIVA, Corrode(1)));
        for d in [&ORCHID_GRASPER, &KING_CRAB_GRABBING_CLAW, &MEGANEURA_SNATCHER] {
            assert!(has(d, Grab { damage: 0 }) && d.attack.is_some(), "{}", d.name);
        }
        assert!(has(&KING_CRAB_CRUSHING_CLAW, BoneCrusher(1)));
        assert!(has(&ARTHROPLEURA_TAIL, Sweep) && ARTHROPLEURA_TAIL.attack.is_some());
        assert!(has(&ORCHID_PETALS, Mimicry));
        assert!(has(&TWITCHING_LEG, Decoy));
        let mut ids = IdGen::default();
        assert_eq!(giant_jumping_spider(&mut ids).leap(), Some((3, 4)));
        assert_eq!(giant_meganeura(&mut ids).leap(), Some((4, 5)));
        assert_eq!(giant_golden_orb_weaver(&mut ids).ranged_attacks().len(), 1);
        // Armour 3 on every arthropleura segment and on the king crab's shell.
        for (b, n) in [(giant_arthropleura(&mut ids), 3), (giant_king_crab(&mut ids), 1)] {
            let segs: Vec<_> = b.parts.iter().filter(|p| p.category() == Category::Structural).collect();
            assert_eq!(segs.len(), n);
            for p in segs {
                assert_eq!(b.protection(p.id), 3, "{}", p.name());
            }
        }
    }
}
