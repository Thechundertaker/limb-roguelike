//! The elemental chart on the main menu: the two Wu Xing cycles as ASCII
//! rings and a who-beats-whom table, all worked out from `element.rs` so
//! it can't drift from the rules.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, screen_height, screen_width};

use super::*;
use crate::element::{Element, LIGHTNING_DRAIN};

const SIZE: f32 = 20.0;
const LINE_H: f32 = 24.0;

/// How a hit of element `attacker` fares against a body whose affinity is
/// `defender` (the sign of `Affinity::score`): +1 strong (the body is
/// weak to it), -1 resisted, 0 neutral.
pub fn matchup(attacker: Element, defender: Element) -> i32 {
    if attacker == Element::Lightning {
        return if defender == Element::Lightning { 0 } else { 1 };
    }
    if defender == Element::Lightning {
        return 0;
    }
    if attacker == defender {
        0
    } else if attacker.beats() == Some(defender) || defender.feeds() == Some(attacker) {
        1
    } else if defender.beats() == Some(attacker) || attacker.feeds() == Some(defender) {
        -1
    } else {
        0
    }
}

/// The five in cycle order from Wood back to Wood, following `next`.
fn ring(next: fn(Element) -> Option<Element>) -> Vec<Element> {
    let mut out = vec![Element::Wood];
    let mut e = Element::Wood;
    while let Some(n) = next(e) {
        out.push(n);
        e = n;
        if n == Element::Wood || out.len() > 6 {
            break;
        }
    }
    out
}

fn cap(e: Element) -> String {
    let n = e.name();
    n[..1].to_uppercase() + &n[1..]
}

/// Draw `parts` in a row from `x`, returning the x after the last.
fn spans(parts: &[(String, Color)], x: f32, y: f32) -> f32 {
    let mut x = x;
    for (t, c) in parts {
        draw_text(t, x, y, SIZE, *c);
        x += measure_text(t, None, SIZE as u16, 1.0).width;
    }
    x
}

fn ring_spans(label: &str, arrow: &str, next: fn(Element) -> Option<Element>) -> Vec<(String, Color)> {
    let mut out = vec![(label.to_string(), DIM_TEXT)];
    for (i, e) in ring(next).into_iter().enumerate() {
        if i > 0 {
            out.push((format!(" {arrow} "), DIM_TEXT));
        }
        out.push((cap(e), element_color(e)));
    }
    out
}

/// Draw the chart filling the window (the caller clears it first).
pub fn draw() {
    let x0 = MARGIN_X;
    let mut y = 40.0;
    draw_text("ELEMENTAL CHART", x0, y, 32.0, HIGHLIGHT);
    y += LINE_H * 1.6;
    spans(&ring_spans("Feeds:  ", "->", Element::feeds), x0, y);
    y += LINE_H;
    spans(&ring_spans("Beats:  ", ">", Element::beats), x0, y);
    y += LINE_H * 1.6;

    // The table: rows attack, columns defend. Cells at fixed x so the
    // proportional font still lines up.
    let label_w = 150.0;
    let col_w = ((screen_width() - x0 - label_w - MARGIN_X) / Element::ALL.len() as f32).clamp(48.0, 110.0);
    draw_text("hit \\ body", x0, y, SIZE, DIM_TEXT);
    for (i, e) in Element::ALL.into_iter().enumerate() {
        draw_text(clip_text(&cap(e), col_w - 4.0, SIZE), x0 + label_w + i as f32 * col_w, y, SIZE, element_color(e));
    }
    y += 6.0;
    draw_line(x0, y, x0 + label_w + col_w * Element::ALL.len() as f32, y, 1.0, PANEL_BORDER);
    for a in Element::ALL {
        y += LINE_H;
        draw_text(cap(a), x0, y, SIZE, element_color(a));
        for (i, d) in Element::ALL.into_iter().enumerate() {
            let (t, c) = match matchup(a, d) {
                1 => ("++", GOOD_COLOR),
                -1 => ("--", ENEMY_COLOR),
                _ => (" .", DIM_TEXT),
            };
            draw_text(t, x0 + label_w + i as f32 * col_w, y, SIZE, c);
        }
    }
    y += LINE_H * 1.6;
    let notes = [
        "++  the hit is strong: it beats the body's element, or the body's element feeds it.".to_string(),
        "--  the hit is resisted: the body's element beats it, or the hit feeds the body.".to_string(),
        "More affinity for an element makes both stronger; opposing affinities cancel.".to_string(),
        format!(
            "Lightning is strong against every element; each lightning point drains {LIGHTNING_DRAIN} from the five."
        ),
    ];
    let w = screen_width() - x0 - MARGIN_X;
    for n in &notes {
        draw_text(clip_text(n, w, SIZE), x0, y, SIZE, TEXT_COLOR);
        y += LINE_H;
    }
    let help = "C or Esc: back";
    draw_text(help, x0, screen_height() - 16.0, SIZE, DIM_TEXT);
}

const MARGIN_X: f32 = 24.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matchup_follows_the_cycles() {
        assert_eq!(matchup(Element::Water, Element::Fire), 1);
        assert_eq!(matchup(Element::Fire, Element::Water), -1);
        // Fire feeds Earth: an earth body resists fire.
        assert_eq!(matchup(Element::Fire, Element::Earth), -1);
        assert_eq!(matchup(Element::Earth, Element::Fire), 1);
        assert_eq!(matchup(Element::Fire, Element::Fire), 0);
        assert_eq!(matchup(Element::Lightning, Element::Metal), 1);
        assert_eq!(matchup(Element::Metal, Element::Lightning), 0);
    }

    #[test]
    fn matchup_agrees_with_affinity_score() {
        use crate::element::Affinity;
        for a in Element::ALL {
            for d in Element::FIVE {
                let mut aff = Affinity::default();
                aff.add(d, 1.0);
                let s = aff.score(a);
                assert_eq!(matchup(a, d), -(s.signum() as i32) * (s != 0.0) as i32, "{a:?} vs {d:?}");
            }
        }
    }

    #[test]
    fn rings_close() {
        assert_eq!(ring(Element::feeds).len(), 6);
        assert_eq!(ring(Element::beats).len(), 6);
    }
}
