//! Body-side helpers for the reactive extras of roster batch 2, group B
//! (thorns, lifesteal, low-HP triggers, armour rules, decoys, cocoons).
//! The rules that need the game (who attacked, turns, the log) live in
//! `src/game/reactive.rs`. All numbers GUESS.

use crate::body::{Body, Category, ExtraEffect, Part, PartId};

/// Whether `hp` out of `max` is below `pct` percent; 100 or more means hurt
/// at all.
pub fn below(hp: i32, max: i32, pct: i32) -> bool {
    if pct >= 100 {
        hp < max
    } else {
        hp * 100 < pct * max
    }
}

impl Body {
    /// HP left and max HP, summed over the body's core: its heads and
    /// torsos. Limbs are left out, because a lost limb leaves the body and
    /// would take its missing HP with it (GUESS).
    pub fn total_hp(&self) -> (i32, i32) {
        self.parts
            .iter()
            .filter(|p| matches!(p.category(), Category::Head | Category::Structural))
            .fold((0, 0), |(hp, max), p| (hp + p.hp.max(0), max + p.max_hp()))
    }

    /// HP left and max HP over every part on the body (for heals).
    pub fn all_hp(&self) -> (i32, i32) {
        self.parts.iter().fold((0, 0), |(hp, max), p| (hp + p.hp.max(0), max + p.max_hp()))
    }

    /// Whether the body is below `pct` percent of its total HP (100: hurt
    /// at all).
    pub fn below_hp(&self, pct: i32) -> bool {
        let (hp, max) = self.total_hp();
        below(hp, max, pct)
    }

    /// Every effect of every extra that applies right now, with the extra
    /// it comes from: a `WhenHurt` effect gives its inner effect while the
    /// body is hurt enough, and nothing otherwise; a `WhenStill` effect
    /// gives its inner effect while the body stood still (`Body::still`).
    /// An extra doused by fire (`ElementBane`, extras pass) gives nothing but
    /// its `ElementBane`.
    pub fn active_effects(&self) -> impl Iterator<Item = (&Part, ExtraEffect)> + '_ {
        let hurt = self.parts.iter().any(|p| p.extras().any(|e| matches!(e, ExtraEffect::WhenHurt(..))));
        let (hp, max) = if hurt { self.total_hp() } else { (0, 0) };
        let still = self.still;
        let grips = &self.grips;
        self.parts.iter().flat_map(move |p| {
            // Item generation: a held item's borrowed extras count as its
            // main hand's.
            let held = grips
                .iter()
                .filter(move |g| g.hands[0] == p.id && self.grip_works(g))
                .flat_map(|g| crate::item_body::held_extras(&g.gear));
            p.working_effects().chain(held).filter_map(move |e| match e {
                ExtraEffect::WhenHurt(pct, inner) => below(hp, max, pct).then_some((p, *inner)),
                ExtraEffect::WhenStill(inner) => still.then_some((p, *inner)),
                e => Some((p, e)),
            })
        })
    }

    /// The effects of `active_effects`, without their extras.
    pub fn active_extras(&self) -> impl Iterator<Item = ExtraEffect> + '_ {
        self.active_effects().map(|(_, e)| e)
    }

    /// The effects of the extras growing on `part` (barnacles, a decoy
    /// tail, a retracting neck), with each extra's id.
    pub fn effects_on(&self, part: PartId) -> Vec<(PartId, ExtraEffect)> {
        self.children(part)
            .into_iter()
            .filter_map(|c| self.part(c))
            .flat_map(|p| p.working_effects().map(move |e| (p.id, e)))
            .collect()
    }

    /// Damage taken off hits on `part` by `TorsoArmour` extras (curled-up
    /// plates): only structural parts get it.
    pub fn torso_armour(&self, part: PartId) -> i32 {
        if self.part(part).is_none_or(|p| p.category() != Category::Structural) {
            return 0;
        }
        crate::body::extra_total!(self, TorsoArmour) as i32
    }

    /// Multiplier on attack damage from `Damage` extras (moon blood) and
    /// from having fallen (`Body::fallen`).
    pub fn damage_mult(&self) -> f32 {
        let fallen = if self.fallen { crate::body::FALLEN_DAMAGE } else { 0.0 };
        1.0 + crate::body::extra_total!(self, Damage) + fallen + self.prowess.damage
    }

    /// The extra on `part` that would take a hit meant for it (a lizard's
    /// detachable tail), if any.
    pub fn decoy_on(&self, part: PartId) -> Option<PartId> {
        // (An alien part never lets go, whatever an organ gave it.)
        let sheds = |id: PartId| !self.part(id).is_some_and(Part::is_alien);
        self.effects_on(part).into_iter().find(|(id, e)| *e == ExtraEffect::Decoy && sheds(*id)).map(|(id, _)| id)
    }

    /// Whether `part` is a head that can pull itself in (a retracting neck
    /// grows on it).
    pub fn has_retracting_neck(&self, part: PartId) -> bool {
        self.part(part).is_some_and(|p| p.category() == Category::Head)
            && self.effects_on(part).iter().any(|(_, e)| *e == ExtraEffect::RetractingNeck)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::IdGen;
    use crate::creatures::bugs::tests::{check_body, print_stats};
    use crate::creatures::{beasts_b1, bugs, fantastic, humanoids_b1, mundane, oddities_b1, undead_b1, CURLING_PLATES};

    type Maker = fn(&mut IdGen) -> Body;

    /// Every group B creature with its size class.
    fn roster() -> Vec<(&'static str, Maker, i32)> {
        vec![
            ("giant cockroach", bugs::giant_cockroach, 1),
            ("giant caterpillar", bugs::giant_caterpillar, 2),
            ("giant millipede", bugs::giant_millipede, 2),
            ("giant tick", bugs::giant_tick, 1),
            ("giant tarantula", bugs::giant_tarantula, 3),
            ("giant woodlouse", bugs::giant_woodlouse, 1),
            ("badger", mundane::badger, 2),
            ("lizard", mundane::lizard, 1),
            ("hedgehog", mundane::hedgehog, 1),
            ("porcupine", mundane::porcupine, 2),
            ("bear", mundane::bear, 4),
            ("tortoise", mundane::tortoise, 2),
            ("chupacabra", beasts_b1::chupacabra, 2),
            ("salamander", oddities_b1::salamander, 1),
            ("ooze", oddities_b1::ooze, 2),
            ("ghoul", undead_b1::ghoul, 3),
            ("gargoyle", oddities_b1::gargoyle, 2),
            ("troll", humanoids_b1::troll, 4),
            ("werewolf", humanoids_b1::werewolf, 3),
        ]
    }

    /// Bring the body's total HP down to just under `pct` percent, taking
    /// HP off the torso (index 1) and then other parts, never to 0.
    fn hurt_to(b: &mut Body, pct: i32) {
        let (_, max) = b.total_hp();
        let target = pct * max / 100 - 1;
        let order: Vec<usize> = std::iter::once(1).chain((0..b.parts.len()).filter(|i| *i != 1)).collect();
        for i in order {
            let (hp, _) = b.total_hp();
            if hp <= target {
                break;
            }
            let p = &mut b.parts[i];
            p.hp -= (hp - target).min(p.hp - 1);
        }
        assert!(b.below_hp(pct), "could not hurt below {pct}%");
    }

    #[test]
    fn group_b_bodies_are_well_formed() {
        let mut ids = IdGen::default();
        for (name, make, size) in roster() {
            let b = make(&mut ids);
            // The ghoul, troll and werewolf are humanoid: index 1 is still the torso.
            if name != "ghoul" {
                check_body(name, &b, size);
            } else {
                check_body(name, &b, 2);
            }
            assert_eq!(b.parts[1].category(), Category::Structural, "{name}");
            print_stats(name, &b);
        }
        let count = |b: &Body, c| b.parts.iter().filter(|p| p.category() == c).count();
        assert_eq!(count(&bugs::giant_millipede(&mut ids), Category::Limb), 20);
        assert_eq!(count(&bugs::giant_caterpillar(&mut ids), Category::Limb), 16);
        assert_eq!(count(&bugs::giant_woodlouse(&mut ids), Category::Limb), 14);
        assert_eq!(count(&bugs::giant_tick(&mut ids), Category::Limb), 8);
        assert!(bugs::giant_woodlouse(&mut ids).attacks().is_empty(), "a woodlouse never attacks");
        assert!(oddities_b1::ooze(&mut ids).attacks().iter().all(|a| a.damage_type == crate::body::DamageType::Blunt));
        assert_eq!(humanoids_b1::troll(&mut ids).hands().len(), 2);
    }

    #[test]
    fn group_b_effects_read_in_plain_words() {
        let d = |def: &crate::body::PartDef| ExtraEffect::describe_all(def.extra);
        assert_eq!(d(&mundane::QUILLS), "melee attackers take 2 sharp damage, -10 speed");
        assert_eq!(d(&bugs::URTICATING_HAIRS), "melee attackers take 1 damage");
        assert_eq!(d(&bugs::ENGORGING_GUT), "heals 1 HP per sharp hit it deals");
        assert_eq!(
            d(&fantastic::CARRION_GUT),
            "heals 3 HP per kill or part torn off, downside: seen from 2 more tiles away"
        );
        assert_eq!(d(&mundane::FAT_STORES), "heals 1 HP every 4 turns, -5 speed");
        assert_eq!(
            d(&humanoids_b1::TROLL_GLAND),
            "heals 1 HP every turn, downside: -5 affinity for the element that beats your strongest one; that element shuts it down for 5 turns"
        );
        assert_eq!(d(&bugs::CERCI), "below 50% HP: +3 evasion, below 50% HP: +20 speed");
        assert_eq!(
            d(&CURLING_PLATES),
            "below 25% HP: armored torso (hits on it deal 1 less), below 25% HP: +40% torso redirect, below 25% HP: -20 speed"
        );
        assert_eq!(d(&humanoids_b1::MOON_BLOOD), "below 50% HP: +20% damage, below 50% HP: -2 evasion");
        assert_eq!(d(&beasts_b1::DORSAL_SPINES), "melee attackers take 1 sharp damage, when hurt: +5% torso redirect");
        assert_eq!(d(&mundane::LOOSE_SKIN), "the first hit each turn deals 2 less");
        assert_eq!(
            d(&oddities_b1::ACID_MEMBRANE),
            "sharp hits on the part it grows on deal 2 less, melee attackers: 15%: +1 damage from every hit for 2 turns"
        );
        assert_eq!(
            d(&oddities_b1::STONE_WINGS),
            "+5 speed, after standing still: +1 armour (every hit deals 1 less), -1 evasion, flies up to size 2"
        );
        assert_eq!(
            d(&mundane::SPINES),
            "melee attackers take 1 sharp damage, after standing still: +1 armour (every hit deals 1 less)"
        );
        assert_eq!(
            d(&mundane::DETACHABLE_TAIL),
            "once, takes a hit meant for the part it grows on and drops off, +1 evasion"
        );
        assert_eq!(d(&mundane::RETRACTING_NECK), "its head can't be aimed at unless it attacked last turn");
        assert_eq!(
            d(&bugs::SILK_GLAND),
            "once, below 33% HP: a cocoon, 3 turns helpless, then heals half its missing HP"
        );
    }

    #[test]
    fn below_counts_strictly_and_100_means_hurt_at_all() {
        assert!(below(4, 10, 50));
        assert!(!below(5, 10, 50));
        assert!(below(9, 10, 100));
        assert!(!below(10, 10, 100));
    }

    #[test]
    fn cerci_add_evasion_and_speed_below_half() {
        let mut ids = IdGen::default();
        let mut b = bugs::giant_cockroach(&mut ids);
        let (eva, speed) = (b.evasion(), b.speed());
        hurt_to(&mut b, 50);
        assert_eq!(b.evasion(), eva + 3);
        assert_eq!(b.speed(), speed + 20);
    }

    #[test]
    fn curling_plates_armor_the_torso_and_pull_in_hits_below_a_quarter() {
        let mut ids = IdGen::default();
        let mut b = bugs::giant_millipede(&mut ids);
        let trunk = b.parts[1].id;
        let head = b.parts[0].id;
        let (armour, redirect) = (b.protection(trunk), b.redirect_part().unwrap().1);
        hurt_to(&mut b, 50);
        assert_eq!(b.protection(trunk), armour, "not yet at a quarter");
        hurt_to(&mut b, 25);
        assert_eq!(b.protection(trunk), armour + 1);
        assert_eq!(b.protection(head), 0, "only the torso curls up");
        assert_eq!(b.redirect_part().unwrap().1, redirect + 40);
    }

    #[test]
    fn moon_blood_adds_a_fifth_to_damage_below_half() {
        let mut ids = IdGen::default();
        let mut b = humanoids_b1::werewolf(&mut ids);
        let before: Vec<(i32, i32)> = b.attacks().iter().map(|a| a.damage).collect();
        hurt_to(&mut b, 50);
        let after: Vec<(i32, i32)> = b.attacks().iter().map(|a| a.damage).collect();
        for ((lo, hi), (lo2, hi2)) in before.iter().zip(&after) {
            assert_eq!(*lo2, (*lo as f32 * 1.2).round() as i32);
            assert_eq!(*hi2, (*hi as f32 * 1.2).round() as i32);
        }
        assert_eq!(after[0].1, 6, "a 3-5 bite becomes 4-6");
    }

    #[test]
    fn dorsal_spines_add_redirect_once_hurt() {
        let mut ids = IdGen::default();
        let mut b = beasts_b1::chupacabra(&mut ids);
        let r = b.redirect_part().unwrap().1;
        b.parts[1].hp -= 1;
        assert_eq!(b.redirect_part().unwrap().1, r + 5);
    }

    #[test]
    fn decoys_and_necks_sit_on_their_holder() {
        let mut ids = IdGen::default();
        let lizard = mundane::lizard(&mut ids);
        let tail = lizard.parts.iter().find(|p| std::ptr::eq(p.def, &mundane::DETACHABLE_TAIL)).unwrap().id;
        assert_eq!(lizard.decoy_on(lizard.parts[1].id), Some(tail));
        assert_eq!(lizard.decoy_on(lizard.parts[0].id), None);
        let t = mundane::tortoise(&mut ids);
        assert!(t.has_retracting_neck(t.parts[0].id));
        assert!(!t.has_retracting_neck(t.parts[1].id));
    }

    #[test]
    fn strong_reactive_extras_are_worth_more() {
        for def in [&fantastic::CARRION_GUT, &bugs::CERCI, &CURLING_PLATES] {
            assert_eq!(def.point_value(), 1.5, "{}", def.name);
        }
        // 2.0 plus its size-1 Wood affinity (0.15, unrounded per part).
        assert!((humanoids_b1::TROLL_GLAND.point_value() - 2.15).abs() < 1e-4);
        // Both gained a ranged attack (ranged handoff), now priced by the
        // extras-pass formula (`creatures::points`) plus 1.0 for the thorns
        // (0.5 before review 3: the sim says thorns were underpriced).
        assert_eq!(mundane::QUILLS.point_value(), 2.0);
        assert_eq!(bugs::URTICATING_HAIRS.point_value(), 2.0);
    }
}
