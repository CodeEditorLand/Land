//! # Hosted::Markdown::Table::Format::Text::Double: the double quote byte
//!
//! ## Contract
//!
//! - `Const`: the double quote byte, spelled numerically so no bare quote is
//!   written.
//!
//! ## Limits
//!
//! - A single byte constant.

/// The double quote byte, spelled numerically so no bare quote is written.
pub(in crate::Markdown::Table::Format) const Const: u8 = 0x22;
