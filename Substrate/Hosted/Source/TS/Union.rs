//! # Hosted::TS::Union: renders a union type from its already-rendered members
//!
//! ## Contract
//!
//! - `Fn(<Values>) -> String`: renders a union type from its already-rendered
//!   members.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a union type from its already-rendered members.
pub fn Fn(Values:&[String]) -> String { Values.join(" | ") }
