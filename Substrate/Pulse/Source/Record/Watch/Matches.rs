//! # Pulse::Record::Watch::Matches: whether an entry matches the watch
//!
//! ## Contract
//!
//! - `Matches(&Entry::Struct) -> bool` MUST match by `Word` and/or `Contains`
//!   substring.
//!
//! ## Limits
//!
//! - An empty watch matches every entry.

impl super::Struct {

	/// Whether an entry matches the watch.
	pub fn Matches(&self, Entry:&super::super::Entry::Struct) -> bool {
		if let Some(Word) = self.Word {
			if Entry.Word != Word {
				return false;
			}
		}

		if let Some(Needle) = &self.Contains {
			return Entry.Field.iter().any(|Each| Each.contains(Needle));
		}

		true
	}
}
