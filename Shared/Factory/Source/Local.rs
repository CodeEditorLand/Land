//! # Factory::Local: a crate's local lexemes
//!
//! ## What this is
//!
//! Reads the `L! { local ... }` blocks out of a crate's authored source and
//! compiles each into a `Lexicon::Table`.
//!
//! ## Why it exists
//!
//! Local lexemes live beside the crate that owns them; the expander needs
//! their tables by macro name without a hand list. One scan of the crate's
//! authored files is enough. The language kernel itself names no crate and no
//! domain concept.
//!
//! ## What it refuses
//!
//! - A malformed block: returned with the compiler's message.
//! - A file with no local block: an empty list, not an error.

use std::path::Path;

use Lexicon::Table::Table;

/// Every local `L!` block in one source file, compiled in source order.
pub fn Fn(Source:&str) -> Result<Vec<Table>, String> {

	let All = Lexicon::Compile::All(Source)?;

	Ok(All.into_iter().filter(|Each| Each.Local).collect())
}

/// Find and compile a named local lexicon under one crate root.
///
/// Candidate files are checked in convention order:
/// `Configuration/Source/Template.rs`, `Source/Template.rs`,
/// `Configuration/Source/Lexeme.rs`, `Source/Lexeme.rs`.
pub fn Find(Root:&Path, Name:&str) -> Result<Table, String> {

	let Candidates = [
		"Configuration/Source/Template.rs",

		"Source/Template.rs",

		"Configuration/Source/Lexeme.rs",

		"Source/Lexeme.rs",
	];

	let mut Seen:Vec<String> = Vec::new();

	for Relative in Candidates {
		let At = Root.join(Relative);

		if !At.is_file() {
			continue;
		}

		Seen.push(Relative.to_string());

		let Source = std::fs::read_to_string(&At)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		let Tables = Fn(&Source)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		for Table in Tables {
			let Matches = match Table.Name.as_deref() {
				Some(Each) => Each == Name,

				None => Name == "T",
			};

			if Matches {
				return Ok(Table);
			}
		}
	}

	Err(format!(
		"Factory::Local found no local `L! {{ local {Name} ... }}` block (looked in: {})",

		match Seen.is_empty() {
			true => String::from("none present"),

			false => Seen.join(", "),
		}
	))
}
