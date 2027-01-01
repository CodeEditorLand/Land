//! # Pulse::Capture::Ring::Dropped_Count: entries dropped on overflow
//!
//! ## Contract
//!
//! - `Fn(&Ring::CaptureRing) -> usize` MUST return the number of entries
//!   dropped because the ring was full.
//!
//! ## Limits
//!
//! - Counts drops only; draining does not reset it.

/// Number of entries dropped because the ring was full.
pub fn Fn(Ring: &super::CaptureRing) -> usize { Ring.Body.Dropped }
