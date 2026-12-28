//! # Factory::Expand::Prunable: whether a stream carries lexeme-only items
//!
//! ## Contract
//!
//! - `Fn(<Stream>) -> bool`: whether the stream holds an `L!` block or a `use
//!   Lexeme::L;` import that expansion must prune even when no lexeme call
//!   remains.
//!
//! ## Limits
//!
//! - Private to `Expand`; recurses into nested groups.

/// Whether the stream holds an `L!` block or a lexeme import to prune.
pub(super) fn Fn(Stream:&Stream) -> bool {

	let Tokens:Vec<Pm_Tree> = Stream.clone().into_iter().collect();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		if super::LAt::Fn(&Tokens, Index).is_some()

			|| super::ImportAt::Fn(&Tokens, Index).is_some()

		{
			return true;
		}

		if let Pm_Tree::Group(Group) = &Tokens[Index] {
			if super::Prunable::Fn(&Group.stream()) {
				return true;
			}
		}

		Index += 1;
	}

	false
}

use proc_macro2::{TokenStream as Stream, TokenTree as Pm_Tree};
