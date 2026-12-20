//! # Eliminate::Source: the emitter-facing entry point
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str, Options:&Options::Struct) ->
//!   Result::Type<Option<String>>`: inline the text by `Language::Of`: `Rust`
//!   runs `Transform::Preserve::Fn`; any script kind runs `TypeScript::Fn`; any
//!   other extension returns `Ok(None)`.
//! - `Checked(..., Validate:TypeScript::Validator) ->
//!   Result::Type<Option<String>>`: the same with the script error-count guard
//!   through `TypeScript::Checked`.
//! - `MUST` return `Ok(None)` when the text already has no eligible binding
//!   (mechanism: both branches return `Option`).
//! - Refuses a parse failure as `Error::Enum::Parse` for Rust and
//!   `Error::Enum::Script` for a script (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not read or write a file; `Emit` owns the write and the emitter owns
//!   the path.
//! - Does not format the result; pass it through the emitter's formatter, or
//!   `Maintain`'s `CLI::Eliminate::Format` when running the CLI verb.
//!
//! Because: an emitter that calls this before writing emits already-inlined
//! text, so the two steps are `Eliminate` (this call) then `Emit` (the write).

use crate::{Language, Options, Result, TypeScript};

/// Ensure a Rust parse failure names the file even when the transform left
/// the path empty.
fn Stamp(
	FilePath:&str,
	Result:Result::Type<Option<String>>,
) -> Result::Type<Option<String>> {
	Result.map_err(|Each| match Each {
		crate::Error::Enum::Parse { Source, .. } => crate::Error::Enum::Parse {
			Path:FilePath.to_string(),

			Source,
		},

		Other => Other,
	})
}

/// Inline the text by the file extension it will be written with.
///
/// # Errors
///
/// Returns `Error::Enum::Parse` for Rust source and `Error::Enum::Script` for
/// a script that does not parse.
pub fn Fn(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,
) -> Result::Type<Option<String>> {
	match Language::Of(std::path::Path::new(FilePath)) {
		Some(Language::Enum::Rust) => {
			Stamp(
				FilePath,
				crate::Transform::Preserve::Fn(Source, Options),
			)
		},

		Some(
			Language::Enum::TS
			| Language::Enum::TSX
			| Language::Enum::JS
			| Language::Enum::JSX,
		) => {
			crate::TypeScript::Fn(Source, FilePath, Options)
				.map(|(Text, _)| Text)
		},

		None => Ok(None),
	}
}

/// Inline the text by the file extension with the script error-count guard.
///
/// # Errors
///
/// Returns `Error::Enum::Parse` for Rust source and `Error::Enum::Script` for
/// a script that does not parse.
pub fn Checked(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,

	Validate:TypeScript::Validator,
) -> Result::Type<Option<String>> {
	match Language::Of(std::path::Path::new(FilePath)) {
		Some(Language::Enum::Rust) => {
			Stamp(
				FilePath,
				crate::Transform::Preserve::Fn(Source, Options),
			)
		},

		Some(
			Language::Enum::TS
			| Language::Enum::TSX
			| Language::Enum::JS
			| Language::Enum::JSX,
		) => {
			crate::TypeScript::Checked(Source, FilePath, Options, Validate)
				.map(|(Text, _)| Text)
		},

		None => Ok(None),
	}
}
