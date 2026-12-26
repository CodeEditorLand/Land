//! # Eliminate::Transform::Analyze::Count::IsTopLevelShadow: a shadowing statement

/// Whether the statement re-declares `Target` at this scope depth.
pub(super) fn Fn(Stmt:&Stmt, Target:&str) -> bool {

	match Stmt {
		Stmt::Local(Local) => {
			match &Local.pat {
				Pat::Ident(Identifier) => Identifier.ident == Target,

				_ => false,
			}
		},

		_ => false,
	}
}

use syn::{Pat, Stmt};
