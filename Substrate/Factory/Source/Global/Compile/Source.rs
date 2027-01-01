//! # Factory::Global::Compile::Source: compile one shared lexicon source
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> Result<Table, String>`: compiles the first `L!` block of
//!   the given source through the canonical `Lexical::Pipeline::Compile`
//!   compiler and returns the typed lexicon table.
//! - `Compile::Fn` uses this same entry point over the compiled-in
//!   `Definition.rs`, so an on-disk parity check and the compiled table share
//!   one grammar and one row shape.
//!
//! ## Limits
//!
//! - Pure compile; no caching, no I/O.

/// Compile one shared lexicon source's first `L!` block.
pub fn Fn(Source:&str) -> Result<Table, String> {

	Lexical::Pipeline::Compile::Fn::Fn(Source)
}

use Lexical::Pipeline::Table::PipelineTable as Table;
