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
//! Nothing: a missing table is a compile-time failure in `Global`.

/// The shared lexicon's reference table, derived from the compiled rows.
pub fn Fn() -> String { crate::Global::Fn().Reference() }
