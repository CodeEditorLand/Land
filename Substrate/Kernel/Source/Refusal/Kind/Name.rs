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

impl RefusalKindEnum {

	/// The stable lowercase word for this kind.
	pub fn Name(self) -> &'static str {
		match self {
			RefusalKindEnum::Missing => "missing",

			RefusalKindEnum::Invalid => "invalid",

			RefusalKindEnum::Conflict => "conflict",

			RefusalKindEnum::Unsupported => "unsupported",
		}
	}
}

use super::RefusalKindEnum;
