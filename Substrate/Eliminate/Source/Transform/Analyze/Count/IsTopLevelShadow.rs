//! # Eliminate::Transform::Analyze::Count::IsTopLevelShadow: a shadowing statement

use syn::{Pat, Stmt};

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
