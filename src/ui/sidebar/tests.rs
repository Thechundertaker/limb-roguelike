use super::*;

fn info(label: &str, min: i32, max: i32, ready_in: u32, can_hit_now: bool) -> RangedInfo {
    RangedInfo { label: label.to_string(), min, max, ready_in, can_hit_now }
}

#[test]
fn mind_line_names_tier_and_temperament() {
    assert_eq!(mind_text(2, Temperament::Aggressive), "Tier 2 mind, aggressive: hunts you and other species on sight");
    assert!(mind_text(1, Temperament::Skittish).starts_with("Tier 1 mind, skittish: runs away"));
    assert!(mind_text(1, Temperament::Territorial).starts_with("Tier 1 mind, passive, territorial: "));
}

#[test]
fn the_lists_share_the_rows() {
    let wants = |hover| Rows { threats: 0, gear: 5, parts: 12, hover };
    // Room for it all, in a full-size window.
    assert_eq!(wants(3).share(20), wants(3));
    // The parts list gives way first, down to a few rows, then the
    // gear, so the hover panel shows as much as it can.
    assert_eq!(wants(3).share(14), Rows { threats: 0, gear: 5, parts: 6, hover: 3 });
    assert_eq!(wants(10).share(19), Rows { threats: 0, gear: 5, parts: 4, hover: 10 });
    assert_eq!(wants(30).share(19), Rows { threats: 0, gear: 1, parts: 4, hover: 14 });
    for free in 0..30 {
        for (threats, gear, parts, hover) in [(0, 0, 0, 1), (6, 9, 20, 25), (1, 1, 1, 9), (2, 0, 3, 14), (0, 8, 0, 0)] {
            let r = Rows { threats, gear, parts, hover }.share(free);
            assert!(r.threats + r.gear + r.parts + r.hover <= free, "{r:?} in {free}");
            assert!(r.gear <= gear && r.parts <= parts && r.hover <= hover, "{r:?} in {free}");
            assert!(r.hover >= hover.min(MIN_HOVER_ROWS).min(free - r.threats), "{r:?} in {free}");
        }
    }
}

/// A window of 640x480 leaves less room than the sections that don't shrink
/// take, with a few statuses and abilities.
#[test]
fn what_does_not_fit_is_left_out() {
    let block = |gap, lines: usize| {
        let lines = (0..lines).map(|n| Row::Line(Line::new(n.to_string(), TEXT_COLOR)));
        Block { gap, rows: std::iter::once(Row::Heading(Heading::new("heading"))).chain(lines).collect() }
    };
    let blocks = || vec![block(false, 3), block(true, 9), block(true, 1), block(true, 0)];
    let bottoms = |end| place(blocks(), end).iter().map(|(y, _)| *y).collect::<Vec<f32>>();
    // Each row below the one before it, a gap above each block but the first.
    let all = bottoms(1000.0);
    assert_eq!((all.len(), all[0]), (17, TOP + LINE_H));
    assert!(all.windows(2).all(|w| w[1] - w[0] >= LINE_H));
    assert_eq!(all[4] - all[3], LINE_H + GAP);
    let whole = all[16];
    assert_eq!(bottoms(whole).len(), 17, "just enough");
    for end in 0..whole as i32 {
        let fit = bottoms(end as f32);
        assert!(fit.iter().all(|y| *y <= end as f32), "{fit:?} in {end}");
        assert_eq!(fit[..], all[..fit.len()], "cut off at the end only");
        assert!(all[fit.len()] > end as f32, "no more than needed: {end}");
    }
}

#[test]
fn a_list_too_long_says_how_much_is_left_out() {
    let cut = |n: usize, budget| {
        let lines = (0..n).map(|i| Line::new(i.to_string(), TEXT_COLOR)).collect();
        let cut = cut_to(lines, budget, |n| Line::new(format!("{n} more"), DIM_TEXT));
        cut.into_iter().map(|l| l.segs[0].0.clone()).collect::<Vec<_>>()
    };
    assert_eq!(cut(3, 3), ["0", "1", "2"]);
    assert_eq!(cut(4, 3), ["0", "1", "2 more"]);
    assert_eq!(cut(4, 1), ["4 more"]);
    assert!(cut(4, 0).is_empty() && cut(0, 0).is_empty());
}

#[test]
fn healthy_parts_drop_off_the_list_first() {
    assert_eq!(shown_parts(&[0, 1, 2], 3), [0, 1, 2]);
    assert_eq!(shown_parts(&[0, 0, 1, 0, 2, 0], 4), [0, 2, 4]);
    assert_eq!(shown_parts(&[0, 0, 1, 0, 2, 0], 2), [4]);
    assert!(shown_parts(&[1, 1], 0).is_empty());
    let mut ids = crate::body::IdGen::default();
    let mut body = crate::body::human(&mut ids);
    let n = body.parts.len();
    assert_eq!(part_lines(&listed_parts(&body, false), n).len(), n);
    // The head has its bar, and the torso takes its place.
    let listed = listed_parts(&body, true);
    assert_eq!((listed.len(), listed[0].0.name(), listed[0].1), (n - 1, "human torso", 0));
    assert!(disabled_note(&body).is_empty());
    let foot = body.parts.iter().position(|p| p.name() == "human foot").unwrap();
    body.parts[foot].hp = -1;
    body.parts[foot].disabled = true;
    let lines = part_lines(&listed_parts(&body, false), 3);
    assert_eq!(lines.len(), 3);
    assert!(lines.iter().any(|l| l.segs[0].0 == "human foot" && l.segs[1].0 == " disabled"));
    assert_eq!(lines[2].segs[0].0, format!("... {} unhurt (Tab)", n - 2));
    assert_eq!(disabled_note(&body), ["1 disabled"]);
    assert_eq!(head_lines(&body)[0].right.as_ref().unwrap().0, "8/8");
}

#[test]
fn creatures_in_view_are_listed_nearest_first() {
    let mut g = crate::test_util::bare_arena(1, (3, 4));
    let text = |g: &Game| {
        in_view_lines(g)
            .iter()
            .map(|l| format!("{} | {}", l.segs.get(1).map_or("", |s| &s.0), l.right.as_ref().map_or("", |r| &r.0)))
            .collect::<Vec<_>>()
    };
    assert_eq!(text(&g), [" | "]);
    crate::test_util::spawn(&mut g, crate::game::Species::Ape, (7, 4));
    crate::test_util::spawn(&mut g, crate::game::Species::Rat, (4, 4));
    g.update_fov();
    assert_eq!(text(&g), ["rat | next to you", "ape | 4 away"]);
}

#[test]
fn range_drops_a_minimum_of_one() {
    assert_eq!(range_text(1, 5), "5 tiles");
    assert_eq!(range_text(2, 5), "2-5 tiles");
    assert_eq!(range_text(1, 1), "1 tile");
    assert_eq!(range_text(0, 3), "3 tiles");
}

#[test]
fn ready_counts_turns() {
    assert_eq!(ready_text(0), "ready");
    assert_eq!(ready_text(1), "ready in 1 turn");
    assert_eq!(ready_text(4), "ready in 4 turns");
}

#[test]
fn hover_line_for_a_ranged_attack() {
    assert_eq!(ranged_info_text(&info("spit (gland)", 2, 5, 0, true)), "spit (gland): 2-5 tiles, ready");
    assert_eq!(ranged_info_text(&info("web", 1, 4, 3, false)), "web: 4 tiles, ready in 3 turns");
}

#[test]
fn threats_list_hot_and_recharging_attacks_only() {
    let ranged = [
        info("web", 1, 4, 0, true),
        info("spit", 2, 5, 2, false),
        // Ready but out of range or out of sight: not listed.
        info("throw knife", 1, 3, 0, false),
    ];
    assert_eq!(
        threat_texts("giant spider", &ranged),
        vec![
            ("giant spider: web".to_string(), None),
            ("giant spider: spit".to_string(), Some("ready in 2".to_string()))
        ]
    );
    assert!(threat_texts("rat", &[]).is_empty());
}

#[test]
fn stairs_notes_say_sealed_or_open() {
    assert!(stairs_notes(None, false).is_empty(), "nothing until the stairs are seen");
    assert_eq!(stairs_notes(Some(StairsState::Sealed(2)), false)[0], "Stairs sealed: 2 seals left");
    assert_eq!(stairs_notes(Some(StairsState::Sealed(1)), true)[0], "Stairs sealed: 1 seal left");
    assert_eq!(stairs_notes(Some(StairsState::Open), false)[0], "Stairs open");
    assert_eq!(stairs_notes(Some(StairsState::Open), true)[0], "Stairs open: > descends");
    // Each list goes from the longest wording to the shortest.
    for notes in [stairs_notes(Some(StairsState::Sealed(3)), false), stairs_notes(Some(StairsState::Open), true)] {
        assert!(notes.windows(2).all(|w| w[0].len() > w[1].len()));
    }
    assert_eq!(stairs_hover_text(Some(StairsState::Sealed(1))), "Sealed: 1 seal left");
    assert_eq!(stairs_hover_text(Some(StairsState::Sealed(4))), "Sealed: 4 seals left");
    assert_eq!(stairs_hover_text(Some(StairsState::Open)), "Open: stand here and press >");
}

#[test]
fn guardian_and_loner_are_marked() {
    assert_eq!(role_text(Some(Role::Guardian), true), Some("Guardian: carries a seal"));
    assert_eq!(role_text(Some(Role::Guardian), false), Some("Guardian: its seal is gone"));
    assert_eq!(role_text(Some(Role::Loner), false), Some("Loner: hunts alone"));
    for role in [Some(Role::Low), Some(Role::Medium), Some(Role::Backfill), None] {
        assert_eq!(role_text(role, false), None);
    }
    // A seal is always worth saying, whoever carries it.
    assert_eq!(role_text(Some(Role::Low), true), Some("Carries a seal"));
}

#[test]
fn changes_are_listed_biggest_first_then_counted() {
    let c = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(changes_text(&[], 3), None);
    assert_eq!(changes_text(&c(&["+1 rat head"]), 3), Some("Mutated: +1 rat head".to_string()));
    assert_eq!(
        changes_text(&c(&["dragon torso, legs and wings", "+1 rat head", "wolf jaws", "tough hide", "claws"]), 3),
        Some("Mutated: dragon torso, legs and wings, +1 rat head, wolf jaws, +2 more".to_string())
    );
}

#[test]
fn capped_rows_end_with_dots() {
    let rows = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(cap_rows(rows(&["a", "b"]), 2), rows(&["a", "b"]));
    assert_eq!(cap_rows(rows(&["a", "b", "c"]), 2), rows(&["a", "b.."]));
}

#[test]
fn hover_tells_nothing_about_what_is_out_of_view() {
    let text =
        |lines: &[Line]| lines.iter().flat_map(|l| l.segs.iter().map(|(s, _)| s.clone())).collect::<Vec<_>>().join("|");
    let mut g = Game::new(5);
    // A creature out of view on a tile never seen: nothing at all.
    let hidden =
        g.actors.iter().find(|a| !a.is_player() && !g.has_explored(a.pos)).expect("a creature in the dark").pos;
    assert_eq!(text(&hover_lines(&g, Some(hidden), 300.0)), "Unexplored.");
    // The same tile once explored but still out of view: the tile,
    // not the creature standing on it.
    let i = g.map.index(hidden).unwrap();
    g.explored[i] = true;
    let t = text(&hover_lines(&g, Some(hidden), 300.0));
    assert_eq!(t, "Floor", "{t}");
}

/// Chig: nothing may suggest a fight with him.
#[test]
fn the_sergeant_is_only_someone_to_talk_to() {
    let mut g = Game::new(5);
    let me = g.player().pos;
    let at = crate::game::DIRECTIONS
        .iter()
        .map(|d| (me.0 + d.0, me.1 + d.1))
        .find(|t| g.map.is_walkable(t.0, t.1) && g.actor_at(*t).is_none())
        .expect("a free tile");
    let i = crate::test_util::spawn(&mut g, crate::game::Species::Ape, at);
    g.actors[i].rules.alien.at_ease = true;
    g.actors[i].label = Some("Sergeant");
    g.update_fov();
    let text = |lines: &[Line]| lines.iter().flat_map(|l| l.segs.iter().map(|(s, _)| s.clone())).collect::<String>();
    assert!(text(&hover_lines(&g, Some(at), 300.0)).ends_with("SergeantWalk into him to talk."));
    assert!(text(&in_view_lines(&g)).contains("Sergeant waiting"));
    assert!(threat_entries(&g).is_empty());
}

#[test]
fn carries_joins_pack_labels() {
    assert_eq!(carries_text(&[]), None);
    assert_eq!(carries_text(&["arrows (5)".to_string(), "knife".to_string()]), Some("arrows (5), knife".to_string()));
}

#[test]
fn words_wrap_at_the_width() {
    // One unit per character.
    let w = |s: &str| s.len() as f32;
    assert_eq!(wrap_words("one two three four", 9.0, w), vec!["one two", "three", "four"]);
    assert_eq!(wrap_words("short", 40.0, w), vec!["short"]);
    // A word too long for a line still gets one.
    assert_eq!(wrap_words("a extraordinarily b", 5.0, w), vec!["a", "extraordinarily", "b"]);
    assert!(wrap_words("", 5.0, w).is_empty());
}

#[test]
fn a_hovered_creatures_part_names_its_element_by_colour_and_keeps_its_health_colour() {
    use crate::body::{elemented, LimbPos, Part, RAT_HEAD};
    let mut head = Part::new(1, &RAT_HEAD, LimbPos::Upper);
    let health = hp_color(head.hp, head.max_hp());
    let hp = hp_text(head.hp, head.max_hp());
    assert_eq!(part_health(&head, "rat"), [("head ".to_string(), health), (hp.clone(), health)]);
    head.def = elemented(&RAT_HEAD, crate::element::Element::Fire);
    assert_eq!(part_health(&head, "rat"), [("head ".to_string(), FIRE_COLOR), (hp, health)]);
}
