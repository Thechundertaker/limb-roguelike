//! Dinosaurs and prehistoric animals: one of the eight creature groups.
//!
//! Each file is one batch: its parts and body builders. Its roster rows and
//! growable parts are listed in `dinosaurs_list.rs`. Every module is also re-exported from
//! `creatures`, so `creatures::<module>::X` paths work.

pub mod dinos_a;
pub mod dinos_b;
pub mod dinos_b3;
pub mod dinos_b4;
// Its roster rows and parts, joined in roster.rs and all_parts.rs.
pub mod dinosaurs_list;
