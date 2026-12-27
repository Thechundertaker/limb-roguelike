//! Alien parts on a body: how much of one works, and what keeps it on.
//!
//! An alien part works by the intelligence of whoever wears it (`Share`).
//! Its wearer carries a copy of the template with every stat and effect cut
//! to that share (`at_share`), made anew when the wearer's tier changes
//! (`Body::refresh_alien_parts`), so nothing that reads a part's stats has
//! to know about aliens. Max HP, size, slots and intelligence stay whole:
//! the tier must never follow from something the tier has scaled.
//!
//! No damage destroys one. At 0 HP it stops working until it is healed
//! (`Part::disabled`), on every body and not only the player's.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use super::*;
use crate::alien_script::{Reading, Weight};

/// Intelligence of every alien head: enough for tier 4 by itself (Chig).
pub const ALIEN_INTELLIGENCE: f32 = INTELLIGENCE_TIER_4;
/// Why nothing but a graft room's table takes an alien part off.
pub const ALIEN_HOLDS: &str = "it has grown into you and won't let go";

/// How much of an alien part works (Chig: 0, 10, 50 and 100%).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Share {
    Nothing,
    Tenth,
    Half,
    Full,
}

impl Share {
    /// The share for a wearer of this intelligence tier.
    pub fn of_tier(tier: u32) -> Share {
        match tier {
            0 | 1 => Share::Nothing,
            2 => Share::Tenth,
            3 => Share::Half,
            _ => Share::Full,
        }
    }

    pub fn fraction(self) -> f32 {
        match self {
            Share::Nothing => 0.0,
            Share::Tenth => 0.1,
            Share::Half => 0.5,
            Share::Full => 1.0,
        }
    }

    /// Whether an effect that can't be had in part (flying, grasping) works.
    /// GUESS: from half.
    fn works_whole(self) -> bool {
        self >= Share::Half
    }

    fn scale(self, x: f32) -> f32 {
        x * self.fraction()
    }

    fn round(self, x: i32) -> i32 {
        self.scale(x as f32).round() as i32
    }

    fn range(self, (lo, hi): (i32, i32)) -> (i32, i32) {
        (self.round(lo), self.round(hi))
    }

    /// A status at this share: as strong, but that much less likely.
    fn inflict(self, i: Inflict) -> Option<Inflict> {
        let chance = self.round(i.chance);
        (chance > 0).then(|| i.with_chance(chance))
    }

    fn attack(self, a: &AttackDef) -> Option<AttackDef> {
        let damage = self.range(a.damage);
        (damage.1 > 0).then(|| AttackDef { damage, ..a.clone() })
    }

    /// A shot at this share; None once neither damage nor a status is left.
    fn shot(self, r: &NaturalRanged) -> Option<NaturalRanged> {
        let damage = self.range(r.damage);
        let inflict = r.inflict.and_then(|i| self.inflict(i));
        (damage.1 > 0 || inflict.is_some()).then(|| NaturalRanged { damage, inflict, ..r.clone() })
    }

    /// The template `def` with every stat and effect at this share.
    fn of_part(self, def: &PartDef) -> PartDef {
        PartDef {
            alien: Some(self),
            accuracy: self.scale(def.accuracy),
            vision: self.round(def.vision),
            redirect: self.round(def.redirect),
            upper_accuracy: self.scale(def.upper_accuracy),
            lower_damage: self.scale(def.lower_damage),
            lower_speed: self.scale(def.lower_speed),
            lower_evasion: self.scale(def.lower_evasion),
            attack: def.attack.as_ref().and_then(|a| self.attack(a)),
            upper_eff: self.scale(def.upper_eff),
            lower_eff: self.scale(def.lower_eff),
            evasion_mod: self.scale(def.evasion_mod),
            grasping: def.grasping && self.works_whole(),
            grip: self.round(def.grip),
            ranged: def.ranged.as_ref().and_then(|r| self.shot(r)),
            armored: def.armored && self.works_whole(),
            extra: Box::leak(def.extra.iter().filter_map(|e| e.at_share(self)).collect()),
            ..def.clone()
        }
    }
}

impl ExtraEffect {
    /// What is left of the effect on an alien part that works at `share`:
    /// amounts and chances are cut to it (None once nothing is left), and an
    /// effect that is there or not works from half. No wildcard arm: a new
    /// effect must say which it is.
    pub fn at_share(self, share: Share) -> Option<ExtraEffect> {
        use ExtraEffect as E;
        if share == Share::Full {
            return Some(self);
        }
        let real = |make: fn(f32) -> E, x: f32| (share > Share::Nothing).then(|| make(share.scale(x)));
        let whole = |make: fn(i32) -> E, x: i32| Some(share.round(x)).filter(|x| *x != 0).map(make);
        let status = |make: fn(Inflict) -> E, i: Inflict| share.inflict(i).map(make);
        match self {
            // Max HP and intelligence stay whole (see the top of this file).
            E::Intelligence(_) => Some(self),
            E::Evasion(x) => real(E::Evasion, x),
            E::Speed(x) => real(E::Speed, x),
            E::Accuracy(x) => real(E::Accuracy, x),
            E::RangedEvasion(x) => real(E::RangedEvasion, x),
            E::SmallEvasion(x) => real(E::SmallEvasion, x),
            E::Damage(x) => real(E::Damage, x),
            E::SeverBonus(x) => real(E::SeverBonus, x),
            E::SeesThroughWalls(x) => whole(E::SeesThroughWalls, x),
            E::OwnProtection(x) => whole(E::OwnProtection, x),
            E::StrikesTwice(x) => whole(E::StrikesTwice, x),
            E::PassesThrough(x) => whole(E::PassesThrough, x),
            E::MulchFromKills(x) => whole(E::MulchFromKills, x),
            E::Vision(x) => whole(E::Vision, x),
            E::Regen(x) => whole(E::Regen, x),
            E::Protection(x) => whole(E::Protection, x),
            E::Carry(x) => whole(E::Carry, x),
            E::Redirect(x) => whole(E::Redirect, x),
            E::Grip(x) => whole(E::Grip, x),
            E::Knockback(x) => whole(E::Knockback, x),
            E::Charge(x) => whole(E::Charge, x),
            E::HealOnHit(x) => whole(E::HealOnHit, x),
            E::Lifesteal(x) => whole(E::Lifesteal, x),
            E::Feed(x) => whole(E::Feed, x),
            E::Armour(x) => whole(E::Armour, x),
            E::TorsoArmour(x) => whole(E::TorsoArmour, x),
            E::FirstHitArmour(x) => whole(E::FirstHitArmour, x),
            E::SharpProtection(x) => whole(E::SharpProtection, x),
            E::Hesitate(x) => whole(E::Hesitate, x),
            E::Conspicuous(x) => whole(E::Conspicuous, x),
            E::Fragile(x) => whole(E::Fragile, x),
            E::BoneCrusher(x) => whole(E::BoneCrusher, x),
            E::Corrode(x) => whole(E::Corrode, x),
            E::RegenEvery(x, turns) => Some(share.round(x)).filter(|x| *x > 0).map(|x| E::RegenEvery(x, turns)),
            E::Thorns { damage, sharp } => {
                Some(share.round(damage)).filter(|d| *d > 0).map(|damage| E::Thorns { damage, sharp })
            }
            E::OnBitten(i) => status(E::OnBitten, i),
            E::OnStruck(i) => status(E::OnStruck, i),
            E::BiteInflict(i) => status(E::BiteInflict, i),
            E::ScreamWhenHit(i) => status(E::ScreamWhenHit, i),
            E::StrikeInflict(i) => status(E::StrikeInflict, i),
            E::ChargeInflict(i) => status(E::ChargeInflict, i),
            E::OnUse(i) => status(E::OnUse, i),
            E::Burst(radius, cooldown, i) => share.inflict(i).map(|i| E::Burst(radius, cooldown, i)),
            // An aura has no chance to take hold, so its power gives way.
            E::Aura(radius, i) => {
                Some(share.round(i.power)).filter(|p| *p > 0).map(|power| E::Aura(radius, Inflict { power, ..i }))
            }
            E::WhenHurt(pct, inner) => inner.at_share(share).map(|e| E::WhenHurt(pct, Box::leak(Box::new(e)))),
            E::WhenStill(inner) => inner.at_share(share).map(|e| E::WhenStill(Box::leak(Box::new(e)))),
            // Holding on is all or nothing; what it does a turn is an amount.
            E::Grab { damage } => share.works_whole().then(|| E::Grab { damage: share.round(damage) }),
            E::Swallow { damage, max_size } => {
                share.works_whole().then(|| E::Swallow { damage: share.round(damage), max_size })
            }
            E::ChargeKnockback
            | E::Leap(..)
            | E::OneShot
            | E::Hand
            | E::Decoy
            | E::RetractingNeck
            | E::Cocoon(..)
            | E::RegrowHeads { .. }
            | E::AshHeart
            | E::HeadBowl
            | E::ThievingCrop
            | E::Seal
            | E::ElementBane(_)
            | E::Burrow
            | E::Sweep
            | E::Brood { .. }
            | E::BoneKnit { .. }
            | E::HungryStitches
            | E::Mimicry
            | E::Moult(_)
            | E::PoisonProof
            | E::BleedProof
            | E::StitchingKit
            | E::HeadTaker
            | E::Shapeshifter
            | E::TonguePull(_)
            | E::FearProof
            | E::StickyHide(_)
            | E::Snatch(_)
            | E::Telekinesis(_)
            | E::RiseAgain(_)
            | E::ElementFed
            | E::Hollow
            | E::Hex(_)
            | E::Swell
            | E::Split
            | E::WeakSpot
            | E::Incorporeal
            | E::RaiseDead
            | E::LimbThief
            | E::Swims
            | E::Flies(_)
            | E::Halo
            | E::Choir
            | E::Mending
            | E::Starfall
            | E::EyeForAnEye
            | E::SensesAll
            | E::BlindProof
            | E::HardToSee(_)
            | E::HatchWhenStruck { .. }
            | E::HoldsFast
            | E::SecondPulse
            | E::LongReach
            | E::StrikesLeavers
            | E::PassStatus
            | E::WallStep(_)
            | E::Strides
            | E::HoldsTwo
            | E::PullsCloser
            | E::QuickSwaps
            | E::Conqueror(_)
            | E::BossMind => share.works_whole().then_some(self),
        }
    }
}

/// The copies `at_share` has made, looked up by address.
#[derive(Default)]
struct ShareCopies {
    made: HashMap<(usize, Share), &'static PartDef>,
    /// The template each copy was made from.
    whole: HashMap<usize, &'static PartDef>,
}
static SHARE_COPIES: LazyLock<Mutex<ShareCopies>> = LazyLock::new(Default::default);

fn address(def: &'static PartDef) -> usize {
    std::ptr::from_ref(def) as usize
}

/// The alien template a copy at a share was made from; any other template
/// is its own.
pub fn whole_part(def: &'static PartDef) -> &'static PartDef {
    if def.alien.is_none_or(|s| s == Share::Full) {
        return def;
    }
    let copies = SHARE_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    copies.whole.get(&address(def)).copied().unwrap_or(def)
}

/// An alien template working at `share`: like `resized`, one copy per
/// (template, share) for the rest of the program. Copies never chain, and
/// an ordinary part comes back as it is.
pub fn at_share(def: &'static PartDef, share: Share) -> &'static PartDef {
    if def.alien.is_none_or(|now| now == share) {
        return def;
    }
    let whole = whole_part(def);
    if share == Share::Full {
        return whole;
    }
    let mut copies = SHARE_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(copy) = copies.made.get(&(address(whole), share)) {
        return copy;
    }
    let copy: &'static PartDef = Box::leak(Box::new(share.of_part(whole)));
    copies.made.insert((address(whole), share), copy);
    copies.whole.insert(address(copy), whole);
    copy
}

/// Change a template (its size, its element) so that an alien part keeps its
/// share: the change is made to the whole part.
pub(super) fn keeping_share(
    def: &'static PartDef,
    change: impl FnOnce(&'static PartDef) -> &'static PartDef,
) -> &'static PartDef {
    match def.alien {
        Some(share) if share != Share::Full => at_share(change(whole_part(def)), share),
        _ => change(def),
    }
}

/// What the player can make of an alien part, worked out from their
/// intelligence by `game::alien_language`.
#[derive(Clone, Copy, Debug)]
pub struct AlienText {
    pub name: &'static str,
    /// What its effects read as; only shown while they can't be read.
    pub effects: &'static str,
    pub reading: Reading,
}

impl Part {
    pub fn is_alien(&self) -> bool {
        self.def.alien.is_some()
    }

    /// Whether creatures leave a loose part like this one lying, and
    /// nothing swaps or rots it off: a seal, a boss's mind or an alien part.
    pub fn left_alone(&self) -> bool {
        self.never_drops() || self.is_alien()
    }

    /// Whether the player understands what the part is and does. False for
    /// an alien part nobody has shown them yet (`Part::read_as`).
    pub fn is_readable(&self) -> bool {
        !self.is_alien() || self.read_as.is_some_and(|t| t.reading.is_plain())
    }

    /// Something the game says of the part, as the player reads it.
    pub fn as_read(&self, text: &str) -> String {
        if self.is_readable() {
            return text.to_string();
        }
        let reading = self.read_as.map_or(Reading::new(0, 1), |t| t.reading);
        reading.read(text, Weight::Heavy)
    }

    /// The info-panel stats of a part the player can't read: what they can
    /// still see (Chig: its kind, size and HP), and its effects as they read.
    pub(super) fn unread_stats(&self) -> Vec<PartStat> {
        let stat = |label, value: String| PartStat::new(label, value.clone(), value);
        let mut stats = vec![stat("Size", self.def.size.to_string()), stat("Max HP", self.max_hp().to_string())];
        stats.extend(self.read_as.map(|t| stat("Effect", t.effects.to_string())));
        stats
    }
}

impl Body {
    /// Something the game says of one of the body's attacks (its verb, its
    /// damage), as the player reads it. An alien part gives away no more
    /// here than where its effects are shown; what a hand holds is plain.
    pub fn attack_text(&self, atk: &Attack, text: &str) -> String {
        let own = |p: &&Part| {
            let verbs = [p.def.attack.as_ref().map(|a| a.verb), p.def.ranged.as_ref().map(|r| r.verb)];
            atk.weapon.is_none() && verbs.contains(&Some(atk.verb))
        };
        self.part(atk.source).filter(own).map_or_else(|| text.to_string(), |p| p.as_read(text))
    }

    /// Set every alien part to the share its wearer's mind gives it. Called
    /// by everything that can change the body's heads.
    pub(crate) fn refresh_alien_parts(&mut self) {
        if !self.parts.iter().any(Part::is_alien) {
            return;
        }
        for p in self.parts.iter_mut().filter(|p| p.is_alien()) {
            // Nothing destroys it, so damage past 0 counts for nothing.
            p.hp = p.hp.max(0);
            p.break_if_spent();
        }
        let share = Share::of_tier(self.intelligence_tier());
        for p in self.parts.iter_mut().filter(|p| p.is_alien()) {
            p.def = at_share(p.def, share);
        }
    }

    /// Whether an alien part at 0 HP is the body's end: it was the last
    /// thing keeping it alive.
    pub(super) fn dies_with(&self, p: &Part) -> bool {
        p.hp < 1 && (p.category() == Category::Head || self.is_core(p.id)) && !self.is_alive()
    }

    /// Take an alien part off, for the graft room's table: its slot stays,
    /// and what hangs from it comes loose with it. The part is first.
    pub fn take_off_alien(&mut self, id: PartId) -> Result<Vec<Part>, &'static str> {
        if let Some(why) = self.take_off_refusal(id) {
            return Err(why);
        }
        Ok(self.sever(id))
    }

    /// Why the table can't take a part off, if so.
    pub fn take_off_refusal(&self, id: PartId) -> Option<&'static str> {
        let Some(p) = self.part(id) else { return Some("no such part") };
        if !p.is_alien() {
            return Some("it comes off without the table's help");
        }
        let mut trial = self.clone();
        trial.sever(id);
        (!trial.is_alive()).then_some("that would leave you without a head")
    }
}
