//! # Pulse::Capture::Ring::Last: the most recent retained entry
//!
//! ## Contract
//!
//! - `Last() -> Option<&Record::Entry::Struct>` MUST return the most recent
//!   retained entry, when any.
//!
//! ## Limits
//!
//! - None when the ring is empty.

impl super::Struct {

	/// The most recent retained entry, when any.
	pub fn Last(&self) -> Option<&crate::Record::Entry::Struct> {
		self.Entries.back()
	}
}
