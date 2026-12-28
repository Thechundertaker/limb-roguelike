//! The loose parts and gear listed on the right.

use super::*;
use crate::game::ship::Keepsake;

/// The letter labelling loose part `index`, skipping reserved letters.
pub(crate) fn index_to_letter(index: usize) -> Option<char> {
    ('a'..='z').filter(|c| !RESERVED.contains(c)).nth(index)
}

/// The loose-part index a letter (0 = 'a') selects, if it is not reserved.
pub(crate) fn letter_to_index(letter: usize) -> Option<usize> {
    let c = (b'a' + u8::try_from(letter).ok()?) as char;
    if !c.is_ascii_lowercase() || RESERVED.contains(&c) {
        return None;
    }
    Some(('a'..c).filter(|c| !RESERVED.contains(c)).count())
}

/// One loose thing shown in the right column: a spare part, a piece of
/// gear or a consumable stack, carried or on the floor.
#[derive(Clone, Copy)]
pub(crate) enum Loose<'a> {
    Part {
        source: Source,
        part: &'a Part,
    },
    Gear {
        source: GearSource,
        gear: &'a Gear,
    },
    Consumable {
        source: ConsumableSource,
        c: &'a Consumable,
    },
    /// Something the player keeps for good (`game::ship`): it is only ever
    /// carried and takes no slot.
    Keepsake(Keepsake),
}

/// A loose thing by id, which (unlike its index) survives the inventory
/// and floor changing. Consumables have no id: a stack is known by what
/// it is, its potency and whether it is carried; a carried one also by its
/// pack index (two carried stacks of one item and potency are two rows),
/// a floor one is the first such stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LooseKey {
    Part(PartId),
    Gear(GearId),
    Consumable { carried: Option<usize>, item: Item, potency: i32 },
    Keepsake(Keepsake),
}

impl<'a> Loose<'a> {
    pub(crate) fn key(&self) -> LooseKey {
        match self {
            Loose::Part { part, .. } => LooseKey::Part(part.id),
            Loose::Gear { gear, .. } => LooseKey::Gear(gear.id),
            Loose::Consumable { source, c } => {
                let carried = match source {
                    ConsumableSource::Inventory(i) => Some(*i),
                    ConsumableSource::Floor(_) => None,
                };
                LooseKey::Consumable { carried, item: c.item, potency: c.potency }
            }
            Loose::Keepsake(k) => LooseKey::Keepsake(*k),
        }
    }

    pub(crate) fn carried(&self) -> bool {
        matches!(
            self,
            Loose::Part { source: Source::Inventory(_), .. }
                | Loose::Gear { source: GearSource::Inventory(_), .. }
                | Loose::Consumable { source: ConsumableSource::Inventory(_), .. }
                | Loose::Keepsake(_)
        )
    }

    /// What `Action::Drop` takes for it; None if it is on the floor.
    pub(crate) fn drop_thing(&self) -> Option<Thing> {
        match *self {
            Loose::Part { source: s @ Source::Inventory(_), .. } => Some(Thing::Part(s)),
            Loose::Gear { source: s @ GearSource::Inventory(_), .. } => Some(Thing::Gear(s)),
            Loose::Consumable { source: s @ ConsumableSource::Inventory(_), .. } => Some(Thing::Consumable(s)),
            _ => None,
        }
    }

    pub(crate) fn name(&self, lore: &Lore) -> String {
        match self {
            Loose::Part { part, .. } => part.name().to_string(),
            Loose::Gear { gear, .. } => gear.label(),
            Loose::Consumable { c, .. } => lore.name(c),
            Loose::Keepsake(k) => k.name().to_string(),
        }
    }

    /// The consumable and where it is, if this is one.
    pub(crate) fn consumable(self) -> Option<(ConsumableSource, &'a Consumable)> {
        match self {
            Loose::Consumable { source, c } => Some((source, c)),
            _ => None,
        }
    }
}

/// Carried parts, gear and consumables first, then the same on the
/// player's tile. They all share inventory slots, so they share the lists.
pub(crate) fn loose_things(game: &Game) -> Vec<Loose<'_>> {
    let pos = game.player().pos;
    let parts = game.inventory.iter().enumerate().map(|(i, part)| Loose::Part { source: Source::Inventory(i), part });
    let gear = game.gear.iter().enumerate().map(|(i, gear)| Loose::Gear { source: GearSource::Inventory(i), gear });
    let floor_parts =
        game.items_at(pos).into_iter().enumerate().map(|(i, part)| Loose::Part { source: Source::Floor(i), part });
    let floor_gear =
        game.gear_at(pos).into_iter().enumerate().map(|(i, gear)| Loose::Gear { source: GearSource::Floor(i), gear });
    let pack = game
        .consumables
        .iter()
        .enumerate()
        .map(|(i, c)| Loose::Consumable { source: ConsumableSource::Inventory(i), c });
    let floor_c = game
        .consumables_at(pos)
        .into_iter()
        .enumerate()
        .map(|(i, c)| Loose::Consumable { source: ConsumableSource::Floor(i), c });
    let kept = game.keepsakes().into_iter().map(Loose::Keepsake);
    parts.chain(gear).chain(pack).chain(kept).chain(floor_parts).chain(floor_gear).chain(floor_c).collect()
}

/// A line of the loose-part list.
pub(super) enum RightLine {
    Heading(String),
    Empty(&'static str),
    /// Index into `loose_things`.
    Item(usize),
}

/// The "Carried" heading: slots used out of capacity.
pub(super) fn carried_heading(carried: usize, capacity: usize) -> String {
    format!("Carried {carried}/{capacity}")
}

/// The list's lines: "Carried n/cap" and what is carried (or why nothing
/// can be), then what is on the floor.
pub(super) fn right_lines(game: &Game, loose: &[Loose]) -> Vec<RightLine> {
    let carried = loose.iter().filter(|l| l.carried()).count();
    let capacity = game.capacity();
    let mut lines = vec![RightLine::Heading(carried_heading(game.carried(), capacity))];
    if carried == 0 {
        let why = if capacity > 0 { "(nothing)" } else { "(no hand or appendage on an arm to carry with)" };
        lines.push(RightLine::Empty(why));
    }
    lines.extend((0..carried).map(RightLine::Item));
    lines.push(RightLine::Heading("On the floor here".to_string()));
    if carried == loose.len() {
        lines.push(RightLine::Empty("(nothing)"));
    }
    lines.extend((carried..loose.len()).map(RightLine::Item));
    lines
}
