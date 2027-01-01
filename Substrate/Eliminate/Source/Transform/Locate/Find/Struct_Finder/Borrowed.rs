//! # Eliminate::Transform::Locate::Find::Struct_Finder::Borrowed: a macro borrow

/// Whether the identifier at `Index` sits in a borrowing position of a macro
/// token stream: `&X`, `&mut X`, `*X`, `X.field`, `X.method()` or `X[index]`.
/// The AST visitor tracks these positions on parsed expressions; a macro's
/// tokens are flat, so the neighbouring tokens decide instead.
pub(super) fn Fn(Trees: &[TokenTree], Index: usize) -> bool {
	let Before = match Index {
		0 => None,

		_ => Trees.get(Index - 1),
	};

	let After = Trees.get(Index + 1);

	let Receiver = matches!(After, Some(TokenTree::Punct(Punct)) if Punct.as_char() == '.');

	let Indexed = matches!(
		After,

		Some(TokenTree::Group(Group)) if Group.delimiter() == Delimiter::Bracket
	);

	(match Before {
		Some(TokenTree::Punct(Punct)) => {
			Punct.as_char() == '&' || Punct.as_char() == '*'
		},

		// `&mut X` is `&`, `mut`, `X`.
		Some(TokenTree::Ident(Identifier)) => {
			Identifier == "mut"
				&& matches!(
					match Index {
						0 => None,

						_ => Trees.get(Index - 2),
					},

					Some(TokenTree::Punct(Punct)) if Punct.as_char() == '&'
				)
		},

		_ => false,
	}) || Receiver
		|| Indexed
}

use proc_macro2::{Delimiter, TokenTree};
