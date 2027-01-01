//! # Identity::Schema::ImplDeserialize: read a schema
//!
//! ## Contract
//!
//! - `impl Deserialize for Schema::IdentitySchema`: refuses an unlisted version
//!   with `serde::de::Error::custom`.
//!
//! ## Limits
//!
//! - Accepts only what `Type::Fn` accepts.

impl<'De> Deserialize<'De> for IdentitySchema {
	fn deserialize<Each: Deserializer<'De>>(
		Deserializer: Each,
	) -> Result<IdentitySchema, Each::Error> {
		let Value = u32::deserialize(Deserializer)?;

		match IdentitySchema::Fn(Value) {
			Some(Each) => Ok(Each),

			None => {
				Err(serde::de::Error::custom(format!(
					"{Value} is not a schema this context defines"
				)))
			},
		}
	}
}

use serde::{Deserialize, Deserializer};

use super::IdentitySchema;
