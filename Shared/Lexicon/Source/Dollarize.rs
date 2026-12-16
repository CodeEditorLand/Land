//! # Dollarize: turn template holes into macro metavariables
//!
//! ## What this is
//!
//! The local `L!` form emits a `macro_rules! T` arm per shape. Its template
//! holes are written `#Param` in the definition language and must become
//! `$Param` metavariables in the emitted arm; this pass rewrites every hole
//! inside every group.
//!
//! ## Why it exists
//!
//! A local lexicon is one `macro_rules!` with no tables, so the same folded
//! template has to be spelled with `$` instead of `#`. One recursive pass
//! keeps the two forms in lockstep.
//!
//! ## What it refuses
//!
//! Nothing: a `#` not followed by an identifier is left untouched.

use proc_macro2::{
	Group,
	Punct,
	Spacing,
	TokenStream as Stream,
	TokenTree,
};

/// Turn `#Param` holes into `$Param` macro metavariables.
pub(crate) fn Fn(Template:&Stream) -> Stream {
	let mut Output = Stream::new();

	let mut Cursor = Template.clone().into_iter().peekable();

	while let Some(Token) = Cursor.next() {
		match &Token {
			TokenTree::Punct(Punctuation) if Punctuation.as_char() == '#' => {
				if let Some(TokenTree::Ident(Identifier)) = Cursor.peek() {
					let mut Dollar = Punct::new('$', Spacing::Alone);

					Dollar.set_span(Punctuation.span());

					Output.extend(Some(TokenTree::Punct(Dollar)));

					Output.extend(Some(TokenTree::Ident(Identifier.clone())));

					Cursor.next();

					continue;
				}

				Output.extend(Some(Token));
			},

			TokenTree::Group(Nested) => {
				let Inner = Fn(&Nested.stream());

				let mut New = Group::new(Nested.delimiter(), Inner);

				New.set_span(Nested.span());

				Output.extend(Some(TokenTree::Group(New)));
			},

			_ => Output.extend(Some(Token)),
		}
	}

	Output
}
