//! # Eliminate::Transform::Analyze::Count::Closure_Shadows: whether a closure shadows

use syn::Pat;

/// Whether a closure parameter re-declares `Target`.
pub fn Fn(Closure:&syn::ExprClosure, Target:&str) -> bool {
	Closure.inputs.iter().any(|Input| {
		match Input {
			Pat::Ident(Identifier) => Identifier.ident == Target,

			_ => false,
		}
	})
}
