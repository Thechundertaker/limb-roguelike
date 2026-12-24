//! Consumables in the UI (handoff/consumables-build-handoff.md, section
//! 8): their colours on the map and in lists, the hover panel's lines,
//! and the steps of using one (a potion is drunk at once; an organ first
//! needs a body part picked on the body screen).
//!
//! The map key for Use is Shift+E: plain E is the up-right direction key
//! (QWE / AD / ZXC), so it can't also mean Use on the map. Shift+E opens
//! the body screen with a consumable focused (the first one underfoot,
//! else the first carried one), which shows its one description line;
//! E there uses it.

use macroquad::prelude::Color;

use super::world::threat_color;
use super::BOON_COLOR;
use crate::body::{BodyRow, IdGen};
use crate::consumables::{Consumable, Item};
use crate::game::{threat_level, Action, ConsumableSource, Game, Species};

/// The colour a status line is drawn in: harmful ones in the warning
/// yellow, good ones (consumables) in `BOON_COLOR`.
pub fn status_color(harmful: bool, warn: Color) -> Color {
    if harmful {
        warn
    } else {
        BOON_COLOR
    }
}

/// The threat a creature of `species` would be drawn with on this floor:
/// its type's body against the player's at the start of the floor, the
/// way `Game::add_creature` sets `Actor::threat` (mutation aside).
pub fn organ_threat(game: &Game, species: Species) -> f32 {
    let body = species.body(&mut IdGen::default());
    threat_level(body.total_effectiveness() / game.floor_effectiveness.max(1.0))
}

/// A potion in its look's colour; an organ in its source creature's
/// colour (its threat colour, as creatures are drawn).
pub fn consumable_color(game: &Game, c: &Consumable) -> Color {
    match c.item {
        Item::Potion(kind) => {
            let (r, g, b) = game.lore.look(kind).rgb();
            Color::from_rgba(r, g, b, 255)
        }
        Item::Organ { species, .. } => threat_color(organ_threat(game, species)),
    }
}

/// The stacks lying on a tile, for the hover panel: each one's name and its
/// one description line ("Effect unknown." until learned).
pub fn hover_entries(game: &Game, stacks: &[&Consumable]) -> Vec<(String, String)> {
    stacks.iter().copied().map(|c| (game.lore.name(c), game.lore.describe(c))).collect()
}

/// The sidebar's lines for the pack: each carried stack's name.
pub fn pack_names(game: &Game) -> Vec<String> {
    game.consumables.iter().map(|c| game.lore.name(c)).collect()
}

/// What pressing Use on a consumable does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseStep {
    /// Use it now (a potion: drink it).
    Act(Action),
    /// An organ: pick the body part to use it on first.
    PickPart,
}

/// The step Use takes for `c` from `source`.
pub fn use_step(source: ConsumableSource, c: &Consumable) -> UseStep {
    if c.is_potion() {
        UseStep::Act(Action::Use { source, part: None })
    } else {
        UseStep::PickPart
    }
}

/// While an organ waits for a part: the action for choosing body row
/// `row`. Only a part will do (not an empty slot).
pub fn organ_use_on(row: &BodyRow, source: ConsumableSource) -> Option<Action> {
    row.part_id().map(|id| Action::Use { source, part: Some(id) })
}

/// The hint line for a focused consumable: what E does with it.
pub fn use_hint(c: &Consumable, picking: bool) -> &'static str {
    match (c.is_potion(), picking) {
        (true, _) => "E: drink it. D: drop it (carried ones).",
        (false, false) => "E: pick a part to use it on. D: drop it (carried ones).",
        (false, true) => "Click a part, or select one and press Enter / E. Esc cancels.",
    }
}

/// "potion" or "organ", shown beside a consumable's name in lists.
pub fn kind_word(c: &Consumable) -> &'static str {
    if c.is_potion() {
        "potion"
    } else {
        "organ"
    }
}

/// The consumable Shift+E on the map focuses: the first one underfoot,
/// else the first carried one. None: "You have nothing to use."
pub fn first_usable(game: &Game) -> Option<ConsumableSource> {
    if !game.consumables_at(game.player().pos).is_empty() {
        Some(ConsumableSource::Floor(0))
    } else if !game.consumables.is_empty() {
        Some(ConsumableSource::Inventory(0))
    } else {
        None
    }
}

/// The log line when there is nothing to use.
pub const NOTHING_TO_USE: &str = "You have nothing to use.";
