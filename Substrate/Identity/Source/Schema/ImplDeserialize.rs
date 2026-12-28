//! # Identity::Schema::ImplDeserialize: read a schema
//!
//! ## Contract
//!
//! - `impl Deserialize for Schema::Type`: refuses an unlisted version with
//!   `serde::de::Error::custom`.
//!
//! ## Limits
//!
//! - Accepts only what `Type::Fn` accepts.

impl<'De> Deserialize<'De> for Type {

	fn deserialize<Each:Deserializer<'De>>(
		Deserializer:Each,
	) -> Result<Type, Each::Error> {
		let Value = u32::deserialize(Deserializer)?;

		match Type::Fn(Value) {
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

use super::Type;
