//! # Identity::Template: Identity's local lexeme
//!
//! ## Contract
//!
//! - `M!`: Identity's local lexeme table, inherited from the shared Factory
//!   lexicon through `L! { local M }`.
//! - `MUST NOT` declare a crate-specific shape: an unknown lexeme falls back to
//!   the shared Factory lexicon (mechanism: `local M`).
//!
//! ## Limits
//!
//! - Nothing at this level: `Lexeme::L` owns expansion and the shared lexicon.

L! {
	local M
}

use Lexeme::L;
