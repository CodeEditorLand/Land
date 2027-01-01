//! # Eliminate::Transform::Apply::PreservePass::Occurrences: count one identifier

/// How many identifier tokens named `Name` the source holds besides the
/// declaration's own identifier.
pub(in crate::Transform::Apply) fn Fn(Source: &str, Name: &str) -> usize {
	let Ok(Tokens) = Source.parse::<proc_macro2::TokenStream>() else {
		return usize::MAX;
	};

	fn Walk(Stream: proc_macro2::TokenStream, Name: &str, Count: &mut usize) {
		for Tree in Stream {
			match Tree {
				proc_macro2::TokenTree::Ident(ID) => {
					match ID.to_string() == Name {
						true => *Count += 1,

						false => {},
					}
				},

				proc_macro2::TokenTree::Group(Group) => {
					Walk(Group.stream(), Name, Count)
				},

				proc_macro2::TokenTree::Literal(Literal) => {
					*Count += crate::Transform::Analyze::Count::CountIdentifierInFormatLiteral::Fn(
						&Literal.to_string(),

						Name,
					);
				},

				_ => {},
			}
		}
	}

	let mut Count = 0usize;

	Walk(Tokens, Name, &mut Count);

	Count.saturating_sub(1)
}
