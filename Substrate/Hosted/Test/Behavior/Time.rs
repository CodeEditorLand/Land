//! # Hosted::Test::Behavior::Time: wall-clock epoch helpers
//!
//! ## Contract
//!
//! - `Epoch_Conversions_Saturate_Before_The_Epoch`: `Unix_Millis` and
//!   `Unix_Nanos` convert a timestamp and return `0` for a pre-epoch value; the
//!   `Now_*` readings are positive.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Time/Epoch_Conversions_Saturate_Before_The_Epoch.rs"]
pub mod Epoch_Conversions_Saturate_Before_The_Epoch;
