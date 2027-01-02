//! # Reactor::Codec::Shape::Parse::Parse_Radix_Literal: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Parse_Radix_Literal` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Parse the digits of a `0x`/`0b`/`0o` literal into a floating value.
pub(super) fn Fn(Sign: f64, Digits: &str, Radix: u32) -> Option<f64> {
	if Digits.is_empty() {
		return None;
	}

	if !Underscores_Between(Digits, |Byte| char::from(Byte).is_digit(Radix)) {
		return None;
	}

	let mut Value = 0.0f64;

	let mut Any = false;

	for Character in Digits.chars() {
		if Character == '_' {
			continue;
		}

		let Digit = Character.to_digit(Radix)?;

		Value = Value * f64::from(Radix) + f64::from(Digit);

		Any = true;
	}

	if !Any {
		return None;
	}

	Some(Sign * Value)
}


use super::Underscores_Between::Fn as Underscores_Between;
