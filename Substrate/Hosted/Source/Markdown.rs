//! # Hosted::Markdown: markdown document composition
//!
//! ## Contract
//!
//! - Declares the categories: `Block` (leaves `Heading`, `Paragraph`, `Bullet`,
//!   `CodeBlock`, `FenceBody`, `Document`, `Comment`), `Inline` (leaves
//!   `Attributes`, `Tag`, `Escape`, `EscapePipe`, `InlineCode`, `Indent`) and
//!   `Table` (leaves `Align`, `Row`, `Rule`, `Format` and the `Table` builder).
//! - Owns `Align` (`Markdown::Table::Align::TableAlign`, table column alignment) and
//!   `Table` (`Markdown::Table::Table::TableTableRow`, the builder with `New`,
//!   `Align`, `Row`, `Text`).
//! - `MUST` clamp heading levels to `1..=6` and trim text (mechanism:
//!   `Block::Heading::Fn`).
//! - `MUST` render a pipe-table row and rule without panicking on short width
//!   lists (mechanism: `unwrap_or(0)` in `Table::Row::Fn`/`Table::Rule::Fn`).
//!
//! ## Limits
//!
//! - Pure string builders: no Markdown parsing, escaping, or validation of
//!   inline syntax.
//!
//! Schema index: `Markdown` declares its child categories.

pub mod Block;

pub mod Inline;

pub mod Table;
