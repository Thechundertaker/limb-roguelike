//! Humanoids: one of the eight creature groups.
//!
//! Each file is one batch: its parts and body builders. Its roster rows and
//! growable parts are listed in `humanoids_list.rs`. Every module is also re-exported from
//! `creatures`, so `creatures::<module>::X` paths work.

pub mod humanoids_b1;
pub mod humanoids_b2;
pub mod humanoids_b3;
pub mod humanoids_t3;
pub mod humanoids_b4;
// Its roster rows and parts, joined in roster.rs and all_parts.rs.
pub mod humanoids_list;
