//! # StripParen: drop one redundant outer parenthesis pair
//!
//! ## What this is
//!
//! When a pipe accumulates `( #Input )`, a following step that wants the bare
//! expression receives the inner tokens instead of a nested group.
//!
//! ## Why it exists
//!
//! Each substitution wraps its input in parentheses to keep precedence safe;
//! without dropping one pair at a step boundary the emitted expression grows
//! one pair of parentheses per atom.
//!
//! ## What it refuses
//!
//! Nothing: an input that is not a single parenthesised group is returned
//! unchanged.

use proc_macro2::{Delimiter, TokenStream as Stream, TokenTree};

/// Drop one redundant outer pair of parentheses around an accumulated input.
pub(crate) fn Fn(Input:&Stream) -> Stream {
	let Tree:Vec<TokenTree> = Input.clone().into_iter().collect();

	if Tree.len() == 1 {
		if let TokenTree::Group(Nested) = &Tree[0] {
			if Nested.delimiter() == Delimiter::Parenthesis {
				return Nested.stream();
			}
		}
	}

	Input.clone()
}
