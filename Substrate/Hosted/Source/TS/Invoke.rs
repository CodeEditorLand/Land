//! # Hosted::TS::Invoke: renders <Target>.<Name>(<Args>) without a trailing semicolon
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Name>, <Args>) -> String`: renders
//!   `<Target>.<Name>(<Args>)` without a trailing semicolon.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `<Target>.<Name>(<Args>)` without a trailing semicolon.
pub fn Fn(Target:&str, Name:&str, Args:&str) -> String {

	format!("{Target}.{Name}({Args})")
}
