//! # Hosted::TS::Comment: renders one // comment line; an empty text renders bare //
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: renders one `//` comment line; an empty text
//!   renders bare `//`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one `//` comment line; an empty text renders bare `//`.
pub fn Fn(Text:&str) -> String {

	if Text.is_empty() { "//".to_string() } else { format!("// {Text}") }
}
