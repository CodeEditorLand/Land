//! # Composite::Foundation::Delta::Delta::Is_Unchanged: Delta::Is_Unchanged

use super::Enum as Delta;

impl<T> Delta<T> {
	/// Whether this delta leaves the value unchanged.
	pub fn Is_Unchanged(&self) -> bool { !self.Changed() }
}
