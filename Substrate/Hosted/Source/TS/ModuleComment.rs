//! # Hosted::TS::ModuleComment: renders one //! module comment line
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: renders one `//!` module comment line.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one `//!` module comment line.
pub fn Fn(Text:&str) -> String {

	if Text.is_empty() { "//!".to_string() } else { format!("//! {Text}") }
}
