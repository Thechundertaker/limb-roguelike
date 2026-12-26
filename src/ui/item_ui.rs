//! Item generation in the UI (handoff/item-generation-build-handoff.md):
//! quality colours (Chig 34), the rolled half of the gear stats panel and
//! base notes, keyword tooltips for every affix, downside, material and
//! quality name (Chig 17), and the encyclopedia's Items tab.

use macroquad::prelude::*;

use super::body_screen::{chunk, Line};
use super::keywords::Keyword;
use super::*;
use crate::element::Element;
use crate::game::capitalised;
use crate::item_roll::{
    floor_power, quality_weights, Affix, CreatureFamily, Downside, Make, Material, CREATURE_AFFIX_MULT,
    CREATURE_QUALITY, CURSE_CHANCE, UNIQUES, WORKED_QUALITY,
};
use crate::items::{Gear, GearDef, ALL_GEAR};

// ---- Quality colours (Chig 34) ----

/// Plain / common: grey.
pub const TIER_GREY: Color = Color::new(0.72, 0.72, 0.72, 1.0);
/// One affix: green.
pub const TIER_GREEN: Color = Color::new(0.35, 0.9, 0.35, 1.0);
/// Two affixes: blue.
pub const TIER_BLUE: Color = Color::new(0.35, 0.6, 1.0, 1.0);
/// Three affixes: purple, more vivid than the loose-part purple.
pub const TIER_PURPLE: Color = Color::new(0.72, 0.32, 1.0, 1.0);
/// Uniques: orange.
pub const TIER_ORANGE: Color = Color::new(1.0, 0.62, 0.12, 1.0);

/// The colour of `Gear::color_tier` 0 to 4.
pub fn tier_color(tier: usize) -> Color {
    match tier {
        0 => TIER_GREY,
        1 => TIER_GREEN,
        2 => TIER_BLUE,
        3 => TIER_PURPLE,
        _ => TIER_ORANGE,
    }
}

/// Junk: rust. A shade of its own, or nobody would find it among the rocks,
/// which look the same. GUESS.
const JUNK_COLOR: Color = Color::new(0.85, 0.6, 0.4, 1.0);

/// A piece of gear's name colour on the map and in lists. Plain ammo and
/// rocks keep the gear blue.
pub fn gear_color(g: &Gear) -> Color {
    if g.def.rolled {
        tier_color(g.color_tier())
    } else if g.is_junk() {
        JUNK_COLOR
    } else {
        GEAR_COLOR
    }
}

// ---- Gear panel ----

/// The rolled lines of the gear panel: quality, material and element
/// (capitalised, so their tooltips show), then `Gear::roll_lines`' affix
/// lines ("unknown enchantment" until known, "Cursed" once known).
pub fn roll_panel_lines(g: &Gear) -> Vec<Line> {
    let mut out = Vec::new();
    if !g.def.rolled {
        return out;
    }
    let r = &g.roll;
    let element = r.element.filter(|_| r.make == Make::Creature);
    let mut head: Line = Vec::new();
    if r.unique.is_some() {
        head.push(chunk("Unique", TIER_ORANGE));
    } else if r.material.is_some() {
        let make = if r.make == Make::Creature { "creature" } else { "worked" };
        head.push(chunk(capitalised(r.quality_name()), tier_color(g.color_tier())));
        head.push(chunk(format!(" ({make})"), DIM_TEXT));
    }
    if let Some(m) = r.material {
        head.push(chunk("   Material: ", DIM_TEXT));
        head.push(chunk(capitalised(m.name()), TEXT_COLOR));
    }
    if let Some(s) = r.source.filter(|_| r.make == Make::Creature) {
        head.push(chunk(format!(" from {}", crate::game::floors::with_article(s.name())), DIM_TEXT));
    }
    if let Some(e) = element {
        head.push(chunk("   Element: ", DIM_TEXT));
        head.push(chunk(e.name(), element_color(e)));
    }
    let has_head = r.unique.is_some() || r.material.is_some() || element.is_some();
    if !head.is_empty() {
        out.push(head);
    }
    for line in g.roll_lines().into_iter().skip(usize::from(has_head)) {
        let color = if line.starts_with("Cursed") || line.starts_with("Downsides") {
            ENEMY_COLOR
        } else if line == "unknown enchantment" {
            DIM_TEXT
        } else {
            HIGHLIGHT
        };
        out.push(line.split_inclusive(' ').map(|w| chunk(w, color)).collect());
    }
    out
}

/// "Cursed. Downsides: Clumsy (-2 accuracy)" for hover lists, or None
/// for an item with neither (or not known yet).
pub fn warning_text(g: &Gear) -> Option<String> {
    let cursed = g.roll.known && g.roll.cursed;
    let downs = g.downside_notes();
    let mut parts = Vec::new();
    if cursed {
        parts.push("Cursed.".to_string());
    }
    if !downs.is_empty() {
        parts.push(format!("Downsides: {}", downs.join(", ")));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// Notes on what a base does beyond its numbers (reach, ignored
/// protection, shields, reload, worn weapons, rings...), from the rolled
/// stats.
pub fn base_notes(g: &Gear) -> Vec<String> {
    let d = g.def;
    let mut out = Vec::new();
    let rules = d.rules;
    if d.melee.is_some() && d.launcher.is_none() {
        if rules.reach >= 2 {
            out.push(format!("reach {}: hits a foe {} tiles away", rules.reach, rules.reach));
        }
        if rules.ignore_protection > 0 {
            out.push(format!("ignores {} protection", rules.ignore_protection));
        }
        if rules.sweep {
            out.push("also hits one other adjacent foe for half damage".to_string());
        }
        if rules.vs_shield_accuracy != 0 {
            out.push(format!("{:+} accuracy against a foe holding a shield", rules.vs_shield_accuracy));
        }
        if rules.bleed_tier > 0 {
            out.push(format!("+{} bleed chance tier", rules.bleed_tier));
        }
    }
    if rules.held_evasion != 0 {
        out.push(format!("{:+} evasion while held", rules.held_evasion));
    }
    if let Some(s) = g.shield() {
        out.push(format!(
            "shield: +{} protection on every hit on the body, blocks {}% of ranged hits; the hand makes no attack",
            s.protection, s.block
        ));
        if s.speed != 0 {
            out.push(format!("{:+} speed", s.speed));
        }
    }
    if let Some(l) = d.launcher {
        if l.reload {
            out.push("takes a turn to reload after each shot".to_string());
        }
        if l.status_double {
            out.push("its ammo carries its on-hit status at double chance".to_string());
        }
    }
    if d.worn_weapon {
        out.push("worn weapon: goes on an appendage, which attacks with it and stays free to carry".to_string());
    }
    if let Some(a) = g.armour().filter(|_| !d.worn_weapon) {
        if a.ring {
            out.push("ring: goes under other armour, so a part can wear it and a gauntlet".to_string());
        }
        if a.boots {
            out.push(format!("{:+} speed only on a lower limb's appendage", a.speed));
        } else if a.speed != 0 {
            out.push(format!("{:+} speed", a.speed));
        }
        if a.vision != 0 {
            out.push(format!("{:+} vision", a.vision));
        }
        if a.min_size > 0 {
            out.push(format!("only fits a part of size {} or more", a.min_size));
        }
        if let Some(n) = a.fits_name {
            out.push(format!("only fits a {n}"));
        }
        if a.protection == 0 && d.rolled {
            out.push("no protection: its affixes are x1.25".to_string());
        }
    }
    let ev = g.evasion() - rules.held_evasion as f32;
    if ev.abs() >= 0.5 {
        out.push(format!("{:+.0} evasion", ev));
    }
    if d.net_turns > 0 {
        out.push(format!("thrown: holds the target for {} turns", d.net_turns));
    }
    if let Some(i) = d.thrown_inflict {
        out.push(format!("thrown: {} on hit", i.kind.adjective()));
    }
    if d.stack > 1 {
        out.push(format!("comes in a stack of {}", d.stack));
    }
    out
}

// ---- Keywords (Chig 17) ----

/// P, as every affix tooltip explains it.
const P_NOTE: &str =
    " P is the affix power: 1 + (floor made on - 1) / 3, rounded down; x1.5 on creature items, x1.25 on armour with no protection.";

fn item_kw(phrases: Vec<&'static str>, title: String, color: Color, text: String, case_sensitive: bool) -> Keyword {
    Keyword { phrases, title, color, text, case_sensitive }
}

/// The weapon and armour names of an element affix.
fn element_names(e: Element) -> [&'static str; 2] {
    match e {
        Element::Wood => ["Verdant", "of the Grove"],
        Element::Fire => ["Burning", "of the Hearth"],
        Element::Earth => ["Earthen", "of the Mountain"],
        Element::Metal => ["Gilded", "of the Forge"],
        Element::Water => ["Tidal", "of the Deep"],
        Element::Lightning => ["Storm", "of the Storm"],
    }
}

fn family_bane(f: CreatureFamily) -> &'static str {
    match f {
        CreatureFamily::Beast => "Beast-bane",
        CreatureFamily::Bird => "Bird-bane",
        CreatureFamily::Bug => "Bug-bane",
        CreatureFamily::Serpent => "Serpent-bane",
        CreatureFamily::Reptile => "Reptile-bane",
        CreatureFamily::Dinosaur => "Dinosaur-bane",
        CreatureFamily::Aquatic => "Aquatic-bane",
        CreatureFamily::Plant => "Plant-bane",
        CreatureFamily::Undead => "Undead-bane",
        CreatureFamily::Spirit => "Spirit-bane",
        CreatureFamily::Elemental => "Elemental-bane",
        CreatureFamily::Construct => "Construct-bane",
        CreatureFamily::Giant => "Giant-bane",
        CreatureFamily::Dragon => "Dragon-bane",
        CreatureFamily::Humanoid => "Humanoid-bane",
        CreatureFamily::Celestial => "Celestial-bane",
    }
}

fn element_bane(e: Element) -> &'static str {
    match e {
        Element::Wood => "Wood-bane",
        Element::Fire => "Fire-bane",
        Element::Earth => "Earth-bane",
        Element::Metal => "Metal-bane",
        Element::Water => "Water-bane",
        Element::Lightning => "Lightning-bane",
    }
}

/// What quality tier `i` of `make` means.
fn quality_text(make: Make, i: usize) -> String {
    let (kind, names) = match make {
        Make::Worked => ("Worked items (everything lying on a floor) have no downsides and are never cursed.", WORKED_QUALITY),
        Make::Creature => (
            "Creature items (everything a creature spawns with) have affixes x1.5 as strong, each with a downside, take the source creature's element and may be cursed (unusual 10%, mystical 25%).",
            CREATURE_QUALITY,
        ),
    };
    format!(
        "{} affix{}. The four tiers, by affix count: {}. {kind} Unknown affixes show once you equip the item.",
        i,
        if i == 1 { "" } else { "es" },
        names.join(", ")
    )
}

/// Words some quality names share with plain English: those only match
/// capitalised.
fn quality_case_sensitive(name: &str) -> bool {
    matches!(name, "plain" | "common" | "strange" | "unusual")
}

/// Every keyword for items. Affix, downside and most material names are
/// ordinary words ("True", "Heavy", "Horn"), so they match only with the
/// capital letter the item panel gives them.
pub fn item_keywords() -> Vec<Keyword> {
    let mut g = Vec::new();
    let affix_color = HIGHLIGHT;
    for a in Affix::pool() {
        match a {
            Affix::Element(e) => {
                let [w, ar] = element_names(e);
                g.push(item_kw(
                    vec![w, ar],
                    format!("{w} / {ar} (elemental affix)"),
                    element_color(e),
                    a.describe(),
                    true,
                ));
            }
            _ => g.push(item_kw(
                vec![a.keyword()],
                format!("{} (affix)", a.keyword()),
                affix_color,
                format!("{}{P_NOTE}", a.describe()),
                true,
            )),
        }
    }
    g.push(item_kw(
        vec!["elemental affix"],
        "Elemental affix".into(),
        affix_color,
        "One per element. On a weapon the attack takes the element (damage against affinity, its status chance); on armour +1 affinity point.".into(),
        false,
    ));
    g.push(item_kw(
        CreatureFamily::ALL.map(family_bane).to_vec(),
        "Bane (affix)".into(),
        affix_color,
        format!("+2P damage against a body of that family (beast, bird, bug...). Only rolls while some creature carries the family.{P_NOTE}"),
        true,
    ));
    g.push(item_kw(
        vec!["borrowed extra"],
        "Borrowed extra (affix)".into(),
        affix_color,
        "Creature items only, named \"of the <creature>\": the item carries the effect of one of its source creature's extras while held or worn.".into(),
        false,
    ));
    let mut seen: Vec<&str> = Vec::new();
    for d in Downside::pool() {
        if seen.contains(&d.keyword()) {
            continue;
        }
        seen.push(d.keyword());
        let (phrases, text) = match d {
            Downside::ElementBane(_) => {
                let mut p = vec!["Element-bane"];
                p.extend(Element::ALL.map(element_bane));
                (p, "You take +50% damage from that element while you hold or wear it.".to_string())
            }
            _ => (vec![d.keyword()], d.describe()),
        };
        g.push(item_kw(
            phrases,
            format!("{} (downside)", d.keyword()),
            ENEMY_COLOR,
            format!("{text} Creature items carry one downside per affix.{P_NOTE}"),
            true,
        ));
    }
    for m in Material::WORKED.into_iter().chain(Material::CREATURE) {
        let mut phrases: Vec<&'static str> = vec![capitalised_static(m)];
        // Words found nowhere else match in lower case too.
        let lower: &[&'static str] = match m {
            Material::Wood => &["wooden"],
            Material::Bronze => &["bronze"],
            Material::Steel => &["steel"],
            Material::Chitin => &["chitin"],
            _ => &[],
        };
        let kind = if m.is_worked() { "worked material" } else { "creature material" };
        g.push(item_kw(
            phrases.clone(),
            format!("{} ({kind})", capitalised(m.name())),
            TEXT_COLOR,
            m.describe().to_string(),
            true,
        ));
        if !lower.is_empty() {
            phrases = lower.to_vec();
            g.push(item_kw(
                phrases,
                format!("{} ({kind})", capitalised(m.name())),
                TEXT_COLOR,
                m.describe().to_string(),
                false,
            ));
        }
    }
    for (make, names) in [(Make::Worked, WORKED_QUALITY), (Make::Creature, CREATURE_QUALITY)] {
        for (i, n) in names.iter().enumerate() {
            let title = format!("{} (quality)", capitalised(n));
            let text = quality_text(make, i);
            if quality_case_sensitive(n) {
                g.push(item_kw(vec![quality_cap(n)], title, tier_color(i), text, true));
            } else {
                g.push(item_kw(vec![n], title, tier_color(i), text, false));
            }
        }
    }
    g.push(item_kw(
        vec!["cursed"],
        "Cursed".into(),
        ENEMY_COLOR,
        "Once equipped it can't be taken off, dropped or swapped out. It comes off only when the part holding or wearing it is severed, destroyed or cut off (it drops still cursed), or with a blessed potion.".into(),
        false,
    ));
    g.push(item_kw(
        vec!["unknown enchantment"],
        "Unknown enchantment".into(),
        DIM_TEXT,
        "An affix you haven't learned. Hold or wear the item once to learn its affixes, and whether it is cursed."
            .into(),
        false,
    ));
    for u in UNIQUES.iter() {
        g.push(item_kw(vec![u.name], format!("{} (unique)", u.name), TIER_ORANGE, unique_text(u), false));
    }
    g
}

/// "Iron", "Fang": a material's capitalised name, as a static string.
fn capitalised_static(m: Material) -> &'static str {
    match m {
        Material::Wood => "Wood",
        Material::Bronze => "Bronze",
        Material::Iron => "Iron",
        Material::Steel => "Steel",
        Material::Bone => "Bone",
        Material::Chitin => "Chitin",
        Material::Horn => "Horn",
        Material::Tooth => "Fang",
        Material::Scale => "Scale",
        Material::Hide => "Hide",
        Material::Shell => "Shell",
    }
}

fn quality_cap(n: &str) -> &'static str {
    match n {
        "plain" => "Plain",
        "tempered" => "Tempered",
        "enchanted" => "Enchanted",
        "masterwork" => "Masterwork",
        "common" => "Common",
        "strange" => "Strange",
        "unusual" => "Unusual",
        _ => "Mystical",
    }
}

fn unique_text(u: &crate::item_roll::UniqueDef) -> String {
    let affixes: Vec<String> = u.affixes.iter().map(|a| a.name(u.base, u.source)).collect();
    format!(
        "A unique {}{}: {}.{} One of each per run at most, from floor 5, never on creatures.",
        u.material.map_or(String::new(), |m| format!("{} ", m.name())),
        u.base.name,
        affixes.join(", "),
        if u.cursed { " Cursed." } else { "" }
    )
}

// ---- Encyclopedia ----

/// One entry of the encyclopedia's Items tab.
#[derive(Clone, Copy, Debug)]
pub enum ItemEntry {
    Base(&'static GearDef),
    Material(Material),
    Quality(Make, usize),
    Affix(Affix),
    Downside(Downside),
    Unique(usize),
}

impl ItemEntry {
    /// Every entry: bases, materials, qualities, affixes (one per element
    /// affix, one for banes, one for borrowed extras), downsides (one for
    /// element-banes) and uniques.
    pub fn all() -> Vec<ItemEntry> {
        let mut v: Vec<ItemEntry> = ALL_GEAR.iter().map(|d| ItemEntry::Base(d)).collect();
        v.extend(Material::WORKED.into_iter().chain(Material::CREATURE).map(ItemEntry::Material));
        v.extend((0..4).map(|i| ItemEntry::Quality(Make::Worked, i)));
        v.extend((0..4).map(|i| ItemEntry::Quality(Make::Creature, i)));
        v.extend(Affix::pool().into_iter().map(ItemEntry::Affix));
        v.push(ItemEntry::Affix(Affix::Bane(CreatureFamily::Beast)));
        v.push(ItemEntry::Affix(Affix::Borrowed(0)));
        let mut seen: Vec<&str> = Vec::new();
        for d in Downside::pool() {
            if !seen.contains(&d.keyword()) {
                seen.push(d.keyword());
                v.push(ItemEntry::Downside(d));
            }
        }
        v.extend((0..UNIQUES.len()).map(ItemEntry::Unique));
        v
    }

    pub fn name(self) -> &'static str {
        match self {
            ItemEntry::Base(d) => d.name,
            ItemEntry::Material(m) => m.name(),
            ItemEntry::Quality(Make::Worked, i) => WORKED_QUALITY[i],
            ItemEntry::Quality(Make::Creature, i) => CREATURE_QUALITY[i],
            ItemEntry::Affix(Affix::Element(e)) => element_names(e)[0],
            ItemEntry::Affix(a) => a.keyword(),
            ItemEntry::Downside(d) => d.keyword(),
            ItemEntry::Unique(i) => UNIQUES[i].name,
        }
    }

    pub fn same(self, other: ItemEntry) -> bool {
        match (self, other) {
            (ItemEntry::Base(a), ItemEntry::Base(b)) => std::ptr::eq(a, b),
            (ItemEntry::Material(a), ItemEntry::Material(b)) => a == b,
            (ItemEntry::Quality(a, i), ItemEntry::Quality(b, j)) => a == b && i == j,
            (ItemEntry::Affix(a), ItemEntry::Affix(b)) => a == b,
            (ItemEntry::Downside(a), ItemEntry::Downside(b)) => a == b,
            (ItemEntry::Unique(a), ItemEntry::Unique(b)) => a == b,
            _ => false,
        }
    }

    pub fn color(self) -> Color {
        match self {
            ItemEntry::Base(_) => GEAR_COLOR,
            ItemEntry::Material(_) => TEXT_COLOR,
            ItemEntry::Quality(_, i) => tier_color(i),
            ItemEntry::Affix(Affix::Element(e)) => element_color(e),
            ItemEntry::Affix(_) => HIGHLIGHT,
            ItemEntry::Downside(_) => ENEMY_COLOR,
            ItemEntry::Unique(_) => TIER_ORANGE,
        }
    }

    /// The detail panel's lines. `gear_lines` draws a base's stats panel
    /// (the body screen's).
    pub fn lines(self, gear_lines: impl Fn(&Gear) -> Vec<Line>) -> Vec<Line> {
        let prose = |t: &str, c: Color| -> Line { t.split_inclusive(' ').map(|w| chunk(w, c)).collect() };
        let mut out: Vec<Line> = Vec::new();
        match self {
            ItemEntry::Base(d) => {
                out.push(vec![chunk(d.name, GEAR_COLOR), chunk("  base item", DIM_TEXT)]);
                out.extend(gear_lines(&Gear::new(0, d)));
                if d.rolled {
                    out.push(Vec::new());
                    let mats: Vec<&str> = d.creature_materials.iter().map(|m| m.name()).collect();
                    let mats = if mats.is_empty() { "bone".to_string() } else { mats.join(", ") };
                    out.push(prose(
                        &format!("Worked: wood, bronze, iron or steel. Creature: {mats}. Stats above are bronze."),
                        DIM_TEXT,
                    ));
                } else {
                    out.push(prose("Plain: never rolled (no material, quality or affixes).", DIM_TEXT));
                }
            }
            ItemEntry::Material(m) => {
                let kind = if m.is_worked() { "worked material" } else { "creature material" };
                out.push(vec![chunk(capitalised(m.name()), HIGHLIGHT), chunk(format!("  {kind}"), DIM_TEXT)]);
                out.push(prose(m.describe(), TEXT_COLOR));
                if m.is_worked() {
                    out.push(prose(
                        "Every item lying on a floor is worked. Deeper floors favour iron and steel.",
                        DIM_TEXT,
                    ));
                } else {
                    let bases: Vec<&str> =
                        ALL_GEAR.iter().filter(|d| d.creature_materials.contains(&m)).map(|d| d.name).collect();
                    out.push(prose(
                        &format!("Made from a creature of the floor. Bases: {}.", bases.join(", ")),
                        DIM_TEXT,
                    ));
                }
            }
            ItemEntry::Quality(make, i) => {
                let name = self.name();
                out.push(vec![chunk(capitalised(name), tier_color(i)), chunk("  quality", DIM_TEXT)]);
                out.push(prose(&quality_text(make, i), TEXT_COLOR));
                let w = quality_weights(1);
                out.push(prose(
                    &format!("On floor 1: {}% plain, {}% one affix, {}% two, {}% three (from floor 4). Each floor shifts the odds toward better.", w[0], w[1], w[2], w[3]),
                    DIM_TEXT,
                ));
                if make == Make::Creature && CURSE_CHANCE[i] > 0 {
                    out.push(prose(&format!("Curse chance: {}%.", CURSE_CHANCE[i]), ENEMY_COLOR));
                }
            }
            ItemEntry::Affix(a) => {
                let title = match a {
                    Affix::Element(e) => element_names(e).join(" / "),
                    Affix::Bane(_) => "Bane: Beast-bane, Bird-bane...".to_string(),
                    _ => a.keyword().to_string(),
                };
                out.push(vec![chunk(title, self.color()), chunk("  affix", DIM_TEXT)]);
                let text = match a {
                    Affix::Bane(_) => "+2P damage against a body of that creature family. Only rolls while some creature carries the family.".to_string(),
                    Affix::Borrowed(_) => {
                        "Creature items only, named \"of the <creature>\": carries the effect of one of the source creature's extras while held or worn.".to_string()
                    }
                    _ => a.describe(),
                };
                out.push(prose(&text, TEXT_COLOR));
                let on: Vec<&str> = ALL_GEAR.iter().filter(|d| d.rolled && a.fits(d)).map(|d| d.name).collect();
                if !on.is_empty() {
                    out.push(prose(&format!("Rolls on: {}.", on.join(", ")), DIM_TEXT));
                }
                out.push(prose(
                    &format!(
                        "P = {} on floors 1-3, {} on 4-6...; x{CREATURE_AFFIX_MULT} on creature items, which pair each affix with a downside.",
                        floor_power(1),
                        floor_power(4)
                    ),
                    DIM_TEXT,
                ));
            }
            ItemEntry::Downside(d) => {
                out.push(vec![chunk(d.keyword(), ENEMY_COLOR), chunk("  downside", DIM_TEXT)]);
                let text = match d {
                    Downside::ElementBane(_) => {
                        "You take +50% damage from one element (Fire-bane, Water-bane...) while you hold or wear it."
                            .to_string()
                    }
                    _ => d.describe(),
                };
                out.push(prose(&text, TEXT_COLOR));
                out.push(prose("Creature items only: one comes with each affix. Worked items have none.", DIM_TEXT));
            }
            ItemEntry::Unique(i) => {
                let u = &UNIQUES[i];
                let mut g = crate::item_roll::unique_gear(0, u, 1);
                g.roll.known = true;
                out.extend(gear_lines(&g));
                out.push(Vec::new());
                out.push(prose(&unique_text(u), DIM_TEXT));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_roll::Roll;

    #[test]
    fn colour_tier_maps_to_grey_green_blue_purple_orange() {
        assert_eq!([0, 1, 2, 3, 4].map(tier_color), [TIER_GREY, TIER_GREEN, TIER_BLUE, TIER_PURPLE, TIER_ORANGE]);
        let mut g = Gear::new(0, &crate::items::SPEAR);
        assert_eq!(gear_color(&g), TIER_GREY);
        g.roll = Roll {
            material: Some(Material::Iron),
            affixes: vec![crate::item_roll::AffixRoll { affix: Affix::Keen, downside: None }; 2],
            ..Roll::default()
        };
        assert_eq!(gear_color(&g), TIER_BLUE);
        g.roll.unique = Some("Grafter's Kiss");
        assert_eq!(gear_color(&g), TIER_ORANGE);
        // Plain ammo keeps the gear colour.
        assert_eq!(gear_color(&Gear::new(0, &crate::items::ARROWS)), GEAR_COLOR);
    }

    #[test]
    fn hover_warning_names_a_known_items_curse_and_downsides() {
        use crate::item_roll::{AffixRoll, Downside};
        let mut g = Gear::new(0, &crate::items::KNIFE);
        assert_eq!(warning_text(&g), None);
        g.roll = Roll {
            make: Make::Creature,
            floor: 1,
            affixes: vec![AffixRoll { affix: Affix::Keen, downside: Some(Downside::Fragile) }],
            cursed: true,
            ..Roll::default()
        };
        assert_eq!(warning_text(&g), None, "unknown items keep them hidden");
        g.roll.known = true;
        assert_eq!(warning_text(&g).as_deref(), Some("Cursed. Downsides: Fragile (durability halved)"));
        // The panel line is red, like the curse.
        let red = roll_panel_lines(&g).iter().any(|l| {
            l.first().and_then(|c| c.first()).is_some_and(|(t, c)| t.starts_with("Downsides") && *c == ENEMY_COLOR)
        });
        assert!(red);
    }

    #[test]
    fn every_entry_has_a_name_and_lines() {
        for e in ItemEntry::all() {
            let lines = e.lines(|_| vec![vec![chunk("x", TEXT_COLOR)]]);
            assert!(!lines.is_empty(), "{}", e.name());
        }
    }
}
