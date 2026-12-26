//! Equipment: weapons, launchers, ammo and armour (items pass 1).
//!
//! All equipment is identified. Gear lives in one of four places: on the
//! floor (`Game::floor_gear`), in the inventory (`Game::gear`), held in
//! grasping appendages (`Body::grips`), or worn on a part (`Part::armour`).
//! A launcher keeps its loaded ammo inside it (`Gear::loaded`).
//!
//! Every gear def has a size class (1 to 5). For held gear it sets how many
//! hands it needs: a weapon can be held when (biggest holding hand's grip +
//! number of extra hands) >= weapon size, so a human hand (grip 2) holds a
//! size 2 sword alone and needs a second hand for size 3.
//!
//! Numbers marked GUESS are placeholders to tune once the game is playable.

use crate::body::{Category, DamageType, PartId};

pub type GearId = PartId;

/// What a held weapon (or a launcher swung in melee) does when it hits.
/// It replaces the holding appendage's unarmed attack.
#[derive(Clone, Copy, Debug)]
pub struct MeleeDef {
    pub verb: &'static str,
    pub damage: (i32, i32),
    /// Attack size on the 1 to 5 scale, used in the hit formula.
    pub size: i32,
    pub kind: DamageType,
    /// Added to the attack's accuracy (can be negative).
    pub accuracy: i32,
}

/// Range stats of a ranged attack. Hit chance drops by `falloff` percent
/// per tile beyond the first, on top of the normal hit formula.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeDef {
    pub min: i32,
    pub max: i32,
    pub falloff: f32,
}

impl RangeDef {
    /// Whether a target `d` tiles away is within this range's reach.
    pub fn contains(self, d: i32) -> bool {
        self.min <= d && d <= self.max
    }
}

/// Default range for anything thrown that has no throw stats of its own
/// (GUESS): 1 to 6 tiles.
pub const THROW_MIN_RANGE: i32 = 1;
pub const THROW_MAX_RANGE: i32 = 6;
/// Falloff per tile per point of size for thrown things with no throw
/// stats (GUESS): a size 2 hand loses 5% a tile, a size 5 torso 12.5%.
pub const THROW_FALLOFF_PER_SIZE: f32 = 2.5;
/// Extra launcher falloff per tile per point of ammo size (GUESS, Chig
/// 21:31): size 1 arrows add 1% a tile.
pub const AMMO_FALLOFF_PER_SIZE: f32 = 1.0;

/// The default range of a thrown thing of `size` with no throw stats.
pub fn default_throw_range(size: i32) -> RangeDef {
    RangeDef { min: THROW_MIN_RANGE, max: THROW_MAX_RANGE, falloff: THROW_FALLOFF_PER_SIZE * size as f32 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmmoKind {
    Arrow,
    Stone,
    // Item generation: crossbows fire bolts, blowguns darts.
    Bolt,
    Dart,
}

impl AmmoKind {
    pub fn plural(self) -> &'static str {
        match self {
            AmmoKind::Arrow => "arrows",
            AmmoKind::Stone => "stones",
            AmmoKind::Bolt => "bolts",
            AmmoKind::Dart => "darts",
        }
    }

    /// Mulch a shot of this kind costs to make with the Make ammo action
    /// (item generation, "Ammo for mulch"; GUESS): darts and stones 2,
    /// arrows 3, bolts 4.
    pub fn mulch_cost(self) -> u32 {
        match self {
            AmmoKind::Arrow => 3,
            AmmoKind::Stone | AmmoKind::Dart => 2,
            AmmoKind::Bolt => 4,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LauncherDef {
    pub range: RangeDef,
    pub ammo: AmmoKind,
    /// Added to the shot's accuracy.
    pub accuracy: i32,
    pub verb: &'static str,
    /// Crossbows: a shot leaves it needing a turn to reload before the
    /// next one (item generation; `Gear::reloading`).
    pub reload: bool,
    /// Blowguns: the shot carries the gun's on-hit status at double
    /// chance.
    pub status_double: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct AmmoDef {
    pub kind: AmmoKind,
    pub damage: (i32, i32),
    pub damage_type: DamageType,
}

#[derive(Clone, Copy, Debug)]
pub struct ArmourDef {
    /// The category of part it goes on.
    pub fits: Category,
    /// Damage taken off every hit on the part wearing it.
    pub protection: i32,
    /// Added to the wearer's speed (plate -10; boots +5 only on a lower
    /// limb's appendage, see `boots`).
    pub speed: i32,
    /// Added to the wearer's vision (great helm -2).
    pub vision: i32,
    /// Only fits a part of at least this size (barding: 4).
    pub min_size: i32,
    /// Only fits a part whose name holds this word (tail sheath "tail",
    /// wing guard "wing"); None = any part of `fits`.
    pub fits_name: Option<&'static str>,
    /// A ring: worn under other armour, so an appendage can wear a ring
    /// and a gauntlet at once (`Part::ring`).
    pub ring: bool,
    /// Boots: +`speed` only when worn on a lower limb's appendage.
    pub boots: bool,
}

/// A held shield (item generation): held in a hand like a weapon, the hand
/// makes no attack, and every hit on the body loses `protection`.
#[derive(Clone, Copy, Debug)]
pub struct ShieldDef {
    pub protection: i32,
    /// Percent of ranged hits on the body it blocks outright.
    pub block: i32,
    /// Added to the holder's speed.
    pub speed: i32,
}

/// Special melee rules of some bases (item generation, "New base items").
#[derive(Clone, Copy, Debug, Default)]
pub struct MeleeRules {
    /// Tiles it reaches: 2 for whips and halberds.
    pub reach: i32,
    /// Protection the hit ignores (mace 1, warhammer and pick 2).
    pub ignore_protection: i32,
    /// Scythe: also hits one other adjacent foe for half damage.
    pub sweep: bool,
    /// Flail: accuracy against a target holding a shield.
    pub vs_shield_accuracy: i32,
    /// Quarterstaff: evasion while held.
    pub held_evasion: i32,
    /// Scimitar: bleed chance tiers added.
    pub bleed_tier: i32,
}

/// The creature materials a base can be made of. Worked materials (wood,
/// bronze, iron, steel) fit every rolled base.
pub type CreatureMaterials = &'static [crate::item_roll::Material];

#[derive(Debug)]
pub struct GearDef {
    pub name: &'static str,
    /// Map glyph when it lies on the floor.
    pub glyph: char,
    /// Size class 1 to 5: hands needed to hold it, and the size of the
    /// thrown attack.
    pub size: i32,
    /// HP of the item itself. Thrown weapons and fired ammo take the
    /// damage they deal and break at 0. Nothing loses durability in melee.
    pub durability: i32,
    /// Melee stats if it can be held as a weapon (launchers have a weak
    /// bash).
    pub melee: Option<MeleeDef>,
    /// Throw stats for weapons made to be thrown; None = the default
    /// throw range for its size.
    pub throw: Option<RangeDef>,
    pub launcher: Option<LauncherDef>,
    pub ammo: Option<AmmoDef>,
    pub armour: Option<ArmourDef>,
    /// Thrown damage for things made only to be thrown (a rock); None =
    /// the melee or ammo damage, or the size rule.
    pub thrown: Option<((i32, i32), DamageType)>,
    // ---- Item generation ----
    pub rules: MeleeRules,
    pub shield: Option<ShieldDef>,
    /// Claw blades: armour on an appendage that also gives it `melee`
    /// (the appendage attacks with the blades and stays free to carry).
    pub worn_weapon: bool,
    /// A status a thrown hit inflicts (bolas: Slow).
    pub thrown_inflict: Option<crate::status::Inflict>,
    /// Net: a thrown hit holds the target (a grab) for this many turns.
    pub net_turns: i32,
    /// How many come in a stack (throwing stars 6); 0 = 1, or
    /// `AMMO_STACK` for ammo.
    pub stack: u32,
    /// Whether it is rolled (material, quality, affixes). Ammo and rocks
    /// stay plain.
    pub rolled: bool,
    pub creature_materials: CreatureMaterials,
}

const NO_ARMOUR: ArmourDef = ArmourDef {
    fits: Category::Head,
    protection: 0,
    speed: 0,
    vision: 0,
    min_size: 0,
    fits_name: None,
    ring: false,
    boots: false,
};

const fn armour(fits: Category, protection: i32) -> Option<ArmourDef> {
    Some(ArmourDef { fits, protection, ..NO_ARMOUR })
}

const fn launcher(
    min: i32,
    max: i32,
    falloff: f32,
    ammo: AmmoKind,
    accuracy: i32,
    verb: &'static str,
) -> Option<LauncherDef> {
    Some(LauncherDef {
        range: RangeDef { min, max, falloff },
        ammo,
        accuracy,
        verb,
        reload: false,
        status_double: false,
    })
}

const fn melee(verb: &'static str, lo: i32, hi: i32, size: i32, kind: DamageType, accuracy: i32) -> Option<MeleeDef> {
    Some(MeleeDef { verb, damage: (lo, hi), size, kind, accuracy })
}

const NO_RULES: MeleeRules =
    MeleeRules { reach: 1, ignore_protection: 0, sweep: false, vs_shield_accuracy: 0, held_evasion: 0, bleed_tier: 0 };

const BLANK: GearDef = GearDef {
    name: "",
    glyph: '(',
    size: 1,
    durability: 5,
    melee: None,
    throw: None,
    launcher: None,
    ammo: None,
    armour: None,
    thrown: None,
    rules: NO_RULES,
    shield: None,
    worn_weapon: false,
    thrown_inflict: None,
    net_turns: 0,
    stack: 0,
    rolled: true,
    creature_materials: &[],
};

impl GearDef {
    /// Weapons, launchers and shields go in hands (claw blades are worn).
    pub fn holdable(&self) -> bool {
        !self.worn_weapon && (self.melee.is_some() || self.launcher.is_some() || self.shield.is_some())
    }

    pub fn kind_name(&self) -> &'static str {
        if self.thrown.is_some() && self.melee.is_none() {
            "throwable"
        } else if self.launcher.is_some() {
            "launcher"
        } else if self.ammo.is_some() {
            "ammo"
        } else if self.shield.is_some() {
            "shield"
        } else if self.worn_weapon {
            "worn weapon"
        } else if self.armour.is_some() {
            "armour"
        } else {
            "weapon"
        }
    }

    /// Damage when thrown: the melee damage, or the ammo's damage, or half
    /// its size (rounded up, min 1) like a part with no attack.
    pub fn thrown_damage(&self) -> ((i32, i32), DamageType) {
        if let Some(t) = self.thrown {
            return t;
        }
        if let Some(m) = self.melee {
            return (m.damage, m.kind);
        }
        if let Some(a) = self.ammo {
            return (a.damage, a.damage_type);
        }
        let d = ((self.size + 1) / 2).max(1);
        ((d, d), DamageType::Blunt)
    }
}

// ---- Item list. All stats GUESS. ----

use crate::item_roll::Material::{Bone, Chitin, Hide, Horn, Scale, Shell, Tooth};
use crate::status::{Inflict, StatusKind};
use DamageType::{Blunt, Sharp};

/// Creature materials for blades and points.
const BLADE_MATS: CreatureMaterials = &[Bone, Chitin, Horn, Tooth];
/// Creature materials for blunt weapons.
const BLUNT_MATS: CreatureMaterials = &[Bone, Chitin, Horn, Shell];
/// Creature materials for bows, slings and other launchers.
const LAUNCHER_MATS: CreatureMaterials = &[Bone, Horn, Hide];
/// Creature materials for body armour.
const ARMOUR_MATS: CreatureMaterials = &[Bone, Chitin, Scale, Hide, Shell];
/// Creature materials for small armour (gauntlets, boots, rings).
const SMALL_ARMOUR_MATS: CreatureMaterials = &[Bone, Chitin, Scale, Hide];

pub static KNIFE: GearDef = GearDef {
    name: "knife",
    size: 1,
    durability: 6,
    melee: melee("stab", 2, 4, 1, Sharp, 1),
    throw: Some(RangeDef { min: 1, max: 6, falloff: 2.0 }),
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static SHORT_SWORD: GearDef = GearDef {
    name: "short sword",
    size: 2,
    durability: 10,
    melee: melee("slash", 3, 6, 2, Sharp, 0),
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static CLUB: GearDef = GearDef {
    name: "club",
    size: 2,
    durability: 10,
    melee: melee("club", 3, 5, 2, Blunt, 0),
    creature_materials: BLUNT_MATS,
    ..BLANK
};
pub static SPEAR: GearDef = GearDef {
    name: "spear",
    size: 3,
    durability: 10,
    melee: melee("thrust", 6, 9, 2, Sharp, 1),
    throw: Some(RangeDef { min: 2, max: 7, falloff: 3.0 }),
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static GREATSWORD: GearDef = GearDef {
    name: "greatsword",
    size: 3,
    durability: 14,
    melee: melee("cleave", 9, 13, 3, Sharp, -1),
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static MAUL: GearDef = GearDef {
    name: "maul",
    size: 4,
    durability: 16,
    melee: melee("smash", 6, 11, 4, Blunt, -2),
    creature_materials: BLUNT_MATS,
    ..BLANK
};
pub static SLING: GearDef = GearDef {
    name: "sling",
    glyph: '}',
    size: 1,
    durability: 4,
    launcher: launcher(2, 8, 4.0, AmmoKind::Stone, 0, "sling"),
    creature_materials: &[Hide],
    ..BLANK
};
pub static SHORTBOW: GearDef = GearDef {
    name: "shortbow",
    glyph: '}',
    size: 3,
    durability: 8,
    melee: melee("bash", 1, 2, 2, Blunt, -1),
    launcher: launcher(2, 10, 2.0, AmmoKind::Arrow, 1, "shoot"),
    creature_materials: LAUNCHER_MATS,
    ..BLANK
};
pub static ARROWS: GearDef = GearDef {
    name: "arrow",
    glyph: '|',
    size: 1,
    durability: 3,
    ammo: Some(AmmoDef { kind: AmmoKind::Arrow, damage: (3, 5), damage_type: Sharp }),
    rolled: false,
    ..BLANK
};
pub static STONES: GearDef = GearDef {
    name: "sling stone",
    glyph: '*',
    size: 1,
    durability: 6,
    ammo: Some(AmmoDef { kind: AmmoKind::Stone, damage: (2, 4), damage_type: Blunt }),
    rolled: false,
    ..BLANK
};
pub static HELMET: GearDef = GearDef {
    name: "helmet",
    glyph: '[',
    size: 2,
    durability: 10,
    armour: armour(Category::Head, 2),
    creature_materials: ARMOUR_MATS,
    ..BLANK
};
pub static CUIRASS: GearDef = GearDef {
    name: "cuirass",
    glyph: '[',
    size: 3,
    durability: 14,
    armour: armour(Category::Structural, 2),
    creature_materials: ARMOUR_MATS,
    ..BLANK
};
pub static BRACER: GearDef = GearDef {
    name: "bracer",
    glyph: '[',
    size: 1,
    durability: 6,
    armour: armour(Category::Limb, 1),
    creature_materials: SMALL_ARMOUR_MATS,
    ..BLANK
};
pub static GAUNTLET: GearDef = GearDef {
    name: "gauntlet",
    glyph: '[',
    size: 1,
    durability: 5,
    armour: armour(Category::Appendage, 1),
    creature_materials: SMALL_ARMOUR_MATS,
    ..BLANK
};

// ---- Item generation: 30 new bases (handoff "New base items"). ----

pub static HATCHET: GearDef = GearDef {
    name: "hatchet",
    size: 2,
    durability: 9,
    melee: melee("chop", 4, 6, 2, Sharp, 0),
    throw: Some(RangeDef { min: 1, max: 5, falloff: 2.5 }),
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static BATTLEAXE: GearDef = GearDef {
    name: "battleaxe",
    size: 3,
    durability: 14,
    melee: melee("hew", 9, 14, 3, Sharp, -1),
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static MACE: GearDef = GearDef {
    name: "mace",
    size: 2,
    durability: 12,
    melee: melee("bash", 3, 6, 2, Blunt, 0),
    rules: MeleeRules { ignore_protection: 1, ..NO_RULES },
    creature_materials: BLUNT_MATS,
    ..BLANK
};
pub static WARHAMMER: GearDef = GearDef {
    name: "warhammer",
    size: 3,
    durability: 15,
    melee: melee("hammer", 7, 11, 3, Blunt, 0),
    rules: MeleeRules { ignore_protection: 2, ..NO_RULES },
    creature_materials: BLUNT_MATS,
    ..BLANK
};
pub static FLAIL: GearDef = GearDef {
    name: "flail",
    size: 2,
    durability: 10,
    melee: melee("flail", 2, 7, 2, Blunt, 0),
    rules: MeleeRules { vs_shield_accuracy: 1, ..NO_RULES },
    creature_materials: BLUNT_MATS,
    ..BLANK
};
pub static RAPIER: GearDef = GearDef {
    name: "rapier",
    size: 2,
    durability: 8,
    melee: melee("lunge", 2, 5, 2, Sharp, 2),
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static SCIMITAR: GearDef = GearDef {
    name: "scimitar",
    size: 2,
    durability: 10,
    melee: melee("slash", 3, 6, 2, Sharp, 0),
    rules: MeleeRules { bleed_tier: 1, ..NO_RULES },
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static WHIP: GearDef = GearDef {
    name: "whip",
    glyph: '~',
    size: 2,
    durability: 7,
    melee: melee("lash", 1, 3, 1, Sharp, 0),
    rules: MeleeRules { reach: 2, ..NO_RULES },
    creature_materials: &[Hide, Scale, Tooth],
    ..BLANK
};
pub static HALBERD: GearDef = GearDef {
    name: "halberd",
    size: 4,
    durability: 15,
    melee: melee("hack", 6, 10, 3, Sharp, 0),
    rules: MeleeRules { reach: 2, ..NO_RULES },
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static TRIDENT: GearDef = GearDef {
    name: "trident",
    size: 3,
    durability: 11,
    melee: melee("spear", 4, 7, 2, Sharp, 0),
    throw: Some(RangeDef { min: 2, max: 6, falloff: 3.0 }),
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static PICK: GearDef = GearDef {
    name: "pick",
    size: 2,
    durability: 12,
    melee: melee("pick", 3, 6, 2, Sharp, -1),
    rules: MeleeRules { ignore_protection: 2, ..NO_RULES },
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static SCYTHE: GearDef = GearDef {
    name: "scythe",
    size: 4,
    durability: 12,
    melee: melee("reap", 5, 11, 3, Sharp, 0),
    rules: MeleeRules { sweep: true, ..NO_RULES },
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static QUARTERSTAFF: GearDef = GearDef {
    name: "quarterstaff",
    size: 3,
    durability: 12,
    melee: melee("strike", 5, 7, 2, Blunt, 0),
    rules: MeleeRules { held_evasion: 1, ..NO_RULES },
    creature_materials: &[Bone, Horn],
    ..BLANK
};
pub static CLAW_BLADES: GearDef = GearDef {
    name: "claw blades",
    size: 1,
    durability: 7,
    melee: melee("rake", 2, 4, 1, Sharp, 0),
    armour: armour(Category::Appendage, 0),
    worn_weapon: true,
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static JAVELIN: GearDef = GearDef {
    name: "javelin",
    size: 2,
    durability: 8,
    throw: Some(RangeDef { min: 2, max: 8, falloff: 2.0 }),
    thrown: Some(((3, 6), Sharp)),
    creature_materials: BLADE_MATS,
    ..BLANK
};
pub static THROWING_STARS: GearDef = GearDef {
    name: "throwing star",
    glyph: '*',
    size: 1,
    durability: 4,
    throw: Some(RangeDef { min: 1, max: 6, falloff: 2.0 }),
    thrown: Some(((1, 3), Sharp)),
    stack: 6,
    creature_materials: &[Chitin, Tooth, Shell],
    ..BLANK
};
pub static BOLAS: GearDef = GearDef {
    name: "bolas",
    size: 2,
    durability: 8,
    throw: Some(RangeDef { min: 2, max: 6, falloff: 2.5 }),
    thrown: Some(((1, 2), Blunt)),
    thrown_inflict: Some(Inflict::new(StatusKind::Slow, 20, 3)),
    creature_materials: &[Bone, Hide, Shell],
    ..BLANK
};
pub static NET: GearDef = GearDef {
    name: "net",
    glyph: '#',
    size: 2,
    durability: 6,
    throw: Some(RangeDef { min: 1, max: 4, falloff: 2.5 }),
    thrown: Some(((0, 0), Blunt)),
    net_turns: 3,
    creature_materials: &[Hide],
    ..BLANK
};
pub static LONGBOW: GearDef = GearDef {
    name: "longbow",
    glyph: '}',
    size: 4,
    durability: 9,
    melee: melee("bash", 1, 2, 2, Blunt, -1),
    launcher: launcher(3, 12, 1.5, AmmoKind::Arrow, 1, "shoot"),
    creature_materials: LAUNCHER_MATS,
    ..BLANK
};
pub static CROSSBOW: GearDef = GearDef {
    name: "crossbow",
    glyph: '}',
    size: 3,
    durability: 11,
    melee: melee("bash", 1, 3, 2, Blunt, -1),
    launcher: Some(LauncherDef { reload: true, ..launcher(2, 10, 2.0, AmmoKind::Bolt, 2, "shoot").unwrap() }),
    creature_materials: &[Bone, Horn],
    ..BLANK
};
pub static HAND_CROSSBOW: GearDef = GearDef {
    name: "hand crossbow",
    glyph: '}',
    size: 1,
    durability: 6,
    launcher: Some(LauncherDef { reload: true, ..launcher(2, 6, 2.5, AmmoKind::Bolt, 1, "shoot").unwrap() }),
    creature_materials: &[Bone, Horn],
    ..BLANK
};
pub static BLOWGUN: GearDef = GearDef {
    name: "blowgun",
    glyph: '}',
    size: 1,
    durability: 5,
    launcher: Some(LauncherDef { status_double: true, ..launcher(2, 6, 3.0, AmmoKind::Dart, 0, "puff").unwrap() }),
    creature_materials: &[Bone, Horn],
    ..BLANK
};
pub static STAFF_SLING: GearDef = GearDef {
    name: "staff sling",
    glyph: '}',
    size: 3,
    durability: 8,
    melee: melee("strike", 2, 4, 2, Blunt, -1),
    launcher: launcher(3, 10, 3.0, AmmoKind::Stone, 0, "sling"),
    creature_materials: &[Bone, Hide],
    ..BLANK
};
pub static BOLTS: GearDef = GearDef {
    name: "bolt",
    glyph: '|',
    size: 1,
    durability: 4,
    ammo: Some(AmmoDef { kind: AmmoKind::Bolt, damage: (4, 7), damage_type: Sharp }),
    rolled: false,
    ..BLANK
};
pub static DARTS: GearDef = GearDef {
    name: "dart",
    glyph: '|',
    size: 1,
    durability: 2,
    ammo: Some(AmmoDef { kind: AmmoKind::Dart, damage: (1, 2), damage_type: Sharp }),
    rolled: false,
    ..BLANK
};
pub static CAP: GearDef = GearDef {
    name: "cap",
    glyph: '[',
    size: 1,
    durability: 6,
    armour: armour(Category::Head, 1),
    creature_materials: SMALL_ARMOUR_MATS,
    ..BLANK
};
pub static GREAT_HELM: GearDef = GearDef {
    name: "great helm",
    glyph: '[',
    size: 2,
    durability: 14,
    armour: Some(ArmourDef { vision: -2, ..armour(Category::Head, 3).unwrap() }),
    creature_materials: ARMOUR_MATS,
    ..BLANK
};
pub static MASK: GearDef = GearDef {
    name: "mask",
    glyph: '[',
    size: 1,
    durability: 5,
    armour: armour(Category::Head, 0),
    creature_materials: &[Bone, Chitin, Hide, Shell],
    ..BLANK
};
pub static MAIL_SHIRT: GearDef = GearDef {
    name: "mail shirt",
    glyph: '[',
    size: 3,
    durability: 14,
    armour: armour(Category::Structural, 2),
    creature_materials: &[Chitin, Scale],
    ..BLANK
};
pub static PLATE: GearDef = GearDef {
    name: "plate",
    glyph: '[',
    size: 4,
    durability: 20,
    armour: Some(ArmourDef { speed: -10, ..armour(Category::Structural, 4).unwrap() }),
    creature_materials: &[Bone, Chitin, Shell],
    ..BLANK
};
pub static BARDING: GearDef = GearDef {
    name: "barding",
    glyph: '[',
    size: 4,
    durability: 18,
    armour: Some(ArmourDef { min_size: 4, ..armour(Category::Structural, 3).unwrap() }),
    creature_materials: ARMOUR_MATS,
    ..BLANK
};
pub static GREAVES: GearDef = GearDef {
    name: "greaves",
    glyph: '[',
    size: 2,
    durability: 10,
    armour: Some(ArmourDef { speed: -5, ..armour(Category::Limb, 2).unwrap() }),
    creature_materials: ARMOUR_MATS,
    ..BLANK
};
pub static BOOTS: GearDef = GearDef {
    name: "boots",
    glyph: '[',
    size: 1,
    durability: 7,
    armour: Some(ArmourDef { speed: 5, boots: true, ..armour(Category::Appendage, 1).unwrap() }),
    creature_materials: &[Hide, Scale, Chitin],
    ..BLANK
};
pub static RING: GearDef = GearDef {
    name: "ring",
    glyph: '=',
    size: 1,
    durability: 10,
    armour: Some(ArmourDef { ring: true, ..armour(Category::Appendage, 0).unwrap() }),
    creature_materials: &[Bone, Tooth, Horn, Shell],
    ..BLANK
};
pub static SHIELD: GearDef = GearDef {
    name: "shield",
    glyph: ']',
    size: 2,
    durability: 14,
    shield: Some(ShieldDef { protection: 1, block: 20, speed: 0 }),
    creature_materials: &[Bone, Chitin, Scale, Hide, Shell],
    ..BLANK
};
pub static TOWER_SHIELD: GearDef = GearDef {
    name: "tower shield",
    glyph: ']',
    size: 3,
    durability: 20,
    shield: Some(ShieldDef { protection: 2, block: 40, speed: -10 }),
    creature_materials: &[Bone, Chitin, Shell],
    ..BLANK
};
pub static TAIL_SHEATH: GearDef = GearDef {
    name: "tail sheath",
    glyph: '[',
    size: 2,
    durability: 10,
    armour: Some(ArmourDef { fits_name: Some("tail"), ..armour(Category::Extra, 2).unwrap() }),
    creature_materials: ARMOUR_MATS,
    ..BLANK
};
pub static WING_GUARD: GearDef = GearDef {
    name: "wing guard",
    glyph: '[',
    size: 2,
    durability: 8,
    armour: Some(ArmourDef { fits_name: Some("wing"), ..armour(Category::Extra, 1).unwrap() }),
    creature_materials: &[Chitin, Scale, Hide],
    ..BLANK
};

/// Every base (rolled or not). Order matters for random picks: append,
/// never reorder.
pub static ALL_GEAR: &[&GearDef] = &[
    &KNIFE,
    &SHORT_SWORD,
    &CLUB,
    &SPEAR,
    &GREATSWORD,
    &MAUL,
    &SLING,
    &SHORTBOW,
    &ARROWS,
    &STONES,
    &HELMET,
    &CUIRASS,
    &BRACER,
    &GAUNTLET,
    &HATCHET,
    &BATTLEAXE,
    &MACE,
    &WARHAMMER,
    &FLAIL,
    &RAPIER,
    &SCIMITAR,
    &WHIP,
    &HALBERD,
    &TRIDENT,
    &PICK,
    &SCYTHE,
    &QUARTERSTAFF,
    &CLAW_BLADES,
    &JAVELIN,
    &THROWING_STARS,
    &BOLAS,
    &NET,
    &LONGBOW,
    &CROSSBOW,
    &HAND_CROSSBOW,
    &BLOWGUN,
    &STAFF_SLING,
    &BOLTS,
    &DARTS,
    &CAP,
    &GREAT_HELM,
    &MASK,
    &MAIL_SHIRT,
    &PLATE,
    &BARDING,
    &GREAVES,
    &BOOTS,
    &RING,
    &SHIELD,
    &TOWER_SHIELD,
    &TAIL_SHEATH,
    &WING_GUARD,
];

/// A rock (Chig, 2026-12-15): a basic throwable lying about every
/// generated floor. Not in `ALL_GEAR`, so it is never a room's gear or a
/// creature's. Stats GUESS: thrown 1-3 blunt, range 1-5; it takes the
/// damage it deals, so one lasts about ten throws. Slings fire rocks as
/// ammo too (Chig 31).
pub static ROCK: GearDef = like_a_rock("rock");

/// Something that throws just as a rock does (junk: `game::junk`).
pub const fn like_a_rock(name: &'static str) -> GearDef {
    GearDef {
        name,
        glyph: '`',
        size: 1,
        durability: 20,
        throw: Some(RangeDef { min: 1, max: 5, falloff: 2.5 }),
        thrown: Some(((1, 3), Blunt)),
        rolled: false,
        ..BLANK
    }
}

/// How many arrows or stones come in a stack found or spawned (GUESS).
pub const AMMO_STACK: u32 = 8;

/// One item. Ammo comes in stacks (`count`); a stack takes one inventory
/// slot and every item in it has the same durability. Everything else has
/// `count` 1 (throwing stars stack too). Rolled items carry their
/// material, quality and affixes in `roll` (`crate::item_roll`); read
/// stats through the getters there (`Gear::melee`, `Gear::armour`, ...),
/// never `def` directly, so the roll applies.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Gear {
    pub id: GearId,
    #[serde(with = "crate::save::by_name")]
    pub def: &'static GearDef,
    pub durability: i32,
    pub count: u32,
    /// A launcher's loaded ammo stack.
    pub loaded: Option<Box<Gear>>,
    /// Material, quality, affixes, curse and identification.
    pub roll: crate::item_roll::Roll,
    /// A crossbow that has shot and must spend a turn reloading.
    pub reloading: bool,
    /// What a piece of junk holds, and how well the player reads it.
    #[serde(default)]
    pub junk: crate::game::junk::JunkState,
}

impl Gear {
    /// A plain item: no material, no affixes (stats as the def).
    pub fn new(id: GearId, def: &'static GearDef) -> Gear {
        Gear::rolled(id, def, crate::item_roll::Roll::default())
    }

    /// An item with a roll (`crate::item_roll::roll_item`).
    pub fn rolled(id: GearId, def: &'static GearDef, roll: crate::item_roll::Roll) -> Gear {
        let count = if def.ammo.is_some() { AMMO_STACK } else { def.stack.max(1) };
        let mut g = Gear {
            id,
            def,
            durability: def.durability,
            count,
            loaded: None,
            roll,
            reloading: false,
            junk: Default::default(),
        };
        g.durability = g.max_durability();
        g
    }

    /// "short sword", "8 arrows", "shortbow (5 arrows)", "tempered iron
    /// spear", "Keen steel knife of Clotting".
    pub fn label(&self) -> String {
        let base = if self.count > 1 {
            match self.def.ammo {
                Some(a) => format!("{} {}", self.count, a.kind.plural()),
                None => format!("{} {}s", self.count, self.name()),
            }
        } else {
            self.name()
        };
        match (&self.loaded, self.def.launcher) {
            (Some(l), _) => format!("{base} ({})", l.label()),
            (None, Some(_)) => format!("{base} (empty)"),
            _ => base,
        }
    }

    /// Whether two stacks can merge into one (ammo, throwing stars, and
    /// rocks, so a sling loads a stack of them: item generation).
    pub fn stacks_with(&self, other: &Gear) -> bool {
        (self.def.ammo.is_some() || self.def.stack > 1 || std::ptr::eq(self.def, &ROCK))
            && std::ptr::eq(self.def, other.def)
            && self.durability == other.durability
            && self.roll == other.roll
    }
}
