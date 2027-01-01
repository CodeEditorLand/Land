//! # Eliminate::Stage::Emit::Form: form text by extension and stamp provenance
//!
//! ## Contract
//!
//! - `Fn(At, Text, Producer) -> Contract::Result::ContractResultType<String>`:
//!   form `Text` by `At`'s extension and stamp the provenance banner.
//! - `Checked::Fn(At, Text, Validate, Producer)`: the same with the script
//!   error-count guard.
//! - `MUST` dispatch by `Contract::Language::Of::Fn`: Rust and script files run
//!   `Stage::Source::Fn`; `.md` runs `Hosted::Markdown::Table::Format::Fn`;
//!   anything else passes through (mechanism: `Transform::Fn`).
//! - `MUST` type-check a `.ts` result through
//!   `Syntactic::TypeScript::Validate::Gate::Fn` (mechanism: `Transform::Fn`).
//!
//! ## Limits
//!
//! - Does not write; `Stage::Emit::Write` owns the write.

/// Form `Text` by `At`'s extension and stamp the provenance banner.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Parse`/`Script` for unparseable source.
pub fn Fn(
	At: &Path,

	Text: &str,

	Producer: &str,
) -> Result::ContractResultType<String> {
	Transform::Fn(At, Text, None, Producer)
}

pub mod Checked;

mod Stamp;

mod Transform;

use std::path::Path;

use crate::Contract::Result;
