//! # Hosted::TS::Method: renders a method signature; with a rendered Body block it becomes a method implementation, otherwise the signature ends with ;
//!
//! ## Contract
//!
//! - `Fn(<Signature>, <Body>) -> String`: renders a method signature; with a
//!   rendered `Body` block it becomes a method implementation, otherwise the
//!   signature ends with `;`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a method signature; with a rendered `Body` block it becomes a
/// method implementation, otherwise the signature ends with `;`.
pub fn Fn(Signature:&str, Body:Option<&str>) -> String {

	match Body {
		Some(Body) => format!("{Signature} {Body}"),

		None => format!("{Signature};"),
	}
}
