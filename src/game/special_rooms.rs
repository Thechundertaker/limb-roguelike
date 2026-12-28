//! Special rooms (special rooms handoff, 2026-12-22): a vault, a nest, a
//! shrine or a graft room (its table is `graft_room`) in one or two of a
//! floor's dead ends, never on the way to the stairs. What is decided is
//! Chig's; numbers marked GUESS are not.
//!
//! They are planned before the floor is filled (`plan_special_rooms`), so
//! that nothing else moves in, and filled last (`fill_special_rooms`), both
//! on a random stream of their own.

use super::floors::{between, budgets, group_size, with_article};
use super::*;
use crate::consumables::{self as cons, strongest_extra, Consumable, ExtraDef, OrganKind};
use crate::items::{GearDef, ALL_GEAR};
use crate::mapgen::{dead_ends, Door};
use crate::mutate;
use crate::theme::Home;

/// Percent chance of a second special room, from floor 2 on. GUESS.
pub const SECOND_ROOM_CHANCE: i32 = 50;
/// Things to choose from in a vault (Chig).
pub const VAULT_PRIZES: usize = 3;
/// Percent of vaults that hold gear; the rest hold parts (Chig: half).
pub const GEAR_VAULT_CHANCE: i32 = 50;
/// How far the guard's budget lies from the medium one to the loner's.
/// GUESS, simmed (docs/balance/special-rooms.md).
pub const GUARD_SHARE: f32 = 0.5;
/// A nest's budget over a normal room's (Chig).
pub const NEST_BUDGET_MULT: f32 = 1.5;
/// Organs in a nest (Chig).
pub const NEST_ORGANS: usize = 2;
/// A nest's mulch on floor 1: a cheap slot's worth (Chig). It grows with
/// the floor's low budget (GUESS).
pub const NEST_MULCH: f32 = 100.0;
/// The acceptance a part needs before a shrine takes it (Chig).
pub const SHRINE_ACCEPTANCE: f32 = 0.5;
/// A shrine's gift is this many times an organ's (Chig: about twice).
pub const GIFT_MULT: i32 = 2;
/// A prize part or a gift comes from the best of this many creatures rolled
/// on the loner's budget, so that they are strong ones. GUESS.
pub const STRONG_ROLLS: usize = 3;
/// A prize part is one of its creature's this many best. GUESS.
pub const BEST_PARTS: usize = 3;
/// Giving a part to a shrine takes one turn. GUESS.
pub const OFFER_COST: i32 = TURN;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpecialKind {
    /// Three prizes and a guard: take one, the others crumble.
    Vault,
    /// A big group of one weak type, and loot from their own kind.
    Nest,
    /// An altar that takes a part of yours for a lasting gift.
    Shrine,
    /// An operating table that works once.
    GraftRoom,
}

impl SpecialKind {
    pub const ALL: [SpecialKind; 4] =
        [SpecialKind::Vault, SpecialKind::Nest, SpecialKind::Shrine, SpecialKind::GraftRoom];

    pub fn name(self) -> &'static str {
        match self {
            SpecialKind::Vault => "Vault",
            SpecialKind::Nest => "Nest",
            SpecialKind::Shrine => "Shrine",
            SpecialKind::GraftRoom => "Graft room",
        }
    }

    /// What the encyclopedia says of it.
    pub fn describe(self) -> &'static str {
        match self {
            SpecialKind::Vault => "Three prizes and one guard, stronger than most creatures of the floor. You may take one prize: the other two crumble. The prizes are gear one quality step better than usual, or parts of strong creatures. No creature can take them. The guard keeps to its room unless something draws it out.",
            SpecialKind::Nest => "A pack of one of the floor's weak creatures, half again as many as a normal room holds. They guard their nest. In it lie two of their organs and a pile of mulch.",
            SpecialKind::Shrine => "An altar that takes one body part for good and gives another part a lasting gift, which you see before you pay. The part you give must be at least 50% accepted, and can't be your last head. Its slot stays, so you can graft something new there. Each shrine works once.",
            SpecialKind::GraftRoom => "An operating table that works once. Choose one of three operations, each 5 turns long. A careful graft swaps in a loose part that keeps all the acceptance of the part it replaces, and its acceptance slot. A guided evolve costs its normal mulch, but you pick the result. Reshaping turns an empty slot, except an extra slot, into a head, structural, limb or appendage slot for good.",
        }
    }
}

/// One of the things a vault offers.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
// At most three on a floor: the size gap costs nothing.
#[allow(clippy::large_enum_variant)]
pub enum Prize {
    Gear(Gear),
    Part(Part),
}

impl Prize {
    pub fn name(&self) -> String {
        match self {
            Prize::Gear(g) => g.label(),
            Prize::Part(p) => p.name().to_string(),
        }
    }
}

/// What a shrine gives one of your parts.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Gift {
    MaxHp(i32),
    Armour(i32),
    Element(Element),
    Extra(ExtraDef),
}

impl Gift {
    /// "+8 max HP", "fire affinity", "the venom gland (...)".
    pub fn text(self) -> String {
        match self {
            Gift::MaxHp(n) => format!("+{n} max HP"),
            Gift::Armour(n) => format!("+{n} armour"),
            Gift::Element(e) => format!("{} affinity", e.name()),
            Gift::Extra(x) => format!("the {} ({})", x.0.name, x.0.upside_text()),
        }
    }

    /// Why this part would gain nothing from it, if so.
    pub fn refusal(self, p: &Part) -> Option<String> {
        match self {
            Gift::MaxHp(_) => None,
            Gift::Armour(_) => (p.organ.armour >= cons::HIDE_MAX).then(|| "its hide can't get tougher".to_string()),
            Gift::Element(e) => (p.def.element == Some(e)).then(|| format!("it already has {} affinity", e.name())),
            Gift::Extra(x) => {
                let has = p.def.name == x.0.name || p.organ.extras.iter().any(|o| o.name == x.0.name);
                has.then(|| format!("it already has the {}", x.0.name))
            }
        }
    }

    /// What of it this part would gain: a hide stops at `HIDE_MAX`.
    pub fn on(self, p: &Part) -> Gift {
        match self {
            Gift::Armour(n) => Gift::Armour(n.min(cons::HIDE_MAX - p.organ.armour).max(0)),
            g => g,
        }
    }

    /// Give it to a part. The log line for it.
    fn give(self, p: &mut Part) -> String {
        let name = p.name();
        match self.on(p) {
            Gift::MaxHp(n) => {
                p.organ.hp += n;
                p.hp += n;
                format!("Your {name} toughens (+{n} max HP).")
            }
            Gift::Armour(n) => {
                p.organ.armour += n;
                format!("Your {name} grows a tougher hide (+{n} armour).")
            }
            Gift::Element(e) => {
                let old = p.def;
                p.def = body::organ_variant(old, Some(e), old.size);
                p.organ.value_def.get_or_insert(old);
                format!("Your {name} gains {} affinity.", e.name())
            }
            Gift::Extra(x) => {
                p.organ.extras.push(x.0);
                format!("Your {name} gains the {}: {}.", x.0.name, x.0.upside_text())
            }
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SpecialRoom {
    /// Index into `Game::rooms`.
    pub room: usize,
    pub kind: SpecialKind,
    /// The player has looked inside.
    pub seen: bool,
    /// A vault's prizes and where they lie; empty once one is taken. They
    /// are kept out of the floor's loot, so no creature can touch them.
    pub prizes: Vec<((i32, i32), Prize)>,
    /// A shrine's gift, until it is used.
    pub gift: Option<Gift>,
    /// The creature type of a nest, for its log line.
    #[serde(with = "crate::save::by_name")]
    pub dweller: Option<crate::names::Name>,
    /// A graft room's table hasn't been used.
    #[serde(default)]
    pub table_ready: bool,
}

impl SpecialRoom {
    /// A room with nothing in it yet.
    pub fn empty(room: usize, kind: SpecialKind) -> SpecialRoom {
        SpecialRoom { room, kind, seen: false, prizes: Vec::new(), gift: None, dweller: None, table_ready: false }
    }
}

/// The loose things of a floor's vault that can be prizes: weapons,
/// launchers, shields and armour, not ammo.
pub(super) fn prize_bases() -> Vec<&'static GearDef> {
    ALL_GEAR.iter().copied().filter(|d| d.rolled && (d.holdable() || d.armour.is_some())).collect()
}

/// The guard's budget on a floor.
pub fn guard_budget(depth: u32) -> f32 {
    between(budgets(depth))
}

/// The mulch in a nest on a floor.
pub fn nest_mulch(depth: u32) -> u32 {
    (NEST_MULCH * budgets(depth).0 / budgets(1).0).round() as u32
}

impl Game {
    /// The special rooms' own random stream for this floor.
    fn special_rng(&self) -> Rng {
        let seed = self.seed.wrapping_mul(0xA24B_AED4_963E_E407).wrapping_add(self.depth as u64 * 0x3000_0005);
        let mut rng = Rng::new(seed.wrapping_add(self.theme.salt(self.depth)));
        // `Rng`'s first roll follows its seed closely (see `theme::on_offer`).
        for _ in 0..8 {
            rng.next_u64();
        }
        rng
    }

    /// Choose the floor's special rooms: one on floor 1, one or two below,
    /// never two of a kind, each in a dead end with no water or chasm in it
    /// (Chig), nor the armoury. A floor with too few of those gets fewer. Returns the stream
    /// to fill them with.
    pub(super) fn plan_special_rooms(&mut self, doors: &[Door], armoury: Option<usize>) -> Rng {
        let mut rng = self.special_rng();
        self.special.clear();
        let skip: Vec<usize> = self.arrival_room.into_iter().chain(self.stairs_room).chain(armoury).collect();
        let mut open = dead_ends(self.rooms.len(), doors, &skip);
        open.retain(|r| self.rooms[*r].tiles().into_iter().all(|t| self.map.tile(t.0, t.1) == Tile::Floor));
        let want = if self.depth >= 2 && rng.percent(SECOND_ROOM_CHANCE) { 2 } else { 1 };
        let mut kinds = SpecialKind::ALL.to_vec();
        if self.theme == Theme::GiantsHall {
            // Never a group there (Chig), and a nest is one.
            kinds.retain(|k| *k != SpecialKind::Nest);
        }
        for _ in 0..want {
            if open.is_empty() {
                break;
            }
            let room = open.remove(rng.index(open.len()));
            let kind = kinds.remove(rng.index(kinds.len()));
            self.special.push(SpecialRoom::empty(room, kind));
        }
        rng
    }

    /// Put what belongs there in the special rooms, once the rest of the
    /// floor is in place.
    pub(super) fn fill_special_rooms(&mut self, mut rng: Rng) {
        std::mem::swap(&mut self.rng, &mut rng);
        for i in 0..self.special.len() {
            match self.special[i].kind {
                SpecialKind::Vault => self.fill_vault(i),
                SpecialKind::Nest => self.fill_nest(i),
                SpecialKind::Shrine => self.fill_shrine(i),
                SpecialKind::GraftRoom => self.fill_graft_room(i),
            }
        }
        std::mem::swap(&mut self.rng, &mut rng);
    }

    /// `n` plain floor tiles about the middle of a room, two apart where
    /// there is room for that, with no gear (rocks) on them.
    pub(super) fn middle_tiles(&self, room: usize, n: usize) -> Vec<(i32, i32)> {
        let mid = self.rooms[room].center();
        let mut tiles: Vec<(i32, i32)> = self.floor_tiles(room).filter(|t| self.gear_at(*t).is_empty()).collect();
        tiles.sort_by_key(|t| ((t.0 - mid.0).pow(2) + (t.1 - mid.1).pow(2), t.1, t.0));
        let mut out: Vec<(i32, i32)> = Vec::new();
        for gap in [2, 1] {
            for t in &tiles {
                if out.len() < n && out.iter().all(|o| distance(*o, *t) >= gap) {
                    out.push(*t);
                }
            }
        }
        out
    }

    /// A strong creature by this floor's measure: the best of
    /// `STRONG_ROLLS` worth at most the loner's budget.
    pub(super) fn strong_species(&mut self) -> Species {
        let loner = budgets(self.depth).2;
        let rolls: Vec<Species> =
            (0..STRONG_ROLLS).map(|_| mutate::pick_template(loner, Home::Anyone, &mut self.rng)).collect();
        rolls
            .into_iter()
            .max_by(|a, b| mutate::species_points(*a).total_cmp(&mutate::species_points(*b)))
            .expect("a roll")
    }

    fn fill_vault(&mut self, i: usize) {
        let room = self.special[i].room;
        let gear = self.rng.percent(GEAR_VAULT_CHANCE);
        let mut bases = prize_bases();
        for pos in self.middle_tiles(room, VAULT_PRIZES) {
            let prize = if gear {
                let base = bases.remove(self.rng.index(bases.len()));
                let mut g = self.roll_better_gear(base, 1);
                // You see what you choose from.
                g.roll.known = true;
                Prize::Gear(g)
            } else {
                Prize::Part(self.prize_part(i))
            };
            self.special[i].prizes.push((pos, prize));
        }
        // The guard is a type of its own, listed with the floor's so the
        // run screen knows its body.
        let taken: Vec<char> = self.kinds.iter().map(Kind::letter).collect();
        let budget = guard_budget(self.depth);
        let guard =
            mutate::make_kind_with(Role::Guard, budget, 1.0, false, &taken, self.theme.home().others(), &mut self.rng);
        let guard = self.pen_guard(room, &guard, budget).unwrap_or(guard);
        self.spawn_group(&guard, room, 1);
        self.kinds.push(guard);
    }

    /// A part for vault `i`, unlike the ones it already has: one of the best
    /// of a strong creature, whole and not accepted by anyone.
    fn prize_part(&mut self, i: usize) -> Part {
        let taken: Vec<String> = self.special[i].prizes.iter().map(|(_, p)| p.name()).collect();
        self.strong_part(&taken)
    }

    /// One of the best parts of a strong creature, but none of the names in
    /// `taken`.
    pub(super) fn strong_part(&mut self, taken: &[String]) -> Part {
        loop {
            let from = self.strong_species().body(&mut IdGen::default());
            let mut defs: Vec<&'static body::PartDef> = Vec::new();
            for p in from.parts.iter().filter(|p| !p.is_seal() && p.def.point_value() > 0.0) {
                if !defs.iter().any(|d| d.name == p.def.name) {
                    defs.push(p.def);
                }
            }
            defs.sort_by(|a, b| b.point_value().total_cmp(&a.point_value()));
            defs.truncate(BEST_PARTS);
            defs.retain(|d| !taken.iter().any(|t| t == d.name));
            if !defs.is_empty() {
                let def = self.pick(&defs);
                return Part::grown(self.ids.next(), def);
            }
        }
    }

    fn fill_nest(&mut self, i: usize) {
        let room = self.special[i].room;
        let low: Vec<usize> = (0..self.kinds.len()).filter(|k| self.kinds[*k].role == Role::Low).collect();
        let low = self.kinds_for_pen(room, low);
        let pick = self.pick(&low);
        let kind = self.kinds[pick].clone();
        self.special[i].dweller = Some(kind.name);
        for id in
            self.spawn_group(&kind, room, group_size(self.theme, self.group_budget() * NEST_BUDGET_MULT, kind.points))
        {
            // They guard the nest, whatever their kind is like elsewhere.
            if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
                a.mind.fixed = Some(Temperament::Territorial);
            }
        }
        // Organs as a kill would leave them, mutations and all.
        let extra = strongest_extra(&kind.proto.parts);
        let element = kind.proto.base_net_affinity().strongest();
        let mut spots = self.middle_tiles(room, NEST_ORGANS + 1).into_iter();
        if let Some(at) = spots.next() {
            self.add_mulch(at, nest_mulch(self.depth));
        }
        let mut organs = OrganKind::ALL.to_vec();
        for at in spots {
            let organ = organs.remove(self.rng.index(organs.len()));
            self.drop_consumable_at(
                at,
                Consumable::organ_from(organ, kind.species, cons::potency(self.depth), extra, element),
            );
        }
    }

    fn fill_shrine(&mut self, i: usize) {
        let gift = self.roll_gift();
        self.special[i].gift = Some(gift);
        if let Some(at) = self.middle_tiles(self.special[i].room, 1).first() {
            self.map.set(at.0, at.1, Tile::Altar);
        }
    }

    fn fill_graft_room(&mut self, i: usize) {
        if let Some(at) = self.middle_tiles(self.special[i].room, 1).first() {
            self.map.set(at.0, at.1, Tile::Table);
            self.special[i].table_ready = true;
        }
    }

    /// A shrine's gift, each kind equally likely (GUESS).
    fn roll_gift(&mut self) -> Gift {
        match self.rng.index(4) {
            0 => {
                let tier = self.strong_species().tier() as i32;
                Gift::MaxHp(GIFT_MULT * tier * cons::TOUGHNESS_PER_TIER * cons::potency(self.depth))
            }
            1 => Gift::Armour(GIFT_MULT),
            2 => Gift::Element(self.pick(&Element::ALL)),
            _ => loop {
                let from = self.strong_species().body(&mut IdGen::default());
                // One worth having: some extras are only a drawback.
                if let Some(x) =
                    strongest_extra(&from.parts).filter(|x| x.point_value() > 0.0 && x.upside_text() != "no effect")
                {
                    return Gift::Extra(ExtraDef(x));
                }
            },
        }
    }

    // ---- What the player knows and does ----

    pub(super) fn special_in(&self, pos: (i32, i32)) -> Option<&SpecialRoom> {
        let room = self.room_at(pos)?;
        self.special.iter().find(|s| s.room == room)
    }

    /// The special room a tile is in, once the player has looked inside.
    pub fn known_special_at(&self, pos: (i32, i32)) -> Option<&SpecialRoom> {
        self.special_in(pos).filter(|s| s.seen)
    }

    /// The prize lying on a tile the player has seen, and its vault.
    pub fn known_prize_at(&self, pos: (i32, i32)) -> Option<(&SpecialRoom, &Prize)> {
        let s =
            self.special.iter().find(|s| s.prizes.iter().any(|(p, _)| *p == pos)).filter(|_| self.has_explored(pos))?;
        s.prizes.iter().find(|(p, _)| *p == pos).map(|(_, prize)| (s, prize))
    }

    /// The gift of the altar on a tile: None off an altar, `Some(None)` on
    /// a used one.
    pub fn altar_at(&self, pos: (i32, i32)) -> Option<Option<Gift>> {
        (self.map.tile(pos.0, pos.1) == Tile::Altar).then(|| self.special_in(pos).and_then(|s| s.gift))
    }

    /// The gift of the altar under the player, if it has one left.
    pub fn gift_here(&self) -> Option<Gift> {
        self.altar_at(self.player().pos).flatten()
    }

    /// Say so when the player first sees into a special room.
    pub(super) fn note_special_rooms(&mut self) {
        for i in 0..self.special.len() {
            let s = &self.special[i];
            if s.seen || !self.rooms[s.room].tiles().into_iter().any(|t| self.player_sees(t)) {
                continue;
            }
            let line = match s.kind {
                SpecialKind::Vault => {
                    "A vault: three prizes, and something guards them. You can take only one.".to_string()
                }
                SpecialKind::Nest => format!(
                    "{} nest. They guard it, and what lies in it.",
                    capitalised(&with_article(s.dweller.unwrap_or("creature")))
                ),
                SpecialKind::Shrine => "A shrine: its altar takes a body part and gives a lasting gift.".to_string(),
                SpecialKind::GraftRoom => {
                    "A graft room: its operating table does one of three operations, once.".to_string()
                }
            };
            self.special[i].seen = true;
            self.message(line);
        }
    }

    /// The log line for stepping onto a prize, an altar or a table.
    pub(super) fn special_step(&mut self) {
        self.boss_gate_step();
        let pos = self.player().pos;
        if let Some(warning) = self.treasure_warning(pos) {
            self.message(warning.to_string());
        }
        let line = match (self.known_prize_at(pos), self.altar_at(pos)) {
            (Some((_, prize)), _) => {
                format!("A prize: {}. G takes it, and the others crumble. V compares them.", prize.name())
            }
            (_, Some(Some(gift))) => {
                format!("An altar. Give it a part, and another gains {}. Press Enter.", gift.text())
            }
            (_, Some(None)) => "The altar is spent.".to_string(),
            _ => match self.table_at(pos) {
                Some(true) => "An operating table. Press Enter to choose one of its three operations.".to_string(),
                Some(false) => graft_room::TABLE_USED.to_string(),
                None => return,
            },
        };
        self.message(line);
    }

    /// Take the prize on the player's tile, if there is one: the others in
    /// its vault crumble. Refused, with nothing lost, when it can't be
    /// carried.
    pub(super) fn take_prize(&mut self) -> Option<Result<Option<i32>, String>> {
        let pos = self.player().pos;
        let at = |s: &SpecialRoom| s.prizes.iter().position(|(p, _)| *p == pos);
        let (i, n) = self.special.iter().enumerate().find_map(|(i, s)| Some((i, at(s)?)))?;
        if !self.player().body.can_carry() {
            return Some(Err("You have nothing to carry a prize with.".to_string()));
        }
        if self.carried() >= self.capacity() {
            return Some(Err("Your pack is full: make room before you take a prize.".to_string()));
        }
        let mut prizes = std::mem::take(&mut self.special[i].prizes);
        let (_, prize) = prizes.remove(n);
        self.message(format!("You take the {}.", prize.name()));
        self.cue_own(Sound::Handling(Handling::Handle));
        match prize {
            Prize::Gear(g) => drop(self.stash_gear(g)),
            Prize::Part(p) => self.stash(p),
        }
        if !prizes.is_empty() {
            let names: Vec<String> = prizes.iter().map(|(_, p)| p.name()).collect();
            self.message(format!(
                "The {} crumble{} to dust.",
                names.join(" and the "),
                if names.len() == 1 { "s" } else { "" }
            ));
            self.cue_own(Sound::Place(Place::Crumble));
        }
        Some(Ok(Some(PICKUP_COST)))
    }

    /// Why the shrine won't take a part of the player's, if so.
    pub fn offer_refusal(&self, give: PartId) -> Option<String> {
        let body = &self.player().body;
        let Some(p) = body.part(give) else { return Some("it is gone".to_string()) };
        if p.is_alien() {
            return Some(crate::body::ALIEN_HOLDS.to_string());
        }
        // Allow for float drift after many small steps, as `add_acceptance`.
        if p.acceptance < SHRINE_ACCEPTANCE - 1e-4 {
            let now = (p.acceptance.max(0.0) * 100.0).floor();
            return Some(format!("needs {:.0}% acceptance, has {now:.0}%", SHRINE_ACCEPTANCE * 100.0));
        }
        let mut trial = body.clone();
        trial.destroy(give);
        (!trial.is_alive()).then(|| "you would die without it".to_string())
    }

    /// Why part `to` can't get the gift if `give` is given, if so.
    pub fn gift_refusal(&self, gift: Gift, give: PartId, to: PartId) -> Option<String> {
        if to == give {
            return Some("you are giving it away".to_string());
        }
        let mut trial = self.player().body.clone();
        trial.destroy(give);
        match trial.part(to) {
            None => Some("it comes off with the part you give".to_string()),
            Some(p) => gift.refusal(p),
        }
    }

    /// `Action::Offer`: the altar under the player destroys `give`, slot
    /// kept, and its gift goes to `to`. What hung from the part comes loose
    /// whole.
    pub(super) fn offer(&mut self, give: PartId, to: PartId) -> Result<(), String> {
        let pos = self.player().pos;
        let gift = match self.altar_at(pos) {
            None => return Err("There is no altar here.".to_string()),
            Some(None) => return Err("The altar is spent.".to_string()),
            Some(Some(gift)) => gift,
        };
        let name = |g: &Game, id: PartId| g.player().body.part(id).map_or("part", |p| p.name());
        let (give_name, to_name) = (name(self, give), name(self, to));
        if let Some(why) = self.offer_refusal(give) {
            return Err(format!("The altar won't take your {give_name}: {why}."));
        }
        if let Some(why) = self.gift_refusal(gift, give, to) {
            return Err(format!("Your {to_name} can't have the gift: {why}."));
        }
        self.message(format!("You lay your {give_name} on the altar."));
        self.cue_own(Sound::Place(Place::Shrine));
        for a in self.actors[0].body.part_mut(give).map(|p| p.take_worn()).unwrap_or_default() {
            self.message(format!("The {} falls to the floor.", a.label()));
            self.floor_gear.push((pos, a));
        }
        // Not `cut`: nothing regrows what was given (moult, regrowth stumps
        // and potions), and nothing that hung from it rots.
        let hung = self.actors[0].body.destroy(give);
        for g in self.actors[0].body.check_grips() {
            self.message(format!("You drop {}.", g.label()));
            self.floor_gear.push((pos, g));
        }
        for p in hung {
            let to = if self.carried() < self.capacity() { "into your pack" } else { "on the floor" };
            self.message(format!("Your {} comes loose and goes {to}.", p.name()));
            self.stash(p);
        }
        self.settle_inventory();
        self.sync_numbed_part(0);
        self.refresh_grips();
        if let Some(p) = self.actors[0].body.part_mut(to) {
            let line = gift.give(p);
            self.message(line);
        }
        let room = self.room_at(pos);
        if let Some(s) = self.special.iter_mut().find(|s| Some(s.room) == room) {
            s.gift = None;
        }
        self.message("The altar goes dark.".to_string());
        self.note_limbs(0);
        Ok(())
    }

    /// Rooms no backfill creature spawns in: every kind but the nest.
    pub(super) fn is_quiet_room(&self, room: usize) -> bool {
        self.special.iter().any(|s| s.room == room && s.kind != SpecialKind::Nest)
    }

    /// A worked item `better` quality steps above what this floor rolls, fed
    /// or not.
    pub(super) fn roll_better_gear(&mut self, def: &'static GearDef, better: usize) -> Gear {
        let ctx = item_roll::RollCtx {
            floor: self.depth,
            make: item_roll::Make::Worked,
            source: None,
            families: item_roll::present_families(),
            better,
        };
        let roll = item_roll::roll_item(&mut self.rng, def, &ctx);
        let g = Gear::rolled(self.ids.next(), def, roll);
        self.feed_gear(g)
    }
}
