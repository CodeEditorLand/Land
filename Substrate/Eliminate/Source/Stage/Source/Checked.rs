//! # Eliminate::Stage::Source::Checked: the entry point with the script guard

use crate::Contract::{Options, Result};
use crate::Stage::TypeScript;

/// Inline the text by the file extension with the script error-count guard.
///
/// # Errors
///
/// Returns `Error::Enum::Parse` for Rust source and `Error::Enum::Script` for
/// a script that does not parse.
pub fn Fn(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,

	Validate:TypeScript::Validator::Type,
) -> Result::Type<Option<String>> {
	match crate::Contract::Language::Of::Fn(std::path::Path::new(FilePath)) {
		Some(crate::Contract::Language::Enum::Rust) => {
			super::Stamp::Fn(
				FilePath,
				crate::Transform::Apply::Preserve::Fn(Source, Options),
			)
		},

		Some(
			crate::Contract::Language::Enum::TS
			| crate::Contract::Language::Enum::TSX
			| crate::Contract::Language::Enum::JS
			| crate::Contract::Language::Enum::JSX,
		) => {
			TypeScript::Checked::Fn(Source, FilePath, Options, Validate)
				.map(|(Text, _)| Text)
		},

		None => Ok(None),
	}
}
