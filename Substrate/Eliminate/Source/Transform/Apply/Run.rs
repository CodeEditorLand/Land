//! # Eliminate::Transform::Apply::Run: parse, eliminate, render
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Options:&Options::ContractOptionsRow) ->
//!   Result::ContractResultType<Option<String>>`: parse the source, run
//!   `Rewrite::Fn` to a fixed point, and render the whole file with
//!   `prettyplease` when anything moved; `Ok(None)` when nothing moved.
//! - `MUST` return `Ok(None)` for a clean file so it is never rewritten
//!   (mechanism: `AnyChanged`).
//! - Refuses a parse failure as `Error::ContractErrorEnum::Parse` with an empty
//!   `Path` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not preserve the author's formatting; the output is canonical.
//! - Does not check the rewritten text for type errors.
//! - Stamps no file path into the parse error; the caller does.

/// Inline single-use bindings and render the canonical file.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Parse` with an empty `Path` when the
/// source does not parse.
pub fn Fn(
	Source: &str,

	Options: &Options::ContractOptionsRow,
) -> Result::ContractResultType<Option<String>> {
	let mut AST: syn::File = syn::parse_str(Source).map_err(|Cause| {
		Error::ContractErrorEnum::Parse { Path: String::new(), Source: Cause }
	})?;

	let mut AnyChanged = false;

	loop {
		match Rewrite::Fn(&mut AST, Options) {
			true => AnyChanged = true,

			false => break,
		}
	}

	match AnyChanged {
		true => Ok(Some(prettyplease::unparse(&AST))),

		false => Ok(None),
	}
}

use crate::Contract::{Error, Options, Result};
use super::Rewrite;
