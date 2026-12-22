//! # Hosted::TS::TypeAlias_Lines: renders a multi-line union alias with one | <Value> line per member
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Values>) -> String`: renders a multi-line union alias with
//!   one `| <Value>` line per member.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a multi-line union alias with one `| <Value>` line per member.
pub fn Fn(Name:&str, Values:&[String]) -> String {

	format!("type {Name} = {};", super::Union_Lines::Fn(Values))
}
