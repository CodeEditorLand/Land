//! # Composite::Foundation::Delta::Delta::Reverse: Delta::Reverse

impl<T> Delta<T> {
	/// The inverse delta, with before and after swapped.
	pub fn Reverse(self) -> Self {
		match self {
			Delta::Unchanged => Delta::Unchanged,

			Delta::Replaced { Before, After } => {
				Delta::Replaced { After: Before, Before: After }
			},

			Delta::Added(Value) => Delta::Removed(Value),

			Delta::Removed(Value) => Delta::Added(Value),
		}
	}
}

use super::DeltaDelta as Delta;
