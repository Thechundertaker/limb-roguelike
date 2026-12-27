//! One table of facts per creature rule (`ExtraEffect`): which mutation
//! pool it goes in, whether a body uses it once however many parts carry
//! it, which player ability it gives, how the point formula prices it, and
//! which tooltip keyword explains it.
//!
//! Adding a rule: add the variant in body.rs, then fill its arm here; the
//! compiler lists every place left.

use crate::body::ExtraEffect;
use crate::game::AbilityKind;

/// Which mutation pool a part with this rule goes in (src/mutate.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MutationPool {
    /// The normal pool.
    Normal,
    /// Rolled at the rare weight, like the mutation-only extras.
    Rare,
    /// Never added, swapped in or rolled; its species is never a
    /// conversion donor.
    KeptOut,
    /// A tier 3 species' own rule: never in the shared pool, and its
    /// species is never a conversion donor.
    SpeciesRule,
}

/// How the point formula prices this rule (src/creatures/shared/points.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Price {
    /// Not priced by the formula (the hand `point_bonus` pays for it).
    Hand,
    /// Carries a status: makes its part a formula extra, priced by
    /// `pt_effect_value`.
    Status,
    /// `WhenHurt` / `WhenStill`: priced as its inner effect, scaled.
    Wrapper,
    /// A downside: `pt_downside` takes its value off.
    Downside,
    /// A stat: `pt_downside` takes its value off only when negative.
    Stat,
}

/// The facts about one rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleFacts {
    pub pool: MutationPool,
    /// The body uses it once however many parts carry it: its index in
    /// `body_points`' carrier count (below `ONCE_PER_BODY_KINDS`).
    pub once_per_body: Option<usize>,
    /// The player ability it gives.
    pub ability: Option<AbilityKind>,
    pub price: Price,
    /// The glossary phrase (src/ui/keywords.rs) whose tooltip explains
    /// it.
    pub keyword: Option<&'static str>,
}

/// A rule with no special facts.
const PLAIN: RuleFacts =
    RuleFacts { pool: MutationPool::Normal, once_per_body: None, ability: None, price: Price::Hand, keyword: None };

const fn stat(keyword: Option<&'static str>) -> RuleFacts {
    RuleFacts { price: Price::Stat, keyword, ..PLAIN }
}

const fn status() -> RuleFacts {
    RuleFacts { price: Price::Status, ..PLAIN }
}

const fn downside() -> RuleFacts {
    RuleFacts { price: Price::Downside, keyword: Some("downside"), ..PLAIN }
}

const fn ability(kind: AbilityKind, keyword: &'static str) -> RuleFacts {
    RuleFacts { ability: Some(kind), keyword: Some(keyword), ..PLAIN }
}

const fn rare(keyword: &'static str) -> RuleFacts {
    RuleFacts { pool: MutationPool::Rare, keyword: Some(keyword), ..PLAIN }
}

const fn keyword(keyword: &'static str) -> RuleFacts {
    RuleFacts { keyword: Some(keyword), ..PLAIN }
}

impl ExtraEffect {
    /// This rule's facts. No wildcard arm: a new variant must say its own.
    pub fn facts(self) -> RuleFacts {
        use AbilityKind as A;
        use ExtraEffect as E;
        use MutationPool::*;
        match self {
            E::Evasion(_) => stat(Some("evasion")),
            E::Speed(_) => stat(Some("speed")),
            E::Accuracy(_) => stat(Some("accuracy")),
            E::Vision(_) => stat(Some("vision")),
            E::Regen(_) => stat(None),
            E::Protection(_) => stat(Some("protection")),
            E::Carry(_) => stat(None),
            E::RangedEvasion(_) => stat(Some("evasion")),
            E::SmallEvasion(_) => stat(Some("evasion")),
            E::Redirect(_) => stat(None),
            E::Grip(_) => stat(None),
            E::Armour(_) => stat(None),
            E::Damage(_) => stat(None),
            E::Knockback(_) => ability(A::Knockback, "knockback"),
            E::Charge(_) => keyword("charge"),
            E::ChargeKnockback => ability(A::ChargeKnockback, "charge knockback"),
            E::Leap(..) => RuleFacts { once_per_body: Some(0), ..ability(A::Leap, "leap") },
            E::OneShot => ability(A::OneShot, "one-shot"),
            E::HealOnHit(_) => PLAIN,
            E::Hand => keyword("grasping"),
            E::Thorns { .. } => PLAIN,
            E::Lifesteal(_) => PLAIN,
            E::Feed(_) => PLAIN,
            E::RegenEvery(..) => PLAIN,
            // Wrappers give the inner effect's ability; nothing else carries
            // through.
            E::WhenHurt(_, inner) | E::WhenStill(inner) => {
                RuleFacts { price: Price::Wrapper, ability: inner.facts().ability, ..PLAIN }
            }
            E::TorsoArmour(_) => PLAIN,
            E::FirstHitArmour(_) => PLAIN,
            E::SharpProtection(_) => PLAIN,
            E::Decoy => PLAIN,
            E::RetractingNeck => PLAIN,
            E::Cocoon(..) => ability(A::Cocoon, "cocoon"),
            E::Aura(..) => status(),
            E::OnBitten(_) => status(),
            E::OnStruck(_) => status(),
            E::BiteInflict(_) => status(),
            E::Hesitate(_) => RuleFacts { once_per_body: Some(2), ..PLAIN },
            E::Burst(..) => RuleFacts { ability: Some(A::Burst), keyword: Some("burst"), ..status() },
            E::ScreamWhenHit(_) => status(),
            E::StrikeInflict(_) => status(),
            E::RegrowHeads { .. } => PLAIN,
            E::AshHeart => PLAIN,
            E::HeadBowl => PLAIN,
            E::ThievingCrop => PLAIN,
            E::Seal => PLAIN,
            E::BossMind => PLAIN,
            E::ChargeInflict(_) => status(),
            E::Conspicuous(_) => downside(),
            E::Fragile(_) => downside(),
            E::ElementBane(_) => downside(),
            E::OnUse(_) => downside(),
            E::Grab { .. } => ability(A::Grab, "grab"),
            E::Burrow => RuleFacts { once_per_body: Some(1), ..ability(A::DigIn, "dig in") },
            E::BoneCrusher(_) => PLAIN,
            E::Sweep => ability(A::Sweep, "sweep"),
            E::Brood { .. } => ability(A::Brood, "brood"),
            E::BoneKnit { .. } => PLAIN,
            E::Swallow { .. } => ability(A::Swallow, "swallow"),
            E::HungryStitches => ability(A::HungryStitches, "hungry stitches"),
            E::Mimicry => ability(A::Disguise, "disguise"),
            E::Moult(_) => PLAIN,
            E::PoisonProof => PLAIN,
            E::BleedProof => PLAIN,
            E::StitchingKit => RuleFacts { pool: SpeciesRule, ..ability(A::Stitch, "stitch a horror") },
            E::HeadTaker => RuleFacts { pool: SpeciesRule, ..ability(A::NeckStump, "neck stump") },
            E::Shapeshifter => RuleFacts { pool: SpeciesRule, ..ability(A::Disguise, "disguise") },
            E::Corrode(_) => keyword("corroding bite"),
            E::TonguePull(_) => rare("tongue pull"),
            E::FearProof => rare("never frightened"),
            E::StickyHide(_) => RuleFacts { once_per_body: Some(3), ..rare("sticky hide") },
            E::Snatch(_) => RuleFacts { pool: KeptOut, ..keyword("snatch") },
            E::Telekinesis(_) => RuleFacts { once_per_body: Some(4), ..rare("telekinesis") },
            E::RiseAgain(_) => RuleFacts { pool: KeptOut, once_per_body: Some(5), ..keyword("rise again") },
            E::ElementFed => RuleFacts { once_per_body: Some(6), ..rare("element-fed") },
            E::Hollow => RuleFacts { once_per_body: Some(7), ..rare("hollow") },
            E::Hex(_) => rare("hex"),
            E::Swell => rare("swell"),
            E::Split => keyword("split"),
            E::WeakSpot => rare("weak spot"),
            E::Incorporeal => rare("incorporeal"),
            E::RaiseDead => keyword("raise dead"),
            E::LimbThief => keyword("limb thief"),
            E::Swims => keyword("swims"),
            E::Flies(_) => keyword("flies"),
            E::Halo => rare("halo"),
            E::Choir => RuleFacts { once_per_body: Some(8), ..rare("choir") },
            E::Mending => RuleFacts { once_per_body: Some(9), ..rare("mending") },
            E::Starfall => RuleFacts { once_per_body: Some(10), ability: Some(A::Starfall), ..rare("starfall") },
            E::EyeForAnEye => RuleFacts { once_per_body: Some(11), ..rare("eye for an eye") },
            // Only on alien parts, which are in no pool; their effects read
            // in full, without a keyword.
            E::SeesThroughWalls(_)
            | E::SensesAll
            | E::BlindProof
            | E::HardToSee(_)
            | E::HatchWhenStruck { .. }
            | E::HoldsFast
            | E::SecondPulse
            | E::LongReach
            | E::StrikesLeavers
            | E::PassStatus
            | E::SeverBonus(_)
            | E::Strides
            | E::HoldsTwo
            | E::OwnProtection(_)
            | E::StrikesTwice(_)
            | E::PassesThrough(_)
            | E::PullsCloser
            | E::MulchFromKills(_)
            | E::QuickSwaps
            | E::Conqueror(_)
            | E::Intelligence(_) => RuleFacts { pool: KeptOut, ..PLAIN },
            E::WallStep(_) => RuleFacts { pool: KeptOut, ..ability(A::WallStep, "wall step") },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::body::ALL_PARTS;

    /// Every rule a catalogue part carries that names a keyword has that
    /// phrase in the glossary.
    #[test]
    fn rule_keywords_are_in_the_glossary() {
        let glossary = crate::ui::keywords::glossary();
        for def in ALL_PARTS {
            for e in def.extra {
                if let Some(p) = e.facts().keyword {
                    assert!(glossary.iter().any(|k| k.phrases.contains(&p)), "{e:?}: no glossary phrase {p:?}");
                }
            }
        }
    }

    /// Every once-per-body index fits `body_points`' carrier count.
    #[test]
    fn once_per_body_indices_fit() {
        for def in ALL_PARTS {
            for e in def.extra {
                if let Some(i) = e.facts().once_per_body {
                    assert!(i < crate::creatures::points::ONCE_PER_BODY_KINDS, "{e:?}");
                }
            }
        }
    }
}
