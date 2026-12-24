//! # Eliminate::Transform::Analyze::Count::CountIdentifiersInTokenStream: count a macro token stream

use proc_macro2::{TokenStream, TokenTree};

/// Count the identifiers in a macro's token stream, descending into groups.
pub(super) fn Fn(Tokens:&TokenStream, Target:&str) -> usize {
	let mut Count = 0;

	for Tree in Tokens.clone() {
		match Tree {
			TokenTree::Ident(Identifier) if Identifier == Target => {
				Count += 1;
			},

			TokenTree::Group(Group) => {
				Count += super::CountIdentifierInFormatLiteral::Fn(
					&Group.stream(),
					Target,
				);
			},

			TokenTree::Literal(Literal) => {
				Count += super::CountIdentifierInFormatLiteral::Fn(
					&Literal.to_string(),
					Target,
				);
			},

			_ => {},
		}
	}

	Count
}
