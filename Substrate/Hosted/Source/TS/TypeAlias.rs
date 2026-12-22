//! # Hosted::TS::TypeAlias: renders type <Name> = <Value>;
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Value>) -> String`: renders `type <Name> = <Value>;`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `type <Name> = <Value>;`.
pub fn Fn(Name:&str, Value:&str) -> String { format!("type {Name} = {Value};") }
