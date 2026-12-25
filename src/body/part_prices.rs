//! What parts cost and give in mulch, and what they upgrade into.

use super::*;

/// A part counts as basic (low tier) when its full-HP mulch value is at
/// most this (design changes 5). Human parts (30) are not basic.
pub const BASIC_PART_MAX_MULCH: u32 = 15;
/// Growing a basic part costs this many times the average full mulch
/// value of the basic parts that fit the slot kind (the part grown is
/// random, so the price is set before the roll). Chig 2026-12-15: 1.5
/// (was 3).
pub const GROW_PART_MULT: f32 = 1.5;
/// Upgrading (evolving) a part costs this many times the mulch value
/// difference at 0% acceptance (Chig 2026-12-15: 5x the old 3).
pub const UPGRADE_COST_MULT: f32 = 15.0;
/// Share of the 0% upgrade cost still paid at 50% acceptance (Chig
/// 2026-12-15).
pub const UPGRADE_COST_AT_HALF: f32 = 0.2;
/// Share of the 0% upgrade cost still paid at 100% acceptance (Chig
/// 2026-12-15).
pub const UPGRADE_COST_AT_FULL: f32 = 0.02;

/// The share of the full upgrade cost paid at acceptance `a`: 1 at 0%,
/// `UPGRADE_COST_AT_HALF` at 50%, `UPGRADE_COST_AT_FULL` at 100%, straight
/// lines between (Chig 2026-12-15 21:21).
pub fn upgrade_cost_share(a: f32) -> f32 {
    let a = a.clamp(0.0, 1.0);
    if a <= 0.5 {
        1.0 - (1.0 - UPGRADE_COST_AT_HALF) * a / 0.5
    } else {
        UPGRADE_COST_AT_HALF - (UPGRADE_COST_AT_HALF - UPGRADE_COST_AT_FULL) * (a - 0.5) / 0.5
    }
}

impl PartDef {
    /// Mulch value of a fresh part of this kind at full HP (and 0%
    /// acceptance): its effectiveness, 30 x point value.
    pub fn full_mulch_value(&self) -> u32 {
        mulch_round(BASE_EFFECTIVENESS * self.point_value())
    }

    /// Basic parts are worth `BASIC_PART_MAX_MULCH` or less.
    pub fn is_basic(&self) -> bool {
        self.full_mulch_value() <= BASIC_PART_MAX_MULCH
    }

    /// Whether `other` is the same sort of part: same category, and for
    /// limbs and appendages the same natural slot (arm or leg, hand or
    /// foot).
    pub(super) fn same_sort(&self, other: &PartDef) -> bool {
        self.category == other.category
            && (!matches!(self.category, Category::Limb | Category::Appendage) || self.natural == other.natural)
    }

    /// What this part can be upgraded into: every part of the same sort
    /// (see `same_sort`) at the next mulch value up. Ties all count, and an
    /// upgrade picks one of them at random (Chig 2026-12-15). Empty at the
    /// top. Mutation-only extras never come out of an upgrade: they only
    /// come from mutated creatures (extras pass, section 4; review 3).
    /// An alien part can't be evolved at all.
    pub fn upgrade_options(&self) -> Vec<&'static PartDef> {
        if self.alien.is_some() {
            return Vec::new();
        }
        let mine = self.full_mulch_value();
        let better = ALL_PARTS.iter().copied().filter(|d| {
            self.same_sort(d) && d.full_mulch_value() > mine && !creatures::mutation_extras::is_mutation_only(d)
        });
        let Some(next) = better.clone().map(|d| d.full_mulch_value()).min() else { return Vec::new() };
        better.filter(|d| d.full_mulch_value() == next).collect()
    }

    /// The upgrade option of this name.
    pub fn upgrade_option(&self, name: &str) -> Option<&'static PartDef> {
        self.upgrade_options().into_iter().find(|d| d.name == name)
    }
}

/// Every basic part that fits a slot of this kind, cheapest first: what
/// growing a part with mulch picks from at random.
pub fn basic_parts(kind: Category) -> Vec<&'static PartDef> {
    let mut v: Vec<&'static PartDef> =
        ALL_PARTS.iter().copied().filter(|d| d.category == kind && d.is_basic()).collect();
    v.sort_by_key(|d| d.full_mulch_value());
    v
}

/// Mulch it costs to grow a random basic part into an empty slot of this
/// kind: `GROW_PART_MULT` x the average full mulch value of
/// `basic_parts(kind)`, rounded to the nearest whole mulch (a half
/// rounds up). Worked in f64 from the exact sum: `mulch_round`'s first
/// rounding to 0.01 would push 12.497 up to 13. None if no basic part
/// fits.
pub fn grow_cost(kind: Category) -> Option<u32> {
    let parts = basic_parts(kind);
    if parts.is_empty() {
        return None;
    }
    let sum: u32 = parts.iter().map(|d| d.full_mulch_value()).sum();
    let avg = sum as f64 / parts.len() as f64;
    Some((GROW_PART_MULT as f64 * avg + 1e-9).round() as u32)
}

/// Index of a part template in `ALL_PARTS` (tests check the catalogue
/// with it).
#[cfg(test)]
pub fn part_index(def: &'static PartDef) -> Option<usize> {
    ALL_PARTS.iter().position(|d| std::ptr::eq(*d, def))
}
