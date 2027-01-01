//! # Identity::Digest::ImplDisplay: display a digest
//!
//! ## Contract
//!
//! - `impl Display for Digest::IdentityDigest`: writes the 64 characters.
//!
//! ## Limits
//!
//! - No prefix or formatting.

impl std::fmt::Display for super::IdentityDigest {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.0)
	}
}
