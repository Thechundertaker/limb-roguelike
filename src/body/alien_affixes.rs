//! Affixes on alien parts: every one comes with 1 to 3, all good, as gear
//! has. A part with affixes wears a copy of its template with their effects
//! added (`affixed`), so whatever reads a template's stats, scales them to
//! the wearer's mind or puts them in gibberish needs to know nothing of them.
//!
//! All numbers are GUESS.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use super::*;
use crate::rng::Rng;

/// The most affixes one part has.
pub const MOST_AFFIXES: usize = 3;
/// How much harder a Cruel part's own attack and shot hit.
const CRUEL: f32 = 1.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum AlienAffix {
    Swift,
    Dense,
    Keen,
    Cruel,
    Hungry,
    Mending,
    Echoing,
    Phasing,
    Magnetic,
    Lucid,
    Greedy,
    Restless,
}

/// A part's affixes, the one it is named for first.
pub type AlienAffixes = [Option<AlienAffix>; MOST_AFFIXES];

impl AlienAffix {
    pub const ALL: [AlienAffix; 12] = {
        use AlienAffix::*;
        [Swift, Dense, Keen, Cruel, Hungry, Mending, Echoing, Phasing, Magnetic, Lucid, Greedy, Restless]
    };

    fn word(self) -> &'static str {
        match self {
            AlienAffix::Swift => "swift",
            AlienAffix::Dense => "dense",
            AlienAffix::Keen => "keen",
            AlienAffix::Cruel => "cruel",
            AlienAffix::Hungry => "hungry",
            AlienAffix::Mending => "mending",
            AlienAffix::Echoing => "echoing",
            AlienAffix::Phasing => "phasing",
            AlienAffix::Magnetic => "magnetic",
            AlienAffix::Lucid => "lucid",
            AlienAffix::Greedy => "greedy",
            AlienAffix::Restless => "restless",
        }
    }

    /// What it adds to a part's effects. None: it changes the part's attack.
    fn effect(self) -> Option<ExtraEffect> {
        match self {
            AlienAffix::Swift => Some(ExtraEffect::Speed(10.0)),
            AlienAffix::Dense => Some(ExtraEffect::OwnProtection(2)),
            AlienAffix::Keen => Some(ExtraEffect::Accuracy(1.0)),
            AlienAffix::Cruel => None,
            AlienAffix::Hungry => Some(ExtraEffect::HealOnHit(2)),
            AlienAffix::Mending => Some(ExtraEffect::RegenEvery(1, 5)),
            AlienAffix::Echoing => Some(ExtraEffect::StrikesTwice(30)),
            AlienAffix::Phasing => Some(ExtraEffect::PassesThrough(10)),
            AlienAffix::Magnetic => Some(ExtraEffect::PullsCloser),
            AlienAffix::Lucid => Some(ExtraEffect::Intelligence(3)),
            AlienAffix::Greedy => Some(ExtraEffect::MulchFromKills(25)),
            AlienAffix::Restless => Some(ExtraEffect::QuickSwaps),
        }
    }

    /// What it adds to a part's point value.
    fn points(self) -> f32 {
        match self {
            AlienAffix::Greedy | AlienAffix::Restless | AlienAffix::Lucid => 0.0,
            AlienAffix::Swift | AlienAffix::Dense | AlienAffix::Keen | AlienAffix::Magnetic => 0.5,
            AlienAffix::Cruel | AlienAffix::Hungry | AlienAffix::Mending => 1.0,
            AlienAffix::Echoing | AlienAffix::Phasing => 1.5,
        }
    }

    /// Whether it does anything on this part.
    pub fn fits(self, def: &PartDef) -> bool {
        match self {
            AlienAffix::Cruel | AlienAffix::Hungry => def.attack.is_some() || def.ranged.is_some(),
            AlienAffix::Echoing => def.attack.is_some(),
            // A target next to the attacker can't come any closer.
            AlienAffix::Magnetic => def.ranged.is_some() || def.extra.contains(&ExtraEffect::LongReach),
            _ => true,
        }
    }

    /// Whether it is of use to an alien, which takes no mulch and grafts
    /// nothing (Chig).
    fn for_aliens(self) -> bool {
        !matches!(self, AlienAffix::Greedy | AlienAffix::Restless)
    }
}

/// Roll 1 to 3 different affixes that do something on `def`, for a part an
/// alien wears itself (`on_alien`) or one that others will.
pub fn roll_affixes(def: &PartDef, on_alien: bool, rng: &mut Rng) -> AlienAffixes {
    let mut left: Vec<AlienAffix> =
        AlienAffix::ALL.into_iter().filter(|a| a.fits(def) && (!on_alien || a.for_aliens())).collect();
    let count = 1 + rng.index(MOST_AFFIXES);
    let mut rolled = AlienAffixes::default();
    for slot in rolled.iter_mut().take(count.min(left.len())) {
        *slot = Some(left.swap_remove(rng.index(left.len())));
    }
    rolled
}

/// The copies `affixed` has made, looked up by address.
#[derive(Default)]
struct AffixCopies {
    made: HashMap<(usize, AlienAffixes), &'static PartDef>,
    /// The template each copy was made from, and its affixes.
    origin: HashMap<usize, (&'static PartDef, AlienAffixes)>,
}
static AFFIX_COPIES: LazyLock<Mutex<AffixCopies>> = LazyLock::new(Default::default);

fn address(def: &'static PartDef) -> usize {
    std::ptr::from_ref(def) as usize
}

/// An alien template with these affixes and no others: like `resized`, one
/// copy per (template, affixes) for the rest of the program. It is named for
/// the first ("swift bulb skull"), as gear shows one of its prefixes; its
/// effects tell of them all. An ordinary part comes back as it is.
pub fn affixed(def: &'static PartDef, affixes: AlienAffixes) -> &'static PartDef {
    if def.alien.is_none() {
        return def;
    }
    keeping_share(def, |def| affixed_whole(def, affixes))
}

fn affixed_whole(def: &'static PartDef, affixes: AlienAffixes) -> &'static PartDef {
    let mut copies = AFFIX_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    let plain = copies.origin.get(&address(def)).map_or(def, |(plain, _)| *plain);
    let Some(first) = affixes.into_iter().flatten().next() else { return plain };
    let key = (address(plain), affixes);
    if let Some(copy) = copies.made.get(&key) {
        return copy;
    }
    let mut copy =
        PartDef { name: crate::mutate::intern(&format!("{} {}", first.word(), plain.name)), ..plain.clone() };
    let added = affixes.into_iter().flatten().filter_map(AlienAffix::effect);
    copy.extra = Box::leak(plain.extra.iter().copied().chain(added).collect());
    copy.point_bonus += affixes.into_iter().flatten().map(AlienAffix::points).sum::<f32>();
    if affixes.contains(&Some(AlienAffix::Cruel)) {
        let more = |(lo, hi): (i32, i32)| ((lo as f32 * CRUEL).round() as i32, (hi as f32 * CRUEL).ceil() as i32);
        copy.attack = copy.attack.map(|a| AttackDef { damage: more(a.damage), ..a });
        copy.ranged = copy.ranged.map(|r| NaturalRanged { damage: more(r.damage), ..r });
    }
    let copy: &'static PartDef = Box::leak(Box::new(copy));
    copies.made.insert(key, copy);
    copies.origin.insert(address(copy), (plain, affixes));
    copy
}

/// The alien template of a part with or without affixes, at whatever share.
pub fn without_affixes(def: &'static PartDef) -> &'static PartDef {
    let whole = whole_part(def);
    affixes_of(whole).map_or(whole, |(plain, _)| plain)
}

/// The template a copy with affixes was made from and its affixes, or None
/// for any other template.
pub(super) fn affixes_of(def: &'static PartDef) -> Option<(&'static PartDef, AlienAffixes)> {
    let copies = AFFIX_COPIES.lock().unwrap_or_else(|e| e.into_inner());
    copies.origin.get(&address(def)).copied()
}
