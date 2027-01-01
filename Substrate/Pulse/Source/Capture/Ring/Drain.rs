//! # Pulse::Capture::Ring::Drain: drain every retained entry
//!
//! ## Contract
//!
//! - `Fn(&mut Ring::CaptureRing) -> Vec<Record::Entry::Struct>` MUST empty the
//!   ring and return its entries, oldest first.
//!
//! ## Limits
//!
//! - Returns owned entries; the ring keeps its capacity and drop count.

/// Drain every retained entry, oldest first.
pub fn Fn(Ring: &mut super::CaptureRing) -> Vec<crate::Record::Entry::Struct> {
	Ring.Body.Entries.drain(..).collect()
}
