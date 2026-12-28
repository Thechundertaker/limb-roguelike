//! The pictures of the last cutscene. Each is a function of the seconds since
//! its screen came up, and stands still in the end.

use macroquad::prelude::Color;

use super::canvas::{Canvas, COLS, ROWS};
use super::sketch::{Mark, Sketch, SMALL};
use crate::ui::PLAYER_COLOR;

const YOU: char = '@';
const DARK: Color = Color::new(0.22, 0.22, 0.26, 1.0);
const PALE: Color = Color::new(0.55, 0.55, 0.60, 1.0);
const WHITE: Color = Color::new(0.92, 0.92, 0.95, 1.0);
const GREY: Color = Color::new(0.62, 0.62, 0.62, 1.0);
const LAMP: Color = Color::new(1.0, 0.72, 0.30, 1.0);
const WARM: Color = Color::new(0.95, 0.45, 0.30, 1.0);
const BLOOD: Color = Color::new(0.85, 0.20, 0.20, 1.0);
const ALIEN: Color = Color::new(0.70, 0.55, 0.90, 1.0);
const GLASS: Color = Color::new(0.35, 0.60, 0.75, 1.0);
const SEA: Color = Color::new(0.25, 0.50, 0.90, 1.0);
const LAND: Color = Color::new(0.35, 0.70, 0.40, 1.0);
const SAND: Color = Color::new(0.75, 0.68, 0.48, 1.0);

/// The middle of the picture.
const MID: (i32, i32) = (COLS / 2, ROWS / 2);

pub fn draw(tier: u32, screen: usize, t: f32, run: &Sketch) -> Canvas {
    let mut c = Canvas::new();
    match (tier.clamp(1, 4), screen) {
        (tier, 0) => walk_into_the_core(&mut c, tier, t),
        (1, 1) => lamps_go_out(&mut c, t, run),
        (1, 2) => lamps_come_back(&mut c, t, run),
        (1, 3) => gallery(&mut c, t, run),
        (1, 4) => queue(&mut c, t),
        (1, _) => worlds_go_out(&mut c, t),
        (2, 1) => walls_lean(&mut c, t),
        (2, 2) => all_turns_grey(&mut c, t, run),
        (2, 3) => planet_turns_grey(&mut c, t),
        (2, 4) => ships_turn_grey(&mut c, t),
        (2, _) => sky_turns_grey(&mut c, t),
        (3, 1) => floors_fold(&mut c, t, run),
        (3, 2) => light_crosses(&mut c, t),
        (3, 3) => light_sinks(&mut c, t),
        (3, 4) => fleet_turns_away(&mut c, t),
        (3, _) => beach(&mut c, t),
        (_, 1) => walls_take_your_colour(&mut c, t, run),
        (_, 2) => every_floor(&mut c, t, run),
        (_, 3) => every_shape(&mut c, t, run),
        (_, 4) => one_point_among_stars(&mut c, t, run),
        (_, _) => cursor(&mut c, t),
    }
    c
}

// ---- Shared strokes ----

/// How far along something is that starts after `from` seconds and takes
/// `takes`, from 0 to 1.
fn along(t: f32, from: f32, takes: f32) -> f32 {
    ((t - from) / takes).clamp(0.0, 1.0)
}

/// A number from 0 to 1 that is always the same for the same `i`.
fn chance(i: usize) -> f32 {
    let mixed = (i as u32 + 1).wrapping_mul(2_654_435_761);
    ((mixed ^ (mixed >> 15)) % 1000) as f32 / 1000.0
}

fn between(a: i32, b: i32, share: f32) -> i32 {
    (a as f32 + (b - a) as f32 * share).round() as i32
}

/// How far two cells are apart. A cell is taller than it is wide.
fn off(a: (i32, i32), b: (i32, i32)) -> f32 {
    let (dx, dy) = ((a.0 - b.0) as f32, (a.1 - b.1) as f32 * 1.6);
    (dx * dx + dy * dy).sqrt()
}

/// The cells within `r` of a place.
fn disc(at: (i32, i32), r: f32) -> impl Iterator<Item = (i32, i32)> {
    let far = r.ceil() as i32;
    let cells = (-far..=far).flat_map(move |dy| (-far..=far).map(move |dx| (at.0 + dx, at.1 + dy)));
    cells.filter(move |p| off(*p, at) <= r)
}

fn stars(c: &mut Canvas, n: usize) {
    for i in 0..n {
        let (x, y) = ((chance(i * 2) * COLS as f32) as i32, (chance(i * 2 + 1) * ROWS as f32) as i32);
        c.put(x, y, if i % 5 == 0 { '+' } else { '.' }, if i % 3 == 0 { PALE } else { DARK });
    }
}

fn plan(c: &mut Canvas, run: &Sketch, color: Color) {
    for (x, y, ch) in &run.plan {
        c.put(*x, *y, *ch, color);
    }
}

/// A letter out of all there are, another one with each `beat`.
fn letter(run: &Sketch, i: usize, beat: usize) -> char {
    run.letters[(i * 7 + beat * 13) % run.letters.len()]
}

/// A round world, seen from far off.
fn planet(c: &mut Canvas, at: (i32, i32), r: f32) {
    for (x, y) in disc(at, r) {
        let land = chance(((x / 3) * 31 + (y / 2) * 17 + 400) as usize) > 0.6;
        let (ch, color) = if land { ('%', LAND) } else { ('~', SEA) };
        c.put(x, y, ch, color);
    }
}

/// The empire's worlds.
fn worlds() -> impl Iterator<Item = (i32, i32)> {
    (0..34).map(|i| {
        let (column, row) = (i % 9, i / 9);
        let (x, y) = (column * 8 + 4 + (chance(i as usize) * 5.0) as i32, row * 5 + 2);
        (x, y + (chance(i as usize + 50) * 3.0) as i32)
    })
}

/// The empire's map: its worlds, with thin lines between neighbours.
fn empire(c: &mut Canvas) {
    let all: Vec<(i32, i32)> = worlds().collect();
    for (a, b) in all.iter().zip(all.iter().skip(1)).filter(|(a, b)| a.0 < b.0) {
        for x in a.0 + 1..b.0 {
            c.put(x, between(a.1, b.1, (x - a.0) as f32 / (b.0 - a.0) as f32), '.', DARK);
        }
    }
    for (x, y) in all {
        c.put(x, y, 'O', LAMP);
    }
}

fn floor(c: &mut Canvas, at: (i32, i32), marks: &[Mark], color: Color) {
    for (x, y, ch) in marks {
        c.put(at.0 + x, at.1 + y, *ch, color);
    }
}

// ---- Screen 1, for everyone ----

fn walk_into_the_core(c: &mut Canvas, tier: u32, t: f32) {
    let core = (MID.0 + 12, MID.1);
    let inside = along(t, 3.0, 1.5);
    let beat = (t * 2.5).sin() * 0.6;
    let color = [WARM, PALE, GLASS, WHITE][tier as usize - 1];
    for (x, y) in disc(core, 6.5 + beat) {
        let ring = off((x, y), core);
        // The highest mind is asked something, and is the answer.
        let ch = match tier {
            4 if inside < 1.0 => '?',
            4 => YOU,
            _ if ring > 5.0 => 'O',
            _ if ring > 2.5 => 'o',
            _ => '*',
        };
        c.put(x, y, ch, if inside >= 1.0 { PLAYER_COLOR } else { color });
    }
    let x = between(6, core.0, along(t, 0.4, 2.8));
    // It opens for whoever comes.
    for d in 1..3 {
        if off((x + d, core.1), core) < 7.0 && inside < 1.0 {
            c.put(x + d, core.1, ' ', color);
        }
    }
    c.put(x, core.1, YOU, PLAYER_COLOR);
}

// ---- Tier 1: the trial that ate an empire ----

fn lamps_go_out(c: &mut Canvas, t: f32, run: &Sketch) {
    plan(c, run, if t < 4.5 { PALE } else { DARK });
    for (i, (x, y)) in run.lamps.iter().enumerate() {
        let lit = t < 0.8 + 3.5 * i as f32 / run.lamps.len() as f32;
        c.put(*x, *y, '*', if lit { LAMP } else { DARK });
    }
}

fn lamps_come_back(c: &mut Canvas, t: f32, run: &Sketch) {
    let on = along(t, 0.3, 2.5);
    plan(c, run, if on < 1.0 { DARK } else { PALE });
    for (i, (x, y)) in run.lamps.iter().enumerate() {
        let lit = on > i as f32 / run.lamps.len() as f32;
        c.put(*x, *y, '*', if lit { PLAYER_COLOR } else { DARK });
    }
    for (i, (x, y)) in run.creatures.iter().enumerate() {
        // Each changes at a time of its own.
        let beat = ((t - 1.5).max(0.0) * 1.4 + chance(i)) as usize;
        c.put(*x, *y, letter(run, i, beat), if beat > 0 { PLAYER_COLOR } else { WHITE });
    }
}

fn gallery(c: &mut Canvas, t: f32, run: &Sketch) {
    for row in 0..3 {
        for seat in 0..23 {
            let bob = ((t * 3.0 + chance(row * 23 + seat) * 6.0).sin() > 0.4) as i32;
            c.put(3 + seat as i32 * 3 + row as i32 % 2, 1 + row as i32 * 2 - bob, '&', ALIEN);
        }
    }
    c.write(0, 8, &"=".repeat(COLS as usize), GLASS);
    let clash = (t * 2.0) as usize;
    for fight in 0..4 {
        let x = 9 + fight as i32 * 17;
        let y = 14 + (fight as i32 % 2) * 3;
        let near = ((clash + fight) % 2) as i32;
        c.put(x + near, y, letter(run, fight, 0), WHITE);
        c.put(x + 3 - near, y, letter(run, fight + 9, 0), WHITE);
        // It only gets bloodier.
        let spilt = (t * 5.0) as usize + 3;
        for i in 0..spilt.min(26) {
            let (dx, dy) = ((chance(i + fight * 40) * 13.0) as i32 - 5, (chance(i + fight * 40 + 20) * 5.0) as i32 - 2);
            if (dy, dx) != (0, near) && (dy, dx) != (0, 3 - near) {
                c.put(x + dx, y + dy, if i % 3 == 0 { '%' } else { ',' }, BLOOD);
            }
        }
    }
}

fn queue(c: &mut Canvas, t: f32) {
    let gate = COLS - 10;
    for y in MID.1 - 4..=MID.1 + 4 {
        c.write(gate, y, "##########", PALE);
    }
    c.put(gate, MID.1, '+', LAMP);
    let step = (t * 1.6) as i32;
    let waiting = 6 + step * 3;
    for i in 0..waiting {
        // The line runs back and forth across the whole picture.
        let (row, place) = (i / (gate - 4), i % (gate - 4));
        let x = if row % 2 == 0 { gate - 1 - place } else { 3 + place };
        let y = MID.1 + if row % 2 == 0 { row } else { -row };
        let shuffles = (i + step) % 4 == 0;
        c.put(x, y, '&', if shuffles { WHITE } else { ALIEN });
    }
}

fn worlds_go_out(c: &mut Canvas, t: f32) {
    empire(c);
    let gone = (along(t, 0.8, 7.0) * 31.0) as usize;
    let mut order: Vec<(usize, (i32, i32))> = worlds().enumerate().collect();
    order.sort_by(|a, b| chance(a.0 + 200).total_cmp(&chance(b.0 + 200)));
    for (_, (x, y)) in order.into_iter().take(gone) {
        c.put(x, y, 'o', DARK);
    }
    // The trial, a floor at a time.
    for floor in 0..(1 + gone as i32 / 5) {
        c.write(MID.0 - 3 - floor, ROWS - 1 - floor, &"#".repeat(6 + 2 * floor as usize), PLAYER_COLOR);
    }
}

// ---- Tier 2: the grey tide ----

fn walls_lean(c: &mut Canvas, t: f32) {
    let lean = along(t, 0.5, 5.0);
    let (w, h): (i32, i32) = (24, 9);
    for y in -h..=h {
        for x in -w..=w {
            if x.abs() < w - 1 && y.abs() < h {
                continue;
            }
            // The nearer a stretch of wall is to you, the more it leans.
            let near = 1.0 - (x.abs() as f32 / w as f32).min(y.abs() as f32 / h as f32);
            let pull = 1.0 - 0.6 * lean * near;
            c.put(MID.0 + (x as f32 * pull) as i32, MID.1 + (y as f32 * pull) as i32, '#', PALE);
        }
    }
    c.put(MID.0, MID.1, YOU, PLAYER_COLOR);
}

fn all_turns_grey(c: &mut Canvas, t: f32, run: &Sketch) {
    plan(c, run, PALE);
    for (i, (x, y)) in run.creatures.iter().enumerate() {
        c.put(*x, *y, letter(run, i, 0), WHITE);
    }
    // Walls first, then floors, then everyone.
    c.repaint(|x, y, ch, color| {
        let from = match ch {
            '#' => 0.5,
            '.' => 2.5,
            _ => 4.5,
        };
        if t > from + 1.8 * chance((x * 23 + y * 7) as usize) {
            (YOU, GREY)
        } else {
            (ch, color)
        }
    });
}

fn planet_turns_grey(c: &mut Canvas, t: f32) {
    stars(c, 50);
    planet(c, MID, 15.0);
    let edge = MID.0 - 16 + (along(t, 0.5, 5.0) * 36.0) as i32;
    for (x, y) in disc(MID, 15.0).filter(|(x, y)| x + (chance(*y as usize) * 4.0) as i32 <= edge) {
        c.put(x, y, YOU, GREY);
    }
}

fn ships_turn_grey(c: &mut Canvas, t: f32) {
    stars(c, 50);
    let world = (COLS - 8, MID.1);
    for (x, y) in disc(world, 12.0) {
        c.put(x, y, YOU, GREY);
    }
    for i in 0..9 {
        let stop = 30 + (chance(i) * 18.0) as i32;
        let x = between(-6, stop, along(t, chance(i + 30) * 2.0, 3.0));
        let y = 2 + i as i32 * 2;
        let grey = t > 4.0 + chance(i + 60) * 2.5;
        let (ship, color) = if grey { ("@@@@", GREY) } else { ("=={>", ALIEN) };
        c.write(x, y, ship, color);
    }
}

fn sky_turns_grey(c: &mut Canvas, t: f32) {
    empire(c);
    let from = (20, 8);
    let r = 3.0 + along(t, 0.5, 6.0) * 22.0;
    let world = |p: &(i32, i32)| worlds().any(|w| w == *p);
    for (x, y) in disc(from, r) {
        if world(&(x, y)) || chance((x * 13 + y * 41) as usize % 5000) > 0.25 {
            c.put(x, y, YOU, GREY);
        }
    }
}

// ---- Tier 3: Earth's guardian ----

fn floors_fold(c: &mut Canvas, t: f32, run: &Sketch) {
    let folded = along(t, 0.8, 5.0);
    let n = run.floors.len();
    for (i, marks) in run.floors.iter().enumerate() {
        let (column, row) = (i as i32 % (COLS / SMALL.0), i as i32 / (COLS / SMALL.0));
        // The first go first, each into the next.
        let mine = ((folded * 1.4 - i as f32 / n as f32 * 0.4).clamp(0.0, 1.0) * 1.05).min(1.0);
        if mine >= 1.0 {
            continue;
        }
        for (x, y, ch) in marks {
            let from = (column * SMALL.0 + x, row * SMALL.1 + y);
            c.put(between(from.0, MID.0, mine), between(from.1, MID.1, mine), *ch, PALE);
        }
    }
    if folded > 0.5 {
        c.put(MID.0, MID.1, '*', PLAYER_COLOR);
    }
}

fn light_crosses(c: &mut Canvas, t: f32) {
    stars(c, 90);
    planet(c, (COLS - 10, MID.1 - 2), 5.0);
    let there = along(t, 0.3, 6.0);
    let (x, y) = (between(3, COLS - 17, there), between(ROWS - 4, MID.1 - 2, there));
    for tail in 1..5 {
        c.put(x - tail, y + (tail + 1) / 3, '-', DARK);
    }
    c.put(x, y, '*', PLAYER_COLOR);
}

fn light_sinks(c: &mut Canvas, t: f32) {
    let top = 8;
    let coast = |y: i32| COLS - 20 + (y - top) / 3;
    for y in top..ROWS {
        for x in 0..COLS {
            if x >= coast(y) || (y == top && x > COLS - 22) {
                c.put(x, y, '#', LAND);
            } else if (x + y * 3 + (t * 2.0) as i32) % 4 != 0 {
                c.put(x, y, '~', if y < top + 4 { SEA } else { DARK });
            }
        }
    }
    let y = between(1, ROWS - 2, along(t, 0.3, 4.0));
    c.put(24, y, '*', PLAYER_COLOR);
    for i in 0..8 {
        if t > 4.0 + i as f32 * 0.35 {
            c.put(COLS - 19 + i * 2 + 1, top - 1, '*', LAMP);
        }
    }
}

fn fleet_turns_away(c: &mut Canvas, t: f32) {
    stars(c, 60);
    planet(c, (MID.0, ROWS + 6), 21.0);
    // It hangs there for a while.
    let away = (along(t, 3.5, 4.0) * 16.0) as i32;
    for i in 0..15 {
        let (column, row) = (i % 5, i / 5);
        let ship = if away > 0 { "/^\\" } else { "\\v/" };
        c.write(8 + column * 13 + row % 2 * 5, 1 + row * 2 - away, ship, ALIEN);
    }
}

fn beach(c: &mut Canvas, t: f32) {
    stars(c, 40);
    let shore = |x: i32| 13 + (((x as f32 * 0.16) + t * 0.9).sin() * 1.2).round() as i32;
    for x in 0..COLS {
        for y in 10..ROWS {
            if y <= shore(x) {
                c.put(x, y, '~', if y == shore(x) { WHITE } else { SEA });
            } else {
                c.put(x, y, '.', SAND);
            }
        }
    }
    c.put(46, 15, 'i', WHITE);
    c.put(47, 15, if t > 2.5 { ' ' } else { ',' }, WHITE);
}

// ---- Tier 4: everything after ----

fn walls_take_your_colour(c: &mut Canvas, t: f32, run: &Sketch) {
    plan(c, run, PALE);
    let reach = along(t, 0.3, 5.0) * COLS as f32 * 0.6;
    c.repaint(|x, y, ch, color| (ch, if off((x, y), MID) <= reach { PLAYER_COLOR } else { color }));
    c.put(MID.0, MID.1, YOU, PLAYER_COLOR);
}

fn every_floor(c: &mut Canvas, t: f32, run: &Sketch) {
    let shown = 1 + (along(t, 0.2, 3.0) * run.floors.len() as f32) as usize;
    for (i, marks) in run.floors.iter().take(shown).enumerate() {
        let at = (i as i32 % (COLS / SMALL.0) * SMALL.0, i as i32 / (COLS / SMALL.0) * SMALL.1);
        floor(c, at, marks, DARK);
        let open: Vec<&Mark> = marks.iter().filter(|m| m.2 == '.').collect();
        for k in 0..3.min(open.len()) {
            let beat = (t * 1.5 + chance(i + k)) as usize;
            let m = open[(k * 5 + i + beat) % open.len()];
            c.put(at.0 + m.0, at.1 + m.1, letter(run, i * 3 + k, 0), WHITE);
        }
        // Your own way down.
        if let Some(m) = open.get(open.len() / 2) {
            c.put(at.0 + m.0, at.1 + m.1, YOU, PLAYER_COLOR);
        }
    }
}

fn every_shape(c: &mut Canvas, t: f32, run: &Sketch) {
    // Faster and faster, up to a point where the eye gives up.
    let beat = (t * 1.5 + t * t * 0.8).min(400.0) as usize;
    for back in (0..beat.min(40)).rev() {
        let (angle, far) = ((beat - back) as f32 * 0.7, back as f32 * 0.75 + 1.5);
        let at = (MID.0 + (angle.cos() * far) as i32, MID.1 + (angle.sin() * far * 0.6) as i32);
        c.put(at.0, at.1, letter(run, beat - back, 0), if back < 8 { PALE } else { DARK });
    }
    c.put(MID.0, MID.1, if beat == 0 { YOU } else { letter(run, beat, 0) }, PLAYER_COLOR);
}

fn one_point_among_stars(c: &mut Canvas, t: f32, run: &Sketch) {
    stars(c, (along(t, 1.5, 8.0) * 420.0) as usize);
    let small = 1.0 - along(t, 0.2, 3.0);
    if small > 0.05 {
        for (x, y, ch) in &run.plan {
            c.put(between(MID.0, *x, small), between(MID.1, *y, small), *ch, PLAYER_COLOR);
        }
    }
    c.put(MID.0, MID.1, YOU, PLAYER_COLOR);
}

fn cursor(c: &mut Canvas, t: f32) {
    if t.fract() < 0.6 {
        c.put(MID.0, MID.1, YOU, PLAYER_COLOR);
    }
}

#[cfg(test)]
mod tests {
    use super::super::SCREENS;
    use super::*;
    use crate::theme::Theme;

    fn letters(c: &Canvas) -> Vec<(i32, i32, char)> {
        c.cells().map(|(x, y, ch, _)| (x, y, ch)).collect()
    }

    #[test]
    fn every_screen_has_a_picture_that_moves() {
        for run in [Sketch::new(3, &[]), Sketch::new(4, &[Theme::Halls, Theme::Caves, Theme::Colosseum])] {
            for tier in 1..=4 {
                for screen in 0..SCREENS {
                    let at = |t: f32| draw(tier, screen, t, &run);
                    assert!(!letters(&at(0.0)).is_empty(), "{tier} {screen}");
                    let looks: Vec<Vec<_>> = (0..20)
                        .map(|i| {
                            at(i as f32 * 0.7).cells().map(|(x, y, ch, col)| (x, y, ch, <[u8; 4]>::from(col))).collect()
                        })
                        .collect();
                    assert!(looks.iter().any(|l| *l != looks[0]), "{tier} {screen} stands still");
                    // Nobody has to press on quickly.
                    at(100_000.0);
                }
            }
        }
    }

    #[test]
    fn the_player_walks_into_the_core_first() {
        let run = Sketch::new(1, &[]);
        for tier in 1..=4 {
            let you = |t: f32| (0..COLS).find(|x| draw(tier, 0, t, &run).at(*x, MID.1) == Some(YOU));
            assert_eq!((you(0.0), you(3.2)), (Some(6), Some(MID.0 + 12)), "tier {tier}");
        }
    }

    #[test]
    fn the_grey_tide_leaves_nothing_else() {
        let run = Sketch::new(1, &[]);
        assert!(letters(&draw(2, 2, 60.0, &run)).iter().all(|l| l.2 == YOU));
    }

    #[test]
    fn a_long_run_still_fits() {
        let run = Sketch::new(1, &[Theme::Halls; 60]);
        assert_eq!(run.floors.len(), super::super::sketch::SMALL_MOST);
        assert!(!letters(&draw(4, 2, 60.0, &run)).is_empty());
    }
}
