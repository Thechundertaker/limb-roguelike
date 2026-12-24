//! Haunt: the rooms and tombs of Crypts. Its dark is `Game::actor_vision`'s.

use super::*;

pub(super) fn build(rng: &mut Rng) -> Option<Layout> {
    crypts::build(rng)
}
