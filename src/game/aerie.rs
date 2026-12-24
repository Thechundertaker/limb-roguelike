//! The Aerie's rule (subtype floors handoff): the loner starts out over a
//! chasm and comes to you (Chig). It is one that flies at its size, else it
//! starts on the ground like anywhere. GUESS: it waits there until it sees
//! someone, where others would go back to solid ground.

use super::*;

/// Rolls for a loner that flies before one that walks will do. GUESS.
pub const FLIER_ROLLS: usize = 30;

impl Game {
    /// The rooms of `open` with a chasm in them.
    pub(super) fn rooms_with_chasm(&self, open: &[usize]) -> Vec<usize> {
        open.iter().copied().filter(|r| !self.chasm_tiles(*r).is_empty()).collect()
    }

    fn chasm_tiles(&self, room: usize) -> Vec<(i32, i32)> {
        self.rooms[room].tiles().into_iter().filter(|t| self.map.tile(t.0, t.1) == Tile::Chasm).collect()
    }

    /// Put a loner that flies over a room's chasm, as far from solid ground
    /// as it goes. Its id; None if the room has no chasm.
    pub(super) fn spawn_over_chasm(&mut self, kind: &Kind, room: usize) -> Option<u32> {
        let steps = self.map.ground_steps();
        let out = |t: &(i32, i32)| self.map.index(*t).map_or(0, |i| steps[i]);
        let mut tiles = self.chasm_tiles(room);
        let far = tiles.iter().map(out).max()?;
        tiles.retain(|t| out(t) == far);
        let pos = self.pick(&tiles);
        let id = self.spawn_kind(kind, pos, Some(room));
        self.actors.last_mut().expect("just added").rules.perched = true;
        Some(id)
    }
}
