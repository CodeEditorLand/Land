//! # Eliminate::Transform::Analyze::Splice::Support::Value::Escapes: whether the statement's value carries a borrow

/// Whether the statement's value can carry a borrow of the replacement out of
/// the statement: a `let` initialiser or a tail expression whose value is not
/// unit-like.
pub(in super::super::super) fn Fn(Use: &Stmt) -> bool {
	match Use {
		Stmt::Local(_) => true,

		Stmt::Expr(Node, Semicolon) => {
			match Semicolon.is_some() {
				true => false,

				false => !UnitLike::Fn(Node) && !Owned::Fn(Node),
			}
		},

		_ => false,
	}
}

use syn::Stmt;

use super::{Owned, UnitLike};
