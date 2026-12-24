//! Elementals, constructs and oddities: one of the eight creature groups.
//!
//! Each file is one batch: its parts and body builders. Its roster rows and
//! growable parts are listed in `oddities_list.rs`. Every module is also re-exported from
//! `creatures`, so `creatures::<module>::X` paths work.

pub mod oddities_b1;
pub mod oddities_b2;
pub mod oddities_b3;
pub mod oddities_b4;
// Its roster rows and parts, joined in roster.rs and all_parts.rs.
pub mod oddities_list;
