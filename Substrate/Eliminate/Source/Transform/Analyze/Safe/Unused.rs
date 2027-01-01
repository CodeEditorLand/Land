//! # Eliminate::Transform::Analyze::Safe::Unused: the free names are never mentioned

/// Whether the initialiser's free names are never mentioned in `Stmts`:
/// moving the read into a loop or closure cannot see a changed value.
pub fn Fn(E: &Expr, Stmts: &[Stmt]) -> bool {
	let mut Names = Vec::new();

	let mut Collector = FreeNames::CheckFreeNames { Names: &mut Names };

	Collector.visit_expr(E);

	let mut Check =
		MentionCheck::CheckMentionCheck { Names: &Names, Used: false };

	for Statement in Stmts {
		Check.visit_stmt(Statement);
	}

	!Check.Used
}

use syn::{Expr, Stmt, visit::Visit};

use super::Support::Check::{FreeNames, MentionCheck};
