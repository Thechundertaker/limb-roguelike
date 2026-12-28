//! Bodies made of parts.
//!
//! A body is a tree of parts. Every part has its own HP and a list of slots.
//! Every slot has one of the five category types (head, structural, limb,
//! appendage, extra) and only takes a part of that category.
//! What a body can do comes from its parts: heads give accuracy and vision,
//! the biggest torso sets size, limbs in lower slots give speed, evasion and
//! damage, limbs in upper slots give accuracy, and appendages (plus some
//! heads) provide the attacks. Extras (whiskers, wings) never attack;
//! each has its own passive effect (`ExtraEffect`).
//!
//! Numbers marked GUESS are placeholders to tune once the game is playable.

mod extra_effect;
pub use extra_effect::*;
mod part_def;
pub use part_def::*;
mod part_copies;
pub use part_copies::*;
mod alien;
pub use alien::*;
mod alien_core;
mod alien_affixes;
pub use alien_affixes::*;
mod prowess;
pub use prowess::*;
mod conqueror;
pub use conqueror::*;
mod part_prices;
pub use part_prices::*;
mod part;
pub use part::*;
mod growth;
mod tree_view;
mod derived_stats;
pub use derived_stats::TUNNEL_SIZE;
mod doubled;
mod gear_use;
pub use gear_use::*;
mod attacks;
mod surgery;
mod table_surgery;
mod part_stats;
pub use part_stats::*;
mod random_start;
pub use random_start::*;

use crate::creatures;
use std::collections::{HashMap, HashSet};

use crate::element::Element;
use crate::items::{Gear, GearId, RangeDef};
use crate::map::Moves;
use crate::rng::Rng;
use crate::status::Inflict;

/// `extra_total!(body, Speed)`: the sum of every active `ExtraEffect::Speed`
/// amount on the body, as an `f32` (see `Body::extra_sum`).
macro_rules! extra_total {
    ($body:expr, $effect:ident) => {
        $body.extra_sum(|e| if let $crate::body::ExtraEffect::$effect(x) = e { x as f32 } else { 0.0 })
    };
}
pub(crate) use extra_total;

pub type PartId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Category {
    Head,
    Structural,
    Limb,
    Appendage,
    /// Whiskers, wings and the like: no attacks, a passive effect each.
    /// Extra slots only come from some parts' own slots and from
    /// acceptance, never from mulch.
    Extra,
}

impl Category {
    /// Lower-case name, for slot labels ("empty limb slot").
    pub fn name(self) -> &'static str {
        match self {
            Category::Head => "head",
            Category::Structural => "structural",
            Category::Limb => "limb",
            Category::Appendage => "appendage",
            Category::Extra => "extra",
        }
    }

    /// All five categories, in a fixed order.
    #[cfg_attr(not(test), allow(dead_code))]
    pub const ALL: [Category; 5] =
        [Category::Head, Category::Structural, Category::Limb, Category::Appendage, Category::Extra];

    /// The refusal for putting a part of the wrong category in a slot of
    /// this type.
    pub fn only_takes(self) -> &'static str {
        match self {
            Category::Head => "that slot only takes a head",
            Category::Structural => "that slot only takes a structural part",
            Category::Limb => "that slot only takes a limb",
            Category::Appendage => "that slot only takes an appendage",
            Category::Extra => "that slot only takes an extra",
        }
    }

    /// Refusal text for armour that doesn't fit a part.
    pub fn only_takes_armour(self) -> &'static str {
        match self {
            Category::Head => "that armour only fits a head",
            Category::Structural => "that armour only fits a torso",
            Category::Limb => "that armour only fits a limb",
            Category::Appendage => "that armour only fits an appendage",
            Category::Extra => "that armour only fits an extra",
        }
    }

    /// The name with "a" or "an" in front ("a limb", "an appendage").
    pub fn with_article(self) -> &'static str {
        match self {
            Category::Head => "a head",
            Category::Structural => "a structural part",
            Category::Limb => "a limb",
            Category::Appendage => "an appendage",
            Category::Extra => "an extra",
        }
    }
}

/// Which slot type a limb is in. Only meaningful for limbs; the player can
/// switch it for free.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LimbPos {
    Upper,
    Lower,
}

impl LimbPos {
    pub fn name(self) -> &'static str {
        match self {
            LimbPos::Upper => "upper",
            LimbPos::Lower => "lower",
        }
    }
    pub fn flipped(self) -> LimbPos {
        match self {
            LimbPos::Upper => LimbPos::Lower,
            LimbPos::Lower => LimbPos::Upper,
        }
    }
}

/// Every attack is blunt or sharp (design doc, damage types).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageType {
    /// Also hits the part the target hangs from for 10% of the damage.
    Blunt,
    /// May sever the target part outright, based on its missing HP.
    Sharp,
    /// Element-only (a breath, spray or glare): neither blunt nor sharp,
    /// so no sever and no spill. Its element comes from the part
    /// (`PartDef::element`, copied into `Attack::element`).
    Elemental,
}

impl DamageType {
    pub fn name(self) -> &'static str {
        match self {
            DamageType::Blunt => "blunt",
            DamageType::Sharp => "sharp",
            DamageType::Elemental => "elemental",
        }
    }
}

/// A ranged attack a part makes by itself, with no item (a spider's web,
/// a drake's fire). Group C: it fires `charges` times, then needs
/// `recharge` of its owner's turns to refill (a 1-shot attack every N
/// turns has charges 1, recharge N), and may put a status on what it hits.
/// Damage (0, 0) means the shot only carries its status.
#[derive(Clone, Debug)]
pub struct NaturalRanged {
    pub verb: &'static str,
    pub damage: (i32, i32),
    pub size: i32,
    pub kind: DamageType,
    pub range: RangeDef,
    pub charges: u32,
    pub recharge: u32,
    pub inflict: Option<Inflict>,
}

impl NaturalRanged {
    /// "web: 4 tiles, -50 speed for 3 turns, every 5 turns", with the
    /// shot's element: "breathe: 3 tiles, 3-6 fire"
    /// for an element-only shot, "3-6 blunt + earth" for a mixed one.
    pub fn describe_el(&self, element: Option<Element>) -> String {
        let mut bits = vec![format!("{}: {} tiles", self.verb, self.range.max)];
        if self.damage.1 > 0 {
            let kind = match (self.kind, element) {
                (DamageType::Elemental, Some(e)) => e.name().to_string(),
                (k, Some(e)) => format!("{} + {}", k.name(), e.name()),
                (k, None) => k.name().to_string(),
            };
            bits.push(format!("{}-{} {kind}", self.damage.0, self.damage.1));
        }
        if let Some(i) = self.inflict {
            bits.push(i.describe());
        }
        if self.charges > 1 {
            bits.push(format!("{} shots, regrow in {} turns", self.charges, self.recharge));
        } else if self.recharge > 0 {
            bits.push(format!("every {} turns", self.recharge));
        }
        bits.join(", ")
    }
}

#[derive(Clone, Debug)]
pub struct AttackDef {
    pub verb: &'static str,
    pub damage: (i32, i32),
    /// Attack size on the 1 to 5 scale (a fist is 2).
    pub size: i32,
    /// Blunt (fists, kicks, headbutts, pounding) or sharp (claws, teeth,
    /// pincers, mandibles, stingers). The attack's damage type comes from
    /// here; a held weapon overrides it (`Body::attacks`).
    pub kind: DamageType,
}

impl AttackDef {
    /// Blunt or sharp.
    pub fn damage_type(&self) -> DamageType {
        self.kind
    }
}

/// An attack a body can make right now, with limb bonuses applied.
#[derive(Clone, Debug)]
pub struct Attack {
    /// The part making the attack.
    pub source: PartId,
    pub source_name: &'static str,
    pub verb: &'static str,
    pub damage: (i32, i32),
    pub size: i32,
    pub accuracy: i32,
    /// Blunt or sharp, from the attacking part's own `AttackDef` (a fist
    /// is blunt, a claw sharp), never from the verb or the limb it is on.
    /// A weapon held in the attacking part sets this instead.
    pub damage_type: DamageType,
    /// The attack's element: the source part's `PartDef::element`, None
    /// for a held weapon or launcher (weapons get elements in a later
    /// items pass).
    pub element: Option<Element>,
    /// The held weapon or launcher making the attack, if any.
    pub weapon: Option<GearId>,
    /// Other hands helping to hold the weapon; they gain acceptance when it
    /// attacks, like `source`.
    pub helpers: Vec<PartId>,
    /// Range stats for a ranged attack (a launcher shot or a natural ranged
    /// attack); None for melee.
    pub range: Option<RangeDef>,
}

impl Attack {
    pub fn average_damage(&self) -> f32 {
        (self.damage.0 + self.damage.1) as f32 / 2.0
    }
}

/// Hands out part ids that are unique across the whole game, so parts can
/// move between bodies, the floor and the inventory.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct IdGen(PartId);

impl IdGen {
    /// A generator whose ids all come after every id in `body`, to add
    /// parts to a body made by another generator (`mutate`).
    pub fn after(body: &Body) -> IdGen {
        IdGen(body.parts.iter().map(|p| p.id).max().unwrap_or(0))
    }

    pub fn next(&mut self) -> PartId {
        self.0 += 1;
        self.0
    }
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Body {
    pub parts: Vec<Part>,
    /// Weapons and launchers held in hands.
    pub grips: Vec<Grip>,
    /// The player's remembered slot layout: the slots (place on the part
    /// and kind) at each position in the body tree, kept when the part
    /// there is lost. It holds the starting body's layout slots, every
    /// slot bought since. Head slots a regrowing torso grows
    /// (`SlotOrigin::Regrown`) are never in it. None for bodies that do
    /// not remember (enemies).
    #[serde(with = "crate::save::by_name")]
    pub memory: Option<HashMap<Position, Vec<RememberedSlot>>>,
    /// Extras pass: the body stood still on its last turn, so `WhenStill`
    /// effects apply (mirrors `Reactive::still`, set by the game).
    pub still: bool,
    /// Gear this body was given on purpose (the three-headed ogre's
    /// maul): it holds on to it even when its bare hands would do more
    /// (`Game::weapon_weakens`). Only this body: the piece is ordinary
    /// gear in anyone else's hands.
    pub given_gear: Option<GearId>,
    /// The player's body: its limbs and appendages are disabled under 1 HP
    /// and destroyed only at `LIMB_DESTROYED_AT` x their max HP below 0.
    /// False for every other creature, whose parts all go at 0 HP.
    pub limbs_hold: bool,
    /// It lost a halo and fell (`game::halo`): `FALLEN_DAMAGE` more damage
    /// for the rest of its life.
    pub fallen: bool,
    /// What it does better than its parts would.
    #[serde(default)]
    pub prowess: Prowess,
    /// The part an alien lives by (`alien_core`). None: it lives by its heads.
    pub core: Option<PartId>,
}

/// Extra damage of a fallen body, as a share. GUESS.
pub const FALLEN_DAMAGE: f32 = 0.2;

/// One remembered layout slot (`Body::memory`): its place on the part, its
/// type, and whether it was bought (bought ones count for the slot price
/// of the part that has them).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RememberedSlot {
    pub step: Step,
    pub kind: Category,
    pub bought: bool,
}

/// One row of the body tree, for display.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BodyRow {
    Part { id: PartId, depth: usize },
    EmptySlot { holder: PartId, slot: usize, depth: usize },
}

impl BodyRow {
    pub fn depth(&self) -> usize {
        match self {
            BodyRow::Part { depth, .. } | BodyRow::EmptySlot { depth, .. } => *depth,
        }
    }

    /// The row's part, if it is a part and not an empty slot.
    pub fn part_id(&self) -> Option<PartId> {
        match self {
            BodyRow::Part { id, .. } => Some(*id),
            BodyRow::EmptySlot { .. } => None,
        }
    }
}

/// A row of a collapsible body list (see `Body::tree_rows`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeRow {
    pub row: BodyRow,
    /// Something (a part or an empty slot) is attached under this row, so
    /// it shows a fold arrow.
    pub has_children: bool,
    /// Folded: the rows under it are hidden.
    pub collapsed: bool,
}

impl Body {
    /// A copy of this body with fresh part ids, so one generated creature
    /// type can spawn many times (`mutate::Kind`). Held and worn gear is
    /// not copied.
    pub fn reissued(&self, ids: &mut IdGen) -> Body {
        let map: HashMap<PartId, PartId> = self.parts.iter().map(|p| (p.id, ids.next())).collect();
        let parts = self
            .parts
            .iter()
            .map(|p| {
                let mut p = p.clone();
                p.id = map[&p.id];
                for s in p.slots.iter_mut().flatten() {
                    *s = map[s];
                }
                p.armour = None;
                p.ring = None;
                p
            })
            .collect();
        Body {
            parts,
            grips: Vec::new(),
            memory: None,
            still: false,
            given_gear: None,
            limbs_hold: false,
            fallen: false,
            prowess: Prowess::default(),
            core: self.core.map(|id| map[&id]),
        }
    }

    /// Whether `p` stays on under 1 HP, disabled: any alien part, and the
    /// player's limbs. A hollow part may be all that keeps the body alive,
    /// so it can't.
    fn holds_on(&self, p: &Part) -> bool {
        p.is_alien()
            || self.limbs_hold
                && matches!(p.category(), Category::Limb | Category::Appendage)
                && !p.all_extras().any(|e| e == ExtraEffect::Hollow)
    }

    /// Whether the part has lost enough HP to be destroyed: at 0, or for the
    /// player's limbs and appendages at `LIMB_DESTROYED_AT` x max HP below 0.
    /// An alien part never is, unless the body dies with it.
    pub fn is_spent(&self, id: PartId) -> bool {
        self.part(id).is_some_and(|p| {
            if p.is_alien() {
                return self.dies_with(p);
            }
            p.hp <= if self.holds_on(p) { -LIMB_DESTROYED_AT * p.max_hp() } else { 0 }
        })
    }

    /// Work out which parts are disabled (`Part::disabled`): every part that
    /// holds on under 1 HP and whatever grows on it, except heads, torsos and
    /// hollow parts. What hangs from a disabled alien head or torso works on
    /// (GUESS). Also brings the alien parts up to date. Returns the parts that just stopped
    /// working and the ones that just started again.
    pub fn refresh_disabled(&mut self) -> (Vec<PartId>, Vec<PartId>) {
        let (mut stopped, mut started) = (Vec::new(), Vec::new());
        self.refresh_alien_parts();
        if !self.limbs_hold && !self.parts.iter().any(Part::is_alien) {
            return (stopped, started);
        }
        let trunk = |p: &Part| matches!(p.category(), Category::Head | Category::Structural);
        let mut off: Vec<PartId> = self.parts.iter().filter(|p| p.hp < 1 && self.holds_on(p)).map(|p| p.id).collect();
        let mut i = 0;
        while i < off.len() {
            if self.part(off[i]).is_some_and(trunk) {
                i += 1;
                continue;
            }
            for c in self.children(off[i]) {
                let goes = self.part(c).is_some_and(|p| !trunk(p) && !p.all_extras().any(|e| e == ExtraEffect::Hollow));
                if goes && !off.contains(&c) {
                    off.push(c);
                }
            }
            i += 1;
        }
        for p in self.parts.iter_mut() {
            let now = off.contains(&p.id);
            if now != p.disabled {
                p.disabled = now;
                if now { &mut stopped } else { &mut started }.push(p.id);
            }
        }
        (stopped, started)
    }

    /// The body as it would be with every part working, for what a disabled
    /// or numbed part goes on doing: holding gear and carrying the pack.
    /// None if every part works.
    fn as_if_whole(&self) -> Option<Body> {
        if self.parts.iter().all(|p| p.works()) {
            return None;
        }
        let mut b = self.clone();
        b.limbs_hold = false;
        for p in b.parts.iter_mut() {
            p.disabled = false;
            p.numbed = false;
        }
        Some(b)
    }

    /// Whether the gear in `g` can be used: its main hand works, and the
    /// working hands on it are enough to hold it.
    pub fn grip_works(&self, g: &Grip) -> bool {
        let off = |h: &PartId| self.part(*h).is_some_and(|p| !p.works());
        if !g.hands.iter().any(off) {
            return true;
        }
        let working: Vec<PartId> = g.hands.iter().copied().filter(|h| !off(h)).collect();
        // Grip extras count as if working: what is active depends in turn on
        // which grips work.
        !off(&g.hands[0]) && self.as_if_whole().is_none_or(|whole| whole.hands_can_hold(&working, g.gear.size()))
    }

    /// Whether a guardian seal is on this body.
    pub fn has_seal(&self) -> bool {
        self.parts.iter().any(|p| p.is_seal())
    }

    pub fn part(&self, id: PartId) -> Option<&Part> {
        self.parts.iter().find(|p| p.id == id)
    }

    pub fn part_mut(&mut self, id: PartId) -> Option<&mut Part> {
        self.parts.iter_mut().find(|p| p.id == id)
    }

    /// The part and slot index holding `id`, if any.
    pub fn holder_of(&self, id: PartId) -> Option<(PartId, usize)> {
        self.parts.iter().find_map(|p| p.slots.iter().position(|s| *s == Some(id)).map(|i| (p.id, i)))
    }

    pub fn parent(&self, id: PartId) -> Option<&Part> {
        self.holder_of(id).and_then(|(h, _)| self.part(h))
    }

    pub fn children(&self, id: PartId) -> Vec<PartId> {
        self.part(id).map(|p| p.slots.iter().flatten().copied().collect()).unwrap_or_default()
    }

    /// The parts joined to `id` in the tree: its children in slot order,
    /// then the part holding it.
    fn neighbours(&self, id: PartId) -> Vec<PartId> {
        let mut near = self.children(id);
        near.extend(self.holder_of(id).map(|(h, _)| h));
        near
    }

    pub fn is_alive(&self) -> bool {
        self.parts.iter().any(|p| self.lives_by(p))
    }

    /// Creature batch 3 (`ExtraEffect::Hollow`): a living part of the body
    /// carries Hollow, so it lives without a head.
    pub fn is_hollow(&self) -> bool {
        self.parts.iter().any(|p| p.hp > 0 && p.has_extra(ExtraEffect::Hollow))
    }

    /// Total point value: the sum of part point values, with an effect
    /// that does not stack (a leap, burrowing) counted once however many
    /// parts carry it (`creatures::points::body_points`). Used for score
    /// per kill.
    pub fn total_points(&self) -> f32 {
        creatures::points::body_points(self.parts.iter().map(|p| whole_part(p.def)))
    }

    /// Distance from this part to the closest head, at least 1 (a head is
    /// 1). Walking the body tree from a head, every part stepped onto adds
    /// 1, except structural parts: the first one on the path adds 1, and
    /// further ones alternate +0, +1, +0, ... So a human torso is 1, arms
    /// and legs 2, hands and feet 3, and in head > torso > torso > torso >
    /// arm the torsos are 1, 1, 2 and the arm 3. Uses the nearest living
    /// head (any head if none is alive). A part not connected to a head
    /// counts as 1.
    pub fn distance_to_head(&self, id: PartId) -> u32 {
        if self.part(id).is_none() {
            return 1;
        }
        let heads: Vec<&Part> = self.parts.iter().filter(|p| p.category() == Category::Head).collect();
        let living: Vec<PartId> = heads.iter().filter(|p| p.hp > 0).map(|p| p.id).collect();
        let starts = if living.is_empty() { heads.iter().map(|p| p.id).collect() } else { living };
        starts.into_iter().filter_map(|h| self.path_cost(h, id)).min().unwrap_or(0).max(1)
    }

    /// Cost of walking from `from` to `to` under the torso rule, or None if
    /// they are not connected.
    fn path_cost(&self, from: PartId, to: PartId) -> Option<u32> {
        // Depth-first walk of the tree as an undirected graph, carrying
        // (part, previous part, distance, structural parts passed).
        let mut stack = vec![(from, None::<PartId>, 0u32, 0u32)];
        while let Some((cur, prev, dist, structs)) = stack.pop() {
            if cur == to {
                return Some(dist);
            }
            for n in self.neighbours(cur) {
                if Some(n) == prev {
                    continue;
                }
                let Some(part) = self.part(n) else { continue };
                let (step, structs) = if part.category() == Category::Structural {
                    let count = structs + 1;
                    // First structural part +1; extras alternate +0, +1.
                    let step = if count == 1 || (count - 1) % 2 == 0 { 1 } else { 0 };
                    (step, count)
                } else {
                    (1, structs)
                };
                stack.push((n, Some(cur), dist + step, structs));
            }
        }
        None
    }

    // ---- Changing the body ----
}

#[cfg(test)]
mod tests;
