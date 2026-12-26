//! # Eliminate::Stage::Emit::Save: write the formed text when it changed

/// Write `Text` to `At` when the bytes differ.
pub(super) fn Fn(At:&Path, Text:&str) -> Result::Type<bool> {

	Hosted::File::WriteChanged::Fn(At, Text).map_err(|Why| {
		crate::Contract::Error::Enum::Write {
			Path:At.display().to_string(),

			Source:Why,
		}
	})
}

use std::path::Path;

use crate::Contract::Result;
