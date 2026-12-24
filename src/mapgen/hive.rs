//! Hive: many small round cells packed like a comb.

use super::*;

/// Cells on a floor: more than other floors have rooms, because many small
/// ones is what Chig approved. GUESS on the numbers.
pub const CELLS: (usize, usize) = (18, 24);
/// Sides of a cell's box. GUESS.
pub const CELL_SIDES: (i32, i32) = (6, 9);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    Some(room_clusters_of(CELLS, rng, CELL_SIDES, Outlines::Round, false))
}
