//! # Eliminate::Transform::Apply::Rewrite::Substitute: substitute one read in statements

/// Substitute the first read of `Target` in `Stmts` with `Replacement`.
pub(super) fn Fn(
	Stmts: &mut [Stmt],

	Target: &str,

	Replacement: &Expr,

	Type: Option<&syn::Type>,
) -> bool {
	let mut Visitor = Substitutor::RewriteSubstitutor {
		InBorrowPosition: false,

		InOperandPosition: false,

		Replacement,

		Substituted: false,

		Target,

		Type,
	};

	for Statement in Stmts.iter_mut() {
		match Visitor.Substituted {
			true => break,

			false => {},
		}

		Visitor.visit_stmt_mut(Statement);
	}

	Visitor.Substituted
}

use syn::{Expr, Stmt, visit_mut::VisitMut};

use super::Substitutor;
