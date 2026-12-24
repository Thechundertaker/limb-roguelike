//! Arthropods (giant bugs, spiders, crustaceans): one of the eight creature groups.
//!
//! Each file is one batch: its parts and body builders. Its roster rows and
//! growable parts are listed in `arthropods_list.rs`. Every module is also re-exported from
//! `creatures`, so `creatures::<module>::X` paths work.

pub mod arthropods_first;
pub mod bugs;
pub mod arthropods_b2;
pub mod arthropods_b3;
pub mod arthropods_ranged;
pub mod arthropods_b4;
// Its roster rows and parts, joined in roster.rs and all_parts.rs.
pub mod arthropods_list;
