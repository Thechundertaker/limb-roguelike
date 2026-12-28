//! The six rooms of the conquerors' ship, round its bridge (`alien_places`):
//! one at each end and four in a row below it. They are dug when their doors
//! open (`game::ship`). Sizes and furniture are a GUESS.

use super::*;

/// Tiles of rock round the bridge, for the rooms to be dug in.
pub(super) const RIM: i32 = 10;
/// Rooms below the bridge, how high all six are, and how wide those at its ends.
const BELOW: i32 = 4;
const CABIN_HEIGHT: i32 = 5;
const END_WIDTH: i32 = 7;

/// What a room of the ship is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cabin {
    Barracks,
    Armoury,
    MapRoom,
    TrophyHall,
    Cell,
    Quarters,
}

impl Cabin {
    pub const ALL: [Cabin; 6] =
        [Cabin::Barracks, Cabin::Armoury, Cabin::MapRoom, Cabin::TrophyHall, Cabin::Cell, Cabin::Quarters];

    /// What stands on tile `(i, j)` of a room `w` wide. Nothing stands in its
    /// middle row and column, where the ways in lead.
    fn furniture(self, i: i32, j: i32, w: i32) -> Option<Tile> {
        let (back, side) = (j == CABIN_HEIGHT - 1, i == 0 || i == w - 1);
        if j == CABIN_HEIGHT / 2 || i == w / 2 {
            return None;
        }
        match self {
            Cabin::Barracks => ((back || j == 0) && i % 2 == 0).then_some(Tile::Bed),
            Cabin::Armoury => side.then_some(Tile::Rack),
            Cabin::MapRoom => (back && !side).then_some(Tile::Machine),
            Cabin::TrophyHall => (back && !side).then_some(Tile::Bone),
            Cabin::Cell => match (i, j) {
                (_, 1) => Some(Tile::Bars),
                (0, 0) => Some(Tile::Bed),
                _ => None,
            },
            Cabin::Quarters => match (i, back) {
                (0, true) => Some(Tile::Bed),
                (1, true) => Some(Tile::Rack),
                _ => None,
            },
        }
    }
}

/// Where the rooms and their doors go round the bridge, in `Cabin::ALL`'s order.
fn plan(bridge: &Room) -> Vec<(Room, (i32, i32))> {
    let across = bridge.y + bridge.h / 2;
    let end = |x| Room::rect(x, across - CABIN_HEIGHT / 2, END_WIDTH, CABIN_HEIGHT);
    let below = bridge.y + bridge.h;
    // A room's floor is never wider than its rows have bits.
    let long = bridge.w.min(u32::BITS as i32);
    let wide = (long - (BELOW - 1)) / BELOW;
    let row = (0..BELOW).map(|i| {
        let x = bridge.x + i * (wide + 1);
        (Room::rect(x, below + 1, wide, CABIN_HEIGHT), (x + wide / 2, below))
    });
    let ends = [
        (end(bridge.x - 1 - END_WIDTH), (bridge.x - 1, across)),
        (end(bridge.x + long + 1), (bridge.x + long, across)),
    ];
    row.chain(ends).collect()
}

/// Dig the rooms of the ship round its bridge and furnish them. Gives them in
/// `Cabin::ALL`'s order, or none where the map has no space for them (a run
/// saved on the bridge before the ship had any).
pub fn open_cabins(map: &mut Map, bridge: &Room) -> Vec<Room> {
    let plan = plan(bridge);
    let inside = |r: &Room| r.x > 0 && r.y > 0 && r.x + r.w < map.width && r.y + r.h < map.height;
    if !plan.iter().all(|(r, _)| inside(r)) {
        return Vec::new();
    }
    let mut rooms = Vec::new();
    for (cabin, (mut room, door)) in Cabin::ALL.into_iter().zip(plan) {
        map.set(door.0, door.1, Tile::Floor);
        for (x, y) in room.tiles() {
            let what = cabin.furniture(x - room.x, y - room.y, room.w);
            map.set(x, y, what.unwrap_or(Tile::Floor));
            if what.is_some() {
                room.remove((x, y));
            }
        }
        rooms.push(room);
    }
    rooms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_rooms_open_off_the_bridge_and_every_tile_can_be_reached() {
        for seed in 0..200 {
            let mut lay = generate(Theme::FinalOffer, &mut Rng::new(seed));
            let bridge = lay.rooms[0];
            let floor = |map: &Map| walk_distances(map, lay.start).iter().flatten().count();
            let before = floor(&lay.map);
            assert_eq!(before, bridge.tiles().len(), "seed {seed}: nothing shows before");
            let rooms = open_cabins(&mut lay.map, &bridge);
            assert_eq!(rooms.len(), Cabin::ALL.len());
            let tiles: usize = rooms.iter().map(|r| r.tiles().len()).sum();
            assert_eq!(floor(&lay.map), before + tiles + rooms.len(), "seed {seed}: the rooms and six doors");
            assert!(rooms.iter().all(|r| r.tiles().len() >= 20));
        }
    }

    #[test]
    fn a_map_without_space_keeps_its_walls() {
        let bridge = Room::rect(2, 2, 31, 11);
        let mut map = Map::solid(35, 15);
        assert!(open_cabins(&mut map, &bridge).is_empty());
        assert!(map.tiles_of(Tile::Floor).is_empty());
    }
}
