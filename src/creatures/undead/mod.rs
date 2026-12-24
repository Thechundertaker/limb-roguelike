//! Undead: one of the eight creature groups.
//!
//! Each file is one batch: its parts and body builders. Its roster rows and
//! growable parts are listed in `undead_list.rs`. Every module is also re-exported from
//! `creatures`, so `creatures::<module>::X` paths work.

pub mod undead_b1;
pub mod undead_b2;
pub mod undead_b3;
pub mod undead_t3;
pub mod undead_b4;
// Its roster rows and parts, joined in roster.rs and all_parts.rs.
pub mod undead_list;
