//! # Hosted::Rust::Field: one public struct field
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Type>) -> String`: `pub <Name>:<Type>,`.
//! - `MUST` emit the trailing comma (mechanism: the `format!` template).
//!
//! ## Limits
//!
//! - Does not validate the name or type; no escaping.

/// Renders one public struct field.
pub fn Fn(Name:&str, Type:&str) -> String { format!("pub {Name}:{Type},") }
