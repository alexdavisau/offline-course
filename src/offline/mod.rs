//! The phone app (Phase 17): what a phone can do offline, and the bundles
//! and sync that follow from it.

pub mod saved;
pub mod spec;
pub mod tier;
pub mod window;

pub use spec::{offline_solution, offline_spec};
pub use tier::{offline_regex_ok, offline_regex_problem, phone_tier, PhoneTier};
pub use window::{phone_window, PhoneWindow};
