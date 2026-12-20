//! # Factory::Local: a crate's local lexemes
//!
//! ## Contract
//!
//! - One scan of a crate's authored files MUST read its `L! { local ... }`
//!   blocks and compile each into a `Lexical::Table` by macro name.
//! - A malformed block MUST be returned with the compiler's message; a file
//!   with no local block MUST yield an empty list, not an error.
//!
//! ## Limits
//!
//! - Local lexemes live beside their owning crate; no hand list.
//! - The language kernel names no crate or domain concept.

use std::path::Path;

use Lexical::Table::Table;

/// Every local `L!` block in one source file, compiled in source order.
pub fn Fn(Source:&str) -> Result<Vec<Table>, String> {

	let All = Lexical::Compile::All(Source)?;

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

		let Table =
			Fn(&Source).map_err(|Why| format!("{}: {Why}", At.display()))?;

		for One in Table {
			let Matches = match One.Name.as_deref() {
				Some(Each) => Each == Name,

				None => Name == "T",
			};

			if Matches {
				return Ok(One);
			}
		}
	}

	Err(format!(
		"Factory::Local found no local `L! {{ local {Name} ... }}` block \
		 (looked in: {})",
		match Seen.is_empty() {
			true => String::from("none present"),

			false => Seen.join(", "),
		}
	))
}
