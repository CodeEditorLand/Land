//! # Eliminate::Stage::Emit::Write_Checked: write with the script error guard

use std::path::Path;

use crate::Contract::Result;
use crate::Stage::TypeScript;

/// Form `Text` with the script error-count guard and write it when the bytes
/// changed.
///
/// # Errors
///
/// Returns `Error::Enum::Parse`/`Script` for unparseable source and
/// `Error::Enum::Write` when the write fails.
pub fn Fn(
	At:&Path,

	Text:&str,

	Validate:TypeScript::Validator::Type,

	Producer:&str,
) -> Result::Type<bool> {
	let Final = super::Form::Checked::Fn(At, Text, Validate, Producer)?;

	super::Save::Fn(At, &Final)
}
