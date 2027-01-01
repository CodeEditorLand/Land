//! # Hosted::Text::Join: join text parts with one separator
//!
//! ## Contract
//!
//! - `Fn(<Parts>, <Separator>) -> String`: joins parts with one separator.
//! - `MUST` insert the separator between parts only (mechanism: `join`).
//!
//! ## Limits
//!
//! - Does not trim or escape the parts; an empty separator concatenates.

/// Joins text parts with one separator.
pub fn Fn(Parts: &[String], Separator: &str) -> String { Parts.join(Separator) }
