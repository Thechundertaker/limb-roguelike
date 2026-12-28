//! The map: tiles, line of sight and distance.

/// The hand-made test map. `#` is wall, anything else is floor; `@` marks the
/// player's start. Short lines are padded with wall and the outer edge is
/// always wall.
pub const MAP_ASCII: &str = "\
############################################################
#..........#...............................#...............#
#..........#...............................#...............#
#..........#.......####.......####.........#.....#####.....#
#..@.......#.......####.......####.................#.......#
#..........#.......####.......####.........#.......#.......#
#..........................................#.....#####.....#
#..........#...............................#...............#
#..........#...............................#...............#
######.#############.#######################.....###########
#...........#..............#...............................#
#...........#..............#...............................#
#...........#..............#.........#............#........#
#...........#..............#.........#............#........#
#..........................#.........##############........#
#...........#..............#...............................#
#...........#..............#...............................#
#...........#.....#....#...#####.#####.....................#
#...........#..............#...........#.........#....#....#
###########.#..............#...........#...................#
#...........#.....#....#...#...........#.........#....#....#
#...........#..............#...........#...................#
#..........................................................#
#...........#..............#...........#...................#
############################################################";

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Tile {
    Wall,
    Floor,
    /// The stairs down to the next floor. Walkable.
    Stairs,
    /// A closed door, only in the tutorial. As solid as a wall; it opens by
    /// turning into floor.
    Door,
    /// The one-way way into a boss's arena: a walker who steps onto it is
    /// through, and it shuts (`game::boss_floor`). Nobody sees past it.
    Gate,
    /// A tomb (Crypts) and a tree (Wilds): solid, like a pillar.
    Tomb,
    Tree,
    /// A grass stem (Undergrowth) and a heap of the fallen (Battlefield):
    /// solid too.
    Stem,
    Heap,
    /// Water anyone can wade through, slowly.
    Shallow,
    /// Water only swimmers and fliers can cross.
    Deep,
    /// A drop only fliers can cross. Nobody falls in (Chig).
    Chasm,
    /// A shrine's altar. Anyone can step onto it.
    Altar,
    /// A graft room's operating table. Anyone can step onto it.
    Table,
    /// Tall plants (Overgrown): anyone walks through them, but sight and
    /// shots don't pass.
    Plants,
    /// Embers (Foundry): anyone can be on them, but they burn
    /// (`game::terrain`), so most creatures walk round (`Moves::wary`).
    Embers,
    /// A spring (Sacred Grove): water like the shallows, which it becomes
    /// once it has healed someone (`game::springs`).
    Spring,
    /// Iron bars (Menagerie): nobody gets through, but sight and shots do.
    Bars,
    /// Tar (Tar Pits): anyone can wade in it, very slowly unless they fly.
    Tar,
    /// The altar block of a Temple's hall: solid, like a pillar, and nothing
    /// to give. (`Altar` is a shrine's.)
    HighAltar,
    /// A giant rib (Tar Pits), a bed and a weapon rack (Stronghold) and a
    /// bench (Laboratory): solid, like a pillar.
    Bone,
    Bed,
    Rack,
    Bench,
    /// Broken glass (Laboratory): floor, but for its looks.
    Glass,
    /// A bed of flowers (Paradise): floor, but for its looks.
    Flowers,
    /// An egg in an arthropod boss's arena: solid until it hatches or the
    /// player smashes it (`game::boss_gimmicks`).
    Egg,
    /// A pillar that a dinosaur boss's charge breaks (`game::boss_gimmicks`).
    /// Pillars elsewhere are walls.
    Pillar,
    /// A weapon rack with something on it, in a humanoid boss's arena.
    StockedRack,
    /// A plate with an element, in an oddity boss's arena: floor.
    Plate,
    /// A camera in the wall of The proof, which says what the aliens say about
    /// the player (`game::alien_speech`): as solid as the wall.
    Camera,
    /// Machinery to hide behind in Freedom's hall: solid, like a pillar.
    Machine,
    /// The one at the great window of the conquerors' bridge
    /// (`game::open_war`).
    Console,
    /// The glass the aliens watch Freedom through, all round the hall. The
    /// player doesn't see past it.
    Window,
    /// A web between two pillars (Webs): holds whoever steps in but for those
    /// on arthropod legs (`game::webs`), so most walk round (`Moves::wary`).
    Web,
    /// A low tunnel through the rock between two rooms (Warren): only small
    /// bodies fit. Nobody sees or shoots through it.
    Tunnel,
    /// Tall plants that something big walked down (Jungle): open ground until
    /// they stand up again (`game::jungle`).
    Trampled,
    /// The door of a cell (Prison), standing open: floor, but for its looks.
    CellDoor,
    /// A cloud that drifts across a hall (Cloudtops, `game::clouds`): anyone
    /// walks through it, but sight and shots don't pass.
    Cloud,
    /// What the Bramble Maze has for walls: solid.
    Hedge,
    /// What the Coils have for walls: solid until the coils shift
    /// (`game::coils`).
    Coil,
    /// A conveyor belt (Receiving): it carries whoever stands on it along
    /// while its drive runs (`game::trial::belts`).
    Belt(Heading),
    /// A sealed crate (Receiving): solid until it opens.
    Crate,
    /// A strip of floor that something heavy comes down on (Mulch Works,
    /// `game::trial::crushers`).
    Crusher,
    /// A way through the rock between two rooms (Mulch Works): only small
    /// bodies fit, as in a `Tunnel`.
    Filter,
    /// What a floor under the trial runs on, and the same once it is stopped
    /// (`game::trial`): solid.
    MainMachine,
    StoppedMachine,
    /// Solid things of single floors under the trial: a shelf (Cold Stores),
    /// a mouth of the line (Megaforge) and a coil that lightning jumps from
    /// (Power Plant).
    Shelf,
    Chute,
    PowerCoil,
}

/// Which way a belt runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Heading {
    North,
    East,
    South,
    West,
}

impl Heading {
    pub const ALL: [Heading; 4] = [Heading::North, Heading::East, Heading::South, Heading::West];

    pub fn step(self) -> (i32, i32) {
        match self {
            Heading::North => (0, -1),
            Heading::East => (1, 0),
            Heading::South => (0, 1),
            Heading::West => (-1, 0),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Heading::North => "up",
            Heading::East => "to the right",
            Heading::South => "down",
            Heading::West => "to the left",
        }
    }
}

/// What a body can cross besides plain ground (`Body::moves`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Moves {
    pub swims: bool,
    pub flies: bool,
    /// It is small enough for a low tunnel.
    pub fits_tunnels: bool,
    /// It keeps off embers and webs. Not something a body can or can't do, but how
    /// it picks its way: only `Game::ways` sets it, for path searches.
    pub wary: bool,
}

impl Moves {
    pub const ON_FOOT: Moves = Moves { swims: false, flies: false, fits_tunnels: false, wary: false };

    /// Whether it wades through shallow water like anyone on foot.
    pub fn wades(self) -> bool {
        !self.swims && !self.flies
    }

    /// The same body picking its way round embers and webs.
    pub fn wary(self) -> Moves {
        Moves { wary: true, ..self }
    }

    /// The same body not minding embers or webs.
    pub fn bold(self) -> Moves {
        Moves { wary: false, ..self }
    }

    /// What either of two bodies can cross.
    pub fn or(self, other: Moves) -> Moves {
        Moves {
            swims: self.swims || other.swims,
            flies: self.flies || other.flies,
            fits_tunnels: self.fits_tunnels || other.fits_tunnels,
            wary: self.wary && other.wary,
        }
    }
}

impl Tile {
    pub fn glyph(self) -> char {
        match self {
            Tile::Wall => '#',
            Tile::Floor => '.',
            Tile::Stairs => '>',
            Tile::Door | Tile::Gate | Tile::CellDoor => '+',
            // Not letters, which are creatures: a cross on its base, and
            // a trunk with branches.
            Tile::Tomb => '\u{b1}',
            Tile::Tree => '\u{a5}',
            // A cut stalk from above (an upright one looks like an i), and a
            // tangle.
            Tile::Stem => '\u{b0}',
            Tile::Heap => '\u{a7}',
            Tile::Shallow | Tile::Deep => '-',
            Tile::Chasm => ':',
            Tile::Altar => '_',
            Tile::Table => '\u{af}',
            Tile::Plants => '\u{a6}',
            Tile::Embers => '^',
            Tile::Spring => '\u{a4}',
            Tile::Bars => '|',
            Tile::Tar => '-',
            // Two candles.
            Tile::HighAltar => '\u{a8}',
            Tile::Bone => '\u{bb}',
            Tile::Bed => '\u{ac}',
            Tile::Rack => '\u{b6}',
            Tile::Bench => '\u{f7}',
            Tile::Glass | Tile::Flowers => '"',
            Tile::Egg => '0',
            Tile::Pillar => '#',
            Tile::StockedRack => '\u{b6}',
            Tile::Plate => '_',
            Tile::Camera => '\u{a9}',
            Tile::Machine | Tile::Console => '\u{d7}',
            Tile::Window => '#',
            // Threads that cross, and a low arch.
            Tile::Web => 'x',
            Tile::Tunnel => 'n',
            Tile::Trampled => ',',
            // A puff, thorns as thick as a wall, and a scale.
            Tile::Cloud => '\u{ba}',
            Tile::Hedge => '#',
            Tile::Coil => '(',
            // The map draws which way it runs on top.
            Tile::Belt(_) => '=',
            Tile::Crate => '\u{a4}',
            Tile::Crusher => '\u{af}',
            Tile::Shelf => '\u{b1}',
            Tile::Chute => '\u{b7}',
            Tile::PowerCoil => '\u{a7}',
            Tile::Filter => 'n',
            Tile::MainMachine | Tile::StoppedMachine => '\u{d8}',
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Tile::Wall => "Wall",
            Tile::Floor => "Floor",
            Tile::Stairs => "Stairs down",
            Tile::Door => "Closed door",
            Tile::Gate => "Arena gate",
            Tile::Tomb => "Tomb",
            Tile::Tree => "Tree",
            Tile::Stem => "Grass stem",
            Tile::Heap => "Heap of the fallen",
            Tile::Shallow => "Shallow water",
            Tile::Deep => "Deep water",
            Tile::Chasm => "Chasm",
            Tile::Altar => "Altar",
            Tile::Table => "Operating table",
            Tile::Plants => "Tall plants",
            Tile::Embers => "Embers",
            Tile::Spring => "Spring",
            Tile::Bars => "Iron bars",
            Tile::Tar => "Tar",
            Tile::HighAltar => "High altar",
            Tile::Bone => "Giant bone",
            Tile::Bed => "Bed",
            Tile::Rack => "Weapon rack",
            Tile::Bench => "Workbench",
            Tile::Glass => "Broken glass",
            Tile::Flowers => "Flowers",
            Tile::Egg => "Egg",
            Tile::Pillar => "Stone pillar",
            Tile::StockedRack => "Stocked weapon rack",
            Tile::Plate => "Glowing plate",
            Tile::Camera => "Camera",
            Tile::Machine => "Strange machine",
            Tile::Console => "Console",
            Tile::Window => "Dark glass",
            Tile::Web => "Web",
            Tile::Tunnel => "Low tunnel",
            Tile::Trampled => "Flattened plants",
            Tile::CellDoor => "Cell door",
            Tile::Cloud => "Cloud",
            Tile::Hedge => "Thorn hedge",
            Tile::Coil => "Wall of scales",
            Tile::Belt(_) => "Conveyor belt",
            Tile::Crate => "Sealed crate",
            Tile::Crusher => "Crusher",
            Tile::Shelf => "Cold shelf",
            Tile::Chute => "Mouth of the line",
            Tile::PowerCoil => "Power coil",
            Tile::Filter => "Filter",
            Tile::MainMachine => "Main machine",
            Tile::StoppedMachine => "Stopped machine",
        }
    }

    pub fn is_water(self) -> bool {
        matches!(self, Tile::Shallow | Tile::Deep | Tile::Spring)
    }

    /// Whether it is water one can wade through, a spring included.
    pub fn is_shallow(self) -> bool {
        matches!(self, Tile::Shallow | Tile::Spring)
    }

    /// Whether it is a gap: not solid, but not for just any walker. Nothing
    /// stays lying on one.
    pub fn is_gap(self) -> bool {
        matches!(self, Tile::Deep | Tile::Chasm | Tile::Tunnel | Tile::Filter)
    }

    /// Whether a body that moves like this can be on the tile.
    pub fn holds(self, moves: Moves) -> bool {
        match self {
            Tile::Wall
            | Tile::Door
            | Tile::Tomb
            | Tile::Tree
            | Tile::Stem
            | Tile::Heap
            | Tile::Bars
            | Tile::HighAltar
            | Tile::Bone
            | Tile::Bed
            | Tile::Rack
            | Tile::Bench
            | Tile::Egg
            | Tile::Pillar
            | Tile::StockedRack
            | Tile::Camera
            | Tile::Machine
            | Tile::Console
            | Tile::Window
            | Tile::Hedge
            | Tile::Coil
            | Tile::Crate
            | Tile::MainMachine
            | Tile::StoppedMachine
            | Tile::Shelf
            | Tile::Chute
            | Tile::PowerCoil => false,
            Tile::Floor
            | Tile::Plate
            | Tile::Stairs
            | Tile::Shallow
            | Tile::Altar
            | Tile::Table
            | Tile::Plants
            | Tile::Spring
            | Tile::Tar
            | Tile::Glass
            | Tile::Flowers
            | Tile::Trampled
            | Tile::CellDoor
            | Tile::Cloud
            | Tile::Belt(_)
            | Tile::Crusher
            | Tile::Gate => true,
            Tile::Embers | Tile::Web => !moves.wary,
            Tile::Deep => moves.swims || moves.flies,
            Tile::Chasm => moves.flies,
            Tile::Tunnel | Tile::Filter => moves.fits_tunnels,
        }
    }

    /// Whether nothing at all gets onto it, thrown or flying. Not the same
    /// as what stops sight and shots (`is_open`): tall plants aren't solid,
    /// and bars are.
    pub fn is_solid(self) -> bool {
        match self {
            Tile::Wall
            | Tile::Door
            | Tile::Tomb
            | Tile::Tree
            | Tile::Stem
            | Tile::Heap
            | Tile::Bars
            | Tile::HighAltar
            | Tile::Bone
            | Tile::Bed
            | Tile::Rack
            | Tile::Bench
            | Tile::Egg
            | Tile::Pillar
            | Tile::StockedRack
            | Tile::Camera
            | Tile::Machine
            | Tile::Console
            | Tile::Window
            | Tile::Hedge
            | Tile::Coil
            | Tile::Crate
            | Tile::MainMachine
            | Tile::StoppedMachine
            | Tile::Shelf
            | Tile::Chute
            | Tile::PowerCoil => true,
            Tile::Floor
            | Tile::Plate
            | Tile::Stairs
            | Tile::Shallow
            | Tile::Deep
            | Tile::Chasm
            | Tile::Altar
            | Tile::Table
            | Tile::Plants
            | Tile::Embers
            | Tile::Spring
            | Tile::Tar
            | Tile::Glass
            | Tile::Flowers
            | Tile::Web
            | Tile::Tunnel
            | Tile::Trampled
            | Tile::CellDoor
            | Tile::Cloud
            | Tile::Belt(_)
            | Tile::Crusher
            | Tile::Filter
            | Tile::Gate => false,
        }
    }

    /// Whether sight and shots pass over it.
    pub fn is_open(self) -> bool {
        self == Tile::Bars
            || !self.is_solid()
                && !matches!(self, Tile::Plants | Tile::Cloud | Tile::Gate | Tile::Tunnel | Tile::Filter)
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Map {
    pub width: i32,
    pub height: i32,
    tiles: Vec<Tile>,
    /// Floor tiles with no way to them on foot (at most one small islet a
    /// floor, `mapgen`).
    #[serde(default)]
    pub islets: Vec<(i32, i32)>,
}

/// The longest side a room's bounding box can have (its tile mask is one
/// `u32` of bits per row, and `ROOM_SIDE_LIMIT` rows).
pub const ROOM_SIDE_LIMIT: usize = 20;

/// A room: a bounding box `x..x + w` by `y..y + h` and which tiles inside
/// it are the room's floor. A rectangle fills its box; circles,
/// triangles and rough outlines are carved inside it, and pillars are holes in the floor.
/// Everything that asks about a room (`contains`, `tiles`, `center`,
/// `distance_to`, `area`) means its floor tiles only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Room {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// Bit `i` of `rows[j]`: the tile at `(x + i, y + j)` is floor.
    rows: [u32; ROOM_SIDE_LIMIT],
}

impl Room {
    /// A rectangular room that fills its box (sides up to `ROOM_SIDE_LIMIT`).
    pub const fn rect(x: i32, y: i32, w: i32, h: i32) -> Room {
        let mut rows = [0u32; ROOM_SIDE_LIMIT];
        let mut j = 0;
        while j < h as usize && j < ROOM_SIDE_LIMIT {
            rows[j] = if w >= 32 { u32::MAX } else { (1u32 << w) - 1 };
            j += 1;
        }
        Room { x, y, w, h, rows }
    }

    /// A room whose floor is the tiles of its box that `floor(i, j)`
    /// accepts (`i`, `j` count from the box's top left corner).
    pub fn shaped(x: i32, y: i32, w: i32, h: i32, floor: impl Fn(i32, i32) -> bool) -> Room {
        let mut room = Room { x, y, w, h, rows: [0; ROOM_SIDE_LIMIT] };
        for j in 0..h.min(ROOM_SIDE_LIMIT as i32) {
            for i in 0..w.min(32) {
                if floor(i, j) {
                    room.rows[j as usize] |= 1 << i;
                }
            }
        }
        room
    }

    /// Take a tile out of the room's floor (a pillar).
    pub fn remove(&mut self, pos: (i32, i32)) {
        if self.contains(pos) {
            self.rows[(pos.1 - self.y) as usize] &= !(1 << (pos.0 - self.x));
        }
    }

    /// Make a tile of the room's box its floor (a pillar that is gone).
    pub fn add(&mut self, pos: (i32, i32)) {
        if self.in_box(pos) && pos.0 - self.x < 32 && pos.1 - self.y < ROOM_SIDE_LIMIT as i32 {
            self.rows[(pos.1 - self.y) as usize] |= 1 << (pos.0 - self.x);
        }
    }

    /// The same room moved by `(dx, dy)`.
    pub fn moved(mut self, dx: i32, dy: i32) -> Room {
        self.x += dx;
        self.y += dy;
        self
    }

    /// Whether a tile is one of the room's floor tiles.
    pub fn contains(&self, pos: (i32, i32)) -> bool {
        let (i, j) = (pos.0 - self.x, pos.1 - self.y);
        i >= 0
            && j >= 0
            && i < self.w.min(32)
            && j < self.h.min(ROOM_SIDE_LIMIT as i32)
            && self.rows[j as usize] >> i & 1 == 1
    }

    /// Whether a tile is inside the room's bounding box.
    pub fn in_box(&self, pos: (i32, i32)) -> bool {
        pos.0 >= self.x && pos.0 < self.x + self.w && pos.1 >= self.y && pos.1 < self.y + self.h
    }

    /// How many floor tiles the room has.
    pub fn area(&self) -> i32 {
        self.rows.iter().map(|r| r.count_ones() as i32).sum()
    }

    /// The room's floor tile nearest the middle of its box (the middle
    /// itself for a rectangle; a triangle's middle can be rock, and a
    /// pillar can stand there).
    pub fn center(&self) -> (i32, i32) {
        let mid = (self.x + self.w / 2, self.y + self.h / 2);
        // The usual case, at once: the middle is floor.
        if self.contains(mid) {
            return mid;
        }
        // Else the nearest floor tile, the first in row order on a tie.
        let mut best = (i32::MAX, mid);
        for j in 0..self.h.min(ROOM_SIDE_LIMIT as i32) {
            let mut bits = self.rows[j as usize];
            while bits != 0 {
                let i = bits.trailing_zeros() as i32;
                bits &= bits - 1;
                let t = (self.x + i, self.y + j);
                let d = (t.0 - mid.0).pow(2) + (t.1 - mid.1).pow(2);
                if d < best.0 {
                    best = (d, t);
                }
            }
        }
        best.1
    }

    /// Every floor tile of the room, row by row.
    pub fn tiles(&self) -> Vec<(i32, i32)> {
        (self.y..self.y + self.h)
            .flat_map(|y| (self.x..self.x + self.w).map(move |x| (x, y)))
            .filter(|t| self.contains(*t))
            .collect()
    }

    /// Steps from a tile to the nearest floor tile of the room (0 inside it).
    pub fn distance_to(&self, pos: (i32, i32)) -> i32 {
        if self.contains(pos) {
            return 0;
        }
        let mut best = i32::MAX;
        for j in 0..self.h.min(ROOM_SIDE_LIMIT as i32) {
            let dy = (self.y + j - pos.1).abs();
            if dy >= best {
                continue;
            }
            let mut bits = self.rows[j as usize];
            while bits != 0 {
                let i = bits.trailing_zeros() as i32;
                bits &= bits - 1;
                best = best.min(dy.max((self.x + i - pos.0).abs()));
            }
        }
        best
    }
}

impl Map {
    /// A map of solid wall, for the floor generator to dig into.
    pub fn solid(width: i32, height: i32) -> Map {
        Map { width, height, tiles: vec![Tile::Wall; (width * height) as usize], islets: Vec::new() }
    }

    /// Whether it has a tile for every place on it (`crate::save` checks).
    pub fn is_whole(&self) -> bool {
        self.width > 0 && self.height > 0 && self.tiles.len() == (self.width * self.height) as usize
    }

    /// Set a tile. The outer edge always stays wall.
    pub fn set(&mut self, x: i32, y: i32, tile: Tile) {
        if x > 0 && y > 0 && x < self.width - 1 && y < self.height - 1 {
            self.tiles[(y * self.width + x) as usize] = tile;
        }
    }

    /// Turn all the rock into another solid tile, the outer edge too.
    pub fn rewall(&mut self, tile: Tile) {
        debug_assert!(tile.is_solid(), "the edge must stay closed");
        for t in self.tiles.iter_mut().filter(|t| **t == Tile::Wall) {
            *t = tile;
        }
    }

    /// Index of a tile in a per-tile list (`Game::visible`), row by row.
    pub fn index(&self, pos: (i32, i32)) -> Option<usize> {
        self.in_bounds(pos.0, pos.1).then(|| (pos.1 * self.width + pos.0) as usize)
    }

    /// Build a map from ASCII art. Returns the map and the `@` start, if any.
    pub fn from_ascii(art: &str) -> (Map, Option<(i32, i32)>) {
        let lines: Vec<&str> = art.lines().collect();
        let height = lines.len() as i32;
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
        let mut tiles = vec![Tile::Wall; (width * height) as usize];
        let mut start = None;
        for (y, line) in lines.iter().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                let (x, y) = (x as i32, y as i32);
                let edge = x == 0 || y == 0 || x == width - 1 || y == height - 1;
                let tile = if ch == '#' || edge { Tile::Wall } else { Tile::Floor };
                tiles[(y * width + x) as usize] = tile;
                if ch == '@' {
                    start = Some((x, y));
                }
            }
        }
        (Map { width, height, tiles, islets: Vec::new() }, start)
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    pub fn tile(&self, x: i32, y: i32) -> Tile {
        self.index((x, y)).map_or(Tile::Wall, |i| self.tiles[i])
    }

    /// Whether a tile can be stood on by anyone, on foot. What a body may
    /// stand on is a different question from what can be seen past
    /// (`is_open`), from what lets things through (`is_solid`), and from
    /// what this body can cross (`holds`): ask the one you mean. Embers
    /// count: anyone can be on them.
    pub fn is_walkable(&self, x: i32, y: i32) -> bool {
        self.holds((x, y), Moves::ON_FOOT)
    }

    /// Whether a body that moves like this can be on a tile.
    pub fn holds(&self, pos: (i32, i32), moves: Moves) -> bool {
        self.tile(pos.0, pos.1).holds(moves)
    }

    /// Whether a tile is solid: a wall, pillar, tomb, tree and the like.
    pub fn is_solid(&self, pos: (i32, i32)) -> bool {
        self.tile(pos.0, pos.1).is_solid()
    }

    /// Whether there are embers on a tile.
    pub fn is_embers(&self, pos: (i32, i32)) -> bool {
        self.tile(pos.0, pos.1) == Tile::Embers
    }

    /// Whether sight and shots pass over a tile: nothing solid is on it but
    /// bars, and no tall plants.
    pub fn is_open(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_open()
    }

    /// Whether a tile is walkable and joined on foot to the rest of the
    /// floor: not an islet.
    pub fn is_mainland(&self, pos: (i32, i32)) -> bool {
        self.is_walkable(pos.0, pos.1) && !self.islets.contains(&pos)
    }

    /// Every tile of this kind, row by row.
    pub fn tiles_of(&self, tile: Tile) -> Vec<(i32, i32)> {
        let at = |i: usize| (i as i32 % self.width, i as i32 / self.width);
        (0..self.tiles.len()).filter(|i| self.tiles[*i] == tile).map(at).collect()
    }

    /// Whether there are bars anywhere on the map.
    pub fn has_bars(&self) -> bool {
        self.tiles.contains(&Tile::Bars)
    }

    /// Whether anything on the map is closed to walkers but not solid.
    pub fn has_gaps(&self) -> bool {
        self.tiles.iter().any(|t| t.is_gap())
    }

    /// Whether there are webs anywhere on the map.
    pub fn has_webs(&self) -> bool {
        self.tiles.contains(&Tile::Web)
    }

    /// Whether there are embers anywhere on the map.
    pub fn has_embers(&self) -> bool {
        self.tiles.contains(&Tile::Embers)
    }

    /// Steps from every tile to the nearest mainland tile, over anything
    /// that isn't solid (-1 for solid tiles).
    pub fn ground_steps(&self) -> Vec<i32> {
        let mut out = vec![-1; self.tiles.len()];
        let mut queue = std::collections::VecDeque::new();
        for i in 0..self.tiles.len() as i32 {
            let pos = (i % self.width, i / self.width);
            if self.is_mainland(pos) {
                out[i as usize] = 0;
                queue.push_back(pos);
            }
        }
        while let Some((x, y)) = queue.pop_front() {
            let d = out[(y * self.width + x) as usize];
            for next in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy))) {
                if self.is_solid(next) {
                    continue;
                }
                let n = (next.1 * self.width + next.0) as usize;
                if out[n] < 0 {
                    out[n] = d + 1;
                    queue.push_back(next);
                }
            }
        }
        out
    }

    /// True if nothing solid but bars and no tall plants block a straight line between
    /// the two tiles. Whoever stands in plants is seen from the tiles next to
    /// them, and from further only at the edge of a patch.
    /// The same answer whichever end asks: the line is tried from both
    /// ends, since the two can pass a corner on different sides.
    pub fn line_of_sight(&self, from: (i32, i32), to: (i32, i32)) -> bool {
        self.line_clear(from, to) || self.line_clear(to, from)
    }

    /// Whether a leap in a straight line gets from one tile to the other: a
    /// line of sight with no bars across it.
    pub fn leap_clear(&self, from: (i32, i32), to: (i32, i32)) -> bool {
        let clear = |a, b| line_tiles(a, b).all(|(x, y)| self.is_open(x, y) && !self.is_solid((x, y)));
        clear(from, to) || clear(to, from)
    }

    fn line_clear(&self, from: (i32, i32), to: (i32, i32)) -> bool {
        // The end tiles themselves never block.
        line_tiles(from, to).all(|(x, y)| self.is_open(x, y))
    }
}

/// The tiles strictly between two tiles on the straight line from `from`
/// to `to` (Bresenham), nearest `from` first.
fn line_tiles(from: (i32, i32), to: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    let (mut x, mut y) = from;
    let (dx, dy) = ((to.0 - x).abs(), -(to.1 - y).abs());
    let (sx, sy) = (if x < to.0 { 1 } else { -1 }, if y < to.1 { 1 } else { -1 });
    let mut err = dx + dy;
    std::iter::from_fn(move || {
        if (x, y) == to {
            return None;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
        ((x, y) != to).then_some((x, y))
    })
}

/// The tiles strictly between two tiles on the straight line a shot
/// takes (the same line `Map::line_of_sight` walks), nearest `from` first.
pub fn line_between(from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
    line_tiles(from, to).collect()
}

/// Chebyshev distance: the number of 8-directional steps between two tiles.
pub fn distance(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn a_rooms_centre_is_its_floor_tile_nearest_the_middle_of_its_box() {
        // On every room of 60 generated floors (rectangles, circles,
        // triangles, with and without pillars): the middle of the box if
        // that is floor, else the nearest floor tile, the first in row
        // order on a tie.
        let (mut off_middle, mut rooms) = (0, 0);
        for seed in 0..60 {
            let lay = crate::mapgen::generate(crate::theme::Theme::Halls, &mut Rng::new(seed));
            for r in &lay.rooms {
                let mid = (r.x + r.w / 2, r.y + r.h / 2);
                let want = r.tiles().into_iter().min_by_key(|t| (t.0 - mid.0).pow(2) + (t.1 - mid.1).pow(2)).unwrap();
                assert_eq!(r.center(), want, "seed {seed}: {r:?}");
                assert!(r.contains(r.center()) && lay.map.is_walkable(want.0, want.1), "seed {seed}");
                rooms += 1;
                off_middle += (want != mid) as i32;
            }
        }
        assert!(off_middle > 0 && off_middle < rooms, "{off_middle} of {rooms} rooms have rock in the middle");
    }

    #[test]
    fn distance_to_a_room_counts_steps_to_its_nearest_floor_tile() {
        for seed in 0..10 {
            let lay = crate::mapgen::generate(crate::theme::Theme::Halls, &mut Rng::new(seed));
            for r in &lay.rooms {
                for pos in
                    [(r.x - 3, r.y - 2), (r.x, r.y), (r.x + r.w + 4, r.y + r.h / 2), (r.x + r.w / 2, r.y + r.h + 1)]
                {
                    let want = r.tiles().into_iter().map(|t| distance(t, pos)).min().unwrap();
                    assert_eq!(r.distance_to(pos), want, "seed {seed}: {pos:?} to {r:?}");
                }
            }
        }
    }
}
