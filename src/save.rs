//! Saving a run (handoff/saving-build-handoff.md): one suspend save,
//! `save.dat`, written when the player leaves and at every stairs, and
//! deleted once it is loaded or the player dies.
//!
//! The file is a few lines of plain text (`Header`: which version wrote it
//! and what the run is, readable without the rest), an empty line, and the
//! whole `Game` as MessagePack with field and variant names. Names rather
//! than positions let a save from another version still load when fields
//! were only added (with `#[serde(default)]`) or removed.
//!
//! `Game` and everything in it derive serde's traits, so a new field is
//! saved without doing anything. Two things need an attribute:
//! - a field holding something static (`&'static PartDef`, `&'static
//!   GearDef`, a `names::Name`) or a `HashMap`:
//!   `#[serde(with = "crate::save::by_name")]`. Parts and gear are saved by
//!   name, never by index, so a save can't turn into another part;
//! - a new field in a struct with no `Default` (`Actor`, `Part`, `Game`):
//!   `#[serde(default)]` if older saves should keep loading.

use std::collections::HashMap;
use std::hash::Hash;
use std::path::PathBuf;
use std::sync::LazyLock;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::body::{self, PartCopy, PartDef, ALL_PARTS};
use crate::creatures::alien_parts::ALIEN_PARTS;
use crate::creatures::conqueror_parts::CONQUEROR_PARTS;
use crate::game::{AbilityKind, Game, RunState, Species, Temperament, PLAYER_ID};
use crate::items::{self, GearDef};
use crate::mutate::intern;

/// This build's version, as written in the header.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The first line of every save.
const MAGIC: &str = "ROGUELIKE SAVE";
const SAVE_FILE: &str = "save.dat";

// ---- Static things, by name ----

/// Something that can't be written as it stands (it points at static data,
/// or its order is random) and what is written for it.
pub trait ByName: Sized {
    type Saved: Serialize + DeserializeOwned;
    fn to_saved(&self) -> Result<Self::Saved, String>;
    fn from_saved(saved: Self::Saved) -> Result<Self, String>;
}

/// `#[serde(with = "crate::save::by_name")]` for any `ByName` field.
pub mod by_name {
    use super::*;

    pub fn serialize<T: ByName, S: Serializer>(value: &T, s: S) -> Result<S::Ok, S::Error> {
        value.to_saved().map_err(serde::ser::Error::custom)?.serialize(s)
    }

    pub fn deserialize<'de, T: ByName, D: Deserializer<'de>>(d: D) -> Result<T, D::Error> {
        T::from_saved(T::Saved::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// Every part template by name: the catalogue, the guardian seal, the
/// boss's mind, the alien parts and the conquerors'.
static PARTS: LazyLock<HashMap<&'static str, &'static PartDef>> = LazyLock::new(|| {
    let aliens = ALIEN_PARTS.iter().chain(CONQUEROR_PARTS).copied();
    let others = [&body::SEAL, &body::BOSS_MIND].into_iter().chain(aliens);
    ALL_PARTS.iter().copied().chain(others).map(|d| (d.name, d)).collect()
});

/// Every gear base by name: the rolled ones, ammo, the rock and junk.
static GEAR: LazyLock<HashMap<&'static str, &'static GearDef>> = LazyLock::new(|| {
    let others = [&items::ROCK].into_iter().chain(crate::game::junk::all_defs());
    items::ALL_GEAR.iter().copied().chain(others).map(|d| (d.name, d)).collect()
});

fn named_part(name: &str) -> Result<&'static PartDef, String> {
    PARTS.get(name).copied().ok_or_else(|| format!("no part is called \"{name}\""))
}

/// A part template: the name of the catalogue part it comes from and the
/// copies made on the way (`body::copied_from`), first one first.
impl ByName for &'static PartDef {
    type Saved = (String, Vec<PartCopy>);
    fn to_saved(&self) -> Result<Self::Saved, String> {
        let mut def: &'static PartDef = self;
        let mut copies = Vec::new();
        while let Some((from, copy)) = body::copied_from(def) {
            copies.push(copy);
            def = from;
        }
        copies.reverse();
        if !std::ptr::eq(named_part(def.name)?, def) {
            return Err(format!("another part is called \"{}\"", def.name));
        }
        Ok((def.name.to_string(), copies))
    }
    fn from_saved((name, copies): Self::Saved) -> Result<Self, String> {
        Ok(copies.into_iter().fold(named_part(&name)?, |def, copy| copy.of(def)))
    }
}

impl ByName for &'static GearDef {
    type Saved = String;
    fn to_saved(&self) -> Result<String, String> {
        Ok(self.name.to_string())
    }
    fn from_saved(name: String) -> Result<Self, String> {
        GEAR.get(name.as_str()).copied().ok_or_else(|| format!("no gear is called \"{name}\""))
    }
}

impl ByName for &'static str {
    type Saved = String;
    fn to_saved(&self) -> Result<String, String> {
        Ok(self.to_string())
    }
    fn from_saved(text: String) -> Result<Self, String> {
        Ok(intern(&text))
    }
}

/// Plain values that sit beside a static one in a pair.
macro_rules! as_it_is {
    ($($t:ty),*) => {$(
        impl ByName for $t {
            type Saved = $t;
            fn to_saved(&self) -> Result<$t, String> {
                Ok(*self)
            }
            fn from_saved(saved: $t) -> Result<$t, String> {
                Ok(saved)
            }
        }
    )*};
}
as_it_is!(u32, AbilityKind);

impl<T: ByName> ByName for Option<T> {
    type Saved = Option<T::Saved>;
    fn to_saved(&self) -> Result<Self::Saved, String> {
        self.as_ref().map(T::to_saved).transpose()
    }
    fn from_saved(saved: Self::Saved) -> Result<Self, String> {
        saved.map(T::from_saved).transpose()
    }
}

impl<T: ByName> ByName for Vec<T> {
    type Saved = Vec<T::Saved>;
    fn to_saved(&self) -> Result<Self::Saved, String> {
        self.iter().map(T::to_saved).collect()
    }
    fn from_saved(saved: Self::Saved) -> Result<Self, String> {
        saved.into_iter().map(T::from_saved).collect()
    }
}

impl<A: ByName, B: ByName> ByName for (A, B) {
    type Saved = (A::Saved, B::Saved);
    fn to_saved(&self) -> Result<Self::Saved, String> {
        Ok((self.0.to_saved()?, self.1.to_saved()?))
    }
    fn from_saved((a, b): Self::Saved) -> Result<Self, String> {
        Ok((A::from_saved(a)?, B::from_saved(b)?))
    }
}

/// A map: its entries in a fixed order, so the same run always gives the
/// same file.
impl<K, V> ByName for HashMap<K, V>
where
    K: Clone + Eq + Hash + std::fmt::Debug + Serialize + DeserializeOwned,
    V: Clone + Serialize + DeserializeOwned,
{
    type Saved = Vec<(K, V)>;
    fn to_saved(&self) -> Result<Self::Saved, String> {
        let mut entries: Vec<(K, V)> = self.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        entries.sort_by_cached_key(|(k, _)| format!("{k:?}"));
        Ok(entries)
    }
    fn from_saved(saved: Self::Saved) -> Result<Self, String> {
        Ok(saved.into_iter().collect())
    }
}

/// An index into `ALL_PARTS` (a borrowed extra), saved as the part's name.
pub mod part_index {
    use super::*;

    pub fn serialize<S: Serializer>(index: &u16, s: S) -> Result<S::Ok, S::Error> {
        let def = ALL_PARTS.get(*index as usize).ok_or_else(|| serde::ser::Error::custom("no such part index"))?;
        s.serialize_str(def.name)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
        let name = String::deserialize(d)?;
        let at = ALL_PARTS.iter().position(|p| p.name == name);
        at.map(|i| i as u16).ok_or_else(|| serde::de::Error::custom(format!("no part is called \"{name}\"")))
    }
}

/// `Game::temperaments`, which is parallel to `Species::ALL`: saved with
/// each species' name. Species the save doesn't know are aggressive.
pub mod temperaments {
    use super::*;

    pub fn serialize<S: Serializer>(list: &[Temperament], s: S) -> Result<S::Ok, S::Error> {
        Species::ALL.into_iter().zip(list.iter().copied()).collect::<Vec<_>>().serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Temperament>, D::Error> {
        let saved = Vec::<(Species, Temperament)>::deserialize(d)?;
        let of = |s: &Species| saved.iter().find(|(x, _)| x == s).map_or(Temperament::Aggressive, |(_, t)| *t);
        Ok(if saved.is_empty() { Vec::new() } else { Species::ALL.iter().map(of).collect() })
    }
}

// ---- The file ----

/// What the start of a save says, without reading the run itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    /// The game version that wrote it.
    pub version: String,
    pub floor: u32,
    pub score: String,
    pub turns: u64,
}

impl Header {
    pub fn is_this_version(&self) -> bool {
        self.version == VERSION
    }

    /// "Floor 3, score 12.5, turn 240".
    pub fn summary(&self) -> String {
        format!("Floor {}, score {}, turn {}", self.floor, self.score, self.turns)
    }
}

/// FNV-1a, to notice a damaged file before reading it as a run.
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01B3))
}

/// The run as the bytes of a save file.
pub fn encode(game: &Game) -> Result<Vec<u8>, String> {
    let run = rmp_serde::to_vec_named(game).map_err(|e| e.to_string())?;
    let score = crate::game::fmt_points(game.score);
    let mut out = format!(
        "{MAGIC}\nversion={VERSION}\nfloor={}\nscore={score}\nturns={}\ncheck={:016x}\n\n",
        game.depth,
        game.player_turns,
        checksum(&run)
    )
    .into_bytes();
    out.extend(run);
    Ok(out)
}

/// A save's header, its checksum and where the run starts.
fn split(bytes: &[u8]) -> Option<(Header, u64, &[u8])> {
    let end = bytes.windows(2).position(|w| w == b"\n\n")?;
    let text = std::str::from_utf8(&bytes[..end]).ok()?;
    let mut lines = text.lines();
    if lines.next()? != MAGIC {
        return None;
    }
    let fields: HashMap<&str, &str> = lines.filter_map(|l| l.split_once('=')).collect();
    let header = Header {
        version: fields.get("version")?.to_string(),
        floor: fields.get("floor")?.parse().ok()?,
        score: fields.get("score")?.to_string(),
        turns: fields.get("turns")?.parse().ok()?,
    };
    let check = u64::from_str_radix(fields.get("check")?, 16).ok()?;
    Some((header, check, &bytes[end + 2..]))
}

/// The run in a save file's bytes, or why it can't be read.
pub fn decode(bytes: &[u8]) -> Result<Game, String> {
    let (_, check, run) = split(bytes).ok_or("this is not a save file")?;
    if checksum(run) != check {
        return Err("the file is damaged".to_string());
    }
    let mut game: Game = rmp_serde::from_slice(run).map_err(|e| e.to_string())?;
    sound(&game)?;
    game.lore.catch_up();
    game.read_alien_parts();
    Ok(game)
}

/// Check what the rules take for granted, so a save another version wrote
/// is refused here rather than crashing the run later.
fn sound(game: &Game) -> Result<(), String> {
    let player = game.actors.first().filter(|a| a.id == PLAYER_ID).ok_or("there is no player")?;
    if game.state != RunState::Playing || player.body.parts.is_empty() {
        return Err("the run is over".to_string());
    }
    let tiles = (game.map.width.max(0) * game.map.height.max(0)) as usize;
    if !game.map.is_whole()
        || [&game.visible, &game.own_view, &game.explored].iter().any(|v| !v.is_empty() && v.len() != tiles)
    {
        return Err("the map is incomplete".to_string());
    }
    if game
        .stairs_room
        .into_iter()
        .chain(game.arrival_room)
        .chain(game.special.iter().map(|s| s.room))
        .any(|r| r >= game.rooms.len())
    {
        return Err("a room is missing".to_string());
    }
    if game.actors.iter().any(|a| !game.map.in_bounds(a.pos.0, a.pos.1)) {
        return Err("a creature is off the map".to_string());
    }
    if game.actors.iter().any(|a| !a.body.parts.iter().all(|p| p.slots_agree())) {
        return Err("a body is incomplete".to_string());
    }
    Ok(())
}

// ---- Where it lives ----

/// A save found on disk. `header` is None if even that can't be read.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub header: Option<Header>,
}

/// The folders the game's own files (the save, the high scores) can be in.
pub struct Store {
    /// Most preferred first.
    dirs: Vec<PathBuf>,
}

impl Store {
    /// Next to the game's exe (Chig), else the per-user settings folder if
    /// that one can't be written.
    pub fn new() -> Store {
        let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from));
        Store { dirs: exe.into_iter().chain(crate::settings::user_dir()).collect() }
    }

    #[cfg(test)]
    pub fn in_dirs(dirs: Vec<PathBuf>) -> Store {
        Store { dirs }
    }

    /// Read a file from whichever folder has the newest one.
    pub(crate) fn read(&self, name: &str) -> Option<Vec<u8>> {
        let age = |p: &PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        // `max_by_key` keeps the last of equals: look in the preferred folder last.
        let newest = self.dirs.iter().rev().map(|d| d.join(name)).filter(|p| p.is_file()).max_by_key(age)?;
        // A file that is there but can't be read counts as a damaged one.
        Some(std::fs::read(newest).unwrap_or_default())
    }

    /// Write a file to the first folder that takes it, whole or not at all,
    /// and drop older copies in the others.
    pub(crate) fn write(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let mut why = "there is no folder to save in".to_string();
        for (i, dir) in self.dirs.iter().enumerate() {
            let (path, part) = (dir.join(name), dir.join(format!("{name}.tmp")));
            let done = std::fs::create_dir_all(dir)
                .and_then(|()| std::fs::write(&part, bytes))
                .and_then(|()| std::fs::rename(&part, &path));
            match done {
                Ok(()) => {
                    for (_, other) in self.dirs.iter().enumerate().filter(|(j, d)| *j != i && *d != dir) {
                        let _ = std::fs::remove_file(other.join(name));
                    }
                    return Ok(());
                }
                Err(e) => {
                    let _ = std::fs::remove_file(&part);
                    why = e.to_string();
                }
            }
        }
        Err(why)
    }

    /// Whether there is a saved run, and what its header says.
    pub fn saved(&self) -> Option<Saved> {
        self.read(SAVE_FILE).map(|b| Saved { header: split(&b).map(|(h, ..)| h) })
    }

    pub fn save(&self, game: &Game) -> Result<(), String> {
        self.write(SAVE_FILE, &encode(game)?)
    }

    /// Load the saved run and, once it is back in memory, delete the file.
    /// A save that can't be loaded stays where it is.
    pub fn load(&self) -> Result<Game, String> {
        let game = decode(&self.read(SAVE_FILE).ok_or("there is no saved run")?)?;
        self.delete();
        Ok(game)
    }

    pub fn delete(&self) {
        for dir in &self.dirs {
            let _ = std::fs::remove_file(dir.join(SAVE_FILE));
        }
    }
}
