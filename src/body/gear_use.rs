//! Carrying, holding and wearing gear.

use super::*;

/// A weapon or launcher held in one or more hands. `hands[0]` is the main
/// hand, which makes the weapon's attack; the others only help hold it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Grip {
    pub gear: Gear,
    pub hands: Vec<PartId>,
}

/// Inventory slots per appendage (items pass 1): an appendage on an upper
/// limb gives 2, a grasping one there 4; a grasping appendage anywhere else
/// gives 2. A human with two hands carries 8.
pub const CARRY_ARM_APPENDAGE: usize = 2;
pub const CARRY_ARM_GRASPING: usize = 4;
pub const CARRY_OTHER_GRASPING: usize = 2;

impl Body {
    /// Inventory capacity (items pass 1): 0 without an appendage on an
    /// upper limb or a grasping appendage. See `CARRY_*`. A disabled hand
    /// still carries its share: nothing is dropped for it.
    pub fn carry_capacity(&self) -> usize {
        if let Some(whole) = self.as_if_whole() {
            return whole.carry_capacity();
        }
        self.parts
            .iter()
            .filter(|p| p.category() == Category::Appendage)
            .map(|p| {
                let on_arm =
                    self.parent(p.id).is_some_and(|l| l.category() == Category::Limb && l.pos == LimbPos::Upper);
                match (on_arm, p.def.grasping) {
                    (true, true) => CARRY_ARM_GRASPING,
                    (true, false) => CARRY_ARM_APPENDAGE,
                    (false, true) => CARRY_OTHER_GRASPING,
                    (false, false) => 0,
                }
            })
            .sum::<usize>()
            + self.extra_carry()
            + self.gear_carry()
    }

    pub fn can_carry(&self) -> bool {
        self.carry_capacity() > 0
    }

    // ---- Held gear and armour ----

    /// A hand: a grasping appendage on an upper limb, or an extra that
    /// works as one (`ExtraEffect::Hand`, a trunk). Only hands hold
    /// weapons and throw.
    pub fn is_hand(&self, id: PartId) -> bool {
        (self.part(id).is_some_and(|p| p.def.grasping && p.category() == Category::Appendage)
            && self.parent(id).is_some_and(|l| l.category() == Category::Limb && l.pos == LimbPos::Upper))
            || self.is_hand_extra(id)
    }

    /// Every working hand on the body, in body order.
    pub fn hands(&self) -> Vec<PartId> {
        self.parts.iter().filter(|p| p.works()).map(|p| p.id).filter(|id| self.is_hand(*id)).collect()
    }

    /// The grip a hand takes part in (as main hand or helper): the first, if
    /// it is in two.
    pub fn grip_of(&self, hand: PartId) -> Option<&Grip> {
        self.grips_of(hand).next()
    }

    /// Every grip a hand takes part in: one at most, or two
    /// (`ExtraEffect::HoldsTwo`).
    pub fn grips_of(&self, hand: PartId) -> impl Iterator<Item = &Grip> + '_ {
        self.grips.iter().filter(move |g| g.hands.contains(&hand))
    }

    /// How many things a hand can hold at once. A disabled one keeps its hold.
    fn holds(&self, hand: PartId) -> usize {
        let two = self.part(hand).is_some_and(|p| p.all_extras().any(|e| e == ExtraEffect::HoldsTwo));
        1 + usize::from(two)
    }

    /// Whether a hand must let go of something to hold anything more.
    pub fn hand_is_full(&self, hand: PartId) -> bool {
        self.grips_of(hand).count() >= self.holds(hand)
    }

    /// The grip holding a piece of gear.
    pub fn grip_with(&self, gear: GearId) -> Option<&Grip> {
        self.grips.iter().find(|g| g.gear.id == gear)
    }

    /// Whether these hands (all hands of this body) can hold a weapon of
    /// `size`: biggest grip + one per extra hand >= size.
    #[allow(clippy::int_plus_one)] // reads like the design: grip + extra hands >= size
    pub fn hands_can_hold(&self, hands: &[PartId], size: i32) -> bool {
        let biggest = hands.iter().map(|h| self.grip(*h)).max().unwrap_or(0);
        !hands.is_empty() && biggest + hands.len() as i32 - 1 >= size
    }

    /// The hands that would hold gear of `size` with `main` as the main
    /// hand: `main`, then as few other hands as it takes, free hands
    /// before busy ones and bigger grips first. A busy hand drops what it
    /// holds when the new gear goes in.
    pub fn hands_for(&self, main: PartId, size: i32) -> Result<Vec<PartId>, &'static str> {
        if !self.is_hand(main) {
            return Err("only a grasping appendage on an upper limb can hold that");
        }
        if self.part(main).is_some_and(|p| p.disabled) {
            return Err("that hand is disabled");
        }
        if self.part(main).is_some_and(|p| p.numbed) {
            return Err("that hand is numb");
        }
        let mut others: Vec<PartId> = self.hands().into_iter().filter(|h| *h != main).collect();
        others.sort_by_key(|h| (self.hand_is_full(*h), -self.grip(*h)));
        let mut hands = vec![main];
        let mut rest = others.into_iter();
        while !self.hands_can_hold(&hands, size) {
            match rest.next() {
                Some(h) => hands.push(h),
                None => return Err("you don't have enough hands to hold that"),
            }
        }
        Ok(hands)
    }

    /// Hold a weapon or launcher with `main` as the main hand. Returns the
    /// gear the hands let go of to take it. On refusal the gear comes back.
    pub fn hold(&mut self, main: PartId, gear: Gear) -> Result<Vec<Gear>, (Gear, &'static str)> {
        if !gear.def.holdable() {
            return Err((gear, "that isn't something to hold"));
        }
        let hands = match self.hands_for(main, gear.size()) {
            Ok(h) => h,
            Err(why) => return Err((gear, why)),
        };
        // A full hand lets go of what it has held longest.
        let full = hands.iter().filter(|h| self.hand_is_full(**h));
        let going: Vec<GearId> = full.filter_map(|h| self.grip_of(*h)).map(|g| g.gear.id).collect();
        let (freed, kept): (Vec<Grip>, Vec<Grip>) =
            std::mem::take(&mut self.grips).into_iter().partition(|g| going.contains(&g.gear.id));
        self.grips = kept;
        self.grips.push(Grip { gear, hands });
        Ok(freed.into_iter().map(|g| g.gear).collect())
    }

    /// Let go of held gear.
    pub fn release(&mut self, gear: GearId) -> Option<Gear> {
        let i = self.grips.iter().position(|g| g.gear.id == gear)?;
        Some(self.grips.remove(i).gear)
    }

    /// Put armour on a part. Returns the armour it was wearing before. On
    /// refusal the armour comes back.
    /// A ring goes in the part's ring place (`Part::ring`), anything else
    /// in its armour place (`Body::wear_check` has the fitting rules).
    pub fn wear(&mut self, part: PartId, armour: Gear) -> Result<Option<Gear>, (Gear, &'static str)> {
        if let Err(why) = self.wear_check(part, &armour) {
            return Err((armour, why));
        }
        let ring = armour.armour().is_some_and(|a| a.ring);
        let p = self.part_mut(part).expect("wear_check found the part");
        let old = if ring { p.ring.replace(armour) } else { p.armour.replace(armour) };
        p.hp = p.hp.min(p.max_hp());
        Ok(old)
    }

    /// Damage taken off each hit on a part: 1 for a naturally armored part,
    /// plus its worn armour, plus extras growing on it (barnacles).
    pub fn protection(&self, part: PartId) -> i32 {
        self.part(part).map_or(0, |p| {
            let raw = self.raw_protection(part);
            // Creature batch 3: corroding bites eat it away, down to 0.
            if p.corroded > 0 {
                (raw - p.corroded).max(0)
            } else {
                raw
            }
        })
    }

    /// `protection` before any corrosion (creature batch 3).
    pub fn raw_protection(&self, part: PartId) -> i32 {
        self.part(part).map_or(0, |p| {
            (if p.def.armored { 1 } else { 0 })
                + p.organ.armour
                + self.own_protection(p)
                + p.armour.as_ref().and_then(|a| a.armour()).map_or(0, |a| a.protection)
                + self.gear_protection(part)
                + self.extra_protection(part)
                + self.torso_armour(part)
        })
    }

    /// Drop every grip that can no longer be held (a hand gone, moved to a
    /// lower slot, or too few hands left) and return its gear. A disabled
    /// hand keeps its hold, though what it holds can't be used.
    pub fn check_grips(&mut self) -> Vec<Gear> {
        if let Some(mut whole) = self.as_if_whole() {
            let dropped = whole.check_grips();
            self.grips = whole.grips;
            return dropped;
        }
        let mut dropped = Vec::new();
        let mut i = 0;
        while i < self.grips.len() {
            let g = &self.grips[i];
            let earlier = &self.grips[..i];
            let room = |h: &PartId| earlier.iter().filter(|e| e.hands.contains(h)).count() < self.holds(*h);
            let ok =
                g.hands.iter().all(|h| self.is_hand(*h) && room(h)) && self.hands_can_hold(&g.hands, g.gear.size());
            if ok {
                i += 1;
            } else {
                dropped.push(self.grips.remove(i).gear);
            }
        }
        dropped
    }

    /// Take every held item and every piece of worn armour off the body.
    pub fn strip_gear(&mut self) -> Vec<Gear> {
        let mut out: Vec<Gear> = self.grips.drain(..).map(|g| g.gear).collect();
        for p in self.parts.iter_mut() {
            out.extend(p.armour.take());
            out.extend(p.ring.take());
        }
        out
    }
}
