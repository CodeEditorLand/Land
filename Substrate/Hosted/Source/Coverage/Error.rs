//! # Hosted::Coverage::Error: a coverage read or parse failure
//!
//! ## Contract
//!
//! - `CoverageErrorEnum`: `Read(<Message>)` or `Parse(<Message>)` - the underlying failure
//!   message without a path prefix.
//! - `Message(&self) -> &str`: the underlying message of either variant.
//! - `MUST` keep the exact underlying message in every variant (mechanism:
//!   `Message` match).
//!
//! ## Limits
//!
//! - Holds a message only, not the path; the caller adds the path prefix.

pub mod Message;

/// A coverage read or parse failure.
#[derive(Debug)]
pub enum CoverageErrorEnum {

	/// The file could not be read.
	Read(String),

	/// The file did not parse as JSON.
	Parse(String),
}
