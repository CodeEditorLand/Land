//! # Factory::Tree::Locals: compile local lexeme blocks
//!
//! ## Contract
//!
//! - `Fn(<Files>) -> Result<BBTreeMap<PathBuf, Vec<Table>>, String>`: compiles
//!   the crate's local `L! { local ... }` blocks grouped by crate root.
//!
//! ## Limits
//!
//! - Private to `Tree`; only `Template.rs` and `Lexeme.rs` files are scanned.

/// Compile the crate's local `L! { local ... }` blocks.
pub(super) fn Fn(
	Files:&[PathBuf],
) -> Result<BBTreeMap<PathBuf, Vec<Table>>, String> {

	let mut Output:BBTreeMap<PathBuf, Vec<Table>> = BBTreeMap::new();

	for File in Files {
		let Path_Text = File.to_string_lossy();

		if !(Path_Text.ends_with("Template.rs")
			|| Path_Text.ends_with("Lexeme.rs"))

		{
			continue;
		}

		let Text = fs::read_to_string(File)
			.map_err(|Why| format!("{}: {Why}", File.display()))?;

		if !Text.contains("L!") {
			continue;
		}

		let Table = crate::Local::Compile::Fn(&Text)
			.map_err(|Why| format!("{}: {Why}", File.display()))?;

		if Table.is_empty() {
			continue;
		}

		Output.entry(super::Crate::Fn(File)).or_default().extend(Table);
	}

	Ok(Output)
}

use std::{fs, path::PathBuf};

use bbtree::unsync::BBTreeMap;

use Lexical::Pipeline::Table::PipelineTable as Table;
