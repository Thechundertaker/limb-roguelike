use super::*;
use crate::items::{ALL_GEAR, ARROWS, CUIRASS, HELMET, KNIFE, MASK, ROCK, SPEAR};

fn ctx(floor: u32, make: Make) -> RollCtx {
    RollCtx {
        floor,
        make,
        source: if make == Make::Creature { Some(Species::Crab) } else { None },
        families: Vec::new(),
        better: 0,
    }
}

#[test]
fn rolls_are_deterministic_per_seed() {
    for def in ALL_GEAR.iter().copied() {
        let a = roll_item(&mut Rng::new(7), def, &ctx(6, Make::Creature));
        let b = roll_item(&mut Rng::new(7), def, &ctx(6, Make::Creature));
        assert_eq!(a, b, "{}", def.name);
    }
}

#[test]
fn quality_odds_start_at_70_25_5_0_and_shift_by_floor() {
    assert_eq!(quality_weights(1), [70, 25, 5, 0]);
    for f in 1..=30 {
        let w = quality_weights(f);
        assert_eq!(w.iter().sum::<i32>(), 100, "floor {f}");
        assert!(w.iter().all(|x| *x >= 0), "floor {f}: {w:?}");
        if f < 4 {
            assert_eq!(w[3], 0, "no top tier before floor 4");
        }
        if f > 1 {
            assert!(w[0] < quality_weights(f - 1)[0] || w[0] == 10);
        }
    }
    assert!(quality_weights(4)[3] > 0);
}

#[test]
fn top_tier_never_rolls_before_floor_4() {
    let mut rng = Rng::new(3);
    for floor in 1..4 {
        for _ in 0..2000 {
            let r = roll_item(&mut rng, &SPEAR, &ctx(floor, Make::Worked));
            assert!(r.affixes.len() < 3, "floor {floor}");
        }
    }
}

#[test]
fn worked_items_never_have_downsides_or_curses() {
    let mut rng = Rng::new(11);
    for _ in 0..3000 {
        let def = random_base(&mut rng);
        let r = roll_item(&mut rng, def, &ctx(12, Make::Worked));
        assert!(!r.cursed);
        assert!(r.downsides().next().is_none());
        if def.rolled {
            assert!(r.material.unwrap().is_worked());
        }
    }
}

#[test]
fn creature_items_pair_every_affix_with_a_downside_and_hit_harder() {
    let mut rng = Rng::new(5);
    let mut saw = false;
    for _ in 0..3000 {
        let r = roll_item(&mut rng, &KNIFE, &ctx(12, Make::Creature));
        assert!(r.affixes.iter().all(|a| a.downside.is_some()));
        assert!(!r.material.unwrap().is_worked());
        assert!(KNIFE.creature_materials.contains(&r.material.unwrap()));
        assert_eq!(r.source, Some(Species::Crab));
        saw |= r.affixes.len() == 3;
    }
    assert!(saw);
    let worked = Roll { floor: 1, ..Roll::default() };
    let creature = Roll { floor: 1, make: Make::Creature, ..Roll::default() };
    assert_eq!(creature.power(), worked.power() * CREATURE_AFFIX_MULT);
}

#[test]
fn affix_power_follows_the_floor() {
    assert_eq!(floor_power(1), 1);
    assert_eq!(floor_power(3), 1);
    assert_eq!(floor_power(4), 2);
    assert_eq!(floor_power(7), 3);
}

#[test]
fn plain_bases_stay_plain() {
    let mut rng = Rng::new(1);
    for def in [&ARROWS, &ROCK] {
        assert_eq!(roll_item(&mut rng, def, &ctx(9, Make::Creature)), Roll::default());
    }
}

#[test]
fn banes_roll_only_for_families_present() {
    let mut rng = Rng::new(2);
    let none = (0..4000).any(|_| {
        roll_item(&mut rng, &SPEAR, &ctx(12, Make::Worked)).affixes.iter().any(|a| matches!(a.affix, Affix::Bane(_)))
    });
    assert!(!none, "with no family present, no bane rolls");
    let mut c = ctx(12, Make::Worked);
    c.families = vec![CreatureFamily::Bug];
    let some = (0..4000)
        .any(|_| roll_item(&mut rng, &SPEAR, &c).affixes.iter().any(|a| a.affix == Affix::Bane(CreatureFamily::Bug)));
    assert!(some);
}

#[test]
fn affixes_fit_their_items() {
    let mut rng = Rng::new(9);
    for _ in 0..4000 {
        let def = random_base(&mut rng);
        let r = roll_item(&mut rng, def, &ctx(15, Make::Worked));
        for a in &r.affixes {
            assert!(a.affix.fits(def), "{:?} on {}", a.affix, def.name);
        }
        let mut seen = Vec::new();
        for a in &r.affixes {
            assert!(!seen.contains(&a.affix), "{:?} twice on {}", a.affix, def.name);
            seen.push(a.affix);
        }
    }
}

#[test]
fn every_base_can_roll_something() {
    for def in ALL_GEAR.iter().copied().filter(|d| d.rolled) {
        assert!(Affix::pool().iter().any(|a| a.fits(def)), "{} takes no affix", def.name);
        assert!(!def.creature_materials.is_empty(), "{} has no creature material", def.name);
    }
}

#[test]
fn materials_change_stats() {
    let mut g = Gear::new(1, &KNIFE);
    let base = g.melee().unwrap();
    g.roll.material = Some(Material::Steel);
    let steel = g.melee().unwrap();
    assert_eq!(steel.damage, (base.damage.0 + 1, base.damage.1 + 1));
    assert_eq!(steel.accuracy, base.accuracy + 1);
    assert_eq!(g.max_durability(), (KNIFE.durability as f32 * 1.6).round() as i32);
    let mut h = Gear::new(2, &HELMET);
    h.roll.material = Some(Material::Shell);
    assert_eq!(h.armour().unwrap().protection, 4);
    assert_eq!(h.armour().unwrap().speed, -5);
    let mut c = Gear::new(3, &CUIRASS);
    c.roll.material = Some(Material::Wood);
    assert_eq!(c.armour().unwrap().protection, 1);
}

#[test]
fn names_hide_affixes_until_known() {
    let mut g = Gear::new(1, &SPEAR);
    g.roll = Roll {
        material: Some(Material::Iron),
        floor: 1,
        affixes: vec![
            AffixRoll { affix: Affix::Keen, downside: None },
            AffixRoll { affix: Affix::Ward(Ward::Bleed), downside: None },
        ],
        ..Roll::default()
    };
    assert_eq!(g.name(), "enchanted iron spear");
    assert!(g.roll_lines().iter().any(|l| l == "unknown enchantment"));
    g.roll.known = true;
    assert_eq!(g.name(), "Keen iron spear of Clotting");
    assert_eq!(Gear::new(2, &KNIFE).name(), "knife");
}

#[test]
fn downsides_and_curse_show_before_the_affixes_once_known() {
    let mut g = Gear::new(1, &SPEAR);
    g.roll = Roll {
        material: Some(Material::Bone),
        make: Make::Creature,
        floor: 1,
        affixes: vec![
            AffixRoll { affix: Affix::Keen, downside: Some(Downside::Clumsy) },
            AffixRoll { affix: Affix::Balanced, downside: Some(Downside::Clumsy) },
            AffixRoll { affix: Affix::Serrated, downside: Some(Downside::Fragile) },
        ],
        cursed: true,
        ..Roll::default()
    };
    // Unknown: nothing about downsides or the curse.
    assert!(g.downside_notes().is_empty());
    assert!(!g.roll_lines().iter().any(|l| l.starts_with("Downsides") || l.starts_with("Cursed")));
    g.roll.known = true;
    // Two Clumsy at P 1.5 each: -3 accuracy, listed once.
    assert_eq!(g.downside_notes(), vec!["Clumsy (-3 accuracy)", "Fragile (durability halved)"]);
    let lines = g.roll_lines();
    let at =
        |p: &str| lines.iter().position(|l| l.starts_with(p)).unwrap_or_else(|| panic!("no {p} line in {lines:?}"));
    assert_eq!(lines[at("Downsides")], "Downsides: Clumsy (-3 accuracy), Fragile (durability halved)");
    assert!(at("Cursed") < at("Downsides") && at("Downsides") < at("Keen"));
    assert!(!lines[at("Keen")].contains("Clumsy"));
}

#[test]
fn masks_have_stronger_affixes() {
    let mut m = Gear::new(1, &MASK);
    m.roll.floor = 1;
    assert_eq!(m.power(), BARE_AFFIX_MULT);
    assert_eq!(Gear::new(2, &HELMET).power(), 1.0);
}

#[test]
fn uniques_carry_their_affixes() {
    for u in &UNIQUES {
        let g = unique_gear(1, u, 5);
        assert_eq!(g.name(), u.name);
        assert_eq!(g.color_tier(), 4);
        assert_eq!(g.roll.cursed, u.cursed);
    }
}
