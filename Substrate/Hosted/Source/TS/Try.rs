//! # Hosted::TS::Try: renders try <Body> catch <Catch>
//!
//! ## Contract
//!
//! - `Fn(<Body>, <Catch>) -> String`: renders `try <Body> catch <Catch>`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `try <Body> catch <Catch>`.
pub fn Fn(Body:&str, Catch:&str) -> String {

	format!("try {Body} catch {Catch}")
}
