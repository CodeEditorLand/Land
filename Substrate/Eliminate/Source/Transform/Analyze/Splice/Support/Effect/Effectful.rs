//! # Eliminate::Transform::Analyze::Splice::Support::Effect::Effectful: whether an expression can act

/// Whether evaluating the expression can have an observable effect or control
/// flow; a call to an allowlisted pure method is treated as effect-free, while
/// every macro invocation and assignment is treated as effectful because its
/// expansion or place evaluation can read, borrow or move a value.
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

		Expr::Macro(_) => true,

		Expr::Binary(Binary) => {
			matches!(
				Binary.op,

				syn::BinOp::AddAssign(_)
					| syn::BinOp::SubAssign(_)
					| syn::BinOp::MulAssign(_)
					| syn::BinOp::DivAssign(_)
					| syn::BinOp::RemAssign(_)
					| syn::BinOp::BitXorAssign(_)
					| syn::BinOp::BitAndAssign(_)
					| syn::BinOp::BitOrAssign(_)
					| syn::BinOp::ShlAssign(_)
					| syn::BinOp::ShrAssign(_)
			)
		},

		_ => false,
	}
}

use syn::Expr;

use super::super::super::PureMethod;
