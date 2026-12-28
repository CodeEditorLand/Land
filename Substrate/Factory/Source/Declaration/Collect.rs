//! # Factory::Declaration::Collect: collect Declare groups
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Output>)`: collects every `Declare ! { ... }` group in a
//!   token stream.
//!
//! ## Limits
//!
//! - Recurses into nested groups; private to `Declaration`.

/// Collect every `Declare ! { ... }` group in a token stream.
pub(super) fn Fn(Stream:&Stream, Output:&mut Vec<Pm_Group>) {

	let Tokens:Vec<TokenTree> = Stream.clone().into_iter().collect();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		if matches!(&Tokens[Index], TokenTree::Ident(Each) if Each == "Declare")

			&& Index + 2 < Tokens.len()

		{
			if matches!(&Tokens[Index + 1], TokenTree::Punct(Each) if Each.as_char() == '!')

			{
				if let TokenTree::Group(Group) = &Tokens[Index + 2] {
					Output.push(Group.clone());

					Index += 3;

					continue;
				}
			}
		}

		if let TokenTree::Group(Group) = &Tokens[Index] {
			super::Collect::Fn(&Group.stream(), Output);
		}

		Index += 1;
	}
}

use proc_macro2::{Group as Pm_Group, TokenStream as Stream, TokenTree};
