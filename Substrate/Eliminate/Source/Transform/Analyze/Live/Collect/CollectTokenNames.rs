//! # Eliminate::Transform::Analyze::Live::Collect::CollectTokenNames: identifiers and captures inside a macro token stream

/// Collect the identifiers and format captures inside a macro token stream.
pub(in crate::Transform::Analyze::Live) fn Fn(
	Tokens: &TokenStream,

	Out: &mut Vec<String>,
) {
	for Tree in Tokens.clone() {
		match Tree {
			TokenTree::Ident(Identifier) => {
				super::PushName::Fn(&Identifier.to_string(), Out);
			},

			TokenTree::Group(Group) => {
				Fn(&Group.stream(), Out);
			},

			TokenTree::Literal(Literal) => {
				super::CollectFormatNames::Fn(&Literal.to_string(), Out);
			},

			_ => {},
		}
	}
}

use proc_macro2::{Group, TokenStream, TokenTree};
