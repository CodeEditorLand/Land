//! # Hosted::TS::Ternary: renders a conditional expression Condition ? Then : Else
//!
//! ## Contract
//!
//! - `Fn(<Condition>, <Then>, <Else>) -> String`: renders a conditional
//!   expression `Condition ? Then : Else`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a conditional expression `Condition ? Then : Else`.
pub fn Fn(Condition:&str, Then:&str, Else:&str) -> String {

	format!("{Condition} ? {Then} : {Else}")
}
