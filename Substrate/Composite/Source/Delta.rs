//! # Composite::Delta: one reversible change between two values
//!
//! ## Contract
//!
//! - `Delta` is a pure change record; `Changed`, `Is_Unchanged`, `Between`,
//!   `Reverse` and `Digest` read or derive it.
//!
//! ## Limits
//!
//! - Value only; applying a delta is the caller's job.

/// A pure change record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delta<T> {

	/// The value did not change.
	Unchanged,

	/// The value was replaced.
	Replaced {
		/// The value before the change.
		Before:T,

		/// The value after the change.
		After:T,
	},

	/// A value was added.
	Added(T),

	/// A value was removed.
	Removed(T),
}

impl<T> Delta<T> {

	/// Whether this delta changes anything.
	pub fn Changed(&self) -> bool { !matches!(self, Delta::Unchanged) }

	/// Whether this delta leaves the value unchanged.
	pub fn Is_Unchanged(&self) -> bool { !self.Changed() }

	/// Build a delta from two comparable values.
	pub fn Between(Before:T, After:T) -> Self
	where
		T: PartialEq, {
		if Before == After {
			Delta::Unchanged
		} else {
			Delta::Replaced { After, Before }
		}
	}

	/// The inverse delta, with before and after swapped.
	pub fn Reverse(self) -> Self {
		match self {
			Delta::Unchanged => Delta::Unchanged,

			Delta::Replaced { Before, After } => {
				Delta::Replaced { After:Before, Before:After }
			},

			Delta::Added(Value) => Delta::Removed(Value),

			Delta::Removed(Value) => Delta::Added(Value),
		}
	}
}
