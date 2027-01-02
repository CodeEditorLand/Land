//! # Eliminate::Stage::Emit::Save: write the formed text when it changed

/// Write `Text` to `At` when the bytes differ.
pub(super) fn Fn(At: &Path, Text: &str) -> Result::ContractResultType<bool> {
	Hosted::File::Writes::WriteChanged::Fn(At, Text).map_err(|Why| {
		crate::Contract::Error::ContractErrorEnum::Write {
			Path: At.display().to_string(),

			Source: Why,
		}
	})
}

use std::path::Path;

use crate::Contract::Result;
