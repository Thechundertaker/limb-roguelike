//! The numbers and text of a rolled item.

use super::*;

impl Gear {
    /// Affix power for this item: `Roll::power`, x1.25 for armour with no
    /// protection (mask, ring).
    pub fn power(&self) -> f32 {
        let bare = self.def.armour.is_some_and(|a| a.protection == 0) && !self.def.worn_weapon;
        self.roll.power() * if bare { BARE_AFFIX_MULT } else { 1.0 }
    }

    /// How many times the item has `affix` (Mulchmaw has Harvesting twice).
    pub fn count(&self, affix: Affix) -> usize {
        self.roll.affixes.iter().filter(|a| a.affix == affix).count()
    }

    pub fn has(&self, affix: Affix) -> bool {
        self.count(affix) > 0
    }

    /// `count(affix)` x `power()`: the P an affix's numbers scale with.
    pub fn level(&self, affix: Affix) -> f32 {
        self.count(affix) as f32 * self.power()
    }

    /// How many times the item has the downside `d`.
    pub fn downside_count(&self, d: Downside) -> usize {
        self.roll.downsides().filter(|x| *x == d).count()
    }

    /// `downside_count` x `power()`.
    pub fn downside_level(&self, d: Downside) -> f32 {
        self.downside_count(d) as f32 * self.power()
    }

    /// The on-hit statuses it can inflict: (status, percent chance, power).
    pub fn on_hit_statuses(&self) -> Vec<(StatusKind, i32, i32)> {
        let p = self.power();
        let mut out = Vec::new();
        for a in &self.roll.affixes {
            if let Some((kind, chance)) = a.affix.on_hit() {
                out.push((kind, round(chance as f32 * p), round(p).max(1)));
            }
        }
        out
    }

    pub(super) fn weapon_fx(&self) -> MaterialFx {
        self.roll.material.map_or(MaterialFx { durability: 1.0, ..MaterialFx::default() }, Material::weapon_fx)
    }

    pub(super) fn armour_fx(&self) -> MaterialFx {
        self.roll.material.map_or(MaterialFx { durability: 1.0, ..MaterialFx::default() }, Material::armour_fx)
    }

    /// The material's stats for this kind of item.
    pub fn material_fx(&self) -> MaterialFx {
        if self.def.armour.is_some() && !self.def.worn_weapon || self.def.shield.is_some() {
            self.armour_fx()
        } else {
            self.weapon_fx()
        }
    }

    /// Size class (hands to hold it): wood makes a size 2+ weapon one
    /// lighter, Heavy one heavier.
    pub fn size(&self) -> i32 {
        let fx = self.material_fx();
        let lighter = if self.def.size >= 2 && (self.def.melee.is_some() || self.def.launcher.is_some()) {
            fx.lighter
        } else {
            0
        };
        (self.def.size - lighter + self.downside_count(Downside::Heavy) as i32).max(1)
    }

    /// Full durability: the def's, times the material's, halved by Fragile.
    pub fn max_durability(&self) -> i32 {
        let mut d = self.def.durability as f32 * self.material_fx().durability;
        for _ in 0..self.downside_count(Downside::Fragile) {
            d *= 0.5;
        }
        (d.round() as i32).max(1)
    }

    /// Accuracy from the roll on every attack with it: material, Balanced,
    /// minus Clumsy.
    pub(super) fn accuracy_bonus(&self) -> i32 {
        self.weapon_fx().accuracy + round(self.level(Affix::Balanced)) - round(self.downside_level(Downside::Clumsy))
    }

    /// Damage added to every hit with it: material and Keen.
    pub fn damage_bonus(&self) -> i32 {
        self.weapon_fx().damage + round(self.level(Affix::Keen))
    }

    /// Melee stats with the roll applied.
    pub fn melee(&self) -> Option<MeleeDef> {
        let mut m = self.def.melee?;
        let fx = self.weapon_fx();
        let bonus = self.damage_bonus();
        m.damage = ((m.damage.0 + bonus).max(1), (m.damage.1 + bonus).max(1));
        m.accuracy += self.accuracy_bonus();
        m.size = (m.size + fx.attack_size + self.count(Affix::Weighted) as i32).clamp(1, 5);
        if fx.sharp {
            m.kind = DamageType::Sharp;
        }
        Some(m)
    }

    /// Armour stats with the roll applied (protection never below 0).
    pub fn armour(&self) -> Option<ArmourDef> {
        let mut a = self.def.armour?;
        let fx = self.armour_fx();
        if !self.def.worn_weapon {
            a.protection = (a.protection + fx.protection + round(self.level(Affix::Sturdy))).max(0);
            a.speed += fx.speed;
        }
        Some(a)
    }

    /// Shield stats with the roll applied.
    pub fn shield(&self) -> Option<ShieldDef> {
        let mut s = self.def.shield?;
        let fx = self.armour_fx();
        s.protection = (s.protection + fx.protection + round(self.level(Affix::Sturdy))).max(0);
        s.speed += fx.speed;
        Some(s)
    }

    /// Launcher stats with the roll applied: accuracy, Far-flying range,
    /// True falloff.
    pub fn launcher(&self) -> Option<LauncherDef> {
        let mut l = self.def.launcher?;
        l.accuracy += self.accuracy_bonus();
        l.range = self.ranged_affixes(l.range);
        Some(l)
    }

    pub(super) fn ranged_affixes(&self, mut r: RangeDef) -> RangeDef {
        r.max += 2 * self.count(Affix::FarFlying) as i32;
        for _ in 0..self.count(Affix::True) {
            r.falloff *= 0.5;
        }
        r
    }

    /// Range when thrown.
    pub fn throw_range(&self) -> RangeDef {
        let r = self.def.throw.unwrap_or_else(|| crate::items::default_throw_range(self.size()));
        self.ranged_affixes(r)
    }

    /// Damage when thrown (`GearDef::thrown_damage` with the roll).
    pub fn thrown_damage(&self) -> ((i32, i32), DamageType) {
        if self.def.thrown.is_none() {
            if let Some(m) = self.melee() {
                return (m.damage, m.kind);
            }
        }
        let ((lo, hi), mut kind) = self.def.thrown_damage();
        if self.def.ammo.is_some() || self.def.net_turns > 0 || !self.def.rolled {
            return ((lo, hi), kind);
        }
        let fx = self.weapon_fx();
        if fx.sharp {
            kind = DamageType::Sharp;
        }
        let b = self.damage_bonus();
        (((lo + b).max(1), (hi + b).max(1)), kind)
    }

    /// The element its attacks take: an element affix, else the creature
    /// source's element (weapons and launchers only).
    pub fn attack_element(&self) -> Option<Element> {
        if self.def.melee.is_none() && self.def.launcher.is_none() && self.def.throw.is_none() {
            return None;
        }
        self.roll
            .affixes
            .iter()
            .find_map(|a| if let Affix::Element(e) = a.affix { Some(e) } else { None })
            .or(self.roll.element)
    }

    /// Affinity points it gives its wearer (armour and shields): one per
    /// element affix, plus the creature source's element.
    pub fn affinity(&self) -> Vec<Element> {
        if self.def.armour.is_none() && self.def.shield.is_none() || self.def.worn_weapon {
            return Vec::new();
        }
        let mut v: Vec<Element> = self
            .roll
            .affixes
            .iter()
            .filter_map(|a| if let Affix::Element(e) = a.affix { Some(e) } else { None })
            .collect();
        v.extend(self.roll.element);
        v
    }

    /// Evasion it gives (scale armour, quarterstaff, Evasive).
    pub fn evasion(&self) -> f32 {
        let fx = if self.def.armour.is_some() && !self.def.worn_weapon || self.def.shield.is_some() {
            self.armour_fx().evasion
        } else {
            0
        };
        fx as f32 + self.def.rules.held_evasion as f32 + self.level(Affix::Evasive)
    }

    /// Speed it adds or takes (armour, shield, Fleet, Sluggish). Boots'
    /// bonus applies only on a lower limb's appendage: pass `on_foot`.
    pub fn speed(&self, on_foot: bool) -> f32 {
        let mut s = 0.0;
        if let Some(a) = self.armour() {
            if !a.boots || on_foot {
                s += a.speed as f32;
            } else {
                s += self.armour_fx().speed as f32;
            }
        }
        if let Some(sh) = self.shield() {
            s += sh.speed as f32;
        }
        s + 5.0 * self.level(Affix::Fleet) - 5.0 * self.downside_level(Downside::Sluggish)
    }

    /// The extra effects it carries (borrowed extras).
    pub fn borrowed_extras(&self) -> impl Iterator<Item = ExtraEffect> + '_ {
        self.roll
            .affixes
            .iter()
            .filter_map(|a| if let Affix::Borrowed(i) = a.affix { borrowed_def(i) } else { None })
            .flat_map(|d| d.extra.iter().copied())
    }

    /// Whether it blocks status `kind` (ward affixes).
    pub fn wards(&self, kind: StatusKind) -> bool {
        self.roll.affixes.iter().any(|a| matches!(a.affix, Affix::Ward(w) if w.blocks(kind)))
    }

    /// Quality colour tier: 0 to 3 by affix count, 4 for uniques (Chig 34).
    pub fn color_tier(&self) -> usize {
        if self.roll.unique.is_some() {
            4
        } else {
            self.roll.quality()
        }
    }

    /// Display name. Plain items keep their def name ("knife"); rolled
    /// ones show material and source ("steel knife", "crab chitin
    /// cuirass"); unknown affixes show the quality word ("tempered iron
    /// spear"); known ones show up to one prefix and one suffix ("Keen
    /// steel knife of Clotting"). Uniques show their name.
    pub fn name(&self) -> String {
        if let Some(u) = self.roll.unique {
            return u.to_string();
        }
        let mut core = String::new();
        if let Some(s) = self.roll.source.filter(|_| self.roll.make == Make::Creature) {
            core.push_str(s.name());
            core.push(' ');
        }
        if let Some(m) = self.roll.material {
            core.push_str(if self.roll.make == Make::Creature { m.name() } else { m.adjective() });
            core.push(' ');
        }
        core.push_str(self.base_name());
        if self.roll.affixes.is_empty() {
            return core;
        }
        if !self.roll.known {
            return format!("{} {core}", self.roll.quality_name());
        }
        let prefix = self.roll.affixes.iter().find(|a| !a.affix.is_suffix() && !self.affix_is_suffix_here(a.affix));
        let suffix = self.roll.affixes.iter().find(|a| a.affix.is_suffix() || self.affix_is_suffix_here(a.affix));
        let mut out = String::new();
        if let Some(p) = prefix {
            out.push_str(&p.affix.name(self.def, self.roll.source));
            out.push(' ');
        }
        out.push_str(&core);
        if let Some(s) = suffix {
            out.push(' ');
            out.push_str(&s.affix.name(self.def, self.roll.source));
        }
        out
    }

    /// Element affixes on armour read as suffixes ("helmet of the Deep").
    pub(super) fn affix_is_suffix_here(&self, a: Affix) -> bool {
        matches!(a, Affix::Element(_))
            && self.def.melee.is_none()
            && self.def.launcher.is_none()
            && self.def.throw.is_none()
    }

    /// Lines for the item panel: quality, material, then each affix with
    /// its downside, or "unknown enchantment" until known.
    pub fn roll_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.def.rolled {
            return out;
        }
        let r = &self.roll;
        let mut head = String::new();
        if r.unique.is_some() {
            head.push_str("unique");
        } else if r.material.is_some() {
            head.push_str(r.quality_name());
        }
        if let Some(m) = r.material {
            head.push_str(&format!(", {}", m.name()));
        }
        if let Some(e) = r.element.filter(|_| r.make == Make::Creature) {
            head.push_str(&format!(", {}", e.name()));
        }
        if !head.is_empty() {
            out.push(head);
        }
        if r.affixes.is_empty() {
            return out;
        }
        if !r.known {
            for _ in &r.affixes {
                out.push("unknown enchantment".to_string());
            }
            return out;
        }
        // Curse and downsides first, so they show even when the panel
        // cuts the long affix lines off.
        if r.cursed {
            out.push("Cursed: it can't be taken off or dropped.".to_string());
        }
        let downs = self.downside_notes();
        if !downs.is_empty() {
            out.push(format!("Downsides: {}", downs.join(", ")));
        }
        for a in &r.affixes {
            out.push(format!("{}: {}", a.affix.name(self.def, r.source), a.affix.describe()));
        }
        out
    }

    /// Each downside it carries once, with its numbers ("Clumsy (-2
    /// accuracy)"); empty until its affixes are known.
    pub fn downside_notes(&self) -> Vec<String> {
        if !self.roll.known {
            return Vec::new();
        }
        let mut seen: Vec<Downside> = Vec::new();
        for d in self.roll.downsides() {
            if !seen.contains(&d) {
                seen.push(d);
            }
        }
        seen.into_iter().map(|d| d.short(self.downside_count(d), self.downside_level(d))).collect()
    }

    /// Item points (Chig 19): base + material + affixes, downsides
    /// subtract. Plain ammo and rocks are worth nothing.
    pub fn points(&self) -> f32 {
        if !self.def.rolled {
            return 0.0;
        }
        let d = self.def;
        let mut base = 0.0;
        if let Some(m) = d.melee.filter(|_| d.launcher.is_none()) {
            base += (m.damage.0 + m.damage.1) as f32 * 0.2 + m.accuracy as f32 * 0.3;
        }
        if let Some(l) = d.launcher {
            base += 1.5 + l.range.max as f32 * 0.15 + l.accuracy as f32 * 0.3;
        }
        if d.melee.is_none() && d.launcher.is_none() {
            if let Some(((lo, hi), _)) = d.thrown {
                base += 0.5 + (lo + hi) as f32 * 0.15;
            }
        }
        if let Some(a) = d.armour.filter(|_| !d.worn_weapon) {
            base += 0.5 + a.protection as f32;
        }
        if let Some(s) = d.shield {
            base += s.protection as f32 + s.block as f32 / 20.0;
        }
        let fx = self.material_fx();
        let material = 0.5
            * (fx.damage + fx.accuracy + fx.protection + fx.evasion + fx.attack_size + fx.vs_big_damage) as f32
            + fx.speed as f32 / 10.0;
        let p = self.power();
        let affixes: f32 = self.roll.affixes.iter().map(|a| a.affix.points() * p).sum();
        let downs = self.roll.downsides().count() as f32 * Downside::POINTS * p;
        let element = if self.roll.element.is_some() { 0.5 } else { 0.0 };
        (base + material + affixes + element - downs).max(0.0)
    }
}
