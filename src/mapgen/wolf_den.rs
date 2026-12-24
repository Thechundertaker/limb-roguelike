//! Wolf Den: rooms as in Caves.

use super::*;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    caves::build(rng)
}
