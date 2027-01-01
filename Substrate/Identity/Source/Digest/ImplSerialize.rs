//! # Identity::Digest::ImplSerialize: serialise a digest
//!
//! ## Contract
//!
//! - `impl Serialize for Digest::IdentityDigest`: writes the 64 characters as a
//!   string.
//!
//! ## Limits
//!
//! - A string, never an object or bytes.

impl Serialize for super::IdentityDigest {
	fn serialize<Each: Serializer>(
		&self,

		Serializer: Each,
	) -> Result<Each::Ok, Each::Error> {
		Serializer.serialize_str(&self.0)
	}
}

use serde::{Serialize, Serializer};
