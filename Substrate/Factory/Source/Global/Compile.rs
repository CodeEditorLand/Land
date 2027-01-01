//! # Factory::Global::Compile: compile the shared lexicon
//!
//! ## Contract
//!
//! - `Fn() -> Result<Table, String>`: compiles the compiled-in shared lexicon
//!   from its definition file through `Source::Fn`.
//! - `Source::Fn(<Source>) -> Result<Table, String>`: compiles the first `L!`
//!   block of one lexicon source through the same `Lexical` compiler.
//!
//! ## Limits
//!
//! - Uncached; `Load::Fn` owns the thread-local cache.

/// Compile the shared lexicon from its definition file.
pub fn Fn() -> Result<Table, String> {

	Source::Fn(include_str!("../Definition.rs"))
}

pub mod Source;

use Lexical::Pipeline::Table::PipelineTable as Table;
