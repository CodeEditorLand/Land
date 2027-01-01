//! # Hosted::Coverage::Error::Message: the underlying failure message
//!
//! ## Contract
//!
//! - `Enum::Message(&self) -> &str`: the underlying message of either variant.
//! - `MUST` keep the exact underlying message in every variant (mechanism:
//!   `Message` match).
//!
//! ## Limits
//!
//! - Holds a message only, not the path; the caller adds the path prefix.

impl CoverageErrorEnum {

	/// The underlying failure message without a path prefix.
	pub fn Message(&self) -> &str {
		match self {
			CoverageErrorEnum::Read(Message) => Message,

			CoverageErrorEnum::Parse(Message) => Message,
		}
	}
}

use super::CoverageErrorEnum;
