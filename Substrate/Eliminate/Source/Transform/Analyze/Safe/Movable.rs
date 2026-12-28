//! # Eliminate::Transform::Analyze::Safe::Movable: whether the initialiser may move past a statement

/// Whether an initialiser may move past an intervening statement.
///
/// A field read (`A.b`) is excluded even though it is pure: it copies the
/// field while leaving `A` movable, so moving it past a statement that moves
/// `A` reads a moved value. A literal, a bare path or a reference to one may
/// move because the binding itself already owns or borrows what it reads.
pub fn Fn(E:&Expr) -> bool {

	match E {
		Expr::Lit(_) | Expr::Path(_) => true,

		Expr::Paren(Inner) => Fn(&Inner.expr),

		Expr::Reference(Inner) => Fn(&Inner.expr),

		_ => false,
	}
}

use syn::Expr;
