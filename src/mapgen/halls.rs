//! Halls: bare rooms. It takes no roll more than before there were themes,
//! so floor 1 stayed as it was.

use super::*;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    Some(room_clusters(rng, ROOM_SIDES, Outlines::Mixed, true))
}
