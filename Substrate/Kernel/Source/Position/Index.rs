//! # Kernel::Position::Index: stored index
//!
//! ## Contract
//!
//! - `Struct::Index(self) -> usize`: the stored zero-based index.
//!
//! ## Limits
//!
//! - Reads the stored field only.

impl Struct {

	/// The stored zero-based index.
	pub fn Index(self) -> usize { self.0 }
}

use super::Struct;
