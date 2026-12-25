//! Consumables (handoff/consumables-build-handoff.md): potions and
//! organs, their per-run random looks and traits, and what the player
//! has learned. The rules that use them live in `game::consume`.
//!
//! Potions (`!`) are unidentified until learned: each kind gets a random
//! look per run ("murky green potion"). Organs (`%`) always show their
//! source species, but what their kind does (one random trait per run)
//! is unknown until one of that kind is used.

use crate::body::{Category, Part, PartDef};
use crate::element::Element;
use crate::game::Species;
use crate::rng::Rng;
use crate::status::{StatusKind, STATIC_HITS, STATIC_POWER, STATIC_TURNS};

/// How many of one kind stack in one carry slot (handoff section 2).
pub const STACK_MAX: u32 = 5;
/// Turns a potion's status lasts unless its row says otherwise. GUESS.
pub const POTION_TURNS: i32 = 20;
/// Turns a bleeding potion bleeds (Chig, 2026-12-23).
pub const BLEEDING_POTION_TURNS: i32 = 8;
/// Frightened power (percent chance a turn to flee) a fear potion puts
/// on, times potency, at most 100. GUESS (roars are 20-30).
pub const FEAR_POWER: i32 = 30;
/// Mulch a mulch potion gives, times potency. GUESS.
pub const MULCH_POTION: u32 = 30;
/// Acceptance a binding potion adds to every part, times potency. GUESS.
pub const BINDING_ACCEPTANCE: f32 = 0.10;
/// Acceptance a rejection potion takes off every part. GUESS.
pub const REJECTION_ACCEPTANCE: f32 = 0.20;
/// Turns after a lost limb that a regrowth potion regrows it. GUESS.
pub const REGROWTH_TURNS: u32 = 20;
/// Radius of a thrown gas potion's cloud (handoff section 2).
pub const GAS_RADIUS: i32 = 1;
/// Max HP a toughness organ adds: source tier x this x potency. GUESS.
pub const TOUGHNESS_PER_TIER: i32 = 2;
/// Acceptance a kinship organ adds: source tier x this x potency. GUESS.
pub const KINSHIP_PER_TIER: f32 = 0.10;
/// Most armour organs can add to one part. GUESS.
pub const HIDE_MAX: i32 = 2;
/// Potion : organ weight for floor spawns. GUESS.
pub const POTION_WEIGHT: u32 = 2;
pub const ORGAN_WEIGHT: u32 = 1;
/// Percent of intelligence tier 3 creatures that carry a potion.
pub const CARRIER_CHANCE: i32 = 25;
/// Organ drop chance on a kill by floor role (handoff section 3). GUESS
/// for medium and low.
pub const DROP_LONER: i32 = 20;
pub const DROP_MEDIUM: i32 = 10;
pub const DROP_LOW: i32 = 5;

/// Potency of a consumable found or made on floor `depth` (1-based):
/// 1 + (depth - 1) / 3, rounded down.
pub fn potency(depth: u32) -> i32 {
    1 + (depth.max(1) as i32 - 1) / 3
}

/// Every potion kind (31).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PotionKind {
    // Good.
    Mending,
    Mulch,
    Binding,
    Regrowth,
    Clarity,
    Budding,
    /// The element's good status (`StatusKind::good_of`).
    Tonic(Element),
    // Bad.
    Rejection,
    Rot,
    Venom,
    /// Poison carrying the element.
    ElemPoison(Element),
    /// The element's bad status (`StatusKind::bad_of`).
    Curse(Element),
    /// Gas: Blinded.
    Ink,
    /// Gas: Frightened.
    Fear,
    /// Gas: Sleep.
    Sleep,
    // Item generation (Chig 25), good: lifts curses on gear.
    Blessed,
}

impl PotionKind {
    /// Every kind that spawns, in a fixed order (look assignment, tests).
    pub fn all() -> Vec<PotionKind> {
        use PotionKind::*;
        let mut v = vec![Mending, Mulch, Binding, Regrowth, Clarity, Budding];
        v.extend(Element::ALL.iter().map(|&e| Tonic(e)));
        v.extend([Rejection, Rot, Venom]);
        v.extend(Element::ALL.iter().map(|&e| ElemPoison(e)));
        v.extend(Element::ALL.iter().map(|&e| Curse(e)));
        v.extend([Ink, Fear, Sleep]);
        v.push(Blessed);
        v
    }

    /// Good for whoever drinks it (enemies drink these, throw the rest).
    pub fn good(self) -> bool {
        use PotionKind::*;
        matches!(self, Mending | Mulch | Binding | Regrowth | Clarity | Budding | Tonic(_) | Blessed)
    }

    /// A gas: a throw hits everything within `GAS_RADIUS`.
    pub fn gas(self) -> bool {
        matches!(self, PotionKind::Ink | PotionKind::Fear | PotionKind::Sleep)
    }

    /// "mending", "fire tonic", "wood poison", "burning": the known name
    /// without "potion" ("a mending potion", "a fire tonic").
    pub fn name(self) -> String {
        use PotionKind::*;
        match self {
            Mending => "mending potion".into(),
            Mulch => "mulch potion".into(),
            Binding => "binding potion".into(),
            Regrowth => "regrowth potion".into(),
            Clarity => "clarity potion".into(),
            Budding => "budding potion".into(),
            Tonic(e) => format!("{} tonic", e.name()),
            Rejection => "rejection potion".into(),
            Rot => "rot potion".into(),
            Venom => "venom potion".into(),
            ElemPoison(e) => format!("{} poison", e.name()),
            Curse(e) => format!("{} potion", curse_word(e)),
            Ink => "ink potion".into(),
            Fear => "fear potion".into(),
            Sleep => "sleep potion".into(),
            Blessed => "blessed potion".into(),
        }
    }

    /// What it does, in plain words, at potency `p`.
    pub fn describe(self, p: i32) -> String {
        use PotionKind::*;
        match self {
            Mending => format!("Heals your {p} most hurt part{} to full.", plural(p)),
            Mulch => format!("+{} mulch. Thrown: leaves the mulch where it lands.", MULCH_POTION * p as u32),
            Binding => format!("+{}% acceptance on every part.", (BINDING_ACCEPTANCE * 100.0) as i32 * p),
            Regrowth => format!("The next limb you lose regrows after {REGROWTH_TURNS} turns."),
            Clarity => "Clears every harmful status.".into(),
            Budding => "Grows one free empty slot of a random kind.".into(),
            Tonic(Element::Lightning) => format!(
                "The next {STATIC_HITS} hits you land within {STATIC_TURNS} turns deal +{} damage and jump to 1 more enemy next to the target (scaled by lightning affinity).",
                STATIC_POWER * p
            ),
            Tonic(e) => format!("{} power {p} for {POTION_TURNS} turns (scaled by {} affinity).", StatusKind::good_of(e).adjective(), e.name()),
            Rejection => format!("-{}% acceptance on every part.", (REJECTION_ACCEPTANCE * 100.0) as i32),
            Rot => "Your most hurt part drops off, loose.".into(),
            Venom => format!("Poisoned, power {p}, for {POTION_TURNS} turns."),
            ElemPoison(e) => format!("{} poison, power {p}, for {POTION_TURNS} turns.", e.name()),
            Curse(Element::Lightning) => format!("One random part goes numb for {POTION_TURNS} turns."),
            Curse(e) => format!("{} power {p} for {} turns.", StatusKind::bad_of(e).adjective(), curse_turns(e)),
            Ink => format!("Gas: blinded, power {p}, for {POTION_TURNS} turns."),
            Fear => format!("Gas: {}% chance a turn to flee, for {POTION_TURNS} turns.", (FEAR_POWER * p).min(100)),
            Sleep => format!("Gas: puts to sleep for {POTION_TURNS} turns."),
            Blessed => "Lifts every curse on your gear: it stays on, but can be taken off. Thrown: lifts the curses on the target's gear.".into(),
        }
    }
}

fn plural(n: i32) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

/// How long an element's bad status from a potion lasts. Bleeding stays on
/// one part, so at full length it destroys a human torso (Chig, 2026-12-23).
pub fn curse_turns(e: Element) -> i32 {
    if e == Element::Metal {
        BLEEDING_POTION_TURNS
    } else {
        POTION_TURNS
    }
}

/// "burning" for the Fire bad-status potion ("burning potion").
fn curse_word(e: Element) -> &'static str {
    match e {
        Element::Wood => "rotting",
        Element::Fire => "burning",
        Element::Earth => "muddy",
        Element::Metal => "bleeding",
        Element::Water => "freezing",
        Element::Lightning => "numbing",
    }
}

/// The six organ kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OrganKind {
    Brain,
    Heart,
    Lungs,
    Stomach,
    Kidney,
    Intestines,
}

impl OrganKind {
    pub const ALL: [OrganKind; 6] = [
        OrganKind::Brain,
        OrganKind::Heart,
        OrganKind::Lungs,
        OrganKind::Stomach,
        OrganKind::Kidney,
        OrganKind::Intestines,
    ];

    pub fn name(self) -> &'static str {
        match self {
            OrganKind::Brain => "brain",
            OrganKind::Heart => "heart",
            OrganKind::Lungs => "lungs",
            OrganKind::Stomach => "stomach",
            OrganKind::Kidney => "kidney",
            OrganKind::Intestines => "intestines",
        }
    }

    pub fn index(self) -> usize {
        OrganKind::ALL.iter().position(|&k| k == self).unwrap_or(0)
    }
}

/// What an organ kind does to the part it is used on (handoff section 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OrganTrait {
    /// The part takes the source's main element (same element: neutral).
    Affinity,
    /// The part's size moves one step toward the source's size.
    Size,
    /// The part gains the source's strongest extra.
    StrongestExtra,
    /// +max HP = source tier x `TOUGHNESS_PER_TIER` x potency.
    Toughness,
    /// +acceptance = source tier x `KINSHIP_PER_TIER` x potency.
    Kinship,
    /// +1 armour (at most `HIDE_MAX` from organs per part).
    Hide,
}

impl OrganTrait {
    pub const ALL: [OrganTrait; 6] = [
        OrganTrait::Affinity,
        OrganTrait::Size,
        OrganTrait::StrongestExtra,
        OrganTrait::Toughness,
        OrganTrait::Kinship,
        OrganTrait::Hide,
    ];
}

/// What a consumable is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Item {
    Potion(PotionKind),
    /// `extra`: the strongest extra of the creature it came from, as its
    /// actual (maybe mutated) body had it at death; None for a floor
    /// spawn, which uses the species' plain body. Organs with different
    /// recorded extras don't stack. `element`: the strongest net element
    /// of that body (mutated or plain), for the affinity organ (balance
    /// fixes 2026-12-19); None for a body with none.
    Organ {
        kind: OrganKind,
        species: Species,
        extra: Option<ExtraDef>,
        element: Option<Element>,
    },
}

/// An extra's part template, compared by identity (templates are static;
/// element and size copies are made once each, `body::elemented` and
/// `body::organ_variant`).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct ExtraDef(#[serde(with = "crate::save::by_name")] pub &'static PartDef);

impl PartialEq for ExtraDef {
    fn eq(&self, other: &ExtraDef) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for ExtraDef {}

/// The strongest extra (highest point value; the first of equals) among
/// `parts`: what a strongest-extra organ gives.
pub fn strongest_extra<'a>(parts: impl IntoIterator<Item = &'a Part>) -> Option<&'static PartDef> {
    parts.into_iter().filter(|x| x.category() == Category::Extra && !x.is_alien()).map(|x| x.def).fold(
        None::<&'static PartDef>,
        |b, d| match b {
            Some(b) if b.point_value() >= d.point_value() => Some(b),
            _ => Some(d),
        },
    )
}

/// A stack of one consumable kind (1 carry slot, up to `STACK_MAX`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Consumable {
    pub item: Item,
    /// Potency P: multiplies the effect's number. Organs keep the P of
    /// the floor they came from.
    pub potency: i32,
    pub count: u32,
}

impl Consumable {
    pub fn potion(kind: PotionKind, potency: i32) -> Consumable {
        Consumable { item: Item::Potion(kind), potency, count: 1 }
    }

    pub fn organ(kind: OrganKind, species: Species, potency: i32) -> Consumable {
        let element = species.body(&mut crate::body::IdGen::default()).base_net_affinity().strongest();
        Consumable { item: Item::Organ { kind, species, extra: None, element }, potency, count: 1 }
    }

    /// An organ from a kill, carrying its source's strongest extra and
    /// strongest element, as its actual body had them.
    pub fn organ_from(
        kind: OrganKind,
        species: Species,
        potency: i32,
        extra: Option<&'static PartDef>,
        element: Option<Element>,
    ) -> Consumable {
        Consumable { item: Item::Organ { kind, species, extra: extra.map(ExtraDef), element }, potency, count: 1 }
    }

    pub fn is_potion(&self) -> bool {
        matches!(self.item, Item::Potion(_))
    }

    /// Same item and potency, whatever the counts: they can share a stack
    /// (up to `STACK_MAX`). Organs: same species, organ and recorded extra.
    pub fn same_kind(&self, other: &Consumable) -> bool {
        self.item == other.item && self.potency == other.potency
    }

    /// Move as many of `other` onto this stack as fit (up to `STACK_MAX`)
    /// if they are the same kind; returns how many moved.
    pub fn top_up(&mut self, other: &mut Consumable) -> u32 {
        if !self.same_kind(other) {
            return 0;
        }
        let n = STACK_MAX.saturating_sub(self.count).min(other.count);
        self.count += n;
        other.count -= n;
        n
    }

    /// Map glyph.
    pub fn glyph(&self) -> char {
        if self.is_potion() {
            '!'
        } else {
            '%'
        }
    }
}

/// A potion's random look: colour word + description word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Look {
    pub colour: usize,
    pub word: usize,
}

/// Colour names with their RGB, for potion looks.
pub const LOOK_COLOURS: [(&str, (u8, u8, u8)); 9] = [
    ("green", (80, 200, 90)),
    ("red", (220, 70, 60)),
    ("blue", (80, 120, 240)),
    ("yellow", (230, 210, 70)),
    ("purple", (170, 90, 210)),
    ("orange", (240, 150, 50)),
    ("white", (235, 235, 235)),
    ("black", (110, 110, 120)),
    ("pink", (240, 130, 180)),
];
pub const LOOK_WORDS: [&str; 6] = ["murky", "fizzing", "glowing", "cloudy", "oily", "sparkling"];

impl Look {
    /// "murky green".
    pub fn name(self) -> String {
        format!("{} {}", LOOK_WORDS[self.word], LOOK_COLOURS[self.colour].0)
    }

    pub fn rgb(self) -> (u8, u8, u8) {
        LOOK_COLOURS[self.colour].1
    }
}

/// The run's random looks and traits, and what the player knows.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Lore {
    /// A look per potion kind, in `PotionKind::all()` order.
    looks: Vec<(PotionKind, Look)>,
    /// A trait per organ kind, in `OrganKind::ALL` order.
    traits: [OrganTrait; 6],
    pub known_potions: Vec<PotionKind>,
    pub known_organs: Vec<OrganKind>,
}

impl Lore {
    /// Fixed per seed, from its own RNG so the game RNG is untouched.
    pub fn new(seed: u64) -> Lore {
        let mut rng = Rng::new(seed ^ 0x9E37_79B9_7F4A_7C15);
        let mut pool: Vec<Look> = (0..LOOK_COLOURS.len())
            .flat_map(|colour| (0..LOOK_WORDS.len()).map(move |word| Look { colour, word }))
            .collect();
        let looks = PotionKind::all()
            .into_iter()
            .map(|k| {
                let i = rng.index(pool.len());
                (k, pool.swap_remove(i))
            })
            .collect();
        let mut traits = OrganTrait::ALL;
        for i in (1..traits.len()).rev() {
            let j = rng.index(i + 1);
            traits.swap(i, j);
        }
        Lore { looks, traits, known_potions: Vec::new(), known_organs: Vec::new() }
    }

    /// Give a look no other kind has to every kind a save from an older
    /// version doesn't know yet.
    pub fn catch_up(&mut self) {
        for k in PotionKind::all() {
            if self.looks.iter().any(|(o, _)| *o == k) {
                continue;
            }
            let free: Vec<Look> = (0..LOOK_COLOURS.len())
                .flat_map(|colour| (0..LOOK_WORDS.len()).map(move |word| Look { colour, word }))
                .filter(|l| self.looks.iter().all(|(_, o)| o != l))
                .collect();
            let sum: usize = self.looks.iter().map(|(_, l)| l.colour * LOOK_WORDS.len() + l.word).sum();
            self.looks.push((k, free[sum % free.len()]));
        }
    }

    pub fn look(&self, kind: PotionKind) -> Look {
        self.looks.iter().find(|(k, _)| *k == kind).map(|(_, l)| *l).unwrap_or(Look { colour: 0, word: 0 })
    }

    pub fn organ_trait(&self, kind: OrganKind) -> OrganTrait {
        self.traits[kind.index()]
    }

    pub fn knows_potion(&self, kind: PotionKind) -> bool {
        self.known_potions.contains(&kind)
    }

    pub fn knows_organ(&self, kind: OrganKind) -> bool {
        self.known_organs.contains(&kind)
    }

    /// Learn a potion kind; true if it was new.
    pub fn learn_potion(&mut self, kind: PotionKind) -> bool {
        if self.knows_potion(kind) {
            return false;
        }
        self.known_potions.push(kind);
        true
    }

    /// Learn an organ kind; true if it was new.
    pub fn learn_organ(&mut self, kind: OrganKind) -> bool {
        if self.knows_organ(kind) {
            return false;
        }
        self.known_organs.push(kind);
        true
    }

    /// Unknown potion kinds, in `PotionKind::all()` order.
    pub fn unknown_potions(&self) -> Vec<PotionKind> {
        PotionKind::all().into_iter().filter(|k| !self.knows_potion(*k)).collect()
    }

    /// What the player calls it: "murky green potion" / "mending potion",
    /// "rat heart". Counts above 1 prefix the number ("3 rat hearts" is
    /// not attempted: "rat heart x3").
    pub fn name(&self, c: &Consumable) -> String {
        let base = match c.item {
            Item::Potion(k) if self.knows_potion(k) => k.name(),
            Item::Potion(k) => format!("{} potion", self.look(k).name()),
            Item::Organ { kind, species, .. } => format!("{} {}", species.name(), kind.name()),
        };
        if c.count > 1 {
            format!("{base} x{}", c.count)
        } else {
            base
        }
    }

    /// One plain description line: the known effect, or "Effect unknown".
    pub fn describe(&self, c: &Consumable) -> String {
        match c.item {
            Item::Potion(k) if self.knows_potion(k) => k.describe(c.potency),
            Item::Organ { kind, species, .. } if self.knows_organ(kind) => {
                format!("Use on a part: {}", trait_text(self.organ_trait(kind), species, c.potency))
            }
            _ => "Effect unknown.".to_string(),
        }
    }
}

/// What a trait does whatever the organ came from, for the run screen.
pub fn trait_summary(t: OrganTrait) -> &'static str {
    match t {
        OrganTrait::Affinity => "The part takes the main element of the creature it came from.",
        OrganTrait::Size => "The part's size moves one step toward that of the creature it came from.",
        OrganTrait::StrongestExtra => "The part gains the strongest extra of the creature it came from.",
        OrganTrait::Toughness => "More max HP for the part, by the tier of the creature it came from.",
        OrganTrait::Kinship => "More acceptance for the part, by the tier of the creature it came from.",
        OrganTrait::Hide => "+1 armour for the part.",
    }
}

/// "part gains fire affinity" for a trait from `species` at potency `p`.
pub fn trait_text(t: OrganTrait, species: Species, p: i32) -> String {
    let tier = species.tier() as i32;
    match t {
        OrganTrait::Affinity => "the part takes this creature's main element (its own element: neutral).".to_string(),
        OrganTrait::Size => format!("the part's size moves one step toward {}.", species.size_class()),
        OrganTrait::StrongestExtra => "the part gains this creature's strongest extra.".to_string(),
        OrganTrait::Toughness => format!("+{} max HP.", tier * TOUGHNESS_PER_TIER * p),
        OrganTrait::Kinship => {
            format!("+{}% acceptance.", (tier as f32 * KINSHIP_PER_TIER * p as f32 * 100.0).round() as i32)
        }
        OrganTrait::Hide => format!("+1 armour (at most +{HIDE_MAX} from organs)."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirty_one_kinds_each_with_its_own_look() {
        let all = PotionKind::all();
        assert_eq!(all.len(), 31);
        let lore = Lore::new(7);
        let mut seen: Vec<Look> = Vec::new();
        for k in all {
            let l = lore.look(k);
            assert!(!seen.contains(&l), "{k:?} shares a look");
            seen.push(l);
        }
    }

    #[test]
    fn an_older_saves_lore_catches_up() {
        let mut lore = Lore::new(7);
        let old = lore.looks.clone();
        lore.looks.retain(|(k, _)| {
            !matches!(k, PotionKind::Tonic(Element::Lightning) | PotionKind::Curse(Element::Lightning))
        });
        lore.catch_up();
        assert_eq!(lore.looks.len(), 31);
        for (i, (k, l)) in lore.looks.iter().enumerate() {
            assert!(lore.looks[..i].iter().all(|(_, o)| o != l), "{k:?} shares a look");
            assert!(old.contains(&(*k, *l)) || matches!(k, PotionKind::Tonic(_) | PotionKind::Curse(_)));
        }
    }

    #[test]
    fn looks_and_traits_are_fixed_per_seed_and_differ_across_seeds() {
        let a = Lore::new(42);
        let b = Lore::new(42);
        let all = PotionKind::all();
        assert!(all.iter().all(|&k| a.look(k) == b.look(k)));
        assert!(OrganKind::ALL.iter().all(|&k| a.organ_trait(k) == b.organ_trait(k)));
        let differs = (1..20u64).any(|s| {
            let c = Lore::new(s);
            all.iter().any(|&k| c.look(k) != a.look(k))
        });
        assert!(differs);
        let mut t: Vec<OrganTrait> = OrganKind::ALL.iter().map(|&k| a.organ_trait(k)).collect();
        t.dedup();
        assert_eq!(t.len(), 6, "each organ kind gets its own trait");
    }

    #[test]
    fn potency_by_floor() {
        assert_eq!([1, 2, 3, 4, 5, 6, 7, 10].map(potency), [1, 1, 1, 2, 2, 2, 3, 4]);
    }

    #[test]
    fn names_unknown_then_known() {
        let mut lore = Lore::new(3);
        let c = Consumable::potion(PotionKind::Mending, 1);
        assert!(lore.name(&c).ends_with(" potion"));
        assert_ne!(lore.name(&c), "mending potion");
        assert_eq!(lore.describe(&c), "Effect unknown.");
        assert!(lore.learn_potion(PotionKind::Mending));
        assert_eq!(lore.name(&c), "mending potion");
        assert!(!lore.learn_potion(PotionKind::Mending));
    }

    #[test]
    fn stacks_to_five() {
        let mut a = Consumable::potion(PotionKind::Rot, 1);
        a.count = 4;
        let mut b = Consumable::potion(PotionKind::Rot, 1);
        b.count = 3;
        assert_eq!(a.top_up(&mut b), 1);
        assert_eq!((a.count, b.count), (5, 2));
        assert_eq!(a.top_up(&mut b), 0, "full");
        let mut c = Consumable::potion(PotionKind::Rot, 2);
        assert!(!c.same_kind(&a), "different potency doesn't stack");
        assert_eq!(Consumable::potion(PotionKind::Rot, 1).top_up(&mut c), 0);
    }
}
