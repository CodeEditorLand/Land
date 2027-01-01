//! # Pulse::Record::Watch::Matches: whether an entry matches the watch
//!
//! ## Contract
//!
//! - `Fn(&Watch::RecordWatch, &Entry::Struct) -> bool` MUST match by `Word`
//!   and/or `Contains` substring.
//!
//! ## Limits
//!
//! - An empty watch matches every entry.

/// Whether an entry matches the watch.
pub fn Fn(
	Watch: &super::RecordWatch,

	Entry: &crate::Record::Entry::Struct,
) -> bool {
	if let Some(Word) = Watch.Body.Word {
		if Entry.Body.Word != Word {
			return false;
		}
	}

	if let Some(Needle) = &Watch.Body.Contains {
		return Entry.Body.Fields.iter().any(|Each| Each.contains(Needle));
	}

	true
}
