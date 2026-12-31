//! # Pulse::Capture::Ring::Capacity: the ring's fixed capacity
//!
//! ## Contract
//!
//! - `Fn(&Ring::Struct) -> usize` MUST return the ring's fixed capacity.
//!
//! ## Limits
//!
//! - The capacity never changes after construction.

/// The ring's fixed capacity.
pub fn Fn(Ring:&super::CaptureRing) -> usize { Ring.Body.Capacity }
