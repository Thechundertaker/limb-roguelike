//! Random item generation (handoff/item-generation-build-handoff.md).
//!
//! Every weapon, launcher, shield and armour is a base (`items::GearDef`)
//! plus a per-item `Roll`: a material, a make (worked or creature), the
//! floor it was made on, 0 to 3 affixes, and for creature items one
//! downside per affix, a free element from the source creature and maybe
//! a curse. Ammo and rocks stay plain.
//!
//! Stats are read through the getters on `Gear` here (`melee`, `armour`,
//! `launcher`, `shield`, ...), which apply the material and the stat
//! affixes. Affixes with rules of their own (on-hit statuses, banes,
//! leeching, ...) are carried out in `src/game/` through `Gear::level`.
//!
//! Every number is GUESS unless marked Chig.

mod material;
pub use material::*;
mod affix;
pub use affix::*;
mod uniques;
pub use uniques::*;
mod gear_stats;

use crate::body::{DamageType, ExtraEffect, IdGen, PartDef, ALL_PARTS};
use crate::element::Element;
use crate::game::Species;
use crate::items::{ArmourDef, Gear, GearDef, GearId, LauncherDef, MeleeDef, RangeDef, ShieldDef};
use crate::rng::Rng;
use crate::status::StatusKind;

// ---- Make and quality ----

/// Worked items (on the floor) never have downsides or curses; creature
/// items (on creatures) have x1.5 affixes, one downside each, the source's
/// element and maybe a curse (Chig 4, 10, 22).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Make {
    #[default]
    Worked,
    Creature,
}

/// Quality names by affix count (Chig 4).
pub const WORKED_QUALITY: [&str; 4] = ["plain", "tempered", "enchanted", "masterwork"];
pub const CREATURE_QUALITY: [&str; 4] = ["common", "strange", "unusual", "mystical"];

/// Creature affixes are this much stronger (chances and numbers).
pub const CREATURE_AFFIX_MULT: f32 = 1.5;
/// Armour with no protection (mask, ring) has affixes this much stronger.
pub const BARE_AFFIX_MULT: f32 = 1.25;
/// Curse chance by creature quality (Chig 25): unusual 10%, mystical 25%.
pub const CURSE_CHANCE: [i32; 4] = [0, 0, 10, 25];

/// Percent odds of 0, 1, 2 and 3 affixes on `floor` (Chig 5: floor 1 =
/// 70/25/5/0, about 5 points a floor toward better, the top tier from
/// floor 4; the shift itself GUESS: plain loses 5 a floor down to 10,
/// two-affix gains 2 a floor up to 35, three-affix gains 2 a floor from
/// floor 4 up to 20, one-affix takes the rest).
pub fn quality_weights(floor: u32) -> [i32; 4] {
    let f = floor.max(1) as i32;
    let t0 = (70 - 5 * (f - 1)).max(10);
    let t2 = (5 + 2 * (f - 1)).min(35);
    let t3 = if f >= 4 { (2 * (f - 3)).min(20) } else { 0 };
    [t0, 100 - t0 - t2 - t3, t2, t3]
}

/// Affix power P on `floor` (Chig 8): 1 + (floor - 1) / 3, rounded down.
pub fn floor_power(floor: u32) -> i32 {
    1 + (floor.max(1) as i32 - 1) / 3
}

// ---- Creature families (Chig 29) ----

/// A species' family tags, for bane affixes (`crate::creatures::families`);
/// a bane rolls only while some species carries its tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CreatureFamily {
    Beast,
    Bird,
    Bug,
    Serpent,
    Reptile,
    Dinosaur,
    Aquatic,
    Plant,
    Undead,
    Spirit,
    Elemental,
    Construct,
    Giant,
    Dragon,
    Humanoid,
    Celestial,
}

impl CreatureFamily {
    pub const ALL: [CreatureFamily; 16] = [
        CreatureFamily::Beast,
        CreatureFamily::Bird,
        CreatureFamily::Bug,
        CreatureFamily::Serpent,
        CreatureFamily::Reptile,
        CreatureFamily::Dinosaur,
        CreatureFamily::Aquatic,
        CreatureFamily::Plant,
        CreatureFamily::Undead,
        CreatureFamily::Spirit,
        CreatureFamily::Elemental,
        CreatureFamily::Construct,
        CreatureFamily::Giant,
        CreatureFamily::Dragon,
        CreatureFamily::Humanoid,
        CreatureFamily::Celestial,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CreatureFamily::Beast => "beast",
            CreatureFamily::Bird => "bird",
            CreatureFamily::Bug => "bug",
            CreatureFamily::Serpent => "serpent",
            CreatureFamily::Reptile => "reptile",
            CreatureFamily::Dinosaur => "dinosaur",
            CreatureFamily::Aquatic => "aquatic",
            CreatureFamily::Plant => "plant",
            CreatureFamily::Undead => "undead",
            CreatureFamily::Spirit => "spirit",
            CreatureFamily::Elemental => "elemental",
            CreatureFamily::Construct => "construct",
            CreatureFamily::Giant => "giant",
            CreatureFamily::Dragon => "dragon",
            CreatureFamily::Humanoid => "humanoid",
            CreatureFamily::Celestial => "celestial",
        }
    }

    /// "Beast" for the bane prefix "Beast-bane".
    pub fn title(self) -> String {
        let n = self.name();
        n[..1].to_uppercase() + &n[1..]
    }
}

/// The families some species carries now: banes for the others stay out
/// of rolls.
pub fn present_families() -> Vec<CreatureFamily> {
    CreatureFamily::ALL
        .into_iter()
        .filter(|f| Species::ALL.iter().any(|s| crate::creatures::families::families(*s).contains(f)))
        .collect()
}

// ---- The roll ----

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AffixRoll {
    pub affix: Affix,
    /// Creature items: the downside that came with it.
    pub downside: Option<Downside>,
}

/// One item's generated part. `Roll::default()` is a plain item with the
/// def's stats (tests and ammo).
#[derive(Clone, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Roll {
    /// None = the def's own stats (as bronze).
    pub material: Option<Material>,
    pub make: Make,
    /// The floor it was made on (sets P). 0 = plain item (P = 1).
    pub floor: u32,
    pub affixes: Vec<AffixRoll>,
    /// Creature items: the source creature's main element.
    pub element: Option<Element>,
    /// Creature items: the species the material came from.
    pub source: Option<Species>,
    /// Can't be taken off or dropped (Chig 25).
    pub cursed: bool,
    /// The player has equipped it, so its affixes (and curse) show.
    pub known: bool,
    /// A unique's name (`UNIQUES`).
    #[serde(with = "crate::save::by_name")]
    pub unique: Option<crate::names::Name>,
}

impl Roll {
    /// Affix power: P (Chig 8), x1.5 for creature items.
    pub fn power(&self) -> f32 {
        let p = floor_power(self.floor) as f32;
        if self.make == Make::Creature {
            p * CREATURE_AFFIX_MULT
        } else {
            p
        }
    }

    /// The downsides it carries.
    pub fn downsides(&self) -> impl Iterator<Item = Downside> + '_ {
        self.affixes.iter().filter_map(|a| a.downside)
    }

    /// 0 to 3: the number of affixes.
    pub fn quality(&self) -> usize {
        self.affixes.len().min(3)
    }

    /// "tempered", "mystical"...
    pub fn quality_name(&self) -> &'static str {
        match self.make {
            Make::Worked => WORKED_QUALITY[self.quality()],
            Make::Creature => CREATURE_QUALITY[self.quality()],
        }
    }
}

/// What the generator needs to know about where an item is made.
#[derive(Clone, Debug)]
pub struct RollCtx {
    pub floor: u32,
    pub make: Make,
    /// Creature items: the species the material comes from.
    pub source: Option<Species>,
    /// Families some species carries (`present_families`): banes for the
    /// rest don't roll.
    pub families: Vec<CreatureFamily>,
    /// Quality steps above what is rolled, up to the best (a vault's prizes).
    pub better: usize,
}

/// Chance in percent that a creature item's affix is a borrowed extra
/// when the source has extras (GUESS).
pub const BORROWED_CHANCE: i32 = 20;

/// The source species' main element: the strongest net element of its
/// plain body (None for a neutral one), and its extra parts.
pub fn species_traits(s: Species) -> (Option<Element>, Vec<u16>) {
    let body = s.body(&mut IdGen::default());
    let mut extras: Vec<u16> = Vec::new();
    for p in &body.parts {
        if p.category() == crate::body::Category::Extra && !p.def.extra.is_empty() {
            if let Some(i) = ALL_PARTS.iter().position(|d| std::ptr::eq(*d, p.def)) {
                if !extras.contains(&(i as u16)) {
                    extras.push(i as u16);
                }
            }
        }
    }
    (body.main_element(), extras)
}

fn weighted(rng: &mut Rng, weights: &[i32]) -> usize {
    let total: i32 = weights.iter().map(|w| (*w).max(0)).sum();
    if total <= 0 {
        return 0;
    }
    let mut r = rng.range(1, total);
    for (i, w) in weights.iter().enumerate() {
        let w = (*w).max(0);
        if r <= w {
            return i;
        }
        r -= w;
    }
    weights.len() - 1
}

/// Roll an item of base `def` (Chig 1, 4, 5, 8, 10, 22, 25). Plain bases
/// (ammo, rocks) get a plain roll.
pub fn roll_item(rng: &mut Rng, def: &'static GearDef, ctx: &RollCtx) -> Roll {
    if !def.rolled {
        return Roll::default();
    }
    let mut roll = Roll { make: ctx.make, floor: ctx.floor.max(1), ..Roll::default() };
    let (element, extras) = match (ctx.make, ctx.source) {
        (Make::Creature, Some(s)) => species_traits(s),
        _ => (None, Vec::new()),
    };
    roll.material = Some(match ctx.make {
        Make::Worked => Material::WORKED[weighted(rng, &Material::worked_weights(ctx.floor))],
        Make::Creature => {
            let mats = def.creature_materials;
            if mats.is_empty() {
                Material::Bone
            } else {
                mats[rng.index(mats.len())]
            }
        }
    });
    if ctx.make == Make::Creature {
        roll.source = ctx.source;
        roll.element = element;
    }
    let quality = (weighted(rng, &quality_weights(ctx.floor)) + ctx.better).min(WORKED_QUALITY.len() - 1);
    let choices = Choices::new(def, extras, &ctx.families);
    for _ in 0..quality {
        if !choices.add_affix(rng, &mut roll) {
            break;
        }
    }
    if ctx.make == Make::Creature {
        roll.cursed = rng.percent(CURSE_CHANCE[roll.quality()]);
    }
    roll.known = roll.affixes.is_empty() && !roll.cursed;
    roll
}

/// One quality step more for a rolled item, if it has one to go. Never a
/// Heavy one: whoever holds it may not have the hands for it.
pub fn one_step_better(rng: &mut Rng, def: &'static GearDef, roll: &mut Roll) {
    if !def.rolled {
        return;
    }
    let extras = roll.source.filter(|_| roll.make == Make::Creature).map_or(Vec::new(), |s| species_traits(s).1);
    let mut choices = Choices::new(def, extras, &present_families());
    choices.downsides.retain(|d| *d != Downside::Heavy);
    let want = (roll.quality() + 1).min(WORKED_QUALITY.len() - 1);
    // A borrowed extra it has already is rolled again.
    while roll.quality() < want && choices.add_affix(rng, roll) {}
    roll.known = roll.affixes.is_empty() && !roll.cursed;
}

/// What an item can roll.
struct Choices {
    pool: Vec<Affix>,
    downsides: Vec<Downside>,
    /// Extras of the species a creature item is made from.
    extras: Vec<u16>,
}

impl Choices {
    fn new(def: &'static GearDef, extras: Vec<u16>, families: &[CreatureFamily]) -> Choices {
        let banes = CreatureFamily::ALL.into_iter().filter(|f| families.contains(f)).map(Affix::Bane);
        Choices {
            pool: Affix::pool().into_iter().chain(banes).filter(|a| a.fits(def)).collect(),
            downsides: Downside::pool().into_iter().filter(|d| d.fits(def)).collect(),
            extras,
        }
    }

    /// Roll one affix more, unless it borrows an extra the item has already.
    /// False when nothing is left to roll.
    fn add_affix(&self, rng: &mut Rng, roll: &mut Roll) -> bool {
        let creature = roll.make == Make::Creature;
        let affix = if creature && !self.extras.is_empty() && rng.percent(BORROWED_CHANCE) {
            Affix::Borrowed(self.extras[rng.index(self.extras.len())])
        } else {
            let open: Vec<Affix> =
                self.pool.iter().copied().filter(|a| !roll.affixes.iter().any(|r| r.affix == *a)).collect();
            if open.is_empty() {
                return false;
            }
            open[rng.index(open.len())]
        };
        if !roll.affixes.iter().any(|r| r.affix == affix) {
            let downside =
                (creature && !self.downsides.is_empty()).then(|| self.downsides[rng.index(self.downsides.len())]);
            roll.affixes.push(AffixRoll { affix, downside });
        }
        true
    }
}

/// A random base for a room or a creature, flat over `ALL_GEAR`.
pub fn random_base(rng: &mut Rng) -> &'static GearDef {
    crate::items::ALL_GEAR[rng.index(crate::items::ALL_GEAR.len())]
}

fn round(x: f32) -> i32 {
    x.round() as i32
}

#[cfg(test)]
mod tests;
