//! # Eliminate::Transform::Analyze::Safe::Quiet: the statements leave the free names alone

/// Whether the intervening statements neither write nor shadow a free name of
/// the initialiser.
pub fn Fn(E: &Expr, Stmts: &[Stmt]) -> bool {
	let mut Names = Vec::new();

	let mut Collector = FreeNames::CheckFreeNames { Names: &mut Names };

	Collector.visit_expr(E);

	let mut Check = QuietCheck::CheckQuietCheck { Names: &Names, Quiet: true };

	for Statement in Stmts {
		Check.visit_stmt(Statement);
	}

	Check.Quiet
}

use syn::{Expr, Stmt, visit::Visit};

use super::Support::Check::{FreeNames, QuietCheck};
