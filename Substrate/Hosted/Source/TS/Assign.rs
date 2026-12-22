//! # Hosted::TS::Assign: renders <Target> = <Value>;
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Value>) -> String`: renders `<Target> = <Value>;`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `<Target> = <Value>;`.
pub fn Fn(Target:&str, Value:&str) -> String { format!("{Target} = {Value};") }
