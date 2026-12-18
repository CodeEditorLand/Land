//! # Template: Build's local lexeme
//!
//! ## What this is
//!
//! Build's local `B!` lexeme declaration; Build has no crate-specific shapes
//! and inherits the shared Factory lexicon through `L! { local B }`.
//!
//! ## Why it exists
//!
//! The crate's call sites read `B!(...)` for the shared shapes; one local
//! declaration keeps that name stable while the shared lexicon owns every
//! atom and shape.
//!
//! ## What it refuses
//!
//! - Crate-specific shapes: none are declared here; unknown lexemes fall back
//!   to the shared Factory lexicon.

use FactoryMacro::L;

L! {
	local B
}
