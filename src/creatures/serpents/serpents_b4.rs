//! Dragons and serpents, creature batch 4 (groups to 75, Chig 2026-12-21).
//!
//! Five species: fafnir (t5, tier 3 intelligence), ryujin (t5, tier 3
//! intelligence), nidhogg (t4, tier 3 intelligence), frost drake (t3) and
//! glass serpent (t2). No rules of their own: every effect is an existing
//! extra. Bodies follow batch 3's head-rooted convention (index 0 is the
//! head, then the segments or torso, then legs, feet and extras). Every
//! number is a GUESS, tuned with `SIM_ONLY=... cargo test --release
//! sim_only -- --ignored --nocapture` into the tier bands.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::serpents_b3::{JOINT_SNAKE_KNIT, SP3_BELLY_SCALES, SP3_GREAT_BELLY_SCALES};
use crate::creatures::LEATHER_WINGS;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use DamageType::{Blunt, Elemental};
use Element::{Earth, Metal, Water};
use ExtraEffect::*;
use LimbPos::Lower;

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// A tier 3 intelligence head (a talking dragon): `head` with the
/// dragon's intelligence.
const fn se4_wise_head(
    name: &'static str,
    slots: &'static [Category],
    max_hp: i32,
    size: i32,
    accuracy: f32,
    attack: Option<AttackDef>,
) -> PartDef {
    PartDef { intelligence: DRAGON_INTELLIGENCE, ..head(name, slots, max_hp, size, accuracy, 8, attack) }
}

/// A breath extra: name, HP, element, verb, damage, range, charges,
/// recharge, status and other effects. A breath of an element is
/// elemental (it doesn't sever); a plain one (a venom spray) is blunt.
#[allow(clippy::too_many_arguments)]
const fn se4_breath(
    name: &'static str,
    max_hp: i32,
    element: Option<Element>,
    verb: &'static str,
    damage: (i32, i32),
    range: i32,
    charges: u32,
    recharge: u32,
    inflict: Option<Inflict>,
    effects: &'static [ExtraEffect],
) -> PartDef {
    PartDef {
        element,
        ranged: Some(NaturalRanged {
            verb,
            damage,
            size: 1,
            kind: if element.is_some() { Elemental } else { Blunt },
            range: RangeDef { min: 1, max: range, falloff: 5.0 },
            charges,
            recharge,
            inflict,
        }),
        ..extra(name, max_hp, 1, effects, 0.0)
    }
}

/// Spec of a leg: the leg, its foot and the index of the part it hangs
/// from.
type Se4Leg = (&'static PartDef, &'static PartDef, usize);

/// A head-rooted body: the head (index 0), then the segments, each on the
/// one before it (1, 2, ...), then the legs (their feet after them) and
/// the extras, each on the head or segment at the index given.
fn se4_body(
    ids: &mut IdGen,
    head: &'static PartDef,
    segs: &[&'static PartDef],
    legs: &[Se4Leg],
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let mut spec = vec![(head, None, Lower)];
    for (i, s) in segs.iter().enumerate() {
        spec.push((*s, Some(i), Lower));
    }
    let first_leg = spec.len();
    spec.extend(legs.iter().map(|(l, _, at)| (*l, Some(*at), Lower)));
    for (i, (_, foot, _)) in legs.iter().enumerate() {
        spec.push((*foot, Some(first_leg + i), Lower));
    }
    spec.extend(extras.iter().map(|(def, at)| (*def, Some(*at), Lower)));
    build(ids, &spec)
}

/// A front segment and `n - 1` coils behind it.
fn se4_chain(front: &'static PartDef, coil: &'static PartDef, n: usize) -> Vec<&'static PartDef> {
    let mut segs = vec![front];
    segs.extend(std::iter::repeat_n(coil, n.saturating_sub(1)));
    segs
}

// Slots.
/// A head holding the body and one extra.
const SE4_HEAD_X: &[Category] = &[S, X];
/// A head holding the body and two extras.
const SE4_HEAD_XX: &[Category] = &[S, X, X];
/// A small serpent's front segment (tier 1-2: four slots).
const SE4_FRONT4: &[Category] = &[H, S, X, X];
/// A small serpent's coil (tier 1-2: four slots).
const SE4_COIL4: &[Category] = &[S, X, X, X];
/// A big serpent's front segment with two extras.
const SE4_FRONT_XX: &[Category] = &[H, S, X, X];
/// A big serpent's coil.
const SE4_COIL: &[Category] = &[S, X];
/// A front segment with four short legs and two extras.
const SE4_FRONT_LLLL: &[Category] = &[H, S, L, L, L, L, X, X];
/// A four-legged body and two extras.
const SE4_FOUR_XX: &[Category] = &[H, L, L, L, L, X, X];
/// A four-legged body and three extras.
const SE4_FOUR_XXX: &[Category] = &[H, L, L, L, L, X, X, X];

// ======================= Tier 2 =======================

// ---- Glass serpent: t2, size 2, Earth. Shatters into pieces that crawl back. ----
// A cousin of the joint snake: it carries the joint snake's rejoining
// sinews (BoneKnit: cut pieces crawl back) and drops a tail shard as a
// decoy; its glassy edges cut whoever strikes it.

pub static GLASS_SERPENT_HEAD: PartDef = head("glass serpent head", SE4_HEAD_X, 14, 2, 6.0, 8, sharp("bite", 4, 6, 2));
pub static GLASS_SERPENT_BODY: PartDef =
    PartDef { element: Some(Earth), ..torso("glass serpent glassy body", 28, 2, SE4_FRONT4, 30) };
pub static GLASS_SERPENT_COIL: PartDef = torso("glass serpent brittle joint", 8, 2, SE4_COIL4, 15);
/// Segment extra: sharp glass edges: melee attackers take 1 sharp. GUESS.
pub static GLASS_SERPENT_EDGES: PartDef =
    extra("glass serpent shard edges", 3, 1, &[Thorns { damage: 1, sharp: true }], 0.5);
/// Tail extra: the tail shard snaps off to take a hit. GUESS.
pub static GLASS_SERPENT_TIP: PartDef = extra("glass serpent tail shard", 3, 1, &[Decoy], 0.5);

pub fn glass_serpent(ids: &mut IdGen) -> Body {
    se4_body(
        ids,
        &GLASS_SERPENT_HEAD,
        &se4_chain(&GLASS_SERPENT_BODY, &GLASS_SERPENT_COIL, 4),
        &[],
        &[
            (&JOINT_SNAKE_KNIT, 0),
            (&SP3_BELLY_SCALES, 1),
            (&SP3_BELLY_SCALES, 2),
            (&GLASS_SERPENT_EDGES, 1),
            (&GLASS_SERPENT_TIP, 4),
        ],
    )
}

// ======================= Tier 3 =======================

// ---- Frost drake: t3, size 3, Water. A small winged drake with a freezing bite. ----

pub static FROST_DRAKE_HEAD: PartDef = head("frost drake head", SE4_HEAD_X, 14, 2, 6.0, 8, sharp("bite", 3, 6, 2));
pub static FROST_DRAKE_TORSO: PartDef =
    PartDef { element: Some(Water), ..torso("frost drake torso", 26, 3, SE4_FOUR_XX, 20) };
pub static FROST_DRAKE_LEG: PartDef = leg("frost drake leg", 4, 2, 14.0, 0.5);
pub static FROST_DRAKE_FOOT: PartDef = foot("frost drake clawed foot", 2, 1, sharp("claw", 1, 1, 1), 0.10);
/// Head extra: rime fangs: its bites chill (Freezing 1 for 3 turns, 50%).
/// A Water part. GUESS.
pub static FROST_DRAKE_FANGS: PartDef = PartDef {
    element: Some(Water),
    ..extra("frost drake rime fangs", 3, 1, &[BiteInflict(Inflict::new(Freezing, 1, 3).with_chance(50))], 0.0)
};

pub fn frost_drake(ids: &mut IdGen) -> Body {
    se4_body(
        ids,
        &FROST_DRAKE_HEAD,
        &[&FROST_DRAKE_TORSO],
        &[(&FROST_DRAKE_LEG, &FROST_DRAKE_FOOT, 1); 4],
        &[(&FROST_DRAKE_FANGS, 0), (&LEATHER_WINGS, 1)],
    )
}

// ======================= Tier 4 =======================

// ---- Nidhogg: t4, size 4, Earth. Gnaws the world tree's roots. Intelligent. ----

pub static NIDHOGG_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..se4_wise_head("nidhogg gnawing head", SE4_HEAD_XX, 12, 2, 6.0, sharp("bite", 4, 6, 2))
};
pub static NIDHOGG_BODY: PartDef =
    PartDef { element: Some(Earth), ..torso("nidhogg root-black body", 44, 4, SE4_FRONT_XX, 35) };
pub static NIDHOGG_COIL: PartDef = torso("nidhogg coil", 13, 3, SE4_COIL, 15);
/// Segment extra: it digs in under the roots: hidden until something is
/// next to it, +2 accuracy on its first strike. GUESS.
pub static NIDHOGG_ROOT_TUNNELS: PartDef =
    PartDef { element: Some(Earth), ..extra("nidhogg root tunnels", 5, 2, &[Burrow], 0.5) };
/// Head extra: the corpse-gnawer: heals 3 per kill or part torn off.
/// GUESS.
pub static NIDHOGG_CORPSE_TEETH: PartDef = extra("nidhogg corpse teeth", 3, 1, &[Feed(3)], 1.0);
/// Tail extra: a heavy tail, lashing 2-4. GUESS.
pub static NIDHOGG_TAIL: PartDef = PartDef { attack: blunt("lash", 3, 5, 2), ..extra("nidhogg tail", 6, 2, &[], 1.0) };

pub fn nidhogg(ids: &mut IdGen) -> Body {
    se4_body(
        ids,
        &NIDHOGG_HEAD,
        &se4_chain(&NIDHOGG_BODY, &NIDHOGG_COIL, 6),
        &[],
        &[
            (&NIDHOGG_CORPSE_TEETH, 0),
            (&NIDHOGG_ROOT_TUNNELS, 1),
            (&SP3_GREAT_BELLY_SCALES, 1),
            (&SP3_BELLY_SCALES, 2),
            (&NIDHOGG_TAIL, 6),
        ],
    )
}

// ======================= Tier 5 =======================

// ---- Fafnir: t5, size 5, Metal. The greedy talking dragon on his gold. ----

pub static FAFNIR_HEAD: PartDef = PartDef {
    element: Some(Metal),
    affinity_only: true,
    ..se4_wise_head("fafnir head", SE4_HEAD_XX, 20, 3, 6.0, sharp("bite", 5, 8, 3))
};
pub static FAFNIR_TORSO: PartDef =
    PartDef { element: Some(Metal), ..torso("fafnir gold-crusted torso", 44, 5, SE4_FOUR_XXX, 30) };
pub static FAFNIR_LEG: PartDef = leg("fafnir leg", 8, 3, 16.0, 0.4);
pub static FAFNIR_FOOT: PartDef = foot("fafnir clawed foot", 4, 2, sharp("claw", 1, 3, 2), 0.10);
/// Head extra: venom breath, 4 tiles, 2 charges, every 7 turns, 1-3;
/// poisons 2 for 4 turns. Plain, not Metal: poisons other than the wood
/// rots carry no element (`el_review_tests`). GUESS.
pub static FAFNIR_VENOM_BREATH: PartDef =
    se4_breath("fafnir venom gland", 5, None, "breathe", (1, 3), 4, 2, 7, Some(Inflict::new(Poison, 2, 4)), &[]);
/// Head extra: the helm of awe: foes within 2 tiles may be frightened.
/// GUESS.
pub static FAFNIR_HELM_OF_AWE: PartDef =
    extra("fafnir helm of awe", 4, 1, &[Aura(2, Inflict::new(Frightened, 20, 1))], 0.0);
/// Torso extra: a hide soaked in its own venom: immune to poison, +1
/// protection. GUESS.
pub static FAFNIR_VENOM_HIDE: PartDef = extra("fafnir venom-soaked hide", 6, 2, &[PoisonProof, Protection(1)], 1.0);

pub fn fafnir(ids: &mut IdGen) -> Body {
    se4_body(
        ids,
        &FAFNIR_HEAD,
        &[&FAFNIR_TORSO],
        &[(&FAFNIR_LEG, &FAFNIR_FOOT, 1); 4],
        &[(&FAFNIR_VENOM_BREATH, 0), (&FAFNIR_HELM_OF_AWE, 0), (&FAFNIR_VENOM_HIDE, 1)],
    )
}

// ---- Ryujin: t5, size 5, Water. The dragon king of the sea. Intelligent. ----

pub static RYUJIN_HEAD: PartDef = PartDef {
    element: Some(Water),
    affinity_only: true,
    ..se4_wise_head("ryujin head", SE4_HEAD_XX, 20, 3, 6.0, sharp("bite", 5, 8, 3))
};
pub static RYUJIN_BODY: PartDef =
    PartDef { element: Some(Water), ..torso("ryujin pearl-scaled body", 26, 5, SE4_FRONT_LLLL, 30) };
pub static RYUJIN_COIL: PartDef = torso("ryujin coil", 20, 4, SE4_COIL, 30);
pub static RYUJIN_LEG: PartDef = leg("ryujin leg", 7, 3, 12.0, 0.4);
pub static RYUJIN_FOOT: PartDef = foot("ryujin clawed foot", 3, 2, sharp("claw", 1, 3, 2), 0.10);
/// Head extra: the tide jewels: a wave, 5 tiles, 2 charges, every 7
/// turns, 1-3; freezing 1 for 3 turns, and its hits knock back 2. GUESS.
pub static RYUJIN_TIDE_JEWELS: PartDef = se4_breath(
    "ryujin tide jewels",
    5,
    Some(Water),
    "surge",
    (1, 3),
    5,
    2,
    7,
    Some(Inflict::new(Freezing, 1, 3)),
    &[Knockback(2)],
);
/// Segment extra: the sea feeds its king: Water hits heal it. GUESS.
pub static RYUJIN_SEA_HEART: PartDef =
    PartDef { element: Some(Water), ..extra("ryujin sea heart", 5, 1, &[ElementFed, Swims], 0.5) };

pub fn ryujin(ids: &mut IdGen) -> Body {
    se4_body(
        ids,
        &RYUJIN_HEAD,
        &se4_chain(&RYUJIN_BODY, &RYUJIN_COIL, 4),
        &[(&RYUJIN_LEG, &RYUJIN_FOOT, 1); 4],
        &[(&RYUJIN_TIDE_JEWELS, 0), (&RYUJIN_SEA_HEART, 1), (&SP3_GREAT_BELLY_SCALES, 2)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::roster::Group;
    use crate::game::Species;

    /// The five species with their glyph, size class and whether they are
    /// tier 3 intelligence.
    const SE4_ROSTER: [(Species, char, i32, bool); 5] = [
        (Species::GlassSerpent, 's', 2, false),
        (Species::FrostDrake, 'd', 3, false),
        (Species::Nidhogg, 'N', 4, true),
        (Species::Fafnir, 'F', 5, true),
        (Species::Ryujin, 'R', 5, true),
    ];

    #[test]
    fn se4_species_build_with_glyph_size_and_intelligence() {
        let mut ids = IdGen::default();
        for (s, glyph, size, t3) in SE4_ROSTER {
            let b = s.body(&mut ids);
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}", s.name());
            assert_eq!(s.glyph(), glyph, "{}", s.name());
            assert_eq!(b.size_class(), size, "{}", s.name());
            assert_eq!(s.bold(), size == 5, "{}", s.name());
            assert_eq!(s.group(), Group::Serpent, "{}", s.name());
            assert_eq!(b.intelligence_tier() == 3, t3, "{}", s.name());
            for p in &b.parts {
                assert_eq!(p.slot_kinds, p.def.slots, "{}: {} grew a slot", s.name(), p.name());
            }
        }
    }

    #[test]
    fn se4_mechanics_sit_on_the_right_parts() {
        let mut ids = IdGen::default();
        let glass = glass_serpent(&mut ids);
        assert!(glass.parts.iter().any(|p| p.def.extra.contains(&BoneKnit { turns: 5, heads_only: false })));
        assert!(glass.parts.iter().any(|p| p.def.extra.contains(&Decoy)));
        assert!(nidhogg(&mut ids).parts.iter().any(|p| p.def.extra.contains(&Burrow)));
        assert!(FROST_DRAKE_FANGS.extra.iter().any(|e| matches!(e, BiteInflict(i) if i.kind == Freezing)));
        assert!(fafnir(&mut ids).ranged_attacks().iter().any(|a| a.verb == "breathe"));
        assert!(ryujin(&mut ids).ranged_attacks().iter().any(|a| a.verb == "surge"));
    }
}
