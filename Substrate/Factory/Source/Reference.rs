//! # Factory::Reference: the shared lexicon's derived how-to
//!
//! ## Contract
//!
//! - `Fn` MUST render the reference table (ID, lexeme, parameters, composition,
//!   one example call per shape) from the compiled shared table.
//! - A definition that does not compile MUST return `Err(String)`.
//!
//! ## Limits
//!
//! - The how-to is derived from the same table that expands calls; no
//!   hand-written list.
//! - No static reference table.

/// The shared lexicon's reference table, derived from the compiled rows.
pub fn Fn() -> Result<String, String> {

	crate::Global::Load::Fn().map(|Table| Reference_Table(&Table))
}

use Lexical::Pipeline::Table::Reference::Fn as Reference_Table;
