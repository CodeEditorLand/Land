//! # Expand::Call: expand one named shape
//!
//! ## What this is
//!
//! Looks a shape name up in the `const Shape` table, calls its emitter and
//! reports an unknown name with the numbered list of known shapes.
//!
//! ## Why it exists
//!
//! The call site's name span is the only diagnostic anchor the macro has.
//! Resolving the row and stamping the refusal with `Here` is one function, so
//! every shape failure points at the developer's expression.
//!
//! ## What it refuses
//!
//! - An unknown shape name: the error names the shape and lists every known
//!   shape with its `Id`.
//! - An emitter refusal (wrong arity): reported at the shape name's span.

use proc_macro::TokenStream;

use crate::Invocation::Call;

/// A named shape call: `Name(Arg, ...)`.
pub(crate) fn Fn(Call:Call) -> TokenStream {
	let Here = Call.Name.span();

	let Name = Call.Name.to_string();

	let Some(Found) = crate::Shape.iter().find(|Each| Each.Name == Name) else {
		let Known:Vec<String> = crate::Shape
			.iter()
			.map(|Each| format!("{} {}", Each.ID, Each.Name))
			.collect();

		return syn::Error::new(
			Here,
			format!(
				"unknown shape `{Name}`; known shapes: {}",
				Known.join(", ")
			),
		)
		.to_compile_error()
		.into();
	};

	match (Found.Emit)(&Call) {
		Ok(Stream) => Stream.into(),

		Err(Why) => syn::Error::new(Here, Why).to_compile_error().into(),
	}
}
