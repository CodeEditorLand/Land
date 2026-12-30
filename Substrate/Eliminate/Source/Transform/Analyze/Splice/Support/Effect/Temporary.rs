//! # Eliminate::Transform::Analyze::Splice::Support::Effect::Temporary: an expression with its own temporary

/// Whether the expression's own temporaries are dropped at the end of the
/// enclosing statement rather than moved into its result: a branch or block
/// (its scrutinee or condition), or a method chain whose receiver is itself a
/// call (a temporary the chain borrows, as `lock().unwrap().clone()`).
pub(in super::super::super) fn Fn(E:&Expr) -> bool {

	match E {
		Expr::Match(_)

		| Expr::If(_)

		| Expr::Block(_)

		| Expr::Loop(_)

		| Expr::While(_)

		| Expr::ForLoop(_)

		| Expr::TryBlock(_)

		| Expr::Unsafe(_)

		| Expr::Async(_)

		| Expr::Const(_) => true,

		Expr::MethodCall(Call) => MethodChain::Fn(&Call.receiver),

		Expr::Paren(Inner) => Fn(&Inner.expr),

		_ => false,
	}
}

use syn::Expr;

use super::MethodChain;
