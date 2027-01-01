//! # Eliminate::Transform::Apply::PreservePass: one binding, one byte edit
//!
//! ## Contract
//!
//! - `Fn(Working:&str, Options:&Contract::Options::ContractOptionsRow) ->
//!   Contract::Result::ContractResultType<Option<String>>`: parse the working
//!   text, walk every block innermost first, inline the first eligible binding
//!   whose read and declaration can be located by span, and return the text
//!   after the two edits; when no block yields a binding, inline a private
//!   top-level `const` whose name occurs once in the file; `Ok(None)` when
//!   nothing was eligible.
//! - `MUST` edit only the read (replaced by the initialiser's source text,
//!   wrapped or prefixed as `Locate::Find` requires) and the declaration
//!   (removed) (mechanism: two `Locate::Edit::LocateEdit` values applied by
//!   `Locate::Edit::Fn::Fn`).
//! - `MUST` carry a type annotation into the replacement as a typed block `{
//!   let Eliminated: <Type> = <Init>; Eliminated }`, so generic inference at
//!   the use site still resolves (mechanism:
//!   `Decide::Candidate::DecideCandidate::Type` match).
//! - `MUST` refuse an impure initialiser in a borrowing position (mechanism:
//!   `match` on `Found.Borrow && !Analyze::Safe::Pure::Fn`).
//! - Refuses a parse failure as `Contract::Error::ContractErrorEnum::Parse`
//!   with an empty `Path`, and a drifted range through `Locate::Edit::Fn::Fn`'s
//!   `None` (mechanism: `Contract::Result`, `Option`).
//!
//! ## Limits
//!
//! - Applies one binding per call; offsets are recomputed by the caller's
//!   re-parse before the next binding.
//! - Does not stamp the file path into a parse error; the caller does.
//! - Does not batch edits, so a second binding in the same block waits for the
//!   next pass.

/// Inline the first eligible binding in the source, or report none.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Parse` with an empty `Path` when
/// `Working` does not parse.
pub fn Fn(
	Working: &str,

	Options: &Options::ContractOptionsRow,
) -> Result::ContractResultType<Option<String>> {
	let AST: syn::File = syn::parse_str(Working).map_err(|Cause| {
		Error::ContractErrorEnum::Parse { Path: String::new(), Source: Cause }
	})?;

	let mut Search =
		Struct::ApplyPreservePass { Found: None, Options, Working };

	Search.visit_file(&AST);

	match Search.Found {
		Some(Next) => return Ok(Some(Next)),

		None => {},
	}

	Ok(Top::Fn(Working, Options, &AST))
}

mod Leading;

mod Locator;

pub(in crate::Transform::Apply) mod Occurrences;

mod Splice;

mod Struct;

mod Top;

use syn::visit::Visit;

use crate::Contract::{Error, Options, Result};
