//! # Hosted::TS::Doc: renders one single-line /**
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: renders one single-line `/** ... */` doc comment.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one single-line `/** ... */` doc comment.
pub fn Fn(Text:&str) -> String { format!("/** {Text} */") }
