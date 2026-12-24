//! Dragons and serpents: one of the eight creature groups.
//!
//! Each file is one batch: its parts and body builders. Its roster rows and
//! growable parts are listed in `serpents_list.rs`. Every module is also re-exported from
//! `creatures`, so `creatures::<module>::X` paths work.

pub mod serpents_b1;
pub mod serpents_b2;
pub mod serpents_b3;
pub mod serpents_d2;
pub mod serpents_b4;
// Its roster rows and parts, joined in roster.rs and all_parts.rs.
pub mod serpents_list;
