//! # Identity::Coverage::ImplSerialize: serialise a coverage
//!
//! ## Contract
//!
//! - `impl Serialize for Coverage::IdentityCoverageEnum`: serialises as the v1 domain object
//!   with `Digest` and `Coverage` keys.
//!
//! ## Limits
//!
//! - Writes an empty digest for the variants that carry none.

impl Serialize for super::IdentityCoverageEnum {

	fn serialize<Each:Serializer>(
		&self,

		Serializer:Each,
	) -> Result<Each::Ok, Each::Error> {
		let mut Out = Serializer.serialize_struct("Domain", 2)?;

		Out.serialize_field(
			"Digest",

			match self.Digest() {
				Some(Each) => Each.Text(),

				None => "",
			},
		)?;

		Out.serialize_field("Coverage", self.Word())?;

		use serde::ser::SerializeStruct;

		Out.end()
	}
}

use serde::{Serialize, Serializer};
