//! # Hosted::TS::Unary: renders a unary expression, separating alphabetic operators from their operand with a space and punctuation operators without one
//!
//! ## Contract
//!
//! - `Fn(<Operator>, <Value>) -> String`: renders a unary expression,
//!   separating alphabetic operators from their operand with a space and
//!   punctuation operators without one.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a unary expression, separating alphabetic operators from their
/// operand with a space and punctuation operators without one.
pub fn Fn(Operator:&str, Value:&str) -> String {

	let Space = match Operator.chars().last() {
		Some(Each) if Each.is_alphabetic() => " ",

		_ => "",
	};

	format!("{Operator}{Space}{Value}")
}
