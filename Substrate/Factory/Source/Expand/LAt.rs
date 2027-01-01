//! # Factory::Expand::LAt: match an L! block
//!
//! ## Contract
//!
//! - `Fn(<Tokens>, <Start>) -> Option<(usize, usize)>`: matches `L! { ... }` at
//!   `Start`: returns `(start, end)`.
//!
//! ## Limits
//!
//! - Private to `Expand`; requires the ident, bang and group.

/// Match `L! { ... }` at `Start`: returns `(start, end)`.
pub(super) fn Fn(Tokens: &[Pm_Tree], Start: usize) -> Option<(usize, usize)> {
	if !matches!(&Tokens[Start], Pm_Tree::Ident(Each) if Each == "L") {
		return None;
	}

	let Bang = matches!(&Tokens.get(Start + 1), Some(Pm_Tree::Punct(Each)) if Each.as_char() == '!');

	let Group = matches!(&Tokens.get(Start + 2), Some(Pm_Tree::Group(_)));

	match Bang && Group {
		true => Some((Start, Start + 3)),

		false => None,
	}
}

use proc_macro2::TokenTree as Pm_Tree;
