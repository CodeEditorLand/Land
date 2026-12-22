//! # Hosted::Rust::Value: one struct literal or pattern row
//!
//! ## Contract
//!
//! - `Fn(<Type>, <Fields>) -> String`: `Type { Name:Value, ... }` on one line
//!   (a struct literal or a pattern row).
//! - `MUST` join members with `, ` (mechanism: `Members.join(", ")`).
//!
//! ## Limits
//!
//! - Does not validate the type or member names; no escaping.

/// Renders one struct literal or pattern row on a single line.
pub fn Fn(Type:&str, Fields:&[(&str, String)]) -> String {

	let Members:Vec<String> =
		Fields.iter().map(|(Name, Value)| format!("{Name}:{Value}")).collect();

	format!("{Type} {{ {} }}", Members.join(", "))
}
