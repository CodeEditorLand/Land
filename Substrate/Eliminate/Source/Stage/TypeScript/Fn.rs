//! # Eliminate::Stage::TypeScript::Fn: inline single-use bindings without a guard

/// Inline single-use bindings in one script source without a type-check
/// guard; returns the new text and how many bindings moved.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Script` for an unsupported extension, a
/// parse diagnostic or an overlapping edit.
pub fn Fn(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,
) -> crate::Contract::Result::ContractResultType<(Option<String>, usize)> {
	super::Support::Entry::Run::Fn(Source, FilePath, Options, None)
}

use crate::Contract::Options;
