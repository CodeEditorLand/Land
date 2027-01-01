//! # Eliminate::Stage::Source: the emitter-facing entry point
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str,
//!   Options:&Contract::Options::ContractOptionsRow) ->
//!   Contract::Result::ContractResultType<Option<String>>`: inline the text by
//!   `Contract::Language::Of::Fn`: `Rust` runs
//!   `Transform::Apply::Preserve::Fn`; any script kind runs
//!   `Stage::TypeScript::Fn::Fn`; any other extension returns `Ok(None)`.
//! - `Checked::Fn(...,
//!   Validate:Stage::TypeScript::Validator::TypeScriptValidator) ->
//!   Contract::Result::ContractResultType<Option<String>>`: the same with the
//!   script error-count guard through `Stage::TypeScript::Checked::Fn`.
//! - `MUST` return `Ok(None)` when the text already has no eligible binding
//!   (mechanism: both branches return `Option`).
//! - Refuses a parse failure as `Contract::Error::ContractErrorEnum::Parse` for
//!   Rust and `Contract::Error::ContractErrorEnum::Script` for a script
//!   (mechanism: `Contract::Result`).
//!
//! ## Limits
//!
//! - Does not read or write a file; `Stage::Emit` owns the write and the
//!   emitter owns the path.
//! - Does not format the result; pass it through the emitter's formatter, or
//!   `Maintain`'s `CLI::Eliminate::Format` when running the CLI verb.
//!
//! Because: an emitter that calls this before writing emits already-inlined
//! text, so the two steps are `Eliminate` (this call) then `Emit` (the write).

/// Inline the text by the file extension it will be written with.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Parse` for Rust source and
/// `Error::ContractErrorEnum::Script` for a script that does not parse.
pub fn Fn(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,
) -> Result::ContractResultType<Option<String>> {
	match crate::Contract::Language::Of::Fn(std::path::Path::new(FilePath)) {
		Some(crate::Contract::Language::ContractLanguage::Rust) => {
			Stamp::Fn(
				FilePath,
				crate::Transform::Apply::Preserve::Fn(Source, Options),
			)
		},

		Some(
			crate::Contract::Language::ContractLanguage::TS
			| crate::Contract::Language::ContractLanguage::TSX
			| crate::Contract::Language::ContractLanguage::JS
			| crate::Contract::Language::ContractLanguage::JSX,
		) => TypeScript::Fn::Fn(Source, FilePath, Options).map(|(Text, _)| Text),

		None => Ok(None),
	}
}

pub mod Checked;

mod Stamp;

use crate::{
	Contract::{Options, Result},
	Stage::TypeScript,
};
