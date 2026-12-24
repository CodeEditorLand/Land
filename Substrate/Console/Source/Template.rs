//! # Template: Console's local lexeme
//!
//! ## Contract
//!
//! - `R!(...)` MUST resolve the shared Factory shapes; Console declares no
//!   crate-specific shapes.
//!
//! ## Limits
//!
//! - The shared lexicon owns every atom and shape; this file only names `R`.
//! - Unknown lexemes fall back to the shared Factory lexicon.

L! {
	local R
}

use Lexeme::L;
