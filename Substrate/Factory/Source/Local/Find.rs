//! # Factory::Local::Find: find a named local lexicon
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Name>) -> Result<Table, String>`: finds and compiles a named
//!   local lexicon under one crate root.
//! - Candidate files are checked in convention order:
//!   `Configuration/Source/Template.rs`, `Source/Template.rs`,
//!   `Configuration/Source/Lexeme.rs`, `Source/Lexeme.rs`.
//!
//! ## Limits
//!
//! - A missing block is refused naming every candidate path.

/// Find and compile a named local lexicon under one crate root.
///
/// Candidate files are checked in convention order:
/// `Configuration/Source/Template.rs`, `Source/Template.rs`,
/// `Configuration/Source/Lexeme.rs`, `Source/Lexeme.rs`.
pub fn Fn(Root:&Path, Name:&str) -> Result<Table, String> {

	let mut Seen:Vec<String> = Vec::new();

	for Relative in [
		"Configuration/Source/Template.rs",

		"Source/Template.rs",

		"Configuration/Source/Lexeme.rs",

		"Source/Lexeme.rs",
	] {
		let At = Root.join(Relative);

		if !At.is_file() {
			continue;
		}

		Seen.push(Relative.to_string());

		let Source = std::fs::read_to_string(&At)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		let Table = super::Compile::Fn(&Source)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		for One in Table {
			let Matches = match One.Body.Name.as_deref() {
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

use std::path::Path;

use Lexical::Pipeline::Table::PipelineTable as Table;
