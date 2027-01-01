//! # Hosted::Markdown::Table::Format: normalise the tables of one Markdown text
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> String`: rewrite every pipe table to its column widths
//!   with the delimiter row rebuilt, and every `<table>` block one element per
//!   line; text without a table comes back unchanged.
//! - `MUST` pad every cell to the widest cell in its column, never narrower
//!   than three dashes, and keep the author's alignment colons (mechanism:
//!   `Pipe::Reflow::Fn`, `Pipe::Ruler::Fn`).
//! - `MUST` treat a bar behind a backslash or inside a code span as part of the
//!   cell (mechanism: `Pipe::Cells::Fn`).
//! - `MUST` leave a ragged row (cell count differs from the header) as authored
//!   (mechanism: `Row.len() != Marker.len()`).
//! - `MUST` keep every character reference as written and emit only the em quad
//!   as `&#x2001;` (mechanism: `Text::Emit::Fn`).
//!
//! ## Limits
//!
//! - Does not touch prose outside a table.
//! - Does not reflow a `<table>` block with no closing `</table>`; the scan
//!   stops at the end of the text.
//! - Does not read or write files; the emitter writes the result.
//!
//! Because: a generator that emits Markdown tables calls this after rendering,
//! so its output is aligned by construction and the formatter never has to
//! rewrite the same file again on the next run.
//!
//! Schema index: `Format` declares the categories `Markup`, `Parse`, `Pipe`
//! and `Text`, the entry `Table`, and `Fn` below.

mod Markup;

mod Parse;

mod Pipe;

mod Text;

mod Table;

/// Normalise every table of one Markdown text.
pub fn Fn(Text: &str) -> String { Table::Fn(Text) }
