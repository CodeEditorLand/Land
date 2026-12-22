//! # Hosted::TS::ExportDefault: renders export default <Value>;
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: renders `export default <Value>;`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `export default <Value>;`.
pub fn Fn(Value:&str) -> String { format!("export default {Value};") }
