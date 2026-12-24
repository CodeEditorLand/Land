//! # Eliminate::Transform::Analyze::Live::Fn: whether every free variable survives to the use site

/// Whether every free variable of the initialiser survives to the use site.
pub fn Fn(Initializer:&Expr, StmtsBetween:&[Stmt]) -> bool {
	let FreeVars = CollectFreeIdentifiers::Fn(Initializer);

	match FreeVars.is_empty() || StmtsBetween.is_empty() {
		true => return true,

		false => {},
	}

	for Name in &FreeVars {
		match IsMovedInStmts::Fn(Name, StmtsBetween, false) {
			true => return false,

			false => {},
		}
	}

	true
}

use syn::{Expr, Stmt};

use super::Collect::CollectFreeIdentifiers;
use super::Move::IsMovedInStmts;
