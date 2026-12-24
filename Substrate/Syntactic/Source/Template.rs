//! # Template: Syntactic's local lexeme
//!
//! ## Contract
//!
//! - `S!(...)` MUST resolve the shared Factory shapes; Syntactic declares no
//!   crate-specific shapes.
//!
//! ## Limits
//!
//! - The shared lexicon owns every atom and shape; this file only names `S`.
//! - Unknown lexemes fall back to the shared Factory lexicon.

L! {
	local S
}

use Lexeme::L;
