//! # Template: Build's local lexeme
//!
//! ## Contract
//!
//! - `B!(...)` MUST resolve the shared Factory shapes; Constructive declares no
//!   crate-specific shapes.
//!
//! ## Limits
//!
//! - The shared lexicon owns every atom and shape; this file only names `B`.
//! - Unknown lexemes fall back to the shared Factory lexicon.

L! {
	local B
}

use Lexeme::L;
