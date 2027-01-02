//! # Reactor::Codec::Shape::Parse::Parse_Number_Literal: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse_Number_Literal` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Parse one numeric literal type text into its numeric value.
pub fn Fn(Text: &str) -> Option<f64> {
	let Text = Text.trim();

	if Text.is_empty() {
		return None;
	}

	let (Sign, Body) = match Text.as_bytes()[0] {
		b'-' => (-1.0f64, &Text[1..]),

		b'+' => (1.0f64, &Text[1..]),

		_ => (1.0f64, Text),
	};

	if Body.is_empty() {
		return None;
	}

	if let Some(Digits) =
		Body.strip_prefix("0x").or_else(|| Body.strip_prefix("0X"))
	{
		return Parse_Radix_Literal(Sign, Digits, 16);
	}

	if let Some(Digits) =
		Body.strip_prefix("0b").or_else(|| Body.strip_prefix("0B"))
	{
		return Parse_Radix_Literal(Sign, Digits, 2);
	}

	if let Some(Digits) =
		Body.strip_prefix("0o").or_else(|| Body.strip_prefix("0O"))
	{
		return Parse_Radix_Literal(Sign, Digits, 8);
	}

	if !Underscores_Between(Body, |Byte| Byte.is_ascii_digit()) {
		return None;
	}

	let Clean: String =
		Body.chars().filter(|Character| *Character != '_').collect();

	if !Is_Decimal_Literal(&Clean) {
		return None;
	}

	Clean.parse::<f64>().ok().map(|Value| Sign * Value)
}


use super::Parse_Radix_Literal::Fn as Parse_Radix_Literal;
use super::Underscores_Between::Fn as Underscores_Between;
use super::Is_Decimal_Literal::Fn as Is_Decimal_Literal;
