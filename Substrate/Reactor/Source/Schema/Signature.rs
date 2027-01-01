//! # Reactor::Schema::Signature: parsed signature text
//!
//! ## Contract
//!
//! - `Parse` MUST split the parameter list at top-level commas only, track
//!   `<>`, `()`, `{}` and `[]` depth, skip quoted strings and comments, strip a
//!   leading `...` rest marker and a trailing `?` optional marker before `:`,
//!   and preserve every type text verbatim (trimmed).
//! - `Parse` MUST find the parameter list's opening `(` outside comments and
//!   quoted strings, so a quoted method name containing parentheses or a
//!   comment containing `(` is skipped with the rest of the leading name. It
//!   MUST take the return type from the top-level `:` after the matching `)` of
//!   the parameter list. Without `(` or a matching `)`, or without a return
//!   `:`, `params` is empty (for malformed lists) or parsed, `returns` is empty
//!   and `return_kind` is `Unknown`. It MUST NOT panic.
//! - `raw` MUST keep the original signature text verbatim.
//!
//! ## Limits
//!
//! - Textual only: type aliases, imports and conditional types are not
//!   resolved, and comments inside type text are preserved verbatim.
//! - A synthesized descriptor signature (built from typed argument specs rather
//!   than source text) has an empty `raw` or synthesized text chosen by its
//!   builder; `Parse` itself always keeps `raw` verbatim.

use super::{Param, ReturnKind};

#[path = "Signature/Parse.rs"]
mod Parse;

/// A signature split into typed parameters, verbatim return type and kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
	/// Parameters in declaration order.
	pub params: Vec<Param>,

	/// Return type text verbatim, trimmed; empty when absent or malformed.
	pub returns: String,

	/// Coarse classification of `returns`.
	pub return_kind: ReturnKind,

	/// Original signature text verbatim.
	pub raw: String,
}
