//! # Eliminate::Transform::Locate::Span::Tokens: a node's token range

/// The byte range covering a node's first through last token.
pub fn Fn<T: ToTokens>(Node: &T, Source: &str) -> Option<(usize, usize)> {
	let mut Stream = proc_macro2::TokenStream::new();

	Node.to_tokens(&mut Stream);

	let Trees: Vec<_> = Stream.into_iter().collect();

	let First = Trees.first()?.span();

	super::Fn(First.join(Trees.last()?.span())?, Source)
}

use quote::ToTokens;
