//! # Pulse::Capture::Ring::Matching: retained entries matching a watch
//!
//! ## Contract
//!
//! - `Matching(&Record::Watch::Struct) -> Vec<&Record::Entry::Struct>` MUST
//!   select entries by `Word` and/or `Contains` substring, oldest first.
//!
//! ## Limits
//!
//! - Returns borrowed entries; no copy and no removal.

impl super::Struct {

	/// Retained entries matching a watch, oldest first.
	pub fn Matching(
		&self,

		Watch:&crate::Record::Watch::Struct,
	) -> Vec<&crate::Record::Entry::Struct> {
		self.Entries.iter().filter(|Each| Watch.Matches(Each)).collect()
	}
}
