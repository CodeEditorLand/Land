//! # Hosted::TS::Invoke_Function: renders a bare function call expression Name(Args) without a semicolon
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Args>) -> String`: renders a bare function call expression
//!   `Name(Args)` without a semicolon.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a bare function call expression `Name(Args)` without a semicolon.
pub fn Fn(Name:&str, Args:&str) -> String { format!("{Name}({Args})") }
