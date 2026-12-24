//! # Template: Fact's local lexeme
//!
//! ## Contract
//!
//! - `F!(...)` MUST resolve the shared Factory shapes; Fact declares no
//!   crate-specific shapes.
//!
//! ## Limits
//!
//! - The shared lexicon owns every atom and shape; this file only names `F`.
//! - Unknown lexemes fall back to the shared Factory lexicon.

L! {
	local F
}

use Lexeme::L;
