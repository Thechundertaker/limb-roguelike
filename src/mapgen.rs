//! Floor generation. `generate` picks the build of a floor's theme: one
//! file per theme in `src/mapgen/`, each with its own numbers and a
//! `build(rng)`. Most start from `room_clusters` (with other sizes and
//! outlines for some) and put their things in the rooms with the helpers
//! in `mapgen/terrain.rs`.
//!
//! Room clusters (Chig 2026-12-15): rooms sit against each other with a
//! 2-tile-thick wall between them and connect through 2-4 tile wide
//! doors. There are no corridors. The floor is built on a 120x120 canvas
//! and then cropped to the rooms plus a 1-tile rock border, so floors
//! vary in size. Everything comes from the `Rng` passed in, so a seed
//! always gives the same floor.

use std::collections::VecDeque;

use crate::map::{Map, Moves, Room, Tile};
use crate::rng::Rng;
use crate::theme::Theme;

pub mod aerie;
pub mod alien_places;
pub mod ship;
pub mod arenas;
pub mod battlefield;
pub mod caves;
pub mod charnel_house;
pub mod cloudtops;
pub mod bramble_maze;
pub mod coils;
pub mod colosseum;
pub mod confluence;
pub mod crypts;
pub mod dragon_hoard;
pub mod flooded;
pub mod foundry;
pub mod giants_hall;
pub mod halls;
pub mod haunt;
pub mod hive;
pub mod hunting_grounds;
pub mod jungle;
pub mod laboratory;
pub mod menagerie;
pub mod overgrown;
pub mod prison;
pub mod rifts;
pub mod ruins;
pub mod sacred_grove;
pub mod stronghold;
pub mod tar_pits;
pub mod temple;
pub mod terrain;
pub mod trial;
pub mod undergrowth;
pub mod paradise;
pub mod warren;
pub mod webs;
pub mod wilds;
pub mod winding_deep;
pub mod wolf_den;
pub mod workshop;

/// The canvas floors are generated on before the crop (Chig).
pub const CANVAS: i32 = 120;
/// Rooms per floor (Chig: 12-20).
pub const ROOMS_MIN: usize = 12;
pub const ROOMS_MAX: usize = 20;
/// Sides of a room's bounding box, in tiles (Chig: 6-20 by 6-20).
pub const ROOM_SIDE_MIN: i32 = 6;
pub const ROOM_SIDE_MAX: i32 = 20;
pub const ROOM_SIDES: (i32, i32) = (ROOM_SIDE_MIN, ROOM_SIDE_MAX);
/// Percent of rooms that are not rectangles, half circles and half
/// triangles (Chig OK).
pub const SHAPED_ROOM_CHANCE: i32 = 25;
/// Rock between two rooms' bounding boxes (Chig: walls are 2 thick).
pub const WALL: i32 = 2;
/// Two rooms are neighbours when they face each other for this many
/// tiles or more (Chig).
pub const FACING_MIN: usize = 4;
/// Door widths (Chig: 2-4).
pub const DOOR_MIN: usize = 2;
pub const DOOR_MAX: usize = 4;
/// The most rock a door is dug through. Between rectangles it is always
/// `WALL`; where a circle or triangle curves away from its neighbour it
/// is more, and past this the two don't count as facing each other
/// there, so no door turns into a corridor. GUESS.
pub const DOOR_DEPTH_MAX: i32 = 5;
/// Percent chance of a door between two neighbours the spanning tree
/// left unjoined, so floors have a few loops (Chig).
pub const LOOP_DOOR_CHANCE: i32 = 25;
/// A room with this much floor or more gets pillars (Chig OK).
pub const PILLAR_ROOM_AREA: i32 = 120;
/// Pillar blocks per large room, each 1x1 to 2x2 (Chig OK).
pub const PILLARS_MIN: i32 = 1;
pub const PILLARS_MAX: i32 = 4;
/// Floor tiles kept between a pillar and the room's edge or another
/// pillar (Chig OK).
pub const PILLAR_CLEARANCE: i32 = 2;
/// How many places are tried for each room; the one nearest the middle
/// of the cluster is kept. GUESS.
pub const CLUMP_TRIES: usize = 3;

/// A room's outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Rect,
    /// A circle, or an ellipse when the box is not square.
    Circle,
    /// A right-angled triangle; the number (0-3) says which corner of
    /// the box the right angle is in.
    Triangle(u8),
    /// A box whose four sides wander inward (Caves); the number seeds how.
    Rough(u64),
    /// A long hall that curves: `across` runs west to east, else north to
    /// south. It is `width` tiles wide all along and its middle swings over
    /// to the far side of the box, or with `flip` its ends do.
    Bend {
        across: bool,
        width: i32,
        flip: bool,
    },
}

/// Which outlines a floor's rooms have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outlines {
    /// Rectangles, `SHAPED_ROOM_CHANCE` percent circles and triangles.
    Mixed,
    /// All of them rough.
    Rough,
    /// Circles and ellipses only.
    Round,
    /// Rectangles only.
    Rect,
}

/// A door: a gap dug through the rock between two neighbouring rooms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Door {
    /// The two rooms it joins (indices into `Layout::rooms`). The same one
    /// twice where it opens into the lanes of a Bramble Maze.
    pub a: usize,
    pub b: usize,
    /// How many tiles wide it is (2-4).
    pub width: usize,
    /// Every tile dug for it. Door tiles belong to no room.
    pub tiles: Vec<(i32, i32)>,
}

/// A generated floor.
pub struct Layout {
    pub map: Map,
    pub rooms: Vec<Room>,
    /// Each room's outline, in step with `rooms`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub shapes: Vec<Shape>,
    pub doors: Vec<Door>,
    /// Ways between rooms that are still solid (Coils).
    pub shut: Vec<Door>,
    /// Where the player arrives, and the room it is in.
    pub start: (i32, i32),
    pub start_room: usize,
    /// The stairs down, and the room they are in: the room farthest from
    /// the start by walking distance.
    pub stairs: (i32, i32),
    pub stairs_room: usize,
    /// The Stronghold's armoury, where extra gear lies.
    pub armoury: Option<usize>,
    /// Where the Prison's prisoners sit.
    pub prisoners: Vec<(i32, i32)>,
}

/// How far a side of a rough room wanders into its box, and how far where
/// the box is narrower than `ROUGH_NARROW`, so that no room gets thinner
/// than 4 tiles. GUESS.
pub const ROUGH_DEPTH: i32 = 3;
pub const ROUGH_DEPTH_NARROW: i32 = 2;
pub const ROUGH_NARROW: i32 = 12;

/// Generate a floor: the one place that picks how a theme's floor is
/// built. A build that found no place for what the theme needs (water,
/// plants, ...) is tried again.
pub fn generate(theme: Theme, rng: &mut Rng) -> Layout {
    let build = match theme {
        Theme::Halls => halls::build,
        Theme::Flooded => flooded::build,
        Theme::Rifts => rifts::build,
        Theme::Crypts => crypts::build,
        Theme::Wilds => wilds::build,
        Theme::Overgrown => overgrown::build,
        Theme::Foundry => foundry::build,
        Theme::Caves => caves::build,
        Theme::Colosseum => colosseum::build,
        Theme::TheProof => alien_places::build_chamber,
        Theme::Freedom => alien_places::build_saucer,
        Theme::FinalOffer => alien_places::build_bridge,
        Theme::Trial(floor) => trial::builder(floor),
        Theme::Ruins => ruins::build,
        Theme::Temple => temple::build,
        Theme::Undergrowth => undergrowth::build,
        Theme::WindingDeep => winding_deep::build,
        Theme::Battlefield => battlefield::build,
        Theme::SacredGrove => sacred_grove::build,
        Theme::WolfDen => wolf_den::build,
        Theme::HuntingGrounds => hunting_grounds::build,
        Theme::GiantsHall => giants_hall::build,
        Theme::DragonHoard => dragon_hoard::build,
        Theme::Menagerie => menagerie::build,
        Theme::TarPits => tar_pits::build,
        Theme::Stronghold => stronghold::build,
        Theme::Laboratory => laboratory::build,
        Theme::Webs => webs::build,
        Theme::Warren => warren::build,
        Theme::Paradise => paradise::build,
        Theme::CharnelHouse => charnel_house::build,
        Theme::Jungle => jungle::build,
        Theme::Prison => prison::build,
        Theme::Confluence => confluence::build,
        Theme::Cloudtops => cloudtops::build,
        Theme::BrambleMaze => bramble_maze::build,
        Theme::Coils => coils::build,
        Theme::Hive => hive::build,
        Theme::Aerie => aerie::build,
        Theme::Workshop => workshop::build,
        Theme::Haunt => haunt::build,
    };
    loop {
        if let Some(lay) = build(rng) {
            return lay;
        }
    }
}

/// The rooms in exactly one door, but for `skip`.
pub fn dead_ends(rooms: usize, doors: &[Door], skip: &[usize]) -> Vec<usize> {
    (0..rooms).filter(|r| !skip.contains(r) && doors.iter().filter(|d| d.a == *r || d.b == *r).count() == 1).collect()
}

/// A room of the given outline filling the box.
pub fn shaped_room(shape: Shape, x: i32, y: i32, w: i32, h: i32) -> Room {
    match shape {
        Shape::Rect => Room::rect(x, y, w, h),
        Shape::Circle => Room::shaped(x, y, w, h, |i, j| {
            // Tile centres inside the ellipse that touches all four sides.
            let (dx, dy) = ((2 * i + 1 - w) as f32 / w as f32, (2 * j + 1 - h) as f32 / h as f32);
            dx * dx + dy * dy <= 1.0
        }),
        Shape::Triangle(corner) => Room::shaped(x, y, w, h, |i, j| {
            // Mirror so the right angle is at (0, 0); both legs run the
            // full side.
            let i = if corner & 1 == 1 { w - 1 - i } else { i };
            let j = if corner & 2 == 2 { h - 1 - j } else { j };
            i * h + j * w < w * h
        }),
        Shape::Rough(seed) => {
            let mut rng = Rng::new(seed);
            // How far the rock comes in along a side `long`, across a box
            // `wide`: a tile more or less at a time. Neighbouring rows so
            // always overlap, and the room stays in one piece.
            let mut side = |long: i32, wide: i32| -> Vec<i32> {
                let most = if wide < ROUGH_NARROW { ROUGH_DEPTH_NARROW } else { ROUGH_DEPTH };
                let mut v = rng.range(0, most);
                let mut step = || {
                    v = (v + rng.range(-1, 1)).clamp(0, most);
                    v
                };
                (0..long).map(|_| step()).collect()
            };
            let (left, right, top, bottom) = (side(h, w), side(h, w), side(w, h), side(w, h));
            Room::shaped(x, y, w, h, |i, j| {
                let (u, v) = (i as usize, j as usize);
                i >= left[v] && i < w - right[v] && j >= top[u] && j < h - bottom[u]
            })
        }
        Shape::Bend { across, width, flip } => {
            let (long, wide) = if across { (w, h) } else { (h, w) };
            Room::shaped(x, y, w, h, |i, j| {
                let (u, v) = if across { (i, j) } else { (j, i) };
                // 0 at both ends of the hall, 1 in its middle.
                let t = u as f32 / (long - 1).max(1) as f32;
                let swing = 4.0 * t * (1.0 - t);
                let from = ((wide - width) as f32 * if flip { 1.0 - swing } else { swing }).round() as i32;
                (from..from + width).contains(&v)
            })
        }
    }
}

/// One row (or column) of a door: the rock tiles dug to join two rooms.
type Lane = Vec<(i32, i32)>;

/// The lanes a door between two rooms could be dug along: for each row
/// (or column) both rooms have floor in, the rock tiles between the two
/// rooms' nearest floor tiles (rows where that is more than
/// `DOOR_DEPTH_MAX` are left out). `None` unless the rooms' boxes sit `WALL`
/// to `thickest` apart. Lanes come in order with their row/column number.
fn lanes(a: &Room, b: &Room, thickest: i32) -> Option<Vec<(i32, Lane)>> {
    // `flip`: work on columns instead of rows by swapping x and y.
    for flip in [false, true] {
        for (l, r) in [(a, b), (b, a)] {
            let (lx, ly, lw, lh, rx, ry, rh) =
                if flip { (l.y, l.x, l.h, l.w, r.y, r.x, r.w) } else { (l.x, l.y, l.w, l.h, r.x, r.y, r.h) };
            if !(WALL..=thickest).contains(&(rx - lx - lw)) {
                continue;
            }
            let at = |room: &Room, u: i32, v: i32| room.contains(if flip { (v, u) } else { (u, v) });
            let mut out = Vec::new();
            for v in ly.max(ry)..(ly + lh).min(ry + rh) {
                let from = (lx..lx + lw).rev().find(|u| at(l, *u, v));
                let to = (rx..rx + 32).find(|u| at(r, *u, v));
                if let Some((from, to)) = from.zip(to).filter(|(from, to)| to - from - 1 <= DOOR_DEPTH_MAX) {
                    out.push((v, (from + 1..to).map(|u| if flip { (v, u) } else { (u, v) }).collect()));
                }
            }
            return Some(out);
        }
    }
    None
}

/// The longest stretch of lanes in neighbouring rows: the two rooms'
/// facing length is how many there are.
fn facing(a: &Room, b: &Room) -> Vec<Lane> {
    facing_across(a, b, WALL)
}

/// `facing` for rooms with up to `thickest` tiles of rock between them.
fn facing_across(a: &Room, b: &Room, thickest: i32) -> Vec<Lane> {
    let Some(all) = lanes(a, b, thickest) else { return Vec::new() };
    let mut best: Vec<Lane> = Vec::new();
    let mut run: Vec<Lane> = Vec::new();
    let mut last = i32::MIN;
    for (v, lane) in all {
        if v != last + 1 {
            run.clear();
        }
        run.push(lane);
        last = v;
        if run.len() > best.len() {
            best = run.clone();
        }
    }
    best
}

/// Dig a door of a rolled width where two rooms, `a` and `b`, face each other
/// (`run`) through as little rock as possible. It keeps rock between it and
/// every door of `clear_of`; None if that leaves no place for it.
fn dig_door(map: &mut Map, rng: &mut Rng, run: &[Lane], (a, b): (usize, usize), clear_of: &[Door]) -> Option<Door> {
    dig_door_of(map, rng, run, (a, b), clear_of, (DOOR_MIN, DOOR_MAX))
}

/// `dig_door`, `widths` tiles wide (least and most).
fn dig_door_of(
    map: &mut Map,
    rng: &mut Rng,
    run: &[Lane],
    (a, b): (usize, usize),
    clear_of: &[Door],
    widths: (usize, usize),
) -> Option<Door> {
    let width = (rng.range(widths.0 as i32, widths.1 as i32) as usize).min(run.len());
    let depth = |s: usize| run[s..s + width].iter().map(|l| l.len()).max().unwrap_or(0);
    let near = |t: &(i32, i32)| clear_of.iter().flat_map(|d| &d.tiles).any(|o| crate::map::distance(*t, *o) <= 1);
    let free: Vec<bool> = run.iter().map(|l| !l.iter().any(near)).collect();
    let spots: Vec<usize> = (0..=run.len() - width).filter(|s| free[*s..*s + width].iter().all(|f| *f)).collect();
    if spots.is_empty() {
        return None;
    }
    let least = spots.iter().map(|s| depth(*s)).min().unwrap_or(0);
    let spots: Vec<usize> = spots.into_iter().filter(|s| depth(*s) == least).collect();
    let s = spots[rng.index(spots.len())];
    let tiles: Vec<(i32, i32)> = run[s..s + width].iter().flatten().copied().collect();
    for t in &tiles {
        map.set(t.0, t.1, Tile::Floor);
    }
    Some(Door { a, b, width, tiles })
}

/// Put pillars in a large room: 1x1 to 2x2 wall blocks that block line
/// of sight, with `PILLAR_CLEARANCE` floor tiles all round each, so they
/// never block a door or split the room.
fn add_pillars(map: &mut Map, rng: &mut Rng, room: &mut Room) {
    if room.area() < PILLAR_ROOM_AREA {
        return;
    }
    let want = rng.range(PILLARS_MIN, PILLARS_MAX);
    let mut placed = 0;
    for _ in 0..60 {
        if placed >= want {
            break;
        }
        let (bw, bh) = (rng.range(1, 2), rng.range(1, 2));
        let x = rng.range(room.x, room.x + room.w - bw);
        let y = rng.range(room.y, room.y + room.h - bh);
        let c = PILLAR_CLEARANCE;
        let clear = (y - c..y + bh + c).all(|ty| (x - c..x + bw + c).all(|tx| room.contains((tx, ty))));
        if !clear {
            continue;
        }
        for ty in y..y + bh {
            for tx in x..x + bw {
                room.remove((tx, ty));
                map.set(tx, ty, Tile::Wall);
            }
        }
        placed += 1;
    }
}

/// Whether two rooms' boxes keep `WALL` tiles of rock between them.
fn apart(a: &Room, b: &Room) -> bool {
    a.x + a.w + WALL <= b.x || b.x + b.w + WALL <= a.x || a.y + a.h + WALL <= b.y || b.y + b.h + WALL <= a.y
}

/// The map of a canvas full of rooms, cropped to them plus a 1-tile rock
/// border; the rooms are moved to where they are on it.
fn dig_rooms(rooms: &mut [Room]) -> Map {
    dig_rooms_within(rooms, 1)
}

/// The same with `rim` tiles of rock around it all.
fn dig_rooms_within(rooms: &mut [Room], rim: i32) -> Map {
    let left = rooms.iter().map(|r| r.x).min().unwrap_or(rim);
    let top = rooms.iter().map(|r| r.y).min().unwrap_or(rim);
    let (x0, y0) = (left - rim, top - rim);
    for r in rooms.iter_mut() {
        *r = r.moved(-x0, -y0);
    }
    let width = rooms.iter().map(|r| r.x + r.w).max().unwrap_or(1) + rim;
    let height = rooms.iter().map(|r| r.y + r.h).max().unwrap_or(1) + rim;
    let mut map = Map::solid(width, height);
    for (x, y) in rooms.iter().flat_map(Room::tiles) {
        map.set(x, y, Tile::Floor);
    }
    map
}

/// A box of `w` by `h` against a random side of the room `o`, sharing at
/// least `FACING_MIN` rows or columns with it: its top left corner. None if
/// it would leave the canvas.
fn beside(rng: &mut Rng, o: &Room, w: i32, h: i32) -> Option<(i32, i32)> {
    let slide_x = rng.range(o.x - w + FACING_MIN as i32, o.x + o.w - FACING_MIN as i32);
    let slide_y = rng.range(o.y - h + FACING_MIN as i32, o.y + o.h - FACING_MIN as i32);
    let (x, y) = match rng.range(0, 3) {
        0 => (o.x + o.w + WALL, slide_y),
        1 => (o.x - WALL - w, slide_y),
        2 => (slide_x, o.y + o.h + WALL),
        _ => (slide_x, o.y - WALL - h),
    };
    (x >= 1 && y >= 1 && x + w < CANVAS && y + h < CANVAS).then_some((x, y))
}

/// What `cluster` builds: least and most of each number.
pub struct ClusterPlan {
    pub rooms: (usize, usize),
    /// Sides of a room's box.
    pub sides: (i32, i32),
    /// Door widths, at most `FACING_MIN`.
    pub doors: (usize, usize),
    pub outlines: Outlines,
    /// Whether large rooms get pillars.
    pub pillars: bool,
}

/// `cluster` with the usual number of rooms and width of doors.
pub fn room_clusters(rng: &mut Rng, sides: (i32, i32), outlines: Outlines, pillars: bool) -> Layout {
    room_clusters_of((ROOMS_MIN, ROOMS_MAX), rng, sides, outlines, pillars)
}

/// `room_clusters` of the fewest to the most `rooms`.
pub fn room_clusters_of(
    rooms: (usize, usize),
    rng: &mut Rng,
    sides: (i32, i32),
    outlines: Outlines,
    pillars: bool,
) -> Layout {
    cluster(rng, &ClusterPlan { rooms, sides, doors: (DOOR_MIN, DOOR_MAX), outlines, pillars })
}

/// The room-cluster style: one cluster of rooms against each other,
/// joined by doors, solid rock outside.
pub fn cluster(rng: &mut Rng, plan: &ClusterPlan) -> Layout {
    let ClusterPlan { rooms: count, sides, doors: widths, outlines, pillars } = *plan;
    loop {
        let want = rng.range(count.0 as i32, count.1 as i32) as usize;
        let mut rooms: Vec<Room> = Vec::new();
        let mut shapes: Vec<Shape> = Vec::new();
        // Each room is the candidate nearest the middle out of a few that
        // fit, so the cluster stays a clump and doesn't trail off.
        let mut found: Vec<(Room, Shape)> = Vec::new();
        for _ in 0..4000 {
            if rooms.len() >= want {
                break;
            }
            let w = rng.range(sides.0, sides.1);
            let h = rng.range(sides.0, sides.1);
            let shape = match outlines {
                Outlines::Rough => Shape::Rough(rng.next_u64()),
                Outlines::Round => Shape::Circle,
                Outlines::Rect => Shape::Rect,
                Outlines::Mixed if !rng.percent(SHAPED_ROOM_CHANCE) => Shape::Rect,
                Outlines::Mixed if rng.percent(50) => Shape::Circle,
                Outlines::Mixed => Shape::Triangle(rng.range(0, 3) as u8),
            };
            // The first room goes in the middle; every other room goes
            // against a side of a room already placed.
            let at = if rooms.is_empty() {
                Some(((CANVAS - w) / 2, (CANVAS - h) / 2))
            } else {
                let o = rooms[rng.index(rooms.len())];
                beside(rng, &o, w, h)
            };
            let Some((x, y)) = at else { continue };
            let room = shaped_room(shape, x, y, w, h);
            if !rooms.iter().all(|o| apart(&room, o)) {
                continue;
            }
            // It must be a neighbour of some room, or no door could reach it.
            if !rooms.is_empty() && !rooms.iter().any(|o| facing(&room, o).len() >= FACING_MIN) {
                continue;
            }
            found.push((room, shape));
            if found.len() < CLUMP_TRIES && !rooms.is_empty() {
                continue;
            }
            let off = |r: &Room| (2 * r.x + r.w - CANVAS).pow(2) + (2 * r.y + r.h - CANVAS).pow(2);
            let (room, shape) = found.drain(..).min_by_key(|(r, _)| off(r)).expect("a candidate");
            rooms.push(room);
            shapes.push(shape);
        }
        if rooms.len() < count.0 {
            continue;
        }
        if let Some(lay) = join_rooms(rng, rooms, shapes, widths, pillars) {
            return lay;
        }
    }
}

/// Rooms already placed made into a floor: dug, joined by doors of these
/// `widths`, and given `pillars` if they are to have some, the arrival and
/// the stairs. None if they don't all hang together.
fn join_rooms(
    rng: &mut Rng,
    mut rooms: Vec<Room>,
    shapes: Vec<Shape>,
    widths: (usize, usize),
    pillars: bool,
) -> Option<Layout> {
    let mut map = dig_rooms(&mut rooms);
    // Doors along a random spanning tree of the neighbour graph, so
    // every room is reachable, then a few more for loops.
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for i in 0..rooms.len() {
        for j in i + 1..rooms.len() {
            if facing(&rooms[i], &rooms[j]).len() >= FACING_MIN {
                pairs.push((i, j));
            }
        }
    }
    for i in (1..pairs.len()).rev() {
        pairs.swap(i, rng.range(0, i as i32) as usize);
    }
    let mut group: Vec<usize> = (0..rooms.len()).collect();
    let mut doors = Vec::new();
    for (i, j) in pairs {
        let (gi, gj) = (group[i], group[j]);
        if gi != gj {
            for g in group.iter_mut().filter(|g| **g == gj) {
                *g = gi;
            }
        } else if !rng.percent(LOOP_DOOR_CHANCE) {
            continue;
        }
        doors.extend(dig_door_of(&mut map, rng, &facing(&rooms[i], &rooms[j]), (i, j), &[], widths));
    }
    if group.iter().any(|g| *g != group[0]) {
        return None;
    }
    for r in rooms.iter_mut().filter(|_| pillars) {
        add_pillars(&mut map, rng, r);
    }
    let start_room = rng.index(rooms.len());
    let start = rooms[start_room].center();
    let steps = walk_distances(&map, start);
    let far = |r: &Room| map.index(r.center()).and_then(|i| steps[i]).unwrap_or(0);
    let stairs_room = (0..rooms.len()).filter(|i| *i != start_room).max_by_key(|i| far(&rooms[*i])).expect("two rooms");
    let stairs = rooms[stairs_room].center();
    map.set(stairs.0, stairs.1, Tile::Stairs);
    Some(Layout {
        map,
        rooms,
        shapes,
        doors,
        shut: Vec::new(),
        start,
        start_room,
        stairs,
        stairs_room,
        armoury: None,
        prisoners: Vec::new(),
    })
}

/// 8-directional walking distance, on foot, from a tile to every tile it can
/// reach, row by row (None for walls and cut-off tiles).
pub fn walk_distances(map: &Map, from: (i32, i32)) -> Vec<Option<i32>> {
    walk_distances_by(map, Moves::ON_FOOT, from)
}

/// `walk_distances` for a body that moves like `moves`.
pub fn walk_distances_by(map: &Map, moves: Moves, from: (i32, i32)) -> Vec<Option<i32>> {
    let mut out = vec![None; (map.width * map.height) as usize];
    let Some(i) = map.index(from) else { return out };
    out[i] = Some(0);
    let mut queue = VecDeque::from([from]);
    while let Some(cur) = queue.pop_front() {
        let d = out[(cur.1 * map.width + cur.0) as usize].unwrap_or(0);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let next = (cur.0 + dx, cur.1 + dy);
                let n = (next.1 * map.width + next.0) as usize;
                if map.holds(next, moves) && out[n].is_none() {
                    out[n] = Some(d + 1);
                    queue.push_back(next);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_have_12_to_20_rooms_that_all_connect_and_fit_the_canvas() {
        for seed in 0..200 {
            let lay = generate(Theme::Halls, &mut Rng::new(seed));
            assert!((ROOMS_MIN..=ROOMS_MAX).contains(&lay.rooms.len()), "seed {seed}: {} rooms", lay.rooms.len());
            assert_eq!((ROOMS_MIN, ROOMS_MAX, CANVAS), (12, 20, 120));
            assert!(lay.map.width <= CANVAS && lay.map.height <= CANVAS, "seed {seed}");
            let steps = walk_distances(&lay.map, lay.start);
            for r in &lay.rooms {
                assert!(
                    (ROOM_SIDE_MIN..=ROOM_SIDE_MAX).contains(&r.w) && (ROOM_SIDE_MIN..=ROOM_SIDE_MAX).contains(&r.h),
                    "seed {seed}"
                );
                assert!(r.area() > 0);
                for t in r.tiles() {
                    assert!(steps[lay.map.index(t).unwrap()].is_some(), "seed {seed}: room tile {t:?} is cut off");
                }
            }
        }
    }

    #[test]
    fn the_map_is_cropped_to_the_rooms_plus_one_tile_of_rock() {
        let mut sizes = std::collections::HashSet::new();
        for seed in 0..50 {
            let lay = generate(Theme::Halls, &mut Rng::new(seed));
            let (w, h) = (lay.map.width, lay.map.height);
            assert_eq!(lay.rooms.iter().map(|r| r.x).min(), Some(1), "seed {seed}");
            assert_eq!(lay.rooms.iter().map(|r| r.y).min(), Some(1), "seed {seed}");
            assert_eq!(lay.rooms.iter().map(|r| r.x + r.w).max(), Some(w - 1), "seed {seed}");
            assert_eq!(lay.rooms.iter().map(|r| r.y + r.h).max(), Some(h - 1), "seed {seed}");
            for x in 0..w {
                assert!(!lay.map.is_walkable(x, 0) && !lay.map.is_walkable(x, h - 1));
            }
            for y in 0..h {
                assert!(!lay.map.is_walkable(0, y) && !lay.map.is_walkable(w - 1, y));
            }
            sizes.insert((w, h));
        }
        assert!(sizes.len() > 20, "floor size varies from floor to floor");
    }

    #[test]
    fn walls_between_rooms_are_2_thick_and_there_are_no_corridors() {
        for seed in 0..200 {
            let lay = generate(Theme::Halls, &mut Rng::new(seed));
            for (i, a) in lay.rooms.iter().enumerate() {
                // Boxes never come closer than 2 tiles, and every room
                // sits exactly 2 from a neighbour.
                assert!(
                    lay.rooms.iter().enumerate().all(|(j, b)| i == j || apart(a, b)),
                    "seed {seed}: rooms closer than 2"
                );
                assert!(
                    lay.rooms.iter().enumerate().any(|(j, b)| i != j && facing(a, b).len() >= FACING_MIN),
                    "seed {seed}: room {i} has no neighbour"
                );
            }
            // Every walkable tile is a room's floor or part of a door.
            for y in 0..lay.map.height {
                for x in 0..lay.map.width {
                    if lay.map.is_walkable(x, y) {
                        let known = lay.rooms.iter().any(|r| r.contains((x, y)))
                            || lay.doors.iter().any(|d| d.tiles.contains(&(x, y)));
                        assert!(known, "seed {seed}: ({x},{y}) is neither room nor door");
                    }
                }
            }
        }
    }

    #[test]
    fn doors_are_2_to_4_wide_and_join_neighbours() {
        let mut widths = [0usize; 5];
        let mut loops = 0;
        for seed in 0..200 {
            let lay = generate(Theme::Halls, &mut Rng::new(seed));
            assert!(lay.doors.len() >= lay.rooms.len() - 1, "seed {seed}");
            loops += lay.doors.len() - (lay.rooms.len() - 1);
            for d in &lay.doors {
                assert!((DOOR_MIN..=DOOR_MAX).contains(&d.width), "seed {seed}: door {} wide", d.width);
                widths[d.width] += 1;
                let (a, b) = (&lay.rooms[d.a], &lay.rooms[d.b]);
                assert!(
                    facing(a, b).len() >= FACING_MIN,
                    "seed {seed}: a door between rooms that don't face each other"
                );
                assert!(
                    !d.tiles.is_empty() && d.tiles.len() % d.width == 0
                        || lay.shapes[d.a] != Shape::Rect
                        || lay.shapes[d.b] != Shape::Rect
                );
                // Between two rectangles the door is exactly 2 deep.
                if lay.shapes[d.a] == Shape::Rect && lay.shapes[d.b] == Shape::Rect {
                    assert_eq!(d.tiles.len(), d.width * WALL as usize, "seed {seed}");
                }
                assert!(
                    d.tiles.len() <= d.width * DOOR_DEPTH_MAX as usize,
                    "seed {seed}: a door deeper than {DOOR_DEPTH_MAX}"
                );
                for t in &d.tiles {
                    assert!(lay.map.is_walkable(t.0, t.1));
                    assert!(!lay.rooms.iter().any(|r| r.contains(*t)), "seed {seed}: a door tile inside a room");
                }
                // Each lane of the door touches both rooms.
                let touches = |r: &Room| d.tiles.iter().filter(|t| r.distance_to(**t) == 1).count();
                assert!(touches(a) >= d.width && touches(b) >= d.width, "seed {seed}");
            }
        }
        assert!(widths[2] > 0 && widths[3] > 0 && widths[4] > 0, "all widths turn up: {widths:?}");
        assert!(loops > 0, "some floors have loops");
    }

    #[test]
    fn a_quarter_of_rooms_are_circles_or_triangles() {
        let (mut rect, mut circle, mut tri) = (0, 0, [0; 4]);
        for seed in 0..300 {
            let lay = generate(Theme::Halls, &mut Rng::new(seed));
            for (r, s) in lay.rooms.iter().zip(&lay.shapes) {
                let box_area = r.w * r.h;
                match s {
                    Shape::Rect => rect += 1,
                    Shape::Circle => {
                        circle += 1;
                        assert!(r.area() < box_area, "a circle leaves the corners");
                        assert!(
                            !r.in_box((r.x, r.y))
                                || !lay.map.is_walkable(r.x, r.y)
                                || lay.doors.iter().any(|d| d.tiles.contains(&(r.x, r.y)))
                        );
                    }
                    Shape::Rough(_) | Shape::Bend { .. } => panic!("only in Caves"),
                    Shape::Triangle(c) => {
                        tri[*c as usize] += 1;
                        assert!(
                            r.area() * 10 < box_area * 7 && r.area() * 10 > box_area * 4,
                            "a triangle is about half its box"
                        );
                    }
                }
            }
        }
        let total = (rect + circle + tri.iter().sum::<i32>()) as f32;
        let shaped = 1.0 - rect as f32 / total;
        // Shaped rooms are a little harder to place, so a bit under 25%.
        assert!((0.15..=0.30).contains(&shaped), "shaped share {shaped}");
        assert!(tri.iter().all(|n| *n > 0), "all four orientations: {tri:?}");
        let tris = tri.iter().sum::<i32>() as f32;
        assert!((circle as f32 / tris) > 0.6 && (circle as f32 / tris) < 1.6, "circles {circle} triangles {tris}");
    }

    #[test]
    fn room_shapes_fill_their_boxes_as_drawn() {
        let c = shaped_room(Shape::Circle, 0, 0, 8, 8);
        assert!(
            !c.contains((0, 0))
                && !c.contains((7, 7))
                && c.contains((0, 4))
                && c.contains((4, 0))
                && c.contains((7, 3))
        );
        let e = shaped_room(Shape::Circle, 0, 0, 12, 6);
        assert!(e.contains((0, 3)) && e.contains((11, 2)) && e.contains((6, 0)) && !e.contains((0, 0)));
        for corner in 0..4u8 {
            let t = shaped_room(Shape::Triangle(corner), 0, 0, 10, 6);
            let (cx, cy) = (if corner & 1 == 1 { 9 } else { 0 }, if corner & 2 == 2 { 5 } else { 0 });
            assert!(t.contains((cx, cy)), "the right angle");
            assert!(t.contains((9 - cx, cy)) && t.contains((cx, 5 - cy)), "both legs run the full side");
            assert!(!t.contains((9 - cx, 5 - cy)), "the far corner is rock");
        }
    }

    #[test]
    fn large_rooms_get_pillars_that_leave_them_whole() {
        let (mut large, mut blocks_seen) = (0, std::collections::HashSet::new());
        for seed in 0..200 {
            let lay = generate(Theme::Halls, &mut Rng::new(seed));
            for (r, s) in lay.rooms.iter().zip(&lay.shapes) {
                let whole = shaped_room(*s, r.x, r.y, r.w, r.h);
                let pillars: Vec<(i32, i32)> = whole.tiles().into_iter().filter(|t| !r.contains(*t)).collect();
                if whole.area() < PILLAR_ROOM_AREA {
                    assert!(pillars.is_empty(), "seed {seed}: pillars in a small room");
                    continue;
                }
                large += 1;
                // Group pillar tiles into blocks of touching tiles.
                let mut left = pillars.clone();
                let mut blocks = 0;
                while let Some(first) = left.pop() {
                    let mut block = vec![first];
                    while let Some(i) =
                        left.iter().position(|t| block.iter().any(|b| crate::map::distance(*b, *t) == 1))
                    {
                        block.push(left.swap_remove(i));
                    }
                    let (w, h) = (
                        block.iter().map(|t| t.0).max().unwrap() - block.iter().map(|t| t.0).min().unwrap() + 1,
                        block.iter().map(|t| t.1).max().unwrap() - block.iter().map(|t| t.1).min().unwrap() + 1,
                    );
                    assert!(
                        w <= 2 && h <= 2 && block.len() as i32 == w * h,
                        "seed {seed}: a pillar block is 1x1 to 2x2"
                    );
                    blocks += 1;
                }
                blocks_seen.insert(blocks);
                assert!(blocks <= PILLARS_MAX, "seed {seed}: {blocks} pillars");
                for p in &pillars {
                    assert!(!lay.map.is_walkable(p.0, p.1), "a pillar is wall");
                    // 2 tiles of floor (or its own block) all round.
                    for dy in -2..=2 {
                        for dx in -2..=2 {
                            let t = (p.0 + dx, p.1 + dy);
                            assert!(whole.contains(t), "seed {seed}: a pillar within 2 of the room's edge");
                            assert!(
                                r.contains(t) || crate::map::distance(*p, t) <= 1,
                                "seed {seed}: pillars within 2 of each other"
                            );
                        }
                    }
                }
                // The room's own floor is one piece without leaving it.
                let tiles = r.tiles();
                let mut seen = vec![tiles[0]];
                let mut todo = vec![tiles[0]];
                while let Some(c) = todo.pop() {
                    for t in &tiles {
                        if crate::map::distance(c, *t) == 1 && !seen.contains(t) {
                            seen.push(*t);
                            todo.push(*t);
                        }
                    }
                }
                assert_eq!(seen.len(), tiles.len(), "seed {seed}: pillars split a room");
            }
        }
        assert!(large > 100, "large rooms are common ({large})");
        assert!((1..=4).all(|n| blocks_seen.contains(&n)), "1 to 4 pillars turn up: {blocks_seen:?}");
    }

    #[test]
    fn the_same_seed_gives_the_same_floor() {
        let (a, b) = (generate(Theme::Halls, &mut Rng::new(7)), generate(Theme::Halls, &mut Rng::new(7)));
        assert_eq!(a.rooms, b.rooms);
        assert_eq!(a.doors, b.doors);
        assert_eq!((a.start, a.stairs), (b.start, b.stairs));
        let c = generate(Theme::Halls, &mut Rng::new(8));
        assert_ne!(a.rooms, c.rooms);
    }

    #[test]
    fn stairs_are_in_the_room_farthest_from_the_start() {
        for seed in 0..50 {
            let lay = generate(Theme::Halls, &mut Rng::new(seed));
            assert_ne!(lay.start_room, lay.stairs_room);
            assert_eq!(lay.map.tile(lay.stairs.0, lay.stairs.1), Tile::Stairs);
            assert!(lay.rooms[lay.start_room].contains(lay.start));
            assert!(lay.rooms[lay.stairs_room].contains(lay.stairs));
            let steps = walk_distances(&lay.map, lay.start);
            let d = |i: usize| steps[lay.map.index(lay.rooms[i].center()).unwrap()].unwrap();
            for i in 0..lay.rooms.len() {
                if i != lay.start_room {
                    assert!(d(i) <= d(lay.stairs_room), "seed {seed}");
                }
            }
        }
    }
}

#[cfg(test)]
mod show {
    use super::*;

    /// Print a few floors: `cargo test show_floors -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn show_floors() {
        for (seed, theme) in (0..2).flat_map(|s| Theme::ALL.map(|t| (s, t))) {
            let lay = generate(theme, &mut Rng::new(seed));
            println!(
                "{} seed {seed}: {}x{}, {} rooms, {} doors",
                theme.name(),
                lay.map.width,
                lay.map.height,
                lay.rooms.len(),
                lay.doors.len()
            );
            for y in 0..lay.map.height {
                let row: String = (0..lay.map.width)
                    .map(|x| {
                        if (x, y) == lay.start {
                            '@'
                        } else if lay.map.tile(x, y) == Tile::Deep {
                            '='
                        } else {
                            lay.map.tile(x, y).glyph()
                        }
                    })
                    .collect();
                println!("{row}");
            }
        }
    }
}
