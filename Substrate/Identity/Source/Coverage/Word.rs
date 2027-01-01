//! # Identity::Coverage::Word: the wire word of a coverage
//!
//! ## Contract
//!
//! - `Enum::Word(&self) -> &'static str`: the wire word for the variant.
//!
//! ## Limits
//!
//! - Fixed words: `Complete`, `Partial`, `Unresolved`, `NotApplicable`.

impl IdentityCoverageEnum {

	/// The word this coverage is spelled by.
	pub fn Word(&self) -> &'static str {
		match self {
			IdentityCoverageEnum::Complete(_) => "Complete",

			IdentityCoverageEnum::Partial(_) => "Partial",

			IdentityCoverageEnum::Unresolved => "Unresolved",

			IdentityCoverageEnum::NotApplicable => "NotApplicable",
		}
	}
}

use super::IdentityCoverageEnum;
