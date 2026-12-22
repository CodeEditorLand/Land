//! # Hosted::TS::Param: renders one parameter declaration Name: Type
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Type>) -> String`: renders one parameter declaration `Name:
//!   Type`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one parameter declaration `Name: Type`.
pub fn Fn(Name:&str, Type:&str) -> String { format!("{Name}: {Type}") }
