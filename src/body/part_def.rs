//! `PartDef`, the template a part is made from, and its point value.

use super::*;

/// The fixed template for a kind of part.
#[derive(Clone, Debug)]
pub struct PartDef {
    pub name: &'static str,
    pub category: Category,
    pub max_hp: i32,
    /// Size on the 1 to 5 scale; used for aimed hits and for weighting where
    /// random hits land.
    pub size: i32,
    /// The slot the part is built for. For limbs this picks the human
    /// baseline for point values (arms Upper, legs Lower); for appendages
    /// likewise (hand-like Upper, foot-like Lower).
    pub natural: LimbPos,
    /// Empty slots the part comes with, by the category each one takes.
    pub slots: &'static [Category],
    // Heads.
    pub accuracy: f32,
    pub vision: i32,
    /// Head intelligence (enemy AI handoff, 2026-12-15). 0 here means
    /// "an ordinary animal head" (`ANIMAL_INTELLIGENCE`); see
    /// `PartDef::intel`. A creature's intelligence is the sum over all
    /// its heads.
    pub intelligence: f32,
    // Structural.
    /// Percent chance to pull a hit aimed elsewhere onto this part.
    pub redirect: i32,
    // Limbs.
    pub upper_accuracy: f32,
    pub lower_damage: f32,
    pub lower_speed: f32,
    pub lower_evasion: f32,
    // Appendages (and some heads).
    pub attack: Option<AttackDef>,
    /// Effectiveness bonus to the limb it sits on, e.g. 0.1 = +10%.
    pub upper_eff: f32,
    pub lower_eff: f32,
    pub evasion_mod: f32,
    pub grasping: bool,
    /// Hand size for holding weapons (grasping appendages only): a weapon
    /// of size S needs (biggest grip + extra hands) >= S. Separate from
    /// `size`, which is how big a target the part is. GUESS: human hand 2.
    pub grip: i32,
    /// A natural ranged attack (spit from a head, say).
    pub ranged: Option<NaturalRanged>,
    /// Armored parts take 1 less damage per hit. GUESS.
    pub armored: bool,
    // Extras.
    /// What the part does as an extra: every effect applies while it is on
    /// a body. Empty for parts that are not extras.
    pub extra: &'static [ExtraEffect],
    /// Points added to the stat-based value for a part that performs
    /// better than its stats compare (armour, strong extras). In steps of
    /// 0.5. GUESS per part.
    pub point_bonus: f32,
    /// The part's element (elemental damage handoff, section 2-3): its
    /// attack, shot, thorns and inflicts carry it (unless a weapon is
    /// held), and it gives the body affinity equal to its size. None for
    /// neutral parts.
    pub element: Option<Element>,
    /// The part gives affinity only: its own attack, shot, thorns and
    /// inflicts stay neutral (a dragon's head resists fire, its bite is a
    /// plain bite). Handoff section 3 [guess, two fields].
    pub affinity_only: bool,
    /// An alien part, and how much of it this template gives: all of it on
    /// the template itself, less on the copies its wearers carry
    /// (`body::alien`). None for everything else.
    pub alien: Option<Share>,
}

/// Intelligence of an ordinary animal head. GUESS.
pub const ANIMAL_INTELLIGENCE: f32 = 1.0;
/// Intelligence of a smart head (human, ape, crow, ...). GUESS.
pub const SMART_INTELLIGENCE: f32 = 4.0;
/// Intelligence of a dragon head, the only natural tier 3. GUESS.
pub const DRAGON_INTELLIGENCE: f32 = 12.0;
/// Total intelligence at which a creature is tier 2. GUESS.
pub const INTELLIGENCE_TIER_2: f32 = 4.0;
/// Total intelligence at which a creature is tier 3. GUESS.
pub const INTELLIGENCE_TIER_3: f32 = 12.0;
/// Total intelligence at which a creature is tier 4 (Chig). It thinks as at
/// tier 3; what changes is alien parts (`body::alien`).
pub const INTELLIGENCE_TIER_4: f32 = 30.0;
/// Each point of intelligence adds this share to the acceptance every
/// non-head part gains (a human head: +8%). GUESS.
pub const INTELLIGENCE_ACCEPTANCE: f32 = 0.02;

/// The intelligence tier (1 to 4) for a total intelligence: 0-3 is tier
/// 1, 4-11 tier 2, 12-29 tier 3, 30 and up tier 4. GUESS.
pub fn intelligence_tier(total: f32) -> u32 {
    if total >= INTELLIGENCE_TIER_4 {
        4
    } else if total >= INTELLIGENCE_TIER_3 {
        3
    } else if total >= INTELLIGENCE_TIER_2 {
        2
    } else {
        1
    }
}

/// Creature batch 3 (`ExtraEffect::Hollow`): the vision of a hollow part
/// that is not a head and has no vision of its own, so a headless body
/// still sees. GUESS.
pub const HOLLOW_VISION: i32 = 6;

/// Effectiveness of a healthy part worth 1 point (any basic human part).
pub const BASE_EFFECTIVENESS: f32 = 30.0;
/// Point value of every extra: there is no human extra to measure one
/// against. GUESS.
pub const EXTRA_POINT_VALUE: f32 = 1.0;

// Point weights per unit of each `PartDef::point_stats` stat above the
// human part's (balance handoff section 6). GUESS-fitted 2026-12-19: least
// squares on creature-side worth (each part swapped for the human part on
// its own species, against the sim player; yardstick: plain 1-point
// extras; handoff/notes/eval/creature-side-fit.md). Slot count measured
// about 0 and is gone from the torso price; size and armour came in.
/// The least a non-extra part is worth (was 0.5): slow insect legs measure
/// below any price, and at 0.5 a many-legged tier 1 bug was a mulch farm.
/// GUESS-fitted.
pub const POINT_FLOOR: f32 = 0.25;
/// Head: max HP, accuracy, vision, attack average damage. GUESS-fitted.
pub const POINT_WEIGHTS_HEAD: [f32; 4] = [0.17, 0.55, 0.17, 1.39];
/// Torso: max HP, redirect %, size, armoured. GUESS-fitted.
pub const POINT_WEIGHTS_TORSO: [f32; 4] = [0.155, 0.066, -1.3, 1.15];
/// Arm: max HP, upper accuracy (a weak fit: arms barely move a duel).
/// GUESS-fitted.
pub const POINT_WEIGHTS_ARM: [f32; 2] = [0.04, 0.02];
/// Leg: max HP, lower damage, lower speed, lower evasion. GUESS-fitted.
pub const POINT_WEIGHTS_LEG: [f32; 4] = [0.05, 0.12, 0.11, 0.58];
/// Hand: max HP, attack average damage, upper efficiency, evasion
/// modifier (no hand has one), grasping. GUESS-fitted.
pub const POINT_WEIGHTS_HAND: [f32; 5] = [0.0, 0.75, 7.3, 0.0, 0.19];
/// Foot: max HP, attack average damage, lower efficiency, evasion
/// modifier, grasping. GUESS-fitted.
pub const POINT_WEIGHTS_FOOT: [f32; 5] = [0.0, 0.45, 4.4, 0.76, 0.02];

impl PartDef {
    /// The element this part's own attack, shot, thorns and inflicts carry:
    /// its element, unless it gives affinity only.
    pub fn attack_element(&self) -> Option<Element> {
        if self.affinity_only {
            None
        } else {
            self.element
        }
    }

    /// This part's intelligence: 0 for anything but a head, the head's
    /// own `intelligence` if set, else an ordinary animal head's.
    pub fn intel(&self) -> f32 {
        if self.category != Category::Head {
            0.0
        } else if self.intelligence > 0.0 {
            self.intelligence
        } else {
            ANIMAL_INTELLIGENCE
        }
    }

    /// Whether slot `i` of this kind's template is one of the part's own
    /// slots, the ones that travel with it (`SlotOrigin::Own`): a head's
    /// or torso's natural extra slots, every natural slot of anything else.
    pub fn own_slot(&self, i: usize) -> bool {
        match self.category {
            Category::Head | Category::Structural => self.slots[i] == Category::Extra,
            _ => true,
        }
    }

    /// The slot kinds a loose part of this kind keeps (see `Part::loose`):
    /// a head or torso only its natural extra slots, anything else all its
    /// natural slots.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn travelling_slots(&self) -> Vec<Category> {
        match self.category {
            Category::Head | Category::Structural => {
                self.slots.iter().copied().filter(|k| *k == Category::Extra).collect()
            }
            _ => self.slots.to_vec(),
        }
    }

    /// The human part this part is measured against: the human part of the
    /// same category, and for limbs and appendages of the same natural slot
    /// (arm or leg, hand or foot). None for extras: humans have none.
    pub fn human_baseline(&self) -> Option<&'static PartDef> {
        Some(match (self.category, self.natural) {
            (Category::Head, _) => &HUMAN_HEAD,
            (Category::Structural, _) => &HUMAN_TORSO,
            (Category::Limb, LimbPos::Upper) => &HUMAN_ARM,
            (Category::Limb, LimbPos::Lower) => &HUMAN_LEG,
            (Category::Appendage, LimbPos::Upper) => &HUMAN_HAND,
            (Category::Appendage, LimbPos::Lower) => &HUMAN_FOOT,
            (Category::Extra, _) => return None,
        })
    }

    /// The stats a part's point value is worked out from, per category,
    /// each with its weight (`POINT_WEIGHTS_*`, same order):
    /// - head: max HP, accuracy, vision, attack average damage
    /// - structural: max HP, redirect, size, armoured (1 or 0)
    /// - limb: max HP, plus upper accuracy (arms) or lower damage, speed
    ///   and evasion (legs)
    /// - appendage: max HP, attack average damage, the bonus it gives in its
    ///   natural slot (upper for hands, lower for feet), evasion modifier and
    ///   grasping (1 or 0)
    pub(super) fn point_stats(&self) -> Vec<f32> {
        let atk = self.attack.as_ref().map_or(0.0, |a| (a.damage.0 + a.damage.1) as f32 / 2.0);
        let hp = self.max_hp as f32;
        match self.category {
            Category::Head => vec![hp, self.accuracy, self.vision as f32, atk],
            Category::Structural => {
                vec![hp, self.redirect as f32, self.size as f32, if self.armored { 1.0 } else { 0.0 }]
            }
            Category::Limb => match self.natural {
                LimbPos::Upper => vec![hp, self.upper_accuracy],
                LimbPos::Lower => vec![hp, self.lower_damage, self.lower_speed, self.lower_evasion],
            },
            Category::Appendage => {
                let eff = match self.natural {
                    LimbPos::Upper => self.upper_eff,
                    LimbPos::Lower => self.lower_eff,
                };
                vec![hp, atk, eff, self.evasion_mod, if self.grasping { 1.0 } else { 0.0 }]
            }
            Category::Extra => vec![hp],
        }
    }

    /// The weights of `point_stats`, per category.
    pub(super) fn point_weights(&self) -> &'static [f32] {
        match (self.category, self.natural) {
            (Category::Head, _) => &POINT_WEIGHTS_HEAD,
            (Category::Structural, _) => &POINT_WEIGHTS_TORSO,
            (Category::Limb, LimbPos::Upper) => &POINT_WEIGHTS_ARM,
            (Category::Limb, LimbPos::Lower) => &POINT_WEIGHTS_LEG,
            (Category::Appendage, LimbPos::Upper) => &POINT_WEIGHTS_HAND,
            (Category::Appendage, LimbPos::Lower) => &POINT_WEIGHTS_FOOT,
            (Category::Extra, _) => &[],
        }
    }

    /// Score value: every basic human part is 1 point (a human is 10).
    /// Other parts are `1 + sum of weight x (stat - human part's stat)`
    /// over `point_stats`, with the category's `POINT_WEIGHTS_*`, rounded
    /// to the nearest 0.5, at least `POINT_FLOOR` (balance handoff section 6: priced
    /// by what a part is worth to the creature that carries it). Extras
    /// are always `EXTRA_POINT_VALUE` (GUESS).
    ///
    /// `point_bonus` is added on top for parts that fight better than their
    /// stats say (Chig, 2026-12-15: an over-performing part must be worth,
    /// and cost, more mulch).
    ///
    /// Extras with a status effect or a natural ranged attack are priced by
    /// the formula in `creatures::points` instead (extras pass, section 1),
    /// with `point_bonus` paying only for the rest of what they do.
    pub fn point_value(&self) -> f32 {
        let element = creatures::points_el::pt_element_bonus(self);
        if let Some(p) = creatures::points::formula_points(self) {
            return p + element;
        }
        self.computed_points() + self.point_bonus + element
    }

    pub(super) fn computed_points(&self) -> f32 {
        let Some(baseline) = self.human_baseline() else { return EXTRA_POINT_VALUE };
        let base = baseline.point_stats();
        let mine = self.point_stats();
        let value: f32 =
            1.0 + self.point_weights().iter().zip(base.iter().zip(&mine)).map(|(w, (b, m))| w * (m - b)).sum::<f32>();
        ((value * 2.0).round() / 2.0).max(POINT_FLOOR)
    }
}

pub(crate) const BLANK: PartDef = PartDef {
    name: "",
    category: Category::Appendage,
    max_hp: 1,
    size: 1,
    natural: LimbPos::Lower,
    slots: &[],
    accuracy: 0.0,
    vision: 0,
    intelligence: 0.0,
    redirect: 0,
    upper_accuracy: 0.0,
    lower_damage: 0.0,
    lower_speed: 0.0,
    lower_evasion: 0.0,
    attack: None,
    upper_eff: 0.0,
    lower_eff: 0.0,
    evasion_mod: 0.0,
    grasping: false,
    grip: 0,
    ranged: None,
    armored: false,
    extra: &[],
    point_bonus: 0.0,
    element: None,
    affinity_only: false,
    alien: None,
};

// ---- Slot lists ----
//
// Five-slot torsos have a head slot and four limb slots, whether the body
// is built from the torso (a human) or from the head (animals: their torso
// hangs from the head and its head slot stays empty). Big shells have a head
// slot and one limb slot per leg or arm.

use Category::{Appendage as A, Extra as X, Head as H, Limb as L, Structural as S};

/// A human-shaped torso: a head and four limbs.
pub(crate) const TORSO_SLOTS: &[Category] = &[H, L, L, L, L];
/// A crab's carapace: a head, eight legs, two arms and its barnacles (an
/// extra).
pub(crate) const CARAPACE_SLOTS: &[Category] = &[H, L, L, L, L, L, L, L, L, L, L, X];
/// A beetle's shell: a head, six legs and its wings (an extra).
pub(crate) const SHELL_SLOTS: &[Category] = &[H, L, L, L, L, L, L, X];
/// Animal heads are the root of their body and hold the torso.
pub(crate) const ANIMAL_HEAD_SLOTS: &[Category] = &[S];
/// A cat's head holds the torso and its whiskers (an extra).
pub(crate) const CAT_HEAD_SLOTS: &[Category] = &[S, X];
/// A limb that naturally ends in an appendage (a hand, foot, paw or claw)
/// comes with one built-in appendage slot. Limbs with no natural end piece
/// (rat, beetle and crab legs) come with none.
pub(crate) const END_SLOT: &[Category] = &[A];
/// An animal head with a natural extra slot (antennae, ears, a nose): it
/// holds the torso and the extra.
pub(crate) const EXTRA_HEAD_SLOTS: &[Category] = &[S, X];
/// A four-legged torso with a natural extra slot (a tail or wings).
pub(crate) const TAILED_TORSO_SLOTS: &[Category] = &[H, L, L, L, L, X];

// The human and first seven animals' parts and body builders live in
// `creatures::first_animals`; `ALL_PARTS` lives in `creatures::all_parts`.
pub use crate::creatures::all_parts::ALL_PARTS;
pub use crate::creatures::arthropods_first::*;
pub use crate::creatures::first_animals::*;
pub use crate::creatures::mundane_first::*;

/// The guardian-only seal (floors handoff, section 6; the name is "for now").
/// Not in `ALL_PARTS`: it is never grown, swapped in or grafted, and it
/// crumbles when it comes off (`Game::cut`). HP and size GUESS.
pub static SEAL: PartDef =
    PartDef { name: "seal", category: Category::Extra, max_hp: 6, size: 2, extra: &[ExtraEffect::Seal], ..BLANK };

/// Intelligence a boss's mind adds (Chig: a boss thinks at tier 4, which
/// starts at 30).
pub const BOSS_INTELLIGENCE: f32 = 30.0;
/// The mind on every head of a boss (Chig). Like `SEAL` it is in no list a
/// part is grown, rolled or grafted from, and it is gone once it comes off.
/// HP and size GUESS.
pub static BOSS_MIND: PartDef = PartDef {
    name: "boss mind",
    category: Category::Extra,
    max_hp: 20,
    size: 1,
    extra: &[ExtraEffect::BossMind],
    ..BLANK
};

/// Speed a body has with no lower limbs at all: it drags itself. GUESS.
pub const CRAWL_SPEED: f32 = 50.0;
/// Each lower limb past the second counts this much of the one before it
/// towards speed (1, 1, 0.6, 0.36, ...).
pub const EXTRA_LIMB_SPEED: f32 = 0.6;
/// Speed changes by this fraction per size class away from 3 (size 1 is
/// x1.2, size 5 x0.8).
pub const SIZE_SPEED_STEP: f32 = 0.1;
/// The torso's share of the size class; heads and limbs share the rest
/// (Chig 2026-12-19).
pub const SIZE_TORSO_WEIGHT: f32 = 0.7;
/// An appendage's weight in the size class's head-and-limb mean.
pub const SIZE_APPENDAGE_WEIGHT: f32 = 0.5;
/// Evasion every body has before lower limbs. GUESS.
pub const BASE_EVASION: f32 = 1.0;
/// Mulch price of a part's first bought slot of each type, per step of
/// distance to head (Chig, 2026-12-15 21:20): appendage 100, limb 150,
/// structural 200, head 300. Extra slots can't be bought (None).
pub fn slot_base_cost(kind: Category) -> Option<f32> {
    match kind {
        Category::Appendage => Some(100.0),
        Category::Limb => Some(150.0),
        Category::Structural => Some(200.0),
        Category::Head => Some(300.0),
        Category::Extra => None,
    }
}

/// The slot types the slot menu offers, in menu order (keys 1-4).
pub const BUYABLE_SLOTS: [Category; 4] = [Category::Head, Category::Structural, Category::Limb, Category::Appendage];
/// Each bought slot makes the next one on that part this much dearer.
pub const SLOT_COST_GROWTH: f32 = 1.45;
/// Combat events a 1-point part next to a head needs for full acceptance.
pub const ACCEPTANCE_EVENTS: f32 = 20.0;
/// Acceptance at which a part (not an appendage or extra) grows its one
/// acceptance slot, always an extra slot (Chig 2026-12-15: was 100%).
pub const ACCEPTED_SLOT_AT: f32 = 0.5;
/// Efficiency bonus at full acceptance.
pub const ACCEPTANCE_MAX_BONUS: f32 = 0.2;
