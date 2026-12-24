//! # Identity::Digest::ImplSerialize: serialise a digest
//!
//! ## Contract
//!
//! - `impl Serialize for Digest::Type`: writes the 64 characters as a string.
//!
//! ## Limits
//!
//! - A string, never an object or bytes.

use serde::{Serialize, Serializer};

impl Serialize for super::Type {
	fn serialize<Each:Serializer>(
		&self,

		Serializer:Each,
	) -> Result<Each::Ok, Each::Error> {
		Serializer.serialize_str(&self.0)
	}
}
