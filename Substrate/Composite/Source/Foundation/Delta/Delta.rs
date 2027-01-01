//! # Composite::Foundation::Delta::Delta: Delta

/// A pure change record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeltaDelta<T> {
	/// The value did not change.
	Unchanged,

	/// The value was replaced.
	Replaced {
		/// The value before the change.
		Before: T,

		/// The value after the change.
		After: T,
	},

	/// A value was added.
	Added(T),

	/// A value was removed.
	Removed(T),
}

pub mod Between;

pub mod Changed;

pub mod Is_Unchanged;

pub mod Reverse;
