//! # Eliminate::Stage::Emit::Write_Checked: write with the script error guard

/// Form `Text` with the script error-count guard and write it when the bytes
/// changed.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Parse`/`Script` for unparseable source
/// and `Error::ContractErrorEnum::Write` when the write fails.
pub fn Fn(
	At: &Path,

	Text: &str,

	Validate: TypeScript::Validator::TypeScriptValidator,

	Producer: &str,
) -> Result::ContractResultType<bool> {
	let Final = super::Form::Checked::Fn(At, Text, Validate, Producer)?;

	super::Save::Fn(At, &Final)
}

use std::path::Path;

use crate::{Contract::Result, Stage::TypeScript};
