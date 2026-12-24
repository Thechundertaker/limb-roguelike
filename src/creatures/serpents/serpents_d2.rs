//! Roster batch 3, group D2: serpent bodies and many-headed creatures
//! (snake, basilisk, naga, cerberus, chimera, hydra). The rules are in
//! `effects_d2` (slithering, head regrowth on the body) and
//! `game::regrowing_heads` (regrowing heads in play); every head's best attack
//! joins a bump (`Game::bump_attacks`). Bodies are head-rooted: index 0 is
//! the root head, index 1 the torso hanging from it, and extra heads hang
//! from head slots on the torso. Every number is a GUESS.
//!
//! Split by creature group: this file keeps the dragons-and-serpents ones
//! (basilisk, naga, hydra) and what several groups share; the snake is in
//! `mundane_d2`, cerberus and chimera in `beasts_d2`.

use crate::body::*;
use crate::creatures::parts::*;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// A serpent body: a torso that slithers with its own speed and evasion
/// (see `effects_d2`).
const fn serpent_d2(
    name: &'static str,
    max_hp: i32,
    size: i32,
    slots: &'static [Category],
    redirect: i32,
    speed: f32,
    evasion: f32,
) -> PartDef {
    PartDef { lower_speed: speed, lower_evasion: evasion, ..torso(name, max_hp, size, slots, redirect) }
}

/// A serpent's head: holds the body and one extra.
pub(crate) const SERPENT_HEAD_SLOTS: &[Category] = &[S, X];
/// A serpent body: only the (empty) head slot the root head's torso
/// convention keeps.
const SERPENT_BODY_SLOTS: &[Category] = &[H];
/// A naga's upper torso: two arms and the serpent tail (a second
/// structural part).
const NAGA_TORSO_SLOTS: &[Category] = &[H, L, L, S];
/// Hydra: four more heads, four legs and the regrowth stumps.
const HYDRA_TORSO_SLOTS: &[Category] = &[H, H, H, H, L, L, L, L, X];
pub static SNAKE_BODY: PartDef =
    PartDef { point_bonus: 0.5, ..serpent_d2("snake body", 6, 2, SERPENT_BODY_SLOTS, 15, 30.0, 1.5) };
/// Head extra: snake. Feels warm bodies: +2 accuracy.
pub static HEAT_PITS: PartDef = extra("heat pits", 1, 1, &[Accuracy(2.0)], 0.0);

// ---- Basilisk: tier 4, size 3. Poison bite, petrifying gaze. ----

pub static BASILISK_HEAD: PartDef = PartDef {
    extra: &[BiteInflict(Inflict::new(Poison, 2, 3))],
    point_bonus: 1.5,
    // Bite 4-7 (was 3-6, under the tier 2 cobra's: audit finding 35). GUESS.
    ..head("basilisk head", SERPENT_HEAD_SLOTS, 24, 2, 7.0, 10, sharp("bite", 4, 7, 2))
};
pub static BASILISK_BODY: PartDef = PartDef {
    armored: true,
    point_bonus: 0.5,
    ..serpent_d2("basilisk body", 40, 3, SERPENT_BODY_SLOTS, 30, 35.0, 3.0)
};
/// Head extra: basilisk. A stare that can turn you to stone for a moment:
/// 4 tiles, 35% to stun 2 turns, every 8 turns. GUESS: Chig's draft says
/// "can't move 3 turns"; a stun is the nearest status there is.
pub static PETRIFYING_GAZE: PartDef = PartDef {
    element: Some(Element::Earth),
    ranged: Some(NaturalRanged {
        verb: "gaze",
        damage: (0, 0),
        size: 1,
        kind: DamageType::Elemental,
        range: RangeDef { min: 1, max: 4, falloff: 5.0 },
        charges: 1,
        recharge: 8,
        inflict: Some(Inflict::new(Stun, 0, 2).with_chance(35)),
    }),
    ..extra("petrifying gaze", 2, 1, &[OnUse(Inflict::new(Exposed, 1, 1))], 0.0)
};

/// Re-price pass (2026-12-21): head 12 to 24 HP, an armoured (scaly)
/// body. GUESS.
pub fn basilisk_d2(ids: &mut IdGen) -> Body {
    assemble_heads(ids, &BASILISK_HEAD, &BASILISK_BODY, &[], &[], &[(&PETRIFYING_GAZE, 0)])
}

// ---- Naga: tier 4, size 3. A human front on a serpent's tail. ----

pub static NAGA_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    ..head("naga head", SERPENT_HEAD_SLOTS, 12, 2, 6.0, 10, sharp("bite", 3, 5, 1))
};
pub static NAGA_TORSO: PartDef = torso("naga torso", 24, 3, NAGA_TORSO_SLOTS, 20);
pub static NAGA_TAIL: PartDef =
    PartDef { point_bonus: 1.0, ..serpent_d2("naga serpent tail", 28, 3, &[], 15, 40.0, 3.0) };
pub static NAGA_ARM: PartDef = limb("naga arm", Upper, 7, 2, true, 2.0, (1.0, 15.0, 1.0));
pub static NAGA_HAND: PartDef = PartDef {
    name: "naga hand",
    natural: Upper,
    max_hp: 5,
    attack: sharp("rake", 3, 5, 2),
    upper_eff: 0.10,
    grasping: true,
    grip: 2,
    ..BLANK
};
/// Head extra: naga and spitting cobra. A flared hood that unnerves:
/// enemies within 2 tiles -2 accuracy.
pub static COBRA_HOOD: PartDef =
    extra("cobra hood", 3, 1, &[Aura(2, Inflict::new(AccuracyDown, 2, 1)), Conspicuous(2)], 0.0);

pub fn naga_d2(ids: &mut IdGen) -> Body {
    let mut b = assemble_heads(
        ids,
        &NAGA_HEAD,
        &NAGA_TORSO,
        &[],
        &[(&NAGA_ARM, Some(&NAGA_HAND), Upper), (&NAGA_ARM, Some(&NAGA_HAND), Upper)],
        &[(&COBRA_HOOD, 0)],
    );
    let torso = b.parts[1].id;
    b.add(Part::new(ids.next(), &NAGA_TAIL, Lower), Some(torso));
    b
}

// ---- Hydra: tier 5, size 5. Five heads that grow back two for one. ----

pub static HYDRA_HEAD: PartDef = head("hydra head", ANIMAL_HEAD_SLOTS, 8, 2, 5.0, 8, sharp("bite", 2, 3, 2));
pub static HYDRA_TORSO: PartDef = torso("hydra torso", 40, 5, HYDRA_TORSO_SLOTS, 25);
pub static HYDRA_LEG: PartDef = limb("hydra leg", Lower, 10, 3, true, 1.0, (0.0, 18.0, 0.5));
pub static HYDRA_FOOT: PartDef =
    PartDef { name: "hydra clawed foot", max_hp: 5, size: 2, attack: sharp("claw", 1, 3, 2), lower_eff: 0.15, ..BLANK };
/// Torso extra: hydra. Each lost head grows back as two, 5 turns later,
/// up to 9 heads.
pub static REGROWTH_STUMPS: PartDef = PartDef {
    element: Some(Element::Wood),
    size: 2,
    ..extra("regrowth stumps", 4, 1, &[RegrowHeads { delay: 5, count: 2, cap: 9 }, ElementBane(10)], 1.5)
};

pub fn hydra_d2(ids: &mut IdGen) -> Body {
    assemble_heads(
        ids,
        &HYDRA_HEAD,
        &HYDRA_TORSO,
        &[&HYDRA_HEAD; 4],
        &[(&HYDRA_LEG, Some(&HYDRA_FOOT), Lower); 4],
        &[(&REGROWTH_STUMPS, 1)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::beasts_d2::*;
    use crate::creatures::bugs::tests::{check_body, print_stats};
    use crate::creatures::mundane_d2::*;

    fn heads(b: &Body) -> usize {
        b.parts.iter().filter(|p| p.category() == Category::Head).count()
    }

    #[test]
    fn group_d2_bodies_are_well_formed() {
        let mut ids = IdGen::default();
        for (name, b, size, n) in [
            ("snake", snake_d2(&mut ids), 2, 1),
            ("basilisk", basilisk_d2(&mut ids), 3, 1),
            ("naga", naga_d2(&mut ids), 3, 1),
            ("cerberus", cerberus_d2(&mut ids), 4, 3),
            ("chimera", chimera_d2(&mut ids), 4, 3),
            ("hydra", hydra_d2(&mut ids), 5, 5),
        ] {
            check_body(name, &b, size);
            assert_eq!(heads(&b), n, "{name}: heads");
            print_stats(name, &b);
        }
    }

    #[test]
    fn serpents_slither_without_legs() {
        let mut ids = IdGen::default();
        let snake = snake_d2(&mut ids);
        assert!(!snake.parts.iter().any(|p| p.category() == Category::Limb));
        // (50 crawl + 30 slither) x 1.1 for size 2.
        assert_eq!(snake.speed(), 88);
        // 1 base + 1.5 slither, rounded
        assert_eq!(snake.evasion(), 3);
        // A naga's tail is its second structural part, and its legs.
        let naga = naga_d2(&mut ids);
        assert_eq!(naga.parts.iter().filter(|p| p.category() == Category::Structural).count(), 2);
        assert_eq!(naga.speed(), 90);
        assert_eq!(naga.hands().len(), 2);
        let tail = naga.parts.iter().find(|p| std::ptr::eq(p.def, &NAGA_TAIL)).unwrap();
        assert!(tail.tags().contains(&"slithering"));
    }

    #[test]
    fn a_grafted_serpent_tail_speeds_a_legless_human() {
        let mut ids = IdGen::default();
        let mut me = human(&mut ids);
        let legs: Vec<PartId> = me.parts.iter().filter(|p| std::ptr::eq(p.def, &HUMAN_LEG)).map(|p| p.id).collect();
        for l in legs {
            me.sever(l);
        }
        let crawling = me.speed();
        assert_eq!(crawling, 50);
        let torso = me.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_TORSO)).unwrap().id;
        // The tail is structural: `add` grows a slot for it.
        me.add(Part::new(ids.next(), &NAGA_TAIL, Lower), Some(torso));
        assert_eq!(me.speed(), 90);
        assert!(me.evasion() >= 3);
    }

    #[test]
    fn serpent_stats_show_in_the_info_panel() {
        let mut ids = IdGen::default();
        let b = snake_d2(&mut ids);
        let body = b.parts.iter().find(|p| std::ptr::eq(p.def, &SNAKE_BODY)).unwrap();
        let texts: Vec<String> = body.stats().iter().map(|s| s.text()).collect();
        assert!(texts.contains(&"Slither speed +30".to_string()), "{texts:?}");
        assert!(texts.iter().any(|t| t.contains("counts as one more leg")), "{texts:?}");
        let head = &b.parts[0];
        let texts: Vec<String> = head.stats().iter().map(|s| s.text()).collect();
        assert!(texts.iter().any(|t| t.contains("sharp bites: poisoned")), "{texts:?}");
    }
}
