//! # Composite::Foundation::Delta::Delta::Between: Delta::Between

use super::Enum as Delta;

impl<T> Delta<T> {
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
}
