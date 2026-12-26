//! # Identity::Digest::Text: the digest as text
//!
//! ## Contract
//!
//! - `Type::Text(&self) -> &str`: the 64 characters.
//!
//! ## Limits
//!
//! - Reads the stored text; does not re-validate it.

impl Type {

	/// The 64 lowercase hexadecimal characters.
	pub fn Text(&self) -> &str { &self.0 }
}

use super::Type;
