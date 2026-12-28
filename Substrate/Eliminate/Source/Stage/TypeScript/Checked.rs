//! # Eliminate::Stage::TypeScript::Checked: inline single-use bindings with the script guard

/// Inline single-use bindings in one script source, accepting a candidate only
/// when `Validate` reports no error code with a higher count than the original
/// had.
///
/// # Errors
///
/// Returns `Error::Enum::Script` for an unsupported extension, a parse
/// diagnostic or an overlapping edit.
pub fn Fn(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,

	Validate:crate::Stage::TypeScript::Validator::Type,
) -> crate::Contract::Result::Type<(Option<String>, usize)> {

	super::Support::Entry::Run::Fn(Source, FilePath, Options, Some(Validate))
}

use crate::Contract::Options;
