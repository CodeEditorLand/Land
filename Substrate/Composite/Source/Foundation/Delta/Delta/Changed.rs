//! # Composite::Foundation::Delta::Delta::Changed: Delta::Changed

impl<T> Delta<T> {

	/// Whether this delta changes anything.
	pub fn Changed(&self) -> bool { !matches!(self, Delta::Unchanged) }
}

use super::DeltaDelta as Delta;
