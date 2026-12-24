//! # Eliminate::Transform::Locate::Find::Fn: locate the first read in a statement

/// The first read of `Target` in `Stmt`, with its replacement's wrap rule.
pub fn Fn(Stmt:&Stmt, Target:&str, Initializer:&Expr) -> Option<Struct> {
	let mut Finder = Struct_Finder::Struct {
		Found:None,

		InBorrow:false,

		InOperand:false,

		Initializer,

		MacroName:None,

		Target,
	};

	Finder.visit_stmt(Stmt);

	Finder.Found
}

use syn::visit::Visit;
use syn::{Expr, Stmt};

use super::Struct;
use super::Struct_Finder;
