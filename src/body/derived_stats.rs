//! Speed, senses, evasion and other numbers worked out from the parts.

use super::*;

/// The biggest size class that fits through a Warren's low tunnels (Chig).
pub const TUNNEL_SIZE: i32 = 2;

impl Body {
    /// What the body can cross: it swims with any working part that does,
    /// and flies with any working one that carries its size. Stilts cross
    /// what wings do. Small bodies fit through low tunnels.
    pub fn moves(&self) -> Moves {
        let mut moves = Moves::ON_FOOT;
        let mut carried = 0;
        for e in self.parts.iter().filter(|p| p.works()).flat_map(|p| p.extras()) {
            match e {
                ExtraEffect::Swims => moves.swims = true,
                ExtraEffect::Flies(n) => carried = carried.max(n),
                ExtraEffect::Strides => moves.flies = true,
                _ => {}
            }
        }
        let size = self.size_class();
        moves.flies |= carried > 0 && size <= carried;
        moves.fits_tunnels = size <= TUNNEL_SIZE;
        moves
    }

    /// The biggest size class its working wings carry; None without any.
    pub fn wing_limit(&self) -> Option<i32> {
        let flies = |e| if let ExtraEffect::Flies(n) = e { Some(n) } else { None };
        self.parts.iter().filter(|p| p.works()).flat_map(|p| p.extras()).filter_map(flies).max()
    }

    /// Size class (Chig 2026-12-19): round(0.7 T + 0.3 (O + 1)), 1 to 5,
    /// where T is the biggest structural part (the biggest part of any kind
    /// with no torso) and O the mean size of heads and limbs, appendages at
    /// half weight. Limbs usually run one size under their torso, hence
    /// the +1. With no heads, limbs or appendages, O + 1 = T.
    pub fn size_class(&self) -> i32 {
        let structural = self.parts.iter().filter(|p| p.category() == Category::Structural).map(|p| p.def.size).max();
        let Some(t) = structural.or_else(|| self.parts.iter().map(|p| p.def.size).max()) else { return 1 };
        // Heads and limbs count fully, appendages half; extras not at all.
        let (mut sum, mut weight) = (0.0f32, 0.0f32);
        for p in &self.parts {
            let w = match p.category() {
                Category::Head | Category::Limb => 1.0,
                Category::Appendage => SIZE_APPENDAGE_WEIGHT,
                Category::Structural | Category::Extra => continue,
            };
            sum += w * p.def.size as f32;
            weight += w;
        }
        let others = if weight > 0.0 { sum / weight + 1.0 } else { t as f32 };
        let size = SIZE_TORSO_WEIGHT * t as f32 + (1.0 - SIZE_TORSO_WEIGHT) * others;
        (size.round() as i32).clamp(1, t.max(5))
    }

    /// The best head's accuracy, raised by that head's acceptance (a numbed
    /// or disabled head gives none).
    pub fn head_accuracy(&self) -> f32 {
        self.parts
            .iter()
            .filter(|p| p.category() == Category::Head && p.works())
            .map(|p| p.accepted(p.def.accuracy))
            .fold(self.core_accuracy(), f32::max)
    }

    /// Total intelligence: the sum over every living head, each raised by
    /// its acceptance (more heads = smarter), and whatever other parts add.
    pub fn intelligence(&self) -> f32 {
        let heads = self.parts.iter().filter(|p| p.category() == Category::Head && p.hp > 0);
        // Not `extra_total!`: which parts work follows from this.
        let added = self.parts.iter().filter(|p| p.hp > 0).flat_map(|p| p.all_extras());
        let added = added.map(|e| match e {
            ExtraEffect::Intelligence(x) => x as f32,
            ExtraEffect::BossMind => BOSS_INTELLIGENCE,
            _ => 0.0,
        });
        heads.map(|p| p.accepted(p.def.intel())).sum::<f32>() + added.sum::<f32>() + self.core_intelligence()
    }

    /// Intelligence tier 1 to 4 (`intelligence_tier`), recomputed from the
    /// heads the body has right now.
    pub fn intelligence_tier(&self) -> u32 {
        intelligence_tier(self.intelligence())
    }

    /// The best head's vision range, raised by that head's acceptance
    /// (rounded).
    pub fn vision(&self) -> i32 {
        self.parts
            .iter()
            .filter(|p| !p.disabled)
            // Creature batch 3: a living hollow part sees like a head (its
            // own vision, else `HOLLOW_VISION`).
            .filter_map(|p| match p.category() {
                Category::Head => Some((p, p.def.vision)),
                _ if p.hp > 0 && p.has_extra(ExtraEffect::Hollow) => {
                    Some((p, if p.def.vision > 0 { p.def.vision } else { HOLLOW_VISION }))
                }
                _ => None,
            })
            // A numbed head sees only what is next to it.
            .map(|(p, v)| if p.numbed { v.min(1) } else { p.accepted(v as f32).round() as i32 })
            .max()
            .max(self.core_vision())
            // Extras pass: negative vision (a cyclops eye) never leaves a
            // seeing body blind.
            .map_or(0, |v| (v + self.extra_vision() + self.gear_vision()).max(1))
    }

    /// Vision added by extras (ears). Only counts while the body has a
    /// head to see with.
    pub(super) fn extra_vision(&self) -> i32 {
        extra_total!(self, Vision) as i32
    }

    /// Accuracy added by extras (a tail) to every attack and throw.
    pub fn extra_accuracy(&self) -> f32 {
        extra_total!(self, Accuracy) + self.gear_accuracy() + self.prowess.accuracy as f32
    }

    /// Extra HP healed by extras (a nose) each time the body regenerates
    /// (every `REGEN_TURNS` turns).
    pub fn regen_bonus(&self) -> i32 {
        extra_total!(self, Regen) as i32
    }

    /// Damage taken off every hit on a part by the extras growing on it
    /// (barnacles protect the part that holds them, not the whole body).
    pub(super) fn extra_protection(&self, part: PartId) -> i32 {
        self.children(part)
            .iter()
            .filter_map(|c| self.part(*c))
            .flat_map(|p| p.working_effects())
            .map(|e| if let ExtraEffect::Protection(x) = e { x } else { 0 })
            .sum()
    }

    /// What a part takes off hits on itself (the Dense affix).
    pub(super) fn own_protection(&self, p: &Part) -> i32 {
        p.working_effects().map(|e| if let ExtraEffect::OwnProtection(x) = e { x } else { 0 }).sum()
    }

    /// Inventory capacity added by extras (the dung beetle's strongback).
    pub(super) fn extra_carry(&self) -> usize {
        self.extra_sum(|e| if let ExtraEffect::Carry(x) = e { x.max(0) as f32 } else { 0.0 }) as usize
    }

    /// Heal `amount` HP, one at a time, each on the most hurt part.
    pub fn regenerate(&mut self, amount: i32) {
        for _ in 0..amount {
            let Some(p) = self.parts.iter_mut().filter(|p| p.can_mend()).max_by_key(|p| p.max_hp() - p.hp) else {
                break;
            };
            p.hp += 1;
        }
        self.refresh_alien_parts();
    }

    /// A structural part's own redirect chance in percent, raised by its
    /// acceptance: redirect x (1 + bonus), plus redirect extras (a wolf's
    /// thick ruff).
    pub(super) fn torso_redirect(&self, p: &Part) -> i32 {
        let extra = extra_total!(self, Redirect) as i32;
        p.accepted(p.def.redirect as f32).round() as i32 + extra
    }

    /// The structural part most likely to pull hits onto itself, and its
    /// percent chance.
    pub fn redirect_part(&self) -> Option<(PartId, i32)> {
        self.parts
            .iter()
            .filter(|p| p.category() == Category::Structural && p.def.redirect > 0 && !p.disabled)
            .map(|p| (p.id, self.torso_redirect(p)))
            .max_by_key(|(_, r)| *r)
    }

    /// The torso that may throw itself in front of a hit on `target`, and
    /// its percent chance. A hit on a head goes to the head's own torso
    /// (the structural part holding it, or else the first structural part
    /// it holds) at double that torso's chance, at most 95% (Chig,
    /// 2026-12-11). Any other hit, or a head with no torso next to it (or
    /// only ones that never redirect), uses `redirect_part` as is (GUESS:
    /// not doubled).
    pub fn redirect_for(&self, target: PartId) -> Option<(PartId, i32)> {
        let is_head = self.part(target).is_some_and(|p| p.category() == Category::Head);
        if is_head {
            let redirects = |p: &Part| p.category() == Category::Structural && p.def.redirect > 0 && !p.disabled;
            let own = self
                .parent(target)
                .filter(|p| redirects(p))
                .or_else(|| self.children(target).into_iter().filter_map(|c| self.part(c)).find(|p| redirects(p)));
            if let Some(t) = own {
                return Some((t.id, (self.torso_redirect(t) * HEAD_REDIRECT_MULT).min(HEAD_REDIRECT_CAP)));
            }
        }
        self.redirect_part()
    }

    /// Best appendage effectiveness bonus on a limb if it sat at `pos`.
    /// Each appendage's bonus is raised by its own acceptance.
    pub(super) fn limb_eff_at(&self, limb: &Part, pos: LimbPos) -> f32 {
        self.children(limb.id)
            .iter()
            .filter_map(|c| self.part(*c))
            .filter(|c| c.category() == Category::Appendage && c.works())
            .map(|c| appendage_eff(c, pos))
            .fold(0.0, f32::max)
    }

    pub(super) fn lower_limbs(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(|p| p.category() == Category::Limb && p.pos == LimbPos::Lower && p.works())
    }

    /// A limb's multiplier: (1 + appendage bonus) x (1 + its acceptance bonus).
    pub(super) fn limb_mult(&self, limb: &Part) -> f32 {
        (1.0 + self.limb_eff_at(limb, limb.pos)) * (1.0 + limb.acceptance_bonus())
    }

    /// Speed on the 100 = human scale: (50 + the lower limbs, best first,
    /// at x1, x1, x0.6, x0.36, ...) x (1 - 0.1 x (size class - 3)). Each
    /// limb's own speed is multiplied by the best appendage bonus on it
    /// (a human foot +20%) and its acceptance bonus (GUESS). A human is 110,
    /// a human torso on four bare legs 124. A slithering structural part (a
    /// serpent body, group D2) counts as one more leg with its own
    /// `lower_speed`.
    pub fn speed(&self) -> i32 {
        let mut legs: Vec<f32> = self.lower_limbs().map(|l| l.def.lower_speed * self.limb_mult(l)).collect();
        legs.extend(self.slither_speeds()); // group D2: serpent bodies
        legs.sort_by(|a, b| b.total_cmp(a));
        let mut mult = 1.0;
        let mut sum = 0.0;
        for (i, leg) in legs.iter().enumerate() {
            if i >= 2 {
                mult *= EXTRA_LIMB_SPEED;
            }
            sum += mult * leg;
        }
        let size = 1.0 - SIZE_SPEED_STEP * (self.size_class() - 3) as f32;
        ((CRAWL_SPEED + sum) * size + self.extra_speed() + self.gear_speed()).round() as i32
    }

    /// The sum of `f` over every active effect of every extra on the body
    /// (see `active_extras`: low-HP effects count only while they apply).
    pub fn extra_sum(&self, f: impl Fn(ExtraEffect) -> f32) -> f32 {
        self.active_extras().map(f).sum()
    }

    /// Speed added by extras (wings), after the size multiplier.
    pub(super) fn extra_speed(&self) -> f32 {
        extra_total!(self, Speed) + self.prowess.speed as f32
    }

    /// Evasion added by extras (whiskers).
    pub(super) fn extra_evasion(&self) -> f32 {
        extra_total!(self, Evasion)
    }

    /// Extra evasion against ranged attacks (tympanal ears).
    pub fn ranged_evasion(&self) -> i32 {
        extra_total!(self, RangedEvasion).round() as i32
    }

    /// Extra evasion against size 1 attackers (a horse's tail swats them).
    pub fn small_evasion(&self) -> i32 {
        extra_total!(self, SmallEvasion).round() as i32
    }

    /// Grip added to every grasping appendage by extras.
    pub(super) fn extra_grip(&self) -> i32 {
        extra_total!(self, Grip) as i32
    }

    /// A hand's grip: its own plus extras (0 for parts that can't grasp).
    pub fn grip(&self, hand: PartId) -> i32 {
        // Extras pass: negative grip (slime glands) floors at 0.
        self.part(hand).map_or(0, |p| {
            if p.def.grip > 0 {
                (p.def.grip + self.extra_grip() + p.worn_grip()).max(0)
            } else {
                0
            }
        })
    }

    /// Evasion before the attacker-relative speed adjustment.
    pub fn evasion(&self) -> i32 {
        let legs: f32 = self.lower_limbs().map(|l| l.def.lower_evasion * self.limb_mult(l)).sum();
        let mods: f32 = self.parts.iter().filter(|p| !p.disabled).map(evasion_mod).sum();
        (BASE_EVASION + legs + mods + self.extra_evasion() + self.slither_evasion() + self.gear_evasion()).round()
            as i32
    }
}
