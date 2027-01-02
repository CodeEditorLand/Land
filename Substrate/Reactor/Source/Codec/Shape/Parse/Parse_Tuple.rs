//! # Reactor::Codec::Shape::Parse::Parse_Tuple: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse_Tuple` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Parse a tuple literal `[A, B, ...]`; labeled elements use `name: Type`.
pub(super) fn Fn(S: &str, Depth: usize) -> Shape {
	let Some(Close) = Matching_Delimiter(S, 0, '[', ']') else {
		return Shape::Unknown;
	};

	if !S[Close + 1..].trim().is_empty() {
		return Shape::Unknown;
	}

	let Inner = &S[1..Close];

	if Inner.trim().is_empty() {
		return Shape::Tuple(Vec::new());
	}

	let mut Elements: Vec<Shape> = Vec::new();

	for Part in Split_Top_Level(Inner, &[',']) {
		let Part = Part.trim();

		if Part.is_empty() {
			continue;
		}

		// A rest tuple element has no fixed-length structural model.
		if Part.starts_with("...") {
			return Shape::UnknownNamed(S.to_string());
		}

		Elements.push(Parse_At(
			match Split_Label(Part) {
				Some((_, Optional, Rest)) => {
					if Optional {
						return Shape::UnknownNamed(S.to_string());
					}

					Rest
				},

				None => Part,
			},
			Depth + 1,
		));
	}

	Shape::Tuple(Elements)
}


use super::Parse_At::Fn as Parse_At;
use super::Split_Label::Fn as Split_Label;
use super::Split_Top_Level::Fn as Split_Top_Level;
use super::Matching_Delimiter::Fn as Matching_Delimiter;

use super::super::Shape;
