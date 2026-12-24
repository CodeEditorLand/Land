//! # Identity::Coverage::ImplSerialize: serialise a coverage
//!
//! ## Contract
//!
//! - `impl Serialize for Coverage::Enum`: serialises as the v1 domain object
//!   with `Digest` and `Coverage` keys.
//!
//! ## Limits
//!
//! - Writes an empty digest for the variants that carry none.

use serde::{Serialize, Serializer};

impl Serialize for super::Enum {
	fn serialize<Each:Serializer>(
		&self,

		Serializer:Each,
	) -> Result<Each::Ok, Each::Error> {
		use serde::ser::SerializeStruct;

		let mut Out = Serializer.serialize_struct("Domain", 2)?;

		Out.serialize_field(
			"Digest",
			match self.Digest() {
				Some(Each) => Each.Text(),

				None => "",
			},
		)?;

		Out.serialize_field("Coverage", self.Word())?;

		Out.end()
	}
}
