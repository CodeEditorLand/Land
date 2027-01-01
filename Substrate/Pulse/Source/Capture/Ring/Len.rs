//! # Pulse::Capture::Ring::Len: number of retained entries
//!
//! ## Contract
//!
//! - `Fn(&Ring::CaptureRing) -> usize` MUST return the number of retained
//!   entries.
//!
//! ## Limits
//!
//! - Counts retained entries only.

/// Number of retained entries.
pub fn Fn(Ring: &super::CaptureRing) -> usize { Ring.Body.Entries.len() }
