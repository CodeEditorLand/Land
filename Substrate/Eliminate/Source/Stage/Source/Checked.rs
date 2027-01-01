//! # Eliminate::Stage::Source::Checked: the entry point with the script guard

/// Inline the text by the file extension with the script error-count guard.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Parse` for Rust source and
/// `Error::ContractErrorEnum::Script` for a script that does not parse.
pub fn Fn(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,

	Validate: TypeScript::Validator::TypeScriptValidator,
) -> Result::ContractResultType<Option<String>> {
	match crate::Contract::Language::Of::Fn(std::path::Path::new(FilePath)) {
		Some(crate::Contract::Language::ContractLanguage::Rust) => {
			super::Stamp::Fn(
				FilePath,
				crate::Transform::Apply::Preserve::Fn(Source, Options),
			)
		},

		Some(
			crate::Contract::Language::ContractLanguage::TS
			| crate::Contract::Language::ContractLanguage::TSX
			| crate::Contract::Language::ContractLanguage::JS
			| crate::Contract::Language::ContractLanguage::JSX,
		) => {
			TypeScript::Checked::Fn(Source, FilePath, Options, Validate)
				.map(|(Text, _)| Text)
		},

		None => Ok(None),
	}
}

use crate::{
	Contract::{Options, Result},
	Stage::TypeScript,
};
