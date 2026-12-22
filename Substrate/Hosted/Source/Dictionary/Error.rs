//! # Hosted::Dictionary::Error: a dictionary read, parse or shape failure
//!
//! ## Contract
//!
//! - `Enum`: `Read(<Message>)`, `Parse(<Message>)` or `Shape(<Message>)` - the
//!   underlying failure message without a path prefix.
//! - `Message(&self) -> &str`: the underlying message of any variant.
//! - `MUST` keep the exact underlying message in every variant (mechanism:
//!   `Message` match).
//!
//! ## Limits
//!
//! - Holds a message only, not the path; the caller adds the path prefix.

/// A dictionary read, parse or shape failure.
pub enum Enum {

	/// The file could not be read.
	Read(String),

	/// The file did not parse as JSON.
	Parse(String),

	/// The `surfaces` array was missing or held a non-string entry.
	Shape(String),
}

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
