//! The Set Shop: empty rooms, which `game::trial::set_shop` fills with pieces
//! of other floors.

use super::*;

/// Sides of a room. GUESS.
const SIDES: (i32, i32) = (10, 18);

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let mut lay = works(rng, SIDES);
    add_main_machine(&mut lay)?;
    Some(lay)
}
