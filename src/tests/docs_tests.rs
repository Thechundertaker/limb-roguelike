//! Generated documentation. `dump_creature_docs` writes `docs/creatures.md`
//! from the roster: every species with its stats, parts and extras. It is
//! ignored, so it runs only on demand:
//!
//! `cargo test --release dump_creature_docs -- --ignored`
//!
//! On purpose there is no test that checks the file is current: the doc
//! is regenerated when someone wants it, so creature work never has to
//! touch it.

use crate::body::{Body, Category, IdGen, PartDef};
use crate::creatures::roster::{Diet, Group};
use crate::game::temperament_weights;
use crate::game::Species;

const OUT: &str = "docs/creatures.md";

/// The groups in `Group` order, each section of the doc.
const GROUPS: [Group; 10] = [
    Group::Arthropod,
    Group::Mundane,
    Group::Dinosaur,
    Group::MythicBeast,
    Group::Humanoid,
    Group::Oddity,
    Group::Serpent,
    Group::Undead,
    Group::Celestial,
    Group::Young,
];

/// A table cell: no pipes or line breaks.
fn cell(s: &str) -> String {
    s.replace('|', "/").replace('\n', " ")
}

/// Points and other halves: "4.5", "7".
fn num(x: f32) -> String {
    if x.fract() == 0.0 {
        format!("{x:.0}")
    } else {
        format!("{x}")
    }
}

/// "`r`", "`E` (bold)".
fn glyph(s: Species) -> String {
    if s.bold() {
        format!("`{}` (bold)", s.glyph())
    } else {
        format!("`{}`", s.glyph())
    }
}

/// The body's non-extra parts, counted by kind in body order:
/// "rat head, rat torso, 4x rat leg".
fn parts_text(body: &Body) -> String {
    let mut seen: Vec<(&'static str, u32)> = Vec::new();
    for p in body.parts.iter().filter(|p| p.category() != Category::Extra) {
        match seen.iter_mut().find(|(n, _)| *n == p.name()) {
            Some((_, c)) => *c += 1,
            None => seen.push((p.name(), 1)),
        }
    }
    seen.iter().map(|(n, c)| if *c > 1 { format!("{c}x {n}") } else { n.to_string() }).collect::<Vec<_>>().join(", ")
}

/// What a part does beyond its stats, as the info panel words it, or
/// None for a non-extra part with nothing to say.
fn effect_text(def: &PartDef) -> Option<String> {
    let mut bits = Vec::new();
    if def.category == Category::Extra {
        if let Some(a) = &def.attack {
            bits.push(format!("{} {}-{} {}", a.verb, a.damage.0, a.damage.1, a.kind.name()));
        }
        bits.push(def.upside_text());
    } else {
        bits.push(def.upside_text());
        if let Some(r) = &def.ranged {
            bits.push(format!("{} (fire with T)", r.describe_el(def.attack_element())));
        }
        bits.retain(|b| b != "no effect");
        if bits.is_empty() && def.downside_text().is_none() {
            return None;
        }
    }
    if let Some(d) = def.downside_text() {
        bits.push(format!("downside: {d}"));
    }
    Some(bits.join(", "))
}

/// Extras, and other parts whose effects or shots go beyond their stats,
/// counted by kind: "2x gauzy wings (+15 speed); venom stinger (...)".
fn extras_text(body: &Body) -> String {
    let mut seen: Vec<(&'static PartDef, u32)> = Vec::new();
    for p in &body.parts {
        match seen.iter_mut().find(|(d, _)| std::ptr::eq(*d, p.def)) {
            Some((_, c)) => *c += 1,
            None => seen.push((p.def, 1)),
        }
    }
    let lines: Vec<String> = seen
        .iter()
        .filter_map(|(d, c)| {
            let text = effect_text(d)?;
            let name = if *c > 1 { format!("{c}x {}", d.name) } else { d.name.to_string() };
            Some(format!("{name} ({text})"))
        })
        .collect();
    if lines.is_empty() {
        "none".to_string()
    } else {
        lines.join("; ")
    }
}

/// The elements of its parts, or that it picks one when it spawns.
fn elements_text(s: Species, body: &Body) -> String {
    if crate::mutate::picks_random_element(s) {
        return "picked at spawn".to_string();
    }
    let mut els: Vec<&'static str> = Vec::new();
    for e in body.parts.iter().filter_map(|p| p.def.element) {
        if !els.contains(&e.name()) {
            els.push(e.name());
        }
    }
    if els.is_empty() {
        "-".to_string()
    } else {
        els.join(", ")
    }
}

/// Gear it is handed when it spawns and never drops.
fn gear_text(s: Species) -> Option<String> {
    if s == Species::ThreeHeadedOgre {
        return Some(format!("spawns holding a {}", crate::items::MAUL.name));
    }
    crate::creatures::humanoids_b3::given_weapons(s).map(|(g, n)| {
        if n > 1 {
            format!("spawns holding {n} {}s", g.name)
        } else {
            format!("spawns holding a {}", g.name)
        }
    })
}

fn row(s: Species) -> String {
    let body = s.body(&mut IdGen::default());
    let families = s.families().iter().map(|f| f.name()).collect::<Vec<_>>().join(", ");
    let mut extras = extras_text(&body);
    if let Some(g) = gear_text(s) {
        extras = format!("{extras}; {g}");
    }
    let cells = [
        s.name().to_string(),
        glyph(s),
        s.tier().to_string(),
        body.size_class().to_string(),
        body.intelligence_tier().to_string(),
        s.diet().name().to_string(),
        if families.is_empty() { "-".to_string() } else { families },
        elements_text(s, &body),
        body.speed().to_string(),
        body.evasion().to_string(),
        num(body.total_points()),
        parts_text(&body),
        extras,
    ];
    format!("| {} |", cells.iter().map(|c| cell(c)).collect::<Vec<_>>().join(" | "))
}

fn creature_docs() -> String {
    let mut out = String::new();
    out.push_str("# Creatures\n\n");
    out.push_str("Generated from the roster; do not edit by hand. To regenerate:\n\n");
    out.push_str("    cargo test --release dump_creature_docs -- --ignored\n\n");
    out.push_str(
        "Every species as it spawns, unmutated. Glyph: the first letter of the \
         last word of its name, a capital from size class 4, bold from size \
         class 5. Mind: its intelligence tier (3 means it comes only as a \
         loner or a guardian). Type: prey, neutral or predator, which sets the \
         temperament weights below. Points: the body's point value (the \
         score for a kill; gear it is handed adds to that). Parts: every \
         part but the extras. Extras and effects: extras, and other parts \
         that do more than their stats, in the words of the part info panel. \
         Why individual creatures differ from their design: \
         `src/creatures/<group folder>/NOTES.md`.\n\n",
    );
    out.push_str("## Temperament weights by type\n\n");
    out.push_str("| Type | Skittish | Roaming | Territorial | Aggressive |\n| --- | --- | --- | --- | --- |\n");
    for d in [Diet::Prey, Diet::Neutral, Diet::Predator] {
        let w = temperament_weights(d);
        out.push_str(&format!("| {} | {} | {} | {} | {} |\n", d.name(), w[0], w[1], w[2], w[3]));
    }
    for g in GROUPS {
        let species: Vec<Species> = Species::ALL.iter().copied().filter(|s| s.group() == g).collect();
        let mut name = g.name().to_string();
        if let Some(first) = name.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        out.push_str(&format!("\n## {name} ({} species)\n\n", species.len()));
        out.push_str(
            "| Creature | Glyph | Tier | Size | Mind | Type | Families | Element | Speed | Evasion | Points | Parts | Extras and effects |\n",
        );
        out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n");
        for s in species {
            out.push_str(&row(s));
            out.push('\n');
        }
    }
    out
}

#[test]
#[ignore = "writes docs/creatures.md; run on demand"]
fn dump_creature_docs() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(OUT);
    std::fs::write(&path, creature_docs()).expect("write docs/creatures.md");
    println!("wrote {}", path.display());
}
