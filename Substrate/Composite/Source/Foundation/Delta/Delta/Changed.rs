//! # Composite::Foundation::Delta::Delta::Changed: Delta::Changed

use super::Enum as Delta;

impl<T> Delta<T> {
	/// Whether this delta changes anything.
	pub fn Changed(&self) -> bool { !matches!(self, Delta::Unchanged) }
}
