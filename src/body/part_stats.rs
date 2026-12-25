//! The lines of numbers shown for a part.

use super::*;

/// An appendage's effectiveness bonus to a limb at `pos`, raised by the
/// appendage's acceptance.
pub(super) fn appendage_eff(p: &Part, pos: LimbPos) -> f32 {
    p.accepted_signed(match pos {
        LimbPos::Upper => p.def.upper_eff,
        LimbPos::Lower => p.def.lower_eff,
    })
}

/// A part's evasion modifier. Acceptance raises a bonus and shrinks a
/// penalty (Chig, 2026-12-11): penalty / (1 + bonus).
pub(super) fn evasion_mod(p: &Part) -> f32 {
    p.accepted_signed(p.def.evasion_mod)
}

/// One stat in the part info panel: its value after every effectiveness
/// bonus (acceptance, appendage effectiveness, the upper/lower limb bonus)
/// and the part's own base value. The panel shows "Damage 2-4 (1-3)" when
/// they differ and just "Size 2" when they don't.
#[derive(Clone, Debug, PartialEq)]
pub struct PartStat {
    pub label: &'static str,
    pub value: String,
    pub base: String,
}

impl PartStat {
    pub(super) fn new(label: &'static str, value: String, base: String) -> PartStat {
        PartStat { label, value, base }
    }

    /// True if bonuses change the value.
    pub fn changed(&self) -> bool {
        self.value != self.base
    }

    /// "Damage 2-4 (1-3)", or "Size 2" when unchanged.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn text(&self) -> String {
        if self.changed() {
            format!("{} {} ({})", self.label, self.value, self.base)
        } else {
            format!("{} {}", self.label, self.value)
        }
    }
}

/// "2", "2.5" (one decimal at most).
pub(super) fn stat_num(x: f32) -> String {
    let r = (x * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{r:.0}")
    } else {
        format!("{r:.1}")
    }
}

/// "+2", "+2.5", "-1".
pub(super) fn stat_signed(x: f32) -> String {
    let s = stat_num(x);
    if x >= 0.0 {
        format!("+{s}")
    } else {
        s
    }
}

/// "+20%".
pub(super) fn stat_pct(x: f32) -> String {
    format!("{:+.0}%", x * 100.0)
}

/// A part's info-panel stats, in `body` if it is attached to one (so its
/// appendages, its limb and its position count) or alone if loose.
pub(super) fn part_stats_in(part: &Part, body: Option<&Body>) -> Vec<PartStat> {
    if !part.is_readable() {
        return part.unread_stats();
    }
    let d = part.def;
    let mut out = vec![
        PartStat::new("Size", d.size.to_string(), d.size.to_string()),
        PartStat::new("Max HP", part.max_hp().to_string(), d.max_hp.to_string()),
    ];
    if let Some(a) = &d.attack {
        let (lo, hi) = body
            .and_then(|b| b.attacks().into_iter().find(|atk| atk.source == part.id))
            .map(|atk| atk.damage)
            .unwrap_or_else(|| {
                let scale = |x: i32| part.accepted(x as f32).round() as i32;
                (scale(a.damage.0), scale(a.damage.1))
            });
        out.push(PartStat::new("Damage", format!("{lo}-{hi}"), format!("{}-{}", a.damage.0, a.damage.1)));
    }
    match d.category {
        Category::Head => {
            out.push(PartStat::new("Accuracy", stat_num(part.accepted(d.accuracy)), stat_num(d.accuracy)));
            let vision = part.accepted(d.vision as f32).round() as i32;
            out.push(PartStat::new("Vision", vision.to_string(), d.vision.to_string()));
            out.push(PartStat::new("Intelligence", stat_num(part.accepted(d.intel())), stat_num(d.intel())));
        }
        Category::Structural => {
            let r = part.accepted(d.redirect as f32).round() as i32;
            out.push(PartStat::new("Redirect", format!("{r}%"), format!("{}%", d.redirect)));
            out.extend(creatures::slither_stats(part)); // group D2: serpent bodies
        }
        Category::Limb => {
            // Each position's stats with the best appendage bonus for that
            // position, so both rows show what the limb would do there.
            let mult = |pos| (1.0 + body.map_or(0.0, |b| b.limb_eff_at(part, pos))) * (1.0 + part.acceptance_bonus());
            let (up, low) = (mult(LimbPos::Upper), mult(LimbPos::Lower));
            for (label, base, m) in [
                ("Upper accuracy", d.upper_accuracy, up),
                ("Lower damage", d.lower_damage, low),
                ("Lower speed", d.lower_speed, low),
                ("Lower evasion", d.lower_evasion, low),
            ] {
                out.push(PartStat::new(label, stat_signed(base * m), stat_signed(base)));
            }
        }
        Category::Appendage => {
            out.push(PartStat::new(
                "Upper limb eff.",
                stat_pct(appendage_eff(part, LimbPos::Upper)),
                stat_pct(d.upper_eff),
            ));
            out.push(PartStat::new(
                "Lower limb eff.",
                stat_pct(appendage_eff(part, LimbPos::Lower)),
                stat_pct(d.lower_eff),
            ));
            if d.evasion_mod != 0.0 {
                out.push(PartStat::new("Evasion", stat_signed(evasion_mod(part)), stat_signed(d.evasion_mod)));
            }
        }
        Category::Extra => {
            // Extras pass: downsides go on their own "Downside" line.
            let e = d.upside_text();
            out.push(PartStat::new("Effect", e.clone(), e));
        }
    }
    // group D2: a non-extra part with effects of its own (a snake's venom).
    if d.category != Category::Extra && d.extra.iter().any(|e| !crate::game::counts_as_downside(*e)) {
        let e = d.upside_text();
        out.push(PartStat::new("Effect", e.clone(), e));
    }
    // Elements: the affinity the part gives (its size), and what that
    // affinity alone makes the body weak to, on the downside line.
    if let Some(el) = d.element {
        let n = d.size.to_string();
        out.push(PartStat::new(affinity_label(el), n.clone(), n));
    }
    let downside = [d.downside_text(), part_weak_text(d)].into_iter().flatten().collect::<Vec<_>>();
    if !downside.is_empty() {
        let e = downside.join("; ");
        out.push(PartStat::new("Downside", e.clone(), e));
    }
    if let Some(e) = organ_text(&part.organ) {
        out.push(PartStat::new("Organs", e.clone(), e));
    }
    out
}

/// "+4 max HP, +1 armour, extras: cat whiskers (+2 evasion)": what organs
/// did to a part (consumables), for its info panel; None if nothing.
/// Element and size changes show in the part's own stats.
pub fn organ_text(m: &OrganMods) -> Option<String> {
    let mut bits = Vec::new();
    if m.hp != 0 {
        bits.push(format!("{:+} max HP", m.hp));
    }
    if m.armour != 0 {
        bits.push(format!("{:+} armour", m.armour));
    }
    if !m.extras.is_empty() {
        let names: Vec<String> = m.extras.iter().map(|x| format!("{} ({})", x.name, x.upside_text())).collect();
        bits.push(format!("extras: {}", names.join(", ")));
    }
    (!bits.is_empty()).then(|| bits.join(", "))
}

/// "Fire affinity", the part panel's label for an element's affinity.
pub(super) fn affinity_label(e: Element) -> &'static str {
    match e {
        Element::Wood => "Wood affinity",
        Element::Fire => "Fire affinity",
        Element::Earth => "Earth affinity",
        Element::Metal => "Metal affinity",
        Element::Water => "Water affinity",
        Element::Lightning => "Lightning affinity",
    }
}

/// "Weak: water, earth": the elements this part's affinity, on its own,
/// makes a body weak to (score below 0 against the part's net affinity;
/// a Lightning part's negative values make it weak to all five). None
/// for a part with no element.
pub(super) fn part_weak_text(d: &PartDef) -> Option<String> {
    let el = d.element?;
    let mut raw = crate::element::Affinity::default();
    raw.add(el, d.size as f32);
    let net = raw.net();
    let weak: Vec<&str> = Element::ALL.into_iter().filter(|x| net.score(*x) < 0.0).map(Element::name).collect();
    (!weak.is_empty()).then(|| format!("Weak: {}", weak.join(", ")))
}

impl Part {
    /// The info-panel stats of this part on its own (a loose part: no
    /// appendage or limb bonuses).
    pub fn stats(&self) -> Vec<PartStat> {
        part_stats_in(self, None)
    }
}
