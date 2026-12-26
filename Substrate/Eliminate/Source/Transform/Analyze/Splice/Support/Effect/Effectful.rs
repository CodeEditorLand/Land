//! # Eliminate::Transform::Analyze::Splice::Support::Effect::Effectful: whether an expression can act

/// Whether evaluating the expression can have an observable effect or control
/// flow; a call to an allowlisted pure method or an expression macro is
/// treated as effect-free.
pub(in super::super::super) fn Fn(E:&Expr) -> bool {

	match E {
		Expr::Call(_)

		| Expr::Await(_)

		| Expr::Index(_)

		| Expr::Try(_)

		| Expr::If(_)

		| Expr::Match(_)

		| Expr::Block(_)

		| Expr::Loop(_)

		| Expr::While(_)

		| Expr::ForLoop(_)

		| Expr::Unsafe(_)

		| Expr::Assign(_)

		| Expr::Return(_)

		| Expr::Break(_)

		| Expr::Continue(_)

		| Expr::Async(_)

		| Expr::Let(_) => true,

		Expr::MethodCall(Call) => !PureMethod::Fn(&Call.method.to_string()),

		Expr::Macro(Mac) => {
			!Mac.mac
				.path
				.segments
				.last()
				.map(|Each| MacroAllowed::Fn(&Each.ident.to_string()))
				.unwrap_or(false)
		},

		_ => false,
	}
}

use syn::Expr;

use super::{super::super::PureMethod, MacroAllowed};
