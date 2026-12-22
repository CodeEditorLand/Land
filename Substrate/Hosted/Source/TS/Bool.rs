//! # Hosted::TS::Bool: renders a boolean literal
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: renders a boolean literal.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a boolean literal.
pub fn Fn(Value:bool) -> String {

	match Value {
		true => "true".to_string(),

		false => "false".to_string(),
	}
}
