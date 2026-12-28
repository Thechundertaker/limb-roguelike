//! What the pictures show of the run itself: a floor, and each of its floors
//! very small. The maps are dug again in the look they had, not saved.

use super::canvas::{COLS, ROWS};
use crate::game::{Game, Species};
use crate::map::{Map, Tile};
use crate::mapgen;
use crate::rng::Rng;
use crate::theme::Theme;

/// Cells of a floor drawn small, and the most of them that fit on a screen.
pub const SMALL: (i32, i32) = (8, 5);
pub const SMALL_MOST: usize = (COLS / SMALL.0 * (ROWS / SMALL.1)) as usize;

/// A tile of a floor, shrunk to a letter.
pub type Mark = (i32, i32, char);

pub struct Sketch {
    /// One floor as large as the picture.
    pub plan: Vec<Mark>,
    /// Places on it for lamps and for creatures.
    pub lamps: Vec<(i32, i32)>,
    pub creatures: Vec<(i32, i32)>,
    /// The run's floors, each `SMALL`.
    pub floors: Vec<Vec<Mark>>,
    /// Every letter a creature can have.
    pub letters: Vec<char>,
}

/// Shrink a map to `w` by `h` letters: rock with floor beside it is a wall.
fn shrink(map: &Map, (w, h): (i32, i32)) -> Vec<Mark> {
    let open = |x: i32, y: i32| {
        let across = x * map.width / w..((x + 1) * map.width / w).max(x * map.width / w + 1);
        let down = y * map.height / h..((y + 1) * map.height / h).max(y * map.height / h + 1);
        let tiles = down.flat_map(|v| across.clone().map(move |u| (u, v)));
        (0..w).contains(&x) && (0..h).contains(&y) && tiles.into_iter().any(|(u, v)| map.is_walkable(u, v))
    };
    let mut out = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let beside = || (-1..=1).any(|dy| (-1..=1).any(|dx| open(x + dx, y + dy)));
            if open(x, y) {
                out.push((x, y, Tile::Floor.glyph()));
            } else if beside() {
                out.push((x, y, Tile::Wall.glyph()));
            }
        }
    }
    out
}

impl Sketch {
    pub fn of(game: &Game) -> Sketch {
        let themes: Vec<Theme> = game.themes_taken.iter().map(|(_, theme)| *theme).collect();
        Sketch::new(game.seed, &themes)
    }

    pub fn new(seed: u64, themes: &[Theme]) -> Sketch {
        let mut rng = Rng::new(seed);
        // A boss's arena is dug for its boss, so it isn't among them.
        let mut themes: Vec<Theme> = themes.iter().copied().filter(|t| *t != Theme::Colosseum).collect();
        if themes.is_empty() {
            themes.push(Theme::Halls);
        }
        let last = themes.len().saturating_sub(SMALL_MOST);
        let floors = themes[last..].iter().map(|t| shrink(&mapgen::generate(*t, &mut rng).map, SMALL)).collect();
        let plan = shrink(&mapgen::generate(Theme::Halls, &mut rng).map, (COLS, ROWS));
        let mut open: Vec<(i32, i32)> =
            plan.iter().filter(|m| m.2 == Tile::Floor.glyph()).map(|m| (m.0, m.1)).collect();
        let mut pick = |n: usize| -> Vec<(i32, i32)> {
            (0..n.min(open.len())).map(|_| open.swap_remove(rng.index(open.len()))).collect()
        };
        let (lamps, creatures) = (pick(26), pick(22));
        let mut letters: Vec<char> = Species::ALL.iter().map(|s| s.glyph()).collect();
        letters.sort_unstable();
        letters.dedup();
        Sketch { plan, lamps, creatures, floors, letters }
    }
}
