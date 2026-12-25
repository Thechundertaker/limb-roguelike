//! Item generation, scope B: what worn armour, rings, claw blades and held
//! items (shields above all) do to the body's own numbers. The game-side
//! rules that need a hit or a turn (blocks, thorns, wards, turn affixes)
//! are in `src/game/item_defence.rs`.
//!
//! "Worn" gear sits on a part (`Part::armour`, `Part::ring`); "held" gear
//! is in a grip, and counts as its main hand's (`Grip::hands[0]`).
//! Numbers marked GUESS are placeholders (`scripts/list-guesses.sh`).

use crate::body::{Body, Category, DamageType, ExtraEffect, LimbPos, Part, PartId};
use crate::element::Element;
use crate::item_roll::{Affix, Downside};
use crate::items::{Gear, GearId};
use crate::status::StatusKind;

/// Affinity points each element of worn armour or a held shield gives
/// (handoff: "+1 affinity point").
pub const GEAR_AFFINITY: f32 = 1.0;
/// Vision per Watchful (handoff: +2 vision).
pub const WATCHFUL_VISION: i32 = 2;
/// Accuracy per Focused on every attack (handoff: +1).
pub const FOCUSED_ACCURACY: f32 = 1.0;
/// Carry slots per Capacious (handoff: +2).
pub const CAPACIOUS_CARRY: usize = 2;
/// Grip per Grasping (handoff: +1).
pub const GRASPING_GRIP: i32 = 1;
/// Max HP per P of Lifebound (handoff: +2P).
pub const LIFEBOUND_HP: f32 = 2.0;
/// Protection per P of Padded (vs blunt) and Mailed (vs sharp): +2P.
pub const PADDED_PROTECTION: f32 = 2.0;
/// Damage per P a melee attacker takes from Thorned (handoff: P).
pub const THORNED_DAMAGE: f32 = 1.0;
/// Percent of melee hits on the wearer that Thorned answers (Chig,
/// 2026-12-23).
pub const THORNED_CHANCE: i32 = 50;
/// Percent of ranged hits per P that Deflecting makes miss (handoff: 10%).
pub const DEFLECT_PERCENT: f32 = 10.0;
/// Tiles later creatures notice the wearer per Hushed (handoff: 1).
pub const HUSHED_TILES: i32 = 1;
/// Tiles further creatures notice the carrier per Conspicuous (handoff: 2).
pub const CONSPICUOUS_TILES: i32 = 2;
/// Extra damage taken from the element per Element-bane (handoff: +50%).
pub const ELEMENT_BANE_MULT: f32 = 0.5;
/// Effectiveness per item point, for threat colours: the same ratio parts
/// use (`BASE_EFFECTIVENESS` per point). GUESS.
pub const GEAR_EFFECTIVENESS_PER_POINT: f32 = crate::body::BASE_EFFECTIVENESS;

/// Extras a borrowed affix never passes on: they are about the shape of the
/// part itself (a trunk that is a hand, a decoy tail, a guardian seal), so on a
/// piece of gear they would turn the wearing part into something else.
/// GUESS (judgement call).
fn borrowable(e: ExtraEffect) -> bool {
    !matches!(
        e,
        ExtraEffect::Hand
            | ExtraEffect::Seal
            | ExtraEffect::BossMind
            | ExtraEffect::Decoy
            | ExtraEffect::RetractingNeck
            | ExtraEffect::HeadBowl
            | ExtraEffect::ThievingCrop
    )
}

/// The borrowed extras a held item lends its main hand.
pub fn held_extras(g: &Gear) -> impl Iterator<Item = ExtraEffect> + '_ {
    g.borrowed_extras().filter(|e| borrowable(*e))
}

impl Part {
    /// Gear worn on this part: its armour, then its ring.
    pub fn worn(&self) -> impl Iterator<Item = &Gear> + '_ {
        self.armour.iter().chain(self.ring.iter())
    }

    /// Take off everything worn on the part (armour and ring).
    pub fn take_worn(&mut self) -> Vec<Gear> {
        self.armour.take().into_iter().chain(self.ring.take()).collect()
    }

    /// Borrowed extras of the gear worn on this part: they work as the
    /// part's own (`Part::extras`).
    pub fn worn_extras(&self) -> impl Iterator<Item = ExtraEffect> + '_ {
        self.worn().flat_map(held_extras)
    }

    /// Max HP from Lifebound worn on the part (+2P each).
    pub fn worn_hp(&self) -> i32 {
        self.worn().map(|g| (LIFEBOUND_HP * g.level(Affix::Lifebound)).round() as i32).sum()
    }

    /// Grip from Grasping worn on the part (+1 each).
    pub fn worn_grip(&self) -> i32 {
        self.worn().map(|g| GRASPING_GRIP * g.count(Affix::Grasping) as i32).sum()
    }

    /// Claw blades worn on the part, if any.
    pub fn worn_weapon(&self) -> Option<&Gear> {
        self.worn().find(|g| g.def.worn_weapon)
    }
}

impl Body {
    /// Every piece of gear on the body with the part it counts for: worn
    /// gear with its part, held gear with its main hand.
    pub fn all_gear(&self) -> impl Iterator<Item = (&Gear, PartId)> + '_ {
        let worn = self.parts.iter().flat_map(|p| p.worn().map(move |g| (g, p.id)));
        worn.chain(self.grips.iter().map(|g| (&g.gear, g.hands[0])))
    }

    /// `all_gear` that does anything right now: not what a disabled part
    /// wears or holds. What gives the body its stats.
    pub fn working_gear(&self) -> impl Iterator<Item = (&Gear, PartId)> + '_ {
        let worn = self.parts.iter().filter(|p| !p.disabled).flat_map(|p| p.worn().map(move |g| (g, p.id)));
        worn.chain(self.grips.iter().filter(|g| self.grip_works(g)).map(|g| (&g.gear, g.hands[0])))
    }

    /// Worn or held gear by id (a held weapon, a launcher, worn armour,
    /// a ring, claw blades): how hit code finds the gear an `Attack::weapon`
    /// names, claw blades included (they are not in `grips`).
    pub fn gear_by_id(&self, id: GearId) -> Option<&Gear> {
        self.all_gear().map(|(g, _)| g).find(|g| g.id == id)
    }

    /// The gear that covers `part` against a hit: what it wears, and every
    /// held shield (a shield covers the whole body).
    fn covering(&self, part: PartId) -> impl Iterator<Item = &Gear> + '_ {
        let worn = self.part(part).into_iter().flat_map(|p| p.worn());
        worn.chain(self.grips.iter().filter(|g| self.grip_works(g)).map(|g| &g.gear).filter(|g| g.def.shield.is_some()))
    }

    /// Whether `part` is a foot: an appendage on a lower limb (boots).
    fn on_foot(&self, part: PartId) -> bool {
        self.part(part).is_some_and(|p| p.category() == Category::Appendage)
            && self.parent(part).is_some_and(|l| l.category() == Category::Limb && l.pos == LimbPos::Lower)
    }

    /// Whether armour `g` fits `part` at all: the right category, big
    /// enough (`min_size`, barding), the right name (`fits_name`, tail
    /// sheaths and wing guards).
    pub fn wear_check(&self, part: PartId, g: &Gear) -> Result<(), &'static str> {
        let Some(a) = g.armour() else { return Err("that isn't armour") };
        let Some(p) = self.part(part) else { return Err("no such part") };
        if p.category() != a.fits {
            return Err(a.fits.only_takes_armour());
        }
        if p.def.size < a.min_size {
            return Err("that armour only fits a bigger part");
        }
        if let Some(word) = a.fits_name {
            if !p.name().contains(word) {
                return Err(match word {
                    "tail" => "that armour only fits a tail",
                    "wing" => "that armour only fits a wing",
                    _ => "that armour doesn't fit that part",
                });
            }
        }
        Ok(())
    }

    /// Whether `g` fits `part` and the place it would go (ring or armour)
    /// is empty there.
    pub fn can_wear_free(&self, part: PartId, g: &Gear) -> bool {
        let ring = g.armour().is_some_and(|a| a.ring);
        self.wear_check(part, g).is_ok()
            && self.part(part).is_some_and(|p| if ring { p.ring.is_none() } else { p.armour.is_none() })
    }

    /// Take worn gear (armour or ring) off whatever part wears it, by id.
    pub fn take_worn(&mut self, id: GearId) -> Option<Gear> {
        let p = self.parts.iter_mut().find(|p| p.worn().any(|g| g.id == id))?;
        let g = if p.armour.as_ref().is_some_and(|a| a.id == id) { p.armour.take() } else { p.ring.take() };
        p.hp = p.hp.min(p.max_hp());
        g
    }

    /// Speed from gear: armour (plate, greaves, hide and shell, boots on a
    /// foot), shields, Fleet and Sluggish.
    pub fn gear_speed(&self) -> f32 {
        self.working_gear().map(|(g, part)| g.speed(self.on_foot(part) && g.def.armour.is_some())).sum()
    }

    /// Vision from gear: a great helm's -2, Watchful +2 each.
    pub fn gear_vision(&self) -> i32 {
        self.working_gear()
            .map(|(g, _)| g.armour().map_or(0, |a| a.vision) + WATCHFUL_VISION * g.count(Affix::Watchful) as i32)
            .sum()
    }

    /// Accuracy on every attack from gear: Focused +1 each.
    pub fn gear_accuracy(&self) -> f32 {
        self.working_gear().map(|(g, _)| FOCUSED_ACCURACY * g.count(Affix::Focused) as f32).sum()
    }

    /// Evasion from gear: scale armour, a quarterstaff in hand, Evasive.
    pub fn gear_evasion(&self) -> f32 {
        self.working_gear().map(|(g, _)| g.evasion()).sum()
    }

    /// Carry slots from gear: Capacious +2 each.
    pub fn gear_carry(&self) -> usize {
        self.working_gear().map(|(g, _)| CAPACIOUS_CARRY * g.count(Affix::Capacious)).sum()
    }

    /// Protection on `part` from gear other than its armour (which
    /// `Body::protection` counts itself): a ring's, and every held
    /// shield's (on every hit on the body).
    pub fn gear_protection(&self, part: PartId) -> i32 {
        let ring = self.part(part).and_then(|p| p.ring.as_ref()).and_then(|r| r.armour()).map_or(0, |a| a.protection);
        let shields: i32 = self
            .grips
            .iter()
            .filter(|g| self.grip_works(g))
            .filter_map(|g| g.gear.shield())
            .map(|s| s.protection)
            .sum();
        ring + shields
    }

    /// Protection on `part` against a hit of `kind`: Padded vs blunt,
    /// Mailed vs sharp (+2P each), from what covers the part.
    pub fn typed_protection(&self, part: PartId, kind: DamageType) -> i32 {
        let affix = match kind {
            DamageType::Blunt => Affix::Padded,
            DamageType::Sharp => Affix::Mailed,
            DamageType::Elemental => return 0,
        };
        self.covering(part).map(|g| (PADDED_PROTECTION * g.level(affix)).round() as i32).sum()
    }

    /// Elements from worn armour and held shields, one entry per point.
    pub fn gear_affinity(&self) -> Vec<Element> {
        self.working_gear().flat_map(|(g, _)| g.affinity()).collect()
    }

    /// Multiplier on damage of element `e` from Element-bane downsides on
    /// worn and held gear (+50% each).
    pub fn gear_element_bane(&self, e: Element) -> f32 {
        let n: usize = self.working_gear().map(|(g, _)| g.downside_count(Downside::ElementBane(e))).sum();
        1.0 + ELEMENT_BANE_MULT * n as f32
    }

    /// Whether worn or held gear wards off status `kind`.
    pub fn gear_wards(&self, kind: StatusKind) -> bool {
        self.working_gear().any(|(g, _)| g.wards(kind))
    }

    /// Tiles further (positive) or closer (negative) creatures notice this
    /// body from: Conspicuous +2, Hushed -1, each.
    pub fn gear_notice_shift(&self) -> i32 {
        self.working_gear()
            .map(|(g, _)| {
                CONSPICUOUS_TILES * g.downside_count(Downside::Conspicuous) as i32
                    - HUSHED_TILES * g.count(Affix::Hushed) as i32
            })
            .sum()
    }

    /// Damage a melee attacker takes when Thorned gear answers its hit (P
    /// each).
    pub fn thorned(&self) -> i32 {
        self.working_gear().map(|(g, _)| (THORNED_DAMAGE * g.level(Affix::Thorned)).round() as i32).sum()
    }

    /// The best held shield's block chance (percent of ranged hits on the
    /// body it stops), with its name.
    pub fn shield_block(&self) -> Option<(i32, String)> {
        self.grips
            .iter()
            .filter(|g| self.grip_works(g))
            .filter_map(|g| g.gear.shield().map(|s| (s.block, g.gear.name())))
            .filter(|(b, _)| *b > 0)
            .max_by_key(|(b, _)| *b)
    }

    /// Percent of ranged hits Deflecting gear makes miss (10% x P, at
    /// most 95).
    pub fn deflect_chance(&self) -> i32 {
        let p: f32 = self.working_gear().map(|(g, _)| g.level(Affix::Deflecting)).sum();
        ((DEFLECT_PERCENT * p).round() as i32).min(95)
    }

    /// Acceptance gain multiplier for `part` from Bonding gear it wears or
    /// holds as main hand: twice as fast (x2 for one, x3 for two).
    pub fn bonding_mult(&self, part: PartId) -> f32 {
        let n: usize = self.working_gear().filter(|(_, p)| *p == part).map(|(g, _)| g.count(Affix::Bonding)).sum();
        1.0 + n as f32
    }

    /// Item points of everything worn and held (Chig 19/12/21): part of a
    /// creature's score points and threat.
    pub fn gear_points(&self) -> f32 {
        self.all_gear().map(|(g, _)| g.points()).sum()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::body::{human, IdGen, ALL_PARTS, CAT_WHISKERS, HUMAN_FOOT, HUMAN_HAND, HUMAN_TORSO};
    use crate::item_roll::{AffixRoll, Make, Material, Roll};
    use crate::items::{self, GearDef};

    /// A known, worked floor 1 item (P = 1) with these affixes.
    pub fn gear_with(ids: &mut IdGen, def: &'static GearDef, affixes: &[Affix]) -> Gear {
        let affixes = affixes.iter().map(|a| AffixRoll { affix: *a, downside: None }).collect();
        Gear::rolled(ids.next(), def, Roll { floor: 1, make: Make::Worked, affixes, known: true, ..Roll::default() })
    }

    /// A known creature floor 1 item (P = 1.5) with one affix and its downside.
    pub fn creature_with(ids: &mut IdGen, def: &'static GearDef, affix: Affix, down: Downside) -> Gear {
        let affixes = vec![AffixRoll { affix, downside: Some(down) }];
        Gear::rolled(ids.next(), def, Roll { floor: 1, make: Make::Creature, affixes, known: true, ..Roll::default() })
    }

    fn part_of(b: &Body, def: &'static crate::body::PartDef) -> PartId {
        b.parts.iter().find(|p| std::ptr::eq(p.def, def)).unwrap().id
    }

    fn head(b: &Body) -> PartId {
        b.parts.iter().find(|p| p.category() == Category::Head).unwrap().id
    }

    fn hand(b: &Body) -> PartId {
        b.hands()[0]
    }

    #[test]
    fn armour_speed_and_boots_only_on_a_foot() {
        let mut ids = IdGen::default();
        let base = human(&mut ids);
        let mut b = base.clone();
        let torso = part_of(&b, &HUMAN_TORSO);
        b.wear(torso, gear_with(&mut ids, &items::PLATE, &[])).unwrap();
        assert_eq!(b.speed(), base.speed() - 10);
        let mut b = base.clone();
        let foot = part_of(&b, &HUMAN_FOOT);
        b.wear(foot, gear_with(&mut ids, &items::BOOTS, &[])).unwrap();
        assert_eq!(b.speed(), base.speed() + 5);
        let mut b = base.clone();
        let h = hand(&b);
        b.wear(h, gear_with(&mut ids, &items::BOOTS, &[])).unwrap();
        assert_eq!(b.speed(), base.speed(), "boots on a hand give no speed");
        // Fleet +5P, Sluggish -5P (creature: P = 1.5, so +7.5 - 7.5).
        let mut b = base.clone();
        b.wear(foot, gear_with(&mut ids, &items::GAUNTLET, &[Affix::Fleet])).unwrap();
        assert_eq!(b.speed(), base.speed() + 5);
        let mut b = base.clone();
        b.wear(foot, creature_with(&mut ids, &items::GAUNTLET, Affix::Fleet, Downside::Sluggish)).unwrap();
        assert_eq!(b.speed(), base.speed());
    }

    #[test]
    fn vision_evasion_accuracy_carry_grip_and_hp() {
        let mut ids = IdGen::default();
        let base = human(&mut ids);
        let head = head(&base);
        let h = hand(&base);
        let mut b = base.clone();
        b.wear(head, gear_with(&mut ids, &items::GREAT_HELM, &[])).unwrap();
        assert_eq!(b.vision(), base.vision() - 2);
        let mut b = base.clone();
        b.wear(head, gear_with(&mut ids, &items::CAP, &[Affix::Watchful, Affix::Watchful])).unwrap();
        assert_eq!(b.vision(), base.vision() + 4);
        let mut b = base.clone();
        b.wear(head, gear_with(&mut ids, &items::CAP, &[Affix::Focused])).unwrap();
        for (x, y) in b.attacks().iter().zip(base.attacks().iter()) {
            assert_eq!(x.accuracy, y.accuracy + 1);
        }
        let mut b = base.clone();
        b.wear(head, gear_with(&mut ids, &items::CAP, &[Affix::Evasive])).unwrap();
        assert_eq!(b.evasion(), base.evasion() + 1);
        // Scale material: +1 evasion.
        let mut b = base.clone();
        let mut scale = gear_with(&mut ids, &items::CAP, &[]);
        scale.roll.material = Some(Material::Scale);
        scale.roll.make = Make::Creature;
        b.wear(head, scale).unwrap();
        assert_eq!(b.evasion(), base.evasion() + 1);
        // A quarterstaff in hand: +1 evasion.
        let mut b = base.clone();
        b.hold(h, gear_with(&mut ids, &items::QUARTERSTAFF, &[])).unwrap();
        assert_eq!(b.evasion(), base.evasion() + 1);
        let mut b = base.clone();
        b.wear(h, gear_with(&mut ids, &items::GAUNTLET, &[Affix::Capacious])).unwrap();
        assert_eq!(b.carry_capacity(), base.carry_capacity() + 2);
        let mut b = base.clone();
        b.wear(h, gear_with(&mut ids, &items::GAUNTLET, &[Affix::Grasping])).unwrap();
        assert_eq!(b.grip(h), base.grip(h) + 1);
        assert_eq!(b.grip(b.hands()[1]), base.grip(h), "only the wearing hand");
        let mut b = base.clone();
        let max = b.part(h).unwrap().max_hp();
        b.wear(h, gear_with(&mut ids, &items::GAUNTLET, &[Affix::Lifebound])).unwrap();
        assert_eq!(b.part(h).unwrap().max_hp(), max + 2);
        // Taking it off brings HP back under the old max.
        b.part_mut(h).unwrap().hp = max + 2;
        let id = b.part(h).unwrap().armour.as_ref().unwrap().id;
        b.take_worn(id).unwrap();
        assert_eq!(b.part(h).unwrap().hp, max);
    }

    #[test]
    fn padded_mailed_shields_rings_and_affinity() {
        let mut ids = IdGen::default();
        let mut b = human(&mut ids);
        let torso = part_of(&b, &HUMAN_TORSO);
        let h = hand(&b);
        let bare = b.protection(torso);
        b.wear(torso, gear_with(&mut ids, &items::MAIL_SHIRT, &[Affix::Padded])).unwrap();
        assert_eq!(b.typed_protection(torso, DamageType::Blunt), 2);
        assert_eq!(b.typed_protection(torso, DamageType::Sharp), 0);
        assert_eq!(b.typed_protection(h, DamageType::Blunt), 0, "only the part wearing it");
        // A held shield: +1 on every part, its Mailed too.
        let with_shirt = b.protection(torso);
        assert!(with_shirt > bare);
        let other = b.hands()[1];
        b.hold(other, gear_with(&mut ids, &items::SHIELD, &[Affix::Mailed])).unwrap();
        assert_eq!(b.protection(torso), with_shirt + 1);
        assert_eq!(b.protection(h), 1);
        assert_eq!(b.typed_protection(h, DamageType::Sharp), 2);
        assert_eq!(b.shield_block().map(|(x, _)| x), Some(20));
        // A ring under a gauntlet: both worn, the ring's protection counts.
        b.wear(h, gear_with(&mut ids, &items::GAUNTLET, &[])).unwrap();
        b.wear(h, gear_with(&mut ids, &items::RING, &[Affix::Sturdy])).unwrap();
        let p = b.part(h).unwrap();
        assert!(p.armour.is_some() && p.ring.is_some());
        assert_eq!(p.worn().count(), 2);
        assert_eq!(b.protection(h), 1 + 1 + 1, "shield, gauntlet, sturdy ring");
        // Affinity: +1 a point for an element affix on armour.
        let before = b.raw_affinity().get(Element::Fire);
        b.wear(head(&b), gear_with(&mut ids, &items::CAP, &[Affix::Element(Element::Fire)])).unwrap();
        assert_eq!(b.raw_affinity().get(Element::Fire), before + 1.0);
        // Everything comes off: 2 held, 4 worn (shirt, gauntlet, ring, cap).
        assert_eq!(b.strip_gear().len(), 5);
    }

    #[test]
    fn a_shield_hand_makes_no_attack_and_a_tower_shield_slows() {
        let mut ids = IdGen::default();
        let base = human(&mut ids);
        let mut b = base.clone();
        let h = hand(&b);
        b.hold(h, gear_with(&mut ids, &items::SHIELD, &[])).unwrap();
        assert!(b.attacks().iter().all(|a| a.source != h));
        assert_eq!(b.attacks().len(), base.attacks().len() - 1);
        // The AI never drops it as "worse than bare hands".
        assert!(crate::game::weapons_to_shed(&b, &[], true).is_empty());
        let mut b = base.clone();
        b.hold(h, gear_with(&mut ids, &items::TOWER_SHIELD, &[])).unwrap();
        assert_eq!(b.speed(), base.speed() - 10);
        assert_eq!(b.shield_block().map(|(x, _)| x), Some(40));
    }

    #[test]
    fn armour_fitting_rules() {
        let mut ids = IdGen::default();
        let b = human(&mut ids);
        let torso = part_of(&b, &HUMAN_TORSO);
        let barding = gear_with(&mut ids, &items::BARDING, &[]);
        assert!(b.wear_check(torso, &barding).is_err(), "a size 3 torso is too small");
        let mut bear = crate::creatures::mundane::bear(&mut ids);
        let bt = bear.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
        assert!(bear.wear(bt, barding).is_ok());
        // Tail sheaths only on tails, wing guards only on wings.
        let mut rat = crate::creatures::mundane_first::rat(&mut ids);
        let tail = rat.parts.iter().find(|p| p.name().contains("tail")).expect("a rat has a tail").id;
        assert_eq!(rat.part(tail).unwrap().category(), Category::Extra);
        assert!(rat.wear_check(tail, &gear_with(&mut ids, &items::WING_GUARD, &[])).is_err());
        assert!(rat.wear(tail, gear_with(&mut ids, &items::TAIL_SHEATH, &[])).is_ok());
        assert!(rat.protection(tail) >= 2);
        let whiskers = b.parts.len();
        let _ = whiskers;
        assert!(b.wear_check(torso, &gear_with(&mut ids, &items::TAIL_SHEATH, &[])).is_err());
    }

    #[test]
    fn claw_blades_attack_and_leave_the_hand_free() {
        let mut ids = IdGen::default();
        let mut b = human(&mut ids);
        let h = hand(&b);
        let blades = gear_with(&mut ids, &items::CLAW_BLADES, &[]);
        let id = blades.id;
        b.wear(h, blades).unwrap();
        let atk = b.attacks().into_iter().find(|a| a.source == h).unwrap();
        assert_eq!(atk.weapon, Some(id));
        assert_eq!(atk.source_name, "claw blades");
        assert_eq!(atk.damage_type, DamageType::Sharp);
        assert!(b.gear_by_id(id).is_some());
        // The hand still holds a sword, and swings the sword.
        let sword = gear_with(&mut ids, &items::SHORT_SWORD, &[]);
        let sid = sword.id;
        assert!(b.hold(h, sword).is_ok());
        let atk = b.attacks().into_iter().find(|a| a.source == h).unwrap();
        assert_eq!(atk.weapon, Some(sid));
        assert!(b.carry_capacity() > 0);
    }

    #[test]
    fn bonding_doubles_acceptance_gain() {
        let mut ids = IdGen::default();
        let mut a = human(&mut ids);
        let mut b = a.clone();
        let torso = part_of(&a, &HUMAN_TORSO);
        b.wear(torso, gear_with(&mut ids, &items::MAIL_SHIRT, &[Affix::Bonding])).unwrap();
        a.record_event(torso);
        b.record_event(torso);
        let (x, y) = (a.part(torso).unwrap().acceptance, b.part(torso).unwrap().acceptance);
        assert!(x > 0.0 && (y - 2.0 * x).abs() < 1e-5, "{x} {y}");
    }

    #[test]
    fn borrowed_extras_work_worn_and_held() {
        let mut ids = IdGen::default();
        let base = human(&mut ids);
        let whiskers = ALL_PARTS.iter().position(|d| std::ptr::eq(*d, &CAT_WHISKERS)).unwrap() as u16;
        let mut b = base.clone();
        b.wear(head(&b), gear_with(&mut ids, &items::CAP, &[Affix::Borrowed(whiskers)])).unwrap();
        assert_eq!(b.evasion(), base.evasion() + 2);
        let mut b = base.clone();
        let h = hand(&b);
        b.hold(h, gear_with(&mut ids, &items::SHORT_SWORD, &[Affix::Borrowed(whiskers)])).unwrap();
        assert_eq!(b.evasion(), base.evasion() + 2);
        // A borrowed hand never makes the wearing part a hand.
        let trunk = ALL_PARTS.iter().position(|d| d.extra.contains(&ExtraEffect::Hand));
        if let Some(t) = trunk {
            let mut b = base.clone();
            let torso = part_of(&b, &HUMAN_TORSO);
            b.wear(torso, gear_with(&mut ids, &items::MAIL_SHIRT, &[Affix::Borrowed(t as u16)])).unwrap();
            assert!(!b.is_hand(torso));
        }
        let _ = HUMAN_HAND;
    }

    #[test]
    fn gear_points_and_notice_shift_and_wards() {
        let mut ids = IdGen::default();
        let mut b = human(&mut ids);
        assert_eq!(b.gear_points(), 0.0);
        let h = hand(&b);
        let sword = gear_with(&mut ids, &items::SHORT_SWORD, &[Affix::Keen]);
        let pts = sword.points();
        b.hold(h, sword).unwrap();
        assert!(pts > 0.0 && (b.gear_points() - pts).abs() < 1e-5);
        b.wear(head(&b), gear_with(&mut ids, &items::CAP, &[Affix::Hushed])).unwrap();
        assert_eq!(b.gear_notice_shift(), -1);
        b.wear(
            h,
            creature_with(
                &mut ids,
                &items::GAUNTLET,
                Affix::Ward(crate::item_roll::Ward::Bleed),
                Downside::Conspicuous,
            ),
        )
        .unwrap();
        assert_eq!(b.gear_notice_shift(), 1);
        assert!(b.gear_wards(StatusKind::Bleed) && !b.gear_wards(StatusKind::Poison));
        let mut c = human(&mut ids);
        c.wear(head(&c), creature_with(&mut ids, &items::CAP, Affix::Sturdy, Downside::ElementBane(Element::Fire)))
            .unwrap();
        assert_eq!(c.gear_element_bane(Element::Fire), 1.5);
        assert_eq!(c.gear_element_bane(Element::Water), 1.0);
    }
}
