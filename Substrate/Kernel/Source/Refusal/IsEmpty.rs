//! # Kernel::Refusal::IsEmpty: whether the detail is empty
//!
//! ## Contract
//!
//! - `Struct::Is_Empty(&self) -> bool`: true iff `Detail` is empty.
//!
//! ## Limits
//!
//! - Reads the detail only.

use super::Struct;

impl Struct {
	/// Whether the detail is empty.
	pub fn Is_Empty(&self) -> bool { self.Detail.is_empty() }
}
