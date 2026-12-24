//! Roster batch 3, group D3: one-off special extras and their creatures
//! (crow, kappa, dragon, phoenix). The parts and body builders live here;
//! the stubs in `mundane` and `fantastic` call in. The game rules (rising
//! from ashes, spilling the bowl, the crow's thieving) are in
//! `src/game/one_off_extras.rs`. Every number is a GUESS.

use crate::body::*;
use crate::creatures::mundane::ARMOURED_TAIL;
use crate::creatures::mutation_extras::PHOENIX_FEATHERS;
use crate::creatures::parts::*;
use crate::creatures::SMALL_FEATHERED_WINGS;
use crate::element::Element;
use crate::items::RangeDef;
use Category::{Extra as X, Head as H, Limb as L};
use LimbPos::{Lower, Upper};

/// Two legs and two extras: birds with wings and one more extra.
const WINGED_BIRD_SLOTS_D3: &[Category] = &[H, L, L, X, X];
/// Four limbs and the water spout (the kappa's bowl is on its head).
const KAPPA_SHELL_SLOTS_D3: &[Category] = &[H, L, L, L, L, X];
/// Four legs, wings and a tail.
const DRAGON_TORSO_SLOTS_D3: &[Category] = &[H, L, L, L, L, X, X];

/// A natural shot like group C's (`extras_c::shot`): one charge, 5% off
/// per tile past the first, and the status it may leave.
const fn shot_d3(
    verb: &'static str,
    damage: (i32, i32),
    size: i32,
    kind: DamageType,
    max: i32,
    recharge: u32,
    inflict: Option<crate::status::Inflict>,
) -> Option<NaturalRanged> {
    Some(NaturalRanged {
        verb,
        damage,
        size,
        kind,
        range: RangeDef { min: 1, max, falloff: 5.0 },
        charges: 1,
        recharge,
        inflict,
    })
}

// ---- The extras. ----

/// Torso extra: crow. Snatches gear off the floor and flees with it.
pub static THIEVING_CROP: PartDef = extra("thieving crop", 2, 1, &[ExtraEffect::ThievingCrop], 0.0);
/// Head extra: kappa. +3 accuracy while it holds water; a hit on the head
/// spills it. Water.
pub static HEAD_BOWL: PartDef = PartDef {
    point_bonus: 0.5,
    element: Some(Element::Water),
    ..extra("head bowl", 2, 1, &[ExtraEffect::Accuracy(3.0), ExtraEffect::HeadBowl], 0.0)
};
/// Torso extra: phoenix. Once per life it rises from its ashes.
/// Fire (affinity only: its Weakened OnUse stays neutral).
pub static ASH_HEART: PartDef = PartDef {
    point_bonus: 2.0,
    element: Some(Element::Fire),
    ..extra(
        "ash heart",
        3,
        1,
        &[
            ExtraEffect::AshHeart,
            ExtraEffect::Conspicuous(2),
            ExtraEffect::OnUse(crate::status::Inflict::new(crate::status::StatusKind::Weakened, 2, 10)),
        ],
        0.0,
    )
};
/// Head extra: dragon. A long gout of flame that knocks things about,
/// every 5 turns; 30% to set the target burning (1 a turn, 3 turns:
/// consistency audit finding 45). Element-only fire.
pub static DRAGON_FIRE_GLAND: PartDef = PartDef {
    ranged: shot_d3(
        "roast",
        (6, 10),
        3,
        DamageType::Elemental,
        4,
        5,
        Some(crate::status::Inflict::new(crate::status::StatusKind::Burning, 1, 3).with_chance(30)),
    ),
    point_bonus: 0.0,
    element: Some(Element::Fire),
    ..extra(
        "dragon fire gland",
        4,
        1,
        &[ExtraEffect::OnUse(crate::status::Inflict::new(crate::status::StatusKind::Slow, 20, 1))],
        0.0,
    )
};

// ---- Crow: tier 1, size 1. A thief on wings. ----

pub static CROW_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("crow head", EXTRA_HEAD_SLOTS, 3, 1, 5.0, 10, hit("peck", 1, 2, 1, DamageType::Sharp))
};
pub static CROW_TORSO: PartDef = torso("crow torso", 5, 1, WINGED_BIRD_SLOTS_D3, 15);
pub static CROW_LEG: PartDef = leg("crow leg", 2, 1, 8.0, 0.5);
pub static CROW_TALON: PartDef = PartDef {
    name: "crow talon",
    max_hp: 1,
    attack: hit("scratch", 1, 2, 1, DamageType::Sharp),
    lower_eff: 0.05,
    ..BLANK
};

/// Crow: small feathered wings and a thieving crop on the torso.
pub fn crow_d3(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CROW_HEAD,
        &CROW_TORSO,
        &[(&CROW_LEG, Some(&CROW_TALON), Lower), (&CROW_LEG, Some(&CROW_TALON), Lower)],
        &[(&SMALL_FEATHERED_WINGS, 1), (&THIEVING_CROP, 1)],
    )
}

// ---- Kappa: tier 2, size 2. A shelled river imp with a bowl of water. ----

pub static KAPPA_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("kappa beaked head", EXTRA_HEAD_SLOTS, 10, 1, 5.0, 8, hit("bite", 1, 3, 1, DamageType::Sharp))
};
pub static KAPPA_SHELL: PartDef = PartDef {
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    element: Some(Element::Water),
    ..torso("kappa shell torso", 20, 2, KAPPA_SHELL_SLOTS_D3, 30)
};
pub static KAPPA_ARM: PartDef = limb("kappa arm", Upper, 4, 1, true, 1.0, (0.0, 8.0, 0.5));
pub static KAPPA_HAND: PartDef = PartDef {
    name: "kappa webbed hand",
    element: Some(Element::Water),
    affinity_only: true,
    natural: Upper,
    max_hp: 2,
    attack: hit("claw", 2, 3, 1, DamageType::Sharp),
    upper_eff: 0.10,
    grasping: true,
    grip: 2,
    extra: &[ExtraEffect::Swims],
    ..BLANK
};
pub static KAPPA_LEG: PartDef = leg("kappa leg", 4, 1, 22.0, 2.0);

/// Kappa: a head bowl (+3 accuracy until a hit on the head spills it)
/// and a water spout on the shell (3 tiles, 1-2 blunt, knockback 1, every
/// 5 turns: `ranged_e::WATER_SPOUT`).
/// 5-tile sim pass: bite 2-3 to 1-3, claws 2-4 to 2-3. GUESS.
pub fn kappa_d3(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &KAPPA_HEAD,
        &KAPPA_SHELL,
        &[
            (&KAPPA_ARM, Some(&KAPPA_HAND), Upper),
            (&KAPPA_ARM, Some(&KAPPA_HAND), Upper),
            (&KAPPA_LEG, None, Lower),
            (&KAPPA_LEG, None, Lower),
        ],
        &[(&HEAD_BOWL, 0), (&crate::creatures::ranged_e::WATER_SPOUT, 1)],
    )
}

// ---- Dragon: tier 5, size 5. Wings, an armoured tail, fire. ----

// GUESS: a bite of 5-9 at +4 was too much for a basic human once fights
// start apart and the dragon kites with its fire (sim_ranged); then 4-8 at
// +2. Consistency audit finding 40: +2 was one of only two heads in the
// game that low (the drake has +5), so +3 now, the manticore's; +4 let a
// basic human win only 19% of the sim's fights. The bite stays 4-8, the
// hardest of the four-legged tier 5 heads (finding 35).
/// Fire: its bite carries the element (one element field a part).
pub static DRAGON_HEAD: PartDef = PartDef {
    intelligence: DRAGON_INTELLIGENCE,
    element: Some(Element::Fire),
    affinity_only: true,
    ..head("dragon head", EXTRA_HEAD_SLOTS, 14, 3, 3.0, 12, hit("bite", 4, 8, 3, DamageType::Sharp))
};
pub static DRAGON_TORSO: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    element: Some(Element::Fire),
    ..torso("dragon scaly torso", 35, 5, DRAGON_TORSO_SLOTS_D3, 30)
};
pub static DRAGON_LEG: PartDef = limb("dragon leg", Lower, 9, 3, true, 1.0, (0.0, 18.0, 0.5));
pub static DRAGON_FOOT: PartDef = PartDef {
    name: "dragon clawed foot",
    max_hp: 5,
    size: 2,
    attack: hit("claw", 1, 3, 2, DamageType::Sharp),
    lower_eff: 0.10,
    ..BLANK
};

/// Torso extra: manticore. Leather wings to carry a size 4 body: the same
/// flight as a bat's, but a size 3 part with 6 HP, not a bat's 3
/// (consistency audit finding 31). GUESS: 9 HP made the dragon too hard
/// to bring down in the sim.
pub static GREAT_LEATHER_WINGS: PartDef = PartDef {
    size: 3,
    point_bonus: 0.5,
    ..extra(
        "great leather wings",
        6,
        1,
        &[ExtraEffect::Speed(10.0), ExtraEffect::Evasion(2.0), ExtraEffect::Flies(4)],
        0.0,
    )
};
/// Torso extra: dragon and bakunawa. Great leather wings in everything but
/// how much they lift: a size 5 body (approved by Chig), on any body.
pub static DRAGON_WINGS: PartDef = PartDef {
    size: 3,
    point_bonus: 0.5,
    ..extra("dragon wings", 6, 1, &[ExtraEffect::Speed(10.0), ExtraEffect::Evasion(2.0), ExtraEffect::Flies(5)], 0.0)
};

/// Dragon: dragon wings and an armoured tail on the torso, a
/// dragon fire gland on the head (4 tiles, 6-10 blunt, every 5 turns).
pub fn dragon_d3(ids: &mut IdGen) -> Body {
    let legs = [(&DRAGON_LEG, Some(&DRAGON_FOOT), Lower); 4];
    assemble(
        ids,
        &DRAGON_HEAD,
        &DRAGON_TORSO,
        &legs,
        &[(&DRAGON_FIRE_GLAND, 0), (&DRAGON_WINGS, 1), (&ARMOURED_TAIL, 1)],
    )
}

// ---- Phoenix: tier 5, size 3. A firebird that dies twice. ----

// Peck 4-6 (was 3-5, under the tier 3 cockatrice's: audit finding 35). GUESS.
/// Fire (species theme); its peck carries the element too.
pub static PHOENIX_HEAD: PartDef = PartDef {
    element: Some(Element::Fire),
    affinity_only: true,
    ..head("phoenix head", EXTRA_HEAD_SLOTS, 14, 2, 8.0, 12, hit("peck", 4, 6, 2, DamageType::Sharp))
};
/// Fire (species theme).
pub static PHOENIX_TORSO: PartDef =
    PartDef { element: Some(Element::Fire), ..torso("phoenix torso", 30, 3, WINGED_BIRD_SLOTS_D3, 35) };
pub static PHOENIX_LEG: PartDef = limb("phoenix leg", Lower, 8, 2, true, 1.0, (0.5, 20.0, 2.0));
pub static PHOENIX_TALON: PartDef = PartDef {
    name: "phoenix talon",
    max_hp: 4,
    attack: hit("rake", 3, 5, 2, DamageType::Sharp),
    upper_eff: 0.10,
    lower_eff: 0.20,
    ..BLANK
};

/// Phoenix: phoenix feathers (`mutation_extras::PHOENIX_FEATHERS`: +10
/// speed, and half the blows that land on it set the attacker burning) in
/// place of a crow's feathered wings, and an ash heart, on the torso
/// (consistency audit finding 2).
pub fn phoenix_d3(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PHOENIX_HEAD,
        &PHOENIX_TORSO,
        &[(&PHOENIX_LEG, Some(&PHOENIX_TALON), Lower), (&PHOENIX_LEG, Some(&PHOENIX_TALON), Lower)],
        &[(&PHOENIX_FEATHERS, 1), (&ASH_HEART, 1)],
    )
}

impl Body {
    /// The ash heart on the body (a phoenix's), if any.
    pub fn ash_heart(&self) -> Option<PartId> {
        self.parts.iter().find(|p| p.has_extra(ExtraEffect::AshHeart)).map(|p| p.id)
    }

    /// The head bowl sitting on `part` (if `part` is a head), if any.
    pub fn bowl_on(&self, part: PartId) -> Option<PartId> {
        if self.part(part).is_none_or(|p| p.category() != Category::Head) {
            return None;
        }
        self.effects_on(part).into_iter().find(|(_, e)| *e == ExtraEffect::HeadBowl).map(|(id, _)| id)
    }

    /// Whether a thieving crop is on the body.
    pub fn has_thieving_crop(&self) -> bool {
        self.parts.iter().any(|p| p.has_extra(ExtraEffect::ThievingCrop))
    }

    /// Set every part to half its max HP (rounded up): a body risen from
    /// its ashes.
    pub fn halve_hp(&mut self) {
        for p in self.parts.iter_mut() {
            p.hp = (p.max_hp() + 1) / 2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::bugs::tests::{check_body, print_stats};

    #[test]
    fn group_d3_bodies_are_well_formed() {
        let mut ids = IdGen::default();
        for (name, b, size) in [
            ("crow", crow_d3(&mut ids), 1),
            ("kappa", kappa_d3(&mut ids), 2),
            ("dragon", dragon_d3(&mut ids), 5),
            ("phoenix", phoenix_d3(&mut ids), 3),
        ] {
            check_body(name, &b, size);
            print_stats(name, &b);
        }
    }

    #[test]
    fn group_d3_bodies_carry_their_extras() {
        let mut ids = IdGen::default();
        let crow = crow_d3(&mut ids);
        assert!(crow.has_thieving_crop());
        let kappa = kappa_d3(&mut ids);
        let head = kappa.parts[0].id;
        assert!(kappa.bowl_on(head).is_some());
        assert!(kappa.bowl_on(kappa.parts[1].id).is_none());
        assert_eq!(kappa.hands().len(), 2);
        let dragon = dragon_d3(&mut ids);
        assert!(dragon.parts.iter().any(|p| p.def.ranged.is_some()));
        assert!(dragon.parts.iter().any(|p| std::ptr::eq(p.def, &ARMOURED_TAIL)));
        let phoenix = phoenix_d3(&mut ids);
        assert!(phoenix.ash_heart().is_some());
    }

    #[test]
    fn head_bowl_adds_accuracy_until_it_is_lost() {
        let mut ids = IdGen::default();
        let mut kappa = kappa_d3(&mut ids);
        let with = kappa.extra_accuracy();
        let bowl = kappa.bowl_on(kappa.parts[0].id).unwrap();
        kappa.destroy(bowl);
        assert!((with - kappa.extra_accuracy() - 3.0).abs() < 1e-4);
    }

    #[test]
    fn group_d3_effects_read_in_plain_words() {
        assert_eq!(
            ExtraEffect::describe_all(HEAD_BOWL.extra),
            "+3 accuracy, a hit on its head spills the water and loses the bowl"
        );
        assert!(ExtraEffect::AshHeart.describe().contains("rises again at half HP"));
        assert!(ExtraEffect::ThievingCrop.describe().contains("snatches gear"));
    }

    #[test]
    fn halve_hp_rounds_up() {
        let mut ids = IdGen::default();
        let mut p = phoenix_d3(&mut ids);
        p.halve_hp();
        assert_eq!(p.parts[1].hp, 15);
        assert_eq!(p.parts[0].hp, 7);
    }
}
