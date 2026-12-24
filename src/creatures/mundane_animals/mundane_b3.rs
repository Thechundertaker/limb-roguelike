//! Creature batch 3, mundane animals (handoff/notes/batch3/animals.md,
//! "Mundane animals"): thirteen real animals, vampire bat to cape
//! buffalo. Bodies are head-rooted like the first animals (index 0 the
//! head, index 1 the torso hanging from it), built with
//! `mundane::assemble`. The two new rules, Tongue pull (the chameleon)
//! and Fear-proof (the honey badger), only sit on the parts here; the
//! game rules live in src/game/tongue_pull.rs. Every number is a GUESS,
//! tuned in the bump sim to the power tiers.

use crate::body::*;
use crate::creatures::mundane::{BAT_FOOT, BAT_LEG, BAT_WING_ARM};
use crate::creatures::mundane_b2::{PYTHON_BODY, VENOM_PROOF_BLOOD};
use crate::creatures::parts::*;
use crate::creatures::{BUSHY_TAIL, CROW_LEG, CROW_TALON, FEATHERED_WINGS, SMALL_FEATHERED_WINGS, THIEVING_CROP};
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// `N` copies of one lower-limb spec.
fn mu3_legs<const N: usize>(leg: &'static PartDef, end: Option<&'static PartDef>) -> [LimbSpec; N] {
    [(leg, end, Lower); N]
}

/// A head holding the torso.
const MU3_HEAD: &[Category] = &[S];
/// A head holding the torso and one extra.
const MU3_HEAD_X: &[Category] = &[S, X];
/// Four limbs, no extra.
const MU3_FOUR: &[Category] = &[H, L, L, L, L];
/// Four limbs and one extra.
const MU3_FOUR_X: &[Category] = &[H, L, L, L, L, X];
/// Two legs and two extras (wings and one more).
const MU3_BIRD_XX: &[Category] = &[H, L, L, X, X];
/// Two legs and one extra (wings).
const MU3_BIRD_X: &[Category] = &[H, L, L, X];

// ---- Vampire bat: tier 1, size 1, predator. Drinks blood. ----

pub static VAMPIRE_BAT_HEAD: PartDef = head("vampire bat head", MU3_HEAD_X, 2, 1, 5.0, 8, sharp("bite", 1, 2, 1));
pub static VAMPIRE_BAT_TORSO: PartDef = torso("vampire bat torso", 4, 1, MU3_FOUR, 10);
/// Head extra: razor incisors and anticoagulant spit. Each sharp hit
/// heals it 1; its bites may set bleeding (Metal: Bleed is Metal's
/// status). GUESS.
pub static BLOOD_DRINKING_FANGS: PartDef = PartDef {
    element: Some(Element::Metal),
    ..extra("blood-drinking fangs", 1, 1, &[Lifesteal(1), BiteInflict(Inflict::new(Bleed, 1, 2).with_chance(30))], 0.0)
};

/// Vampire bat: the bat's wing arms and legs, blood-drinking fangs.
pub fn vampire_bat(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &VAMPIRE_BAT_HEAD,
        &VAMPIRE_BAT_TORSO,
        &[
            (&BAT_WING_ARM, None, Upper),
            (&BAT_WING_ARM, None, Upper),
            (&BAT_LEG, Some(&BAT_FOOT), Lower),
            (&BAT_LEG, Some(&BAT_FOOT), Lower),
        ],
        &[(&BLOOD_DRINKING_FANGS, 0)],
    )
}

// ---- Chameleon: tier 1, size 1, neutral. A tongue that drags you in. ----

pub static CHAMELEON_HEAD: PartDef = head("chameleon casqued head", MU3_HEAD_X, 3, 1, 5.0, 10, sharp("bite", 1, 1, 1));
/// Wood: a leaf-green climber. GUESS.
pub static CHAMELEON_TORSO: PartDef =
    PartDef { element: Some(Element::Wood), ..torso("chameleon torso", 5, 1, MU3_FOUR_X, 15) };
pub static CHAMELEON_LEG: PartDef = leg("chameleon gripping leg", 1, 1, 8.0, 0.3);
pub static CHAMELEON_FOOT: PartDef = limb_end("chameleon clasping foot", 1, 1, None, (0.05, 0.05));
/// Tongue reach in tiles (new rule, Tongue pull). GUESS.
pub const MU3_TONGUE_REACH: i32 = 3;
/// Head extra (new rule): the tongue lashes out to 3 tiles, every 3
/// turns, and a hit from 2 or more tiles drags the target to the tile
/// next to it. GUESS.
pub static CHAMELEON_TONGUE: PartDef = PartDef {
    ranged: Some(NaturalRanged {
        verb: "lash",
        damage: (1, 1),
        size: 1,
        kind: DamageType::Blunt,
        range: RangeDef { min: 1, max: MU3_TONGUE_REACH, falloff: 5.0 },
        charges: 1,
        recharge: 3,
        inflict: None,
    }),
    ..extra("chameleon tongue", 1, 1, &[TonguePull(MU3_TONGUE_REACH)], 0.5)
};
/// Torso extra: after standing still, +3 evasion. GUESS.
pub static SHIFTING_SCALES: PartDef = extra("shifting scales", 2, 1, &[WhenStill(&Evasion(3.0))], 0.5);

/// Chameleon: a tongue on the head, shifting scales, four gripping legs.
pub fn chameleon(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CHAMELEON_HEAD,
        &CHAMELEON_TORSO,
        &mu3_legs::<4>(&CHAMELEON_LEG, Some(&CHAMELEON_FOOT)),
        &[(&CHAMELEON_TONGUE, 0), (&SHIFTING_SCALES, 1)],
    )
}

// ---- Magpie: tier 1, size 1, neutral. Steals your gear. ----

pub static MAGPIE_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("magpie head", MU3_HEAD, 3, 1, 5.0, 10, sharp("peck", 1, 2, 1))
};
/// Metal: drawn to shiny things. GUESS.
pub static MAGPIE_TORSO: PartDef =
    PartDef { element: Some(Element::Metal), ..torso("magpie torso", 5, 1, MU3_BIRD_XX, 15) };

/// Magpie: the crow's legs and talons, small wings and a thieving crop.
pub fn magpie(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &MAGPIE_HEAD,
        &MAGPIE_TORSO,
        &[(&CROW_LEG, Some(&CROW_TALON), Lower), (&CROW_LEG, Some(&CROW_TALON), Lower)],
        &[(&SMALL_FEATHERED_WINGS, 1), (&THIEVING_CROP, 1)],
    )
}

// ---- Warthog: tier 2, size 2, neutral. Tusks and a charge. ----

pub static WARTHOG_HEAD: PartDef = head("warthog warty head", MU3_HEAD_X, 8, 1, 5.0, 8, sharp("bite", 2, 3, 1));
/// Earth: a mud-wallower's hide. GUESS.
pub static WARTHOG_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("warthog bristly torso", 18, 2, MU3_FOUR, 25) };
pub static WARTHOG_LEG: PartDef = leg("warthog leg", 3, 1, 16.0, 0.6);
pub static WARTHOG_HOOF: PartDef = limb_end("warthog hoof", 2, 1, blunt("kick", 1, 2, 1), (0.0, 0.10));
/// Head extra: gores with every bump; a charge hits 2 harder. GUESS.
pub static WARTHOG_TUSKS: PartDef =
    PartDef { attack: sharp("gore", 2, 4, 1), ..extra("warthog tusks", 4, 1, &[Charge(2)], 1.0) };

/// Warthog: tusks on the head, four legs.
pub fn warthog(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &WARTHOG_HEAD,
        &WARTHOG_TORSO,
        &mu3_legs::<4>(&WARTHOG_LEG, Some(&WARTHOG_HOOF)),
        &[(&WARTHOG_TUSKS, 0)],
    )
}

// ---- Peregrine falcon: tier 2, size 2, predator. The fastest dive. ----

pub static FALCON_HEAD: PartDef = head("falcon head", MU3_HEAD, 8, 1, 6.0, 12, sharp("peck", 3, 4, 1));
/// Size 2, not the list's 1: a tier 2 torso is size 2 or more
/// (docs/part-rules.md, small torsos).
pub static FALCON_TORSO: PartDef = torso("falcon torso", 20, 2, MU3_BIRD_XX, 20);
pub static FALCON_LEG: PartDef = limb("falcon leg", Lower, 3, 1, true, 1.0, (0.0, 25.0, 1.8));
pub static FALCON_TALON: PartDef = limb_end("falcon talon", 2, 1, sharp("rake", 2, 3, 1), (0.05, 0.10));
/// Torso extra: a stoop from up to 4 tiles every 5 turns, a charge
/// hits 3 harder, and +1 evasion. GUESS.
pub static STOOPING_DIVE: PartDef = extra("stooping dive", 2, 1, &[Leap(4, 5), Charge(3), Evasion(1.0)], 1.5);

/// Peregrine falcon: feathered wings and a stooping dive.
pub fn peregrine_falcon(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &FALCON_HEAD,
        &FALCON_TORSO,
        &mu3_legs::<2>(&FALCON_LEG, Some(&FALCON_TALON)),
        &[(&FEATHERED_WINGS, 1), (&STOOPING_DIVE, 1)],
    )
}

// ---- Anteater: tier 2, size 3, neutral. Long claws, rears up. ----

/// No teeth: it lashes with its long tongue (blunt).
pub static ANTEATER_HEAD: PartDef = head("anteater long-snouted head", MU3_HEAD, 7, 1, 5.0, 8, blunt("lash", 2, 3, 1));
pub static ANTEATER_TORSO: PartDef = torso("anteater shaggy torso", 24, 3, MU3_FOUR_X, 25);
pub static ANTEATER_LEG: PartDef = leg("anteater leg", 4, 1, 12.0, 0.4);
/// The fore claws: rearing up, it rakes and knocks the target back a
/// tile; its rakes may set bleeding (Metal: Bleed is Metal's status).
/// GUESS.
pub static ANTEATER_CLAW: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(30)), Knockback(1)],
    point_bonus: 0.5,
    ..limb_end("anteater long claw", 2, 1, sharp("rake", 2, 3, 1), (0.05, 0.10))
};
pub static ANTEATER_HIND_FOOT: PartDef = limb_end("anteater hind foot", 2, 1, None, (0.0, 0.10));

/// Anteater: long claws on the fore legs, a bushy tail.
pub fn anteater(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ANTEATER_HEAD,
        &ANTEATER_TORSO,
        &[
            (&ANTEATER_LEG, Some(&ANTEATER_CLAW), Lower),
            (&ANTEATER_LEG, Some(&ANTEATER_CLAW), Lower),
            (&ANTEATER_LEG, Some(&ANTEATER_HIND_FOOT), Lower),
            (&ANTEATER_LEG, Some(&ANTEATER_HIND_FOOT), Lower),
        ],
        &[(&BUSHY_TAIL, 1)],
    )
}

// ---- Pelican: tier 2, size 3, predator. Swallows small things whole. ----

pub static PELICAN_HEAD: PartDef = head("pelican pouched head", MU3_HEAD_X, 13, 2, 6.0, 8, sharp("snap", 4, 7, 2));
/// Water: a sea bird. GUESS.
pub static PELICAN_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("pelican torso", 32, 3, MU3_BIRD_X, 20) };
pub static PELICAN_LEG: PartDef = PartDef { extra: &[Swims], ..leg("pelican webbed leg", 4, 1, 14.0, 0.5) };
pub static PELICAN_FOOT: PartDef =
    PartDef { extra: &[Swims], ..limb_end("pelican webbed foot", 2, 1, None, (0.0, 0.10)) };
/// Head extra: the pouched bill scoops with every bump, and a bite
/// swallows a size 1 creature whole, 2 damage a turn until it is cut
/// free. GUESS.
pub static THROAT_POUCH: PartDef = PartDef {
    attack: blunt("scoop", 2, 4, 2),
    ..extra("throat pouch", 4, 1, &[Swallow { damage: 2, max_size: 1 }], 1.0)
};

/// Pelican: a throat pouch on the head, feathered wings.
pub fn pelican(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &PELICAN_HEAD,
        &PELICAN_TORSO,
        &mu3_legs::<2>(&PELICAN_LEG, Some(&PELICAN_FOOT)),
        &[(&THROAT_POUCH, 0), (&FEATHERED_WINGS, 1)],
    )
}

// ---- Honey badger: tier 3, size 2, predator. Fearless. ----

pub static HONEY_BADGER_HEAD: PartDef = head("honey badger head", MU3_HEAD, 6, 1, 5.0, 8, sharp("bite", 3, 4, 1));
pub static HONEY_BADGER_TORSO: PartDef = torso("honey badger stocky torso", 20, 2, &[H, L, L, L, L, X, X, X], 20);
pub static HONEY_BADGER_LEG: PartDef = limb("honey badger leg", Lower, 4, 1, true, 1.0, (0.0, 14.0, 0.6));
/// Digging claws whose rakes may set bleeding (Metal: Bleed is Metal's
/// status). GUESS.
pub static HONEY_BADGER_CLAW: PartDef = PartDef {
    element: Some(Element::Metal),
    extra: &[StrikeInflict(Inflict::new(Bleed, 1, 3).with_chance(30))],
    ..limb_end("honey badger claw", 3, 1, sharp("claw", 1, 3, 1), (0.10, 0.10))
};
/// Torso extra: thick loose skin, +1 protection on the torso. GUESS.
pub static LOOSE_SKIN: PartDef = extra("thick loose skin", 3, 1, &[Protection(1)], 0.0);
/// Torso extra (new rule): never Frightened. GUESS.
pub static FEARLESS_HEART: PartDef = extra("fearless heart", 2, 1, &[FearProof], 0.5);

/// Honey badger: four clawed legs, loose skin, venom-proof blood and a
/// fearless heart.
pub fn honey_badger(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &HONEY_BADGER_HEAD,
        &HONEY_BADGER_TORSO,
        &mu3_legs::<4>(&HONEY_BADGER_LEG, Some(&HONEY_BADGER_CLAW)),
        &[(&LOOSE_SKIN, 1), (&VENOM_PROOF_BLOOD, 1), (&FEARLESS_HEART, 1)],
    )
}

// ---- King cobra: tier 3, size 3, predator. A hood that frightens. ----

/// Strong venom: bites poison 2 a turn for 4 turns. GUESS.
pub static KING_COBRA_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 3, 4))],
    ..head("king cobra head", MU3_HEAD_X, 12, 2, 6.0, 8, sharp("bite", 4, 6, 2))
};
/// Head extra: raised, it frightens enemies next to it (30% a turn).
/// GUESS.
pub static KING_COBRA_HOOD: PartDef = extra("king cobra hood", 3, 1, &[Aura(1, Inflict::new(Frightened, 30, 1))], 0.0);

/// King cobra: a venomous head and a hood on the python's coiled body
/// (no new slithering torsos: docs/part-rules.md).
pub fn king_cobra(ids: &mut IdGen) -> Body {
    assemble(ids, &KING_COBRA_HEAD, &PYTHON_BODY, &[], &[(&KING_COBRA_HOOD, 0)])
}

// ---- Jaguar: tier 3, size 3, predator. Leaps, crushes skulls. ----

/// Skull-piercing bite: ignores 1 armour. GUESS.
pub static JAGUAR_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..head("jaguar head", MU3_HEAD, 7, 2, 5.0, 10, sharp("bite", 3, 5, 2))
};
pub static JAGUAR_TORSO: PartDef = torso("jaguar rosetted torso", 22, 3, MU3_FOUR_X, 20);
pub static JAGUAR_LEG: PartDef = limb("jaguar leg", Lower, 5, 2, true, 1.5, (0.0, 20.0, 1.0));
pub static JAGUAR_PAW: PartDef = limb_end("jaguar clawed paw", 3, 1, sharp("claw", 1, 2, 1), (0.10, 0.15));
/// Torso extra: leap up to 4 tiles every 6 turns. GUESS.
pub static JAGUAR_HAUNCHES: PartDef = extra("jaguar haunches", 3, 1, &[Leap(4, 6)], 0.5);

/// Jaguar: a skull-piercing bite, four clawed legs, leaping haunches.
pub fn jaguar(ids: &mut IdGen) -> Body {
    assemble(ids, &JAGUAR_HEAD, &JAGUAR_TORSO, &mu3_legs::<4>(&JAGUAR_LEG, Some(&JAGUAR_PAW)), &[(&JAGUAR_HAUNCHES, 1)])
}

// ---- Giraffe: tier 4, size 4, prey. A swinging neck, kicks. ----

/// The long neck swings the head into every tile around it (sweep).
/// GUESS.
pub static GIRAFFE_HEAD: PartDef = PartDef {
    extra: &[Sweep],
    point_bonus: 1.0,
    ..head("giraffe swinging head", MU3_HEAD_X, 10, 2, 4.0, 12, blunt("butt", 1, 2, 2))
};
pub static GIRAFFE_TORSO: PartDef = torso("giraffe torso", 18, 4, MU3_FOUR, 25);
pub static GIRAFFE_LEG: PartDef = limb("giraffe stilt leg", Lower, 8, 2, true, 0.5, (0.5, 24.0, 0.6));
/// Its kick knocks the target back a tile. GUESS.
pub static GIRAFFE_HOOF: PartDef = PartDef {
    extra: &[Knockback(1)],
    point_bonus: 0.5,
    ..limb_end("giraffe hoof", 4, 2, blunt("kick", 1, 1, 2), (0.0, 0.15))
};
/// Head extra: sees from high up, +3 vision. GUESS.
pub static OSSICONES: PartDef = extra("ossicones", 3, 1, &[Vision(3)], 0.5);

/// Giraffe: a swinging head with ossicones, four stilt legs.
pub fn giraffe(ids: &mut IdGen) -> Body {
    assemble(ids, &GIRAFFE_HEAD, &GIRAFFE_TORSO, &mu3_legs::<4>(&GIRAFFE_LEG, Some(&GIRAFFE_HOOF)), &[(&OSSICONES, 0)])
}

// ---- Polar bear: tier 4, size 4, predator. Thick fur, a grabbing bite. ----

/// Its bite holds you. GUESS.
pub static POLAR_BEAR_HEAD: PartDef = PartDef {
    extra: &[Grab { damage: 0 }],
    point_bonus: 0.5,
    ..head("polar bear head", MU3_HEAD, 12, 2, 5.0, 8, sharp("bite", 3, 6, 2))
};
pub static POLAR_BEAR_TORSO: PartDef = torso("polar bear torso", 34, 4, MU3_FOUR_X, 25);
pub static POLAR_BEAR_LEG: PartDef = leg("polar bear leg", 8, 2, 18.0, 0.6);
pub static POLAR_BEAR_PAW: PartDef = limb_end("polar bear heavy paw", 4, 2, sharp("maul", 1, 3, 2), (0.10, 0.10));
/// Torso extra: thick white fur, Water (hard to freeze) and +1
/// protection on the torso. GUESS.
pub static THICK_WHITE_FUR: PartDef =
    PartDef { element: Some(Element::Water), ..extra("thick white fur", 4, 2, &[Protection(1)], 0.0) };

/// Polar bear: a grabbing bite, heavy paws, thick white fur.
pub fn polar_bear(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &POLAR_BEAR_HEAD,
        &POLAR_BEAR_TORSO,
        &mu3_legs::<4>(&POLAR_BEAR_LEG, Some(&POLAR_BEAR_PAW)),
        &[(&THICK_WHITE_FUR, 1)],
    )
}

// ---- Cape buffalo: tier 4, size 4, neutral. A horn boss, a temper. ----

/// Armoured under the horn boss (with its +1 protection: armour 2).
pub static CAPE_BUFFALO_HEAD: PartDef =
    PartDef { armored: true, point_bonus: 0.5, ..head("cape buffalo head", MU3_HEAD_X, 12, 2, 4.0, 6, None) };
/// Earth: a mud-caked grazer. GUESS.
pub static CAPE_BUFFALO_TORSO: PartDef =
    PartDef { element: Some(Element::Earth), ..torso("cape buffalo torso", 36, 4, MU3_FOUR_X, 30) };
pub static CAPE_BUFFALO_LEG: PartDef = limb("cape buffalo leg", Lower, 8, 2, true, 0.5, (0.5, 20.0, 0.3));
pub static CAPE_BUFFALO_HOOF: PartDef = limb_end("cape buffalo hoof", 4, 2, blunt("kick", 1, 2, 2), (0.0, 0.10));
/// Head extra: gores with every bump; a charge hits 4 harder and knocks
/// the target back; +1 protection on the head. GUESS.
pub static HORN_BOSS: PartDef = PartDef {
    attack: sharp("gore", 4, 6, 2),
    ..extra("horn boss", 6, 2, &[Charge(4), ChargeKnockback, Protection(1)], 2.5)
};
/// Torso extra: below half HP, +40% damage. GUESS.
pub static BUFFALO_GRUDGE: PartDef = extra("buffalo grudge", 3, 1, &[WhenHurt(50, &Damage(0.4))], 1.0);

/// Cape buffalo: a horn boss on an armoured head, four legs, a grudge.
pub fn cape_buffalo(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CAPE_BUFFALO_HEAD,
        &CAPE_BUFFALO_TORSO,
        &mu3_legs::<4>(&CAPE_BUFFALO_LEG, Some(&CAPE_BUFFALO_HOOF)),
        &[(&HORN_BOSS, 0), (&BUFFALO_GRUDGE, 1)],
    )
}

#[cfg(test)]
mod tests {
    use crate::game::Species;

    /// The 13 mundane batch 3 species with their glyph and size.
    const MU3_ROSTER: [(Species, char, i32); 13] = [
        (Species::VampireBat, 'b', 1),
        (Species::Chameleon, 'c', 1),
        (Species::Magpie, 'm', 1),
        (Species::Warthog, 'w', 2),
        (Species::PeregrineFalcon, 'f', 2),
        (Species::Anteater, 'a', 3),
        (Species::Pelican, 'p', 3),
        (Species::HoneyBadger, 'b', 2),
        (Species::KingCobra, 'c', 3),
        (Species::Jaguar, 'j', 3),
        (Species::Giraffe, 'G', 4),
        (Species::PolarBear, 'B', 4),
        (Species::CapeBuffalo, 'B', 4),
    ];

    #[test]
    fn mu3_species_build_with_extras_glyph_and_size() {
        let mut ids = crate::body::IdGen::default();
        for (s, glyph, size) in MU3_ROSTER {
            let b = s.body(&mut ids);
            assert!(b.parts.iter().any(|p| p.category() == crate::body::Category::Extra), "{}", s.name());
            assert_eq!(s.glyph(), glyph, "{}", s.name());
            assert_eq!(b.size_class(), size, "{}", s.name());
            assert_eq!(s.bold(), size == 5, "{}", s.name());
            assert_eq!(s.group(), crate::creatures::roster::Group::Mundane, "{}", s.name());
            for p in &b.parts {
                assert_eq!(p.slot_kinds, p.def.slots, "{}: {} grew a slot", s.name(), p.name());
            }
        }
    }

    #[test]
    fn mu3_rules_sit_on_the_right_parts() {
        use super::*;
        assert!(CHAMELEON_TONGUE.extra.contains(&TonguePull(3)));
        assert_eq!(CHAMELEON_TONGUE.ranged.as_ref().map(|r| r.range.max), Some(3));
        assert!(FEARLESS_HEART.extra.contains(&FearProof));
        assert!(THROAT_POUCH.extra.contains(&Swallow { damage: 2, max_size: 1 }));
        assert!(POLAR_BEAR_HEAD.extra.contains(&Grab { damage: 0 }));
        assert!(JAGUAR_HEAD.extra.contains(&BoneCrusher(1)));
        assert!(GIRAFFE_HEAD.extra.contains(&Sweep));
        let mut ids = IdGen::default();
        assert!(chameleon(&mut ids).ranged_attacks().iter().any(|a| a.verb == "lash"));
        assert!(jaguar(&mut ids).leap().is_some() && peregrine_falcon(&mut ids).leap().is_some());
    }
}
