//! The Odds Room: bare rooms of one size, as like as can be. What is in them
//! is set as the player comes in (`game::trial::odds_room`).

use super::*;

/// Sides of a room. GUESS.
const SIDES: (i32, i32) = (11, 14);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = works(rng, SIDES);
    add_main_machine(&mut lay)?;
    Some(lay)
}
