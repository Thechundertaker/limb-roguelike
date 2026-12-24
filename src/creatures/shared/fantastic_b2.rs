//! Creature batch 2, fantastic creatures (handoff/creature-batch2-handoff.md,
//! notes/creature-batch2-list.md "Fantastic creatures"), split by creature
//! group. This file keeps only what several groups share: the `b2f_*`
//! ranged helpers, the slot lists and a few shared parts (the part and
//! body helpers are in `creatures::parts`). The
//! creatures are in `beasts_b2`, `humanoids_b2`, `oddities_b2`,
//! `serpents_b2` and `undead_b2`.
//!
//! Bodies are head-rooted like the animals: index 0 is the root head, index
//! 1 the torso hanging from it. Extras reuse existing `ExtraEffect`s where
//! the list allows and carry the batch 2 rules (`HungryStitches`,
//! `BoneKnit`, `Mimicry`, `Grab`, `Sweep`, `Burrow`, `Swallow`,
//! `PoisonProof`, `BleedProof`) on the parts the rules read them from.
//! Every number is a GUESS, tuned in `sim_only` to the power tiers.

use crate::body::*;
use crate::creatures::parts::*;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;

// ---- Ranged helpers (prefixed b2f_) ----

/// Natural shots lose this much hit chance per tile past the first.
const B2F_FALLOFF: f32 = 5.0;

/// A one-shot natural ranged attack out to `max` tiles, every `recharge`
/// turns.
pub(crate) const fn b2f_shot(
    verb: &'static str,
    damage: (i32, i32),
    size: i32,
    kind: DamageType,
    max: i32,
    recharge: u32,
    inflict: Option<Inflict>,
) -> NaturalRanged {
    NaturalRanged {
        verb,
        damage,
        size,
        kind,
        range: RangeDef { min: 1, max, falloff: B2F_FALLOFF },
        charges: 1,
        recharge,
        inflict,
    }
}

/// An extra that is a shot (plus any effects of its own).
pub(crate) const fn b2f_shooter(
    name: &'static str,
    max_hp: i32,
    ranged: NaturalRanged,
    effects: &'static [ExtraEffect],
    point_bonus: f32,
) -> PartDef {
    PartDef {
        name,
        category: Category::Extra,
        max_hp,
        size: 1,
        ranged: Some(ranged),
        extra: effects,
        point_bonus,
        ..BLANK
    }
}

/// A head that holds the torso and one extra.
pub(crate) const B2F_HEAD_SLOTS: &[Category] = &[S, X];
/// A head that holds the torso and nothing else.
pub(crate) const B2F_BARE_HEAD_SLOTS: &[Category] = &[S];
/// Two arms, two legs, one extra.
pub(crate) const B2F_BIPED_SLOTS: &[Category] = &[H, L, L, L, L, X];
/// Torso extra: zombie. Walks onto loose limbs and grafts them onto open
/// slots (new rule, `HungryStitches`).
pub static HUNGRY_STITCHES: PartDef = extra("hungry stitches", 2, 1, &[HungryStitches], 0.5);
/// Horse-head extra: nuckelavee. Hostile creatures next to it are
/// poisoned 1 a turn. Wood (blight): its poison is Wood poison. GUESS.
pub static BLIGHT_BREATH: PartDef = PartDef {
    element: Some(Element::Wood),
    ..extra("blight breath", 2, 1, &[Aura(1, Inflict::new(Poison, 1, 1))], 0.0)
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::beasts_b2::*;
    use crate::creatures::bugs::tests::{check_body, print_stats};
    use crate::creatures::humanoids_b2::*;
    use crate::creatures::oddities_b2::*;
    use crate::creatures::serpents_b2::*;
    use crate::creatures::undead_b2::*;
    use crate::game::Species;

    /// Species, glyph and size class from the list.
    const B2F_SPECIES: [(Species, char, i32); 20] = [
        (Species::WillOWisp, 'w', 1),
        (Species::Zombie, 'z', 2),
        (Species::BogLeech, 'l', 1),
        (Species::Skeleton, 's', 2),
        (Species::Myconid, 'm', 2),
        (Species::Amphisbaena, 'a', 2),
        (Species::Peryton, 'p', 3),
        (Species::Mimic, 'm', 3),
        (Species::Barghest, 'b', 3),
        (Species::Vouivre, 'v', 3),
        (Species::Catoblepas, 'C', 4),
        (Species::Wendigo, 'W', 4),
        (Species::Wyvern, 'W', 4),
        (Species::Cyclops, 'C', 4),
        (Species::Owlbear, 'O', 4),
        (Species::Nuckelavee, 'N', 4),
        (Species::RockKraken, 'K', 4),
        (Species::StoneGolem, 'G', 4),
        (Species::Treant, 'T', 5),
        (Species::Sandworm, 'S', 5),
    ];

    #[test]
    fn b2f_bodies_build_with_an_extra_and_their_glyph() {
        let mut ids = IdGen::default();
        for (s, glyph, size) in B2F_SPECIES {
            let b = s.body(&mut ids);
            check_body(s.name(), &b, size);
            let extras = b.parts.iter().filter(|p| p.category() == Category::Extra).count();
            assert!(extras >= 1, "{}: no extra", s.name());
            assert_eq!(s.glyph(), glyph, "{}: glyph", s.name());
            assert_eq!(s.bold(), size == 5, "{}: bold", s.name());
            assert_eq!(b.intelligence_tier(), if s == Species::Nuckelavee { 2 } else { 1 }, "{}: mind", s.name());
            print_stats(s.name(), &b);
        }
    }

    #[test]
    fn b2f_new_rules_sit_on_the_right_parts() {
        let mut ids = IdGen::default();
        let has = |b: &Body, e: ExtraEffect| b.parts.iter().any(|p| p.def.extra.contains(&e));
        assert!(has(&zombie(&mut ids), HungryStitches));
        let s = skeleton(&mut ids);
        assert!(has(&s, BoneKnit { turns: 5, heads_only: false }) && has(&s, PoisonProof) && has(&s, BleedProof));
        let a = amphisbaena(&mut ids);
        assert_eq!(a.parts.iter().filter(|p| p.category() == Category::Head).count(), 2);
        assert!(has(&a, BoneKnit { turns: 5, heads_only: true }));
        assert!(has(&mimic(&mut ids), Mimicry));
        assert!(has(&owlbear(&mut ids), Grab { damage: 2 }));
        let n = nuckelavee(&mut ids);
        assert_eq!(n.parts.iter().filter(|p| p.def.extra.contains(&Sweep)).count(), 2);
        let k = rock_kraken(&mut ids);
        assert_eq!(k.parts.iter().filter(|p| p.def.extra.contains(&Grab { damage: 1 })).count(), 8);
        let w = sandworm(&mut ids);
        assert_eq!(w.parts.iter().filter(|p| p.category() == Category::Structural).count(), 3);
        assert!(!w.parts.iter().any(|p| p.category() == Category::Limb));
        let front = w.parts.iter().find(|p| std::ptr::eq(p.def, &SANDWORM_FRONT)).unwrap();
        let on_front: Vec<ExtraEffect> = w.effects_on(front.id).into_iter().map(|(_, e)| e).collect();
        assert!(on_front.contains(&Burrow) && on_front.contains(&Swallow { damage: 4, max_size: 3 }));
        assert!(golem(&mut ids).parts.iter().all(|p| p.def.armored));
        assert!(cyclops(&mut ids).parts.iter().any(|p| p.def.ranged.is_some()));
    }
}
