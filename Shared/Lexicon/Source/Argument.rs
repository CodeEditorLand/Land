//! # Argument: pass a pipe argument into a step
//!
//! ## What this is
//!
//! The tokens a pipe step receives for one argument: if the argument names a
//! parameter of the enclosing shape it becomes a `#Param` hole; any other
//! expression (a literal, a path, a closure) passes through as written.
//!
//! ## Why it exists
//!
//! A pipe is point-free: the shape's parameters are holes in its template,
//! while constants and closures are concrete tokens. Deciding that at fold
//! time keeps the call language flat and the definition language declarative.
//!
//! ## What it refuses
//!
//! Nothing: a non-parameter expression is passed through unchanged.

use proc_macro2::TokenStream as Stream;
use quote::ToTokens;
use syn::Expr;

use crate::Declaration::Declaration;
use crate::Hole::Fn as Hole;

/// The tokens a pipe passes to a step parameter.
pub(crate) fn Fn(Value:&Expr, Shape:&Declaration) -> Stream {
	if let Expr::Path(Path) = Value {
		if Path.qself.is_none() && Path.path.segments.len() == 1 {
			let Name = &Path.path.segments[0].ident;

			if Shape.Parameter.iter().any(|Each| Each == Name) {
				return Hole(Name);
			}
		}
	}

	Value.to_token_stream()
}
