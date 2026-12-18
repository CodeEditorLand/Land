//! # Template: Syntactic's local lexeme
//!
//! ## What this is
//!
//! Syntactic has no crate-specific shapes; its local `S!` inherits the shared
//! Factory lexicon through `L! { local S }`.
//!
//! ## Why it exists
//!
//! The crate's call sites read `S!(...)` for the shared shapes; one local
//! declaration keeps that name stable while the shared lexicon owns every
//! atom and shape.
//!
//! ## What it refuses
//!
//! - Crate-specific shapes: none are declared here; unknown lexemes fall back
//!   to the shared Factory lexicon.

use Lexeme::L;

L! {
	local S
}
