//! # Hosted::Markdown::Table::Format::Text::Single: the single quote byte
//!
//! ## Contract
//!
//! - `Const`: the single quote byte, spelled numerically so no bare quote is
//!   written.
//!
//! ## Limits
//!
//! - A single byte constant.

/// The single quote byte, spelled numerically so no bare quote is written.
pub(in crate::Markdown::Table::Format) const Const: u8 = 0x27;
