//! # Hosted::Registration::Outcome: the accepted registration and whether it was created

/// Result of an accepted registration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
	/// The accepted registration.
	pub Entry: Entry,

	/// `true` when the key was absent and inserted; `false` when `Replace`
	/// updated an existing registration owned by the same owner.
	pub Created: bool,
}

use super::Entry::Entry;
