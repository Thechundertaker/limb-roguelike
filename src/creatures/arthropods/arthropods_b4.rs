//! Arthropods, creature batch 4 (groups to 75, Chig 2026-12-21): five
//! insects and spiders with a tier 3 mind (head intelligence 12), the
//! arthropods' first natural tier 3 creatures. Each one is a loner or
//! guardian only (`mutate::natural_tier3`) and gets the automatic tier 3
//! behaviours (src/game/tier3_ai.rs): rally the room, retreat and heal,
//! called shots, pick its fights.
//!
//! - giant ant queen (tier 4): a huge slow queen whose brood chamber lays
//!   giant ants as she fights (`Brood`).
//! - giant bee queen (tier 3): flies, a smooth stinger she can use again
//!   and again, royal jelly that heals her.
//! - giant portia spider (tier 3): a leaping, venomous jumping spider that
//!   looks like a heap of debris until something is next to it.
//! - giant termite king (tier 4): armoured, digs in (`Burrow`).
//! - sacred scarab (tier 5): a Fire beetle with a very heavy shell that
//!   charges with a burning sun ball.
//!
//! Bodies are head-rooted like batch 3's. No new rules. Every number is a
//! GUESS, tuned in the bump sim (docs/balance/).

use crate::body::*;
use crate::creatures::arthropods_b3::EIGHT_EYES;
use crate::creatures::arthropods_first::BEETLE_WINGS;
use crate::creatures::parts::*;
use crate::creatures::{ANTENNAE, GAUZY_WINGS};
use crate::element::Element;
use crate::game::Species;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;

// ---- Slot lists (suffixed _AR4: shared names clash between groups) ----

/// A head that holds its torso and one extra.
const HEAD_X1_AR4: &[Category] = &[S, X];
/// Six limbs, one extra.
const SIX_X1_AR4: &[Category] = &[H, L, L, L, L, L, L, X];
/// Six limbs, two extras.
const SIX_X2_AR4: &[Category] = &[H, L, L, L, L, L, L, X, X];
/// Eight limbs, one extra.
const EIGHT_X1_AR4: &[Category] = &[H, L, L, L, L, L, L, L, L, X];

/// A tier 3 mind: total intelligence 12 makes intelligence tier 3
/// (`INTELLIGENCE_TIER_3`), like the dragon's head.
const AR4_MIND: f32 = DRAGON_INTELLIGENCE;

// ---- Giant ant queen: tier 4, size 4, neutral, T3. ----

pub static ANT_QUEEN_HEAD: PartDef =
    smart_head("giant ant queen head", HEAD_X1_AR4, 16, 2, 6.0, 6, AR4_MIND, hit("bite", 4, 6, 2, DamageType::Sharp));
/// A swollen egg-laden gaster. GUESS.
pub static ANT_QUEEN_GASTER: PartDef = torso("giant ant queen swollen gaster", 52, 4, SIX_X2_AR4, 30);
/// Slow: she hardly ever leaves the nest. GUESS.
pub static ANT_QUEEN_LEG: PartDef = bare_leg("giant ant queen leg", 6, 2, 9.0, 0.2);
/// Torso extra: the brood chamber. The first time she drops under 60% of
/// her HP, 3 giant ants hatch next to her. GUESS.
pub static ANT_BROOD_CHAMBER: PartDef =
    PartDef { size: 2, ..extra("ant brood", 4, 1, &[Brood { pct: 60, torso: false, young: Species::GiantAnt }], 1.0) };

/// Torso extra: a queen ant's sting; a hit poisons 1 a turn for 3 turns.
/// GUESS.
pub static ANT_QUEEN_STING: PartDef = PartDef {
    attack: hit("sting", 4, 6, 2, DamageType::Sharp),
    ..extra("queen ant sting", 3, 1, &[StrikeInflict(Inflict::new(Poison, 1, 3))], 0.0)
};

/// Giant ant queen: a smart head with antennae, a swollen gaster on six
/// slow legs, a sting, a brood chamber that lays giant ants.
pub fn giant_ant_queen(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &ANT_QUEEN_HEAD,
        &ANT_QUEEN_GASTER,
        &[(&ANT_QUEEN_LEG, 6)],
        &[],
        &[(&ANTENNAE, 0), (&ANT_QUEEN_STING, 1), (&ANT_BROOD_CHAMBER, 1)],
    )
}

// ---- Giant bee queen: tier 3, size 2, neutral, T3. ----

pub static BEE_QUEEN_HEAD: PartDef =
    smart_head("giant bee queen head", HEAD_X1_AR4, 10, 1, 6.0, 8, AR4_MIND, hit("bite", 2, 4, 1, DamageType::Sharp));
pub static BEE_QUEEN_ABDOMEN: PartDef = torso("giant bee queen long abdomen", 28, 2, SIX_X2_AR4, 30);
pub static BEE_QUEEN_LEG: PartDef = bare_leg("giant bee queen leg", 2, 1, 10.0, 0.6);
/// Torso extra: a queen's stinger has no barbs, so she stings again and
/// again; a hit poisons 1 a turn for 3 turns. GUESS.
pub static SMOOTH_STINGER: PartDef = PartDef {
    attack: hit("sting", 4, 6, 1, DamageType::Sharp),
    ..extra("smooth stinger", 2, 1, &[StrikeInflict(Inflict::new(Poison, 1, 3))], 0.0)
};
/// Head extra: royal jelly, regen 1. GUESS.
pub static ROYAL_JELLY: PartDef = extra("royal jelly", 2, 1, &[Regen(1)], 0.0);

/// Giant bee queen: a smart head fed on royal jelly, a long abdomen on six
/// legs, gauzy wings and a smooth stinger.
pub fn giant_bee_queen(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &BEE_QUEEN_HEAD,
        &BEE_QUEEN_ABDOMEN,
        &[(&BEE_QUEEN_LEG, 6)],
        &[],
        &[(&ROYAL_JELLY, 0), (&GAUZY_WINGS, 1), (&SMOOTH_STINGER, 1)],
    )
}

// ---- Giant portia spider: tier 3, size 2, predator, T3. ----

/// Venom fangs: bites poison 1 a turn for 3 turns. GUESS.
pub static PORTIA_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 1, 3))],
    point_bonus: 0.5,
    ..smart_head(
        "giant portia spider head",
        HEAD_X1_AR4,
        8,
        1,
        6.0,
        8,
        AR4_MIND,
        hit("bite", 5, 7, 1, DamageType::Sharp),
    )
};
pub static PORTIA_ABDOMEN: PartDef = torso("giant portia spider abdomen", 30, 2, EIGHT_X1_AR4, 30);
pub static PORTIA_LEG: PartDef = bare_leg("giant portia spider leg", 2, 1, 11.0, 0.4);
/// The hind pair: it leaps up to 3 tiles onto prey every 4 turns. GUESS.
pub static PORTIA_HIND_LEG: PartDef =
    PartDef { extra: &[Leap(3, 4)], point_bonus: 0.5, ..bare_leg("giant portia spider hind leg", 2, 1, 14.0, 0.4) };
/// Torso extra: tufts that make it look like a heap of debris until
/// something is next to it (`Mimicry`). Priced like orchid petals. GUESS.
pub static DETRITUS_TUFTS: PartDef = extra("detritus tufts", 2, 1, &[Mimicry], 1.0);

/// Giant portia spider: eight eyes, venom fangs, six legs and two leaping
/// hind legs, debris tufts that hide it.
pub fn giant_portia_spider(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &PORTIA_HEAD,
        &PORTIA_ABDOMEN,
        &[(&PORTIA_LEG, 6), (&PORTIA_HIND_LEG, 2)],
        &[],
        &[(&EIGHT_EYES, 0), (&DETRITUS_TUFTS, 1)],
    )
}

// ---- Giant termite king: tier 4, size 3, neutral, T3. ----

pub static TERMITE_KING_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..smart_head(
        "giant termite king head",
        HEAD_X1_AR4,
        14,
        2,
        5.0,
        5,
        AR4_MIND,
        hit("bite", 4, 7, 2, DamageType::Sharp),
    )
};
/// Armoured thorax: armour 3 (armored, and 2 more off hits on any torso).
/// GUESS.
pub static TERMITE_KING_THORAX: PartDef = PartDef {
    armored: true,
    extra: &[TorsoArmour(2)],
    point_bonus: 1.5,
    ..torso("giant termite king armoured thorax", 28, 3, SIX_X1_AR4, 30)
};
pub static TERMITE_KING_LEG: PartDef = bare_leg("giant termite king leg", 12, 1, 14.0, 0.3);
/// Torso extra: mound clay. Out of sight it digs in (`Burrow`). Earth.
/// Priced like digging spurs. GUESS.
pub static MOUND_CLAY: PartDef = PartDef { element: Some(Element::Earth), ..extra("clay mound", 3, 1, &[Burrow], 0.5) };

/// Giant termite king: an armoured smart head with antennae, an armoured
/// thorax on six legs, mound clay it burrows in.
pub fn giant_termite_king(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &TERMITE_KING_HEAD,
        &TERMITE_KING_THORAX,
        &[(&TERMITE_KING_LEG, 6)],
        &[],
        &[(&ANTENNAE, 0), (&MOUND_CLAY, 1)],
    )
}

// ---- Sacred scarab: tier 5, size 5, neutral, Fire, T3. ----

pub static SCARAB_HEAD: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..smart_head("sacred scarab head", HEAD_X1_AR4, 20, 3, 5.0, 8, AR4_MIND, hit("butt", 5, 7, 3, DamageType::Blunt))
};
/// A very heavy sun shell: armour 4 (armored, and 3 more off hits on any
/// torso). Fire. GUESS.
pub static SCARAB_SHELL: PartDef = PartDef {
    element: Some(Element::Fire),
    armored: true,
    extra: &[TorsoArmour(3)],
    point_bonus: 2.0,
    ..torso("sacred scarab sun shell", 48, 5, SIX_X2_AR4, 30)
};
/// Toothed digging legs that kick. GUESS.
pub static SCARAB_LEG: PartDef =
    PartDef { attack: hit("kick", 1, 2, 2, DamageType::Blunt), ..bare_leg("sacred scarab leg", 6, 3, 12.0, 0.1) };
/// Torso extra: the sun ball it rolls. A charge hits 3 harder and sets the
/// target burning 2 a turn for 3 turns. Fire. GUESS.
pub static SUN_BALL: PartDef = PartDef {
    element: Some(Element::Fire),
    size: 2,
    ..extra("sun ball", 6, 1, &[Charge(3), ChargeInflict(Inflict::new(Burning, 2, 3))], 0.5)
};

/// Sacred scarab: an armoured smart head, a very heavy Fire shell on six
/// legs, the sun ball it charges with, beetle wings.
pub fn sacred_scarab(ids: &mut IdGen) -> Body {
    assemble_arthropod(
        ids,
        &SCARAB_HEAD,
        &SCARAB_SHELL,
        &[(&SCARAB_LEG, 6)],
        &[],
        &[(&SUN_BALL, 1), (&BEETLE_WINGS, 1)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::bugs::tests::{check_body, print_stats};

    /// Each species with its glyph and size class.
    const ARTHROPODS_B4: [(Species, char, i32); 5] = [
        (Species::GiantAntQueen, 'Q', 4),
        (Species::GiantBeeQueen, 'q', 2),
        (Species::GiantPortiaSpider, 's', 2),
        (Species::GiantTermiteKing, 'k', 3),
        (Species::SacredScarab, 'S', 5),
    ];

    #[test]
    fn arthropods_b4_build_with_their_glyph_size_an_extra_and_a_tier_3_mind() {
        let mut ids = IdGen::default();
        for (s, glyph, size) in ARTHROPODS_B4 {
            let b = s.body(&mut ids);
            check_body(s.name(), &b, size);
            assert_eq!(s.glyph(), glyph, "{}: glyph", s.name());
            assert_eq!(s.bold(), size >= 5, "{}: bold", s.name());
            assert_eq!(s.group(), crate::creatures::roster::Group::Arthropod, "{}: group", s.name());
            assert_eq!(b.intelligence_tier(), 3, "{}: intelligence tier", s.name());
            assert!(crate::mutate::natural_tier3(s), "{}: natural tier 3", s.name());
            print_stats(s.name(), &b);
        }
    }

    #[test]
    fn arthropods_b4_parts_are_in_the_catalogue() {
        let mut ids = IdGen::default();
        for (s, _, _) in ARTHROPODS_B4 {
            for p in &s.body(&mut ids).parts {
                assert!(
                    ALL_PARTS.iter().any(|d| std::ptr::eq(*d, p.def)),
                    "{}: {} not in ALL_PARTS",
                    s.name(),
                    p.name()
                );
            }
        }
    }

    #[test]
    fn arthropods_b4_rule_extras_sit_on_the_right_part() {
        let has = |d: &PartDef, e: ExtraEffect| d.extra.contains(&e);
        assert!(has(&ANT_BROOD_CHAMBER, Brood { pct: 60, torso: false, young: Species::GiantAnt }));
        assert!(has(&MOUND_CLAY, Burrow));
        assert!(has(&DETRITUS_TUFTS, Mimicry));
        assert!(SMOOTH_STINGER.attack.is_some() && !has(&SMOOTH_STINGER, OneShot));
        assert!(has(&SUN_BALL, Charge(3)) && SUN_BALL.element == Some(Element::Fire));
        let mut ids = IdGen::default();
        assert_eq!(giant_portia_spider(&mut ids).leap(), Some((3, 4)));
        let scarab = sacred_scarab(&mut ids);
        let shell = scarab.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
        assert_eq!(scarab.protection(shell.id), 4);
    }
}
