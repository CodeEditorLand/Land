//! # Eliminate::Transform::Analyze::Safe::Crossable: a pure read or a chain of pure calls on one

/// Whether an expression may be evaluated at a later statement without
/// changing its value: a pure read, a chain of allowlisted pure method calls
/// on one (`A.clone()`, `A.as_str().len()`), or a literal container of them.
pub fn Fn(E:&Expr) -> bool {

	match E {
		Expr::MethodCall(Call) => {
			PureMethod::Fn(&Call.method.to_string()) && Fn(&Call.receiver)
		},

		Expr::Array(Array) => Array.elems.iter().all(Fn),

		Expr::Tuple(Tuple) => Tuple.elems.iter().all(Fn),

		Expr::Struct(Struct) => {
			Struct.fields.iter().all(|Field| Fn(&Field.expr))
		},

		Expr::Paren(Inner) => Fn(&Inner.expr),

		_ => Pure::Fn(E),
	}
}

use syn::Expr;

use crate::Transform::Analyze::Splice::PureMethod;

use super::Pure;
