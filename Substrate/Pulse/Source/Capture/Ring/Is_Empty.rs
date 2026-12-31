//! # Pulse::Capture::Ring::Is_Empty: whether the ring holds no entries
//!
//! ## Contract
//!
//! - `Fn(&Ring::Struct) -> bool` MUST return whether the ring holds no entries.
//!
//! ## Limits
//!
//! - Tests retained entries only.

/// Whether the ring holds no entries.
pub fn Fn(Ring:&super::CaptureRing) -> bool { Ring.Body.Entries.is_empty() }
