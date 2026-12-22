//! # Hosted::TS::Args: renders an argument list by joining arguments with ,
//!
//! ## Contract
//!
//! - `Fn(<Items>) -> String`: renders an argument list by joining arguments
//!   with `, `.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an argument list by joining arguments with `, `.
pub fn Fn(Items:&[String]) -> String { Items.join(", ") }
