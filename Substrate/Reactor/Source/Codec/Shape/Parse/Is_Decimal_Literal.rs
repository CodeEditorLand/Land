//! # Reactor::Codec::Shape::Parse::Is_Decimal_Literal: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Is_Decimal_Literal` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Whether `S` is exactly a decimal numeric literal without separators.
pub(super) fn Fn(S: &str) -> bool {
	let Bytes = S.as_bytes();

	if Bytes.is_empty() {
		return false;
	}

	let mut Index = 0usize;

	if Bytes[Index] == b'-' || Bytes[Index] == b'+' {
		Index += 1;
	}

	let Integer_Start = Index;

	while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
		Index += 1;
	}

	if Index == Integer_Start {
		return false;
	}

	if Index < Bytes.len() && Bytes[Index] == b'.' {
		Index += 1;

		let Fraction_Start = Index;

		while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
			Index += 1;
		}

		if Index == Fraction_Start {
			return false;
		}
	}

	if Index < Bytes.len() && (Bytes[Index] == b'e' || Bytes[Index] == b'E') {
		Index += 1;

		if Index < Bytes.len() && (Bytes[Index] == b'+' || Bytes[Index] == b'-')
		{
			Index += 1;
		}

		let Exponent_Start = Index;

		while Index < Bytes.len() && Bytes[Index].is_ascii_digit() {
			Index += 1;
		}

		if Index == Exponent_Start {
			return false;
		}
	}

	Index == Bytes.len()
}
