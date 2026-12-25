//! The attacks a body can make.

use super::*;

impl Body {
    /// Accuracy of an attack made by `part` (or thrown from it): the best
    /// head's accuracy plus the upper limb it sits on, if any, plus the
    /// body's extras (a tail).
    pub fn accuracy_from(&self, part: PartId) -> f32 {
        let mut acc = self.head_accuracy() + self.extra_accuracy();
        if let (Some(p), Some(limb)) =
            (self.part(part), self.parent(part).filter(|l| l.category() == Category::Limb && !l.numbed))
        {
            if limb.pos == LimbPos::Upper {
                acc += limb.def.upper_accuracy
                    * (1.0 + appendage_eff(p, LimbPos::Upper))
                    * (1.0 + limb.acceptance_bonus());
            }
        }
        acc
    }

    /// Every melee attack the body can make, with upper-limb accuracy and
    /// lower-limb damage bonuses applied. Acceptance bonuses multiply the
    /// limb's contribution (its own bonus) and the attack's damage range
    /// (the attacking part's bonus, rounded). A hand holding a weapon makes
    /// the weapon's attack instead of its own (helper hands make none);
    /// the hand's acceptance scales the weapon's damage too (GUESS). A hand
    /// holding a shield makes no attack; an appendage wearing claw blades
    /// and holding nothing attacks with the blades (item generation).
    pub fn attacks(&self) -> Vec<Attack> {
        self.attacks_without(None)
    }

    /// `attacks` as they would be with the held gear `without` let go of
    /// (None: as the body is now).
    pub fn attacks_without(&self, without: Option<GearId>) -> Vec<Attack> {
        let base_acc = self.head_accuracy() + self.extra_accuracy();
        let mut out = Vec::new();
        for p in self.parts.iter().filter(|p| p.works()) {
            let mut held = self.grips_of(p.id).filter(|g| Some(g.gear.id) != without).peekable();
            if held.peek().is_none() {
                out.extend(self.attack_of(p, None, base_acc));
            }
            out.extend(held.filter_map(|g| self.attack_of(p, Some(g), base_acc)));
        }
        out
    }

    /// The attack a part makes with what it holds in `grip`, or by itself.
    fn attack_of(&self, p: &Part, grip: Option<&Grip>, base_acc: f32) -> Option<Attack> {
        if grip.is_some_and(|g| g.hands[0] != p.id) {
            return None;
        }
        // Something it can't use fills the hand.
        if grip.is_some_and(|g| !self.grip_works(g)) {
            return None;
        }
        // Item generation: a hand holding a shield makes no attack.
        if grip.is_some_and(|g| g.gear.def.shield.is_some()) {
            return None;
        }
        // A held weapon's attack, else worn claw blades' (the
        // appendage stays free to hold and carry).
        let weapon: Option<(&Gear, crate::items::MeleeDef, &[PartId])> = match grip {
            Some(g) => g.gear.melee().map(|m| (&g.gear, m, &g.hands[1..])),
            None => p.worn_weapon().and_then(|b| b.melee().map(|m| (b, m, &[][..]))),
        };
        let (verb, damage, size, kind, source_name, extra_acc) = match (weapon, &p.def.attack) {
            (Some((g, m, _)), _) => (m.verb, m.damage, m.size, m.kind, g.def.name, m.accuracy),
            (None, Some(atk)) => (atk.verb, atk.damage, atk.size, atk.damage_type(), p.name(), 0),
            (None, None) => return None,
        };
        let mut acc = base_acc + extra_acc as f32;
        let mut dmg_bonus = 0.0;
        if let Some(limb) = self.parent(p.id).filter(|l| l.category() == Category::Limb && !l.numbed) {
            let accepted = 1.0 + limb.acceptance_bonus();
            match limb.pos {
                LimbPos::Upper => acc += limb.def.upper_accuracy * (1.0 + appendage_eff(p, LimbPos::Upper)) * accepted,
                LimbPos::Lower => {
                    dmg_bonus = limb.def.lower_damage * (1.0 + appendage_eff(p, LimbPos::Lower)) * accepted
                }
            }
        }
        let bonus = dmg_bonus.round() as i32;
        let own = (1.0 + p.acceptance_bonus()) * self.damage_mult();
        let scale = |d: i32| (d as f32 * own).round() as i32;
        Some(Attack {
            source: p.id,
            source_name,
            verb,
            damage: (scale(damage.0) + bonus, scale(damage.1) + bonus),
            size,
            accuracy: acc.round() as i32,
            damage_type: kind,
            element: match weapon {
                Some((g, _, _)) => g.attack_element(),
                None => p.def.attack_element(),
            },
            weapon: weapon.map(|(g, _, _)| g.id),
            helpers: weapon.map(|(_, _, h)| h.to_vec()).unwrap_or_default(),
            range: None,
        })
    }

    /// Ranged attacks that need no thrown item: shots from held launchers
    /// that are loaded, and natural ranged attacks of parts.
    /// Throws are worked out by the game, which knows the inventory.
    pub fn ranged_attacks(&self) -> Vec<Attack> {
        let mut out = Vec::new();
        for g in self.grips.iter().filter(|g| self.grip_works(g)) {
            let (Some(l), Some(ammo)) = (g.gear.launcher(), g.gear.loaded.as_ref()) else { continue };
            // Item generation: a crossbow that has shot needs its reload
            // turn first; a sling's loaded rock is stone ammo.
            if g.gear.reloading {
                continue;
            }
            let Some(a) = crate::game::item_ranged::ammo_def(ammo) else { continue };
            let main = g.hands[0];
            let mut range = l.range;
            range.falloff += crate::items::AMMO_FALLOFF_PER_SIZE * ammo.def.size as f32;
            out.push(Attack {
                source: main,
                source_name: g.gear.def.name,
                verb: l.verb,
                damage: {
                    let bonus = g.gear.damage_bonus();
                    ((a.damage.0 + bonus).max(1), (a.damage.1 + bonus).max(1))
                },
                size: ammo.def.size,
                accuracy: (self.accuracy_from(main) + l.accuracy as f32).round() as i32,
                damage_type: a.damage_type,
                element: g.gear.attack_element(),
                weapon: Some(g.gear.id),
                helpers: g.hands[1..].to_vec(),
                range: Some(range),
            });
        }
        for p in self.parts.iter().filter(|p| p.works()) {
            let Some(r) = &p.def.ranged else { continue };
            out.push(Attack {
                source: p.id,
                source_name: p.name(),
                verb: r.verb,
                damage: r.damage,
                size: r.size,
                accuracy: self.accuracy_from(p.id).round() as i32,
                damage_type: r.kind,
                element: p.def.attack_element(),
                weapon: None,
                helpers: Vec::new(),
                range: Some(r.range),
            });
        }
        out
    }
}
