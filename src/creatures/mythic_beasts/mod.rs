//! Mythic beasts: one of the eight creature groups.
//!
//! Each file is one batch: its parts and body builders. Its roster rows and
//! growable parts are listed in `mythic_beasts_list.rs`. Every module is also re-exported from
//! `creatures`, so `creatures::<module>::X` paths work.

pub mod beasts_b1;
pub mod beasts_b2;
pub mod beasts_b3;
pub mod beasts_d2;
pub mod beasts_ranged;
pub mod beasts_b4;
// Its roster rows and parts, joined in roster.rs and all_parts.rs.
pub mod mythic_beasts_list;
