//! Elementals, constructs and oddities, creature batch 4 (groups to 75, Chig 2026-12-21).
//!
//! Five new species: the paper crane (tier 1), the animated chandelier
//! and the living grimoire (tier 3), the clockwork oracle (tier 4) and
//! the mycelial mind (tier 5). The grimoire, the oracle and the mind
//! have tier 3 intelligence (a head of intelligence 12): they are loner
//! or guardian only (`mutate::natural_tier3`) and get the tier 3 behaviours
//! for free (called shots, rally, retreat and heal, pick their fights:
//! src/game/tier3_ai.rs). No new rules: every effect is an existing
//! `ExtraEffect`, status or element. Every number is a GUESS, tuned in
//! the bump sim to the power tiers.

use crate::body::*;
use crate::creatures::parts::*;

use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use DamageType::{Blunt, Elemental, Sharp};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// An upper limb ending in a hand slot: name, HP, size, accuracy.
const fn handed_arm(name: &'static str, max_hp: i32, size: i32, accuracy: f32) -> PartDef {
    PartDef {
        name,
        category: Category::Limb,
        natural: Upper,
        max_hp,
        size,
        slots: END_SLOT,
        upper_accuracy: accuracy,
        lower_speed: 10.0,
        lower_evasion: 0.3,
        ..BLANK
    }
}

/// An extra with an attack of its own.
const fn plain_striking_extra(
    name: &'static str,
    max_hp: i32,
    size: i32,
    attack: Option<AttackDef>,
    effects: &'static [ExtraEffect],
    point_bonus: f32,
) -> PartDef {
    PartDef { attack, ..extra(name, max_hp, size, effects, point_bonus) }
}

/// A size 1 shot: verb, damage, kind, range, charges, recharge, status.
const fn small_shot(
    verb: &'static str,
    damage: (i32, i32),
    kind: DamageType,
    max: i32,
    charges: u32,
    recharge: u32,
    inflict: Option<Inflict>,
) -> NaturalRanged {
    NaturalRanged {
        verb,
        damage,
        size: 1,
        kind,
        range: RangeDef { min: 1, max, falloff: 5.0 },
        charges,
        recharge,
        inflict,
    }
}

/// A size 1 extra that is a shot (plus any effects of its own).
const fn small_shooting_extra(
    name: &'static str,
    max_hp: i32,
    shot: NaturalRanged,
    effects: &'static [ExtraEffect],
    point_bonus: f32,
) -> PartDef {
    PartDef { ranged: Some(shot), ..extra(name, max_hp, 1, effects, point_bonus) }
}

/// The part with an element.
const fn of_element(e: Element, d: PartDef) -> PartDef {
    PartDef { element: Some(e), ..d }
}

/// The part naturally armored, paying the armour bonus.
const fn naturally_armoured(d: PartDef) -> PartDef {
    PartDef { armored: true, point_bonus: d.point_bonus + 0.5, ..d }
}

// ======================================================================
// Tier 1
// ======================================================================

// ---- Paper crane: tier 1, size 1, prey, wood. Fast and fragile. ----

/// Paper burns: every part is wood, so fire hits it harder and sets it
/// burning more easily (the element chart: wood feeds fire). GUESS.
pub static PAPER_CRANE_BEAK: PartDef =
    of_element(Element::Wood, head("paper crane beak", &[S, X], 3, 1, 5.0, 8, hit("peck", 1, 2, 1, Sharp)));
pub static PAPER_CRANE_BODY: PartDef = of_element(Element::Wood, torso("paper crane body", 5, 1, &[H, L, L, X], 20));
/// Head extra: folded paper wings, +25 speed and +2 evasion, but they
/// tear (hits on them deal 2 more). GUESS.
pub static FOLDED_WINGS: PartDef = of_element(
    Element::Wood,
    extra("folded paper wings", 2, 1, &[Speed(25.0), Evasion(2.0), Fragile(2), Flies(2)], 0.5),
);
/// Torso extra: a crease of dry paper, hard for small things to strike
/// (+2 evasion vs size 1), but its bane follows the chart and the
/// rustle gives it away (+2 tiles noticed). GUESS.
pub static DRY_CREASE: PartDef = of_element(
    Element::Wood,
    extra("dry paper crease", 1, 1, &[SmallEvasion(2.0), ElementBane(1), Conspicuous(2)], 0.5),
);

/// Paper crane: a folded bird with paper wings, all of it tinder.
pub fn paper_crane(ids: &mut IdGen) -> Body {
    assemble(ids, &PAPER_CRANE_BEAK, &PAPER_CRANE_BODY, &[], &[(&FOLDED_WINGS, 0), (&DRY_CREASE, 1)])
}

// ======================================================================
// Tier 3
// ======================================================================

// ---- Animated chandelier: tier 3, size 3, neutral, fire. ----

/// The ceiling hook it hangs from; no bite. GUESS.
pub static CHANDELIER_HOOK: PartDef = head("chandelier hook", &[S], 14, 1, 5.0, 6, None);
/// Armour 1: a brass ring. GUESS.
pub static CHANDELIER_RING: PartDef = naturally_armoured(torso("chandelier ring", 30, 3, &[H, X, X, X], 25));
/// Torso extra: a ring of burning candles it swings; each hit may set
/// the target burning (40%). GUESS.
pub static SWINGING_CANDLES: PartDef = of_element(
    Element::Fire,
    plain_striking_extra(
        "swinging candles",
        4,
        1,
        hit("swing", 12, 16, 1, Blunt),
        &[StrikeInflict(Inflict::new(Burning, 1, 3).with_chance(40))],
        0.0,
    ),
);
/// Torso extra: its chain, which whips. It drops from the ceiling onto its prey (a
/// leap of 3 tiles every 6 turns) and a falling bump hits 3 harder.
/// GUESS.
pub static CHANDELIER_CHAIN: PartDef =
    plain_striking_extra("chandelier chain", 4, 1, hit("whip", 5, 8, 1, Blunt), &[Leap(3, 6), Charge(3)], 0.5);
/// Torso extra: dripping wax; things that strike it may burn (30%).
/// Water douses it (its bane by the chart). GUESS.
pub static DRIPPING_WAX: PartDef = of_element(
    Element::Fire,
    extra("dripping wax", 3, 1, &[OnStruck(Inflict::new(Burning, 1, 2).with_chance(30)), ElementBane(1)], 0.0),
);

/// Animated chandelier: a brass ring of swinging candles on a chain.
pub fn animated_chandelier(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CHANDELIER_HOOK,
        &CHANDELIER_RING,
        &[],
        &[(&SWINGING_CANDLES, 1), (&CHANDELIER_CHAIN, 1), (&DRIPPING_WAX, 1)],
    )
}

// ---- Living grimoire: tier 3, size 2, neutral. Intelligent. ----

/// A spellbook that flies and casts, intelligence 12 (tier 3
/// behaviours, loner or guardian only). Its covers snap shut on whatever
/// comes close. GUESS.
pub static GRIMOIRE_COVERS: PartDef = PartDef {
    intelligence: DRAGON_INTELLIGENCE,
    ..head("grimoire covers", &[S], 12, 1, 5.0, 10, hit("snap", 3, 5, 1, Sharp))
};
/// The bound pages, which take most hits. GUESS.
pub static GRIMOIRE_BINDING: PartDef = torso("grimoire binding", 26, 2, &[H, X, X, X, X], 30);
/// Core extra: a page of fire, a firebolt, 5 tiles, two charges, back
/// every 6 turns, may set the target burning; up close it sears. GUESS.
pub static FIRE_PAGE: PartDef = of_element(
    Element::Fire,
    PartDef {
        attack: hit("sear", 6, 9, 1, Blunt),
        ..small_shooting_extra(
            "fire page",
            4,
            small_shot("firebolt", (2, 4), Elemental, 5, 2, 6, Some(Inflict::new(Burning, 1, 3).with_chance(50))),
            &[],
            0.0,
        )
    },
);
/// Core extra: a page of frost, a frostbolt, 5 tiles, two charges, may
/// chill the target; up close it chills. GUESS.
pub static FROST_PAGE: PartDef = of_element(
    Element::Water,
    PartDef {
        attack: hit("chill", 6, 9, 1, Blunt),
        ..small_shooting_extra(
            "frost page",
            4,
            small_shot("frostbolt", (2, 4), Elemental, 5, 2, 6, Some(Inflict::new(Freezing, 1, 3).with_chance(50))),
            &[],
            0.0,
        )
    },
);
/// Core extra (shared rule, hex): a page of curses, one random status
/// on what it hits, 5 tiles. GUESS.
pub static CURSE_PAGE: PartDef = of_element(
    Element::Wood,
    small_shooting_extra("curse page", 4, small_shot("hex", (1, 2), Elemental, 5, 3, 6, None), &[Hex(5)], 0.5),
);
/// Core extra: fluttering pages it flies on, +20 speed and +2 evasion;
/// they tear (hits on them deal 2 more). GUESS.
pub static FLUTTERING_PAGES: PartDef = extra("fluttering pages", 3, 1, &[Speed(20.0), Evasion(2.0), Fragile(2)], 0.5);

/// Living grimoire: flying covers that cast fire, frost and curses.
pub fn living_grimoire(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &GRIMOIRE_COVERS,
        &GRIMOIRE_BINDING,
        &[],
        &[(&FIRE_PAGE, 1), (&FROST_PAGE, 1), (&CURSE_PAGE, 1), (&FLUTTERING_PAGES, 1)],
    )
}

// ======================================================================
// Tier 4
// ======================================================================

// ---- Clockwork oracle: tier 4, size 3, neutral, metal. Intelligent. ----

/// A brass thinking machine, intelligence 12 (tier 3 behaviours: it
/// calls its shots at your weakest part). Armored brass, no bite.
/// GUESS.
pub static ORACLE_DOME: PartDef = PartDef {
    intelligence: DRAGON_INTELLIGENCE,
    ..naturally_armoured(of_element(Element::Metal, head("oracle dome", &[S, X], 16, 2, 5.0, 10, None)))
};
pub static ORACLE_CABINET: PartDef =
    naturally_armoured(of_element(Element::Metal, torso("oracle cabinet", 36, 3, &[H, L, L, L, L, X, X], 25)));
pub static ORACLE_ARM: PartDef = handed_arm("oracle arm", 7, 2, 1.5);
/// Pincers that pinch. GUESS.
pub static ORACLE_PINCERS: PartDef = hand("oracle pincers", 4, 2, hit("pinch", 6, 9, 2, Sharp), 0.10, 1);
pub static ORACLE_LEG: PartDef = leg("oracle leg", 7, 2, 12.0, 0.3);
pub static ORACLE_FOOT: PartDef = foot("oracle foot", 3, 2, None, 0.10);
/// Head extra: ground lenses: it reckons every angle (+2 accuracy, +2
/// vision), which pays back a called shot's penalty. GUESS.
pub static RECKONING_LENSES: PartDef = extra("reckoning lenses", 4, 1, &[Accuracy(2.0), Vision(2)], 1.0);
/// Torso extra: a difference engine; the first hit each turn deals 1
/// less, no poison takes; fire is its bane (by the chart). GUESS.
pub static DIFFERENCE_ENGINE: PartDef = of_element(
    Element::Metal,
    extra("difference engine", 5, 1, &[FirstHitArmour(1), PoisonProof, ElementBane(1)], 1.0),
);
/// Torso extra: a brass bolt it fires from a spring, 5 tiles, two
/// charges, back every 6 turns. GUESS.
pub static SPRING_BOLT: PartDef =
    small_shooting_extra("oracle spring bolt", 4, small_shot("shoot", (2, 4), Sharp, 5, 2, 6, None), &[], 0.0);

/// Clockwork oracle: a brass cabinet on two legs, pincers, lenses, an
/// engine and a spring bolt.
pub fn clockwork_oracle(ids: &mut IdGen) -> Body {
    let arm = (&ORACLE_ARM, Some(&ORACLE_PINCERS), Upper);
    let leg = (&ORACLE_LEG, Some(&ORACLE_FOOT), Lower);
    assemble(
        ids,
        &ORACLE_DOME,
        &ORACLE_CABINET,
        &[arm, arm, leg, leg],
        &[(&RECKONING_LENSES, 0), (&DIFFERENCE_ENGINE, 1), (&SPRING_BOLT, 1)],
    )
}

// ======================================================================
// Tier 5
// ======================================================================

// ---- Mycelial mind: tier 5, size 4, neutral, wood. Intelligent. ----

/// The knot at the heart of a fungal network, intelligence 12 (tier 3
/// behaviours: its rally calls the other fungi in the room to hunt you).
/// GUESS.
pub static MYCELIAL_KNOT: PartDef = PartDef {
    intelligence: DRAGON_INTELLIGENCE,
    ..of_element(Element::Wood, head("mycelial knot", &[S, X], 24, 2, 5.0, 12, hit("smother", 3, 5, 2, Blunt)))
};
/// The network spread across the floor. GUESS.
pub static MYCELIAL_MAT: PartDef = of_element(Element::Wood, torso("mycelial mat", 60, 4, &[H, X, X, X, X], 30));
/// Head extra: it thinks through the whole network (+3 vision) and
/// regrows 2 HP. GUESS.
pub static HYPHAL_NETWORK: PartDef = extra("hyphal network", 6, 1, &[Vision(3), Regen(2)], 1.0);
/// Torso extra: a spore vent that sprays, 4 tiles, two charges, back every 5
/// turns, may set the target rotting. GUESS.
pub static SPORE_VENT: PartDef = of_element(
    Element::Wood,
    small_shooting_extra(
        "spore vent",
        6,
        small_shot("spray", (2, 4), Elemental, 4, 2, 5, Some(Inflict::new(Rotting, 1, 3).with_chance(40))),
        &[],
        0.0,
    ),
);
/// Torso extra: fruiting caps that lash and, every 5 turns, puff poison
/// at everything within 2 tiles. GUESS.
pub static FRUITING_CAPS: PartDef = plain_striking_extra(
    "fruiting caps",
    6,
    1,
    hit("lash", 8, 12, 1, Blunt),
    &[Burst(2, 5, Inflict::new(Poison, 1, 3))],
    0.5,
);
/// Torso extra: threads that grab and hold (1 a turn). GUESS.
pub static HYPHAL_TENDRILS: PartDef =
    plain_striking_extra("hyphal tendrils", 6, 1, hit("entangle", 6, 9, 1, Blunt), &[Grab { damage: 1 }], 1.0);
/// Torso extra: it creeps fast along its threads (+25 speed); its bane
/// follows the chart. GUESS.
pub static CREEPING_THREADS: PartDef = extra("creeping threads", 6, 1, &[Speed(25.0), ElementBane(1)], 1.0);

/// Mycelial mind: a fungal network with a thinking knot, spores, caps
/// and grasping tendrils.
pub fn mycelial_mind(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &MYCELIAL_KNOT,
        &MYCELIAL_MAT,
        &[],
        &[(&HYPHAL_NETWORK, 0), (&SPORE_VENT, 1), (&FRUITING_CAPS, 1), (&HYPHAL_TENDRILS, 1), (&CREEPING_THREADS, 1)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn od4_t3_minds_are_tier_3() {
        for d in [&GRIMOIRE_COVERS, &ORACLE_DOME, &MYCELIAL_KNOT] {
            assert!(d.intelligence >= DRAGON_INTELLIGENCE, "{}", d.name);
        }
        for d in [&PAPER_CRANE_BEAK, &CHANDELIER_HOOK] {
            assert!(d.intelligence < DRAGON_INTELLIGENCE, "{}", d.name);
        }
    }

    #[test]
    fn od4_paper_crane_is_all_wood() {
        for d in [&PAPER_CRANE_BEAK, &PAPER_CRANE_BODY, &FOLDED_WINGS, &DRY_CREASE] {
            assert_eq!(d.element, Some(Element::Wood), "{}", d.name);
        }
    }
}
