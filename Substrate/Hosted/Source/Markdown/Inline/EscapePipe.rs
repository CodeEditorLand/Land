//! # Hosted::Markdown::Inline::EscapePipe: pipe escaping for a table cell
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: escapes only `|` for a Markdown table cell.
//! - `MUST` replace every `|` with `\|` (mechanism: `replace`).
//!
//! ## Limits
//!
//! - Does not escape any other character.

/// Escapes only `|` for a Markdown table cell.
pub fn Fn(Text: &str) -> String { Text.replace('|', "\\|") }
