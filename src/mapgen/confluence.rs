//! Confluence: rooms and pillars as in the Halls. What sets it apart is each
//! room's element, which `game::confluence` picks.

use super::*;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    Some(room_clusters(rng, ROOM_SIDES, Outlines::Mixed, true))
}
