//! # Eliminate::Transform::Apply::Preserve::Counted: the pass and its count

/// Inline single-use bindings and report how many were removed.
///
/// # Errors
///
/// Returns `Err` when a preserve pass cannot parse the working text.
pub fn Fn(
	Source: &str,

	Options: &Options::ContractOptionsRow,
) -> Result::ContractResultType<(Option<String>, usize)> {
	let mut Working = Source.to_owned();

	let mut Inlined = 0usize;

	loop {
		match PreservePass::Fn(&Working, Options)? {
			Some(Next) => {
				// Validate the candidate: a rewrite that no longer parses is
				// never accepted, and the pass stops at the last good text.
				match syn::parse_file(&Next).is_ok() {
					true => {
						Working = Next;

						Inlined += 1;
					},

					false => break,
				}
			},

			None => break,
		}
	}

	match Inlined > 0 {
		true => Ok((Some(Working), Inlined)),

		false => Ok((None, 0)),
	}
}

use crate::{
	Contract::{Options, Result},
	Transform::Apply::PreservePass,
};
