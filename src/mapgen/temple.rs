//! Temple: square halls with two rows of pillars down the long side and an
//! altar block at one end.

use super::terrain::*;
use super::*;

/// Sides of a room's box: wide enough for two rows and an aisle. GUESS.
pub const TEMPLE_SIDES: (i32, i32) = (8, 20);
/// Steps from one pillar to the next along a row, and floor kept between
/// the row's ends and the walls. GUESS.
const PILLAR_STEP: i32 = 3;
const PILLAR_MARGIN: i32 = 2;
/// The rows stand this part of the hall's width from its long walls, which
/// leaves the middle half as an aisle. GUESS.
const ROW_PART: i32 = 4;
/// The least and most tiles across an altar. It is one tile more than the
/// most where only that puts it in the middle of the hall. GUESS.
pub const ALTAR_WIDTH: (i32, i32) = (2, 4);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = room_clusters(rng, TEMPLE_SIDES, Outlines::Rect, false);
    let plain = plain_tiles(&lay);
    let mut altars = 0;
    for r in 0..lay.rooms.len() {
        let hall = Hall::of(&lay.rooms[r]);
        altars += add_altar(&mut lay, rng, r, &hall, &plain) as usize;
        add_pillars_down(&mut lay, r, &hall, &plain);
    }
    // A Temple shows what it is: half its halls or more have their altar.
    (altars * 2 >= lay.rooms.len()).then_some(lay)
}

/// A room seen along its long side: `u` runs down it, `v` across.
struct Hall {
    corner: (i32, i32),
    across: bool,
    long: i32,
    wide: i32,
}

impl Hall {
    fn of(r: &Room) -> Hall {
        let across = r.w >= r.h;
        let (long, wide) = if across { (r.w, r.h) } else { (r.h, r.w) };
        Hall { corner: (r.x, r.y), across, long, wide }
    }

    fn at(&self, u: i32, v: i32) -> (i32, i32) {
        let (dx, dy) = if self.across { (u, v) } else { (v, u) };
        (self.corner.0 + dx, self.corner.1 + dy)
    }
}

/// An altar across the middle of one end of the hall, or of the other where
/// a door or the stairs are in the way. True if it fit.
fn add_altar(lay: &mut Layout, rng: &mut Rng, room: usize, hall: &Hall, plain: &[bool]) -> bool {
    let width = (hall.wide / 4).clamp(ALTAR_WIDTH.0, ALTAR_WIDTH.1);
    // As odd or even as the hall is wide, so that it is in the middle.
    let width = width + (hall.wide - width) % 2;
    let from = (hall.wide - width) / 2;
    let mut ends = [1, hall.long - 2];
    if rng.percent(50) {
        ends.reverse();
    }
    ends.into_iter().any(|u| {
        let row: Vec<(i32, i32)> = (from..from + width).map(|v| hall.at(u, v)).collect();
        add_solid_row(lay, room, plain, &row, Tile::HighAltar)
    })
}

/// Two rows of pillars down the hall, but for those that would stand in
/// someone's way (`add_solid`).
fn add_pillars_down(lay: &mut Layout, room: usize, hall: &Hall, plain: &[bool]) {
    let row = (hall.wide / ROW_PART).max(PILLAR_MARGIN);
    for u in evenly_along(hall.long, PILLAR_MARGIN, PILLAR_STEP) {
        for v in [row, hall.wide - 1 - row] {
            add_solid(lay, room, plain, hall.at(u, v), Tile::Wall);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::par_seeds;

    /// A room's box, tile by tile.
    fn box_tiles(r: &Room) -> impl Iterator<Item = (i32, i32)> + '_ {
        (r.y..r.y + r.h).flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y)))
    }

    #[test]
    fn halls_are_square_with_an_altar_in_the_middle_of_one_end() {
        par_seeds(0..100, |seed| {
            let lay = generate(Theme::Temple, &mut Rng::new(seed));
            assert!(lay.shapes.iter().all(|s| *s == Shape::Rect), "seed {seed}");
            let mut with = 0;
            for r in &lay.rooms {
                let altar: Vec<_> = box_tiles(r).filter(|t| lay.map.tile(t.0, t.1) == Tile::HighAltar).collect();
                if altar.is_empty() {
                    continue;
                }
                with += 1;
                let n = altar.len() as i32;
                assert!((ALTAR_WIDTH.0..=ALTAR_WIDTH.1 + 1).contains(&n), "seed {seed}: {n} wide");
                let hall = Hall::of(r);
                let from = (hall.wide - n) / 2;
                let end = |u: i32| (from..from + n).all(|v| altar.contains(&hall.at(u, v)));
                assert!(end(1) || end(hall.long - 2), "seed {seed}: {altar:?} in {:?}", (r.x, r.y, r.w, r.h));
                assert_eq!((hall.wide - n) % 2, 0, "seed {seed}: as far from one side as from the other");
            }
            assert!(with * 2 >= lay.rooms.len(), "seed {seed}: {with} altars in {} halls", lay.rooms.len());
        });
    }

    #[test]
    fn pillars_stand_in_two_rows_with_an_aisle_between_them() {
        let counts = par_seeds(0..100, |seed| {
            let lay = generate(Theme::Temple, &mut Rng::new(seed));
            let mut paired = 0;
            for r in &lay.rooms {
                let hall = Hall::of(r);
                let pillar = |u: i32, v: i32| {
                    let t = hall.at(u, v);
                    lay.map.tile(t.0, t.1) == Tile::Wall
                };
                let rows: Vec<i32> = (0..hall.wide).filter(|v| (0..hall.long).any(|u| pillar(u, *v))).collect();
                assert!(rows.len() <= 2, "seed {seed}: rows {rows:?}");
                if let [a, b] = rows[..] {
                    assert_eq!(a + b, hall.wide - 1, "seed {seed}: one mirrors the other");
                    assert!(b - a > 2, "seed {seed}: two can walk side by side between them");
                    paired += 1;
                }
            }
            (paired, lay.rooms.len())
        });
        let (paired, rooms) = counts.into_iter().fold((0, 0), |(a, b), (c, d)| (a + c, b + d));
        assert!(paired * 10 >= rooms * 9, "{paired} of {rooms} halls have both rows");
    }
}
