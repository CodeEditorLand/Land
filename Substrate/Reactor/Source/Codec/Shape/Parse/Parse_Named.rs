//! # Reactor::Codec::Shape::Parse::Parse_Named: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse_Named` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Parse a generic application (`Array<T>`, `Record<K, V>`, `Promise<T>`, ...)
/// or a dotted named reference.
pub(super) fn Fn(S: &str, Depth: usize) -> Shape {
	let Generic_Open = Top_Level_Positions(S)
		.into_iter()
		.find(|Index| S[*Index..].starts_with('<'));

	if let Some(Open) = Generic_Open {
		let Name = S[..Open].trim();

		if Is_Dotted_Identifier(Name) {
			if let Some(Close) = Matching_Delimiter(S, Open, '<', '>') {
				if S[Close + 1..].trim().is_empty() {
					let Args: Vec<&str> =
						Split_Top_Level(&S[Open + 1..Close], &[','])
							.into_iter()
							.map(str::trim)
							.filter(|Part| !Part.is_empty())
							.collect();

					match Name {
						"Array" | "ReadonlyArray" if Args.len() == 1 => {
							return Shape::Array(Box::new(Parse_At(
								Args[0],
								Depth + 1,
							)));
						},

						"Promise" if Args.len() == 1 => {
							return Shape::Promise(Box::new(Parse_At(
								Args[0],
								Depth + 1,
							)));
						},

						"Thenable" if Args.len() == 1 => {
							return Shape::Thenable(Box::new(Parse_At(
								Args[0],
								Depth + 1,
							)));
						},

						"Record" if Args.len() == 2 => {
							return Shape::Record(Box::new(Parse_At(
								Args[1],
								Depth + 1,
							)));
						},

						_ => return Shape::UnknownNamed(S.to_string()),
					}
				}
			}
		}

		return Shape::Unknown;
	}

	if Is_Dotted_Identifier(S) {
		return Shape::UnknownNamed(S.to_string());
	}

	Shape::Unknown
}


use super::Parse_At::Fn as Parse_At;
use super::Split_Top_Level::Fn as Split_Top_Level;
use super::Top_Level_Positions::Fn as Top_Level_Positions;
use super::Matching_Delimiter::Fn as Matching_Delimiter;
use super::Is_Dotted_Identifier::Fn as Is_Dotted_Identifier;

use super::super::Shape;
