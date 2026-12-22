//! # Hosted::Rust::Struct: a public struct declaration
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Fields>) -> String`: `pub struct <Name> { ... }` with the
//!   fields indented one tab.
//! - `MUST` indent the field body one tab through `Indent::Fn` (mechanism:
//!   `Indent::Fn`).
//!
//! ## Limits
//!
//! - An empty field list renders an empty body line; callers pass at least one
//!   field.
//! - Does not validate the name or fields.

/// Renders a public struct declaration with its fields indented one tab.
pub fn Fn(Name:&str, Fields:&[String]) -> String {

	let Body = super::Indent::Fn(&Fields.join("\n"), 1);

	format!("pub struct {Name} {{\n{Body}\n}}")
}
