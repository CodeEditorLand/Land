//! # Factory::Local::Compile: compile a crate's local lexemes
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> Result<Vec<Table>, String>`: every local `L!` block in
//!   one source file, compiled in source order.
//!
//! ## Limits
//!
//! - Only local blocks; the shared lexicon is `Global`.

/// Every local `L!` block in one source file, compiled in source order.
pub fn Fn(Source:&str) -> Result<Vec<Table>, String> {

	let All = Lexical::Pipeline::Compile::All::Fn(Source)?;

	Ok(All.into_iter().filter(|Each| Each.Body.Local).collect())
}

use Lexical::Pipeline::Table::PipelineTable as Table;
