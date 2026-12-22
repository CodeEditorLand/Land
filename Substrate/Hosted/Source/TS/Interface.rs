//! # Hosted::TS::Interface: renders an interface declaration with its members indented
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Members>) -> String`: renders an interface declaration with
//!   its members indented.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an interface declaration with its members indented.
pub fn Fn(Name:&str, Members:&[String]) -> String {

	let Body = super::Indent::Fn(&Members.join("\n"), 1);

	format!("interface {Name} {{\n{Body}\n}}")
}
