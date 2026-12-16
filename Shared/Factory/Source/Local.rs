//! # Factory::Local: an Element's local lexemes
//!
//! ## What this is
//!
//! Reads the `L! { local V ... }` / `L! { local M ... }` blocks out of an
//! Element's authored source and compiles each into a `Lexicon::Table`.
//!
//! ## Why it exists
//!
//! Local lexemes live beside the Element that owns them; the expander needs
//! their tables by macro name without a hand list. One scan of the Element's
//! authored files is enough.
//!
//! ## What it refuses
//!
//! - A malformed block: returned with the compiler's message.
//! - A file with no local block: an empty list, not an error.

use Lexicon::Table::Table;

/// Every local `L!` block in one source file, compiled in source order.
pub fn Fn(Source:&str) -> Result<Vec<Table>, String> {
	let All = Lexicon::Compile::All(Source)?;

	Ok(All.into_iter().filter(|Each| Each.Local).collect())
}
