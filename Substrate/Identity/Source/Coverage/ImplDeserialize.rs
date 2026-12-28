//! # Identity::Coverage::ImplDeserialize: decode a coverage
//!
//! ## Contract
//!
//! - `impl Deserialize for Coverage::Enum`: decodes through `Digest::Parse`.
//! - Refuses a non-digest under `Complete` or `Partial`, a non-empty digest
//!   under `Unresolved` or `NotApplicable`, and an unknown coverage word.
//!
//! ## Limits
//!
//! - Accepts exactly the four published words.

impl<'De> Deserialize<'De> for super::Enum {

	fn deserialize<Each:Deserializer<'De>>(
		Deserializer:Each,
	) -> Result<super::Enum, Each::Error> {
		let super::Wire::Struct { Digest, Coverage } =
			super::Wire::Struct::deserialize(Deserializer)?;

		Ok(match Coverage.as_str() {
			"Complete" => {
				super::Enum::Complete(
					super::Held::Fn(&Digest).map_err(Each::Error::custom)?,
				)
			},

			"Partial" => {
				super::Enum::Partial(
					super::Held::Fn(&Digest).map_err(Each::Error::custom)?,
				)
			},

			"Unresolved" => {
				super::Nothing::Fn(&Digest).map_err(Each::Error::custom)?;

				super::Enum::Unresolved
			},

			"NotApplicable" => {
				super::Nothing::Fn(&Digest).map_err(Each::Error::custom)?;

				super::Enum::NotApplicable
			},

			Other => {
				return Err(Each::Error::custom(format!(
					"{Other:?} is not a coverage word"
				)));
			},
		})
	}
}

use serde::{Deserialize, Deserializer, de::Error as _};
