//! Giants' Hall: a few huge rooms (Chig) with wide doors.

use super::*;

/// Rooms on the floor, the sides of a room's box and the width of its
/// doors. GUESS.
pub const ROOMS: (usize, usize) = (8, 10);
pub const SIDES: (i32, i32) = (17, 20);
pub const DOOR_WIDTH: usize = 4;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    let plan = ClusterPlan {
        rooms: ROOMS,
        sides: SIDES,
        doors: (DOOR_WIDTH, DOOR_WIDTH),
        outlines: Outlines::Mixed,
        pillars: true,
    };
    Some(cluster(rng, &plan))
}
