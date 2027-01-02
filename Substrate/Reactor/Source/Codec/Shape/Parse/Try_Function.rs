//! # Reactor::Codec::Shape::Parse::Try_Function: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Try_Function` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Try to parse `S` as a function or constructor type.
pub(super) fn Fn(S: &str, Depth: usize) -> Option<Shape> {
	let mut Rest = S;

	// Leading generic type parameters: `<T>(a: T) => T`.
	if Rest.starts_with('<') {
		let Close = Matching_Delimiter(Rest, 0, '<', '>')?;

		Rest = Rest[Close + 1..].trim_start();
	}

	// Constructor types `new (...) => T` share the parameter syntax; an
	// `abstract new` prefix is left to the opaque fallback.
	if let Some(After) = Rest.strip_prefix("new") {
		if After.chars().next().is_some_and(char::is_whitespace) {
			let Candidate = After.trim_start();

			if Candidate.starts_with('(') {
				Rest = Candidate;
			}
		}
	}

	if !Rest.starts_with('(') {
		return None;
	}

	let Close = Matching_Delimiter(Rest, 0, '(', ')')?;

	let After = Rest[Close + 1..].trim_start();

	let Return_Text = After.strip_prefix("=>")?;

	Some(Shape::Function(
		Parse_Param_Shapes(&Rest[1..Close], Depth + 1),
		Box::new(Parse_At(Return_Text, Depth + 1)),
	))
}


use super::Parse_At::Fn as Parse_At;
use super::Parse_Param_Shapes::Fn as Parse_Param_Shapes;
use super::Matching_Delimiter::Fn as Matching_Delimiter;

use super::super::Shape;
