//! Keyword tooltips: hover a game word such as "slithering", "bleeding",
//! "fire" or "grab" and a small panel explains it.
//!
//! `glossary()` is the list of keywords and what each one means. Screens
//! draw text through `draw_kw` (or mark a laid-out row with `mark`), which
//! underlines every keyword faintly and remembers the one under the mouse;
//! the frame loop calls `draw_tooltip` last, so the panel sits on top of
//! everything, then forgets the hover for the next frame.
//!
//! Status texts live here too (`status_text`), shared with the
//! encyclopedia's status pages.

use std::cell::RefCell;
use std::sync::OnceLock;

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};

use super::sidebar::wrap_words;
use super::*;
use crate::element::{Element, SCORE_STEP, STATUS_FIRST_STEP, STATUS_MIN_STEP};
use crate::game::capitalised;
use crate::game::Temperament;
use crate::status::{
    StatusKind, BLINDED_MAX_ACCURACY_LOSS, FLOWING_SPEED, FREEZE_POWER, FREEZING_SPEED, MUDDY_EVASION, MUDDY_SPEED,
    STATIC_HITS, STATIC_JUMP_DAMAGE,
};

/// Tooltip text size and line height.
const TIP_SIZE: f32 = 18.0;
const TIP_LINE_H: f32 = 20.0;
/// Widest a tooltip's text runs before wrapping.
const TIP_W: f32 = 340.0;
const TIP_PAD: f32 = 8.0;
/// Tooltip offset from the mouse pointer.
const TIP_OFFSET: (f32, f32) = (14.0, 18.0);
/// The faint underline that marks a word as hoverable.
const UNDERLINE_ALPHA: f32 = 0.45;

/// One keyword's explanation.
#[derive(Clone, Debug)]
pub struct Keyword {
    /// The words that bring it up, lower case ("slithering").
    pub phrases: Vec<&'static str>,
    /// Tooltip heading ("Slithering (tag)").
    pub title: String,
    pub color: Color,
    pub text: String,
    /// Match only with this exact case (item generation: affix and
    /// downside names such as "True" or "Heavy" are everyday words, so
    /// they only match capitalised, as item panels show them).
    pub case_sensitive: bool,
}

fn kw(phrases: &[&'static str], title: impl Into<String>, color: Color, text: impl Into<String>) -> Keyword {
    Keyword { phrases: phrases.to_vec(), title: title.into(), color, text: text.into(), case_sensitive: false }
}

/// What a status does, in plain words, from the doc comments on
/// `StatusKind` and its constants.
pub(super) fn status_text(k: StatusKind) -> String {
    match k {
        StatusKind::Poison => "Deals its power in damage each turn to the owner's most hurt part.".into(),
        StatusKind::Bleed => {
            "Deals its power in damage each turn to the wounded part (else to the most hurt part).".into()
        }
        StatusKind::Slow => "Lowers speed by its power.".into(),
        StatusKind::Stun => "The owner loses its turns.".into(),
        StatusKind::Sleep => "The owner loses its turns until it takes damage or the status runs out.".into(),
        StatusKind::AccuracyDown => "Every attack has its power less accuracy.".into(),
        StatusKind::Frightened => "Each of its turns, the owner has a chance (its power, in percent) to spend the turn \
             stepping away from the nearest hostile it can see. Works on you too."
            .into(),
        StatusKind::Blinded => format!(
            "Lowers vision by its power (never below 1), and its attacks lose half the power in accuracy, rounded up, \
             at most {BLINDED_MAX_ACCURACY_LOSS}."
        ),
        StatusKind::Weakened => "Every attack deals its power less damage (never below 1 a hit).".into(),
        StatusKind::Burning => "Deals its power in damage each turn to a random part. A turn spent standing still \
             puts it out, unless it is on embers. Counts as fire."
            .into(),
        StatusKind::Exposed => "Every hit taken deals its power more damage.".into(),
        StatusKind::Muddy => {
            format!("Each point of power takes {MUDDY_SPEED} off speed and {MUDDY_EVASION} off evasion.")
        }
        StatusKind::Freezing => format!(
            "Each point of power takes {FREEZING_SPEED} off speed. Being chilled again adds to the power, and at \
             {FREEZE_POWER} the owner is frozen: it loses its next turn, then Freezing ends."
        ),
        StatusKind::Rotting => {
            "The struck part takes its power more damage from every hit and can't be healed with mulch.".into()
        }
        StatusKind::Flourishing => "Heals its power in HP each turn on the most hurt part.".into(),
        StatusKind::Kindled => "Every attack deals its power more damage.".into(),
        StatusKind::Grounded => "Raises accuracy by its power.".into(),
        StatusKind::Ironclad => "Every hit taken deals its power less damage (never below 1).".into(),
        StatusKind::Flowing => format!("Each point of power adds {FLOWING_SPEED} speed."),
        StatusKind::Numbed => "One part goes dead: it makes no attack, uses no ability and adds nothing to speed or accuracy. A numb \
             hand keeps its grip, but can't swing or shoot what it holds; a numb head sees only what is next to it. \
             The rest of the body works on. Ends early if the part comes off."
            .into(),
        StatusKind::StaticCharge => format!(
            "The next {STATIC_HITS} hits the owner lands each deal its power more damage and jump to one other enemy next to \
             the target for {STATIC_JUMP_DAMAGE} lightning damage. A miss spends nothing."
        ),
        StatusKind::Pinned => "Pinned by a shot: it can't step, leap or take the stairs this turn, but still fights and shoots.".to_string(),
    }
}

/// Extra words that bring up a status besides its adjective.
fn status_phrases(k: StatusKind) -> &'static [&'static str] {
    match k {
        StatusKind::Poison => &["poison"],
        StatusKind::Bleed => &["bleed"],
        StatusKind::Slow => &["slow"],
        StatusKind::Stun => &["stun"],
        StatusKind::Sleep => &["sleep"],
        StatusKind::Freezing => &["frozen", "chilled"],
        StatusKind::Muddy => &["muddied"],
        StatusKind::Numbed => &["numb"],
        StatusKind::StaticCharge => &["static charge"],
        _ => &[],
    }
}

fn status_keyword(k: StatusKind) -> Keyword {
    let mut phrases = vec![k.adjective()];
    phrases.extend_from_slice(status_phrases(k));
    let (kind, color) = if k.harmful() { ("harmful status", ENEMY_COLOR) } else { ("good status", BOON_COLOR) };
    let mut text = status_text(k);
    if let Some(e) = k.element().or(k.good_element()) {
        text.push_str(&format!(" Element: {}.", e.name()));
    }
    Keyword { phrases, title: format!("{} ({kind})", capitalised(k.adjective())), color, text, case_sensitive: false }
}

fn element_keyword(e: Element) -> Keyword {
    let name = |x: Option<Element>| x.map_or("nothing", Element::name);
    let status = StatusKind::adjective;
    let text = if e == Element::Lightning {
        format!(
            "Rare, strong against everything and weak to everything, outside both cycles. Bad status: {}; good status: {}.",
            status(StatusKind::bad_of(e)),
            status(StatusKind::good_of(e))
        )
    } else {
        let fed_by = Element::FIVE.into_iter().find(|x| x.feeds() == Some(e));
        format!(
            "Beats {}, beaten by {}. Feeds {}, fed by {}. Bad status: {}; good status: {}. A body's {} affinity \
             cuts damage from {} and {} hits and raises it from {} and {} hits.",
            name(e.beats()),
            name(e.beaten_by()),
            name(e.feeds()),
            name(fed_by),
            status(StatusKind::bad_of(e)),
            status(StatusKind::good_of(e)),
            e.name(),
            name(e.beats()),
            name(fed_by),
            name(e.beaten_by()),
            name(e.feeds()),
        )
    };
    Keyword {
        phrases: vec![e.name()],
        title: format!("{} (element)", capitalised(e.name())),
        color: element_color(e),
        text,
        case_sensitive: false,
    }
}

fn temperament_keyword(t: Temperament) -> Keyword {
    let phrase = match t {
        Temperament::Skittish => "skittish",
        Temperament::Roaming => "roaming",
        Temperament::Territorial => "territorial",
        Temperament::Aggressive => "aggressive",
    };
    kw(
        &[phrase],
        format!("{} (temperament)", capitalised(phrase)),
        TEXT_COLOR,
        format!("{}.", capitalised(t.describe())),
    )
}

/// Every keyword, built once.
pub fn glossary() -> &'static [Keyword] {
    static GLOSSARY: OnceLock<Vec<Keyword>> = OnceLock::new();
    GLOSSARY.get_or_init(build_glossary)
}

fn build_glossary() -> Vec<Keyword> {
    let mut g = vec![
        // Part tags (`Part::tags`).
        kw(&["sensing"], "Sensing (tag)", GOOD_COLOR, "A head. Your vision and base accuracy come from your best head; with no head you see nothing."),
        kw(&["walking"], "Walking (tag)", GOOD_COLOR, "A limb in a lower slot: it adds its speed and evasion to the whole body, like a leg."),
        kw(&["slithering"], "Slithering (tag)", GOOD_COLOR, "A serpent body or tail that moves without legs: it adds its own speed and evasion to the whole body, like a leg does."),
        kw(&["grasping"], "Grasping (tag)", GOOD_COLOR, "Can grip. On an upper limb it is a hand: it holds weapons, throws and carries more."),
        kw(&["armored"], "Armored (tag)", GOOD_COLOR, "Naturally armored: every hit on this part deals 1 less damage."),
        // Damage types (`DamageType`).
        kw(&["sharp"], "Sharp damage", ENEMY_COLOR, "May sever the struck part outright; the more HP it is missing, the likelier."),
        kw(&["blunt"], "Blunt damage", ENEMY_COLOR, "Also hits the part the target hangs from for 10% of the damage."),
        kw(&["elemental"], "Elemental damage", ENEMY_COLOR, format!("A breath, spray or glare: neither blunt nor sharp, so it never severs or spills. Its element comes from the part. Any hit that carries an element has a {}% chance to put on that element's bad status (a lightning hit numbs the part it strikes), less against a body that resists it.", crate::game::ELEMENT_STATUS_CHANCE)),
        // Abilities (`AbilityKind`).
        kw(&["leap"], "Leap (ability)", HIGHLIGHT, "Jump up to a few tiles in a straight line (J, or its number key), then wait some turns before leaping again."),
        kw(&["wall step"], "Wall step (ability)", HIGHLIGHT, "Step straight through a wall one tile thick (its number key, then a direction), then wait some turns before doing it again."),
        kw(&["burst"], "Burst (ability)", HIGHLIGHT, "Every few turns, puts a status on every enemy within a few tiles."),
        kw(&["cocoon"], "Cocoon (ability)", HIGHLIGHT, "Once, when badly hurt: wraps up in a cocoon, helpless for a few turns, then heals half its missing HP."),
        kw(&["grab", "grabs", "grabbed"], "Grab (ability)", HIGHLIGHT, "Its hits grab: the target can't step away until it breaks free. Some grabs also squeeze for damage each turn."),
        kw(&["swallow", "swallows", "swallowed"], "Swallow (ability)", HIGHLIGHT, "A bite swallows a smaller creature whole, one at a time. It takes damage each turn until it is cut free."),
        kw(&["one-shot"], "One-shot (ability)", HIGHLIGHT, "Strikes once, then tears off."),
        kw(&["dig in", "burrow", "burrows"], "Dig in (ability)", HIGHLIGHT, "Digs in out of sight: hidden until something is next to it, with +2 accuracy on its first strike."),
        kw(&["brood"], "Brood (ability)", HIGHLIGHT, "Once, when badly hurt, young scatter from it. On you: 3 young allies, free once a floor, then it costs mulch."),
        kw(&["stitch a horror", "stitched horror", "stitched horrors"], "Stitch a horror (ability)", HIGHLIGHT, "Stitches loose parts into a stitched horror ally. You can have 1 alive at a time."),
        kw(&["disguise", "disguised"], "Disguise (ability)", HIGHLIGHT, "Pass for something else: gear on the floor while you stay still (mimicry), or the floor's weakest creature for up to 30 turns (shapeshifter's skin)."),
        kw(&["hungry stitches"], "Hungry stitches (ability)", HIGHLIGHT, "Loose limbs, appendages and extras you step on graft onto you for free."),
        kw(&["neck stump"], "Neck stump (ability)", HIGHLIGHT, "A loose head you step on grafts onto this torso for free."),
        kw(&["sweep"], "Sweep (ability)", HIGHLIGHT, "Its attack hits every adjacent tile."),
        kw(&["knockback", "knocks the target back"], "Knockback (ability)", HIGHLIGHT, "Its hits knock the target back a tile or more."),
        kw(&["charge knockback"], "Charge knockback (ability)", HIGHLIGHT, "A charging bump (after 2 or more straight steps) knocks the target back."),
        kw(&["charge", "charging"], "Charge", HIGHLIGHT, "A bump after 2 or more straight steps toward the target. Some parts deal extra damage or more on a charge."),
        // Body and combat terms.
        kw(&["acceptance", "accepted"], "Acceptance", GOOD_COLOR, "How well your body has taken a part, 0-100%. It rises each time the part deals or takes damage. At 10% you can upgrade the part, at 50% the part grows a free extra slot; a part works better as it rises. A part that leaves the body drops back to 0%."),
        kw(&["mulch"], "Mulch", MULCH_COLOR, "What a kill's rotting parts leave behind (the brown *). Spend it in the body screen to heal parts (H), grow slots (N) and upgrade parts that are at least 10% accepted (P); spare parts can be mulched too."),
        kw(&["speed"], "Speed", TEXT_COLOR, "How often you act: every action, attacks included, costs energy. Comes from walking limbs (50 when crawling), size and extras. Being faster than an attacker also helps you dodge."),
        kw(&["evasion"], "Evasion", TEXT_COLOR, "Makes you harder to hit: each point is 5% off an attacker's hit chance. Comes from lower limbs and extras."),
        kw(&["accuracy"], "Accuracy", TEXT_COLOR, "Each point is 5% on the hit chance. Comes from your best head, the upper limb an attack sits on, and extras."),
        kw(&["vision"], "Vision", TEXT_COLOR, "How many tiles you can see, from your best head."),
        kw(&["protection"], "Protection", TEXT_COLOR, "Damage taken off each hit on a part: natural armor, worn armour and extras growing on it."),
        kw(&["affinity"], "Affinity", TEXT_COLOR, format!("Each living part with an element gives the body affinity for it equal to its size. Each point changes damage from other elements' hits by {:.0}%. Statuses change less with every point: {:.0}% for the first, down to {:.0}% a point.", SCORE_STEP * 100.0, STATUS_FIRST_STEP * 100.0, STATUS_MIN_STEP * 100.0)),
        kw(&["downside"], "Downside", ENEMY_COLOR, "A cost that comes with a part's extra effect."),
        kw(&["mutation only"], "Mutation only", HIGHLIGHT, "No species starts with this part; only mutated creatures grow it."),
        // Creature batch 3 (arthropods): the corroding bite.
        kw(&["corroding bite"], "Corroding bite (ability)", HIGHLIGHT, "Each of its bites that lands strips armour from the part it hits, down to 0, for good."),
        kw(&["corroded", "corrodes"], "Corroded (tag)", ENEMY_COLOR, "A corroding bite ate some of this part's protection away. It does not come back."),
        // Creature batch 3, mundane animals (src/game/tongue_pull.rs).
        kw(&["tongue pull"], "Tongue pull", HIGHLIGHT, "Its tongue is a shot. A hit from 2 or more tiles away drags the target along the line to the tile next to it, if that tile is free. A held or swallowed target stays put."),
        kw(&["never frightened"], "Never frightened", GOOD_COLOR, "Shrugs off fright and ignores fear auras."),
        // Creature batch 3, shared rules (src/game/grips_and_rising.rs).
        kw(&["sticky hide"], "Sticky hide", HIGHLIGHT, "A limb that hits it bare (no weapon) sticks fast, like a grab in reverse: the attacker can't step away until it pulls free, a set chance each turn."),
        kw(&["snatch", "snatches"], "Snatch (ability)", HIGHLIGHT, format!("A hit with this part lifts a small enough target, carries it up to {} tiles in a straight line and drops it, hurting one part.", crate::game::grips_and_rising::SNATCH_TILES)),
        kw(&["telekinesis"], "Telekinesis (ability)", HIGHLIGHT, "A shot that flings the most damaging loose part or gear lying within reach at a target within reach, for that item's thrown damage. The item lands where it hits. A creature whose only attack it is keeps its distance and moves slowly while nothing lies in reach."),
        kw(&["rises again", "rise again"], "Rise again", HIGHLIGHT, format!("When it dies its corpse stays where it fell, and {} turns later it gets up at half health, as often as the rule says. A killing blow of an element its body is weak to keeps it down. Only the last death drops parts and scores.", crate::game::grips_and_rising::RISE_TURNS)),
        kw(&["element-fed"], "Element-fed", HIGHLIGHT, "Hits of an element the body has net affinity for heal the part they land on instead of hurting it."),
        kw(&["hollow"], "Hollow", HIGHLIGHT, "The body needs no head to live: the hollow part keeps it going and sees for it. No head shots, and it is never blinded, frightened or put to sleep."),
        // Creature batch 3, humanoids (src/game/hex_and_swell.rs).
        kw(&["hex"], "Hex", HIGHLIGHT, "Its shot curses what it hits with one random status: slow, weakened, accuracy down, frightened or rotting. The log names the curse."),
        kw(&["swell"], "Swell", HIGHLIGHT, "Once, the first time its torso drops below half HP, it grows a size for good: the torso heals 2 and every hit it lands deals 1 more."),
        // Creature batch 3, elementals, constructs and oddities (src/game/splitting.rs).
        kw(&["split", "splits in two"], "Split", HIGHLIGHT, "A sharp hit that lands while it is above half health splits it into two copies that share the health it has left. Neither splits again until healed above half."),
        kw(&["weak spot"], "Weak spot (tag)", ENEMY_COLOR, "A small marked part. Aim at it: destroying or severing it kills its owner outright."),
        // Creature batch 3, undead (src/game/undead_rules.rs).
        kw(&["incorporeal"], "Incorporeal", HIGHLIGHT, "A hit that would land passes through half the time. An elemental hit always lands, unless the body resists that element (then it may pass like a plain hit). It can't be grabbed or swallowed."),
        kw(&["raise dead"], "Raise dead", HIGHLIGHT, "Every 10 of its turns, a creature that died within 3 tiles stands up as a zombie of its kind at half health: slow, bloodless and hostile to you."),
        kw(&["limb thief"], "Limb thief", HIGHLIGHT, "A part its strike cuts off is stitched onto its own open slot at once instead of falling. Kill it to get the part back."),
        // The celestials' rules (src/game/halo.rs, choir_and_mending.rs, starfall.rs, eye_for_an_eye.rs).
        kw(&["halo", "halos"], "Halo", HIGHLIGHT, "If it is cut off or destroyed while its owner lives, the owner falls: +20% damage for the rest of its life, once. A part you take off yourself is no fall."),
        kw(&["fallen"], "Fallen", ENEMY_COLOR, "It lost its halo: +20% damage for the rest of its life."),
        kw(&["choir"], "Choir", HIGHLIGHT, "Each hit deals 1 more damage for every other friendly creature with a singing part within 3 tiles, at most 2 more. On you, your allies count."),
        kw(&["mending"], "Mending", HIGHLIGHT, "Every 4 of its turns, the most hurt part of the most hurt friend within 3 tiles heals 3 HP. It counts itself. On you, that is you or an ally."),
        kw(&["starfall"], "Starfall (ability)", HIGHLIGHT, "Every 8 turns it marks the tile its target stands on. 2 turns later a star lands there: 4-8 damage, half to the 8 tiles around, to everyone but its owner. On you: aim at any tile in sight (T, or its number key)."),
        kw(&["eye for an eye"], "Eye for an eye", HIGHLIGHT, "When a melee blow takes a part off its body and it lives, the part that struck takes 3 damage, but keeps at least 1 HP. With a held weapon, the hand takes it."),
        // Water and chasms (src/game/terrain.rs).
        kw(&["swims", "swim"], "Swims", HIGHLIGHT, "One working part that swims is enough for the whole body: it crosses deep water, and shallow water doesn't slow it."),
        kw(&["tall plants"], "Tall plants", HIGHLIGHT, "Anyone walks through them, but nobody sees or shoots past them. Only the edge of a patch is seen from outside."),
        kw(&["embers"], "Embers", HIGHLIGHT, "Stepping on them, and each turn spent on them, has an even chance to set the walker Burning. Fliers are safe, and creatures without fire affinity go round if they can."),
        kw(&["flies", "fly"], "Flies", HIGHLIGHT, "Working wings carry a body no bigger than their size over chasms, water and embers. Flying doesn't dodge attacks. The size is the body's own, so growing can ground it."),
    ];
    g.extend(StatusKind::ALL.into_iter().map(status_keyword));
    g.extend(Element::ALL.into_iter().map(element_keyword));
    g.extend(Temperament::ALL.into_iter().map(temperament_keyword));
    // Item generation: affixes, downsides, materials, qualities, uniques.
    g.extend(super::item_ui::item_keywords());
    g
}

/// Every phrase with its glossary index and whether it is case
/// sensitive, longest first, so "charge knockback" wins over "charge";
/// on a tie a case-sensitive phrase ("Rotting", the affix) wins over a
/// case-free one ("rotting", the status).
fn phrases() -> &'static [(&'static str, usize, bool)] {
    static PHRASES: OnceLock<Vec<(&'static str, usize, bool)>> = OnceLock::new();
    PHRASES.get_or_init(|| {
        let mut v: Vec<(&'static str, usize, bool)> = glossary()
            .iter()
            .enumerate()
            .flat_map(|(i, k)| k.phrases.iter().map(move |p| (*p, i, k.case_sensitive)))
            .collect();
        v.sort_by_key(|(p, _, cs)| (std::cmp::Reverse(p.len()), !*cs));
        v
    })
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'\''
}

/// Keywords in `text` as `(start, end, glossary index)` byte ranges, in
/// order: whole words only, ignoring case.
pub fn find_keywords(text: &str) -> Vec<(usize, usize, usize)> {
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if !is_word_byte(bytes[i]) || (i > 0 && is_word_byte(bytes[i - 1])) {
            i += 1;
            continue;
        }
        let hit = phrases().iter().find(|(p, _, cs)| {
            let end = i + p.len();
            let found = text.get(i..end).is_some_and(|t| if *cs { t == *p } else { t.eq_ignore_ascii_case(p) });
            found && bytes.get(end).is_none_or(|b| !is_word_byte(*b))
        });
        match hit {
            Some((p, idx, _)) => {
                out.push((i, i + p.len(), *idx));
                i += p.len();
            }
            None => i += 1,
        }
    }
    out
}

thread_local! {
    /// The keyword under the mouse this frame.
    static HOVER: RefCell<Option<usize>> = const { RefCell::new(None) };
}

/// Underline the keywords in `text`, drawn at `x` on `baseline` in
/// `size`, and note the one under the mouse.
pub fn mark(text: &str, x: f32, baseline: f32, size: f32, color: Color) {
    let found = find_keywords(text);
    if found.is_empty() {
        return;
    }
    let width = |s: &str| measure_text(s, None, size as u16, 1.0).width;
    let (mx, my) = mouse_position();
    let line_color = Color::new(color.r, color.g, color.b, color.a * UNDERLINE_ALPHA);
    for (start, end, idx) in found {
        let x0 = x + width(&text[..start]);
        let w = width(&text[start..end]);
        let top = baseline - size * 0.8;
        let h = size * 1.05;
        if mx >= x0 && mx < x0 + w && my >= top && my < top + h {
            draw_rectangle(x0 - 1.0, top, w + 2.0, h, HOVER_COLOR);
            HOVER.with(|h| *h.borrow_mut() = Some(idx));
        }
        draw_line(x0, baseline + 2.5, x0 + w, baseline + 2.5, 1.0, line_color);
    }
}

/// Draw `text` with its keywords marked; returns its width.
pub fn draw_kw(text: &str, x: f32, baseline: f32, size: f32, color: Color) -> f32 {
    let w = draw_text(text, x, baseline, size, color).width;
    mark(text, x, baseline, size, color);
    w
}

/// Forget the hover (a screen drawn over text that was marked).
pub fn clear() {
    HOVER.with(|h| *h.borrow_mut() = None);
}

/// Draw the tooltip for the keyword under the mouse, if any, then forget
/// it. Call last in the frame.
pub fn draw_tooltip() {
    let Some(idx) = HOVER.with(|h| h.borrow_mut().take()) else { return };
    let Some(k) = glossary().get(idx) else { return };
    let measure = |s: &str| measure_text(s, None, TIP_SIZE as u16, 1.0).width;
    let (sw, sh) = (screen_width(), screen_height());
    let avail = TIP_W.min(sw - 2.0 * TIP_PAD - 8.0).max(80.0);
    let lines = wrap_words(&k.text, avail, measure);
    let text_w = lines.iter().map(|l| measure(l)).fold(measure(&k.title), f32::max).min(avail);
    let w = text_w + 2.0 * TIP_PAD + 4.0;
    let h = (lines.len() + 1) as f32 * TIP_LINE_H + 2.0 * TIP_PAD;
    let (mx, my) = mouse_position();
    let mut x = mx + TIP_OFFSET.0;
    if x + w > sw - 4.0 {
        x = (mx - TIP_OFFSET.0 - w).max(4.0);
    }
    let mut y = my + TIP_OFFSET.1;
    if y + h > sh - 4.0 {
        y = (my - TIP_OFFSET.1 / 2.0 - h).max(4.0);
    }
    draw_rectangle(x, y, w, h, PANEL_BG);
    draw_rectangle_lines(x, y, w, h, 1.0, PANEL_BORDER);
    let mut base = y + TIP_PAD + TIP_LINE_H * 0.78;
    draw_text(&k.title, x + TIP_PAD, base, TIP_SIZE, k.color);
    for line in &lines {
        base += TIP_LINE_H;
        draw_text(line, x + TIP_PAD, base, TIP_SIZE, TEXT_COLOR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::ALL_PARTS;
    use crate::game::AbilityKind;

    fn titles(text: &str) -> Vec<String> {
        find_keywords(text).into_iter().map(|(_, _, i)| glossary()[i].title.clone()).collect()
    }

    fn has(word: &str) -> bool {
        find_keywords(word).first().is_some_and(|&(s, e, _)| s == 0 && e == word.len())
    }

    #[test]
    fn finds_whole_words_ignoring_case() {
        assert_eq!(titles("Tags: walking, slithering"), ["Walking (tag)", "Slithering (tag)"]);
        assert_eq!(titles("You are Slowed by the snail."), ["Slowed (harmful status)"]);
        assert!(titles("unarmored firefly speedy").is_empty());
    }

    #[test]
    fn longest_phrase_wins() {
        assert_eq!(titles("charge knockback"), ["Charge knockback (ability)"]);
        assert_eq!(titles("a charge"), ["Charge"]);
        assert_eq!(titles("Abilities: dig in, leap"), ["Dig in (ability)", "Leap (ability)"]);
    }

    #[test]
    fn byte_ranges_point_at_the_word() {
        let text = "Tags: slithering, armored";
        let found = find_keywords(text);
        assert_eq!(&text[found[0].0..found[0].1], "slithering");
        assert_eq!(&text[found[1].0..found[1].1], "armored");
    }

    #[test]
    fn every_tag_status_element_and_ability_has_a_tooltip() {
        for def in ALL_PARTS.iter() {
            for pos in [crate::body::LimbPos::Upper, crate::body::LimbPos::Lower] {
                let mut part = crate::body::Part::grown(0, def);
                part.pos = pos;
                for tag in part.tags() {
                    assert!(has(tag), "tag {tag}");
                }
            }
        }
        for k in StatusKind::ALL {
            assert!(has(k.adjective()), "status {}", k.adjective());
        }
        for e in Element::ALL {
            assert!(has(e.name()), "element {}", e.name());
        }
        let kinds = [
            AbilityKind::Leap,
            AbilityKind::Burst,
            AbilityKind::Cocoon,
            AbilityKind::Grab,
            AbilityKind::Swallow,
            AbilityKind::OneShot,
            AbilityKind::DigIn,
            AbilityKind::Brood,
            AbilityKind::Stitch,
            AbilityKind::Disguise,
            AbilityKind::HungryStitches,
            AbilityKind::NeckStump,
            AbilityKind::Sweep,
            AbilityKind::Knockback,
            AbilityKind::ChargeKnockback,
            AbilityKind::Starfall,
            AbilityKind::WallStep,
        ];
        for k in kinds {
            assert!(has(k.name()), "ability {}", k.name());
        }
    }

    #[test]
    fn item_words_match_only_capitalised() {
        assert_eq!(titles("Keen: +P damage."), ["Keen (affix)"]);
        assert_eq!(titles("Heavy: One size heavier."), ["Heavy (downside)"]);
        assert_eq!(titles("Rotting: 20%"), ["Rotting (affix)"]);
        assert_eq!(titles("the part is rotting"), ["Rotting (harmful status)"]);
        assert_eq!(titles("of Clotting"), ["of Clotting (affix)"]);
        assert_eq!(titles("Tempered (worked)   Material: Iron"), ["Tempered (quality)", "Iron (worked material)"]);
        assert_eq!(titles("a tempered steel knife"), ["Tempered (quality)", "Steel (worked material)"]);
        assert_eq!(titles("Fire-bane"), ["Element-bane (downside)"]);
        // Everyday words in lower case stay plain.
        assert!(
            titles("true, heavy and swift, a plain common horn hide").is_empty(),
            "{:?}",
            titles("true, heavy and swift, a plain common horn hide")
        );
        assert!(titles("You see a hound.").is_empty());
    }

    #[test]
    fn no_phrase_is_listed_twice() {
        let mut all: Vec<&str> = phrases().iter().map(|(p, _, _)| *p).collect();
        all.sort_unstable();
        let n = all.len();
        all.dedup();
        assert_eq!(all.len(), n);
    }
}
