//! # Hosted::Dictionary::Error: a dictionary read, parse or shape failure
//!
//! ## Contract
//!
//! - `DictionaryErrorEnum`: `Read(<Message>)`, `Parse(<Message>)` or `Shape(<Message>)` - the
//!   underlying failure message without a path prefix.
//! - `Message(&self) -> &str`: the underlying message of any variant.
//! - `MUST` keep the exact underlying message in every variant (mechanism:
//!   `Message` match).
//!
//! ## Limits
//!
//! - Holds a message only, not the path; the caller adds the path prefix.

pub mod Message;

/// A dictionary read, parse or shape failure.
pub enum DictionaryErrorEnum {

	/// The file could not be read.
	Read(String),

	/// The file did not parse as JSON.
	Parse(String),

	/// The `surfaces` array was missing or held a non-string entry.
	Shape(String),
}
