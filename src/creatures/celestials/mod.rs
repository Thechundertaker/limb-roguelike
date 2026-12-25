//! Celestials: one of the nine creature groups.
//!
//! One file per tier: its parts and body builders. The roster rows and
//! growable parts are listed in `celestials_list.rs`. Every module is also
//! re-exported from `creatures`, so `creatures::<module>::X` paths work.

pub mod celestials_shared;
pub mod celestials_tier1;
pub mod celestials_tier2;
pub mod celestials_tier3;
pub mod celestials_tier4;
pub mod celestials_tier5;
// Its roster rows and parts, joined in roster.rs and all_parts.rs.
pub mod celestials_list;
