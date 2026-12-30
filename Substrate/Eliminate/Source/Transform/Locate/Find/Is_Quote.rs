//! # Eliminate::Transform::Locate::Find::Is_Quote: whether a macro is quote!

/// Whether the macro is `quote!`/`quote_spanned!`: its token stream is
/// interpolation (`#name`), not ordinary expression positions, so a binding
/// must never be spliced into it.
pub fn Fn(Mac:&syn::Macro) -> bool {

	match Mac.path.segments.last() {
		Some(Each) => {
			let Name = Each.ident.to_string();

			Name == "quote" || Name == "quote_spanned"
		},

		None => false,
	}
}
