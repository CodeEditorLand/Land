//! # Hosted::Dictionary::Error::Message: the underlying failure message
//!
//! ## Contract
//!
//! - `Enum::Message(&self) -> &str`: the underlying message of any variant.
//! - `MUST` keep the exact underlying message in every variant (mechanism:
//!   `Message` match).
//!
//! ## Limits
//!
//! - Holds a message only, not the path; the caller adds the path prefix.

impl Enum {

	/// The underlying failure message without a path prefix.
	pub fn Message(&self) -> &str {
		match self {
			Enum::Read(Message) => Message,

			Enum::Parse(Message) => Message,

			Enum::Shape(Message) => Message,
		}
	}
}

use super::Enum;
