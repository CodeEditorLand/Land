//! # Hosted::Test::Behavior::Markdown: Markdown edge-case regressions
//!
//! ## Contract
//!
//! - `Format_Closes_Whitespace_Only_Child`: `Markdown::Table::Format::Fn` MUST
//!   close an element whose only child is whitespace-only text.
//! - `Row_And_Rule_Tolerate_Short_Widths`: `Markdown::Table::Row` and
//!   `Markdown::Table::Rule` MUST not panic when fewer widths than
//!   cells/alignments are supplied.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Markdown/Format_Closes_Whitespace_Only_Child.rs"]
pub mod Format_Closes_Whitespace_Only_Child;

#[path = "Markdown/Row_And_Rule_Tolerate_Short_Widths.rs"]
pub mod Row_And_Rule_Tolerate_Short_Widths;
