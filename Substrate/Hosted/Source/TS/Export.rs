//! # Hosted::TS::Export: renders export <Declaration>
//!
//! ## Contract
//!
//! - `Fn(<Declaration>) -> String`: renders `export <Declaration>`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `export <Declaration>`.
pub fn Fn(Declaration:&str) -> String { format!("export {Declaration}") }
