//! # Kernel::Refusal::IsEmpty: whether the detail is empty
//!
//! ## Contract
//!
//! - `Struct::Is_Empty(&self) -> bool`: true iff `Detail` is empty.
//!
//! ## Limits
//!
//! - Reads the detail only.

impl Struct {

	/// Whether the detail is empty.
	pub fn Is_Empty(&self) -> bool { self.Detail.is_empty() }
}

use super::Struct;
