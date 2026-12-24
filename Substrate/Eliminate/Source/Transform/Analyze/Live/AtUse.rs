//! # Eliminate::Transform::Analyze::Live::AtUse: whether the use statement moves none of the free variables

use syn::{Expr, Stmt};

use super::Collect::CollectFreeIdentifiers;
use super::Move::IsMovedInStmts;

/// Whether the use statement moves none of the initialiser's free variables.
///
/// A statement evaluates its parts in source order; inlining an initialiser
/// that reads `X` into a struct literal whose earlier field already moved `X`
/// would read the moved value. Arithmetic operands are skipped: `n + 1`
/// reads a `Copy` operand or borrows, it does not move it.
pub fn Fn(Initializer:&Expr, Use:&Stmt) -> bool {
	let FreeVars = CollectFreeIdentifiers::Fn(Initializer);

	for Name in &FreeVars {
		match IsMovedInStmts::Fn(Name, std::slice::from_ref(Use), true) {
			true => return false,

			false => {},
		}
	}

	true
}
