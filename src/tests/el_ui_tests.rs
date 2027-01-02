//! Elements in the UI (handoff section 10): log spans, attack kinds,
//! affinity and weak / resists text, the part panel's element lines and
//! the element colours. The log lines here are made up in the hit log's
//! patterns ("for 3 fire", "The fire mends its leg by 2.").

use macroquad::prelude::Color;

use crate::body::{elemented, AttackDef, Category, DamageType, LimbPos, Part, PartDef, BLANK, HUMAN_ARM};
use crate::creatures::alien_parts::SAUCER_HULL;
use crate::element::{Affinity, Element};
use crate::ui::element_ui::*;
use crate::ui::{element_color, MULCH_COLOR, STAIRS_OPEN, STAIRS_SEALED, TEXT_COLOR};

const BASE: Color = TEXT_COLOR;

/// The marked text of a log line, with its element.
fn marks(msg: &str) -> Vec<(&str, Element)> {
    element_marks(msg).into_iter().map(|(r, e)| (&msg[r], e)).collect()
}

#[test]
fn hit_and_mend_lines_mark_the_element() {
    assert_eq!(marks("The rat bites your leg with its jaws for 3 fire (80%)."), vec![("3 fire", Element::Fire)]);
    assert_eq!(marks("You hit its head for 12 water."), vec![("12 water", Element::Water)]);
    assert_eq!(marks("The fire mends its leg by 2."), vec![("fire", Element::Fire)]);
    assert_eq!(marks("Lightning mends your torso by 1."), vec![("Lightning", Element::Lightning)]);
    // Two marks in one line.
    assert_eq!(
        marks("It hits for 2 wood. The metal mends its arm by 1."),
        vec![("2 wood", Element::Wood), ("metal", Element::Metal)]
    );
}

#[test]
fn other_uses_of_element_words_stay_plain() {
    for msg in [
        "The fire gland swells.",
        "The drake breathes fire at you.",
        "You hit the firefly for 3 (90%).",
        "You bite its sapwood for 2.",
        "3 fire ants arrive.",
        "It hits for 3.",
        "",
    ] {
        assert!(element_marks(msg).is_empty(), "{msg}");
    }
}

#[test]
fn log_spans_join_back_and_colour_only_the_mark() {
    let msg = "The rat bites your leg for 3 fire (80%).";
    let spans = log_spans(msg, BASE, 1.0);
    assert_eq!(spans.iter().map(|(s, _)| s.as_str()).collect::<String>(), msg);
    assert_eq!(
        spans,
        vec![
            ("The rat bites your leg for ".to_string(), BASE),
            ("3 fire".to_string(), element_color(Element::Fire)),
            (" (80%).".to_string(), BASE),
        ]
    );
    // Older lines fade the element colour too.
    let faded = log_spans(msg, BASE, 0.5);
    let c = element_color(Element::Fire);
    assert_eq!(faded[1].1, Color::new(c.r * 0.5, c.g * 0.5, c.b * 0.5, c.a));
    // A plain line is one span; an empty line is one empty span.
    assert_eq!(log_spans("You wait.", BASE, 1.0), vec![("You wait.".to_string(), BASE)]);
    assert_eq!(log_spans("", BASE, 1.0), vec![(String::new(), BASE)]);
}

#[test]
fn wrapped_log_lines_keep_their_colours() {
    let fire = element_color(Element::Fire);
    let spans = log_spans("It bites you for 3 fire now.", BASE, 1.0);
    // 12 characters a row.
    let rows = wrap_spans(&spans, |s| s.chars().count() <= 12);
    let text: Vec<String> = rows.iter().map(|r| r.iter().map(|(s, _)| s.as_str()).collect()).collect();
    assert_eq!(text, vec!["It bites you", "for 3 fire", "now."]);
    assert_eq!(rows[1], vec![("for ".to_string(), BASE), ("3 fire".to_string(), fire)]);
    // A mark split by the wrap keeps its colour on both rows.
    let rows = wrap_spans(&log_spans("ab for 3 fire", BASE, 1.0), |s| s.chars().count() <= 8);
    assert_eq!(rows[0], vec![("ab for ".to_string(), BASE), ("3".to_string(), fire)]);
    assert_eq!(rows[1], vec![("fire".to_string(), fire)]);
    // An over-long word breaks by characters; an empty line takes a row.
    let rows = wrap_spans(&[("abcdefgh".to_string(), BASE)], |s| s.chars().count() <= 3);
    assert_eq!(rows.len(), 3);
    assert_eq!(wrap_spans(&[(String::new(), BASE)], |_| true), vec![Vec::<(String, Color)>::new()]);
}

#[test]
fn attack_kinds_name_the_element() {
    assert_eq!(attack_kind_text(DamageType::Sharp, Some(Element::Fire)), "sharp + fire");
    assert_eq!(attack_kind_text(DamageType::Blunt, None), "blunt");
    // Element-only attacks (a breath) show only the element.
    assert_eq!(attack_kind_text(DamageType::Elemental, Some(Element::Water)), "water");
    assert_eq!(attack_kind_text(DamageType::Elemental, None), "elemental");
}

fn aff(vals: &[(Element, f32)]) -> Affinity {
    let mut a = Affinity::default();
    for (e, v) in vals {
        a.add(*e, *v);
    }
    a
}

#[test]
fn affinity_and_weak_resists_text() {
    assert_eq!(affinity_text(&Affinity::default()), None);
    assert_eq!(weak_resist_text(&Affinity::default()), None);
    // 3 fire + 1 water nets 2 fire.
    let net = aff(&[(Element::Fire, 3.0), (Element::Water, 1.0)]).net();
    assert_eq!(affinity_text(&net).as_deref(), Some("fire 2"));
    // Fire: water beats it, it feeds earth, lightning beats all; it beats
    // metal and wood feeds it.
    assert_eq!(weak_resist_text(&net).as_deref(), Some("Weak to earth, water, lightning  Resists wood, metal"));
    let (weak, resists) = weak_and_resists(&net);
    assert_eq!(weak, vec![Element::Earth, Element::Water, Element::Lightning]);
    assert_eq!(resists, vec![Element::Wood, Element::Metal]);
    // Lightning drains the others below 0: shown as negative values.
    let net = aff(&[(Element::Fire, 2.0), (Element::Lightning, 1.0)]).net();
    assert_eq!(affinity_text(&net).as_deref(), Some("wood -2, earth -2, metal -2, water -2, lightning 1"));
    // At S >= 34 the element's hits heal, and the line says so.
    let net = aff(&[(Element::Fire, 33.0)]).net();
    assert!(!weak_resist_text(&net).unwrap().contains("heals"));
    let net = aff(&[(Element::Fire, 34.0)]).net();
    assert!(weak_resist_text(&net).unwrap().contains("Resists wood (heals), metal (heals)"));
    assert_eq!(affinity_num(2.5), "2.5");
}

#[test]
fn weak_resist_spans_colour_each_element() {
    let net = aff(&[(Element::Water, 2.0)]).net();
    let spans = weak_resist_spans(&net, BASE);
    assert_eq!(spans[0], ("Weak to ".to_string(), BASE));
    for (text, color) in &spans {
        if let Some(e) = Element::ALL.into_iter().find(|e| text.starts_with(e.name())) {
            assert_eq!(*color, element_color(e), "{text}");
        }
    }
}

static TEST_FIRE_JAW: PartDef = PartDef {
    name: "test fire jaw",
    category: Category::Head,
    max_hp: 5,
    size: 2,
    attack: Some(AttackDef { verb: "bite", damage: (1, 2), size: 2, kind: DamageType::Sharp }),
    element: Some(Element::Fire),
    ..BLANK
};

static TEST_STORM_GLAND: PartDef = PartDef {
    name: "test storm gland",
    category: Category::Extra,
    max_hp: 3,
    size: 1,
    element: Some(Element::Lightning),
    ..BLANK
};

static TEST_PLAIN: PartDef =
    PartDef { name: "test plain", category: Category::Structural, max_hp: 5, size: 2, ..BLANK };

fn stat(part: &Part, label: &str) -> Option<String> {
    part.stats().into_iter().find(|s| s.label == label).map(|s| s.value)
}

#[test]
fn part_panel_shows_affinity_and_weakness() {
    let jaw = Part::new(1, &TEST_FIRE_JAW, LimbPos::Lower);
    assert_eq!(stat(&jaw, "Fire affinity").as_deref(), Some("2"));
    assert_eq!(stat(&jaw, "Downside").as_deref(), Some("Weak: earth, water, lightning"));
    // A Lightning part drains the five below 0: weak to all of them.
    let gland = Part::new(2, &TEST_STORM_GLAND, LimbPos::Lower);
    assert_eq!(stat(&gland, "Lightning affinity").as_deref(), Some("1"));
    assert_eq!(stat(&gland, "Downside").as_deref(), Some("Weak: wood, fire, earth, metal, water"));
    // A part with no element shows neither.
    let plain = Part::new(3, &TEST_PLAIN, LimbPos::Lower);
    assert!(plain.stats().iter().all(|s| !s.label.contains("affinity") && s.label != "Downside"));
}

/// Rough distance between two colours (0 same, about 1.7 black to white).
fn dist(a: Color, b: Color) -> f32 {
    ((a.r - b.r).powi(2) + (a.g - b.g).powi(2) + (a.b - b.b).powi(2)).sqrt()
}

#[test]
fn element_colours_stand_apart() {
    for (i, e) in Element::ALL.into_iter().enumerate() {
        let c = element_color(e);
        for other in [STAIRS_OPEN, STAIRS_SEALED, MULCH_COLOR, TEXT_COLOR] {
            assert!(dist(c, other) > 0.15, "{e:?} too close to {other:?}");
        }
        for f in &Element::ALL[i + 1..] {
            assert!(dist(c, element_color(*f)) > 0.25, "{e:?} too close to {f:?}");
        }
    }
}

#[test]
fn a_parts_name_has_the_colour_of_its_element() {
    let mut part = Part::new(1, &HUMAN_ARM, LimbPos::Upper);
    assert_eq!(part_color(&part, TEXT_COLOR), TEXT_COLOR);
    for e in Element::ALL {
        part.def = elemented(&HUMAN_ARM, e);
        assert_eq!(part_color(&part, TEXT_COLOR), element_color(e), "{e:?}");
    }
    // Disabled: still its own hue, but darker.
    part.disabled = true;
    let (off, on) = (part_color(&part, TEXT_COLOR), element_color(Element::Lightning));
    assert!(off.r < on.r && off.g < on.g && off.b < on.b, "{off:?}");
    part.def = &HUMAN_ARM;
    assert_eq!(part_color(&part, TEXT_COLOR), TEXT_COLOR);
}

#[test]
fn a_part_that_cant_be_read_keeps_its_element_to_itself() {
    let part = Part::new(1, elemented(&SAUCER_HULL, Element::Fire), LimbPos::Upper);
    assert!(!part.is_readable());
    assert_eq!((shown_element(&part), part_color(&part, TEXT_COLOR)), (None, TEXT_COLOR));
}
