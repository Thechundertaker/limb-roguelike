//! The graft room's operating table (graft room design, 2026-12-24): one of
//! three operations, once, or a fourth for whoever wears an alien part
//! (`alien_parts`). What is decided is Chig's; numbers marked GUESS
//! are not. Where the room goes is `special_rooms`, what happens to the body
//! `body::table_surgery`, the screen `ui::graft_table`.

use super::*;

/// Any operation takes as long as a normal swap (Chig).
pub const OPERATION_COST: i32 = SWAP_COST;

/// The log line for a table that has done its one operation.
pub const TABLE_USED: &str = "The table is used up.";

impl Game {
    /// Whether the operating table on a tile still works; None off a table.
    pub fn table_at(&self, pos: (i32, i32)) -> Option<bool> {
        (self.map.tile(pos.0, pos.1) == Tile::Table).then(|| self.special_in(pos).is_some_and(|s| s.table_ready))
    }

    /// Whether the player stands on a table that still works.
    pub fn table_here(&self) -> bool {
        self.table_at(self.player().pos) == Some(true)
    }

    /// `Action::Operate`. Only a finished operation uses the table.
    pub(super) fn operate(&mut self, operation: Operation) -> Result<Option<i32>, String> {
        match self.table_at(self.player().pos) {
            None => return Err("There is no operating table here.".to_string()),
            Some(false) => return Err(TABLE_USED.to_string()),
            Some(true) => {}
        }
        match operation {
            Operation::CarefulGraft { part, source } => self.careful_graft(part, source)?,
            Operation::GuidedEvolve { part, into } => self.guided_evolve(part, into)?,
            Operation::Reshape { holder, slot, kind } => self.reshape(holder, slot, kind)?,
            Operation::TakeOff { part } => self.take_off_alien(part)?,
        }
        let room = self.room_at(self.player().pos);
        if let Some(s) = self.special.iter_mut().find(|s| Some(s.room) == room) {
            s.table_ready = false;
        }
        self.message(TABLE_USED.to_string());
        Ok(Some(OPERATION_COST))
    }

    fn careful_graft(&mut self, part: PartId, source: Source) -> Result<(), String> {
        let old_name = self.player().body.part(part).ok_or("That part is gone.")?.name();
        let (new, new_name) = self.swap_in(part, source, Body::careful_swap)?;
        let kept = self.player().body.part(new).map_or(0.0, |p| (p.acceptance * 100.0).floor());
        self.message(format!(
            "You take off your {old_name} and sew the {new_name} on in its place. It keeps the {kept:.0}% acceptance. (5 turns)"
        ));
        Ok(())
    }

    fn guided_evolve(&mut self, part: PartId, into: &str) -> Result<(), String> {
        let cost = self.evolve_cost(part)?;
        let p = self.player().body.part(part).ok_or("That part is gone.")?;
        let to =
            p.def.upgrade_option(into).ok_or_else(|| format!("Your {} can't evolve into the {into}.", p.name()))?;
        self.evolve_into(part, to, cost)
    }

    fn reshape(&mut self, holder: PartId, slot: usize, kind: Category) -> Result<(), String> {
        let body = &mut self.actors[0].body;
        let was = body.slot_kind(holder, slot).ok_or("There is no such slot.")?;
        body.reshape_slot(holder, slot, kind).map_err(|why| format!("You can't: {why}."))?;
        let name = body.part(holder).map_or("part", |p| p.name());
        self.message(format!(
            "You reshape a slot on your {name}: {} slot becomes {} slot.",
            was.with_article(),
            kind.with_article()
        ));
        self.cue_own(Sound::Change(Change::Grow));
        Ok(())
    }

    /// The loose parts the player can reach, for the table's screen.
    pub fn loose_parts(&self) -> Vec<(Source, &Part)> {
        let carried = self.inventory.iter().enumerate().map(|(i, p)| (Source::Inventory(i), p));
        let here = self.items_at(self.player().pos).into_iter().enumerate().map(|(i, p)| (Source::Floor(i), p));
        carried.chain(here).collect()
    }

    /// Why no loose part could be carefully grafted in place of `part`,
    /// if so.
    pub fn careful_part_refusal(&self, part: PartId) -> Option<String> {
        if let Some(why) = self.player().body.careful_refusal(part) {
            return Some(why.to_string());
        }
        let kind = self.player().body.part(part)?.category();
        let mut fitting = self.loose_parts().into_iter().filter(|(_, p)| p.category() == kind).peekable();
        if fitting.peek().is_none() {
            return Some(format!("you have no loose {} part", kind.name()));
        }
        let whys: Option<Vec<String>> = fitting.map(|(source, _)| self.careful_refusal(part, source)).collect();
        whys.and_then(|w| w.into_iter().next())
    }

    /// Why this loose part can't be carefully grafted in place of `part`,
    /// if so.
    pub fn careful_refusal(&self, part: PartId, source: Source) -> Option<String> {
        let Some(new) = self.peek_part(source) else { return Some("it is gone".to_string()) };
        if new.never_drops() {
            return Some("a seal can't be grafted".to_string());
        }
        let curse = || self.curse_refusal(&Action::Operate(Operation::CarefulGraft { part, source }));
        let refused = self.player().body.clone().careful_swap(part, new.clone()).err();
        refused.map(str::to_string).or_else(curse)
    }

    /// Why the player can't evolve `part` into the option `into` here, if so.
    pub fn guided_refusal(&self, part: PartId, into: &'static str) -> Option<String> {
        self.curse_refusal(&Action::Operate(Operation::GuidedEvolve { part, into }))
    }
}
