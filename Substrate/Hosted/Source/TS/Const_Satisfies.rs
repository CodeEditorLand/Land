//! # Hosted::TS::Const_Satisfies: renders Value as const satisfies Type
//!
//! ## Contract
//!
//! - `Fn(<Value>, <Type>) -> String`: renders `Value as const satisfies Type`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `Value as const satisfies Type`.
pub fn Fn(Value:&str, Type:&str) -> String {

	format!("{Value} as const satisfies {Type}")
}
