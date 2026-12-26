//! # Pulse::Capture::Ring::Drain: drain every retained entry
//!
//! ## Contract
//!
//! - `Drain() -> Vec<Record::Entry::Struct>` MUST empty the ring and return its
//!   entries, oldest first.
//!
//! ## Limits
//!
//! - Returns owned entries; the ring keeps its capacity and drop count.

impl super::Struct {

	/// Drain every retained entry, oldest first.
	pub fn Drain(&mut self) -> Vec<crate::Record::Entry::Struct> {
		{
			let Eliminated:Vec<crate::Record::Entry::Struct> =
				self.Entries.drain(..).collect();

			Eliminated
		}
	}
}
