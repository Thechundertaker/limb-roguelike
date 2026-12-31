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
        StatusKind::Poison => "Deals its power as damage each turn to the most damaged part.".into(),
        StatusKind::Bleed => {
            "Deals its power as damage each turn to the wounded part (or the most damaged part).".into()
        }
        StatusKind::Slow => "Reduces speed by its power.".into(),
        StatusKind::Stun => "Prevents the owner from taking turns.".into(),
        StatusKind::Sleep => "Prevents the owner from taking turns until damaged or it wears off.".into(),
        StatusKind::AccuracyDown => "Reduces accuracy of every attack by its power.".into(),
        StatusKind::Frightened => "Each turn, has a chance (equal to its power in percent) to force a step \
             away from the nearest visible hostile. Works on you too."
            .into(),
        StatusKind::Blinded => format!(
            "Reduces vision by its power (minimum 1) and cuts attack accuracy by half its power, rounded up, \
             up to {BLINDED_MAX_ACCURACY_LOSS}."
        ),
        StatusKind::Weakened => "Reduces every attack's damage by its power (minimum 1 per hit).".into(),
        StatusKind::Burning => "Deals its power as damage each turn to a random part. Standing still for a turn \
             puts it out, unless standing on embers. Counts as fire."
            .into(),
        StatusKind::Exposed => "Increases damage taken from every hit by its power.".into(),
        StatusKind::Muddy => {
            format!("Each point of power reduces speed by {MUDDY_SPEED} and evasion by {MUDDY_EVASION}.")
        }
        StatusKind::Freezing => format!(
            "Each point of power reduces speed by {FREEZING_SPEED}. Being chilled again stacks its power; at \
             {FREEZE_POWER} the owner is frozen, losing its next turn before Freezing clears."
        ),
        StatusKind::Rotting => {
            "The struck part takes extra damage equal to its power from every hit and can't be healed with mulch."
                .into()
        }
        StatusKind::Flourishing => "Heals the most damaged part by its power in HP each turn.".into(),
        StatusKind::Kindled => "Increases every attack's damage by its power.".into(),
        StatusKind::Grounded => "Increases accuracy by its power.".into(),
        StatusKind::Ironclad => "Reduces damage taken from every hit by its power (minimum 1).".into(),
        StatusKind::Flowing => format!("Each point of power grants {FLOWING_SPEED} speed."),
        StatusKind::Numbed => {
            "Disables one part: it can't attack, use abilities or contribute speed or accuracy. A numb \
             hand keeps its grip but can't swing or fire held gear; a numb head sees only adjacent tiles. \
             The rest of the body works normally. Ends early if the part is lost."
                .into()
        }
        StatusKind::StaticCharge => format!(
            "The next {STATIC_HITS} hits landed each deal bonus damage equal to its power and arc to one other enemy \
             adjacent to the target for {STATIC_JUMP_DAMAGE} lightning damage. Misses don't spend a charge."
        ),
        StatusKind::Pinned => {
            "Pinned by a shot: can't step, leap or take the stairs this turn, though it can still fight and shoot."
                .to_string()
        }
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
            "Rare element, strong against everything and weak to everything, outside both cycles. Bad status: {}; good status: {}.",
            status(StatusKind::bad_of(e)),
            status(StatusKind::good_of(e))
        )
    } else {
        let fed_by = Element::FIVE.into_iter().find(|x| x.feeds() == Some(e));
        format!(
            "Beats {}, beaten by {}. Feeds {}, fed by {}. Bad status: {}; good status: {}. A body's {} affinity \
             reduces damage from {} and {} hits and increases it from {} and {} hits.",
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
        kw(&["sensing"], "Sensing (tag)", GOOD_COLOR, "A head. Your vision and base accuracy come from your best head; without one you see nothing."),
        kw(&["walking"], "Walking (tag)", GOOD_COLOR, "A limb in a lower slot: adds its speed and evasion to the whole body, like a leg."),
        kw(&["slithering"], "Slithering (tag)", GOOD_COLOR, "A serpent body or tail that moves without legs: adds its speed and evasion to the whole body, like a leg."),
        kw(&["grasping"], "Grasping (tag)", GOOD_COLOR, "Can grip. On an upper limb it acts as a hand, letting you wield weapons, throw and carry more."),
        kw(&["armored"], "Armored (tag)", GOOD_COLOR, "Naturally armored: reduces damage from every hit on this part by 1."),
        // Damage types (`DamageType`).
        kw(&["sharp"], "Sharp damage", ENEMY_COLOR, "May sever the struck part outright; the more HP it is missing, the higher the chance."),
        kw(&["blunt"], "Blunt damage", ENEMY_COLOR, "Also deals 10% of its damage to the parent part the target hangs from."),
        kw(&["elemental"], "Elemental damage", ENEMY_COLOR, format!("A breath, spray or glare: neither blunt nor sharp, so it never severs or spills over. Its element comes from the part. Any elemental hit has a {}% chance to inflict that element's bad status (lightning numbs the struck part), reduced against targets that resist it.", crate::game::ELEMENT_STATUS_CHANCE)),
        // Abilities (`AbilityKind`).
        kw(&["leap"], "Leap (ability)", HIGHLIGHT, "Jump up to a few tiles in a straight line (J, or its number key), then wait for its cooldown."),
        kw(&["wall step"], "Wall step (ability)", HIGHLIGHT, "Step straight through a one-tile-thick wall (its number key, then a direction), then wait for its cooldown."),
        kw(&["burst"], "Burst (ability)", HIGHLIGHT, "Every few turns, inflicts a status on every enemy within a few tiles."),
        kw(&["cocoon"], "Cocoon (ability)", HIGHLIGHT, "Once, when badly hurt: wraps into a cocoon, helpless for a few turns, then heals half its missing HP."),
        kw(&["grab", "grabs", "grabbed"], "Grab (ability)", HIGHLIGHT, "Hits grab the target, preventing it from stepping away until it breaks free. Some grabs also squeeze for damage each turn."),
        kw(&["swallow", "swallows", "swallowed"], "Swallow (ability)", HIGHLIGHT, "A bite swallows a smaller creature whole, one at a time. It takes damage each turn until cut free."),
        kw(&["one-shot"], "One-shot (ability)", HIGHLIGHT, "Strikes once, then tears off."),
        kw(&["dig in", "burrow", "burrows"], "Dig in (ability)", HIGHLIGHT, "Burrows out of sight: hidden until something steps adjacent, with +2 accuracy on its first strike."),
        kw(&["brood"], "Brood (ability)", HIGHLIGHT, "Once, when badly hurt, spawns young. On you: summons 3 young allies (free once per floor, then costs mulch)."),
        kw(&["stitch a horror", "stitched horror", "stitched horrors"], "Stitch a horror (ability)", HIGHLIGHT, "Stitches loose parts into a stitched horror ally. Limit 1 alive at a time."),
        kw(&["disguise", "disguised"], "Disguise (ability)", HIGHLIGHT, "Pass for something else: floor gear while standing still (mimicry), or the floor's weakest creature for up to 30 turns (shapeshifter's skin)."),
        kw(&["hungry stitches"], "Hungry stitches (ability)", HIGHLIGHT, "Loose limbs, appendages and extras you step on graft onto you automatically for free."),
        kw(&["neck stump"], "Neck stump (ability)", HIGHLIGHT, "A loose head you step on grafts onto this torso automatically for free."),
        kw(&["sweep"], "Sweep (ability)", HIGHLIGHT, "Hits every adjacent tile."),
        kw(&["knockback", "knocks the target back"], "Knockback (ability)", HIGHLIGHT, "Hits knock the target back one or more tiles."),
        kw(&["charge knockback"], "Charge knockback (ability)", HIGHLIGHT, "A charge attack (after 2+ straight steps) knocks the target back."),
        kw(&["charge", "charging"], "Charge", HIGHLIGHT, "Attacking after 2 or more straight steps toward the target. Some parts deal extra damage or bonus effects on a charge."),
        // Body and combat terms.
        kw(&["acceptance", "accepted"], "Acceptance", GOOD_COLOR, "How well your body has taken to a part, from 0% to 100%. Rises whenever the part deals or takes damage, improving its performance. Unlocks upgrading at 10% and grows a free extra slot at 50%. Resets to 0% if the part leaves your body."),
        kw(&["mulch"], "Mulch", MULCH_COLOR, "Left behind by rotting parts from kills (the brown *). Spend it on the body screen to heal parts (H), grow slots (N) or evolve parts at 10%+ acceptance (P). Spare parts can be mulched too."),
        kw(&["speed"], "Speed", TEXT_COLOR, "How often you act: every action, attacks included, costs energy. Comes from walking limbs (50 when crawling), size and extras. Being faster than an attacker also helps you dodge."),
        kw(&["evasion"], "Evasion", TEXT_COLOR, "Makes you harder to hit: each point subtracts 5% from an attacker's hit chance. Comes from lower limbs and extras."),
        kw(&["accuracy"], "Accuracy", TEXT_COLOR, "Each point adds 5% to hit chance. Comes from your best head, the upper limb an attack sits on, and extras."),
        kw(&["vision"], "Vision", TEXT_COLOR, "How many tiles away you can see, set by your best head."),
        kw(&["protection"], "Protection", TEXT_COLOR, "Damage subtracted from each hit on a part, combining natural armour, worn armour and extras growing on it."),
        kw(&["affinity"], "Affinity", TEXT_COLOR, format!("Each living elemental part grants affinity equal to its size. Each point shifts damage from other elements by {:.0}%. Status scaling has diminishing returns: {:.0}% for the first point, tapering down to {:.0}% per point.", SCORE_STEP * 100.0, STATUS_FIRST_STEP * 100.0, STATUS_MIN_STEP * 100.0)),
        kw(&["downside"], "Downside", ENEMY_COLOR, "A drawback bundled with a part's extra effect."),
        kw(&["mutation only"], "Mutation only", HIGHLIGHT, "No species starts with this part; only mutated creatures grow it."),
        // Creature batch 3 (arthropods): the corroding bite.
        kw(&["corroding bite"], "Corroding bite (ability)", HIGHLIGHT, "Each bite that lands permanently strips armour from the struck part, down to 0."),
        kw(&["corroded", "corrodes"], "Corroded (tag)", ENEMY_COLOR, "A corroding bite permanently stripped some of this part's protection."),
        // Creature batch 3, mundane animals (src/game/tongue_pull.rs).
        kw(&["tongue pull"], "Tongue pull", HIGHLIGHT, "A ranged tongue attack. Hits from 2+ tiles away pull the target into an adjacent tile if free. Held or swallowed targets stay put."),
        kw(&["never frightened"], "Never frightened", GOOD_COLOR, "Immune to fright and fear auras."),
        // Creature batch 3, shared rules (src/game/grips_and_rising.rs).
        kw(&["sticky hide"], "Sticky hide", HIGHLIGHT, "Bare limbs hitting it stick fast like a reverse grab: the attacker can't step away until pulling free (chance each turn)."),
        kw(&["snatch", "snatches"], "Snatch (ability)", HIGHLIGHT, format!("Lifts a small enough target, carries it up to {} tiles in a straight line and drops it, damaging one part.", crate::game::grips_and_rising::SNATCH_TILES)),
        kw(&["telekinesis"], "Telekinesis (ability)", HIGHLIGHT, "Hurls the highest-damage loose part or gear within reach at a target within reach for its thrown damage. The item lands where it hits. Creatures with only this attack keep their distance and move slowly when nothing is nearby to throw."),
        kw(&["rises again", "rise again"], "Rise again", HIGHLIGHT, format!("On death, leaves a corpse that rises again {} turns later at half health, as many times as the rule states. A killing blow with an element its body is weak to keeps it down. Only the final death scores or drops parts.", crate::game::grips_and_rising::RISE_TURNS)),
        kw(&["element-fed"], "Element-fed", HIGHLIGHT, "Hits of an element the body has net affinity for heal the struck part instead of damaging it."),
        kw(&["hollow"], "Hollow", HIGHLIGHT, "Doesn't need a head to live: the hollow part sustains and sees for it. Immune to head shots, blinding, fright and sleep."),
        // Creature batch 3, humanoids (src/game/hex_and_swell.rs).
        kw(&["hex"], "Hex", HIGHLIGHT, "Curses the target on hit with one random status: slow, weakened, accuracy down, frightened or rotting. The log names the curse."),
        kw(&["swell"], "Swell", HIGHLIGHT, "Once, the first time its torso drops below half HP, it permanently grows one size: healing the torso for 2 and dealing +1 damage per hit."),
        // Creature batch 3, elementals, constructs and oddities (src/game/splitting.rs).
        kw(&["split", "splits in two"], "Split", HIGHLIGHT, "A sharp hit landing above half health splits it into two copies sharing the remaining HP. Neither splits again until healed above half."),
        kw(&["weak spot"], "Weak spot (tag)", ENEMY_COLOR, "A small marked part. Destroying or severing it kills the owner outright."),
        // Creature batch 3, undead (src/game/undead_rules.rs).
        kw(&["incorporeal"], "Incorporeal", HIGHLIGHT, "Half of all hits pass straight through. Elemental hits always connect unless resisted (then they may pass through like plain hits). Can't be grabbed or swallowed."),
        kw(&["raise dead"], "Raise dead", HIGHLIGHT, "Every 10 turns, raises a creature that died within 3 tiles as a hostile zombie of its kind at half health: slow and bloodless."),
        kw(&["limb thief"], "Limb thief", HIGHLIGHT, "Immediately stitches any severed part onto its own open slot instead of dropping it. Kill it to reclaim the part."),
        // The celestials' rules (src/game/halo.rs, choir_and_mending.rs, starfall.rs, eye_for_an_eye.rs).
        kw(&["halo", "halos"], "Halo", HIGHLIGHT, "Losing this while alive causes the owner to fall: +20% damage permanently (once). Detaching your own halo doesn't trigger a fall."),
        kw(&["fallen"], "Fallen", ENEMY_COLOR, "Lost its halo: deals +20% damage permanently."),
        kw(&["choir"], "Choir", HIGHLIGHT, "Deals +1 damage per other friendly creature with a singing part within 3 tiles (up to +2). On you, your allies count."),
        kw(&["mending"], "Mending", HIGHLIGHT, "Every 4 turns, heals 3 HP to the most damaged part of the most wounded friend within 3 tiles (including itself, or you and your allies)."),
        kw(&["starfall"], "Starfall (ability)", HIGHLIGHT, "Every 8 turns, marks the target's tile. Two turns later a star strikes for 4-8 damage (half to the 8 surrounding tiles), sparing the owner. On you: aim at any visible tile (T, or its number key)."),
        kw(&["eye for an eye"], "Eye for an eye", HIGHLIGHT, "When a melee hit severs or destroys a part without killing it, the striking part takes 3 damage (leaving at least 1 HP). With a held weapon, the hand takes the damage."),
        // Water and chasms (src/game/terrain.rs).
        kw(&["swims", "swim"], "Swims", HIGHLIGHT, "One working swimming part lets the whole body cross deep water and ignore shallow-water slowing."),
        kw(&["tall plants"], "Tall plants", HIGHLIGHT, "Passable on foot, but blocks sight and shots. Only the outer edge of a patch is visible from outside."),
        kw(&["embers"], "Embers", HIGHLIGHT, "Stepping onto embers or spending a turn on them has an even chance to inflict Burning. Fliers are safe, and creatures without fire affinity walk round when possible."),
        kw(&["flies", "fly"], "Flies", HIGHLIGHT, "Working wings carry a body no larger than their size over chasms, water and embers. Doesn't dodge attacks. Growing past wing size grounds the body."),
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
