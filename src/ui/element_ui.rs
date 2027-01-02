//! Elements in the UI (handoff section 10): the element words in log
//! lines (in the colours of `ui::element_color`), attack kinds ("sharp + fire"), and the
//! affinity and weak-to / resists text of a body.
//!
//! Everything here is plain text and colour, with no drawing, so it can be
//! unit-tested; the screens draw the spans it returns.

use std::ops::Range;

use macroquad::prelude::Color;

use super::element_color;
use super::world::dimmed;
use crate::body::{DamageType, Part};
use crate::element::{Affinity, Element};

/// How bright a disabled part's element colour stays. GUESS.
const DISABLED_BRIGHTNESS: f32 = 0.8;

/// The element a part shows: none for an alien part the player can't read,
/// or its colour would give away what its text hides.
pub fn shown_element(part: &Part) -> Option<Element> {
    part.def.element.filter(|_| part.is_readable())
}

/// The colour a part's name is drawn in: its element's, darker while the
/// part is disabled, or `plain` for a part without an element.
pub fn part_color(part: &Part, plain: Color) -> Color {
    match shown_element(part).map(element_color) {
        Some(c) if part.off_word().is_some() => dimmed(c, DISABLED_BRIGHTNESS),
        Some(c) => c,
        None => plain,
    }
}

/// An attack's kind for panels: "blunt", "sharp + fire", or just "fire"
/// for an element-only attack (a breath, a spray).
pub fn attack_kind_text(kind: DamageType, element: Option<Element>) -> String {
    match (kind, element) {
        (DamageType::Elemental, Some(e)) => e.name().to_string(),
        (k, Some(e)) => format!("{} + {}", k.name(), e.name()),
        (k, None) => k.name().to_string(),
    }
}

/// The element named by the word at `start..end` of `msg` (any case), if
/// it is a whole word (not part of "firefly" or "sapwood").
fn element_word(msg: &str, start: usize, end: usize) -> Option<Element> {
    let before = msg[..start].chars().next_back();
    let after = msg[end..].chars().next();
    if before.is_some_and(char::is_alphanumeric) || after.is_some_and(char::is_alphanumeric) {
        return None;
    }
    Element::ALL.into_iter().find(|e| e.name().eq_ignore_ascii_case(&msg[start..end]))
}

/// Where a log line names an element the way the hit log does, and which
/// element (byte ranges, in order):
/// - "for 3 fire" and "takes 3 fire" (thorns): the number and the word
///   ("3 fire");
/// - "The fire mends its leg by 2." (or "Fire mends ..."): the word.
///
/// Any other use of the word ("fire gland", "fire breath") is left alone.
pub fn element_marks(msg: &str) -> Vec<(Range<usize>, Element)> {
    let mut out = Vec::new();
    for (start, end) in letter_runs(msg) {
        let Some(e) = element_word(msg, start, end) else { continue };
        if msg[end..].starts_with(" mends") {
            out.push((start..end, e));
            continue;
        }
        // "for <digits> <word>" or "takes <digits> <word>"
        let Some(head) = msg[..start].strip_suffix(' ') else { continue };
        let num_start = head.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        if num_start < head.len() && (msg[..num_start].ends_with("for ") || msg[..num_start].ends_with("takes ")) {
            out.push((num_start..end, e));
        }
    }
    out
}

/// The byte ranges of each run of ASCII letters in `msg`.
fn letter_runs(msg: &str) -> Vec<(usize, usize)> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (i, _) in msg.char_indices().filter(|(_, c)| c.is_ascii_alphabetic()) {
        match runs.last_mut() {
            Some((_, end)) if *end == i => *end = i + 1,
            _ => runs.push((i, i + 1)),
        }
    }
    runs
}

/// A log line split into (text, colour) spans that join back into `msg`:
/// the element marks (`element_marks`) in their element's colour, the
/// rest in `base`. `fade` scales the element colours the way older log
/// lines fade (1.0 for the newest line).
pub fn log_spans(msg: &str, base: Color, fade: f32) -> Vec<(String, Color)> {
    let mut out = Vec::new();
    let mut at = 0;
    for (r, e) in element_marks(msg) {
        if r.start > at {
            out.push((msg[at..r.start].to_string(), base));
        }
        let c = element_color(e);
        out.push((msg[r.clone()].to_string(), Color::new(c.r * fade, c.g * fade, c.b * fade, c.a)));
        at = r.end;
    }
    if at < msg.len() || out.is_empty() {
        out.push((msg[at..].to_string(), base));
    }
    out
}

/// Greedy word wrap of coloured spans: each returned row is a list of
/// spans (neighbours of the same colour merged, words joined by one
/// space). `fits` says whether a row's plain text fits the width. A word
/// longer than a row is split by characters. Empty text gives one empty
/// row, so a blank log line still takes its row.
pub fn wrap_spans(spans: &[(String, Color)], fits: impl Fn(&str) -> bool) -> Vec<Vec<(String, Color)>> {
    // Words as lists of (char, colour).
    let mut words: Vec<Vec<(char, Color)>> = Vec::new();
    let mut cur: Vec<(char, Color)> = Vec::new();
    for (text, color) in spans {
        for ch in text.chars() {
            if ch.is_whitespace() {
                if !cur.is_empty() {
                    words.push(std::mem::take(&mut cur));
                }
            } else {
                cur.push((ch, *color));
            }
        }
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    let plain = |row: &[(char, Color)]| row.iter().map(|(c, _)| *c).collect::<String>();
    let mut rows: Vec<Vec<(char, Color)>> = Vec::new();
    let mut row: Vec<(char, Color)> = Vec::new();
    for word in words {
        let mut candidate = row.clone();
        if let Some(&(_, c)) = row.last() {
            candidate.push((' ', c));
        }
        candidate.extend(word.iter().copied());
        if fits(&plain(&candidate)) {
            row = candidate;
            continue;
        }
        if !row.is_empty() {
            rows.push(std::mem::take(&mut row));
        }
        // Break a single over-long word by characters.
        for ch in word {
            row.push(ch);
            if !fits(&plain(&row)) && row.len() > 1 {
                let last = row.pop().unwrap();
                rows.push(std::mem::replace(&mut row, vec![last]));
            }
        }
    }
    if !row.is_empty() || rows.is_empty() {
        rows.push(row);
    }
    rows.into_iter().map(|r| merge_chars(&r)).collect()
}

/// Runs of one colour as spans.
fn merge_chars(row: &[(char, Color)]) -> Vec<(String, Color)> {
    let mut out: Vec<(String, Color)> = Vec::new();
    for &(ch, c) in row {
        match out.last_mut() {
            Some((s, lc)) if *lc == c => s.push(ch),
            _ => out.push((ch.to_string(), c)),
        }
    }
    out
}

/// "3", "-2", "2.5": an affinity value with at most one decimal.
pub fn affinity_num(x: f32) -> String {
    let r = (x * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{r:.0}")
    } else {
        format!("{r:.1}")
    }
}

/// The non-zero net affinities in table order, as ("fire 3", colour)
/// items. Empty for a neutral body.
pub fn affinity_items(net: &Affinity) -> Vec<(String, Color)> {
    Element::ALL
        .into_iter()
        .filter(|e| net.get(*e) != 0.0)
        .map(|e| (format!("{} {}", e.name(), affinity_num(net.get(e))), element_color(e)))
        .collect()
}

/// "fire 3, water -2", or None for a neutral body.
pub fn affinity_text(net: &Affinity) -> Option<String> {
    let items = affinity_items(net);
    (!items.is_empty()).then(|| items.into_iter().map(|(s, _)| s).collect::<Vec<_>>().join(", "))
}

/// The elements a body with net affinity `net` is weak to (S < 0) and
/// resists (S > 0), from `Affinity::score`, each in table order.
pub fn weak_and_resists(net: &Affinity) -> (Vec<Element>, Vec<Element>) {
    let weak = Element::ALL.into_iter().filter(|e| net.score(*e) < 0.0).collect();
    let resists = Element::ALL.into_iter().filter(|e| net.score(*e) > 0.0).collect();
    (weak, resists)
}

/// A resisted element's word: "metal", or "metal (heals)" when its hits
/// heal (multiplier at or below 0, S >= 34).
fn resist_word(net: &Affinity, e: Element) -> String {
    if net.damage_multiplier(e) <= 0.0 {
        format!("{} (heals)", e.name())
    } else {
        e.name().to_string()
    }
}

/// The "Weak to / Resists" line as (text, colour) spans: "Weak to "
/// then the element words in their colours, then "Resists " likewise;
/// `label` colours the two labels. Empty when it is weak to nothing and
/// resists nothing.
pub fn weak_resist_spans(net: &Affinity, label: Color) -> Vec<(String, Color)> {
    let (weak, resists) = weak_and_resists(net);
    let mut out = Vec::new();
    let list = |head: &str, els: &[Element], out: &mut Vec<(String, Color)>| {
        if els.is_empty() {
            return;
        }
        if !out.is_empty() {
            out.push(("  ".to_string(), label));
        }
        out.push((head.to_string(), label));
        for (i, e) in els.iter().enumerate() {
            let sep = if i + 1 < els.len() { ", " } else { "" };
            out.push((format!("{}{sep}", resist_word(net, *e)), element_color(*e)));
        }
    };
    list("Weak to ", &weak, &mut out);
    list("Resists ", &resists, &mut out);
    out
}

/// The "Weak to / Resists" line as plain text, or None if empty.
pub fn weak_resist_text(net: &Affinity) -> Option<String> {
    let spans = weak_resist_spans(net, Color::new(1.0, 1.0, 1.0, 1.0));
    (!spans.is_empty()).then(|| spans.into_iter().map(|(s, _)| s).collect())
}
