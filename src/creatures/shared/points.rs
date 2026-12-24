//! Point formula for status and ranged extras (extras pass handoff,
//! section 1; Chig 2026-12-15, messages 20-24 and 34).
//!
//! Only an extra with a status effect (an `Inflict` anywhere in its
//! effects: `Aura`, `Burst`, `OnStruck`, `OnBitten`, `BiteInflict`,
//! `StrikeInflict`, `ScreamWhenHit`, `ChargeInflict`, or on its natural
//! ranged attack) or a natural ranged attack is priced here:
//!
//!     points = round_half(1 + value - downsides), at least 0.5,
//!     plus the part's hand `point_bonus` for whatever else it does
//!     (quills' thorns, venom stinger's sting attack).
//!
//! `value` is a damage-equivalent per turn:
//! - a natural ranged attack: average damage x shots / recharge turns, plus
//!   the status its shot carries at the same frequency, then +10% per tile
//!   of range past 3;
//! - a status: its per-application value (`StatusRates`) times a frequency
//!   (bursts 1/cooldown, on-hit x0.5, when struck or bitten x0.5, aura x1
//!   for one turn of the status), times chance/100.
//!
//! Downsides subtract the same way: an `OnUse` self-status at the use
//! frequency, negative stats at `StatRates`, `Conspicuous`, `Fragile` and
//! `ElementBane` at small flat rates. Every other extra keeps
//! `EXTRA_POINT_VALUE + point_bonus` (`PartDef::point_value`).
//!
//! Every number lives in `StatusRates::DEFAULT` so the sim can override
//! them (`formula_points_with`). Poison, bleed, slow, distracted,
//! frightened and weakened are fitted by `sim::sim_extras_fit`
//! (docs/balance/point-formula.md); every other number is still
//! a GUESS.

use crate::body::{Category, ExtraEffect, NaturalRanged, PartDef};
use crate::rules::Price;
use crate::status::{Inflict, StatusKind};

/// Per-unit point rates of plain stats, used ONLY to price stat penalties
/// (downsides) on formula extras. Derived from the existing 1-point plain
/// extras (each read as about 1 point of value). GUESS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatRates {
    /// Cat whiskers: +2 evasion = 1 point.
    pub evasion: f32,
    /// Tympanal ears: +3 ranged evasion = 1 point.
    pub ranged_evasion: f32,
    /// Horse tail: +2 evasion vs size 1 = 1 point, but it rarely matters.
    pub small_evasion: f32,
    /// Gauzy wings: +15 speed = 1 point.
    pub speed: f32,
    /// Compound eyes: +2 accuracy = 1 point.
    pub accuracy: f32,
    /// Antennae, dog ears: +2 vision = 1 point.
    pub vision: f32,
    /// Crab barnacles: +1 protection = 1 point.
    pub protection: f32,
    /// Armour on every hit: more than protection on one part.
    pub armour: f32,
    /// Hound tongue: +1 regeneration = 1 point.
    pub regen: f32,
    /// Strongback (giant dung beetle): +2 carry = 1 point.
    pub carry: f32,
    /// +1 grip on every hand = 1 point (no part adds grip now; the slime
    /// glands take 1 away).
    pub grip: f32,
    /// Thick ruff: +10% redirect = 1 point.
    pub redirect: f32,
    /// +100% damage (`Damage(1.0)`); +20% is 1 point.
    pub damage: f32,
}

/// Every constant of the formula. `DEFAULT` holds Chig's starting values
/// (GUESS) except the six status rates the sim fit measured well enough
/// (marked "sim fit").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatusRates {
    // Status value per application, damage-equivalent (handoff section 1).
    /// Per power x turn.
    pub poison: f32,
    /// Per power x turn.
    pub bleed: f32,
    /// Per power x turn.
    pub burning: f32,
    /// Per turn stunned.
    pub stun: f32,
    /// Per turn asleep.
    pub sleep: f32,
    /// Per turn per 10 speed.
    pub slow: f32,
    /// Distracted (`AccuracyDown`): per turn per 1 accuracy.
    pub distracted: f32,
    /// Per turn per 1% chance to flee.
    pub frightened: f32,
    /// Per turn per point of power: a tile of vision and half a point
    /// of accuracy (about half of `distracted`, 0.14, for the accuracy and
    /// the rest for the sight).
    pub blinded: f32,
    /// Per turn per 1 damage.
    pub weakened: f32,
    /// Per turn per 1 damage.
    pub exposed: f32,
    // Natural ranged attacks.
    /// Weight of a shot's average damage (1: damage counts as itself).
    pub ranged_damage: f32,
    /// Bonus per tile of range past `range_free_tiles` (0.1 = +10%).
    pub range_bonus: f32,
    pub range_free_tiles: i32,
    /// A recharge of 0 counts as this many turns (sticky tongue). GUESS.
    pub zero_recharge_turns: f32,
    // Frequency factors.
    /// Bites, stings, strikes and charges that inflict.
    pub on_hit: f32,
    /// `OnStruck`, `OnBitten`.
    pub when_struck: f32,
    /// `Aura`: the status counts for one turn, at this factor.
    pub aura: f32,
    /// `ScreamWhenHit` fires once per part, so once a fight: about one
    /// application over a ~10-turn fight. GUESS.
    pub scream: f32,
    /// An inner status effect under `WhenHurt` (only part of the fight).
    /// GUESS.
    pub when_hurt: f32,
    /// An inner status effect under `WhenStill`. GUESS.
    pub when_still: f32,
    // Downsides (subtracted from the value).
    /// `OnUse` on an extra with no ranged attack or burst: uses a turn.
    /// GUESS (about one use every 5 turns).
    pub on_use_default: f32,
    /// Per tile of `Conspicuous`. GUESS.
    pub conspicuous: f32,
    /// Per point of `Fragile`. GUESS.
    pub fragile: f32,
    /// `ElementBane`: flat, plus per turn. GUESS.
    pub fire_bane: f32,
    pub fire_bane_per_turn: f32,
    /// Stat penalties.
    pub stat: StatRates,
}

impl StatusRates {
    pub const DEFAULT: StatusRates = StatusRates {
        // Sim fit 2026-12-16, second run after the review fixes (own-turn
        // statuses last their full turns; fighting no longer puts flames
        // out). Was 1.0; first run 0.69.
        poison: 0.47,
        // Sim fit (was 1.0; first run 0.8).
        bleed: 0.66,
        // Sim fit (was 1.0; the first run gave 0 because fighting put the
        // flames out, fixed since).
        burning: 0.31,
        // GUESS kept: barely measured (no stun extra the fit can use).
        stun: 3.0,
        // GUESS kept: one extra, a shot.
        sleep: 2.0,
        // Sim fit (was 0.5).
        slow: 0.70,
        // Sim fit (was 0.25).
        distracted: 0.28,
        // Sim fit, first run (was 0.02); the second run is unstable across
        // test creatures (0.004-0.011), so the first run's value stays.
        frightened: 0.011,
        // GUESS kept: barely measured.
        blinded: 0.25,
        // Sim fit (was 0.75).
        weakened: 0.96,
        // GUESS kept: one extra, unstable across test creatures.
        exposed: 0.75,
        // GUESS kept: the fit gives 0 (a shot replaces a melee attack).
        ranged_damage: 1.0,
        range_bonus: 0.1,
        range_free_tiles: 3,
        zero_recharge_turns: 1.0,
        on_hit: 0.5,
        when_struck: 0.5,
        aura: 1.0,
        scream: 0.1,
        when_hurt: 0.5,
        when_still: 0.5,
        on_use_default: 0.2,
        conspicuous: 0.1,
        fragile: 0.25,
        fire_bane: 0.25,
        fire_bane_per_turn: 0.05,
        stat: StatRates {
            evasion: 0.5,
            ranged_evasion: 0.33,
            small_evasion: 0.25,
            speed: 1.0 / 15.0,
            accuracy: 0.5,
            vision: 0.5,
            protection: 1.0,
            armour: 1.5,
            regen: 1.0,
            carry: 0.5,
            grip: 1.0,
            redirect: 0.1,
            damage: 5.0,
        },
    };

    // Used by the sim fit (tests only).
    /// The rates a sim fit may change, by name (`fit_slot` order).
    #[cfg_attr(not(test), allow(dead_code))]
    pub const FIT_NAMES: [&'static str; 12] = [
        "poison",
        "bleed",
        "burning",
        "stun",
        "sleep",
        "slow",
        "distracted",
        "frightened",
        "blinded",
        "weakened",
        "exposed",
        "ranged_damage",
    ];

    /// The `i`th fittable rate (see `FIT_NAMES`). Every fittable rate
    /// enters the value linearly.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn fit_slot(&mut self, i: usize) -> &mut f32 {
        match i {
            0 => &mut self.poison,
            1 => &mut self.bleed,
            2 => &mut self.burning,
            3 => &mut self.stun,
            4 => &mut self.sleep,
            5 => &mut self.slow,
            6 => &mut self.distracted,
            7 => &mut self.frightened,
            8 => &mut self.blinded,
            9 => &mut self.weakened,
            10 => &mut self.exposed,
            _ => &mut self.ranged_damage,
        }
    }

    /// Value of one application of a status, damage-equivalent, for
    /// `turns` turns, before its chance.
    fn per_turn(&self, kind: StatusKind, power: i32) -> f32 {
        let p = power as f32;
        match kind {
            StatusKind::Poison => self.poison * p,
            StatusKind::Bleed => self.bleed * p,
            StatusKind::Burning => self.burning * p,
            StatusKind::Stun => self.stun,
            StatusKind::Sleep => self.sleep,
            StatusKind::Slow => self.slow * p / 10.0,
            StatusKind::AccuracyDown => self.distracted * p,
            StatusKind::Frightened => self.frightened * p,
            StatusKind::Blinded => self.blinded * p,
            StatusKind::Weakened => self.weakened * p,
            StatusKind::Exposed => self.exposed * p,
            // Elemental statuses: starting rates from Slow, Slow and Exposed
            // (handoff section 9, GUESS), in their own units: a point of
            // Muddy or Freezing is `MUDDY_SPEED`/`FREEZING_SPEED` speed, and
            // Muddy's evasion loss is priced like as much distraction. The
            // frozen turn and Rotting's mulch block go unpriced (sim thread).
            StatusKind::Muddy => {
                self.slow * p * crate::status::MUDDY_SPEED as f32 / 10.0
                    + self.distracted * p * crate::status::MUDDY_EVASION as f32
            }
            StatusKind::Freezing => self.slow * p * crate::status::FREEZING_SPEED as f32 / 10.0,
            StatusKind::Rotting => self.exposed * p,
            // Good statuses (consumables) are never inflicted by a
            // creature's part, so they carry no point value.
            StatusKind::Flourishing
            | StatusKind::Kindled
            | StatusKind::Grounded
            | StatusKind::Ironclad
            | StatusKind::Flowing
            | StatusKind::StaticCharge => 0.0,
            // One part of many loses its turns: a third of a stun. GUESS (no
            // part inflicts it yet; the hit proc isn't priced).
            StatusKind::Numbed => self.stun / 3.0,
            // Pinning is an item affix only: no part inflicts it.
            StatusKind::Pinned => 0.0,
        }
    }
}

impl Default for StatusRates {
    fn default() -> StatusRates {
        StatusRates::DEFAULT
    }
}

/// Value of one application of `i`: per-turn value x turns x chance.
pub fn pt_inflict_value(i: &Inflict, rates: &StatusRates) -> f32 {
    pt_inflict_value_turns(i, i.turns, rates)
}

fn pt_inflict_value_turns(i: &Inflict, turns: i32, rates: &StatusRates) -> f32 {
    rates.per_turn(i.kind, i.power) * turns.max(0) as f32 * i.chance.clamp(0, 100) as f32 / 100.0
}

/// Shots per turn of a natural ranged attack: charges / recharge turns.
fn pt_shots_per_turn(r: &NaturalRanged, rates: &StatusRates) -> f32 {
    let recharge = if r.recharge == 0 { rates.zero_recharge_turns } else { r.recharge as f32 };
    r.charges.max(1) as f32 / recharge.max(0.01)
}

/// Value per turn of a natural ranged attack: average damage x shots /
/// recharge, plus the carried status at the same rate, then +10% per tile
/// of range past 3.
pub fn pt_ranged_value(r: &NaturalRanged, rates: &StatusRates) -> f32 {
    let avg = (r.damage.0 + r.damage.1) as f32 / 2.0;
    let per_shot = avg * rates.ranged_damage + r.inflict.map_or(0.0, |i| pt_inflict_value(&i, rates));
    let range = 1.0 + rates.range_bonus * (r.range.max - rates.range_free_tiles).max(0) as f32;
    per_shot * pt_shots_per_turn(r, rates) * range
}

/// Whether an effect carries a status (not counting the `OnUse` downside).
fn pt_has_status(e: &ExtraEffect) -> bool {
    match e.facts().price {
        Price::Status => true,
        Price::Wrapper => pt_inner(e).is_some_and(pt_has_status),
        Price::Hand | Price::Downside | Price::Stat => false,
    }
}

/// The effect inside a `WhenHurt` / `WhenStill` wrapper.
fn pt_inner(e: &ExtraEffect) -> Option<&'static ExtraEffect> {
    match e {
        ExtraEffect::WhenHurt(_, inner) | ExtraEffect::WhenStill(inner) => Some(inner),
        _ => None,
    }
}

/// Whether the formula prices this part: an extra with a status effect or
/// a natural ranged attack.
pub fn pt_is_formula_extra(def: &PartDef) -> bool {
    def.category == Category::Extra && (def.ranged.is_some() || def.extra.iter().any(pt_has_status))
}

/// Status value per turn of one effect (0 for effects with no status).
fn pt_effect_value(e: &ExtraEffect, rates: &StatusRates) -> f32 {
    if !matches!(e.facts().price, Price::Status | Price::Wrapper) {
        return 0.0;
    }
    match e {
        ExtraEffect::Aura(_, i) => rates.aura * pt_inflict_value_turns(i, 1, rates),
        ExtraEffect::Burst(_, cooldown, i) => pt_inflict_value(i, rates) / (*cooldown).max(1) as f32,
        ExtraEffect::OnStruck(i) | ExtraEffect::OnBitten(i) => rates.when_struck * pt_inflict_value(i, rates),
        ExtraEffect::BiteInflict(i) | ExtraEffect::StrikeInflict(i) | ExtraEffect::ChargeInflict(i) => {
            rates.on_hit * pt_inflict_value(i, rates)
        }
        ExtraEffect::ScreamWhenHit(i) => rates.scream * pt_inflict_value(i, rates),
        ExtraEffect::WhenHurt(_, inner) => rates.when_hurt * pt_effect_value(inner, rates),
        ExtraEffect::WhenStill(inner) => rates.when_still * pt_effect_value(inner, rates),
        _ => unreachable!("{e:?} is priced as a status (rules.rs): give it an arm here"),
    }
}

/// How often the extra is used, for an `OnUse` self-status: its shots per
/// turn, else its first burst's 1/cooldown, else `on_use_default`.
fn pt_use_rate(def: &PartDef, rates: &StatusRates) -> f32 {
    if let Some(r) = &def.ranged {
        return pt_shots_per_turn(r, rates);
    }
    for e in def.extra {
        if let ExtraEffect::Burst(_, cd, _) = e {
            return 1.0 / (*cd).max(1) as f32;
        }
    }
    rates.on_use_default
}

/// Value a downside effect takes away (0 for anything else). Positive
/// stats are not priced here: they are the "rest" the hand `point_bonus`
/// pays for.
fn pt_downside(def: &PartDef, e: &ExtraEffect, rates: &StatusRates) -> f32 {
    let s = &rates.stat;
    let neg = |x: f32| (-x).max(0.0);
    let negi = |x: i32| (-x).max(0) as f32;
    if !matches!(e.facts().price, Price::Downside | Price::Stat) {
        return 0.0;
    }
    match *e {
        ExtraEffect::OnUse(i) => pt_inflict_value(&i, rates) * pt_use_rate(def, rates),
        ExtraEffect::Conspicuous(n) => rates.conspicuous * n.max(0) as f32,
        ExtraEffect::Fragile(n) => rates.fragile * n.max(0) as f32,
        ExtraEffect::ElementBane(n) => rates.fire_bane + rates.fire_bane_per_turn * n as f32,
        ExtraEffect::Evasion(x) => s.evasion * neg(x),
        ExtraEffect::RangedEvasion(x) => s.ranged_evasion * neg(x),
        ExtraEffect::SmallEvasion(x) => s.small_evasion * neg(x),
        ExtraEffect::Speed(x) => s.speed * neg(x),
        ExtraEffect::Accuracy(x) => s.accuracy * neg(x),
        ExtraEffect::Vision(x) => s.vision * negi(x),
        ExtraEffect::Protection(x) => s.protection * negi(x),
        ExtraEffect::Armour(x) => s.armour * negi(x),
        ExtraEffect::Regen(x) => s.regen * negi(x),
        ExtraEffect::Carry(x) => s.carry * negi(x),
        ExtraEffect::Grip(x) => s.grip * negi(x),
        ExtraEffect::Redirect(x) => s.redirect * negi(x),
        ExtraEffect::Damage(x) => s.damage * neg(x),
        _ => unreachable!("{e:?} is priced as a downside or stat (rules.rs): give it an arm here"),
    }
}

/// The unrounded formula value of a formula extra (`value - downsides`,
/// without the 1 every extra is worth and without `point_bonus`), or None
/// for any other part.
pub fn formula_value_with(def: &PartDef, rates: &StatusRates) -> Option<f32> {
    if !pt_is_formula_extra(def) {
        return None;
    }
    let ranged = def.ranged.as_ref().map_or(0.0, |r| pt_ranged_value(r, rates));
    let status: f32 = def.extra.iter().map(|e| pt_effect_value(e, rates)).sum();
    let down: f32 = def.extra.iter().map(|e| pt_downside(def, e, rates)).sum();
    Some(ranged + status - down)
}

/// Round to the nearest 0.5, at least 0.5.
pub fn pt_round_half(x: f32) -> f32 {
    ((x * 2.0).round() / 2.0).max(0.5)
}

/// Full point value of a formula extra with the given rates:
/// `round_half(1 + value)` (at least 0.5) plus its hand `point_bonus` for
/// the rest of what it does. None for any other part.
pub fn formula_points_with(def: &PartDef, rates: &StatusRates) -> Option<f32> {
    formula_value_with(def, rates).map(|v| pt_round_half(1.0 + v) + def.point_bonus)
}

/// `formula_points_with` at the default rates; what `PartDef::point_value`
/// uses for status and ranged extras.
pub fn formula_points(def: &PartDef) -> Option<f32> {
    formula_points_with(def, &StatusRates::DEFAULT)
}

/// What every part pays, inside its hand `point_bonus`, for an effect a
/// body uses only once however many of its parts carry it
/// (`pt_once_per_body`). Consistency audit, finding 50.
pub const ONCE_PER_BODY_BONUS: f32 = 0.5;

/// How many kinds `pt_once_per_body` tells apart.
pub const ONCE_PER_BODY_KINDS: usize = 12;

/// The effects that do not stack (a body leaps with its longest `Leap`,
/// digs in if any part has `Burrow`): each kind's index, from
/// `ExtraEffect::facts`. Stats and effects of a part's own attack add up
/// across parts and have none.
pub fn pt_once_per_body(e: &ExtraEffect) -> Option<usize> {
    e.facts().once_per_body
}

/// Points of a whole body: the sum of its parts' point values, with a
/// non-stacking effect (`pt_once_per_body`) paid for once. Every part
/// that carries one pays `ONCE_PER_BODY_BONUS` for it in its
/// `point_bonus`, so each carrier past the first gives that back: a
/// nothosaurus pays for one leap, not for four paddle legs' worth.
pub fn body_points<'a>(parts: impl Iterator<Item = &'a PartDef>) -> f32 {
    let mut total = 0.0;
    let mut element = 0.0;
    let mut carriers = [0u32; ONCE_PER_BODY_KINDS];
    for def in parts {
        let value = def.point_value();
        let el = crate::creatures::points_el::pt_element_bonus(def);
        // A part's value before its element is in 0.5 steps, or 0.25 at
        // the floor (`body::POINT_FLOOR`); rounding it to 0.25 keeps float
        // error from the subtraction out of the total.
        total += ((value - el) * 4.0).round() / 4.0;
        element += el;
        // A part worth nothing paid nothing for the effect.
        if value <= 0.0 {
            continue;
        }
        // Each kind counts once per part. An index past
        // `ONCE_PER_BODY_KINDS` panics here: raise it.
        let mut kinds = [false; ONCE_PER_BODY_KINDS];
        for kind in def.extra.iter().filter_map(pt_once_per_body) {
            kinds[kind] = true;
        }
        for (n, _) in carriers.iter_mut().zip(kinds).filter(|(_, k)| *k) {
            *n += 1;
        }
    }
    let repeats: u32 = carriers.iter().map(|n| n.saturating_sub(1)).sum();
    // The element total is rounded up once for the whole body, to 0.5
    // steps (0 stays 0), so body points stay in 0.5 steps and no element
    // is ever free: a lone size-1 fire part still costs 0.5, but three of
    // them share it instead of paying 0.5 each.
    let element = if element > 0.0 { ((element * 2.0) - 1e-3).ceil().max(1.0) / 2.0 } else { 0.0 };
    total + element - ONCE_PER_BODY_BONUS * repeats as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{DamageType, BLANK, CAT_WHISKERS};
    use crate::creatures::{self, arthropods_ranged, effects_d1, mundane, mundane_ranged, MANE, SPINNERETS};
    use crate::items::RangeDef;
    use crate::status::StatusKind::*;

    const fn extra(effects: &'static [ExtraEffect]) -> PartDef {
        PartDef { name: "test extra", category: Category::Extra, extra: effects, ..BLANK }
    }

    const fn shot(
        damage: (i32, i32),
        max: i32,
        charges: u32,
        recharge: u32,
        inflict: Option<Inflict>,
    ) -> NaturalRanged {
        NaturalRanged {
            verb: "test",
            damage,
            size: 1,
            kind: DamageType::Blunt,
            range: RangeDef { min: 1, max, falloff: 5.0 },
            charges,
            recharge,
            inflict,
        }
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn points_plain_extras_are_not_formula_extras() {
        assert_eq!(formula_points(&CAT_WHISKERS), None);
        assert_eq!(formula_points(&creatures::GAUZY_WINGS), None);
        assert_eq!(creatures::GAUZY_WINGS.point_value(), crate::body::EXTRA_POINT_VALUE);
        // OnUse alone is a downside, not a status extra.
        static ONLY_ON_USE: PartDef = extra(&[ExtraEffect::Speed(10.0), ExtraEffect::OnUse(Inflict::new(Stun, 0, 1))]);
        assert_eq!(formula_points(&ONLY_ON_USE), None);
        // Heads are priced by their stats even with a status bite.
        assert_eq!(formula_points(&mundane_ranged::COBRA_HEAD), None);
    }

    #[test]
    fn points_status_table() {
        let r = StatusRates::DEFAULT;
        assert!(close(pt_inflict_value(&Inflict::new(Poison, 2, 3), &r), 2.82));
        assert!(close(pt_inflict_value(&Inflict::new(Stun, 0, 2), &r), 6.0));
        assert!(close(pt_inflict_value(&Inflict::new(Sleep, 0, 2), &r), 4.0));
        assert!(close(pt_inflict_value(&Inflict::new(Slow, 50, 3), &r), 10.5));
        assert!(close(pt_inflict_value(&Inflict::new(AccuracyDown, 2, 3), &r), 1.68));
        assert!(close(pt_inflict_value(&Inflict::new(Frightened, 50, 2), &r), 1.1));
        assert!(close(pt_inflict_value(&Inflict::new(Blinded, 2, 2), &r), 1.0));
        assert!(close(pt_inflict_value(&Inflict::new(Weakened, 1, 4), &r), 3.84));
        assert!(close(pt_inflict_value(&Inflict::new(Exposed, 2, 2), &r), 3.0));
        assert!(close(pt_inflict_value(&Inflict::new(Burning, 1, 3), &r), 0.93));
        assert!(close(pt_inflict_value(&Inflict::new(Stun, 0, 1).with_chance(30), &r), 0.9));
    }

    #[test]
    fn points_hand_built_defs() {
        // On-hit poison 1 x 3 turns at 0.47, x0.5: 1 + 0.705 -> 1.5.
        static STING: PartDef = extra(&[ExtraEffect::StrikeInflict(Inflict::new(Poison, 1, 3))]);
        assert_eq!(formula_points(&STING), Some(1.5));
        // Aura counts one turn: slow 10 = 0.70, 1 + 0.70 -> 1.5.
        static AURA: PartDef = extra(&[ExtraEffect::Aura(3, Inflict::new(Slow, 10, 9))]);
        assert_eq!(formula_points(&AURA), Some(1.5));
        // Burst every 4 turns, stun 2 turns: 6 / 4 = 1.5, 1 + 1.5 = 2.5.
        static BURST: PartDef = extra(&[ExtraEffect::Burst(2, 4, Inflict::new(Stun, 0, 2))]);
        assert_eq!(formula_points(&BURST), Some(2.5));
        // A shot 2-4 every 4 turns at 5 tiles: 3 / 4 x 1.2 = 0.9 -> 2.0.
        static SHOT: PartDef = PartDef { ranged: Some(shot((2, 4), 5, 1, 4, None)), ..extra(&[]) };
        assert!(close(formula_value_with(&SHOT, &StatusRates::DEFAULT).unwrap(), 0.9));
        assert_eq!(formula_points(&SHOT), Some(2.0));
        // Recharge 0 counts as 1 turn: 1.5 a turn at 2 tiles -> 2.5.
        static LASH: PartDef = PartDef { ranged: Some(shot((1, 2), 2, 1, 0, None)), ..extra(&[]) };
        assert_eq!(formula_points(&LASH), Some(2.5));
        // The hand bonus rides on top for the rest of the extra.
        static MIXED: PartDef =
            PartDef { point_bonus: 0.5, ..extra(&[ExtraEffect::Aura(3, Inflict::new(Slow, 10, 9))]) };
        assert_eq!(formula_points(&MIXED), Some(2.0));
        // Downsides: the same burst, each use burns you 1 for 2 turns
        // (0.62 / 4 = 0.155) and -2 evasion (1.0): 1 + 1.5 - 1.155 -> 1.5.
        static DOWN: PartDef = extra(&[
            ExtraEffect::Burst(2, 4, Inflict::new(Stun, 0, 2)),
            ExtraEffect::OnUse(Inflict::new(Burning, 1, 2)),
            ExtraEffect::Evasion(-2.0),
        ]);
        assert_eq!(formula_points(&DOWN), Some(1.5));
        // Never below 0.5.
        static AWFUL: PartDef = extra(&[
            ExtraEffect::Aura(1, Inflict::new(Slow, 10, 1)),
            ExtraEffect::Speed(-60.0),
            ExtraEffect::Fragile(4),
        ]);
        assert_eq!(formula_points(&AWFUL), Some(0.5));
    }

    #[test]
    fn points_real_extras() {
        // Spinnerets: -50 speed for 3 turns every 5 turns at 4 tiles:
        // 10.5 / 5 x 1.1 = 2.31, 1 + 2.31 -> 3.5.
        assert!(close(formula_value_with(&SPINNERETS, &StatusRates::DEFAULT).unwrap(), 2.31));
        assert_eq!(SPINNERETS.point_value(), 3.5);
        // Venom stinger: poison 1 x 3 on hit (0.705) -> 1.5, + 0.5 for its sting.
        assert_eq!(effects_d1::VENOM_STINGER.point_value(), 2.0);
        // Lion mane: -1 accuracy (0.28) and -5 speed (0.35) for a turn: 1.5.
        assert!(close(formula_value_with(&MANE, &StatusRates::DEFAULT).unwrap(), 0.63));
        assert_eq!(MANE.point_value(), 1.5);
        // Quills: 1.5 x 3 / 10 = 0.45, less its -10 speed downside -> 1, + 1.0
        // for the thorns (0.5 before review 3: the sim says thorns were
        // underpriced).
        assert_eq!(mundane::QUILLS.point_value(), 2.0);
    }

    #[test]
    fn points_fit_slots_are_linear() {
        // The sim fit relies on each fittable rate entering linearly.
        let def = &arthropods_ranged::PISTOL_CLAW;
        let mut zero = StatusRates::DEFAULT;
        for i in 0..StatusRates::FIT_NAMES.len() {
            *zero.fit_slot(i) = 0.0;
        }
        let base = formula_value_with(def, &zero).unwrap();
        let mut sum = base;
        for i in 0..StatusRates::FIT_NAMES.len() {
            let mut one = zero;
            *one.fit_slot(i) = *StatusRates::DEFAULT.clone().fit_slot(i);
            sum += formula_value_with(def, &one).unwrap() - base;
        }
        assert!(close(sum, formula_value_with(def, &StatusRates::DEFAULT).unwrap()));
    }
}
