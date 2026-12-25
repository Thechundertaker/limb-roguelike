//! Dinosaurs and prehistoric, creature batch 4 (groups to 75, Chig 2026-12-21).
//!
//! Five thinking dinosaurs, every one at tier 3 intelligence (a head with
//! `DRAGON_INTELLIGENCE`, 12): saurornithoides (t2), dromaeosaurus (t3),
//! zanabazar (t3), achillobator (t4) and tarbosaurus (t5). A tier 3 mind
//! makes each one loner or guardian only (`mutate::natural_tier3`) and gives
//! it the tier 3 behaviours on its own (src/game/tier3_ai.rs): it picks
//! its fights, calls its shots, rallies its room and breaks off to heal
//! when hurt. No new rules: every other effect is an existing extra
//! (vision, accuracy, bone-crusher, leap, fearless, armour).
//!
//! Bodies are head-rooted like `dinos_b3`: index 0 the head, the torso,
//! its limbs, their end pieces and the extras. Every walking leg has a
//! foot. Size 4-5 bodies overperform (every limb joins a bump), so their
//! limb damage stays low. Every number is a GUESS, tuned with `SIM_ONLY=...
//! cargo test --release sim_only -- --ignored --nocapture`.

use crate::body::*;
use crate::creatures::dinos_a::{DINO_SMALL_ARM, DINO_TINY_CLAW};
use crate::creatures::dinos_b::DINOB_BALANCING_TAIL;
use crate::creatures::parts::*;
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

const DI4_HEAD_1X: &[Category] = &[S, X];
const DI4_TORSO_1X: &[Category] = &[H, L, L, L, L, X];

// ======================= Power t2 =======================

// ---- Saurornithoides: t2, size 2, T3. A small big-eyed troodontid that
// hunts at night and picks its moment. ----

pub static SAURORNITHOIDES_HEAD: PartDef =
    smart_head("saurornithoides clever head", DI4_HEAD_1X, 6, 1, 5.0, 9, DRAGON_INTELLIGENCE, sharp("bite", 2, 5, 1));
/// Night eyes: +3 vision and +1 accuracy (it sees in the dark). GUESS.
pub static SAURORNITHOIDES_EYES: PartDef = extra("saurornithoides night eyes", 2, 1, &[Vision(3), Accuracy(1.0)], 1.0);
pub static SAURORNITHOIDES_TORSO: PartDef = torso("saurornithoides feathered torso", 24, 2, DI4_TORSO_1X, 25);
pub static SAURORNITHOIDES_LEG: PartDef = limb("saurornithoides leg", Lower, 4, 1, true, 0.5, (0.5, 24.0, 1.0));
pub static SAURORNITHOIDES_FOOT: PartDef =
    foot("saurornithoides sickle claw foot", 2, 1, sharp("slash", 1, 3, 1), 0.10);

pub fn saurornithoides(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &SAURORNITHOIDES_HEAD,
        None,
        &SAURORNITHOIDES_TORSO,
        &biped_legs_first(&SAURORNITHOIDES_LEG, Some(&SAURORNITHOIDES_FOOT), &DINO_SMALL_ARM, Some(&DINO_TINY_CLAW)),
        &[(&SAURORNITHOIDES_EYES, Holder::Head)],
    )
}

// ======================= Power t3 =======================

// ---- Dromaeosaurus: t3, size 3, T3. A stocky raptor with a strong bite
// and sickle claws; it calls its shots. ----

/// Deep jaws: the bite ignores 1 armour (bone-crusher). GUESS.
pub static DROMAEOSAURUS_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..smart_head(
        "dromaeosaurus deep-jawed head",
        DI4_HEAD_1X,
        9,
        2,
        5.0,
        9,
        DRAGON_INTELLIGENCE,
        sharp("bite", 3, 5, 2),
    )
};
pub static DROMAEOSAURUS_TORSO: PartDef = torso("dromaeosaurus stocky torso", 26, 3, DI4_TORSO_1X, 25);
pub static DROMAEOSAURUS_LEG: PartDef = limb("dromaeosaurus leg", Lower, 6, 2, true, 0.5, (0.5, 25.0, 0.9));
pub static DROMAEOSAURUS_SICKLE: PartDef =
    PartDef { point_bonus: 0.5, ..foot("dromaeosaurus sickle claw foot", 3, 1, sharp("slash", 2, 3, 1), 0.10) };
pub static DROMAEOSAURUS_ARM: PartDef = limb("dromaeosaurus arm", Upper, 4, 1, true, 1.0, (0.0, 6.0, 0.2));
/// A claw, not a hand: it holds no gear.
pub static DROMAEOSAURUS_CLAW: PartDef = hand("dromaeosaurus claw", 2, 1, sharp("claw", 1, 2, 1), 0.10, 0);
/// Stiff tail: +0.5 accuracy (balance). GUESS.
pub static DROMAEOSAURUS_TAIL: PartDef = extra("dromaeosaurus stiff tail", 3, 1, &[Accuracy(0.5)], 0.0);

pub fn dromaeosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &DROMAEOSAURUS_HEAD,
        None,
        &DROMAEOSAURUS_TORSO,
        &biped_legs_first(
            &DROMAEOSAURUS_LEG,
            Some(&DROMAEOSAURUS_SICKLE),
            &DROMAEOSAURUS_ARM,
            Some(&DROMAEOSAURUS_CLAW),
        ),
        &[(&DROMAEOSAURUS_TAIL, Holder::Torso)],
    )
}

// ---- Zanabazar: t3, size 3, T3. The largest troodontid: a clever
// stalker that pounces, and slinks off to heal when hurt. ----

pub static ZANABAZAR_HEAD: PartDef =
    smart_head("zanabazar big-brained head", DI4_HEAD_1X, 8, 2, 5.0, 9, DRAGON_INTELLIGENCE, sharp("bite", 3, 4, 2));
/// Dusk eyes: +2 vision and +1 accuracy. GUESS.
pub static ZANABAZAR_EYES: PartDef = extra("zanabazar dusk eyes", 2, 1, &[Vision(2), Accuracy(1.0)], 0.5);
pub static ZANABAZAR_TORSO: PartDef = torso("zanabazar feathered torso", 30, 3, DI4_TORSO_1X, 25);
/// Stalking legs: a pounce of 2 tiles every 5 turns. GUESS.
pub static ZANABAZAR_LEG: PartDef = PartDef {
    extra: &[Leap(2, 5)],
    point_bonus: 0.5,
    ..limb("zanabazar stalking leg", Lower, 6, 2, true, 0.5, (0.5, 25.0, 1.0))
};
pub static ZANABAZAR_FOOT: PartDef = foot("zanabazar sickle claw foot", 3, 1, sharp("slash", 2, 3, 1), 0.10);
pub static ZANABAZAR_ARM: PartDef = limb("zanabazar long arm", Upper, 4, 1, true, 1.0, (0.0, 6.0, 0.2));
pub static ZANABAZAR_HAND: PartDef = hand("zanabazar grasping hand", 2, 1, sharp("scratch", 1, 2, 1), 0.05, 1);

pub fn zanabazar(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &ZANABAZAR_HEAD,
        None,
        &ZANABAZAR_TORSO,
        &biped_legs_first(&ZANABAZAR_LEG, Some(&ZANABAZAR_FOOT), &ZANABAZAR_ARM, Some(&ZANABAZAR_HAND)),
        &[(&ZANABAZAR_EYES, Holder::Head)],
    )
}

// ======================= Power t4 =======================

// ---- Achillobator: t4, size 4, T3. A heavy raptor that leads the pack:
// it rallies its room and never flinches. ----

pub static ACHILLOBATOR_HEAD: PartDef =
    smart_head("achillobator scarred head", DI4_HEAD_1X, 13, 2, 6.0, 9, DRAGON_INTELLIGENCE, sharp("bite", 3, 5, 2));
/// Battle crest: never frightened (the leader holds its ground). GUESS.
pub static ACHILLOBATOR_CREST: PartDef = extra("achillobator battle crest", 3, 1, &[FearProof], 0.5);
pub static ACHILLOBATOR_TORSO: PartDef = torso("achillobator heavy torso", 30, 4, DI4_TORSO_1X, 25);
pub static ACHILLOBATOR_LEG: PartDef = leg("achillobator heavy leg", 9, 2, 28.0, 0.8);
pub static ACHILLOBATOR_SICKLE: PartDef =
    PartDef { point_bonus: 0.5, ..foot("achillobator sickle claw foot", 5, 1, sharp("slash", 2, 3, 1), 0.15) };
pub static ACHILLOBATOR_ARM: PartDef = limb("achillobator feathered arm", Upper, 6, 1, true, 1.0, (0.0, 8.0, 0.3));
/// A claw, not a hand: it holds no gear.
pub static ACHILLOBATOR_CLAW: PartDef = hand("achillobator claw", 3, 1, sharp("claw", 1, 2, 1), 0.10, 0);

pub fn achillobator(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &ACHILLOBATOR_HEAD,
        None,
        &ACHILLOBATOR_TORSO,
        &biped_legs_first(&ACHILLOBATOR_LEG, Some(&ACHILLOBATOR_SICKLE), &ACHILLOBATOR_ARM, Some(&ACHILLOBATOR_CLAW)),
        &[(&ACHILLOBATOR_CREST, Holder::Head), (&DINOB_BALANCING_TAIL, Holder::Torso)],
    )
}

// ======================= Power t5 =======================

// ---- Tarbosaurus: t5, size 4 (like the tyrannosaurus), T3. The Asian tyrannosaur: a thinking
// apex boss with bone-crushing jaws that won't fight to the death. ----

/// Bone-crusher jaws: the bite ignores 1 armour. GUESS.
pub static TARBOSAURUS_HEAD: PartDef = PartDef {
    extra: &[BoneCrusher(1)],
    point_bonus: 0.5,
    ..smart_head("tarbosaurus cunning head", DI4_HEAD_1X, 22, 3, 5.0, 9, DRAGON_INTELLIGENCE, sharp("bite", 4, 7, 3))
};
/// Scarred hide: every hit on it deals 1 less. GUESS.
pub static TARBOSAURUS_HIDE: PartDef = extra("tarbosaurus scarred hide", 6, 2, &[Armour(1)], 1.0);
pub static TARBOSAURUS_TORSO: PartDef = torso("tarbosaurus torso", 48, 5, DI4_TORSO_1X, 30);
pub static TARBOSAURUS_LEG: PartDef = leg("tarbosaurus pillar leg", 13, 3, 30.0, 0.4);
pub static TARBOSAURUS_FOOT: PartDef = foot("tarbosaurus foot", 6, 2, blunt("stomp", 1, 1, 2), 0.10);
/// Tiny arms: no attack.
pub static TARBOSAURUS_ARM: PartDef = limb("tarbosaurus tiny arm", Upper, 3, 1, false, 0.2, (0.0, 2.0, 0.0));

pub fn tarbosaurus(ids: &mut IdGen) -> Body {
    assemble_necked(
        ids,
        &TARBOSAURUS_HEAD,
        None,
        &TARBOSAURUS_TORSO,
        &biped_legs_first(&TARBOSAURUS_LEG, Some(&TARBOSAURUS_FOOT), &TARBOSAURUS_ARM, None),
        &[(&TARBOSAURUS_HIDE, Holder::Torso)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Species;
    use crate::item_roll::CreatureFamily;

    /// Each species, its glyph, size class and bold.
    const DI4_SPECIES: [(Species, char, i32, bool); 5] = [
        (Species::Saurornithoides, 's', 2, false),
        (Species::Dromaeosaurus, 'd', 3, false),
        (Species::Zanabazar, 'z', 3, false),
        (Species::Achillobator, 'A', 4, false),
        (Species::Tarbosaurus, 'T', 4, false),
    ];

    #[test]
    fn di4_species_build_as_thinking_dinosaurs() {
        for (s, glyph, size, bold) in DI4_SPECIES {
            let b = s.body(&mut IdGen::default());
            assert!(b.parts.iter().any(|p| p.category() == Category::Extra), "{}: no extra", s.name());
            assert!(!b.attacks().is_empty(), "{}: no attack", s.name());
            assert_eq!(s.glyph(), glyph, "{}", s.name());
            assert_eq!(b.size_class(), size, "{}", s.name());
            assert_eq!(s.bold(), bold, "{}", s.name());
            assert_eq!(s.group(), crate::creatures::roster::Group::Dinosaur, "{}", s.name());
            assert_eq!(b.intelligence_tier(), 3, "{}: a thinking mind", s.name());
            assert!(crate::mutate::natural_tier3(s), "{}: loner or guardian only", s.name());
            assert!(crate::creatures::families::families(s).contains(&CreatureFamily::Dinosaur), "{}", s.name());
            for p in &b.parts {
                assert!(part_index(p.def).is_some(), "{}: {} not in ALL_PARTS", s.name(), p.name());
            }
        }
    }

    #[test]
    fn di4_listed_extras_are_where_the_list_puts_them() {
        let mut ids = IdGen::default();
        let has = |b: &Body, e: ExtraEffect| b.parts.iter().any(|p| p.def.extra.contains(&e));
        assert!(has(&saurornithoides(&mut ids), Vision(3)));
        assert!(has(&dromaeosaurus(&mut ids), BoneCrusher(1)));
        assert_eq!(zanabazar(&mut ids).leap(), Some((2, 5)));
        assert!(has(&achillobator(&mut ids), FearProof));
        let t = tarbosaurus(&mut ids);
        assert!(has(&t, BoneCrusher(1)) && has(&t, Armour(1)));
    }
}
