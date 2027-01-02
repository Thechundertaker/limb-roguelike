//! The stats panel: its lines and their layout.

use super::*;

/// Text that is never split across rows, as coloured pieces.
pub(in crate::ui) type Chunk = Vec<(String, Color)>;

/// One line of the stats panel: chunks that wrap between each other.
pub(in crate::ui) type Line = Vec<Chunk>;

pub(super) fn piece(text: impl Into<String>, color: Color) -> (String, Color) {
    (text.into(), color)
}

pub(in crate::ui) fn chunk(text: impl Into<String>, color: Color) -> Chunk {
    vec![piece(text, color)]
}

/// A comma-separated list as chunks that may wrap after each comma, so
/// "limb: human arm" stays whole.
pub(super) fn words(text: &str, color: Color) -> Vec<Chunk> {
    text.split_inclusive(", ").map(|w| chunk(w, color)).collect()
}

/// A line of a dim `label` then a comma-separated list in `color`.
pub(in crate::ui) fn labelled(label: &str, list: &str, color: Color) -> Line {
    let mut line = vec![chunk(label, DIM_TEXT)];
    line.extend(words(list, color));
    line
}

/// A stat as "Damage 2-4 (1-3)": the label dim, the value in the good
/// colour when bonuses change it (else `plain`), the base value dim in
/// brackets.
pub(in crate::ui) fn stat_chunk(stat: &PartStat, label_color: Color, plain: Color) -> Chunk {
    let mut c = vec![piece(format!("{} ", stat.label), label_color)];
    if stat.changed() {
        c.push(piece(stat.value.clone(), GOOD_COLOR));
        c.push(piece(format!(" ({})", stat.base), DIM_TEXT));
    } else {
        c.push(piece(stat.value.clone(), plain));
    }
    c
}

/// "punch, blunt, size 2", "bite, sharp + fire, size 2" or "breath, fire,
/// size 3", or None for a part with no attack. Its damage is one of the
/// part's stats.
pub(in crate::ui) fn attack_kind(part: &Part) -> Option<String> {
    part.def.attack.as_ref().filter(|_| part.is_readable()).map(|a| {
        format!("{}, {}, size {}", a.verb, attack_kind_text(a.damage_type(), part.def.attack_element()), a.size)
    })
}

/// The stats panel's lines for `part`: a header, tags and attack kind,
/// its stats (`stats`, from `Body::part_stats` or `Part::stats`) and its
/// slots. `body` is the body it is attached to, if any, to name what fills
/// its slots (a loose part's slots are always empty).
pub(in crate::ui) fn part_stats_lines(part: &Part, stats: &[PartStat], body: Option<&Body>) -> Vec<Line> {
    let mut lines = Vec::new();

    let accepted = part.acceptance >= 1.0;
    lines.push(vec![
        chunk(part.name(), part_color(part, HIGHLIGHT)),
        chunk(format!("  {}", part.category().name()), DIM_TEXT),
        chunk(
            format!(
                "   HP {}/{}{}",
                part.hp,
                part.max_hp(),
                part.off_word().map_or(String::new(), |w| format!(" {w}"))
            ),
            hp_color(part),
        ),
        chunk(format!("   accepted {}", acceptance_text(part)), if accepted { GOOD_COLOR } else { TEXT_COLOR }),
    ]);

    let tags = part.tags();
    let mut line = vec![chunk("Tags: ", DIM_TEXT)];
    if tags.is_empty() {
        line.push(chunk("none", DIM_TEXT));
    } else {
        line.extend(words(&tags.join(", "), GOOD_COLOR));
    }
    if let Some(kind) = attack_kind(part) {
        line.push(chunk("   Attack: ", DIM_TEXT));
        line.extend(words(&kind, ENEMY_COLOR));
    }
    lines.push(line);

    // What it holds and wears. A loose part can still wear armour.
    let on = match body {
        Some(b) => on_part(b, part.id),
        None => part.worn().map(|a| OnPart { gear: a.id, label: a.label(), how: How::Worn }).collect(),
    };
    if !on.is_empty() {
        let mut line = vec![chunk("Gear: ", DIM_TEXT)];
        for (n, o) in on.iter().enumerate() {
            let sep = if n + 1 < on.len() { ", " } else { "" };
            let text = match o.how {
                How::Holding => format!("holding {}", o.label),
                How::Helping => format!("helping hold {}", o.label),
                How::Loaded => format!("loaded {}", o.label),
                How::Worn => {
                    let prot = body.map_or_else(
                        || part.armour.as_ref().and_then(|a| a.armour()).map_or(0, |a| a.protection),
                        |b| b.protection(part.id),
                    );
                    format!("wearing {} (protection {prot})", o.label)
                }
            };
            line.push(chunk(format!("{n_}) {text}{sep}", n_ = n + 1), GEAR_COLOR));
        }
        lines.push(line);
    }

    // A limb's stats for the position it is in now are labelled in the
    // tag colour.
    let label_color = |label: &str| {
        let here = match part.pos {
            LimbPos::Upper => "Upper",
            LimbPos::Lower => "Lower",
        };
        if part.category() == Category::Limb && label.starts_with(here) {
            TAG_COLOR
        } else {
            DIM_TEXT
        }
    };
    let mut line = Vec::new();
    let mut downside = None;
    for stat in stats {
        let sep = if line.is_empty() { "" } else { "   " };
        // Extras pass: downsides get a line of their own, after the rest.
        if stat.label == "Downside" {
            let mut l = vec![chunk("Downside: ", DIM_TEXT)];
            l.extend(stat.value.split_inclusive(' ').map(|w| chunk(w, ENEMY_COLOR)));
            downside = Some(l);
            continue;
        }
        if stat.label == "Effect" {
            // An extra's effect is a sentence: it wraps between words.
            line.push(vec![piece(format!("{sep}Effect: "), DIM_TEXT)]);
            line.extend(stat.value.split_inclusive(' ').map(|w| chunk(w, GOOD_COLOR)));
            continue;
        }
        let mut c = stat_chunk(stat, label_color(stat.label), TEXT_COLOR);
        c[0].0.insert_str(0, sep);
        line.push(c);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines.extend(downside);

    let mut line = vec![chunk("Slots: ", DIM_TEXT)];
    if part.slots.is_empty() {
        line.push(chunk("none", DIM_TEXT));
    }
    for (n, (kind, filled)) in part.slot_kinds.iter().zip(&part.slots).enumerate() {
        let sep = if n + 1 < part.slots.len() { ", " } else { "" };
        // Every slot that is not the part's own is labelled, so it is
        // clear which ones belong to the body (layout, bought) and stay
        // when the part leaves it, and which leave with the part (own: no
        // label; accepted: lost when it comes off; regrown: a regrown
        // head's slot, gone when that head comes off).
        let origin = match part.slot_origins.get(n) {
            Some(SlotOrigin::Layout) if body.is_some_and(|b| b.slot_bought(part.id, n)) => " (bought)",
            Some(SlotOrigin::Layout) => " (layout)",
            Some(SlotOrigin::Accepted) => " (accepted)",
            // Goes when the regrown head in it comes off.
            Some(SlotOrigin::Regrown) => " (regrown)",
            _ => "",
        };
        match filled.and_then(|id| body.and_then(|b| b.part(id))) {
            Some(p) => line.push(vec![
                piece(format!("{}{origin}: ", kind.name()), TEXT_COLOR),
                piece(p.name(), part_color(p, TEXT_COLOR)),
                piece(sep, TEXT_COLOR),
            ]),
            None => line.push(chunk(format!("{}{origin}: empty{sep}", kind.name()), DIM_TEXT)),
        }
    }
    lines.push(line);
    lines
}

/// "+1" / "-2" / "+0" for an accuracy modifier.
pub(super) fn signed(n: i32) -> String {
    format!("{n:+}")
}

/// A falloff in percent per tile: "2%" or "2.5%".
pub(super) fn falloff_text(f: f32) -> String {
    let s = format!("{f:.1}");
    format!("{}%", s.trim_end_matches(".0"))
}

/// A short line for a piece of gear in the loose list: its melee attack,
/// launcher shot, ammo damage, armour or shield protection (rolled stats).
pub(super) fn gear_summary(gear: &Gear) -> String {
    let d = gear.def;
    if let Some(l) = gear.launcher() {
        format!("{} {} {}-{}", l.verb, l.ammo.plural(), l.range.min, l.range.max)
    } else if let Some(s) = gear.shield() {
        format!("prot +{} block {}%", s.protection, s.block)
    } else if let (Some(m), false) = (gear.melee(), d.worn_weapon) {
        format!("{} {}-{} {}", m.verb, m.damage.0, m.damage.1, m.kind.name())
    } else if let Some(a) = d.ammo {
        format!("{}-{} {}", a.damage.0, a.damage.1, a.damage_type.name())
    } else if let (Some(m), true) = (gear.melee(), d.worn_weapon) {
        format!("{} {}-{} {}", m.verb, m.damage.0, m.damage.1, m.kind.name())
    } else if let Some(a) = gear.armour() {
        format!("prot {} {}", a.protection, a.fits.name())
    } else if d.thrown.is_some() || d.net_turns > 0 {
        let ((lo, hi), kind) = gear.thrown_damage();
        format!("thrown {lo}-{hi} {}", kind.name())
    } else {
        String::new()
    }
}

/// The stats panel's lines for a piece of gear: a header (name, kind,
/// size, durability), its quality, material and affixes (item
/// generation), hands it needs, then whichever of melee, throw, launcher,
/// ammo, armour and shield stats it has (rolled: material and stat
/// affixes applied), notes on special rules, and the parts of your body
/// it can go on now (`targets`, by name).
pub(in crate::ui) fn gear_stats_lines(gear: &Gear, targets: &[&str]) -> Vec<Line> {
    let d = gear.def;
    let mut lines = Vec::new();
    lines.push(vec![
        chunk(gear.label(), super::super::item_ui::gear_color(gear)),
        chunk(format!("  {}", d.kind_name()), DIM_TEXT),
        chunk(format!("   size {}", gear.size()), TEXT_COLOR),
        chunk(format!("   durability {}/{}", gear.durability, gear.max_durability()), durability_color(gear)),
    ]);
    lines.extend(super::super::item_ui::roll_panel_lines(gear));
    if let Some(note) = gear.junk_note() {
        lines.push(note.split_inclusive(' ').map(|w| chunk(w, HIGHLIGHT)).collect());
    }
    if d.holdable() {
        let n = hands_needed(gear.size(), HUMAN_HAND.grip);
        let text = format!("Needs {n} human hand{}", if n == 1 { "" } else { "s" });
        lines.push(vec![chunk(text, TEXT_COLOR), chunk(" (bigger hands need fewer)", DIM_TEXT)]);
    }
    if let Some(m) = gear.melee() {
        let text = format!(
            "{} {}-{} {}, size {}, accuracy {}",
            m.verb,
            m.damage.0,
            m.damage.1,
            m.kind.name(),
            m.size,
            signed(m.accuracy)
        );
        lines.push(labelled("Melee: ", &text, ENEMY_COLOR));
    }
    if let Some(l) = gear.launcher() {
        let text = format!(
            "{} {}, range {}-{}, -{} a tile (+{} per ammo size), accuracy {}",
            l.verb,
            l.ammo.plural(),
            l.range.min,
            l.range.max,
            falloff_text(l.range.falloff),
            falloff_text(AMMO_FALLOFF_PER_SIZE),
            signed(l.accuracy)
        );
        lines.push(labelled("Shoots: ", &text, ENEMY_COLOR));
        let loaded = match &gear.loaded {
            Some(a) => chunk(a.label(), GEAR_COLOR),
            None => chunk("nothing", DIM_TEXT),
        };
        lines.push(vec![chunk("Loaded: ", DIM_TEXT), loaded]);
    }
    if let Some(a) = d.ammo {
        let text = format!("{}, {}-{} {}", a.kind.plural(), a.damage.0, a.damage.1, a.damage_type.name());
        lines.push(labelled("Ammo: ", &text, ENEMY_COLOR));
    }
    if let Some(a) = gear.armour().filter(|_| !d.worn_weapon) {
        let text = format!("fits {}, protection {}", a.fits.with_article(), a.protection);
        lines.push(labelled("Armour: ", &text, GOOD_COLOR));
    }
    let notes = super::super::item_ui::base_notes(gear);
    if !notes.is_empty() {
        let mut line = vec![chunk("Notes: ", DIM_TEXT)];
        line.extend(notes.join("; ").split_inclusive(' ').map(|w| chunk(w, TEXT_COLOR)));
        lines.push(line);
    }
    let r = gear.throw_range();
    let ((lo, hi), kind) = gear.thrown_damage();
    let text = format!("{lo}-{hi} {}, range {}-{}, -{} a tile", kind.name(), r.min, r.max, falloff_text(r.falloff));
    lines.push(labelled("Thrown: ", &text, TEXT_COLOR));
    if targets.is_empty() {
        lines.push(vec![chunk("Goes on: ", DIM_TEXT), chunk("nothing you have now", DIM_TEXT)]);
    } else {
        lines.push(labelled("Goes on: ", &group_names(targets).join(", "), GOOD_COLOR));
    }
    lines
}

/// Names with repeats counted, in first-seen order: ["human hand",
/// "human hand", "claw"] -> ["human hand x2", "claw"].
pub(super) fn group_names(names: &[&str]) -> Vec<String> {
    let mut seen: Vec<(&str, usize)> = Vec::new();
    for n in names {
        match seen.iter_mut().find(|(s, _)| s == n) {
            Some((_, c)) => *c += 1,
            None => seen.push((n, 1)),
        }
    }
    seen.into_iter().map(|(n, c)| if c > 1 { format!("{n} x{c}") } else { n.to_string() }).collect()
}

/// One piece of laid-out text: its row, x offset from the panel's left
/// edge, text and colour.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Placed {
    pub(super) row: usize,
    pub(super) x: f32,
    pub(super) text: String,
    pub(super) color: Color,
}

/// Lay `lines` out in `width` px, wrapping between chunks (wrapped rows
/// are indented by `INDENT`, with the chunk's leading spaces dropped).
/// Stops after `max_rows` rows; the flag is true if anything was cut.
pub(super) fn layout_lines(
    lines: &[Line],
    width: f32,
    max_rows: usize,
    measure: impl Fn(&str) -> f32,
) -> (Vec<Placed>, bool) {
    let mut out = Vec::new();
    let mut row = 0;
    for line in lines {
        if row >= max_rows {
            return (out, true);
        }
        let mut x = 0.0;
        for c in line {
            let w: f32 = c.iter().map(|(t, _)| measure(t)).sum();
            let mut wrapped = false;
            if x > INDENT && x + w > width {
                row += 1;
                x = INDENT;
                wrapped = true;
                if row >= max_rows {
                    return (out, true);
                }
            }
            for (n, (text, color)) in c.iter().enumerate() {
                let text = if wrapped && n == 0 { text.trim_start() } else { text.as_str() };
                out.push(Placed { row, x, text: text.to_string(), color: *color });
                x += measure(text);
            }
        }
        row += 1;
    }
    (out, false)
}

pub(in crate::ui) fn text_width(text: &str) -> f32 {
    measure_text(text, None, TEXT_SIZE as u16, 1.0).width
}

/// Draw the stats panel for `part` (with its `stats`) from `top`, in at
/// most `max_rows` rows.
pub(in crate::ui) fn draw_part_stats(part: &Part, stats: &[PartStat], body: Option<&Body>, top: f32, max_rows: usize) {
    draw_lines(&part_stats_lines(part, stats, body), top, max_rows);
}

/// Abilities: the stats panel's lines with "Abilities: leap [Key 1]" put
/// after the header and tags, so a short panel still shows it.
pub(in crate::ui) fn with_ability_tags(mut lines: Vec<Line>, text: Option<String>) -> Vec<Line> {
    if let Some(t) = text {
        let mut line = vec![chunk("Abilities: ", DIM_TEXT)];
        line.extend(words(t.trim_start_matches("Abilities: "), HIGHLIGHT));
        lines.insert(2.min(lines.len()), line);
    }
    lines
}

/// Draw stats panel lines from `top`, wrapping long lines within the right
/// column and cutting off with "..." past `max_rows`.
pub(super) fn draw_lines(lines: &[Line], top: f32, max_rows: usize) {
    draw_lines_at(lines, RIGHT_X, top, right_w(), max_rows);
}

/// `draw_lines` in any column: from `x`, `top`, wrapping within `width`
/// px and cutting off with "..." past `max_rows`.
pub(in crate::ui) fn draw_lines_at(lines: &[Line], x: f32, top: f32, width: f32, max_rows: usize) {
    let (placed, cut) = layout_lines(lines, width, max_rows, text_width);
    for p in &placed {
        text_at(&p.text, x + p.x, top + p.row as f32 * ROW_H + ROW_H * 0.75, p.color);
    }
    // Keyword tooltips: each row's text is marked as one string, so a
    // phrase split over chunks ("dig in") still matches.
    let mut start = 0;
    while start < placed.len() {
        let row = placed[start].row;
        let end = placed[start..].iter().position(|p| p.row != row).map_or(placed.len(), |n| start + n);
        let text: String = placed[start..end].iter().map(|p| p.text.as_str()).collect();
        let base = top + row as f32 * ROW_H + ROW_H * 0.75;
        super::super::keywords::mark(&text, x + placed[start].x, base, TEXT_SIZE, placed[start].color);
        start = end;
    }
    if cut {
        text_at("...", x + width - 24.0, top + max_rows.saturating_sub(1) as f32 * ROW_H + ROW_H * 0.75, DIM_TEXT);
    }
}

/// "40%" for a part's acceptance meter.
pub(in crate::ui) fn acceptance_text(part: &Part) -> String {
    format!("{:.0}%", (part.acceptance.clamp(0.0, 1.0) * 100.0).floor())
}

/// How far the part is accepted, and what it still needs to be upgraded:
/// "Accepted 4%   2 from a head".
pub(super) fn draw_acceptance(body: &Body, part: &Part, y: f32) {
    let bonus = body.acceptance_bonus(part.id);
    let bonus = if bonus > 0.0 { format!(" (+{:.0}% eff.)", bonus * 100.0) } else { String::new() };
    let accepted = evolve_wait(part).unwrap_or_else(|| format!("Accepted {}{bonus}", acceptance_text(part)));
    let about = format!("{accepted}   {} from a head", body.distance_to_head(part.id));
    text_at(&clip_text(&about, right_w(), TEXT_SIZE), RIGHT_X, y, DIM_TEXT);
}

/// Why the part can't be upgraded yet, if one day it can: "Evolve: needs
/// 10% acceptance (now 4%)".
pub(super) fn evolve_wait(part: &Part) -> Option<String> {
    part.upgrade_price()?;
    part.evolve_refusal().map(|why| format!("Evolve: {why}"))
}

/// "Shift+H: heal all (23 mulch)", or None if nothing is damaged. Goes by
/// what `Action::HealAll` heals: rotting parts are left out of the price
/// (and named), and only rotting hurt parts can't be healed at all.
pub(crate) fn heal_all_hint(game: &Game) -> Option<String> {
    let damaged = game.player().body.damaged_parts().len();
    if damaged == 0 {
        return None;
    }
    let healable = game.heal_all_parts().len();
    if healable == 0 {
        return Some("Shift+H: heal all (rotting parts won't take mulch)".to_string());
    }
    let rot = if healable < damaged { ", skips rotting" } else { "" };
    Some(format!("Shift+H: heal all ({} mulch{rot})", game.heal_all_cost_now()))
}

pub(super) fn flip(game: &Game, row: &BodyRow) -> ScreenResult {
    let Some(id) = row.part_id() else { return ScreenResult::Stay };
    match game.player().body.part(id) {
        Some(p) if p.category() == Category::Limb => {
            ScreenResult::Act(Action::SetLimbPos { part: id, pos: p.pos.flipped() })
        }
        _ => ScreenResult::Stay,
    }
}
