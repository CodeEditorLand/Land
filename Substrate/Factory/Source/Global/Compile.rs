//! # Factory::Global::Compile: compile the shared lexicon
//!
//! ## Contract
//!
//! - `Fn() -> Result<Table, String>`: compiles the shared lexicon from its
//!   definition file.
//!
//! ## Limits
//!
//! - Uncached; `Load::Fn` owns the thread-local cache.

use Lexical::Pipeline::Table::Struct as Table;

/// Compile the shared lexicon from its definition file.
pub fn Fn() -> Result<Table, String> {
	Lexical::Pipeline::Compile::Fn::Fn(include_str!("../Definition.rs"))
}
