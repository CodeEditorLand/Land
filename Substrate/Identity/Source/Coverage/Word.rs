//! # Identity::Coverage::Word: the wire word of a coverage
//!
//! ## Contract
//!
//! - `Enum::Word(&self) -> &'static str`: the wire word for the variant.
//!
//! ## Limits
//!
//! - Fixed words: `Complete`, `Partial`, `Unresolved`, `NotApplicable`.

impl Enum {

	/// The word this coverage is spelled by.
	pub fn Word(&self) -> &'static str {
		match self {
			Enum::Complete(_) => "Complete",

			Enum::Partial(_) => "Partial",

			Enum::Unresolved => "Unresolved",

			Enum::NotApplicable => "NotApplicable",
		}
	}
}

use super::Enum;
