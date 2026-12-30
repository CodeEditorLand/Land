//! # Eliminate::Transform::Analyze::Splice::Support::Value::Owned: whether the expression yields an owned value

/// Whether the expression yields an owned value: a method in `OwnedMethod`
/// whose result cannot borrow the receiver, so a receiver borrow does not
/// outlive the statement.
pub(in super::super::super) fn Fn(E:&Expr) -> bool {

	match E {
		Expr::MethodCall(Call) => OwnedMethod::Fn(&Call.method.to_string()),

		Expr::Paren(Inner) => Fn(&Inner.expr),

		Expr::Await(Inner) => Fn(&Inner.base),

		_ => false,
	}
}

use syn::Expr;

use super::OwnedMethod;
