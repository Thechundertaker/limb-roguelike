//! Mundane animals: one of the eight creature groups.
//!
//! Each file is one batch: its parts and body builders. Its roster rows and
//! growable parts are listed in `mundane_animals_list.rs`. Every module is also re-exported from
//! `creatures`, so `creatures::<module>::X` paths work.

pub mod mundane_first;
pub mod mundane;
pub mod mundane_b2;
pub mod mundane_b3;
pub mod mundane_d2;
pub mod mundane_ranged;
pub mod mundane_b4;
// Its roster rows and parts, joined in roster.rs and all_parts.rs.
pub mod mundane_animals_list;
