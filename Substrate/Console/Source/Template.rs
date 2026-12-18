//! # Template: Console's local lexeme
//!
//! ## What this is
//!
//! Console's local `R!` lexeme declaration; Console has no crate-specific
//! shapes and inherits the shared Factory lexicon through `L! { local R }`.
//!
//! ## Why it exists
//!
//! The crate's call sites read `R!(...)` for the shared shapes; one local
//! declaration keeps that name stable while the shared lexicon owns every
//! atom and shape.
//!
//! ## What it refuses
//!
//! - Crate-specific shapes: none are declared here; unknown lexemes fall back
//!   to the shared Factory lexicon.

use Lexeme::L;

L! {
	local R
}
