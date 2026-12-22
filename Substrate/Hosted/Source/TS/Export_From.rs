//! # Hosted::TS::Export_From: renders a module re-export export * from "<Source>";
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> String`: renders a module re-export `export * from
//!   "<Source>";`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a module re-export `export * from "<Source>";`.
pub fn Fn(Source:&str) -> String {

	format!("export * from {};", super::Quote::Fn(Source))
}
