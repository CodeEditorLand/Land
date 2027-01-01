//! # LibraryStore::Runtime::Junction::Junction::Label: one junction method

impl JunctionJunction {

	/// The need as one label: `producer/kind`, with the variant constraint
	/// when one was stated.
	pub fn Label(&self) -> String {
		if self.Variant.is_empty() {
			format!("{}/{}", self.From, self.Kind)
		} else {
			format!("{}/{} (variant {})", self.From, self.Kind, self.Variant)
		}
	}
}

use super::*;
