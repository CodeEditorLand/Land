//! # Hosted::TS::Generic: renders a generic type reference Name<arg, arg>
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Args>) -> String`: renders a generic type reference
//!   `Name<arg, arg>`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a generic type reference `Name<arg, arg>`.
pub fn Fn(Name:&str, Args:&[String]) -> String {

	format!("{Name}<{}>", Args.join(", "))
}
