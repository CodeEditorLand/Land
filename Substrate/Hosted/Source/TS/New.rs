//! # Hosted::TS::New: renders a constructor expression new <Name>(<Args>)
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Args>) -> String`: renders a constructor expression `new
//!   <Name>(<Args>)`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a constructor expression `new <Name>(<Args>)`.
pub fn Fn(Name:&str, Args:&str) -> String { format!("new {Name}({Args})") }
