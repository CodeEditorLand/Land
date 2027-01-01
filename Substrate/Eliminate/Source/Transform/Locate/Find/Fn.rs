//! # Eliminate::Transform::Locate::Find::Fn: locate the first read in a statement

/// The first read of `Target` in `Stmt`, with its replacement's wrap rule.
pub fn Fn(Stmt: &Stmt, Target: &str, Initializer: &Expr) -> Option<LocateFind> {
	let mut Finder = Struct_Finder::FindStruct_Finder {
		Found: None,

		InBorrow: false,

		InIndexBase: false,

		InOperand: false,

		Initializer,

		MacroName: None,

		Target,
	};

	Finder.visit_stmt(Stmt);

	Finder.Found
}

use syn::{Expr, Stmt, visit::Visit};

use super::{LocateFind, Struct_Finder};
