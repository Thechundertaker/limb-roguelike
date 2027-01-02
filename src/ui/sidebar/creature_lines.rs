//! The lines about the creature under the mouse.

use super::*;

/// The hit chance and "source verb" of the first (best) attack of
/// `attacker`'s bump on `defender`, plus how many more attacks the bump
/// makes.
pub(super) fn best_chance(game: &Game, attacker: &Actor, defender: &Actor) -> Option<(i32, String)> {
    let bump = game.bump_attacks(attacker, defender);
    let previews = game.attack_previews(attacker, defender);
    let best = bump.iter().copied().max_by(|x, y| {
        let e = |i: usize| previews[i].attack.average_damage() * previews[i].chance as f32;
        e(*x).total_cmp(&e(*y))
    })?;
    let p = &previews[best];
    let more = if bump.len() > 1 { format!(" +{} more", bump.len() - 1) } else { String::new() };
    Some((p.chance, format!("{} {}{more}", p.attack.source_name, attacker.body.attack_text(&p.attack, p.attack.verb))))
}

pub(super) fn chance_line(label: &str, chance: Option<(i32, String)>, good_when_high: bool, none: &str) -> Line {
    match chance {
        Some((c, how)) => {
            let r = c as f32 / 100.0;
            let color = ratio_color(if good_when_high { r } else { 1.0 - r });
            Line::segs(vec![(label.into(), DIM_TEXT), (format!("{c}% "), color), (format!("({how})"), DIM_TEXT)])
        }
        None => Line::new(none, DIM_TEXT),
    }
}

/// Statuses on a creature or you, with turns left (group C).
/// Elements (handoff section 10): one "Affinity" line with the body's
/// net values in their colours, and one "Weak to / Resists" line worked
/// out from the score of each element. A neutral body gets neither. The
/// weak / resists line splits in two if it is too wide for `width`.
pub(super) fn element_lines(body: &Body, width: f32) -> Vec<Line> {
    let net = body.net_affinity();
    let items = super::super::element_ui::affinity_items(&net);
    if items.is_empty() {
        return Vec::new();
    }
    let mut segs = vec![("Affinity ".to_string(), DIM_TEXT)];
    let n = items.len();
    segs.extend(items.into_iter().enumerate().map(|(i, (s, c))| (if i + 1 < n { format!("{s}, ") } else { s }, c)));
    let mut out = vec![Line::segs(segs)];
    let spans = super::super::element_ui::weak_resist_spans(&net, DIM_TEXT);
    let total: f32 = spans.iter().map(|(s, _)| text_w(s)).sum();
    if total <= width {
        if !spans.is_empty() {
            out.push(Line::segs(spans));
        }
    } else {
        // "Resists" starts the second line: split before its label.
        let cut = spans.iter().position(|(s, _)| s == "Resists ").unwrap_or(spans.len());
        let (weak, resists) = spans.split_at(cut);
        let weak: Vec<_> = weak.iter().filter(|(s, _)| s != "  ").cloned().collect();
        out.extend([weak, resists.to_vec()].into_iter().filter(|s| !s.is_empty()).map(Line::segs));
    }
    out
}

pub(super) fn status_lines(game: &Game, a: &Actor) -> Vec<Line> {
    game.status_lines(a)
        .into_iter()
        .map(|s| Line::new(s.text, super::super::consumable_ui::status_color(s.harmful, WARN_COLOR)))
        .collect()
}

/// Break `text` at spaces so each line measures at most `avail` wide by
/// `measure`. A single word wider than that gets a line of its own.
pub(in crate::ui) fn wrap_words(text: &str, avail: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        if cur.is_empty() {
            cur.push_str(word);
        } else if measure(&format!("{cur} {word}")) <= avail {
            cur.push(' ');
            cur.push_str(word);
        } else {
            lines.push(std::mem::take(&mut cur));
            cur.push_str(word);
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// "Tier 2 mind, aggressive: hunts you and other species on sight".
pub(in crate::ui) fn mind_text(tier: u32, temperament: Temperament) -> String {
    // t3ai: tier 3 picks its fights.
    if tier >= 3 && temperament == Temperament::Aggressive {
        return format!(
            "Tier {tier} mind, aggressive: picks its fights; hunts you if it measures up, else avoids you and grows"
        );
    }
    format!("Tier {tier} mind, {}: {}", temperament.name(), temperament.describe())
}

/// "5 tiles" when it reaches from the next tile out, else "2-5 tiles".
pub(super) fn range_text(min: i32, max: i32) -> String {
    if min <= 1 {
        format!("{max} tile{}", if max == 1 { "" } else { "s" })
    } else {
        format!("{min}-{max} tiles")
    }
}

/// "ready", or "ready in 3 turns".
pub(super) fn ready_text(ready_in: u32) -> String {
    match ready_in {
        0 => "ready".to_string(),
        1 => "ready in 1 turn".to_string(),
        n => format!("ready in {n} turns"),
    }
}

/// The hover panel's line for one ranged attack of an enemy:
/// "spit (gland): 2-5 tiles, ready".
pub(super) fn ranged_info_text(r: &RangedInfo) -> String {
    format!("{}: {}, {}", r.label, range_text(r.min, r.max), ready_text(r.ready_in))
}

/// The "In range of you" lines for one visible enemy: `(text, wait)`.
/// With no wait the attack can hit you right now ("giant spider: web");
/// otherwise it is still recharging or loading and `wait` is drawn at
/// the right edge ("giant spider: web" ... "ready in 2"). Attacks that
/// are ready but out of range are left to the hover panel.
pub(super) fn threat_texts(name: &str, ranged: &[RangedInfo]) -> Vec<(String, Option<String>)> {
    ranged
        .iter()
        .filter_map(|r| {
            let wait = match r {
                r if r.can_hit_now => None,
                r if r.ready_in > 0 => Some(format!("ready in {}", r.ready_in)),
                _ => return None,
            };
            Some((format!("{name}: {}", r.label), wait))
        })
        .collect()
}

/// Every visible enemy's `threat_texts`, the ones that can hit you now
/// first.
pub(super) fn threat_entries(game: &Game) -> Vec<(String, Option<String>)> {
    let mut all: Vec<(String, Option<String>)> = game
        .restless_enemies()
        .into_iter()
        .filter_map(|id| game.actor(id))
        .flat_map(|a| threat_texts(a.name(), &game.enemy_ranged(a)))
        .collect();
    all.sort_by_key(|(_, wait)| wait.is_some());
    all
}

/// What the run header says about the stairs, longest wording first so
/// the sidebar can take the first that fits. Empty where there are no
/// stairs (the arena): a floor's stairs show themselves from the start.
pub(super) fn stairs_notes(state: Option<StairsState>, on_stairs: bool) -> Vec<String> {
    let s = |n: usize| if n == 1 { "" } else { "s" };
    match state {
        None => Vec::new(),
        Some(StairsState::Sealed(n)) => {
            vec![format!("Stairs sealed: {n} seal{} left", s(n)), format!("sealed: {n} left"), format!("sealed {n}")]
        }
        Some(StairsState::Boss) => vec!["Stairs shut: kill the boss".to_string(), "shut: boss".to_string()],
        Some(StairsState::Guardian) => {
            vec!["Stairs shut: kill the guardian".to_string(), "shut: guardian".to_string()]
        }
        Some(StairsState::Machine(what)) => vec![format!("Stairs shut: stop the {what}"), "shut: machine".to_string()],
        Some(StairsState::Open) if on_stairs => vec!["Stairs open: > descends".to_string(), "> descends".to_string()],
        Some(StairsState::Open) => vec!["Stairs open".to_string(), "open".to_string()],
    }
}

pub(super) fn stairs_color(state: Option<StairsState>) -> Color {
    match state {
        Some(StairsState::Open) => STAIRS_OPEN,
        _ => STAIRS_SEALED,
    }
}

/// The hover panel's line about the stairs tile itself.
pub(super) fn stairs_hover_text(state: Option<StairsState>) -> String {
    match state {
        Some(StairsState::Sealed(1)) => "Sealed: 1 seal left".to_string(),
        Some(StairsState::Sealed(n)) => format!("Sealed: {n} seals left"),
        Some(StairsState::Boss) => "Shut until the boss is dead".to_string(),
        Some(StairsState::Guardian) => "Shut until the unfinished guardian is dead".to_string(),
        Some(StairsState::Machine(what)) => format!("Shut while the {what} runs"),
        _ => "Open: stand here and press >".to_string(),
    }
}

/// `role_text` for a creature, after the pack it belongs to if it is one
/// of a swarm guardian: "Grishak's pack. Guardian: carries a seal".
pub(in crate::ui) fn role_line(a: &Actor) -> Option<String> {
    let text = role_text(a.role, a.body.has_seal());
    match (text, a.pack) {
        (Some(text), Some(pack)) => Some(format!("{pack}. {text}")),
        (text, pack) => text.or(pack).map(str::to_string),
    }
}

/// A plain marker for the floor's special creatures; None for the rest.
pub(super) fn role_text(role: Option<Role>, has_seal: bool) -> Option<&'static str> {
    match (role, has_seal) {
        (Some(Role::Guardian), true) => Some("Guardian: carries a seal"),
        (Some(Role::Guardian), false) => Some("Guardian: its seal is gone"),
        (_, true) => Some("Carries a seal"),
        (Some(Role::FloorBoss), false) => Some("Boss: the stairs open when it dies"),
        (Some(Role::Loner), false) => Some("Loner: hunts alone"),
        (Some(Role::Guard), false) => Some("Guard: watches over a vault"),
        (Some(Role::Prisoner), false) => Some("Prisoner"),
        _ => None,
    }
}

/// "Mutated: +1 rat head, wolf jaws, +2 more" from a creature's changes
/// (biggest first), naming at most `max`; None if it is unmutated.
pub(in crate::ui) fn changes_text(changes: &[String], max: usize) -> Option<String> {
    if changes.is_empty() {
        return None;
    }
    let shown = changes.len().min(max.max(1));
    let mut list = changes[..shown].join(", ");
    if changes.len() > shown {
        list.push_str(&format!(", +{} more", changes.len() - shown));
    }
    Some(format!("Mutated: {list}"))
}

/// Keep at most `max` of some wrapped lines, ending the last one kept
/// with ".." if any were dropped.
pub(super) fn cap_rows(mut lines: Vec<String>, max: usize) -> Vec<String> {
    if lines.len() > max {
        lines.truncate(max);
        if let Some(last) = lines.last_mut() {
            last.push_str("..");
        }
    }
    lines
}

/// The hover panel's lines on what kind of creature this is: the guardian or
/// loner marker, then what mutation changed.
pub(super) fn kind_lines(a: &Actor, width: f32) -> Vec<Line> {
    let mut out = Vec::new();
    // Tier 3 batch: a disguise hides what kind of creature it really is.
    if a.disguised() {
        return out;
    }
    if let Some(text) = role_line(a) {
        out.extend(wrapped_lines(&text, width, STAIRS_SEALED, 2));
    }
    if let Some(text) = changes_text(&a.changes, MAX_CHANGES) {
        out.extend(wrapped_lines(&text, width, ITEM_COLOR, MAX_CHANGE_ROWS));
    }
    out
}

/// The name parts of this creature's own species start with ("rat" for a
/// "two-headed rat"), so "rat head" can be shortened to "head".
pub(super) fn species_name(a: &Actor) -> &'static str {
    a.species.map_or(a.name(), |s| s.name())
}

/// "Carries arrow x5, knife" for the gear in an enemy's pack; None when
/// the pack is empty.
pub(super) fn carries_text(labels: &[String]) -> Option<String> {
    (!labels.is_empty()).then(|| labels.join(", "))
}

/// An enemy's ranged attacks and its mind for the hover panel.
pub(super) fn enemy_mind_lines(game: &Game, a: &Actor, width: f32) -> Vec<Line> {
    let mut out = Vec::new();
    for r in game.enemy_ranged(a) {
        let color = if r.can_hit_now { ENEMY_COLOR } else { DIM_TEXT };
        out.extend(wrapped_lines(&format!("At range: {}", ranged_info_text(&r)), width, color, usize::MAX));
    }
    if a.rules.statue {
        // Workshop.
        out.extend(wrapped_lines(
            &format!("Stands still as a statue. Wakes if you come within {WAKE_REACH} tiles, or at a hit."),
            width,
            WARN_COLOR,
            usize::MAX,
        ));
        return out;
    }
    if a.in_chains() {
        // Prison.
        let left = crate::game::turns_text(a.rules.chains);
        let text =
            format!("In chains, and no danger to you. Walk into it for {left} to break them: then it is your ally.");
        out.extend(wrapped_lines(&text, width, super::super::world::ALLY_COLOR, usize::MAX));
        return out;
    }
    if a.is_calm() {
        // Paradise.
        let text = "Calm. Hurt one of its room or take their treasure, and all of them come for you.";
        out.extend(wrapped_lines(text, width, TEXT_COLOR, usize::MAX));
        return out;
    }
    if game.is_maze_hunter(a) {
        let text = "Hunts you, and always knows where you are.";
        out.extend(wrapped_lines(text, width, WARN_COLOR, usize::MAX));
    }
    if a.rules.alarmed > 0 {
        let by = match game.theme {
            crate::theme::Theme::Paradise => "Its peace is broken",
            crate::theme::Theme::Prison => "It saw you at the chains",
            _ => "Called by the hive",
        };
        out.push(Line::new(format!("{by}: it comes for you."), WARN_COLOR));
    }
    let (tier, temper) = game.shown_mind(a); // tier 3 batch: a disguise's fake mind
    out.extend(wrapped_lines(&mind_text(tier, temper), width, TEXT_COLOR, usize::MAX));
    out
}

/// Your held weapons, worn armour and ranged options. Empty if there are
/// none (the heading then says "Gear: none").
pub(super) fn gear_lines(game: &Game, width: f32) -> Vec<Line> {
    let body = &game.player().body;
    let mut out = Vec::new();
    for (g, hands) in held(body) {
        out.push(
            Line::new(g.gear.label(), super::super::item_ui::gear_color(&g.gear))
                .indented(1)
                .with_right(hands, DIM_TEXT),
        );
        out.extend(gear_warning_lines(&g.gear, width));
    }
    for (g, part) in worn(body) {
        out.push(
            Line::new(g.label(), super::super::item_ui::gear_color(g))
                .indented(1)
                .with_right(format!("on {}", part.name()), DIM_TEXT),
        );
        out.extend(gear_warning_lines(g, width));
    }
    // Carried potions and organs (consumables), each in its own colour.
    for (c, name) in game.consumables.iter().zip(super::super::consumable_ui::pack_names(game)) {
        let color = super::super::consumable_ui::consumable_color(game, c);
        out.push(Line::new(name, color).indented(1).with_right(super::super::consumable_ui::kind_word(c), DIM_TEXT));
    }
    let shots: Vec<(String, Color)> = game.shot_options().into_iter().map(|o| (o.label, TEXT_COLOR)).collect();
    if !shots.is_empty() {
        out.push(Line::new("Ranged (T):", DIM_TEXT).indented(1));
        out.extend(wrap_items(&shots, width, 2));
    }
    out
}

/// A known item's curse and downsides, under its name in a list
/// ("Downsides: Clumsy (-2 accuracy)"; each name has a tooltip).
pub(super) fn gear_warning_lines(g: &Gear, width: f32) -> Vec<Line> {
    match super::super::item_ui::warning_text(g) {
        Some(text) => wrapped_lines(&text, width - 2.0 * INDENT, ENEMY_COLOR, 3).map(|l| l.indented(2)).collect(),
        None => Vec::new(),
    }
}

/// "club (hand 1)" for each grip of an enemy, "helmet (head)" for each
/// armour, with the species dropped from part names, then what it
/// carries in its pack (ammo, spares).
pub(super) fn enemy_gear_lines(a: &Actor) -> Vec<Line> {
    let b = &a.body;
    let mut out = Vec::new();
    let held: Vec<String> = held(b)
        .into_iter()
        .map(|(g, hands)| format!("{} ({})", g.gear.label(), hands.replace(&format!("{} ", species_name(a)), "")))
        .collect();
    if !held.is_empty() {
        out.push(Line::segs(vec![("Holds ".into(), DIM_TEXT), (held.join(", "), GEAR_COLOR)]));
    }
    let worn: Vec<String> = worn(b)
        .into_iter()
        .map(|(g, p)| format!("{} ({})", g.label(), short_part_name(p.name(), species_name(a))))
        .collect();
    if !worn.is_empty() {
        out.push(Line::segs(vec![("Wears ".into(), DIM_TEXT), (worn.join(", "), GEAR_COLOR)]));
    }
    let pack: Vec<String> = a.mind.pack.iter().map(|g| g.label()).collect();
    if let Some(text) = carries_text(&pack) {
        out.push(Line::segs(vec![("Carries ".into(), DIM_TEXT), (text, GEAR_COLOR)]));
    }
    out
}

/// Your best ranged chance at `target`, with what makes it; or the first
/// reason none can be made. None if you have no ranged attacks.
pub(super) fn ranged_chance(game: &Game, target: u32) -> Option<Result<(i32, String), String>> {
    let options = game.shot_options();
    let mut why = None;
    let mut best: Option<(i32, String)> = None;
    for o in &options {
        match game.shot_chance(&o.attack, target) {
            Ok(c) if best.as_ref().is_none_or(|b| c > b.0) => best = Some((c, o.label.clone())),
            Ok(_) => {}
            Err(e) => {
                why.get_or_insert(e);
            }
        }
    }
    match (best, why) {
        (Some(b), _) => Some(Ok(b)),
        (None, Some(e)) => Some(Err(e)),
        (None, None) => None,
    }
}

/// What is going on with a creature right now, as the hover panel tells
/// it, for the close-up: ranged attacks, reactive extras, statuses, grabs,
/// movement and the hit chances both ways.
pub(in crate::ui) fn state_texts(game: &Game, a: &Actor) -> Vec<(String, Color)> {
    let me = game.player();
    let shown = a.shown_actor();
    let mut out: Vec<(String, Color)> = game
        .enemy_ranged(a)
        .iter()
        .map(|r| (format!("At range: {}", ranged_info_text(r)), if r.can_hit_now { ENEMY_COLOR } else { DIM_TEXT }))
        .collect();
    let now = [
        shown.reactive_statuses(),
        a.d3_lines(),
        game.natural_rule_lines(a),
        game.celestial_lines(a),
        game.grab_lines(a),
        game.motion_status(a),
        game.gimmick_lines(a),
    ];
    out.extend(now.into_iter().flatten().map(|s| (s, WARN_COLOR)));
    out.extend(
        game.status_lines(a)
            .into_iter()
            .map(|s| (s.text, super::super::consumable_ui::status_color(s.harmful, WARN_COLOR))),
    );
    let chances = [("You hit it", best_chance(game, me, &shown)), ("It hits you", best_chance(game, &shown, me))];
    let chances: Vec<String> =
        chances.into_iter().filter_map(|(who, c)| c.map(|(c, how)| format!("{who}: {c}% ({how})."))).collect();
    if !chances.is_empty() {
        out.push((chances.join(" "), TEXT_COLOR));
    }
    out
}

/// What a vault's prize, a shrine's altar or a graft room's table on a tile
/// offers.
pub(super) fn special_lines(game: &Game, pos: (i32, i32), width: f32) -> Vec<Line> {
    let mut out = Vec::new();
    match game.known_prize_at(pos) {
        Some((_, Prize::Gear(g))) => {
            out.push(
                Line::new(format!("Prize: {}", g.label()), super::super::item_ui::gear_color(g))
                    .with_right(g.def.kind_name(), DIM_TEXT),
            );
            for text in g.roll_lines() {
                out.extend(wrapped_lines(&text, width - INDENT, TEXT_COLOR, 3).map(|l| l.indented(1)));
            }
        }
        Some((_, Prize::Part(p))) => {
            out.push(
                Line::segs(vec![("Prize: ".into(), ITEM_COLOR), (p.name().into(), part_color(p, ITEM_COLOR))])
                    .with_right(p.category().name(), DIM_TEXT),
            );
            let stats: Vec<String> = p.stats().iter().map(|s| format!("{} {}", s.label, s.value)).collect();
            out.extend(wrapped_lines(&stats.join(", "), width - INDENT, TEXT_COLOR, 4).map(|l| l.indented(1)));
        }
        None => {}
    }
    if !out.is_empty() {
        out.push(Line::new("Take one, the others crumble. V: compare", DIM_TEXT));
    }
    match game.altar_at(pos) {
        Some(Some(gift)) => {
            out.extend(wrapped_lines(&format!("Gift: {}", gift.text()), width, HIGHLIGHT, 4));
            out.extend(wrapped_lines("Stand here and press Enter to give a part for it.", width, DIM_TEXT, 2));
        }
        Some(None) => out.push(Line::new("Spent.", DIM_TEXT)),
        None => {}
    }
    match game.table_at(pos) {
        Some(true) => {
            out.extend(wrapped_lines(
                "One operation: a careful graft, a guided evolve or a new type for a slot.",
                width,
                HIGHLIGHT,
                4,
            ));
            out.extend(wrapped_lines("Stand here and press Enter to see all three.", width, DIM_TEXT, 2));
        }
        Some(false) => out.push(Line::new("Used up.", DIM_TEXT)),
        None => {}
    }
    out
}

/// The Sergeant as he waits: who he is and how to speak to him.
fn at_ease_lines(a: &Actor, away: i32) -> Vec<Line> {
    let name = vec![(format!("{} ", a.glyph()), super::super::world::ALLY_COLOR), (a.name().to_string(), TEXT_COLOR)];
    let how = Line::new("Walk into him to talk.", super::super::world::ALLY_COLOR);
    vec![Line::segs(name).with_right(format!("{away} away"), DIM_TEXT), how]
}

/// "hand 3/5" for a part named "ape hand" on an ape, whose heading already
/// says ape: the name in its element's colour, if it has one.
pub(super) fn part_health(p: &Part, species: &str) -> Vec<(String, Color)> {
    let health = hp_color(p.hp, p.max_hp());
    let name = format!("{} ", short_part_name(p.name(), species));
    vec![(name, part_color(p, health)), (hp_text(p.hp, p.max_hp()), health)]
}

/// Everything about the hovered tile, most important first.
pub(super) fn hover_lines(game: &Game, hover: Option<(i32, i32)>, width: f32) -> Vec<Line> {
    let mut out = Vec::new();
    let Some(pos) = hover else { return out };
    // Only what the player knows: nothing about a tile never seen, and
    // creatures only where the player can see right now (their own eyes
    // or the stairs' view).
    let in_view = game.in_view(pos);
    if !in_view && !game.has_explored(pos) {
        out.push(Line::new("Unexplored.", DIM_TEXT));
        return out;
    }
    let me = game.player();
    let away = distance(me.pos, pos);
    match game.seen_actor_at(pos) {
        Some(a) if a.is_player() => {
            out.push(Line::new("You.", PLAYER_COLOR));
            out.extend(warn_lines(game.stealth_status_lines())); // player stealth: dug in, disguised
        }
        Some(a) if a.at_ease() => out.extend(at_ease_lines(a, away)),
        Some(a) => {
            // Tier 3 batch: a disguised rakshasa shows its fake body.
            let b = a.shown_body();
            // Glyph in its threat colour, then the name and a threat word:
            // several species share a glyph (cat and crab are both 'c').
            let threat = game.shown_threat(a);
            let tc =
                if a.allied() { super::super::world::ALLY_COLOR } else { super::super::world::threat_color(threat) };
            out.push(
                Line::segs(vec![
                    (format!("{} ", a.glyph()), tc),
                    (a.name().to_string(), TEXT_COLOR),
                    (format!(" ({})", super::super::world::threat_word(threat)), tc),
                ])
                .with_right(format!("{} pts", fmt_points(a.shown_points())), TEXT_COLOR),
            );
            out.push(
                Line::new(
                    format!("Spd {}  Eva {}  Size {}", game.actor_speed(a), b.evasion(), b.size_class()),
                    TEXT_COLOR,
                )
                .with_right(format!("{away} away"), DIM_TEXT),
            );
            if a.allied() {
                out.push(Line::new("Your ally. Bump to swap places.", super::super::world::ALLY_COLOR));
            }
            if a.rules.watcher {
                out.push(Line::new("It only watches, and runs from you.", DIM_TEXT));
            }
            // Guardian or loner, and what mutation changed.
            out.extend(kind_lines(a, width));
            // What it can do to you from a distance, and how it thinks.
            out.extend(enemy_mind_lines(game, a, width));
            // Tier 3 batch: what a disguise shows (fake body, no gear).
            let shown = a.shown_actor();
            // Reactive extras that are on right now (group B).
            out.extend(warn_lines(shown.reactive_statuses()));
            out.extend(warn_lines(a.d3_lines()));
            out.extend(warn_lines(game.natural_rule_lines(a))); // creature batch 2
            out.extend(warn_lines(game.celestial_lines(a)));
            out.extend(warn_lines(game.tier3_hover_lines(a))); // tier 3 batch
            out.extend(status_lines(game, a));
            out.extend(element_lines(b, width));
            // creature batch 2 (rulesa): held, holding, swallowed.
            out.extend(warn_lines(game.grab_lines(a)));
            out.push(chance_line("You hit it: ", best_chance(game, me, &shown), true, "You have no attacks."));
            out.push(chance_line("It hits you: ", best_chance(game, &shown, me), false, "It has no attacks."));
            match ranged_chance(game, a.id) {
                Some(Ok(c)) => out.push(chance_line("Ranged: ", Some(c), true, "")),
                Some(Err(why)) => out.push(Line::segs(vec![("Ranged: ".into(), DIM_TEXT), (why, DIM_TEXT)])),
                None => {}
            }
            out.extend(warn_lines(game.motion_status(a)));
            out.extend(warn_lines(game.gimmick_lines(a)));
            out.extend(enemy_gear_lines(&shown));
            let parts: Vec<_> =
                parts_in_order(b).into_iter().map(|(p, _)| part_health(p, species_name(&shown))).collect();
            out.extend(wrap_pieces(parts, width, 1));
        }
        None => {
            let t = game.known_tile(pos);
            // Out of view, what follows is what the player remembers.
            let note = if in_view { format!("{away} away") } else { format!("{away} away, not in view") };
            // Plain floor goes by its room's name where that says more.
            let name =
                game.known_special_at(pos).map(|s| s.kind.name()).filter(|_| t == Tile::Floor).unwrap_or(t.name());
            out.push(Line::new(name, TEXT_COLOR).with_right(note, DIM_TEXT));
            out.extend(special_lines(game, pos, width));
            if t == Tile::Stairs {
                let state = game.stairs_state();
                out.push(Line::new(stairs_hover_text(state), stairs_color(state)));
            }
            if let Some(e) = game.floor_element(pos) {
                out.push(Line::new(format!("A room of {}", e.name()), super::super::element_color(e)));
            }
            if let Some(note) = game.crossing_note(pos) {
                out.extend(wrapped_lines(&note, width, DIM_TEXT, 3));
            }
        }
    }
    if let Some((turns, here)) = game.star_over(pos) {
        let whom = if here { "A star falls here" } else { "A star falls next to here" };
        out.push(Line::new(format!("{whom} in {}", crate::game::turns_text(turns)), ENEMY_COLOR));
    }
    if let Some((blow, _)) = game.blow_marks().filter(|(_, tiles)| tiles.contains(&pos)) {
        out.push(Line::new(blow.warning(), ENEMY_COLOR));
    }
    if game.shelled_tiles().contains(&pos) {
        out.push(Line::new(crate::game::bombardment::SHELLING_WARNING, ENEMY_COLOR));
    }
    if game.trial_marks().contains(&pos) {
        out.push(Line::new(game.trial_warning(), ENEMY_COLOR));
    }
    // What lies there: as it is now in view, as last seen out of view.
    let mulch: u32 = game.known_mulch().into_iter().filter(|(p, _)| *p == pos).map(|(_, n)| n).sum();
    if mulch > 0 {
        out.push(Line::new(format!("Mulch pile: {mulch} (walk over to gather)"), MULCH_COLOR));
    }
    let gear: Vec<&Gear> = game.known_gear().into_iter().filter(|(p, _)| *p == pos).map(|(_, g)| g).collect();
    // Creature batch 2: a mimic shows as one more piece of gear, its name
    // slightly wrong.
    let fake = if in_view { game.fake_gear_at(pos) } else { None };
    if !gear.is_empty() || fake.is_some() {
        out.push(Line::new(format!("Gear here ({}):", gear.len() + fake.is_some() as usize), GEAR_COLOR));
        if let Some((name, kind)) = fake {
            out.push(Line::new(name, TEXT_COLOR).indented(1).with_right(kind, DIM_TEXT));
        }
        let shown = gear.len().min(MAX_FLOOR_ITEMS);
        for g in &gear[..shown] {
            out.push(
                Line::new(g.label(), super::super::item_ui::gear_color(g))
                    .indented(1)
                    .with_right(g.def.kind_name(), DIM_TEXT),
            );
            out.extend(gear_warning_lines(g, width));
            if let Some(note) = g.junk_note() {
                out.extend(wrapped_lines(&note, width - 2.0 * INDENT, DIM_TEXT, 8).map(|l| l.indented(2)));
            }
        }
        if gear.len() > shown {
            out.push(Line::new(format!("+{} more", gear.len() - shown), DIM_TEXT).indented(1));
        }
    }
    // Consumables: each stack's name in its colour, then its one
    // description line ("Effect unknown." until learned).
    let consumables: Vec<&Consumable> =
        game.known_consumables().into_iter().filter(|(p, _)| *p == pos).map(|(_, c)| c).collect();
    if !consumables.is_empty() {
        out.push(Line::new(format!("Potions and organs here ({}):", consumables.len()), TEXT_COLOR));
        let entries = super::super::consumable_ui::hover_entries(game, &consumables);
        let shown = entries.len().min(MAX_FLOOR_ITEMS);
        for (c, (name, describe)) in consumables.iter().zip(&entries).take(shown) {
            out.push(Line::new(name.clone(), super::super::consumable_ui::consumable_color(game, c)).indented(1));
            out.extend(wrapped_lines(describe, width - 2.0 * INDENT, DIM_TEXT, 2).map(|l| l.indented(2)));
        }
        if entries.len() > shown {
            out.push(Line::new(format!("+{} more", entries.len() - shown), DIM_TEXT).indented(1));
        }
    }
    // Paradise: only of what the player knows is there.
    let known = mulch > 0 || !gear.is_empty() || !consumables.is_empty();
    if let Some(warning) = game.treasure_warning(pos).filter(|_| known) {
        out.extend(wrapped_lines(warning, width, WARN_COLOR, usize::MAX));
    }
    let items: Vec<&Part> = game.known_parts().into_iter().filter(|(p, _)| *p == pos).map(|(_, part)| part).collect();
    if !items.is_empty() {
        out.push(Line::new(format!("Loose parts here ({}):", items.len()), ITEM_COLOR));
        let shown = items.len().min(MAX_FLOOR_ITEMS);
        for p in &items[..shown] {
            out.push(
                Line::new(p.name(), part_color(p, TEXT_COLOR))
                    .indented(1)
                    .with_right(hp_text(p.hp, p.max_hp()), hp_color(p.hp, p.max_hp())),
            );
        }
        if items.len() > shown {
            out.push(Line::new(format!("+{} more", items.len() - shown), DIM_TEXT).indented(1));
        }
        // Creature batch 2: bone-knit parts crawling back.
        let notes = if in_view { game.crawling_part_notes(pos) } else { Vec::new() };
        out.extend(notes.into_iter().map(|s| Line::new(s, WARN_COLOR).indented(1)));
    }
    out
}
