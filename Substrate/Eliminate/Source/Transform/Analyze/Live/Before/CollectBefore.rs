//! # Eliminate::Transform::Analyze::Live::Before::CollectBefore: collect identifiers and format captures before the read

/// Collect identifiers and format captures inside tokens that end before the
/// read.
pub(in crate::Transform::Analyze::Live) fn Fn(
	Tokens: &TokenStream,

	Read: (usize, usize),

	Out: &mut Vec<String>,
) {
	for Tree in Tokens.clone() {
		match Tree {
			TokenTree::Ident(Identifier) => {
				let End = Identifier.span().end();

				match (End.line, End.column) <= Read {
					true => PushName::Fn(&Identifier.to_string(), Out),

					false => {},
				}
			},

			TokenTree::Group(Group) => {
				Fn(&Group.stream(), Read, Out);
			},

			TokenTree::Literal(Literal) => {
				let End = Literal.span().end();

				match (End.line, End.column) <= Read {
					true => {
						CollectFormatNames::Fn(&Literal.to_string(), Out);
					},

					false => {},
				}
			},

			_ => {},
		}
	}
}

use proc_macro2::{Group, TokenStream, TokenTree};
use syn::spanned::Spanned;

use crate::Transform::Analyze::Live::Collect::{CollectFormatNames, PushName};
