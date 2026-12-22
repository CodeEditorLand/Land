//! # Hosted::Coverage::Error: a coverage read or parse failure
//!
//! ## Contract
//!
//! - `Enum`: `Read(<Message>)` or `Parse(<Message>)` - the underlying failure
//!   message without a path prefix.
//! - `Message(&self) -> &str`: the underlying message of either variant.
//! - `MUST` keep the exact underlying message in every variant (mechanism:
//!   `Message` match).
//!
//! ## Limits
//!
//! - Holds a message only, not the path; the caller adds the path prefix.

/// A coverage read or parse failure.
#[derive(Debug)]
pub enum Enum {

	/// The file could not be read.
	Read(String),

	/// The file did not parse as JSON.
	Parse(String),
}

impl Enum {

	/// The underlying failure message without a path prefix.
	pub fn Message(&self) -> &str {
		match self {
			Enum::Read(Message) => Message,

			Enum::Parse(Message) => Message,
		}
	}
}
