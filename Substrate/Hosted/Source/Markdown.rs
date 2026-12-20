//! # Hosted::Markdown: markdown document composition
//!
//! ## Contract
//!
//! - `Heading(<Level>, <Text>) -> String`: renders `#`-prefixed, clamping
//!   `<Level>` to `1..=6` and trimming `<Text>`.
//! - `Paragraph(<Text>) -> String`: returns `<Text>` with surrounding
//!   whitespace trimmed.
//! - `Bullet(<Items>) -> String`: one `- ` item per entry, trimmed, joined by
//!   newlines.
//! - `CodeBlock(<Language>, <Code>) -> String`: a fenced block with trailing
//!   newlines in `<Code>` trimmed.
//! - `Fence_Body(<Text>) -> String`: strips a leading fenced code block opening
//!   line and trailing closing fence from a `.md` asset, preserving one
//!   trailing newline; unfenced text is returned trimmed with one newline.
//! - `Document(<Blocks>) -> String`: trims blocks, drops empty ones, joins with
//!   blank lines and ends with one newline; empty input yields `""`.
//!
//! - `Row(<Cells>, <Widths>) -> String`: one pipe-table row, every cell padded
//!   to its column width.
//! - `Rule(<Aligns>, <Widths>) -> String`: one pipe-table delimiter row at each
//!   column's width.
//! - `Attributes(<Attrs>) -> String`: every attribute as ` key="value"`.
//! - `Tag(<Name>, <Attrs>, <SelfClosing>) -> String`: one opening tag, or a
//!   self-closing tag when `<SelfClosing>` is set.
//! - `Escape(<Text>) -> String`: escapes Markdown inline punctuation (`|`, `\`,
//!   `*`, `` ` ``, `~`) for prose.
//! - `Escape_Pipe(<Text>) -> String`: escapes only `|` for a table cell.
//! - `Inline_Code(<Text>) -> String`: wraps text in a backtick delimiter longer
//!   than any run inside it.
//! - `Indent(<Depth>) -> String`: renders `Depth * 4` non-breaking spaces.
//! - `Comment(<Text>) -> String`: renders an HTML comment block.
//! - `Table::New(<Headers>)` / `Align(<Aligns>)` / `Row(<Cells>)` / `Text()`:
//!   assembles a compact pipe table.
//! - `Format::Fn(<Text>) -> String`: normalises every pipe table and `<table>`
//!   block of one Markdown text (owned by the `Format` child).
//! - `Emit::Fn(<At>, <Text>) -> Result<bool, String>`: formats then writes when
//!   the bytes changed (owned by the `Emit` child).
//!
//! ## Limits
//!
//! - Pure string builders: no Markdown parsing, escaping, or validation of
//!   inline syntax.

pub mod Emit;

pub mod Format;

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

/// Renders one pipe-table row with every cell padded to its width.
pub fn Row(Cells:&[String], Widths:&[usize]) -> String {
	let mut Parts:Vec<String> = vec![String::from("|")];

	for (Index, Cell) in Cells.iter().enumerate() {
		let Fill = Widths[Index].saturating_sub(Cell.chars().count());

		Parts.push(format!(" {Cell}{} |", " ".repeat(Fill)));
	}

	Parts.join("")
}

/// Renders one pipe-table delimiter row at each column's width.
pub fn Rule(Aligns:&[Align], Widths:&[usize]) -> String {
	let mut Parts:Vec<String> = vec![String::from("|")];

	for (Index, Each) in Aligns.iter().enumerate() {
		let Wide = Widths[Index].max(3);

		let Dashes = match Each {
			Align::Plain => "-".repeat(Wide),

			Align::Left => format!(":{}", "-".repeat(Wide - 1)),

			Align::Right => format!("{}:", "-".repeat(Wide - 1)),

			Align::Center => format!(":{}:", "-".repeat(Wide - 2)),
		};

		Parts.push(format!(" {Dashes} |"));
	}

	Parts.join("")
}

/// Renders one element's attributes, every value quoted, in source order.
pub fn Attributes(Attrs:&[(String, String)]) -> String {
	let Parts:Vec<String> = Attrs
		.iter()
		.map(|(Key, Value)| format!(" {Key}=\"{Value}\""))
		.collect();

	Parts.join("")
}

/// Renders one opening tag or self-closing tag.
pub fn Tag(Name:&str, Attrs:&[(String, String)], SelfClosing:bool) -> String {
	match SelfClosing {
		true => format!("<{Name}{} />", Attributes(Attrs)),

		false => format!("<{Name}{}>", Attributes(Attrs)),
	}
}

/// Renders a `#`-prefixed heading, clamping the level to 1..=6.
pub fn Heading(Level:usize, Text:&str) -> String {
	let Level = Level.clamp(1, 6);

	format!("{} {}", "#".repeat(Level), Text.trim())
}

/// Renders a paragraph with surrounding whitespace trimmed.
pub fn Paragraph(Text:&str) -> String { Text.trim().to_string() }

/// Renders a bullet list with one `- ` item per entry.
pub fn Bullet(Items:&[&str]) -> String {
	Items
		.iter()
		.map(|Item| format!("- {}", Item.trim()))
		.collect::<Vec<_>>()
		.join("\n")
}

/// Renders a fenced code block; trailing newlines in `Code` are trimmed.
pub fn CodeBlock(Language:&str, Code:&str) -> String {
	let Body = Code.trim_end_matches('\n');

	format!("```{Language}\n{Body}\n```")
}

/// Strips a leading fenced code block opening line and trailing closing fence,
/// preserving one trailing newline; unfenced text is trimmed with one newline.
pub fn Fence_Body(Text:&str) -> String {
	let Trimmed = Text.trim_start_matches('\n');

	let Body = match Trimmed.strip_prefix("```") {
		Some(Rest) => Rest.split_once('\n').map(|(_, Body)| Body).unwrap_or(""),

		None => Trimmed,
	};

	let Body = Body.trim_end();

	let Body = Body.strip_suffix("```").unwrap_or(Body).trim_end();

	if Body.is_empty() {
		return String::new();
	}

	format!("{Body}\n")
}

/// Joins blocks with blank lines and ends the document with one newline.
pub fn Document(Blocks:&[String]) -> String {
	let Blocks:Vec<&str> = Blocks
		.iter()
		.map(|Block| Block.trim())
		.filter(|Block| !Block.is_empty())
		.collect();

	if Blocks.is_empty() {
		return String::new();
	}

	format!("{}\n", Blocks.join("\n\n"))
}

/// Escapes Markdown inline punctuation for a prose cell.
pub fn Escape(Text:&str) -> String {
	Text.chars()
		.flat_map(|Each| {
			match Each {
				'|' => vec!['\\', '|'],

				'\\' => vec!['\\', '\\'],

				'*' | '`' | '~' => vec!['\\', Each],

				Other => vec![Other],
			}
		})
		.collect()
}

/// Escapes only `|` for a Markdown table cell.
pub fn Escape_Pipe(Text:&str) -> String { Text.replace('|', "\\|") }

/// Wraps text in a backtick delimiter longer than any backtick run inside it.
pub fn Inline_Code(Text:&str) -> String {
	let mut Longest = 0usize;

	let mut Run = 0usize;

	for Each in Text.chars() {
		if Each == '`' {
			Run += 1;

			Longest = Longest.max(Run);
		} else {
			Run = 0;
		}
	}

	let Delimiter = "`".repeat(Longest + 1);

	let Pad = match Text.starts_with('`') || Text.ends_with('`') {
		true => " ",

		false => "",
	};

	[Delimiter.as_str(), Pad, Text, Pad, Delimiter.as_str()].concat()
}

/// Renders `Depth * 4` non-breaking spaces for GitHub-safe indentation.
pub fn Indent(Depth:usize) -> String { "&nbsp;".repeat(Depth * 4) }

/// Renders an HTML comment block.
pub fn Comment(Text:&str) -> String { format!("<!-- {} -->", Text.trim()) }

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
