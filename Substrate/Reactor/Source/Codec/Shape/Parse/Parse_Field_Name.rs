//! # Reactor::Codec::Shape::Parse::Parse_Field_Name: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse_Field_Name` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Parse a field name (identifier or quoted string) and return the remaining
/// text after it.
pub(super) fn Fn(Member: &str) -> Option<(String, &str)> {
	if Member.starts_with('"') || Member.starts_with('\'') {
		let (Name, End) = Parse_String_Literal(Member)?;

		return Some((Name, &Member[End..]));
	}

	// Numeric property names (`0`, `1.5`, `0x10`).
	if Member
		.as_bytes()
		.first()
		.is_some_and(|Byte| Byte.is_ascii_digit() || *Byte == b'-')
	{
		let mut End = 0usize;

		for (Index, Character) in Member.char_indices() {
			if !(Character.is_ascii_alphanumeric()
				|| matches!(Character, '_' | '.' | '+' | '-'))
			{
				break;
			}

			End = Index + Character.len_utf8();
		}

		if End > 0 {
			let Name = &Member[..End];

			if Parse_Number_Literal(Name).is_some() {
				return Some((Name.to_string(), &Member[End..]));
			}
		}

		return None;
	}

	let mut End = 0usize;

	for (Index, Character) in Member.char_indices() {
		if Index == 0 {
			if !Is_Ident_Start(Character) {
				return None;
			}
		} else if !Is_Ident_Continue(Character) {
			break;
		}

		End = Index + Character.len_utf8();
	}

	if End == 0 {
		return None;
	}

	Some((Member[..End].to_string(), &Member[End..]))
}


use super::Parse_String_Literal::Fn as Parse_String_Literal;
use super::Parse_Number_Literal::Fn as Parse_Number_Literal;
use super::Is_Ident_Start::Fn as Is_Ident_Start;
use super::Is_Ident_Continue::Fn as Is_Ident_Continue;
