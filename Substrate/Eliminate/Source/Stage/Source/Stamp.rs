//! # Eliminate::Stage::Source::Stamp: name the file in a Rust parse failure

/// Ensure a Rust parse failure names the file even when the transform left
/// the path empty.
pub(super) fn Fn(
	FilePath: &str,

	Result: Result::ContractResultType<Option<String>>,
) -> Result::ContractResultType<Option<String>> {
	Result.map_err(|Each| {
		match Each {
			crate::Contract::Error::ContractErrorEnum::Parse {
				Source, ..
			} => {
				crate::Contract::Error::ContractErrorEnum::Parse {
					Path: FilePath.to_string(),

					Source,
				}
			},

			Other => Other,
		}
	})
}

use crate::Contract::Result;
