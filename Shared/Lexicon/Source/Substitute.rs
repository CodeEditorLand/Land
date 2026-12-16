//! # Substitute: fill `#Input` and `#Param` holes
//!
//! ## What this is
//!
//! Walks a template token tree and replaces `#Input` with the accumulated
//! pipe tokens and `#Param` with the call's argument tokens, descending into
//! every delimited group.
//!
//! ## Why it exists
//!
//! Folding is token substitution, not string formatting. One recursive pass
//! preserves every span and group delimiter, and a hole that is not `#Input`
//! or a declared parameter is left untouched for the next stage.
//!
//! ## What it refuses
//!
//! Nothing at this stage: an unresolved hole stays literal so rustc names it.

use proc_macro2::{Group, TokenStream as Stream, TokenTree};

/// Replace `#Input` and `#Param` holes in a template.
pub(crate) fn Fn(
	Template:&Stream,

	Input:&Stream,

	Argument:&[(String, Stream)],
) -> Stream {
	let mut Output = Stream::new();

	let mut Cursor = Template.clone().into_iter().peekable();

	while let Some(Token) = Cursor.next() {
		match &Token {
			TokenTree::Punct(Punctuation) if Punctuation.as_char() == '#' => {
				if let Some(TokenTree::Ident(Identifier)) = Cursor.peek() {
					let Name = Identifier.to_string();

					if Name == "Input" {
						Cursor.next();

						Output.extend(Input.clone());

						continue;
					}

					if let Some((_, Replacement)) =
						Argument.iter().find(|(Each, _)| *Each == Name)
					{
						Cursor.next();

						Output.extend(Replacement.clone());

						continue;
					}
				}

				Output.extend(Some(Token));
			},

			TokenTree::Group(Nested) => {
				let Inner = Fn(&Nested.stream(), Input, Argument);

				let mut New = Group::new(Nested.delimiter(), Inner);

				New.set_span(Nested.span());

				Output.extend(Some(TokenTree::Group(New)));
			},

			_ => Output.extend(Some(Token)),
		}
	}

	Output
}
