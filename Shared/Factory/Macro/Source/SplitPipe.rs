//! # SplitPipe: find the first top-level `|>` or `Then`
//!
//! ## What this is
//!
//! Scans the macro input token list for the first top-level pipe separator
//! and splits the input into the leading expression and the remaining steps.
//!
//! ## Why it exists
//!
//! `T!` accepts either a named call or a call-site pipe; the pipe form is
//! recognised before `syn::Expr` would consume `|>` as a bitwise operator.
//! One splitter keeps both `|>` and `Then` in one place.
//!
//! ## What it refuses
//!
//! Nothing: an input with no separator returns `None` and the caller reports
//! the accepted forms.

use proc_macro2::{TokenStream as Stream, TokenTree};

/// Split the macro input at the first top-level `|>` or `Then`.
pub(crate) fn Fn(Input:&Stream) -> Option<(Stream, Stream)> {
	let Tree:Vec<TokenTree> = Input.clone().into_iter().collect();

	for Index in 0..Tree.len() {
		let Pair = matches!(&Tree[Index], TokenTree::Punct(A) if A.as_char() == '|')
			&& Index + 1 < Tree.len()
			&& matches!(&Tree[Index + 1], TokenTree::Punct(B) if B.as_char() == '>');

		let Then =
			matches!(&Tree[Index], TokenTree::Ident(Word) if Word == "Then");

		if Pair {
			let Left:Stream = Tree[..Index].iter().cloned().collect();

			let Right:Stream = Tree[Index + 2..].iter().cloned().collect();

			return Some((Left, Right));
		}

		if Then {
			let Left:Stream = Tree[..Index].iter().cloned().collect();

			let Right:Stream = Tree[Index + 1..].iter().cloned().collect();

			return Some((Left, Right));
		}
	}

	None
}
