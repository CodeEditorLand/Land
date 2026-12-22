//! # Hosted::TS::Declare: renders declare <Keyword> <Body>;
//!
//! ## Contract
//!
//! - `Fn(<Keyword>, <Body>) -> String`: renders `declare <Keyword> <Body>;`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `declare <Keyword> <Body>;`.
pub fn Fn(Keyword:&str, Body:&str) -> String {

	format!("declare {Keyword} {Body};")
}
