//! # Hosted::Markdown: markdown document composition
//!
//! ## Contract
//!
//! - Declares the leaves: `Row`, `Rule`, `Attributes`, `Tag`, `Heading`,
//!   `Paragraph`, `Bullet`, `CodeBlock`, `FenceBody`, `Document`, `Escape`,
//!   `EscapePipe`, `InlineCode`, `Indent`, `Comment` (`Fn`) and `Format`
//!   (`Format::Fn`, the pipe-table normaliser).
//! - Owns the `Align` enum (table column alignment) and the `Table` builder
//!   (`New`, `Align`, `Row`, `Text`).
//! - `MUST` clamp heading levels to `1..=6` and trim text (mechanism:
//!   `Heading::Fn`).
//! - `MUST` render a pipe-table row and rule without panicking on short width
//!   lists (mechanism: `unwrap_or(0)` in `Row::Fn`/`Rule::Fn`).
//!
//! ## Limits
//!
//! - Pure string builders: no Markdown parsing, escaping, or validation of
//!   inline syntax.
//!
//! Schema index: `Markdown` declares its child modules.

pub mod Attributes;

pub mod Bullet;

pub mod CodeBlock;

pub mod Comment;

pub mod Document;

pub mod Escape;

pub mod EscapePipe;

pub mod FenceBody;

pub mod Format;

pub mod Heading;

pub mod Indent;

pub mod InlineCode;

pub mod Paragraph;

pub mod Row;

pub mod Rule;

pub mod Tag;

/// One table column's alignment, as its delimiter cell states it.
#[derive(Clone, Copy)]
pub enum Align {

	/// No colon: left-aligned by default.
	Plain,

	/// A leading colon only.
	Left,

	/// A trailing colon only.
	Right,

	/// A colon at both ends.
	Center,
}

/// A compact pipe table being assembled header, separator and rows.
pub struct Table {

	Lines:Vec<String>,
}

impl Table {

	/// Starts a table with its header row.
	pub fn New(Headers:&[&str]) -> Self {
		Self { Lines:vec![format!("| {} |", Headers.join(" | "))] }
	}

	/// Adds the alignment separator row.
	pub fn Align(mut self, Aligns:&[&str]) -> Self {
		self.Lines.push(format!("|{}|", Aligns.join("|")));

		self
	}

	/// Adds one body row.
	pub fn Row(mut self, Cells:&[String]) -> Self {
		self.Lines.push(format!("| {} |", Cells.join(" | ")));

		self
	}

	/// Renders the table, every line terminated by a newline.
	pub fn Text(&self) -> String { format!("{}\n", self.Lines.join("\n")) }
}
