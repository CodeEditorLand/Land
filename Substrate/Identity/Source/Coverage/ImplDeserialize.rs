//! # Identity::Coverage::ImplDeserialize: decode a coverage
//!
//! ## Contract
//!
//! - `impl Deserialize for Coverage::IdentityCoverageEnum`: decodes through
//!   `Digest::Parse`.
//! - Refuses a non-digest under `Complete` or `Partial`, a non-empty digest
//!   under `Unresolved` or `NotApplicable`, and an unknown coverage word.
//!
//! ## Limits
//!
//! - Accepts exactly the four published words.

impl<'De> Deserialize<'De> for super::IdentityCoverageEnum {
	fn deserialize<Each: Deserializer<'De>>(
		Deserializer: Each,
	) -> Result<super::IdentityCoverageEnum, Each::Error> {
		let super::Wire::CoverageWire { Digest, Coverage } =
			super::Wire::CoverageWire::deserialize(Deserializer)?;

		Ok(match Coverage.as_str() {
			"Complete" => {
				super::IdentityCoverageEnum::Complete(
					super::Held::Fn(&Digest).map_err(Each::Error::custom)?,
				)
			},

			"Partial" => {
				super::IdentityCoverageEnum::Partial(
					super::Held::Fn(&Digest).map_err(Each::Error::custom)?,
				)
			},

			"Unresolved" => {
				super::Nothing::Fn(&Digest).map_err(Each::Error::custom)?;

				super::IdentityCoverageEnum::Unresolved
			},

			"NotApplicable" => {
				super::Nothing::Fn(&Digest).map_err(Each::Error::custom)?;

				super::IdentityCoverageEnum::NotApplicable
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
