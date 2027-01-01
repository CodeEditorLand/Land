//! # Pulse::Capture::Ring::Last: the most recent retained entry
//!
//! ## Contract
//!
//! - `Fn(&Ring::CaptureRing) -> Option<&Record::Entry::Struct>` MUST return the most
//!   recent retained entry, when any.
//!
//! ## Limits
//!
//! - None when the ring is empty.

/// The most recent retained entry, when any.
pub fn Fn(Ring:&super::CaptureRing) -> Option<&crate::Record::Entry::Struct> {

	Ring.Body.Entries.back()
}
