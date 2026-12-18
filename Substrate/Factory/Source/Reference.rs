//! # Factory::Reference: the shared lexicon's derived how-to
//!
//! ## What this is
//!
//! Renders the reference table (ID, lexeme, parameters, composition and one
//! example call per shape) from the compiled shared table.
//!
//! ## Why it exists
//!
//! The how-to is derived from the same table that expands calls; there is no
//! hand-written list beside the lexicon.
//!
//! ## What it refuses
//!
//! A definition that does not compile is returned as `Err(String)`.

/// The shared lexicon's reference table, derived from the compiled rows.
pub fn Fn() -> Result<String, String> {
	crate::Global::Fn().map(|Table| Table.Reference())
}
