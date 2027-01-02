//! The keys that work on what is selected.

use super::*;

/// How a piece of gear sits on a body part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum How {
    /// Held with this hand as the main hand.
    Holding,
    /// This hand helps hold gear another hand leads.
    Helping,
    /// Ammo loaded in the launcher this hand holds.
    Loaded,
    /// Armour worn on the part.
    Worn,
}

/// One piece of gear on a body part.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct OnPart {
    pub(super) gear: GearId,
    pub(super) label: String,
    pub(super) how: How,
}

impl OnPart {
    /// What U does to it, e.g. "let go of short sword".
    pub(super) fn unequip_text(&self) -> String {
        let verb = match self.how {
            How::Holding | How::Helping => "let go of",
            How::Loaded => "unload",
            How::Worn => "take off",
        };
        format!("{verb} {}", self.label)
    }
}

/// The gear on body part `id`, in the order U / D and the digit keys
/// pick it: held (or helped with), the held launcher's loaded ammo, then
/// worn armour.
pub(super) fn on_part(body: &Body, id: PartId) -> Vec<OnPart> {
    let mut out = Vec::new();
    for g in body.grips_of(id) {
        let main = g.hands.first() == Some(&id);
        let how = if main { How::Holding } else { How::Helping };
        out.push(OnPart { gear: g.gear.id, label: g.gear.label(), how });
        if let (true, Some(ammo)) = (main, &g.gear.loaded) {
            out.push(OnPart { gear: ammo.id, label: ammo.label(), how: How::Loaded });
        }
    }
    for a in body.part(id).into_iter().flat_map(|p| p.worn()) {
        out.push(OnPart { gear: a.id, label: a.label(), how: How::Worn });
    }
    out
}

/// A body row's gear text: worn armour as "[helmet]" after the name, and
/// "holding short sword" / "helping hold greatsword" for hands.
pub(super) fn row_gear_text(on: &[OnPart]) -> (Option<String>, Option<String>) {
    // Armour and a ring under it show together: "[gauntlet, ring]".
    let worn: Vec<&str> = on.iter().filter(|o| o.how == How::Worn).map(|o| o.label.as_str()).collect();
    let armour = (!worn.is_empty()).then(|| format!("[{}]", worn.join(", ")));
    let held = on.iter().filter_map(|o| match o.how {
        How::Holding => Some(format!("holding {}", o.label)),
        How::Helping => Some(format!("helping hold {}", o.label)),
        _ => None,
    });
    let held: Vec<String> = held.collect();
    (armour, (!held.is_empty()).then(|| held.join(", ")))
}

/// Hands of grip `grip` it takes to hold gear of `size` when every hand
/// is the same: size - grip + 1, at least 1.
pub(super) fn hands_needed(size: i32, grip: i32) -> i32 {
    (size - grip + 1).max(1)
}

/// The body part to equip gear on when its letter is pressed (or it is
/// clicked a second time): the selected part if the gear can go there,
/// else the only part it can go on. None means show where it can go.
pub(super) fn equip_on(selected: Option<PartId>, targets: &[PartId]) -> Option<PartId> {
    selected.filter(|s| targets.contains(s)).or(if targets.len() == 1 { Some(targets[0]) } else { None })
}

/// A key that does something now, for the controls line.
pub(super) struct Key {
    pub(super) key: String,
    pub(super) what: String,
    /// What it costs in mulch.
    pub(super) cost: Option<u32>,
    /// Between `what` and the cost: "heal, 45 mulch", "grow a slot from 100
    /// mulch".
    pub(super) joint: &'static str,
}

impl Key {
    pub(super) fn new(key: impl Into<String>, what: impl Into<String>) -> Key {
        Key { key: key.into(), what: what.into(), cost: None, joint: ", " }
    }

    pub(super) fn cost(self, cost: u32) -> Key {
        Key { cost: Some(cost), ..self }
    }

    /// The least it costs; the menu it opens has the rest.
    pub(super) fn cost_from(self, cost: u32) -> Key {
        Key { cost: Some(cost), joint: " from ", ..self }
    }

    /// "H: heal, 45 mulch", in red with what you have if that isn't enough.
    pub(super) fn chunk(&self, mulch: u32) -> Chunk {
        let mut out = vec![piece(self.key.clone(), HIGHLIGHT), piece(format!(" {}", self.what), TEXT_COLOR)];
        if self.cost.is_some() {
            out.push(piece(self.joint, TEXT_COLOR));
        }
        match self.cost {
            Some(c) if c > mulch => out.push(piece(format!("{c} mulch (you have {mulch})"), ENEMY_COLOR)),
            Some(c) => out.push(piece(format!("{c} mulch"), GOOD_COLOR)),
            None => {}
        }
        out.push(piece("   ", TEXT_COLOR));
        out
    }
}

/// What U, D and the digits do to the gear `on` the selected part, `pick`
/// being the one chosen; D drops the `carried` thing instead, if one is
/// focused.
pub(super) fn gear_keys(carried: Option<&str>, on: &[OnPart], pick: usize) -> Vec<Key> {
    let mut out: Vec<Key> = carried.map(|name| Key::new("D", format!("drop {name}"))).into_iter().collect();
    if let Some(o) = on.get(pick.min(on.len().saturating_sub(1))) {
        out.push(Key::new("U", o.unequip_text()));
        if carried.is_none() {
            out.push(Key::new("D", "drop it"));
        }
    }
    if on.len() > 1 {
        out.push(Key::new(format!("1-{}", on.len()), "choose its gear"));
    }
    out
}

/// Whether a loose part would go in the slot, or in place of the part, on
/// this row.
pub(super) fn spare_fits(body: &Body, row: &BodyRow, loose: &[Loose]) -> bool {
    let kind = match row {
        BodyRow::Part { id, .. } => body.part(*id).map(|p| p.category()),
        BodyRow::EmptySlot { holder, slot, .. } => body.slot_kind(*holder, *slot),
    };
    loose.iter().any(|l| matches!(l, Loose::Part { part, .. } if Some(part.category()) == kind))
}

/// The keys that do something for the selected `row`, most wanted first.
pub(super) fn selection_keys(
    game: &Game,
    row: &BodyRow,
    loose: &[Loose],
    focused: Option<Loose>,
    pick: usize,
) -> Vec<Key> {
    let body = &game.player().body;
    let mut out = Vec::new();
    if focused.is_some_and(|l| l.consumable().is_some()) {
        out.push(Key::new("E", "use it"));
    }
    let carried = focused.filter(|l| l.drop_thing().is_some()).map(|l| l.name(&game.lore));
    let fits = spare_fits(body, row, loose);
    match row {
        BodyRow::EmptySlot { holder, slot, .. } => {
            if fits {
                out.push(Key::new("letter", "graft a spare part here"));
            }
            if let Some(c) = body.slot_kind(*holder, *slot).and_then(crate::body::grow_cost) {
                out.push(Key::new("N", "grow a random part here").cost(c));
            }
            out.extend(gear_keys(carried.as_deref(), &[], 0));
        }
        BodyRow::Part { id, .. } => {
            let Some(part) = body.part(*id) else { return out };
            // Mulch won't take on a rotting part (`Action::HealPart`).
            if part.hp < part.max_hp() && !game.rot_blocks_mulch(0, *id) {
                out.push(Key::new("H", "heal").cost(part.heal_cost()));
            }
            if fits {
                out.push(Key::new("letter", "swap for a spare part"));
            }
            if let (Some(c), None) = (part.upgrade_price(), part.evolve_refusal()) {
                out.push(Key::new("P", "upgrade").cost(c));
            }
            if let Some(c) = body.cheapest_slot_cost(*id) {
                out.push(Key::new("N", "grow a slot").cost_from(c));
            }
            out.extend(gear_keys(carried.as_deref(), &on_part(body, *id), pick));
            if part.category() == Category::Limb {
                out.push(Key::new("T", format!("make it {}", part.pos.flipped().name())));
            }
            for (key, removal) in [("Shift+U", Removal::Detach), ("Del", Removal::CutOff)] {
                if removal.allowed(game, *id) {
                    out.push(Key::new(key, removal.name()));
                }
            }
        }
    }
    out
}

/// "human foot, disabled:" for the row the keys are about.
pub(super) fn selection_name(body: &Body, row: &BodyRow) -> Chunk {
    match row {
        BodyRow::EmptySlot { holder, slot, .. } => {
            chunk(format!("{}:  ", body.empty_slot_label(*holder, *slot)), DIM_TEXT)
        }
        BodyRow::Part { id, .. } => {
            let Some(part) = body.part(*id) else { return Vec::new() };
            let mut out = vec![piece(part.name(), part_color(part, ITEM_COLOR))];
            if let Some(off) = part.off_word() {
                out.push(piece(format!(", {off}"), ENEMY_COLOR));
            }
            out.push(piece(":  ", ITEM_COLOR));
            out
        }
    }
}
