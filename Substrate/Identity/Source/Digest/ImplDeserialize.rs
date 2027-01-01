//! # Identity::Digest::ImplDeserialize: read a digest
//!
//! ## Contract
//!
//! - `impl Deserialize for Digest::IdentityDigest`: refuses a non-digest with
//!   `serde::de::Error::custom`.
//!
//! ## Limits
//!
//! - Accepts only what `Type::Parse` accepts.

impl<'De> Deserialize<'De> for IdentityDigest {
	fn deserialize<Each: Deserializer<'De>>(
		Deserializer: Each,
	) -> Result<IdentityDigest, Each::Error> {
		let Text = String::deserialize(Deserializer)?;

		match IdentityDigest::Parse(&Text) {
			Some(Each) => Ok(Each),

			None => {
				Err(serde::de::Error::custom(format!(
					"{Text:?} is not 64 lowercase hexadecimal characters"
				)))
			},
		}
	}
}

use serde::{Deserialize, Deserializer};

use super::IdentityDigest;
