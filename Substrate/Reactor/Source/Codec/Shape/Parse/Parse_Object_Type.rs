//! # Reactor::Codec::Shape::Parse::Parse_Object_Type: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse_Object_Type` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Parse an object literal type with fields, method signatures and index
/// signatures.
pub(super) fn Fn(S: &str, Depth: usize) -> Shape {
	let Some(Close) = Matching_Delimiter(S, 0, '{', '}') else {
		return Shape::Unknown;
	};

	if !S[Close + 1..].trim().is_empty() {
		return Shape::Unknown;
	}

	let Inner = &S[1..Close];

	let mut Fields: Vec<(String, Shape, bool)> = Vec::new();

	let mut Records: Vec<Shape> = Vec::new();

	for Member in Split_Members(Inner) {
		let Member = Member.trim();

		if Member.is_empty() {
			continue;
		}

		let Member = match Strip_Keyword(Member, "readonly") {
			Some(Rest) if !Rest.is_empty() => Rest,

			_ => Member,
		};

		if Member.is_empty() {
			continue;
		}

		// Construct signatures `new (...) : T` have no structural field model.
		if let Some(After) = Member.strip_prefix("new") {
			if After.is_empty()
				|| After.chars().next().is_some_and(|Character| {
					Character.is_whitespace()
						|| Character == '('
						|| Character == '<'
				}) {
				return Shape::UnknownNamed(S.to_string());
			}
		}

		// Index signature `[key: string]: T` or mapped type `[K in ...]: T`.
		if Member.starts_with('[') {
			let Some(Bracket_Close) = Matching_Delimiter(Member, 0, '[', ']')
			else {
				return Shape::UnknownNamed(S.to_string());
			};

			let After = Member[Bracket_Close + 1..].trim_start();

			let Some(Type_Text) = After.strip_prefix(':') else {
				return Shape::UnknownNamed(S.to_string());
			};

			let Key_Text = Member[1..Bracket_Close].trim();

			if Key_Text.contains(" in ") || Key_Text.starts_with("...") {
				return Shape::UnknownNamed(S.to_string());
			}

			Records.push(Parse_At(Type_Text, Depth + 1));

			continue;
		}

		let Some((Name, Rest)) = Parse_Field_Name(Member) else {
			return Shape::UnknownNamed(S.to_string());
		};

		let Rest = Rest.trim_start();

		let (Optional, Rest) = match Rest.strip_prefix('?') {
			Some(After) => (true, After.trim_start()),

			None => (false, Rest),
		};

		if let Some(Type_Text) = Rest.strip_prefix(':') {
			Fields.push((Name, Parse_At(Type_Text, Depth + 1), Optional));
		} else if Rest.starts_with('(') {
			// Method signature `name(params): Return`.
			let Some(Paren_Close) = Matching_Delimiter(Rest, 0, '(', ')')
			else {
				return Shape::UnknownNamed(S.to_string());
			};

			let After = Rest[Paren_Close + 1..].trim_start();

			let Some(Return_Text) = After.strip_prefix(':') else {
				return Shape::UnknownNamed(S.to_string());
			};

			Fields.push((
				Name,
				Shape::Function(
					Parse_Param_Shapes(&Rest[1..Paren_Close], Depth + 1),
					Box::new(Parse_At(Return_Text, Depth + 1)),
				),
				Optional,
			));
		} else {
			// Call signatures, construct signatures, spread members and other
			// shapes without a structural model stay permissive.
			return Shape::UnknownNamed(S.to_string());
		}
	}

	if Records.is_empty() {
		Shape::Object(Fields)
	} else {
		let mut Shapes: Vec<Shape> = Vec::new();

		if !Fields.is_empty() {
			Shapes.push(Shape::Object(Fields));
		}

		for Record_Shape in Records {
			Shapes.push(Shape::Record(Box::new(Record_Shape)));
		}

		if Shapes.len() == 1 {
			Shapes.into_iter().next().unwrap_or(Shape::Unknown)
		} else {
			Shape::Intersection(Shapes)
		}
	}
}


use super::Parse_At::Fn as Parse_At;
use super::Parse_Param_Shapes::Fn as Parse_Param_Shapes;
use super::Parse_Field_Name::Fn as Parse_Field_Name;
use super::Strip_Keyword::Fn as Strip_Keyword;
use super::Split_Members::Fn as Split_Members;
use super::Matching_Delimiter::Fn as Matching_Delimiter;

use super::super::Shape;
