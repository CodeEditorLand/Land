//! # Kernel::Refusal::Kind::Name: the stable lowercase word
//!
//! ## Contract
//!
//! - `Enum::Name(self) -> &'static str`: the stable lowercase word for this
//!   kind.
//!
//! ## Limits
//!
//! - Fixed words: `missing`, `invalid`, `conflict`, `unsupported`.

impl Enum {

	/// The stable lowercase word for this kind.
	pub fn Name(self) -> &'static str {
		match self {
			Enum::Missing => "missing",

			Enum::Invalid => "invalid",

			Enum::Conflict => "conflict",

			Enum::Unsupported => "unsupported",
		}
	}
}

use super::Enum;
