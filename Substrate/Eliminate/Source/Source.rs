//! # Eliminate::Source: the emitter-facing entry point
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str, Options:&Options::Struct) ->
//!   Result::Type<Option<String>>`: inline the text by extension: `.rs` runs
//!   `Transform::Preserve::Fn`; `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`,
//!   `.mjs` and `.cjs` run `TypeScript::Fn`; any other extension returns
//!   `Ok(None)`.
//! - `MUST` return `Ok(None)` when the text already has no eligible binding
//!   (mechanism: both branches return `Option`).
//! - Refuses a parse failure as `Error::Enum::Parse` for Rust and
//!   `Error::Enum::Script` for a script (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not read or write a file; the emitter owns the IO and the write.
//! - Does not run the script type-check guard; call `TypeScript::Checked` when
//!   the emitter has a type checker.
//! - Does not format the result; pass it through the emitter's formatter, or
//!   `Maintain`'s `Eliminate::Format` when running the CLI verb.
//!
//! Because: an emitter that calls this before writing emits already-inlined
//! text, so the two steps are `Eliminate` (this call) then `Emit` (the write).

use crate::{Options, Result};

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
	let Extension = std::path::Path::new(FilePath)
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	match Extension {
		"rs" => crate::Transform::Preserve::Fn(Source, Options),

		"ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => {
			crate::TypeScript::Fn(Source, FilePath, Options)
				.map(|(Text, _)| Text)
		},

		_ => Ok(None),
	}
}
