//! # Eliminate::Transform::Analyze::Splice::Support::Effect::MethodChain: a call the outer method borrows

/// Whether the expression is itself a call whose value the outer method
/// borrows, so the outer call is a chain over a temporary.
pub(in super::super::super) fn Fn(E:&Expr) -> bool {

	match E {
		Expr::MethodCall(_) | Expr::Call(_) | Expr::Try(_) => true,

		Expr::Paren(Inner) => Fn(&Inner.expr),

		_ => false,
	}
}

use syn::Expr;
