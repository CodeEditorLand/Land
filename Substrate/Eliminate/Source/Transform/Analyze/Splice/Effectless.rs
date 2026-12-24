//! # Eliminate::Transform::Analyze::Splice::Effectless: no effectful expression

/// Whether the statements contain no effectful expression.
pub fn Fn(Stmts:&[Stmt]) -> bool {
	let mut Walker = Effects::Struct { Found:false };

	for Statement in Stmts {
		Walker.visit_stmt(Statement);
	}

	!Walker.Found
}

use syn::Stmt;
use syn::visit::Visit;

use super::Support::Effect::Effects;
