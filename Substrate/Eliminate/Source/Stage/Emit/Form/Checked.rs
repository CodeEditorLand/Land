//! # Eliminate::Stage::Emit::Form::Checked: form with the script error guard

/// Form `Text` by `At`'s extension with the script error-count guard and stamp
/// the provenance banner.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Parse`/`Script` for unparseable source.
pub fn Fn(
	At: &Path,

	Text: &str,

	Validate: TypeScript::Validator::TypeScriptValidator,

	Producer: &str,
) -> Result::ContractResultType<String> {
	super::Transform::Fn(At, Text, Some(Validate), Producer)
}

use std::path::Path;

use crate::{Contract::Result, Stage::TypeScript};
