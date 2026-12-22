//! # Hosted::TS::Return: renders return <Value>;
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: renders `return <Value>;`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `return <Value>;`.
pub fn Fn(Value:&str) -> String { format!("return {Value};") }
