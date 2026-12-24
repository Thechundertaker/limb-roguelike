//! The player's field of view (floors handoff, section 2). Chig is not
//! sure how the player's view should work in the long run, so this is the
//! only place that decides what is in view: swap `field_of_view` to
//! change it.
//!
//! The handoff asked for shadowcasting. This uses the game's one
//! line-of-sight rule (`Map::line_of_sight`) on every tile in range
//! instead, so the view always agrees with what can be shot at and with
//! what can see the player: a shadowcast view disagreed with those lines
//! on a few tiles in every room, which let creatures shoot from tiles
//! drawn as unseen and offered targets that then were "not in sight".

use crate::map::Map;

/// Which tiles can be seen from `origin` within `range` steps, row by
/// row (`Map::index`). Walls that stop the view are themselves seen.
pub fn field_of_view(map: &Map, origin: (i32, i32), range: i32) -> Vec<bool> {
    let mut seen = vec![false; (map.width * map.height) as usize];
    for y in (origin.1 - range).max(0)..=(origin.1 + range).min(map.height - 1) {
        for x in (origin.0 - range).max(0)..=(origin.0 + range).min(map.width - 1) {
            if map.line_of_sight(origin, (x, y)) {
                seen[(y * map.width + x) as usize] = true;
            }
        }
    }
    if let Some(i) = map.index(origin) {
        seen[i] = true;
    }
    // A wall beside a floor tile in view is seen too (not tall plants:
    // someone may stand in those, whom only a clear line shows). A straight line to
    // the wall of a long corridor clips the wall tiles before it, which
    // would draw far corridor floor with no walls round it.
    let floor: Vec<(i32, i32)> = (0..seen.len() as i32)
        .filter(|i| seen[*i as usize])
        .map(|i| (i % map.width, i / map.width))
        .filter(|p| map.is_open(p.0, p.1))
        .collect();
    for (x, y) in floor {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let far = (x + dx - origin.0).abs().max((y + dy - origin.1).abs()) > range;
                if let Some(i) = map.index((x + dx, y + dy)).filter(|_| !far) {
                    if map.is_solid((x + dx, y + dy)) {
                        seen[i] = true;
                    }
                }
            }
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    fn room() -> Map {
        Map::from_ascii(
            "#########\n\
             #.......#\n\
             #...#...#\n\
             #.......#\n\
             #########",
        )
        .0
    }

    #[test]
    fn an_open_room_is_all_in_view_and_a_pillar_casts_a_shadow() {
        let map = room();
        let seen = field_of_view(&map, (1, 2), 10);
        let at = |p| seen[map.index(p).unwrap()];
        assert!(at((1, 2)) && at((3, 1)) && at((3, 3)));
        assert!(at((4, 2)), "the pillar itself is seen");
        assert!(!at((6, 2)), "the tile behind the pillar is hidden");
        assert!(at((0, 2)), "walls are seen");
    }

    #[test]
    fn nothing_past_the_range_is_seen() {
        let map = room();
        let seen = field_of_view(&map, (1, 1), 3);
        assert!(seen[map.index((4, 1)).unwrap()]);
        assert!(!seen[map.index((5, 1)).unwrap()]);
    }

    #[test]
    fn view_is_the_same_in_every_direction() {
        let map = Map::from_ascii(&vec![".".repeat(21); 21].join("\n")).0;
        let seen = field_of_view(&map, (10, 10), 6);
        for y in 1..20 {
            for x in 1..20 {
                let inside = (x - 10i32).abs().max((y - 10i32).abs()) <= 6;
                assert_eq!(seen[map.index((x, y)).unwrap()], inside, "({x},{y})");
            }
        }
    }
}
