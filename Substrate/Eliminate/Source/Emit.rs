//! # Eliminate::Emit: the one write stage every emitter flows through
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str, Options:&Options::Struct) -> Result::Type<bool>`:
//!   inline `Text` by `At`'s extension through `Source::Fn`, then write it
//!   through `Hosted::File::Write_Changed`; the answer is whether the bytes on
//!   disk changed.
//! - `Checked(At:&Path, Text:&str, Options:&Options::Struct,
//!   Validate:TypeScript::Validator) -> Result::Type<bool>`: the same with the
//!   script error-count guard through `Source::Checked`.
//! - `MUST` write only when the inlined bytes differ from the file on disk
//!   (mechanism: `Hosted::File::Write_Changed`).
//! - Refuses a parse failure as `Error::Enum::Parse`/`Script` and a write
//!   failure as `Error::Enum::Write` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not render text, choose a path or print a report; the emitter owns
//!   those.
//! - Does not format the inlined text; the emitter formats before calling.
//! - Does not validate the script type-check unless `Checked` is used.
//!
//! Because: an emitter that hands its rendered text to this stage gets
//! elimination and write-if-changed by construction, so no generator repeats
//! them and no later pass has to detect generated files.

use std::path::Path;

use crate::{Options, Result, TypeScript};

/// Inline `Text` by `At`'s extension and write it when the bytes changed.
///
/// # Errors
///
/// Returns `Error::Enum::Parse`/`Script` for unparseable source and
/// `Error::Enum::Write` when the write fails.
pub fn Fn(At:&Path, Text:&str, Options:&Options::Struct) -> Result::Type<bool> {
	let FilePath = At.to_string_lossy();

	let Done = crate::Source::Fn(Text, &FilePath, Options)?;

	Write(At, Done.as_deref().unwrap_or(Text))
}

/// Inline `Text` with the script error-count guard and write it when the bytes
/// changed.
///
/// # Errors
///
/// Returns `Error::Enum::Parse`/`Script` for unparseable source and
/// `Error::Enum::Write` when the write fails.
pub fn Checked(
	At:&Path,

	Text:&str,

	Options:&Options::Struct,

	Validate:TypeScript::Validator,
) -> Result::Type<bool> {
	let FilePath = At.to_string_lossy();

	let Done = crate::Source::Checked(Text, &FilePath, Options, Validate)?;

	Write(At, Done.as_deref().unwrap_or(Text))
}

/// Write `Text` to `At` when the bytes differ.
fn Write(At:&Path, Text:&str) -> Result::Type<bool> {
	Hosted::File::Write_Changed(At, Text).map_err(|Why| {
		crate::Error::Enum::Write { Path:At.display().to_string(), Source:Why }
	})
}
