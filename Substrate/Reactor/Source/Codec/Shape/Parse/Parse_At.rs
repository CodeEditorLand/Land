//! # Reactor::Codec::Shape::Parse::Parse_At: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse_At` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Depth-capped recursive parser.
pub(super) fn Fn(Text: &str, Depth: usize) -> Shape {
	if Depth > MAX_DEPTH {
		return Shape::Unknown;
	}

	let Cleaned = Strip_Comments(Text);

	let Trimmed = Cleaned.trim();

	if Trimmed.is_empty() {
		return Shape::Unknown;
	}

	// A leading `|` or `&` is allowed by TypeScript; drop any leading bars.
	let mut S = Trimmed.trim_start_matches(|Character: char| {
		Character == '|' || Character == '&' || Character.is_whitespace()
	});

	if S.is_empty() {
		return Shape::Unknown;
	}

	// Conditional types cannot be validated structurally: keep them opaque.
	if Is_Conditional(S) {
		return Shape::UnknownNamed(S.to_string());
	}

	// `=>` binds looser than `|` and `&`: a function's return type is the whole
	// remainder, including any union.
	if Has_Top_Level_Arrow(S) {
		if let Some(Function) = Try_Function(S, Depth) {
			return Function;
		}
	}

	// Top-level union.
	let Union_Parts: Vec<&str> = Split_Top_Level(S, &['|']);

	let Union_Non_Empty: Vec<&str> = Union_Parts
		.iter()
		.map(|Part| Part.trim())
		.filter(|Part| !Part.is_empty())
		.collect();

	if Union_Non_Empty.len() > 1 {
		return Flatten_Union({
			let Eliminated: Vec<Shape> = Union_Non_Empty
				.iter()
				.map(|Part| Fn(Part, Depth + 1))
				.collect();

			Eliminated
		});
	}

	if let Some(Only) = Union_Non_Empty.first() {
		if *Only != S {
			S = *Only;
		}
	}

	// Top-level intersection.
	let Intersection_Parts: Vec<&str> = Split_Top_Level(S, &['&']);

	let Intersection_Non_Empty: Vec<&str> = Intersection_Parts
		.iter()
		.map(|Part| Part.trim())
		.filter(|Part| !Part.is_empty())
		.collect();

	if Intersection_Non_Empty.len() > 1 {
		return Flatten_Intersection({
			let Eliminated: Vec<Shape> = Intersection_Non_Empty
				.iter()
				.map(|Part| Fn(Part, Depth + 1))
				.collect();

			Eliminated
		});
	}

	if let Some(Only) = Intersection_Non_Empty.first() {
		if *Only != S {
			S = *Only;
		}
	}

	// `readonly` is a modifier, not part of the structural shape.
	if let Some(Rest) = Strip_Keyword(S, "readonly") {
		if Rest.is_empty() {
			return Shape::Unknown;
		}

		return Fn(Rest, Depth + 1);
	}

	// Type operators that cannot be validated structurally stay opaque.
	for Keyword in ["keyof", "typeof", "infer", "unique"] {
		if Strip_Keyword(S, Keyword).is_some() {
			return Shape::UnknownNamed(S.to_string());
		}
	}

	// Postfix array `T[]`; the bare `[]` is the empty tuple.
	if S == "[]" {
		return Shape::Tuple(Vec::new());
	}

	if S.ends_with("[]") && S.len() > 2 {
		let Inner = S[..S.len() - 2].trim_end();

		if !Inner.is_empty() {
			return Shape::Array(Box::new(Fn(Inner, Depth + 1)));
		}
	}

	// Parenthesized type: strip only when the opening paren closes at the end.
	if S.starts_with('(') {
		if let Some(Close) = Matching_Delimiter(S, 0, '(', ')') {
			if Close + 1 == S.len() {
				return Fn(&S[1..Close], Depth + 1);
			}
		}

		return Shape::Unknown;
	}

	// Primitives and keyword literals.
	match S {
		"any" => return Shape::Any,

		"unknown" => return Shape::Unknown,

		"never" => return Shape::Never,

		"null" => return Shape::Null,

		"undefined" => return Shape::Undefined,

		"void" => return Shape::Void,

		"boolean" => return Shape::Boolean,

		"number" => return Shape::Number,

		"string" => return Shape::String,

		"true" => return Shape::LiteralBoolean(true),

		"false" => return Shape::LiteralBoolean(false),

		"Disposable" => return Shape::Disposable,

		_ => {},
	}

	// String literal type.
	if S.starts_with('"') || S.starts_with('\'') {
		return match Parse_String_Literal(S) {
			Some((Value, End)) if S[End..].trim().is_empty() => {
				Shape::LiteralString(Value)
			},

			_ => Shape::Unknown,
		};
	}

	// Template literal types are opaque when terminated.
	if S.starts_with('`') {
		return match Parse_String_Literal(S) {
			Some((_, End)) if S[End..].trim().is_empty() => {
				Shape::UnknownNamed(S.to_string())
			},

			_ => Shape::Unknown,
		};
	}

	// Numeric literal type.
	if Is_Number_Literal(S) {
		return Shape::LiteralNumber(S.to_string());
	}

	// Tuple literal.
	if S.starts_with('[') {
		return Parse_Tuple(S, Depth);
	}

	// Object literal with fields and/or index signatures.
	if S.starts_with('{') {
		return Parse_Object_Type(S, Depth);
	}

	// Generic application or named reference.
	Parse_Named(S, Depth)
}


use super::Has_Top_Level_Arrow::Fn as Has_Top_Level_Arrow;
use super::Is_Conditional::Fn as Is_Conditional;
use super::Try_Function::Fn as Try_Function;
use super::Parse_Tuple::Fn as Parse_Tuple;
use super::Parse_Object_Type::Fn as Parse_Object_Type;
use super::Parse_Named::Fn as Parse_Named;
use super::Flatten_Union::Fn as Flatten_Union;
use super::Flatten_Intersection::Fn as Flatten_Intersection;
use super::Strip_Keyword::Fn as Strip_Keyword;
use super::Strip_Comments::Fn as Strip_Comments;
use super::Split_Top_Level::Fn as Split_Top_Level;
use super::Matching_Delimiter::Fn as Matching_Delimiter;
use super::Parse_String_Literal::Fn as Parse_String_Literal;
use super::Is_Number_Literal::Fn as Is_Number_Literal;

use super::super::Shape;
use super::super::super::MAX_DEPTH;
