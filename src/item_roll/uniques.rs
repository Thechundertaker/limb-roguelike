//! The unique items.

use super::*;

pub struct UniqueDef {
    pub name: &'static str,
    pub base: &'static GearDef,
    pub material: Option<Material>,
    pub source: Option<Species>,
    pub affixes: &'static [Affix],
    pub cursed: bool,
}

/// One of each per run at most; `UNIQUE_CHANCE` per floor from
/// `UNIQUE_FLOOR` that one replaces a room's gear; never on enemies.
pub static UNIQUES: [UniqueDef; 8] = [
    UniqueDef {
        name: "Grafter's Kiss",
        base: &crate::items::KNIFE,
        material: Some(Material::Steel),
        source: None,
        affixes: &[Affix::Grafters, Affix::Bonding, Affix::Keen],
        cursed: false,
    },
    UniqueDef {
        name: "The Moulted Shell",
        base: &crate::items::CUIRASS,
        material: Some(Material::Chitin),
        source: Some(Species::Crab),
        affixes: &[Affix::Moulting, Affix::Sturdy, Affix::Thorned],
        cursed: false,
    },
    UniqueDef {
        name: "Mulchmaw",
        base: &crate::items::WARHAMMER,
        material: Some(Material::Bone),
        source: None,
        affixes: &[Affix::Harvesting, Affix::Harvesting, Affix::Leeching],
        cursed: true,
    },
    UniqueDef {
        name: "Hydra's Coil",
        base: &crate::items::WHIP,
        material: Some(Material::Scale),
        source: None,
        affixes: &[Affix::Venomous, Affix::Regrowing],
        cursed: false,
    },
    UniqueDef {
        name: "Stormcaller",
        base: &crate::items::CROSSBOW,
        material: Some(Material::Steel),
        source: None,
        affixes: &[Affix::Element(Element::Lightning), Affix::Volley, Affix::QuickLoading],
        cursed: false,
    },
    UniqueDef {
        name: "The Wandering Eye",
        base: &crate::items::MASK,
        material: None,
        source: None,
        affixes: &[Affix::Watchful, Affix::Watchful, Affix::Focused, Affix::Hushed],
        cursed: false,
    },
    UniqueDef {
        name: "Five Phases Ring",
        base: &crate::items::RING,
        material: None,
        source: None,
        affixes: &[
            Affix::Element(Element::Wood),
            Affix::Element(Element::Fire),
            Affix::Element(Element::Earth),
            Affix::Element(Element::Metal),
            Affix::Element(Element::Water),
        ],
        cursed: false,
    },
    UniqueDef {
        name: "Anvil of the Deep",
        base: &crate::items::TOWER_SHIELD,
        material: Some(Material::Iron),
        source: None,
        affixes: &[Affix::Element(Element::Water), Affix::Sturdy, Affix::Deflecting],
        cursed: false,
    },
];

/// Chance per floor that a unique replaces one room's gear (GUESS).
pub const UNIQUE_CHANCE: i32 = 5;
/// First floor a unique can appear on.
pub const UNIQUE_FLOOR: u32 = 5;

/// Make the unique `u` as an item made on `floor`.
pub fn unique_gear(id: GearId, u: &UniqueDef, floor: u32) -> Gear {
    let roll = Roll {
        material: u.material,
        make: Make::Worked,
        floor: floor.max(1),
        affixes: u.affixes.iter().map(|a| AffixRoll { affix: *a, downside: None }).collect(),
        element: None,
        source: u.source,
        cursed: u.cursed,
        known: false,
        unique: Some(u.name),
    };
    Gear::rolled(id, u.base, roll)
}
