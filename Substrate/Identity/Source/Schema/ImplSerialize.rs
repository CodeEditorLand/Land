//! # Identity::Schema::ImplSerialize: serialise a schema
//!
//! ## Contract
//!
//! - `impl Serialize for Schema::IdentitySchema`: writes the schema number as a
//!   `u32`.
//!
//! ## Limits
//!
//! - A number, never a string or object.

impl Serialize for super::IdentitySchema {
	fn serialize<Each: Serializer>(
		&self,

		Serializer: Each,
	) -> Result<Each::Ok, Each::Error> {
		Serializer.serialize_u32(self.0)
	}
}

use serde::{Serialize, Serializer};
